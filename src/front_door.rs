//! The front door: `rust/app`, a Rust binary that owns a CLI's entry point from day one and runs
//! the original for every command not ported yet, and `wire`, which hands commands to a unit's
//! `port.rs` behind a kill switch.

use crate::walk::Canonical;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use toml_edit::{DocumentMut, InlineTable, value};

use crate::app::{self, ReplayOptions, ReplayOutcome};
use crate::front_door_http as http_door;

pub const APP_DIR: &str = "rust/app";
pub const STATE_FILE: &str = "rust-anything.json";
pub const KILL_SWITCH_PREFIX: &str = "RUST_ANYTHING_UNIT_";
const SCHEMA: &str = "rust-anything/front-door@1";
const GLUE_MARKER: &str = "unimplemented!(\"glue for";

/// How a unit is reached in a CLI, for the errors of `wire` and `lift`: whole commands, never
/// call sites.
pub(crate) const WHOLE_COMMANDS: &str = "`app wire` hands whole commands to a unit: \
    `units::dispatch` in rust/app/src/main.rs routes each one to the unit's glue \
    (rust/app/src/units/<unit>.rs), and the glue calls the unit's helpers in `<crate>::port`. A \
    helper called from Rust code that answers a command before `units::dispatch` is not reached \
    and cannot be wired on its own: wire that command to the unit and move its Rust code into the \
    glue, which may call any number of the unit's functions";

/// The glue file still holds the stub `wire` wrote, however rustfmt wrapped it.
pub(crate) fn is_stub(glue: &str) -> bool {
    let squash = |s: &str| s.split_whitespace().collect::<String>();
    squash(glue).contains(&squash(GLUE_MARKER))
}

/// `rust/app/rust-anything.json`: the commands the front door routes and the units wired to them.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct State {
    pub schema: String,
    pub name: String,
    pub commands: Vec<String>,
    #[serde(default)]
    pub units: Vec<WiredUnit>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lifted: bool,
    #[serde(default, skip_serializing_if = "AppKind::is_cli")]
    pub kind: AppKind,
    /// Servers: the requests recorded, as `METHOD /path`, to choose routes from.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub routes: Vec<String>,
    /// Libraries: the public API, unit by unit.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub api: Vec<crate::library::ApiUnit>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppKind {
    #[default]
    Cli,
    Http,
    Library,
}

impl AppKind {
    fn is_cli(&self) -> bool {
        *self == AppKind::Cli
    }
}

/// The `app wire` command to run next for an app of this kind, with the repository as the person
/// gave it: `app front-door` prints it after building the front door, and `app lift` when nothing
/// is wired yet. `root` is the app's own name when no command was recorded, the name its root
/// command is wired under.
pub fn wire_hint(repo: &Path, kind: AppKind, root: Option<&str>) -> String {
    let repo = app::cli_path(repo);
    match (kind, root) {
        (AppKind::Library, _) => format!("rust-anything app wire {repo} <unit crate>"),
        // `cli_arg` quotes so that cmd keeps the route one argument too.
        (AppKind::Http, _) => format!(
            "rust-anything app wire {repo} <unit> --route {}",
            app::cli_arg("GET /path/{param}")
        ),
        (AppKind::Cli, Some(root)) => format!(
            "rust-anything app wire {repo} <unit> --command {}",
            app::cli_path(root)
        ),
        (AppKind::Cli, None) => format!("rust-anything app wire {repo} <unit> --command <name>"),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WiredUnit {
    pub name: String,
    #[serde(rename = "crate")]
    pub crate_name: String,
    pub path: String,
    #[serde(default)]
    pub commands: Vec<String>,
    /// Servers: the routes the unit answers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub routes: Vec<String>,
    pub switch: String,
    /// Libraries: the unit id the crate ports.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// Libraries: the shadow drop-in the original package imports in place of the unit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shadow: Option<String>,
    /// Libraries: exports that stay in the original language.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub kept: Vec<String>,
}

impl State {
    pub fn load(repo: &Path) -> Result<State> {
        let path = repo.join(APP_DIR).join(STATE_FILE);
        let text = match std::fs::read_to_string(&path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => bail!(
                "no front door in {}: run `rust-anything app front-door {}` first",
                crate::app::cli_path(repo.join(APP_DIR)),
                crate::app::cli_path(repo)
            ),
            read => read.with_context(|| format!("reading {}", path.display()))?,
        };
        serde_json::from_str(&text).with_context(|| format!("parsing {}", path.display()))
    }

    fn save(&self, repo: &Path) -> Result<()> {
        let path = repo.join(APP_DIR).join(STATE_FILE);
        let tmp = path.with_file_name(format!("{STATE_FILE}.{}.tmp", std::process::id()));
        std::fs::write(&tmp, serde_json::to_string_pretty(self)? + "\n")
            .and_then(|()| std::fs::rename(&tmp, &path))
            .inspect_err(|_| {
                let _ = std::fs::remove_file(&tmp);
            })
            .with_context(|| format!("writing {}", path.display()))
    }
}

/// An exclusive lock on `rust/app` for one wire or lift at a time, released when dropped. It is
/// kept outside the repository, where neither a build clean nor a missing `rust/app` touches it.
pub(crate) struct WireLock(std::fs::File);

impl WireLock {
    pub(crate) fn take(repo: &Path) -> Result<Self> {
        use sha2::{Digest, Sha256};
        let hash = Sha256::digest(repo.as_os_str().as_encoded_bytes());
        let hex: String = hash.iter().take(16).map(|b| format!("{b:02x}")).collect();
        let path = std::env::temp_dir().join(format!("rust-anything-wire-{hex}.lock"));
        let file = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path)
            .with_context(|| format!("opening {}", path.display()))?;
        file.lock()
            .with_context(|| format!("locking {}", path.display()))?;
        Ok(Self(file))
    }
}

impl Drop for WireLock {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Flag {
    pub long: Option<String>,
    pub short: Option<char>,
    pub takes_value: bool,
}

fn package_name(name: &str) -> String {
    let mut out: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    out = out.trim_matches('-').to_string();
    if out.is_empty() || out.starts_with(|c: char| c.is_ascii_digit()) {
        out = format!("app-{out}").trim_end_matches('-').to_string();
    }
    out
}

/// `RUST_ANYTHING_UNIT_<NAME>`, the variable that sends a unit back to the original.
pub fn kill_switch(crate_name: &str) -> String {
    let name = crate_name.strip_suffix("-rs").unwrap_or(crate_name);
    format!(
        "{KILL_SWITCH_PREFIX}{}",
        ident(name).trim_start_matches("unit_").to_uppercase()
    )
}

pub(crate) fn ident(name: &str) -> String {
    let mut out: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    let keywords = [
        "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn",
        "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref",
        "return", "self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use",
        "where", "while", "async", "await", "dyn", "gen", "try",
    ];
    if out.is_empty()
        || out.starts_with(|c: char| c.is_ascii_digit())
        || keywords.contains(&out.as_str())
    {
        out = format!("unit_{out}");
    }
    out
}

type CommandFlags = BTreeMap<String, BTreeMap<String, Flag>>;

/// The commands (first arguments of cases the original ran successfully, or an explicit list) and
/// the flags seen with each; the key `""` holds root flags (for an app without commands, or cases
/// whose first argument is not a command). When inference is active, a successful case whose first
/// argument is neither a word nor a flag (`foo.bar[0]`, `./x.json`) shows that the first argument
/// may be free text, so word candidates are dropped and explained in a note unless overridden.
fn infer_cli(
    cases: &[(Vec<String>, bool)],
    explicit: &[String],
) -> (Vec<String>, CommandFlags, Option<String>) {
    let mut note = None;
    let commands: BTreeSet<String> = if !explicit.is_empty() {
        explicit.iter().cloned().collect()
    } else {
        let free_first = cases.iter().find_map(|(args, ok)| {
            (*ok)
                .then(|| args.first())
                .flatten()
                .filter(|a| !app::is_word(a) && !a.starts_with('-'))
                .cloned()
        });
        let word_candidates: BTreeSet<String> = cases
            .iter()
            .filter(|(args, ok)| *ok && args.first().is_some_and(|a| app::is_word(a)))
            .map(|(args, _)| args[0].clone())
            .collect();
        if let Some(trigger) = free_first {
            if !word_candidates.is_empty() {
                let listed: String = word_candidates
                    .iter()
                    .map(|w| format!("`{w}`"))
                    .collect::<Vec<_>>()
                    .join(", ");
                let flags: String = word_candidates
                    .iter()
                    .map(|w| format!("--command {w}"))
                    .collect::<Vec<_>>()
                    .join(" ");
                note = Some(if word_candidates.len() == 1 {
                    format!(
                        "`{trigger}` is a free first argument, so {listed} is not treated as a \
                         command; pass `{flags}` if it is."
                    )
                } else {
                    format!(
                        "`{trigger}` is a free first argument, so {listed} are not treated as \
                         commands; pass `{flags}` if they are."
                    )
                });
            }
            BTreeSet::new()
        } else {
            word_candidates
        }
    };
    let mut flags: BTreeMap<String, BTreeMap<String, Flag>> = BTreeMap::new();
    for (args, ok) in cases {
        if !ok {
            continue;
        }
        let (key, rest) = match args.split_first() {
            Some((first, rest)) if commands.contains(first) => (first.clone(), rest),
            _ => (String::new(), args.as_slice()),
        };
        let entry = flags.entry(key).or_default();
        for arg in rest {
            if arg == "--" {
                break;
            }
            if let Some(long) = arg.strip_prefix("--") {
                let (name, has_value) = match long.split_once('=') {
                    Some((n, _)) => (n, true),
                    None => (long, false),
                };
                let valid = !name.is_empty()
                    && name
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
                if valid {
                    let id = if name == "args" { "flag-args" } else { name };
                    let flag = entry.entry(id.to_string()).or_default();
                    flag.long = Some(name.to_string());
                    flag.takes_value |= has_value;
                }
            } else if let Some(short) = arg.strip_prefix('-') {
                let mut chars = short.chars();
                if let (Some(c), None) = (chars.next(), chars.next())
                    && c.is_ascii_alphabetic()
                {
                    entry.entry(format!("short-{c}")).or_default().short = Some(c);
                }
            }
        }
    }
    (commands.into_iter().collect(), flags, note)
}

fn arg_lines(flags: Option<&BTreeMap<String, Flag>>, indent: &str) -> String {
    let mut out = String::new();
    for (id, flag) in flags.into_iter().flatten() {
        let mut line = format!("{indent}.arg(Arg::new({id:?})");
        if let Some(long) = &flag.long {
            line += &format!(".long({long:?})");
        }
        if let Some(short) = flag.short {
            line += &format!(".short({short:?})");
        }
        line += if flag.takes_value {
            ".num_args(1).action(ArgAction::Append).value_parser(value_parser!(OsString)))"
        } else {
            ".action(ArgAction::Count))"
        };
        out += &line;
        out.push('\n');
    }
    out += &format!("{indent}.arg(rest())\n");
    out
}

fn cli_rs(
    name: &str,
    commands: &[String],
    flags: &BTreeMap<String, BTreeMap<String, Flag>>,
) -> String {
    let any_flags = flags.values().any(|f| !f.is_empty());
    let imports = if any_flags {
        "Arg, ArgAction, Command, value_parser"
    } else {
        "Arg, Command, value_parser"
    };
    let mut out = format!(
        "use std::ffi::OsString;\n\n\
         use clap::{{{imports}}};\n\n\
         /// The command `units::dispatch` gets when argv names no subcommand.\n\
         pub const ROOT: &str = {name:?};\n\n\
         fn rest() -> Arg {{\n    \
             Arg::new(\"args\")\n        \
                 .num_args(0..)\n        \
                 .trailing_var_arg(true)\n        \
                 .allow_hyphen_values(true)\n        \
                 .value_parser(value_parser!(OsString))\n\
         }}\n\n\
         /// Routes argv to a command. Anything this parser rejects runs the original, so it never\n\
         /// has to match every way the original accepts its arguments.\n\
         pub fn command() -> Command {{\n    \
             Command::new(ROOT)\n        \
                 .disable_help_flag(true)\n        \
                 .disable_version_flag(true)\n"
    );
    if commands.is_empty() {
        out += &arg_lines(flags.get(""), "        ");
    } else {
        out += "        .disable_help_subcommand(true)\n        .args_conflicts_with_subcommands(true)\n";
        out += &arg_lines(flags.get(""), "        ");
        for command in commands {
            out += &format!(
                "        .subcommand(\n            Command::new({command:?})\n                .disable_help_flag(true)\n"
            );
            out += &arg_lines(flags.get(command), "                ");
            out += "        )\n";
        }
    }
    out.truncate(out.trim_end().len());
    out += "\n}\n";
    out
}

pub(crate) const MAIN_RS: &str = "mod cli;
mod original;
mod units;

use std::ffi::OsString;
use std::process::ExitCode;

fn main() -> ExitCode {
    original::report_fallbacks();
    let argv: Vec<OsString> = std::env::args_os().collect();
    if std::env::var_os(\"RUST_ANYTHING_MODE\").is_none_or(|mode| mode != \"old\")
        && let Ok(matches) = cli::command().try_get_matches_from(&argv)
    {
        let (command, sub) = matches.subcommand().unwrap_or((cli::ROOT, &matches));
        if let Some(code) = units::dispatch(command, sub) {
            return code;
        }
    }
    original::run(&argv[1..])
}
";

/// The writer of the fallback journal, shared with the HTTP front door and with the tests.
pub(crate) const JOURNAL_RS: &str = include_str!("front_door_journal.rs.in");

fn original_rs(run: &[String]) -> String {
    let words: Vec<String> = run.iter().map(|w| format!("{w:?}")).collect();
    format!(
        "use std::ffi::OsString;
use std::io::Write;
use std::path::{{Path, PathBuf}};
use std::process::{{Command, ExitCode, ExitStatus}};

const ROOT: &str = match option_env!(\"RUST_ANYTHING_REPO\") {{
    Some(root) => root,
    None => concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/../..\"),
}};
const RUN: &[&str] = &[{}];
const FALLBACK_LOG: &str = \"{}\";
const ORIGINAL_BASE: &str = \"RUST_ANYTHING_ORIGINAL_BASE\";

/// Where an installed package finds `node_modules/...`: the folder its launcher resolved the
/// original from, else the nearest one above this binary while it sits inside `node_modules`.
fn installed(word: &str) -> Option<OsString> {{
    if !word.starts_with(\"node_modules/\") {{
        return None;
    }}
    if let Some(base) = std::env::var_os(ORIGINAL_BASE) {{
        let path = Path::new(&base).join(word);
        if path.exists() {{
            return Some(path.into_os_string());
        }}
    }}
    let exe = std::env::current_exe().ok()?.canonicalize().ok()?;
    if !exe.components().any(|c| c.as_os_str() == \"node_modules\") {{
        return None;
    }}
    exe.ancestors()
        .skip(1)
        .map(|dir| dir.join(word))
        .find(|path| path.exists())
        .map(PathBuf::into_os_string)
}}

fn resolve(word: &str) -> OsString {{
    if word.starts_with('-') {{
        return word.into();
    }}
    if let Some(path) = installed(word) {{
        return path;
    }}
    let path = Path::new(ROOT).join(word);
    let looks_like_path = word.contains('/') || word.contains('\\\\') || path.is_file();
    if looks_like_path && path.exists() {{
        return std::path::absolute(&path).unwrap_or(path).into_os_string();
    }}
    word.into()
}}

fn log() -> Option<std::fs::File> {{
    let path = std::env::var_os(FALLBACK_LOG)?;
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .ok()
}}

/// Tells `rust-anything app replay` this build counts its fallbacks, even when it makes none.
pub fn report_fallbacks() {{
    let _ = log();
}}

/// Runs the original with the same arguments, stdin and environment, and passes its output and
/// exit code through. Each call is one fallback.
pub fn run(args: &[OsString]) -> ExitCode {{
    run_with(args, None)
}}

/// For glue that read stdin and then declines the case: runs the original with `input` as its
/// stdin. Each call is one fallback.
#[allow(dead_code)]
pub fn run_with_stdin(args: &[OsString], input: &[u8]) -> ExitCode {{
    run_with(args, Some(input))
}}

fn run_with(args: &[OsString], input: Option<&[u8]>) -> ExitCode {{
    if let Some(mut file) = log() {{
        let line: Vec<String> = args
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        let _ = writeln!(file, \"{{}}\", line.join(\" \"));
    }}
    let code = run_original(args, input);
    journal::record_cli(args, input, code);
    ExitCode::from(code)
}}

fn run_original(args: &[OsString], input: Option<&[u8]>) -> u8 {{
    let Some((program, rest)) = RUN.split_first() else {{
        return 127;
    }};
    let mut command = Command::new(resolve(program));
    command.args(rest.iter().map(|w| resolve(w))).args(args);
    // The original never sees the variable the front door consumed: it could journal into the same file.
    command.env_remove(journal::ENV);
    #[cfg(windows)]
    if Path::new(program)
        .file_stem()
        .and_then(|name| name.to_str())
        .is_some_and(|name| [\"python\", \"python3\", \"py\"]
            .iter()
            .any(|candidate| name.eq_ignore_ascii_case(candidate)))
        && std::env::var_os(\"PYTHONIOENCODING\").is_none()
    {{
        command.env(\"PYTHONIOENCODING\", \"utf-8\");
    }}
    let status = match input {{
        None => command.status(),
        Some(input) => command
            .stdin(std::process::Stdio::piped())
            .spawn()
            .and_then(|mut child| {{
                if let Some(mut pipe) = child.stdin.take() {{
                    let _ = pipe.write_all(input);
                }}
                child.wait()
            }}),
    }};
    match status {{
        Ok(status) => exit_code(status),
        Err(e) => {{
            eprintln!(\"front door: cannot run the original `{{}}`: {{e}}\", RUN.join(\" \"));
            127
        }}
    }}
}}

fn exit_code(status: ExitStatus) -> u8 {{
    if let Some(code) = status.code() {{
        return (code & 0xff) as u8;
    }}
    #[cfg(unix)]
    {{
        use std::os::unix::process::ExitStatusExt;
        if let Some(signal) = status.signal() {{
            return (128 + signal) as u8;
        }}
    }}
    1
}}

#[allow(dead_code)]
mod journal {{
{}}}
",
        words.join(", "),
        app::FALLBACK_ENV,
        JOURNAL_RS
    )
}

/// `text` with its comments blanked out (line and nested block comments), byte for byte, so a
/// declaration in a comment is not read and every position still matches the text.
fn blank_comments(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let (mut at, mut depth) = (0, 0usize);
    let blank = |out: &mut String, c: char| {
        if c == '\n' {
            out.push('\n');
        } else {
            out.extend(std::iter::repeat_n(' ', c.len_utf8()));
        }
    };
    while at < chars.len() {
        let next = chars.get(at + 1).copied();
        if depth == 0 && chars[at] == '/' && next == Some('/') {
            while at < chars.len() && chars[at] != '\n' {
                blank(&mut out, chars[at]);
                at += 1;
            }
        } else if chars[at] == '/' && next == Some('*') {
            depth += 1;
            out.push_str("  ");
            at += 2;
        } else if depth > 0 && chars[at] == '*' && next == Some('/') {
            depth -= 1;
            out.push_str("  ");
            at += 2;
        } else if depth > 0 {
            blank(&mut out, chars[at]);
            at += 1;
        } else {
            out.push(chars[at]);
            at += 1;
        }
    }
    out
}

/// The module declarations at the top of a line (after attributes, which may span lines) in
/// `text`, as `(module name, the declaration as written)`. Comments are not read; `r#name` is
/// the module `name`; a trailing `// comment` stays with its declaration.
fn module_declarations(text: &str) -> Vec<(String, String)> {
    static DECLARATION: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(
            r"\b(?:pub(?:\s*\([^)]*\))?\s+)?mod\s+(?:r#)?([A-Za-z_][A-Za-z0-9_]*)\s*;",
        )
        .expect("valid regex")
    });
    let code = blank_comments(text);
    let mut found = Vec::new();
    for caps in DECLARATION.captures_iter(&code) {
        let whole = caps.get(0).expect("whole match");
        // Walk back over the attributes attached to it: `#[...]` groups, brackets matched.
        let mut start = whole.start();
        loop {
            let before = code[..start].trim_end();
            if !before.ends_with(']') {
                break;
            }
            let mut depth = 0;
            let open = before.char_indices().rev().find_map(|(i, c)| {
                match c {
                    ']' => depth += 1,
                    '[' => depth -= 1,
                    _ => {}
                }
                (depth == 0).then_some(i)
            });
            match open.and_then(|i| before[..i].trim_end().strip_suffix('#')) {
                Some(hash) => start = hash.len(),
                None => break,
            }
        }
        // Only a declaration that begins its line (or follows attributes that do).
        let line_start = code[..start].rfind('\n').map_or(0, |i| i + 1);
        if !code[line_start..start].trim().is_empty() {
            continue;
        }
        let line_end = code[whole.end()..]
            .find('\n')
            .map_or(code.len(), |i| whole.end() + i);
        let comment = if code[whole.end()..line_end].trim().is_empty() {
            text[whole.end()..line_end].trim_end()
        } else {
            ""
        };
        found.push((
            caps[1].to_string(),
            format!("{}{comment}", &text[start..whole.end()]),
        ));
    }
    found
}

/// The module a generated line declares, when it is one.
fn module_line(line: &str) -> Option<String> {
    module_declarations(line)
        .into_iter()
        .next()
        .map(|(name, _)| name)
}

/// `generated` (the new `src/units/mod.rs`) with the helper modules of the `existing` one: the
/// module declarations, with the attributes attached to them, of modules that are not a unit's
/// glue. A rewrite of the file on every `wire` and on `lift` would otherwise delete a module
/// written beside the glue, and the glue that uses it would stop compiling.
pub(crate) fn keep_helper_modules(existing: &str, generated: &str, units: &[&str]) -> String {
    let declared: Vec<String> = module_declarations(generated)
        .into_iter()
        .map(|(n, _)| n)
        .collect();
    let mut kept: Vec<(String, String)> = Vec::new();
    for (name, block) in module_declarations(existing) {
        if units.contains(&name.as_str())
            || declared.contains(&name)
            || kept.iter().any(|(known, _)| *known == name)
        {
            continue;
        }
        kept.push((name, block));
    }
    if kept.is_empty() {
        return generated.to_string();
    }
    let out: Vec<&str> = generated.lines().collect();
    let after_modules = out.iter().rposition(|l| module_line(l).is_some());
    let before_code = out.iter().position(|l| {
        let l = l.trim_start();
        ["pub fn ", "pub async fn ", "fn ", "async fn "]
            .iter()
            .any(|p| l.starts_with(p))
    });
    let (at, blank) = match (after_modules, before_code) {
        (Some(last), _) => (last + 1, false),
        (None, Some(code)) => (code, true),
        (None, None) => (out.len(), false),
    };
    let mut text: Vec<String> = out[..at].iter().map(|l| l.to_string()).collect();
    text.extend(kept.into_iter().map(|(_, block)| block));
    if blank {
        text.push(String::new());
    }
    text.extend(out[at..].iter().map(|l| l.to_string()));
    text.join("\n") + "\n"
}

fn units_rs(state: &State) -> String {
    let mut out = format!(
        "//! Generated by `rust-anything app wire` from {STATE_FILE}; it is rewritten on every wire.\n\n\
         use std::process::ExitCode;\n\n\
         use clap::ArgMatches;\n\n"
    );
    if state.units.is_empty() {
        out += "pub fn dispatch(_command: &str, _matches: &ArgMatches) -> Option<ExitCode> {\n    None\n}\n";
        return out;
    }
    for unit in &state.units {
        out += &format!("mod {};\n", ident(&unit.name));
    }
    out += &format!(
        "\n/// `{KILL_SWITCH_PREFIX}<NAME>=original` sends that unit back to the original.\n\
         fn sent_to_original(unit: &str) -> bool {{\n    \
             std::env::var(format!(\"{KILL_SWITCH_PREFIX}{{unit}}\")).is_ok_and(|v| v == \"original\")\n\
         }}\n\n\
         pub fn dispatch(command: &str, matches: &ArgMatches) -> Option<ExitCode> {{\n    \
             match command {{\n"
    );
    for unit in &state.units {
        let pattern: Vec<String> = unit.commands.iter().map(|c| format!("{c:?}")).collect();
        let switch = unit
            .switch
            .strip_prefix(KILL_SWITCH_PREFIX)
            .unwrap_or(&unit.switch);
        out += &format!(
            "        {} if !sent_to_original({switch:?}) => Some({}::run(command, matches)),\n",
            pattern.join(" | "),
            ident(&unit.name)
        );
    }
    out += "        _ => None,\n    }\n}\n";
    out
}

fn glue_rs(crate_name: &str) -> String {
    let krate = crate_name.replace('-', "_");
    format!(
        "//! Glue from the front door to `{crate_name}`: parse the arguments, call `{krate}::port`,\n\
         //! print what the original prints and return its exit code. A case the port does not\n\
         //! cover yet goes back with `crate::original::run(&argv[1..])`, or\n\
         //! `crate::original::run_with_stdin(&argv[1..], &input)` once stdin was read.\n\n\
         use std::ffi::OsString;\n\
         use std::process::ExitCode;\n\n\
         use clap::ArgMatches;\n\n\
         pub fn run(command: &str, matches: &ArgMatches) -> ExitCode {{\n    \
             let args: Vec<&OsString> = matches\n        \
                 .get_many::<OsString>(\"args\")\n        \
                 .into_iter()\n        \
                 .flatten()\n        \
                 .collect();\n    \
             unimplemented!(\"glue for `{{command}}` {{args:?}}: call {krate}::port\")\n\
         }}\n"
    )
}

pub(crate) fn rustfmt(file: &Path) {
    let _ = Command::new("rustfmt")
        .args(["--edition", "2024"])
        .arg(file)
        .output();
}

/// Set when rust-anything builds a front door: the repository the original runs from, so a
/// `rust/` that is a symlink to a folder elsewhere still finds it.
pub(crate) const REPO_ENV: &str = "RUST_ANYTHING_REPO";

pub(crate) fn cargo_build(app_dir: &Path, target_dir: Option<&Path>) -> Result<PathBuf> {
    build_binary(&mut cargo_build_command(app_dir, target_dir), app_dir)
}

fn cargo_build_command(app_dir: &Path, target_dir: Option<&Path>) -> Command {
    let mut cmd = Command::new("cargo");
    cmd.args([
        "build",
        "--message-format=json-render-diagnostics",
        "--manifest-path",
    ])
    .arg(app_dir.join("Cargo.toml"));
    if let Some(repo) = app_dir.parent().and_then(Path::parent)
        && let Ok(repo) = repo.canonical()
    {
        cmd.env(REPO_ENV, repo);
    }
    if let Some(dir) = target_dir {
        cmd.env("CARGO_TARGET_DIR", dir);
    }
    cmd
}

/// Runs the `cargo build` in `cmd` and returns the binary it built. A missing cargo is reported
/// as such (with how to install it), not as a bare OS error.
fn build_binary(cmd: &mut Command, app_dir: &Path) -> Result<PathBuf> {
    let out = crate::process::output(cmd, crate::process::BUILD)?;
    ensure!(
        out.status.success(),
        "cargo build in {} failed:\n{}",
        app_dir.display(),
        String::from_utf8_lossy(&out.stderr)
    );
    let mut exe = None;
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        let Ok(msg) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        let is_bin = msg["target"]["kind"]
            .as_array()
            .is_some_and(|k| k.iter().any(|v| v == "bin"));
        if msg["reason"] == "compiler-artifact"
            && is_bin
            && let Some(path) = msg["executable"].as_str()
        {
            exe = Some(PathBuf::from(path));
        }
    }
    exe.context("cargo built no binary")
}

fn build_and_replay(repo: &Path, state: &State) -> Result<ReplayOutcome> {
    let app_dir = repo.join(APP_DIR);
    let target_dir = app_dir.join("target");
    if state.kind == AppKind::Library {
        crate::library::cargo_build_lib(&app_dir, Some(&target_dir))?;
        return crate::library::replay(repo, state, None);
    }
    let exe = cargo_build(&app_dir, Some(&target_dir))?;
    app::replay(&ReplayOptions {
        case: None,
        repo,
        build: Some(&app::shell_quote(&exe.to_string_lossy())),
        timeout_secs: None,
        port: None,
    })
}

pub struct FrontDoorOptions<'a> {
    pub repo: &'a Path,
    /// Treat the repository as a library even when it has a `main` (a demo, a test runner).
    pub library: bool,
    /// Build the front door and replay the recorded cases against it.
    pub check: bool,
    /// Explicit CLI subcommands; skips command inference from recorded cases when non-empty.
    pub commands: &'a [String],
}

#[derive(Debug, Serialize)]
pub struct FrontDoorOutcome {
    pub dir: PathBuf,
    pub binary: String,
    pub commands: Vec<String>,
    /// Servers: the recorded requests, as `METHOD /path`.
    pub routes: Vec<String>,
    /// Libraries: the public API, unit by unit.
    pub api: Vec<crate::library::ApiUnit>,
    pub flags: BTreeMap<String, BTreeMap<String, Flag>>,
    pub files: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    pub replay: Option<ReplayOutcome>,
}

pub fn front_door(opts: &FrontDoorOptions) -> Result<FrontDoorOutcome> {
    let repo = crate::walk::resolve_root(opts.repo)?;
    let dir = repo.join(APP_DIR);
    ensure!(
        !dir.exists(),
        "{} already exists; the front door is yours once scaffolded (remove it to scaffold again)",
        dir.display()
    );
    for command in opts.commands {
        ensure!(
            app::is_word(command),
            "`--command` `{command}` must be a word (letters, digits, `-`, `_`)"
        );
    }
    let config = app::Config::load(&repo)?;
    let config = match config {
        Some(c) if !opts.library => c,
        _ => {
            ensure!(
                opts.commands.is_empty(),
                "`--command` only applies to CLI front doors, not libraries"
            );
            let report = crate::analyze::analyze(&repo)?;
            let shape = crate::whole_app::whole_app(&repo, &report).shape;
            ensure!(
                opts.library || shape == "library",
                "no recorded cases in {}: run `rust-anything app record` first (or --library if this {shape} is used as a library)",
                app::cases_dir(&repo).display()
            );
            return library_front_door(&repo, opts, &report);
        }
    };
    let binary = package_name(&config.name);
    if let Some(http) = &config.http {
        ensure!(
            opts.commands.is_empty(),
            "`--command` only applies to CLI front doors, not HTTP servers"
        );
        ensure!(
            http.port.is_none(),
            "the front door starts the original on a port of its own: make the original take its port from PORT or `{{port}}` in its command, then record again without --port"
        );
        let routes = crate::http::recorded_routes(&repo)?;
        let state = State {
            schema: SCHEMA.to_string(),
            name: config.name.clone(),
            commands: Vec::new(),
            units: Vec::new(),
            lifted: false,
            kind: AppKind::Http,
            routes: routes.clone(),
            api: Vec::new(),
        };
        let files: Vec<(&str, String)> = vec![
            ("Cargo.toml", http_door::cargo_toml(&binary, &config.name)),
            (".gitignore", "/target\n".to_string()),
            ("src/main.rs", http_door::main_rs()),
            (
                "src/original.rs",
                http_door::original_rs(
                    &config.run,
                    http.fresh.is_empty(),
                    http.ready_secs.unwrap_or(60),
                    http.ready_request.as_deref(),
                ),
            ),
            ("src/units/mod.rs", http_door::units_rs(&state, false)),
        ];
        return finish_front_door(
            &repo,
            opts,
            state,
            files,
            binary,
            Vec::new(),
            BTreeMap::new(),
            routes,
            Vec::new(),
        );
    }
    let (commands, flags, note) = infer_cli(&app::recorded_args(&repo)?, opts.commands);
    let description = toml_edit::Value::from(format!(
        "Front door for `{}`, generated by rust-anything: Rust owns the entry point, the original answers what is not ported yet",
        config.name
    ));
    let files: Vec<(&str, String)> = vec![
        (
            "Cargo.toml",
            format!(
                "[package]\nname = \"{binary}\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\
                 description = {description}\n\n\
                 [[bin]]\nname = \"{binary}\"\npath = \"src/main.rs\"\n\n\
                 [dependencies]\nclap = \"4\"\n\n\
                 [workspace]\n"
            ),
        ),
        (".gitignore", "/target\n".to_string()),
        ("src/main.rs", MAIN_RS.to_string()),
        ("src/cli.rs", cli_rs(&config.name, &commands, &flags)),
        ("src/original.rs", original_rs(&config.run)),
    ];
    let state = State {
        schema: SCHEMA.to_string(),
        name: config.name.clone(),
        commands: commands.clone(),
        units: Vec::new(),
        lifted: false,
        kind: AppKind::Cli,
        routes: Vec::new(),
        api: Vec::new(),
    };
    let mut files = files;
    files.push(("src/units/mod.rs", units_rs(&state)));
    let notes = note.into_iter().collect();
    finish_front_door(
        &repo,
        opts,
        state,
        files,
        binary,
        commands,
        flags,
        Vec::new(),
        notes,
    )
}

#[allow(clippy::too_many_arguments)]
fn finish_front_door(
    repo: &Path,
    opts: &FrontDoorOptions,
    state: State,
    files: Vec<(&str, String)>,
    binary: String,
    commands: Vec<String>,
    flags: BTreeMap<String, BTreeMap<String, Flag>>,
    routes: Vec<String>,
    notes: Vec<String>,
) -> Result<FrontDoorOutcome> {
    let repo = repo.to_path_buf();
    let dir = repo.join(APP_DIR);
    let state_api = state.api.clone();
    for (path, text) in &files {
        let target = dir.join(path);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&target, text).with_context(|| format!("writing {}", target.display()))?;
    }
    if state.kind == AppKind::Library {
        rustfmt(&dir.join("src/lib.rs"));
    } else {
        rustfmt(&dir.join("src/main.rs"));
    }
    state.save(&repo)?;
    let replay = if opts.check {
        Some(build_and_replay(&repo, &state)?)
    } else {
        None
    };
    let mut written: Vec<String> = files.iter().map(|(p, _)| p.to_string()).collect();
    written.push(STATE_FILE.to_string());
    Ok(FrontDoorOutcome {
        dir,
        binary,
        commands,
        routes,
        api: state_api,
        flags,
        files: written,
        notes,
        replay,
    })
}

fn library_front_door(
    repo: &Path,
    opts: &FrontDoorOptions,
    report: &crate::analyze::Report,
) -> Result<FrontDoorOutcome> {
    let name = report
        .packages
        .first()
        .map(|p| p.name.clone())
        .filter(|n| !n.is_empty())
        .or_else(|| repo.file_name().map(|n| n.to_string_lossy().into_owned()))
        .unwrap_or_else(|| "lib".to_string());
    let package = package_name(&name);
    let state = State {
        schema: SCHEMA.to_string(),
        name: name.clone(),
        commands: Vec::new(),
        units: Vec::new(),
        lifted: false,
        kind: AppKind::Library,
        routes: Vec::new(),
        api: crate::library::public_api(repo, report),
    };
    ensure!(
        !state.api.is_empty(),
        "read {} as a library and found no exported function or class. \
         For a CLI, first run `rust-anything app record {repo} -- <command>`. \
         For a server, first run `rust-anything app record {repo} --http -- <command>`; add \
         `--inputs <requests.jsonl>` before `--` for requests its docs do not show. \
         For a library, check that this folder is its root.",
        repo.display(),
        repo = app::cli_path(repo)
    );
    let files: Vec<(&str, String)> = vec![
        ("Cargo.toml", crate::library::cargo_toml(&package, &name)),
        (".gitignore", "/target\n".to_string()),
        ("src/lib.rs", crate::library::lib_rs(&state, false)),
    ];
    finish_front_door(
        repo,
        opts,
        state,
        files,
        package,
        Vec::new(),
        BTreeMap::new(),
        Vec::new(),
        Vec::new(),
    )
}

fn check_unit_gate(crate_dir: &Path, crate_name: &str, skip_gate: bool) -> Result<Option<bool>> {
    if skip_gate {
        return Ok(None);
    }
    let outcome = crate::gate::gate(crate_dir, &[])?;
    if !outcome.passed {
        let failed: Vec<String> = outcome
            .checks
            .iter()
            .filter(|c| !c.passed)
            .map(|c| c.name.to_string())
            .collect();
        bail!(
            "{crate_name} does not pass gate ({}): run `rust-anything gate {}` and fix it before wiring",
            failed.join(", "),
            crate::app::cli_path(crate_dir)
        );
    }
    Ok(Some(true))
}

fn library_wire(
    repo: &Path,
    opts: &WireOptions,
    mut state: State,
    crate_dir: &Path,
    crate_name: String,
    name: String,
    switch: String,
) -> Result<WireOutcome> {
    ensure!(
        opts.commands.is_empty() && opts.routes.is_empty(),
        "{} is a library: a unit answers its own exports, so wire takes no --command or --route",
        state.name
    );
    let manifest = crate::bridge::Manifest::load(crate_dir).with_context(|| {
        format!(
            "a library unit is a crate made by `bridge` (the original package calls it through its bindings), and {} has no manifest",
            crate_dir.display()
        )
    })?;
    let api = crate::library::api_unit(&state, &manifest.unit)?.clone();
    if let Some(advice) = crate::shadow::unsupported_shadow_advice(crate_dir, &manifest) {
        bail!(
            "`app wire` cannot wire a {} library unit yet: {advice}",
            manifest.language.name()
        );
    }
    let gate = check_unit_gate(crate_dir, &crate_name, opts.skip_gate)?;
    let app_dir = repo.join(APP_DIR);
    let previous = state.units.iter().position(|u| u.name == name);
    let shadow = crate::library::shadow_for(
        crate_dir,
        previous.and_then(|i| state.units[i].shadow.as_deref()),
    )?;
    let path = match crate_dir.strip_prefix(repo.join("rust")) {
        Ok(rel) => format!("../{}", rel.to_string_lossy().replace('\\', "/")),
        Err(_) => crate_dir.to_string_lossy().into_owned(),
    };
    let entry = WiredUnit {
        name: name.clone(),
        crate_name: crate_name.clone(),
        path: path.clone(),
        commands: Vec::new(),
        routes: Vec::new(),
        switch: switch.clone(),
        unit: Some(api.unit.clone()),
        shadow: shadow.as_ref().map(|p| p.to_string_lossy().into_owned()),
        kept: manifest.js_only.iter().map(|j| j.name.clone()).collect(),
    };
    match previous {
        Some(i) => state.units[i] = entry,
        None => state.units.push(entry),
    }
    let cargo_path = app_dir.join("Cargo.toml");
    let mut doc: DocumentMut = std::fs::read_to_string(&cargo_path)?.parse()?;
    doc["dependencies"][crate_name.as_str()] = value(unit_dependency(&path, crate_dir));
    std::fs::write(&cargo_path, doc.to_string())?;
    if manifest.kind == crate::bridge::Kind::Pyo3 {
        crate::library::allow_python_symbols(&app_dir)?;
    }
    let lib = app_dir.join("src/lib.rs");
    std::fs::write(&lib, crate::library::lib_rs(&state, false))?;
    rustfmt(&lib);
    state.save(repo)?;
    let replay = if opts.check {
        Some(build_and_replay(repo, &state)?)
    } else {
        None
    };
    Ok(WireOutcome {
        shadow,
        unit: name,
        crate_dir: crate_dir.to_path_buf(),
        commands: Vec::new(),
        routes: Vec::new(),
        switch,
        glue: lib,
        glue_pending: false,
        gate,
        replay,
    })
}

fn find_unit(repo: &Path, unit: &str) -> Result<PathBuf> {
    let rust = repo.join("rust");
    for candidate in [
        rust.join(unit),
        rust.join(format!("{unit}-rs")),
        repo.join(unit),
        PathBuf::from(unit),
    ] {
        if candidate.join("Cargo.toml").is_file() && candidate != repo.join(APP_DIR) {
            return Ok(candidate.canonical()?);
        }
    }
    let wanted = unit.trim_end_matches('/');
    if let Ok(entries) = std::fs::read_dir(&rust) {
        for entry in entries.flatten() {
            if let Ok(m) = crate::bridge::Manifest::load(&entry.path())
                && m.unit.trim_end_matches('/') == wanted
            {
                return Ok(entry.path().canonical()?);
            }
        }
    }
    bail!(
        "no unit crate `{unit}`: give the crate folder (`rust/<name>`, as `bridge` made it) or the unit id"
    )
}

pub struct WireOptions<'a> {
    pub repo: &'a Path,
    /// Unit crate folder, its name under `rust/`, or the unit id it was bridged from.
    pub unit: &'a str,
    /// Commands the unit answers; kept from the last wire when empty.
    pub commands: &'a [String],
    /// Servers: routes the unit answers (`GET /users/{id}`, `/path` for any method, `*` for
    /// everything else); kept from the last wire when empty.
    pub routes: &'a [String],
    /// Wire without running `gate` on the unit first (when it just passed).
    pub skip_gate: bool,
    pub check: bool,
}

#[derive(Debug, Serialize)]
pub struct WireOutcome {
    /// Libraries: the drop-in the original package imports in place of the unit.
    pub shadow: Option<PathBuf>,
    pub unit: String,
    pub crate_dir: PathBuf,
    pub commands: Vec<String>,
    pub routes: Vec<String>,
    pub switch: String,
    pub glue: PathBuf,
    /// The glue file still holds the generated stub.
    pub glue_pending: bool,
    pub gate: Option<bool>,
    pub replay: Option<ReplayOutcome>,
}

/// How `rust/app` depends on a unit: by path, and without the unit's Python module when it has
/// one. Every PyO3 unit defines the same `PyInit__native`, so linking two of them into one
/// binary fails on the duplicate symbol.
fn unit_dependency(path: &str, crate_dir: &Path) -> InlineTable {
    let mut dep = InlineTable::new();
    dep.insert("path", path.into());
    let has_module = std::fs::read_to_string(crate_dir.join("Cargo.toml"))
        .ok()
        .and_then(|text| text.parse::<DocumentMut>().ok())
        .is_some_and(|doc| {
            doc.get("features")
                .and_then(|f| f.get(crate::codegen::PYTHON_MODULE))
                .is_some()
        });
    if has_module {
        dep.insert("default-features", false.into());
    }
    dep
}

/// Wires the unit and appends the change to the repository's audit log.
pub fn wire(opts: &WireOptions) -> Result<WireOutcome> {
    let _lock = match opts.repo.canonical() {
        Ok(repo) => Some(WireLock::take(&repo)?),
        Err(_) => None,
    };
    let outcome = wire_unit(opts)?;
    crate::audit::wired(opts.repo, &outcome, opts.skip_gate);
    Ok(outcome)
}

fn wire_unit(opts: &WireOptions) -> Result<WireOutcome> {
    let repo = crate::walk::resolve_root(opts.repo)?;
    let mut state = State::load(&repo)?;
    ensure!(
        !state.lifted,
        "the app is lifted: there is no fallback left to wire around; call the crate from src/units directly"
    );
    let app_dir = repo.join(APP_DIR);
    if state.kind == AppKind::Cli {
        let main = app_dir.join("src/main.rs");
        let text = std::fs::read_to_string(&main)
            .with_context(|| format!("reading {}", main.display()))?;
        ensure!(
            text.contains("units::dispatch("),
            "{} never calls `units::dispatch`, so no command wired to a unit would reach it. {WHOLE_COMMANDS}",
            main.display()
        );
    }
    let crate_dir = find_unit(&repo, opts.unit)?;
    let manifest_text = std::fs::read_to_string(crate_dir.join("Cargo.toml"))?;
    let unit_doc: DocumentMut = manifest_text.parse()?;
    let crate_name = unit_doc
        .get("package")
        .and_then(|p| p.get("name"))
        .and_then(|n| n.as_str())
        .context("the unit's Cargo.toml has no package name")?
        .to_string();
    if let Some(kinds) = unit_doc
        .get("lib")
        .and_then(|l| l.get("crate-type"))
        .and_then(|k| k.as_array())
    {
        ensure!(
            kinds.iter().any(|k| k.as_str() == Some("rlib")),
            "{crate_name} is not a Rust library: add \"rlib\" to `crate-type` in its Cargo.toml"
        );
    }
    let name = crate_name
        .strip_suffix("-rs")
        .unwrap_or(&crate_name)
        .to_string();
    let switch = kill_switch(&crate_name);
    if let Some(other) = state.units.iter().find(|u| {
        u.crate_name != crate_name
            && (u.name == name || ident(&u.name) == ident(&name) || u.switch == switch)
    }) {
        bail!(
            "{crate_name} would be wired as `{}` with the switch {switch}, which {} already has: rename one of the two crates",
            ident(&name),
            other.crate_name
        );
    }

    if state.kind == AppKind::Library {
        return library_wire(&repo, opts, state, &crate_dir, crate_name, name, switch);
    }

    let gate = check_unit_gate(&crate_dir, &crate_name, opts.skip_gate)?;
    let previous = state.units.iter().position(|u| u.name == name);
    let http = state.kind == AppKind::Http;
    ensure!(
        !http || opts.commands.is_empty(),
        "{} is a server: name what {name} answers with --route, not --command",
        state.name
    );
    ensure!(
        http || opts.routes.is_empty(),
        "{} is a CLI: name what {name} answers with --command, not --route",
        state.name
    );
    let routes = if !http {
        Vec::new()
    } else if opts.routes.is_empty() {
        previous
            .map(|i| state.units[i].routes.clone())
            .filter(|r| !r.is_empty())
            .with_context(|| format!("name the routes {name} answers with --route"))?
    } else {
        http_door::check_routes(&state, &name, opts.routes)?
            .iter()
            .map(http_door::Route::key)
            .collect()
    };
    let commands = if http {
        Vec::new()
    } else if opts.commands.is_empty() {
        previous
            .map(|i| state.units[i].commands.clone())
            .with_context(|| {
                format!("name the commands {name} answers with --command. {WHOLE_COMMANDS}")
            })?
    } else {
        opts.commands.to_vec()
    };
    let routable: Vec<&str> = state
        .commands
        .iter()
        .map(String::as_str)
        .chain([state.name.as_str()])
        .collect();
    for command in commands.iter().filter(|_| !http) {
        ensure!(
            routable.contains(&command.as_str()),
            "the front door has no command `{command}` (it has: {}); add it to src/cli.rs and to `commands` in {}",
            routable.join(", "),
            app_dir.join(STATE_FILE).display()
        );
        if let Some(other) = state
            .units
            .iter()
            .find(|u| u.name != name && u.commands.contains(command))
        {
            bail!("`{command}` is already wired to {}", other.name);
        }
    }
    let path = match crate_dir.strip_prefix(repo.join("rust")) {
        Ok(rel) => format!("../{}", rel.to_string_lossy().replace('\\', "/")),
        Err(_) => crate_dir.to_string_lossy().into_owned(),
    };
    let entry = WiredUnit {
        name: name.clone(),
        crate_name: crate_name.clone(),
        path: path.clone(),
        commands: commands.clone(),
        routes: routes.clone(),
        switch: switch.clone(),
        unit: None,
        shadow: None,
        kept: Vec::new(),
    };
    match previous {
        Some(i) => state.units[i] = entry,
        None => state.units.push(entry),
    }

    let cargo_path = app_dir.join("Cargo.toml");
    let mut doc: DocumentMut = std::fs::read_to_string(&cargo_path)?.parse()?;
    doc["dependencies"][crate_name.as_str()] = value(unit_dependency(&path, &crate_dir));
    std::fs::write(&cargo_path, doc.to_string())?;

    let glue = app_dir
        .join("src/units")
        .join(format!("{}.rs", ident(&name)));
    if !glue.exists() {
        let stub = if http {
            http_door::glue_rs(&crate_name)
        } else {
            glue_rs(&crate_name)
        };
        std::fs::write(&glue, stub)?;
    }
    let units = if http {
        http_door::units_rs(&state, false)
    } else {
        units_rs(&state)
    };
    let names: Vec<String> = state.units.iter().map(|unit| ident(&unit.name)).collect();
    let unit_names: Vec<&str> = names.iter().map(String::as_str).collect();
    let units = keep_helper_modules(
        &std::fs::read_to_string(app_dir.join("src/units/mod.rs")).unwrap_or_default(),
        &units,
        &unit_names,
    );
    std::fs::write(app_dir.join("src/units/mod.rs"), units)?;
    rustfmt(&app_dir.join("src/units/mod.rs"));
    state.save(&repo)?;
    let glue_pending = is_stub(&std::fs::read_to_string(&glue)?);
    let replay = if opts.check {
        Some(build_and_replay(&repo, &state)?)
    } else {
        None
    };
    Ok(WireOutcome {
        shadow: None,
        unit: name,
        crate_dir,
        commands,
        routes,
        switch,
        glue,
        glue_pending,
        gate,
        replay,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Unix only: Windows searches the parent's PATH after the child's, so cargo would be found.
    #[cfg(unix)]
    #[test]
    fn a_cargo_build_without_cargo_on_path_names_cargo_and_doctor() {
        // Issue #1585: it said only "running cargo: No such file or directory (os error 2)".
        let app_dir = Path::new("rust/app");
        let mut cmd = cargo_build_command(app_dir, None);
        // A folder that does not exist, not a removed or empty PATH: without PATH the child
        // searches the default /bin:/usr/bin, and an empty entry means the current folder, so a
        // system cargo could still start (review of #1849).
        let nowhere = std::env::temp_dir().join(format!("ra-no-cargo-{}", std::process::id()));
        assert!(!nowhere.exists());
        cmd.env("PATH", &nowhere);
        let err = build_binary(&mut cmd, app_dir).unwrap_err();
        let msg = format!("{err:#}");
        assert!(msg.starts_with("`cargo` not found on PATH"), "{msg}");
        assert!(msg.contains("rust-anything doctor"), "{msg}");
        assert!(!msg.contains("os error"), "{msg}");
        let fix = crate::gate::spawn_fix(&err).unwrap();
        assert!(
            fix.contains("`cargo`") && fix.contains("rust-anything doctor"),
            "{fix}"
        );
    }

    #[test]
    fn the_wire_hint_has_a_form_for_each_kind_of_app() {
        // Issue #1324: front-door and lift print these, so a copied command has every argument.
        let repo = Path::new("my app");
        let r = app::cli_path(repo);
        assert_eq!(
            wire_hint(repo, AppKind::Library, None),
            format!("rust-anything app wire {r} <unit crate>")
        );
        assert_eq!(
            wire_hint(repo, AppKind::Http, None),
            format!(
                "rust-anything app wire {r} <unit> --route {}",
                app::cli_arg("GET /path/{param}")
            )
        );
        // With no recorded command, the root command is wired under the app's own name.
        assert_eq!(
            wire_hint(repo, AppKind::Cli, Some("my cli")),
            format!(
                "rust-anything app wire {r} <unit> --command {}",
                app::cli_path("my cli")
            )
        );
        assert_eq!(
            wire_hint(repo, AppKind::Cli, None),
            format!("rust-anything app wire {r} <unit> --command <name>")
        );
    }

    #[test]
    fn helper_modules_are_read_the_way_rust_reads_them() {
        let generated = "mod alpha;\n\npub fn dispatch() {}\n";
        let existing = "mod alpha;\n\
            mod commented; // shared utilities\n\
            mod r#type;\n\
            /*\nmod obsolete;\n*/\n\
            // mod also_gone;\n\
            #[cfg(\n    test\n)]\nmod checks;\n\
            #[cfg(test)] mod inline;\n\
            /* a /* nested */ comment */ mod after_comment;\n\
            fn body() {\n    let x = 1; mod not_top_level;\n}\n";
        let kept = keep_helper_modules(existing, generated, &["alpha"]);
        for wanted in [
            "mod commented; // shared utilities",
            "mod r#type;",
            "#[cfg(\n    test\n)]\nmod checks;",
            "#[cfg(test)] mod inline;",
            "mod after_comment;",
        ] {
            assert!(kept.contains(wanted), "{wanted:?} missing from\n{kept}");
        }
        // Comments are not declarations, and a `mod` inside a function body is not a helper.
        for gone in ["obsolete", "also_gone", "not_top_level"] {
            assert!(!kept.contains(gone), "{gone} in\n{kept}");
        }
        // A raw identifier is the module it names: `r#alpha` is the unit's `alpha`.
        assert_eq!(
            keep_helper_modules("mod r#alpha;\n", generated, &["alpha"]),
            generated
        );
    }

    #[test]
    fn helper_modules_beside_the_glue_survive_a_rewrite_of_units_mod() {
        let generated = "//! Generated.\n\nuse std::process::ExitCode;\n\nmod alpha;\nmod beta;\n\npub fn dispatch(c: &str) -> Option<ExitCode> {\n    None\n}\n";
        let existing = "//! Old.\n\nmod alpha;\nmod beta;\nmod gone;\nmod helper;\n#[cfg(test)]\nmod checks;\npub(crate) mod shared;\n\n// mod commented;\npub fn dispatch() {}\n";
        let kept = keep_helper_modules(existing, generated, &["alpha", "beta"]);
        // The helpers come back, with their attributes; the unit modules are written once.
        for line in [
            "mod helper;",
            "#[cfg(test)]\nmod checks;",
            "pub(crate) mod shared;",
        ] {
            assert!(kept.contains(line), "{kept}");
        }
        assert_eq!(kept.matches("mod alpha;").count(), 1, "{kept}");
        assert!(!kept.contains("commented"), "{kept}");
        // They sit with the other declarations, before the code.
        assert!(kept.find("mod helper;").unwrap() < kept.find("pub fn dispatch").unwrap());
        // Nothing to keep: the generated text is unchanged.
        assert_eq!(
            keep_helper_modules("mod alpha;\n", generated, &["alpha"]),
            generated
        );
        // A module that is now a unit is the unit's, not a helper.
        assert_eq!(
            keep_helper_modules("mod beta;\n", generated, &["alpha", "beta"]),
            generated
        );
    }

    #[test]
    fn a_unit_with_a_python_module_is_linked_without_it() {
        let dir = std::env::temp_dir().join(format!("rust-anything-dep-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let dep = |cargo: &str| {
            std::fs::write(dir.join("Cargo.toml"), cargo).unwrap();
            unit_dependency("../x-rs", &dir).to_string()
        };
        let python = dep(
            "[package]\nname = \"x-rs\"\n\n[features]\ndefault = [\"python-module\"]\npython-module = []\n",
        );
        assert_eq!(python, "{ path = \"../x-rs\", default-features = false }");
        // A unit that has no such feature (Node, a hand-written crate) is linked as before.
        assert_eq!(
            dep("[package]\nname = \"x-rs\"\n"),
            "{ path = \"../x-rs\" }"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    fn case(args: &[&str], ok: bool) -> (Vec<String>, bool) {
        (args.iter().map(|a| a.to_string()).collect(), ok)
    }

    #[test]
    fn commands_and_flags_come_from_successful_cases() {
        let (commands, flags, note) = infer_cli(
            &[
                case(&["div", "7", "2"], true),
                case(&["show", "--json", "-v", "x"], true),
                case(&["show", "--width=3"], true),
                case(&["nope"], false),
                case(&["--help"], true),
            ],
            &[],
        );
        assert!(note.is_none(), "{note:?}");
        assert_eq!(commands, ["div", "show"]);
        let show = &flags["show"];
        assert!(!show["json"].takes_value);
        assert!(show["width"].takes_value);
        assert_eq!(show["short-v"].short, Some('v'));
        assert!(!flags.contains_key("div") || flags["div"].is_empty());
        let (none, root, note) = infer_cli(&[case(&["-n", "5", "file.txt"], true)], &[]);
        assert!(note.is_none(), "{note:?}");
        assert!(none.is_empty());
        assert!(root[""].contains_key("short-n"));
    }

    #[test]
    fn a_free_text_first_argument_is_not_a_command() {
        // `jp.py <expression>`: some expressions look like words, others do not.
        let (commands, flags, note) = infer_cli(
            &[
                case(&["foo"], true),
                case(&["bar"], true),
                case(&["foo.bar[0]"], true),
                case(&["--ast", "foo"], true),
                case(&["-f", "data.json", "a"], true),
            ],
            &[],
        );
        assert!(commands.is_empty(), "{commands:?}");
        assert!(flags[""].contains_key("ast"));
        assert!(flags[""].contains_key("short-f"));
        let note = note.expect("expected note when free_first drops word candidates");
        assert!(
            note.contains("`foo.bar[0]` is a free first argument"),
            "{note}"
        );
        assert!(note.contains("`bar`, `foo`"), "{note}");
        assert!(note.contains("--command bar --command foo"), "{note}");
    }

    #[test]
    fn explicit_commands_keep_subcommands_and_root_flags() {
        let explicit = vec!["check".to_string(), "fmt".to_string()];
        let (commands, flags, note) = infer_cli(
            &[
                case(&["data.csv", "--raw"], true),
                case(&["check", "--strict", "x"], true),
                case(&["fmt"], true),
            ],
            &explicit,
        );
        assert!(note.is_none(), "{note:?}");
        assert_eq!(commands, ["check", "fmt"]);
        assert!(flags[""].contains_key("raw"));
        assert!(flags["check"].contains_key("strict"));
        let cli = cli_rs("tool", &commands, &flags);
        assert!(cli.contains(".long(\"raw\")"), "{cli}");
        assert!(cli.contains("Command::new(\"check\")"), "{cli}");
        assert!(cli.contains("Command::new(\"fmt\")"), "{cli}");
    }

    #[test]
    fn free_first_argument_note_names_dropped_words() {
        let (commands, _, note) = infer_cli(
            &[
                case(&["data.csv"], true),
                case(&["check", "x"], true),
                case(&["fmt"], true),
            ],
            &[],
        );
        assert!(commands.is_empty(), "{commands:?}");
        assert_eq!(
            note.as_deref(),
            Some(
                "`data.csv` is a free first argument, so `check`, `fmt` are not treated as \
                 commands; pass `--command check --command fmt` if they are."
            )
        );
        let (_, _, singular) = infer_cli(
            &[case(&["data.csv"], true), case(&["check", "x"], true)],
            &[],
        );
        assert_eq!(
            singular.as_deref(),
            Some(
                "`data.csv` is a free first argument, so `check` is not treated as a command; \
                 pass `--command check` if it is."
            )
        );
    }

    fn wire_repo(tag: &str, commands: &[&str], crates: &[&str]) -> PathBuf {
        let repo = crate::app::temp_dir(tag).unwrap();
        let app = repo.join(APP_DIR);
        std::fs::create_dir_all(app.join("src/units")).unwrap();
        let state = State {
            schema: SCHEMA.to_string(),
            name: "tcli".to_string(),
            commands: commands.iter().map(|c| c.to_string()).collect(),
            units: Vec::new(),
            lifted: false,
            kind: AppKind::Cli,
            routes: Vec::new(),
            api: Vec::new(),
        };
        state.save(&repo).unwrap();
        std::fs::write(
            app.join("Cargo.toml"),
            "[package]\nname = \"tcli\"\n\n[dependencies]\n",
        )
        .unwrap();
        std::fs::write(app.join("src/units/mod.rs"), "").unwrap();
        std::fs::write(app.join("src/main.rs"), MAIN_RS).unwrap();
        for name in crates {
            let dir = repo.join("rust").join(name);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(
                dir.join("Cargo.toml"),
                format!("[package]\nname = \"{name}\"\n"),
            )
            .unwrap();
        }
        repo
    }

    fn wire_one(repo: &Path, unit: &str, command: &str) -> Result<WireOutcome> {
        wire(&WireOptions {
            repo,
            unit,
            commands: &[command.to_string()],
            routes: &[],
            skip_gate: true,
            check: false,
        })
    }

    fn blocks_while_locked(repo: &Path, f: impl FnOnce() + Send + 'static) -> bool {
        let lock = WireLock::take(&repo.canonical().unwrap()).unwrap();
        let (done_tx, done_rx) = std::sync::mpsc::channel();
        let worker = std::thread::spawn(move || {
            f();
            done_tx.send(()).unwrap();
        });
        let blocked = done_rx
            .recv_timeout(std::time::Duration::from_millis(150))
            .is_err();
        drop(lock);
        worker.join().unwrap();
        blocked
    }

    #[test]
    fn a_wire_before_the_front_door_exists_still_waits_for_the_lock() {
        let repo = crate::app::temp_dir("wire-lock-early").unwrap();
        let r = repo.clone();
        let blocked = blocks_while_locked(&repo, move || {
            let _ = wire(&WireOptions {
                repo: &r,
                unit: "u-rs",
                commands: &[],
                routes: &[],
                skip_gate: true,
                check: false,
            });
        });
        std::fs::remove_dir_all(&repo).unwrap();
        assert!(blocked, "the wire did not wait");
    }

    #[test]
    fn the_wire_lock_survives_a_cleaned_build_folder() {
        let repo = crate::app::temp_dir("wire-lock-clean").unwrap();
        std::fs::create_dir_all(repo.join(APP_DIR).join("target")).unwrap();
        let r = repo.canonical().unwrap();
        let blocked = blocks_while_locked(&repo, move || {
            let _ = std::fs::remove_dir_all(r.join(APP_DIR).join("target"));
            let _second = WireLock::take(&r).unwrap();
        });
        std::fs::remove_dir_all(&repo).unwrap();
        assert!(blocked, "a second wire took the lock");
    }

    #[test]
    fn a_lift_waits_for_a_running_wire() {
        let repo = crate::app::temp_dir("wire-lock-lift").unwrap();
        let r = repo.clone();
        let blocked = blocks_while_locked(&repo, move || {
            let _ = crate::lift::lift(&crate::lift::LiftOptions { repo: &r });
        });
        std::fs::remove_dir_all(&repo).unwrap();
        assert!(blocked, "the lift did not wait");
    }

    #[test]
    fn wires_running_at_once_all_land() {
        let units = ["u0-rs", "u1-rs", "u2-rs", "u3-rs", "u4-rs", "u5-rs"];
        let commands = ["c0", "c1", "c2", "c3", "c4", "c5"];
        let repo = wire_repo("wire-race", &commands, &units);
        std::thread::scope(|scope| {
            for (unit, command) in units.iter().zip(commands) {
                let repo = &repo;
                scope.spawn(move || wire_one(repo, unit, command).unwrap());
            }
        });
        let state = State::load(&repo).unwrap();
        let cargo = std::fs::read_to_string(repo.join(APP_DIR).join("Cargo.toml")).unwrap();
        let units_rs =
            std::fs::read_to_string(repo.join(APP_DIR).join("src/units/mod.rs")).unwrap();
        let _ = std::fs::remove_dir_all(&repo);
        let mut wired: Vec<&str> = state.units.iter().map(|u| u.crate_name.as_str()).collect();
        wired.sort();
        assert_eq!(wired, units, "{state:?}");
        for unit in units {
            assert!(cargo.contains(unit), "{unit} missing from\n{cargo}");
            let module = format!("mod {};", ident(unit.trim_end_matches("-rs")));
            assert!(
                units_rs.contains(&module),
                "{module} missing from\n{units_rs}"
            );
        }
    }

    #[test]
    fn two_crates_that_would_share_a_unit_name_are_refused() {
        for (first, second) in [("x", "x-rs"), ("foo-bar", "foo_bar")] {
            let repo = wire_repo("wire-names", &["a", "b"], &[first, second]);
            wire_one(&repo, first, "a").unwrap();
            let err = wire_one(&repo, second, "b").err().map(|e| e.to_string());
            let state = State::load(&repo).unwrap();
            let _ = std::fs::remove_dir_all(&repo);
            let err = err.unwrap_or_default();
            assert!(
                err.contains("rename one of the two crates"),
                "{second}: {err}"
            );
            assert_eq!(state.units.len(), 1, "{state:?}");
            assert_eq!(state.units[0].crate_name, first);
        }
    }

    #[test]
    fn names_are_valid_rust() {
        assert_eq!(package_name("My Tool"), "my-tool");
        assert_eq!(package_name("7zip"), "app-7zip");
        assert_eq!(ident("text-kit"), "text_kit");
        assert_eq!(ident("mod"), "unit_mod");
    }

    #[test]
    fn generated_fallback_matches_python_stems_case_insensitively() {
        let code = original_rs(&["Python.EXE".to_string()]);
        assert!(
            code.contains(".any(|candidate| name.eq_ignore_ascii_case(candidate))"),
            "{code}"
        );
        assert!(
            code.contains("var_os(\"PYTHONIOENCODING\").is_none()"),
            "{code}"
        );
    }

    #[test]
    fn units_route_commands_behind_kill_switches() {
        let mut state = State {
            schema: SCHEMA.to_string(),
            name: "tcli".to_string(),
            commands: vec!["div".into(), "words".into()],
            units: Vec::new(),
            lifted: false,
            kind: AppKind::Cli,
            routes: Vec::new(),
            api: Vec::new(),
        };
        assert!(units_rs(&state).contains("None"));
        state.units.push(WiredUnit {
            name: "wordcount".into(),
            crate_name: "wordcount-rs".into(),
            path: "../wordcount-rs".into(),
            commands: vec!["words".into()],
            routes: Vec::new(),
            switch: "RUST_ANYTHING_UNIT_WORDCOUNT".into(),
            unit: None,
            shadow: None,
            kept: Vec::new(),
        });
        let code = units_rs(&state);
        assert!(code.contains("mod wordcount;"), "{code}");
        assert!(
            code.contains(
                "\"words\" if !sent_to_original(\"WORDCOUNT\") => Some(wordcount::run(command, matches)),"
            ),
            "{code}"
        );
    }

    #[test]
    fn front_door_saves_explicit_commands_and_emits_free_first_note() {
        let setup = |tag: &str| {
            let repo = crate::app::temp_dir(tag).unwrap();
            let cases = app::cases_dir(&repo);
            std::fs::create_dir_all(&cases).unwrap();
            let config = app::Config::new("tool");
            std::fs::write(
                cases.join(app::CONFIG_FILE),
                serde_json::to_string_pretty(&config).unwrap(),
            )
            .unwrap();
            for (i, args) in [&["data.csv"][..], &["check", "x"][..], &["fmt"][..]]
                .into_iter()
                .enumerate()
            {
                let mut doc = toml_edit::DocumentMut::new();
                doc["bin"]["name"] = toml_edit::value("tool");
                let mut arr = toml_edit::Array::new();
                for a in args {
                    arr.push(*a);
                }
                doc["args"] = toml_edit::value(arr);
                doc["status"] = toml_edit::value("success");
                std::fs::write(cases.join(format!("case-{i}.toml")), doc.to_string()).unwrap();
            }
            repo
        };

        let inferred_repo = setup("fd-free-note");
        let inferred = front_door(&FrontDoorOptions {
            repo: &inferred_repo,
            library: false,
            check: false,
            commands: &[],
        })
        .unwrap();
        assert!(inferred.commands.is_empty());
        assert_eq!(
            inferred.notes,
            vec![
                "`data.csv` is a free first argument, so `check`, `fmt` are not treated as \
                 commands; pass `--command check --command fmt` if they are."
                    .to_string()
            ]
        );
        std::fs::remove_dir_all(&inferred_repo).unwrap();

        let explicit_repo = setup("fd-explicit-cmds");
        let explicit = front_door(&FrontDoorOptions {
            repo: &explicit_repo,
            library: false,
            check: false,
            commands: &["check".to_string(), "fmt".to_string()],
        })
        .unwrap();
        assert!(explicit.notes.is_empty(), "{:?}", explicit.notes);
        assert_eq!(explicit.commands, ["check", "fmt"]);
        let saved = State::load(&explicit_repo).unwrap();
        assert_eq!(saved.commands, ["check", "fmt"]);
        std::fs::remove_dir_all(&explicit_repo).unwrap();
    }
}
