//! `record --from-tests -- <test command>`: runs the original's own test suite and keeps every
//! call it makes to the unit's exported functions as recorded inputs, so the cases cover what
//! the project's authors thought worth testing, not only generated values.
//!
//! TS/JS: test runners (Jest, Vitest, ts-jest) load sources through their own module systems, so
//! no Node hook sees the calls. The unit's files get a few lines appended for the run instead,
//! wrapping each exported function declaration, and are restored from a backup afterwards (also
//! at the start of the next run, if a run was killed and the file was not edited since).
//! Python: an import hook on `PYTHONPATH` wraps the functions when their module loads; no file
//! changes. Ruby: a `TracePoint` loaded with `RUBYOPT` sees each call to the unit's module
//! functions (RSpec, Minitest, any runner); no file changes. Go: `-overlay` in `GOFLAGS` builds
//! copies of the unit's files that record each call; no file changes.
//!
//! Each captured call keeps where it came from as `from`: the test's name when the runner says
//! it (Jest and Vitest `expect.getState()`, pytest's `PYTEST_CURRENT_TEST`, RSpec's current
//! example, a unittest or Minitest `test_` method) and the test file and line that made the call.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
#[cfg(test)]
use std::process::Command;

use anyhow::{Context, Result, bail};
use serde_json::Value;

use crate::bridge::Manifest;
use crate::lang::Lang;
use crate::walk::Canonical;

/// Captured calls kept per function: enough to cover a test suite, small enough to record.
const PER_FUNCTION: usize = 1000;

/// A stable hash of one captured line, used to recognise a repeat without keeping the line.
fn seen_key(line: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in line.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// A deterministic 64-bit hash of a function name, so a capture is reproducible: the same run keeps
/// the same sample.
fn seed_of(name: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in name.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

fn splitmix64(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The distinct calls kept for one function: a reservoir over the whole run, not the first
/// `PER_FUNCTION`. Keeping the first N records one data source when a workload walks them in order
/// (issue #1071: 1,000 calls, all from one source, caught 0 of 12 planted bugs).
struct Reservoir {
    seed: u64,
    seen: u64,
    slots: Vec<String>,
}

impl Reservoir {
    fn new(name: &str) -> Self {
        Self {
            seed: seed_of(name),
            seen: 0,
            slots: Vec::new(),
        }
    }

    fn offer(&mut self, line: &str) {
        self.seen += 1;
        if self.slots.len() < PER_FUNCTION {
            self.slots.push(line.to_string());
            return;
        }
        // The `seen`-th call replaces a random slot with probability `PER_FUNCTION / seen`.
        let pick = splitmix64(self.seed ^ self.seen) % self.seen;
        if (pick as usize) < PER_FUNCTION {
            self.slots[pick as usize] = line.to_string();
        }
    }
}
pub const TEST_INPUTS: &str = "test-inputs.jsonl";
pub const MAX_BYTES_ENV: &str = "RUST_ANYTHING_CAPTURE_MAX_BYTES";
const DEFAULT_MAX_BYTES: u64 = 1024 * 1024 * 1024;
const MAX_SEEN_PER_FN: usize = 100_000;
const MAX_SEEN_BYTES: usize = 64 * 1024 * 1024;
const BACKUP: &str = ".rust-anything-backup";
/// Why `record --sandbox` refuses `--from-tests`, naming the two as the caller spells them:
/// `--sandbox` and `--from-tests` on the command line, `sandbox` and `test_command` for the MCP tool.
pub fn not_sandboxed(sandbox: &str, from_tests: &str) -> String {
    format!(
        "`{sandbox}` does not combine with `{from_tests}`: the project's own test suite would run \
         outside the sandbox (and TS/JS capture edits the unit's files for the run). Use one or \
         the other"
    )
}

fn parse_max_bytes(raw: Option<&str>) -> u64 {
    raw.and_then(|s| s.trim().parse::<u64>().ok())
        .filter(|&n| n > 0)
        .unwrap_or(DEFAULT_MAX_BYTES)
}

pub fn format_bytes(bytes: u64) -> String {
    const KIB: u64 = 1024;
    const MIB: u64 = KIB * 1024;
    const GIB: u64 = MIB * 1024;
    if bytes >= GIB && bytes.is_multiple_of(GIB) {
        format!("{} GiB", bytes / GIB)
    } else if bytes >= MIB && bytes.is_multiple_of(MIB) {
        format!("{} MiB", bytes / MIB)
    } else if bytes >= KIB && bytes.is_multiple_of(KIB) {
        format!("{} KiB", bytes / KIB)
    } else {
        format!("{bytes} B")
    }
}

#[derive(Debug)]
pub struct Capture {
    /// The captured inputs, one `{"fn", "args"}` per line (with `"kwargs"` for Python arguments
    /// passed by keyword), in the `--inputs` format.
    pub inputs: PathBuf,
    pub per_function: BTreeMap<String, usize>,
    /// Exports the capture cannot see (not a function declaration), with why.
    pub skipped: Vec<String>,
    pub tests_passed: bool,
    /// Present when the raw capture file hit its byte cap before the tests finished.
    pub stopped_at_bytes: Option<u64>,
}

impl Capture {
    pub fn capped_notice(&self) -> Option<String> {
        self.stopped_at_bytes.map(|b| {
            format!(
                "capture stopped at {}: later calls were not sampled",
                format_bytes(b)
            )
        })
    }
}

#[cfg_attr(not(test), expect(dead_code))]
#[derive(Debug, Default)]
struct RawStats {
    lines: usize,
    bytes: u64,
}

static NEXT_RUN_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn next_run_id() -> String {
    let seq = NEXT_RUN_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    format!("{}-{seq}", std::process::id())
}

struct RemoveFileOnDrop(Option<PathBuf>);

impl RemoveFileOnDrop {
    fn new(path: PathBuf) -> Self {
        Self(Some(path))
    }

    fn disarm(&mut self) {
        self.0 = None;
    }
}

impl Drop for RemoveFileOnDrop {
    fn drop(&mut self) {
        if let Some(path) = self.0.take() {
            let _ = std::fs::remove_file(path);
        }
    }
}

struct RemoveDirOnDrop(PathBuf);

impl Drop for RemoveDirOnDrop {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Removes temporary per-run input files created under `<crate>/target/from-tests` when dropped.
pub struct RunInputsGuard {
    scope: PathBuf,
    paths: Vec<PathBuf>,
}

impl RunInputsGuard {
    pub fn new(crate_dir: &Path) -> Self {
        Self {
            scope: crate_dir.join("target").join("from-tests"),
            paths: Vec::new(),
        }
    }

    pub fn track(&mut self, path: &Path) {
        if path.starts_with(&self.scope) && !self.paths.iter().any(|p| p == path) {
            self.paths.push(path.to_path_buf());
        }
    }
}

impl Drop for RunInputsGuard {
    fn drop(&mut self) {
        for path in &self.paths {
            let _ = std::fs::remove_file(path);
        }
    }
}

/// Atomically publishes `from` (when it still exists) to `<crate>/test-inputs.jsonl` so callers
/// holding the recording lock leave the crate's visible `test-inputs.jsonl` matching their run.
pub fn publish_test_inputs(crate_dir: &Path, from: &Path) -> Result<()> {
    let text =
        std::fs::read_to_string(from).with_context(|| format!("reading {}", from.display()))?;
    write_test_inputs_atomic(crate_dir, &text, &next_run_id())
}

fn write_test_inputs_atomic(crate_dir: &Path, contents: &str, run_id: &str) -> Result<()> {
    let dest = crate_dir.join(TEST_INPUTS);
    let tmp = crate_dir.join(format!(".{TEST_INPUTS}.{run_id}.tmp"));
    let _tmp_guard = RemoveFileOnDrop::new(tmp.clone());
    std::fs::write(&tmp, contents).with_context(|| format!("writing {}", tmp.display()))?;
    std::fs::rename(&tmp, &dest)
        .with_context(|| format!("replacing {} with {}", dest.display(), tmp.display()))?;
    Ok(())
}

pub fn capture(crate_dir: &Path, command: &[String]) -> Result<Capture> {
    let max_bytes = parse_max_bytes(std::env::var(MAX_BYTES_ENV).ok().as_deref());
    let (capture, _) = capture_with_max_bytes(crate_dir, command, max_bytes)?;
    Ok(capture)
}

fn capture_with_max_bytes(
    crate_dir: &Path,
    command: &[String],
    max_bytes: u64,
) -> Result<(Capture, RawStats)> {
    let max_bytes = max_bytes.max(1);
    let m = Manifest::load(crate_dir)?;
    let Some((program, args)) = command.split_first() else {
        bail!("--from-tests needs the test command after `--`, e.g. `-- npx jest`");
    };
    let run_id = next_run_id();
    let run_dir = crate_dir.join("target").join("from-tests");
    std::fs::create_dir_all(&run_dir).with_context(|| format!("creating {}", run_dir.display()))?;
    let raw = std::path::absolute(run_dir.join(format!("test-calls.{run_id}.raw.jsonl")))?;
    let _ = std::fs::remove_file(&raw);
    let _raw_guard = RemoveFileOnDrop::new(raw.clone());
    let mut cmd = crate::process::command(program);
    cmd.args(args)
        .current_dir(&m.root)
        .stdout(std::io::stderr())
        .env("RUST_ANYTHING_CAPTURE", &raw)
        .env(MAX_BYTES_ENV, max_bytes.to_string())
        .env("CI", "1");
    let mut skipped = Vec::new();
    let mut _hook_guard = None;
    let mut _ruby_guard = None;
    let status = match m.language {
        Lang::Ts => {
            let guard = instrument_js(&m, &mut skipped)?;
            let status = crate::process::status(&mut cmd, crate::process::TESTS);
            drop(guard);
            status
        }
        Lang::Python => {
            let hook = run_dir.join(format!("hook-{run_id}"));
            std::fs::create_dir_all(&hook)?;
            _hook_guard = Some(RemoveDirOnDrop(hook.clone()));
            std::fs::write(hook.join("sitecustomize.py"), python_hook())?;
            let mut want: BTreeMap<String, Vec<String>> = BTreeMap::new();
            for f in &m.exports {
                let path = m.root.join(&f.file).canonical()?;
                want.entry(path.to_string_lossy().into_owned())
                    .or_default()
                    .push(f.name.clone());
            }
            let path = std::env::join_paths(
                std::iter::once(std::path::absolute(&hook)?).chain(
                    std::env::var_os("PYTHONPATH")
                        .map(|p| std::env::split_paths(&p).collect::<Vec<_>>())
                        .unwrap_or_default(),
                ),
            )?;
            cmd.env("PYTHONPATH", path)
                .env("RUST_ANYTHING_CAPTURE_FUNCS", serde_json::to_string(&want)?)
                .env("PYTHONDONTWRITEBYTECODE", "1");
            crate::process::status(&mut cmd, crate::process::TESTS)
        }
        Lang::Ruby => {
            let hook = run_dir.join(format!("hook-{run_id}"));
            std::fs::create_dir_all(&hook)?;
            _ruby_guard = Some(RemoveDirOnDrop(hook.clone()));
            std::fs::write(hook.join(format!("{RUBY_HOOK}.rb")), ruby_hook())?;
            let mut targets: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
            for (name, place) in crate::codegen_ruby::targets(&m)
                .as_object()
                .into_iter()
                .flatten()
            {
                if let (Some(recv), Some(method)) = (place[0].as_str(), place[1].as_str()) {
                    targets
                        .entry(recv.to_string())
                        .or_default()
                        .insert(method.to_string(), name.clone());
                }
            }
            let mut files = Vec::new();
            for f in &m.exports {
                files.push(
                    m.root
                        .join(&f.file)
                        .canonical()?
                        .to_string_lossy()
                        .into_owned(),
                );
            }
            let want = serde_json::json!({ "targets": targets, "files": files });
            let lib = std::env::join_paths(
                std::iter::once(std::path::absolute(&hook)?).chain(
                    std::env::var_os("RUBYLIB")
                        .map(|p| std::env::split_paths(&p).collect::<Vec<_>>())
                        .unwrap_or_default(),
                ),
            )?;
            let opt = match std::env::var("RUBYOPT") {
                Ok(rest) if !rest.trim().is_empty() => format!("-r{RUBY_HOOK} {rest}"),
                _ => format!("-r{RUBY_HOOK}"),
            };
            cmd.env("RUBYLIB", lib)
                .env("RUBYOPT", opt)
                .env("RUST_ANYTHING_CAPTURE_FUNCS", serde_json::to_string(&want)?);
            crate::process::status(&mut cmd, crate::process::TESTS)
        }
        Lang::Go => {
            let hook = run_dir.join(format!("hook-{run_id}"));
            std::fs::create_dir_all(&hook)?;
            _hook_guard = Some(RemoveDirOnDrop(hook.clone()));
            let overlay = go_overlay(&m, &std::path::absolute(&hook)?, &mut skipped)?;
            let overlay = overlay.to_string_lossy();
            if overlay.chars().any(char::is_whitespace) {
                bail!(
                    "Go capture passes its overlay in GOFLAGS, which cannot hold a path with a \
                     space: {overlay}"
                );
            }
            let flags = match std::env::var("GOFLAGS") {
                Ok(rest) if !rest.trim().is_empty() => {
                    format!("{rest} -overlay={overlay} -count=1")
                }
                _ => format!("-overlay={overlay} -count=1"),
            };
            cmd.env("GOFLAGS", flags).env("PWD", &m.root);
            crate::process::status(&mut cmd, crate::process::TESTS)
        }
        other => bail!(
            "--from-tests captures TS/JS, Python, Ruby and Go test suites; this unit is {}",
            other.name()
        ),
    }
    .with_context(|| format!("running `{}`", command.join(" ")))?;

    // Read the capture line by line: a long run writes one line per call, and loading a million of
    // them at once is gigabytes (review of #1104). `seen` holds a hash of each distinct line rather
    // than the line itself, so the de-duplication set stays 8 bytes per call.
    let exported: HashSet<&str> = m.exports.iter().map(|f| f.name.as_str()).collect();
    let mut seen: HashSet<u64> = HashSet::new();
    let mut reservoirs: BTreeMap<String, Reservoir> = BTreeMap::new();
    let mut raw_lines = 0usize;
    let mut capped = false;
    {
        let reader: Box<dyn std::io::BufRead> = match std::fs::File::open(&raw) {
            Ok(file) => Box::new(std::io::BufReader::new(file)),
            // The run wrote nothing: no calls to sample.
            Err(_) => Box::new(std::io::BufReader::new(std::io::empty())),
        };
        for line in std::io::BufRead::lines(reader) {
            // A line that is not UTF-8 is skipped: `read_line` has already consumed it. Any other read
            // error ends the capture: `Lines` would keep returning the same failure, and a half-read
            // file is not a sample (review of #1104).
            let line = match line {
                Ok(line) => line,
                Err(e) if e.kind() == std::io::ErrorKind::InvalidData => continue,
                Err(_) => break,
            };
            let line = line.as_str();
            let Ok(call) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            if call.get("__ra_capped").and_then(Value::as_bool) == Some(true) {
                capped = true;
                continue;
            }
            raw_lines += 1;
            let Some(name) = call["fn"].as_str() else {
                continue;
            };
            if !exported.contains(name)
                || !call["args"].is_array()
                || !seen.insert(seen_key(&call_key(&call, line)))
            {
                continue;
            }
            reservoirs
                .entry(name.to_string())
                .or_insert_with(|| Reservoir::new(name))
                .offer(line);
        }
    }
    let raw_bytes = std::fs::metadata(&raw).map(|m| m.len()).unwrap_or(0);
    if raw_bytes >= max_bytes {
        capped = true;
    }
    // Sorted by function name, so the file does not depend on the order the capture wrote them.
    let mut out = String::new();
    let mut per_function: BTreeMap<String, usize> = BTreeMap::new();
    for (name, reservoir) in reservoirs {
        per_function.insert(name, reservoir.slots.len());
        for line in reservoir.slots {
            out.push_str(&line);
            out.push('\n');
        }
    }
    let inputs = run_dir.join(format!("test-inputs.{run_id}.jsonl"));
    let mut inputs_guard = RemoveFileOnDrop::new(inputs.clone());
    std::fs::write(&inputs, out).with_context(|| format!("writing {}", inputs.display()))?;
    inputs_guard.disarm();
    Ok((
        Capture {
            inputs,
            per_function,
            skipped,
            tests_passed: status.success(),
            stopped_at_bytes: capped.then_some(max_bytes),
        },
        RawStats {
            lines: raw_lines,
            bytes: raw_bytes,
        },
    ))
}

/// A captured call without where it came from: two tests that make the same call are one.
fn call_key(call: &Value, line: &str) -> String {
    match call.get(crate::recording::FROM) {
        Some(_) => {
            let mut bare = call.clone();
            if let Some(map) = bare.as_object_mut() {
                map.remove(crate::recording::FROM);
            }
            bare.to_string()
        }
        None => line.to_string(),
    }
}

/// The inputs file `record` takes: the captured calls, after `own` inputs when there are some.
/// The `own` lines keep their file and line as `from`, since `record` reads them from another
/// file.
pub fn with_own_inputs(crate_dir: &Path, own: Option<&Path>, captured: &Path) -> Result<PathBuf> {
    let Some(own) = own else {
        return Ok(captured.to_path_buf());
    };
    let raw = std::fs::read_to_string(own).with_context(|| format!("reading {}", own.display()))?;
    let mut text = String::with_capacity(raw.len());
    for (i, line) in crate::lang::without_bom(&raw).lines().enumerate() {
        if line.trim().is_empty() {
            text.push_str(line);
        } else {
            let from = serde_json::json!({
                "source": "inputs",
                "file": own.display().to_string(),
                "line": i + 1,
            });
            text.push_str(&crate::recording::with_from(line, &from));
        }
        text.push('\n');
    }
    text += &std::fs::read_to_string(captured)?;
    let run_dir = crate_dir.join("target").join("from-tests");
    std::fs::create_dir_all(&run_dir)?;
    let combined = run_dir.join(format!("record-inputs.{}.jsonl", next_run_id()));
    let mut combined_guard = RemoveFileOnDrop::new(combined.clone());
    std::fs::write(&combined, text)?;
    combined_guard.disarm();
    Ok(combined)
}

/// Restores the instrumented files when dropped, then lets go of their capture locks.
struct Restore {
    files: Vec<PathBuf>,
    _locks: Vec<std::fs::File>,
}

impl Drop for Restore {
    fn drop(&mut self) {
        for file in &self.files {
            if let Err(e) = restore(file) {
                eprintln!("{e:#}");
            }
        }
    }
}

fn backup_of(file: &Path) -> PathBuf {
    let mut name = file.as_os_str().to_owned();
    name.push(BACKUP);
    PathBuf::from(name)
}

/// Waits for, then holds, the capture lock of one source file: two captures (two MCP calls, two
/// terminals) of units that share the file take turns instead of backing up each other's
/// capture block.
fn lock_source(file: &Path) -> Result<std::fs::File> {
    use sha2::{Digest, Sha256};
    let file = std::path::absolute(file)?;
    let file = file.canonicalize().unwrap_or(file);
    let hash = Sha256::digest(file.as_os_str().as_encoded_bytes());
    let hex: String = hash.iter().take(16).map(|b| format!("{b:02x}")).collect();
    let path = std::env::temp_dir().join(format!("rust-anything-from-tests-{hex}.lock"));
    let lock = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&path)
        .with_context(|| format!("opening {}", path.display()))?;
    lock.lock()
        .with_context(|| format!("locking {}", path.display()))?;
    Ok(lock)
}

fn is_ts(file: &Path) -> bool {
    file.extension()
        .is_some_and(|e| e == "ts" || e == "tsx" || e == "mts")
}

/// `text` with the capture `block` appended and, for TypeScript, type checking off (after a
/// `#!` line, which must stay first).
fn instrumented(text: &str, ts: bool, block: &str) -> String {
    let split = if text.starts_with("#!") {
        text.find('\n').map_or(text.len(), |i| i + 1)
    } else {
        0
    };
    let (shebang, rest) = text.split_at(split);
    format!(
        "{shebang}{}{rest}\n{block}",
        if ts { "// @ts-nocheck\n" } else { "" }
    )
}

/// Puts back the copy a capture took (this run's, or a killed run's) when the file is still that
/// copy with the capture block; a file edited since keeps the edits, and the stale copy goes.
fn restore(file: &Path) -> Result<()> {
    let backup = backup_of(file);
    let Ok(saved) = std::fs::read_to_string(&backup) else {
        return Ok(());
    };
    let current = std::fs::read_to_string(file).unwrap_or_default();
    let block = current.rfind(CAPTURE_HEAD).map(|at| &current[at..]);
    if block.is_some_and(|block| {
        block.ends_with(CAPTURE_TAIL) && instrumented(&saved, is_ts(file), block) == current
    }) {
        crate::setup::write(file, &saved)
            .with_context(|| format!("restoring {}", file.display()))?;
    } else if block.is_some() {
        bail!(
            "{} still has the capture block of a `record --from-tests` run that was stopped, and \
             was edited since: remove the block (the file as it was before that run is {}), then \
             run again",
            file.display(),
            backup.display()
        );
    }
    std::fs::remove_file(&backup).with_context(|| format!("removing {}", backup.display()))
}

/// Whether `source` declares a top-level function with a body named `name`. Only such a binding
/// can be reassigned at the end of the module. A comment, a named function expression or a
/// `declare function` is not a declaration this hook can wrap.
fn top_level_function_declaration(source: &str, file: &str, name: &str) -> bool {
    use oxc_allocator::Allocator;
    use oxc_ast::ast::{Declaration, ExportDefaultDeclarationKind, Statement};
    use oxc_parser::Parser;
    use oxc_span::SourceType;
    let source_type = SourceType::from_path(file).unwrap_or_else(|_| SourceType::ts());
    let allocator = Allocator::default();
    let ret = Parser::new(&allocator, source, source_type).parse();
    ret.program.body.iter().any(|statement| {
        let function = match statement {
            Statement::FunctionDeclaration(function) => Some(function),
            Statement::ExportDeclaration(export) => match &export.declaration {
                Declaration::FunctionDeclaration(function) => Some(function),
                _ => None,
            },
            Statement::ExportDefaultDeclaration(export) => match &export.declaration {
                ExportDefaultDeclarationKind::FunctionDeclaration(function) => Some(function),
                _ => None,
            },
            _ => None,
        };
        function.is_some_and(|function| {
            function.body.is_some()
                && function
                    .id
                    .as_ref()
                    .is_some_and(|id| id.name.as_str() == name)
        })
    })
}

fn instrument_js(m: &Manifest, skipped: &mut Vec<String>) -> Result<Restore> {
    let mut by_file: BTreeMap<PathBuf, (&str, Vec<&str>)> = BTreeMap::new();
    for f in &m.exports {
        let path = std::path::absolute(m.root.join(&f.file))?;
        let key = path.canonicalize().unwrap_or(path);
        by_file
            .entry(key)
            .or_insert((&f.file, Vec::new()))
            .1
            .push(&f.name);
    }
    let mut guard = Restore {
        files: Vec::new(),
        _locks: Vec::new(),
    };
    let capture = JS_CAPTURE
        .replace("__CODEC__", &js_codec())
        .replace("__MAX_SEEN__", &MAX_SEEN_PER_FN.to_string())
        .replace("__MAX_SEEN_BYTES__", &MAX_SEEN_BYTES.to_string())
        .replace("__DEFAULT_CAP__", &DEFAULT_MAX_BYTES.to_string());
    for (file, names) in by_file.into_values() {
        let path = m.root.join(file);
        guard._locks.push(lock_source(&path)?);
        restore(&path)?;
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("reading {}", path.display()))?;
        if text.contains(CAPTURE_HEAD) {
            bail!(
                "{} still has the capture block of a `record --from-tests` run that was stopped: \
                 remove it, then run again",
                path.display()
            );
        }
        let wrappable: Vec<&str> = names
            .into_iter()
            .filter(|name| {
                let declared = top_level_function_declaration(&text, file, name);
                if !declared {
                    skipped.push(format!(
                        "{name} ({file}): not a function declaration, so its binding cannot be wrapped"
                    ));
                }
                declared
            })
            .collect();
        if wrappable.is_empty() {
            continue;
        }
        std::fs::copy(&path, backup_of(&path))
            .with_context(|| format!("backing up {}", path.display()))?;
        guard.files.push(path.clone());
        let wraps: String = wrappable
            .iter()
            .map(|n| format!("  {n} = __raWrap('{n}', {n})\n"))
            .collect();
        let instrumented = instrumented(&text, is_ts(&path), &capture.replace("__WRAPS__", &wraps));
        crate::setup::write(&path, &instrumented)
            .with_context(|| format!("instrumenting {}", path.display()))?;
    }
    Ok(guard)
}

/// The first and the last line of the capture block.
const CAPTURE_HEAD: &str = "// rust-anything record --from-tests: removed when the tests finish.\n";
const CAPTURE_TAIL: &str = "/* c8 ignore stop */\n";

const JS_CAPTURE: &str = r#"// rust-anything record --from-tests: removed when the tests finish.
/* c8 ignore start */
/* istanbul ignore next */
{
  const __raFs = globalThis.process?.getBuiltinModule?.('node:fs')
  const __raOut = globalThis.process?.env?.RUST_ANYTHING_CAPTURE
  const __raMaxSeen = __MAX_SEEN__
  const __raMaxSeenBytes = __MAX_SEEN_BYTES__
  const __raState = (() => {
    const key = globalThis.Symbol.for('rust-anything.capture')
    const cur = globalThis[key]
    if (cur && cur.out === __raOut) return cur
    const rawCap = globalThis.Number(globalThis.process?.env?.RUST_ANYTHING_CAPTURE_MAX_BYTES)
    const cap = globalThis.Number.isFinite(rawCap) && rawCap > 0 ? rawCap : __DEFAULT_CAP__
    const next = { out: __raOut, fd: null, cap, capped: false, seen: new globalThis.Map(), seenBytes: 0 }
    if (globalThis.process?.once) {
      globalThis.process.once('exit', () => {
        if (next.fd !== null) {
          try { __raFs?.closeSync(next.fd) } catch {}
          next.fd = null
        }
      })
    }
    globalThis[key] = next
    return next
  })()
  const __raOpen = () => {
    if (__raState.fd === null) __raState.fd = __raFs.openSync(__raOut, 'a')
    return __raState.fd
  }
  // The built-in name of a typed array, which a subclass cannot change.
  const __raTypedName = globalThis.Object.getOwnPropertyDescriptor(globalThis.Object.getPrototypeOf(globalThis.Uint8Array.prototype), globalThis.Symbol.toStringTag).get
__CODEC__
  const __raFrom = () => {
    const from = { source: 'tests' }
    try {
      const state = globalThis.expect?.getState?.()
      if (state && typeof state.currentTestName === 'string' && state.currentTestName) from.test = state.currentTestName
      const cwd = globalThis.process?.cwd?.() ?? ''
      let self = null
      let fallback = null
      for (const frame of globalThis.String(new globalThis.Error().stack ?? '').split('\n')) {
        const m = /((?:file:\/\/)?(?:\/|[A-Za-z]:[\\/])[^():]*):(\d+):\d+\)?\s*$/.exec(frame)
        if (!m) continue
        const file = m[1].replace(/^file:\/\//, '')
        if (self === null) {
          self = file
          continue
        }
        if (file === self || file.includes('node_modules')) continue
        const rel = cwd && file.startsWith(cwd + '/') ? file.slice(cwd.length + 1) : file
        const at = { file: rel, line: globalThis.Number(m[2]) }
        if (/(^|[\\/._-])(test|spec)s?([\\/._-]|$)|__tests__/.test(rel)) {
          fallback = at
          break
        }
        if (fallback === null) fallback = at
      }
      if (fallback !== null) {
        from.file = fallback.file
        from.line = fallback.line
      }
    } catch {}
    return from
  }
  const __raWrap = (name, orig) => {
    if (!__raFs || !__raOut || typeof orig !== 'function') return orig
    const wrapped = function (...args) {
      if (!__raState.capped) {
        try {
          const call = { fn: name, args: globalThis.Array.from(args, a => __raEnc(a)) }
          const key = globalThis.JSON.stringify(call)
          let seen = __raState.seen.get(name)
          if (!seen) {
            seen = new globalThis.Set()
            __raState.seen.set(name, seen)
          }
          if (!seen.has(key)) {
            const line = globalThis.JSON.stringify({ ...call, from: __raFrom() })
            const buf = globalThis.Buffer.from(line + '\n', 'utf8')
            if (seen.size < __raMaxSeen && __raState.seenBytes < __raMaxSeenBytes) {
              seen.add(key)
              __raState.seenBytes += buf.length
            }
            const fd = __raOpen()
            if (__raFs.fstatSync(fd).size + buf.length > __raState.cap) {
              __raState.capped = true
              __raFs.writeSync(fd, '{"__ra_capped":true}\n')
            } else {
              __raFs.writeSync(fd, buf)
            }
          }
        } catch {}
      }
      return new.target ? globalThis.Reflect.construct(orig, args, new.target) : orig.apply(this, args)
    }
    if (typeof exports === 'object' && exports !== null) {
      for (const key of [name, 'default']) if (exports[key] === orig) exports[key] = wrapped
    }
    return wrapped
  }
__WRAPS__}
/* c8 ignore stop */
"#;

/// What the capture hook changes in the `enc` of `CODEC_JS`: a value `dec` cannot give back
/// throws, so the call is left out. That is a function, symbol, cycle or Error, an
/// object `dec` would rebuild as a plain one although it is not (a `URL`, an `ArrayBuffer`, a
/// boxed string, anything with `toJSON`, or a RegExp, Error, Map, Set or Date from another
/// realm), and a typed array keeps its built-in kind (a subclass is not a global `dec` can find).
/// Array holes stay `undefined`, as `JSON.stringify` saw them before. A class instance is still
/// captured as its own fields, as before.
const JS_CAPTURE_ENC: &[(&str, &str)] = &[
    ("return { $function: v.name }", NOT_DATA),
    ("'$function' in plain", "false"),
    ("return { $symbol: String(v.description) }", NOT_DATA),
    ("return { $cycle: true }", NOT_DATA),
    ("return { $error: v.message }", NOT_DATA),
    (
        "if (Array.isArray(v)) return v.map(x => enc(x, next))",
        "if (Array.isArray(v)) return Array.from(v, x => enc(x, next))",
    ),
    ("kind: v.constructor.name,", "kind: __raTypedName.call(v),"),
    (
        "const plain = Object.fromEntries(",
        "if (Object.prototype.toString.call(v) !== '[object Object]' || typeof v.toJSON === 'function') throw new Error('not data')\n  const plain = Object.fromEntries(",
    ),
];

const NOT_DATA: &str = "throw new Error('not data')";

/// The `enc` of `CODEC_JS`, which `record` uses, for the capture hook, changed as
/// `JS_CAPTURE_ENC` says. It runs inside the user's module: its names take a `__ra` prefix so
/// they cannot shadow a wrapped function of the same name, and the built-ins it uses are read
/// from `globalThis` so the module's own names cannot shadow them. Strings and comments are left
/// as they are.
fn js_codec() -> String {
    let codec = crate::harness::CODEC_JS;
    let end = codec.find("\nconst dec = ").unwrap_or(codec.len());
    let enc = JS_CAPTURE_ENC
        .iter()
        .fold(codec[..end].to_string(), |enc, (from, to)| {
            enc.replace(from, to)
        });
    js_names()
        .replace_all(&enc, |c: &regex::Captures| {
            match c.get(1).map(|m| m.as_str()) {
                None => c[0].to_string(),
                Some("enc") => "__raEnc".to_string(),
                Some("MARKERS") => "__raMarkers".to_string(),
                Some("looksLikeMarker") => "__raLooksLikeMarker".to_string(),
                Some(global) => format!("globalThis.{global}"),
            }
        })
        .into_owned()
}

/// The built-ins the codec uses.
const JS_GLOBALS: &str =
    "Array|ArrayBuffer|Buffer|DataView|Date|Error|Map|Number|Object|RegExp|Set|String|Uint8Array";

/// The codec's own names and the built-ins it uses, outside strings and `//` comments (those
/// match whole, without a group).
fn js_names() -> regex::Regex {
    regex::Regex::new(&format!(
        r"'[^']*'|//[^\n]*|\b(enc|MARKERS|looksLikeMarker|{JS_GLOBALS})\b"
    ))
    .expect("valid regex")
}

/// The name of the Ruby capture hook, loaded with `RUBYOPT=-r<name>` from a folder on `RUBYLIB`.
const RUBY_HOOK: &str = "rust_anything_capture";

fn ruby_hook() -> String {
    RUBY_HOOK_RB
        .replace("__CODEC__", crate::codegen_ruby::codec())
        .replace("__MAX_SEEN__", &MAX_SEEN_PER_FN.to_string())
        .replace("__MAX_SEEN_BYTES__", &MAX_SEEN_BYTES.to_string())
        .replace("__DEFAULT_CAP__", &DEFAULT_MAX_BYTES.to_string())
}

const RUBY_HOOK_RB: &str = r##"# rust-anything record --from-tests: records the calls the tests make to the unit's functions.
require "json"
__CODEC__
module RustAnythingCapture
  OUT = ENV["RUST_ANYTHING_CAPTURE"]
  WANT = JSON.parse(ENV["RUST_ANYTHING_CAPTURE_FUNCS"] || "{}")
  TARGETS = WANT["targets"] || {}
  UNIT = (WANT["files"] || []).to_h { |f| [f, true] }
  NAMES = TARGETS.values.flat_map(&:keys).to_h { |n| [n.to_sym, true] }
  MAX_SEEN = __MAX_SEEN__
  MAX_SEEN_BYTES = __MAX_SEEN_BYTES__
  CAP = (Integer(ENV["RUST_ANYTHING_CAPTURE_MAX_BYTES"] || "", exception: false) || 0).then { |c| c.positive? ? c : __DEFAULT_CAP__ }
  SELF = File.realpath(__FILE__)
  LOCK = Mutex.new
  @seen = Hash.new { |h, k| h[k] = {} }
  @seen_bytes = 0
  @capped = false

  def self.data?(v, depth = 0)
    return false if depth > 64

    case v
    when Integer, Float, String, Symbol, true, false, nil then true
    when Array then v.all? { |x| data?(x, depth + 1) }
    when Hash then v.all? { |k, x| data?(k, depth + 1) && data?(x, depth + 1) }
    else false
    end
  end

  def self.real(path)
    File.realpath(path)
  rescue StandardError
    path
  end

  def self.from_info
    from = { "source" => "tests" }
    if defined?(::RSpec) && ::RSpec.respond_to?(:current_example) && (example = ::RSpec.current_example)
      from["test"] = example.full_description
    end
    cwd = "#{Dir.pwd}/"
    fallback = nil
    caller_locations.each do |loc|
      path = loc.absolute_path || loc.path
      next if path.nil? || path.start_with?("<") || path.include?("/gems/")

      full = real(path)
      next if full == SELF || UNIT.key?(full)

      rel = path.start_with?(cwd) ? path[cwd.size..] : path
      if rel.match?(%r{(\A|/)(test|spec)s?/|_(test|spec)\.rb\z|(\A|/)test_[^/]*\.rb\z})
        from["file"] = rel
        from["line"] = loc.lineno
        label = loc.label.to_s.sub(/\Ablock in /, "")
        from["test"] ||= label if label.split("#").last.to_s.start_with?("test_")
        return from
      end
      fallback ||= [rel, loc.lineno]
    end
    from["file"], from["line"] = fallback if fallback
    from
  rescue StandardError
    from
  end

  def self.record(name, args, kwargs)
    return if @capped || OUT.nil?
    return unless args.all? { |a| data?(a) } && kwargs.values.all? { |v| data?(v) }

    call = { "fn" => name, "args" => RustAnythingCodec.enc(args) }
    call["kwargs"] = kwargs.to_h { |k, v| [k.to_s, RustAnythingCodec.enc(v)] } unless kwargs.empty?
    key = JSON.generate(call)
    LOCK.synchronize do
      seen = @seen[name]
      return if seen.key?(key)

      line = JSON.generate(call.merge("from" => from_info))
      bytes = line.bytesize + 1
      if seen.size < MAX_SEEN && @seen_bytes < MAX_SEEN_BYTES
        seen[key] = true
        @seen_bytes += bytes
      end
      File.open(OUT, "a") do |f|
        if f.size + bytes > CAP
          @capped = true
          f.write("{\"__ra_capped\":true}\n")
        else
          f.write("#{line}\n")
        end
      end
    end
  rescue StandardError
    nil
  end

  def self.arguments(tp)
    b = tp.binding
    args = []
    kwargs = {}
    tp.parameters.each do |kind, name|
      case kind
      when :req, :opt
        return nil unless name

        args << b.local_variable_get(name)
      when :rest
        return nil if name.nil? || name == :*

        args.concat(b.local_variable_get(name))
      when :keyreq, :key
        return nil unless name

        kwargs[name] = b.local_variable_get(name)
      when :keyrest
        return nil if name.nil? || name == :**

        kwargs.merge!(b.local_variable_get(name))
      when :block, :nokey then nil
      else return nil
      end
    end
    [args, kwargs]
  rescue StandardError
    nil
  end

  TRACE = TracePoint.new(:call) do |tp|
    next unless NAMES[tp.method_id]
    next if Thread.current[:rust_anything_capturing]

    recv = tp.self
    next unless recv.is_a?(Module)

    name = TARGETS.dig(recv.name.to_s, tp.method_id.to_s)
    next unless name

    Thread.current[:rust_anything_capturing] = true
    begin
      found = arguments(tp)
      record(name, *found) if found
    ensure
      Thread.current[:rust_anything_capturing] = false
    end
  end
  TRACE.enable if OUT && !TARGETS.empty?
end
"##;

const GO_HOOK_FILE: &str = "rust_anything_capture.go";

fn go_overlay(m: &Manifest, hook: &Path, skipped: &mut Vec<String>) -> Result<PathBuf> {
    let mut by_file: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for f in &m.exports {
        by_file
            .entry(f.file.as_str())
            .or_default()
            .push(f.name.as_str());
    }
    let spellings = |path: PathBuf| -> Result<Vec<String>> {
        let path = std::path::absolute(path)?;
        let mut out = vec![path.to_string_lossy().into_owned()];
        if let Ok(real) = path.canonical() {
            let real = real.to_string_lossy().into_owned();
            if !out.contains(&real) {
                out.push(real);
            }
        }
        Ok(out)
    };
    let mut replace = serde_json::Map::new();
    let mut unit_files = Vec::new();
    let mut packages: BTreeMap<PathBuf, String> = BTreeMap::new();
    for (i, (file, names)) in by_file.iter().enumerate() {
        let path = m.root.join(file);
        let source = std::fs::read_to_string(&path)
            .with_context(|| format!("reading {}", path.display()))?;
        let points = crate::lang::go::capture_points(&source, names);
        let mut inserts = Vec::new();
        for name in names {
            match points.get(*name) {
                Some(Ok((at, params))) => {
                    let mut call = format!(" rustAnythingCaptureCall({name:?}");
                    for p in params {
                        call.push_str(&format!(", &{p}"));
                    }
                    call.push_str(");");
                    inserts.push((*at, call));
                }
                Some(Err(why)) => skipped.push(format!("{name} ({file}): {why}")),
                None => skipped.push(format!(
                    "{name} ({file}): not a package-level function declaration"
                )),
            }
        }
        if inserts.is_empty() {
            continue;
        }
        inserts.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
        let mut text = source.clone();
        for (at, call) in inserts {
            text.insert_str(at, &call);
        }
        let copy = hook.join(format!("unit-{i}.go"));
        std::fs::write(&copy, text)?;
        for spelling in spellings(path.clone())? {
            unit_files.push(spelling.clone());
            replace.insert(spelling, copy.to_string_lossy().into_owned().into());
        }
        let package = crate::lang::go::package_name(&source).unwrap_or_else(|| "main".into());
        packages.insert(path.parent().unwrap_or(&m.root).to_path_buf(), package);
    }
    for (i, (dir, package)) in packages.iter().enumerate() {
        if dir.join(GO_HOOK_FILE).exists() {
            bail!(
                "{} already exists; Go capture adds a file of that name for the run",
                dir.join(GO_HOOK_FILE).display()
            );
        }
        let files = serde_json::to_string(&serde_json::json!({ "files": unit_files }))?;
        let recorder = hook.join(format!("recorder-{i}.go"));
        std::fs::write(&recorder, go_hook(package, &files))?;
        for spelling in spellings(dir.join(GO_HOOK_FILE))? {
            replace.insert(spelling, recorder.to_string_lossy().into_owned().into());
        }
    }
    let overlay = hook.join("overlay.json");
    std::fs::write(
        &overlay,
        serde_json::to_string(&serde_json::json!({ "Replace": replace }))?,
    )?;
    Ok(overlay)
}

fn go_hook(package: &str, files: &str) -> String {
    GO_HOOK
        .replace("__PACKAGE__", package)
        .replace(
            "__FILES__",
            &serde_json::to_string(files).unwrap_or_default(),
        )
        .replace(
            "// HELPERS\n",
            &crate::codegen_go::HELPERS_GO.replace("rustAnything", "rustAnythingCap"),
        )
        .replace("__MAX_SEEN__", &MAX_SEEN_PER_FN.to_string())
        .replace("__MAX_SEEN_BYTES__", &MAX_SEEN_BYTES.to_string())
        .replace("__DEFAULT_CAP__", &DEFAULT_MAX_BYTES.to_string())
}

const GO_HOOK: &str = r#"// Code generated by rust-anything for a capture run. DO NOT EDIT.

package __PACKAGE__

import (
	"encoding/json"
	"errors"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"runtime"
	"strconv"
	"strings"
	"sync"
	rustAnythingCapUnicode "unicode"
)

var (
	rustAnythingCaptureMu        sync.Mutex
	rustAnythingCaptureOut       = os.Getenv("RUST_ANYTHING_CAPTURE")
	rustAnythingCaptureUnit      = rustAnythingCaptureFiles()
	rustAnythingCaptureLimit     = rustAnythingCaptureMaxBytes()
	rustAnythingCaptureSeen      = map[string]map[string]bool{}
	rustAnythingCaptureSeenBytes int
	rustAnythingCaptureCapped    bool
)

func rustAnythingCaptureFiles() map[string]bool {
	var want struct {
		Files []string `json:"files"`
	}
	_ = json.Unmarshal([]byte(__FILES__), &want)
	out := map[string]bool{}
	for _, f := range want.Files {
		out[f] = true
	}
	return out
}

func rustAnythingCaptureMaxBytes() int64 {
	n, err := strconv.ParseInt(strings.TrimSpace(os.Getenv("RUST_ANYTHING_CAPTURE_MAX_BYTES")), 10, 64)
	if err != nil || n <= 0 {
		return __DEFAULT_CAP__
	}
	return n
}

func rustAnythingCaptureSame(ptrs []any, raw []json.RawMessage) bool {
	for i, p := range ptrs {
		back := reflect.New(reflect.TypeOf(p).Elem())
		if rustAnythingCapDecode(raw[i], back.Interface()) != nil {
			return false
		}
		if !reflect.DeepEqual(back.Elem().Interface(), reflect.ValueOf(p).Elem().Interface()) {
			return false
		}
	}
	return true
}

func rustAnythingCaptureFrom() map[string]any {
	from := map[string]any{"source": "tests"}
	pcs := make([]uintptr, 64)
	frames := runtime.CallersFrames(pcs[:runtime.Callers(3, pcs)])
	cwd, _ := os.Getwd()
	for {
		f, more := frames.Next()
		outside := f.File != "" && !rustAnythingCaptureUnit[f.File] &&
			!strings.HasPrefix(f.Function, "runtime.") && !strings.HasPrefix(f.Function, "testing.")
		if _, found := from["file"]; outside && !found {
			file := f.File
			if rel, err := filepath.Rel(cwd, file); err == nil && !strings.HasPrefix(rel, "..") {
				file = filepath.ToSlash(rel)
			}
			from["file"] = file
			from["line"] = f.Line
		}
		name := f.Function
		if i := strings.LastIndex(name, "/"); i >= 0 {
			name = name[i+1:]
		}
		if i := strings.Index(name, "."); i >= 0 {
			name = name[i+1:]
		}
		if i := strings.Index(name, "."); i >= 0 {
			name = name[:i]
		}
		for _, prefix := range []string{"Test", "Benchmark", "Fuzz", "Example"} {
			if strings.HasPrefix(name, prefix) {
				from["test"] = name
				return from
			}
		}
		if !more {
			return from
		}
	}
}

func rustAnythingCaptureCall(name string, ptrs ...any) {
	if rustAnythingCaptureOut == "" {
		return
	}
	defer func() { _ = recover() }()
	args := make([]any, len(ptrs))
	for i, p := range ptrs {
		args[i] = rustAnythingCapEncodeWithNilMaps(reflect.ValueOf(p).Elem().Interface(), false)
	}
	text, err := json.Marshal(args)
	if err != nil {
		return
	}
	key := string(text)
	rustAnythingCaptureMu.Lock()
	defer rustAnythingCaptureMu.Unlock()
	if rustAnythingCaptureCapped {
		return
	}
	seen := rustAnythingCaptureSeen[name]
	if seen == nil {
		seen = map[string]bool{}
		rustAnythingCaptureSeen[name] = seen
	}
	if seen[key] {
		return
	}
	if len(seen) < __MAX_SEEN__ && rustAnythingCaptureSeenBytes < __MAX_SEEN_BYTES__ {
		seen[key] = true
		rustAnythingCaptureSeenBytes += len(key)
	}
	var raw []json.RawMessage
	if json.Unmarshal(text, &raw) != nil || len(raw) != len(ptrs) || !rustAnythingCaptureSame(ptrs, raw) {
		return
	}
	line, err := json.Marshal(map[string]any{"fn": name, "args": json.RawMessage(text), "from": rustAnythingCaptureFrom()})
	if err != nil {
		return
	}
	f, err := os.OpenFile(rustAnythingCaptureOut, os.O_APPEND|os.O_CREATE|os.O_WRONLY, 0o644)
	if err != nil {
		return
	}
	defer f.Close()
	var size int64
	if info, err := f.Stat(); err == nil {
		size = info.Size()
	}
	if size+int64(len(line))+1 > rustAnythingCaptureLimit {
		rustAnythingCaptureCapped = true
		_, _ = f.WriteString("{\"__ra_capped\":true}\n")
		return
	}
	_, _ = f.Write(append(line, '\n'))
}

// HELPERS
"#;

pub(crate) fn python_hook() -> String {
    let driver = crate::harness_py::DRIVER_PY;
    // From the driver's first line to `dec`: the encoder, every name it uses and the modules it
    // imports.
    let enc = driver
        .find("\ndef dec(")
        .map(|end| &driver[..end])
        .unwrap_or("def enc(v, stack=(), qualify=False, values=False):\n    return v\n");
    let tail = PY_HOOK_TAIL
        .replace("__MAX_SEEN__", &MAX_SEEN_PER_FN.to_string())
        .replace("__MAX_SEEN_BYTES__", &MAX_SEEN_BYTES.to_string())
        .replace("__DEFAULT_CAP__", &DEFAULT_MAX_BYTES.to_string());
    format!("{PY_HOOK_HEAD}\n{enc}\n{tail}")
}

const PY_HOOK_HEAD: &str = r#"# rust-anything record --from-tests: wraps the unit's functions when their module loads.
import atexit
import enum
import functools
import importlib.abc
import importlib.machinery
import inspect
import json
import math
import os
import sys
import threading
"#;

const PY_HOOK_TAIL: &str = r#"
_OUT = os.environ.get("RUST_ANYTHING_CAPTURE")
_WANT = json.loads(os.environ.get("RUST_ANYTHING_CAPTURE_FUNCS") or "{}")
_MAX_SEEN = __MAX_SEEN__
_MAX_SEEN_BYTES = __MAX_SEEN_BYTES__
try:
    _CAP = int(os.environ.get("RUST_ANYTHING_CAPTURE_MAX_BYTES") or __DEFAULT_CAP__)
    if _CAP <= 0:
        _CAP = __DEFAULT_CAP__
except ValueError:
    _CAP = __DEFAULT_CAP__
_LOCK = threading.Lock()
_SEEN = {}
_FH = None
_PID = None
_SEEN_BYTES = 0
_CAPPED = False
_BUSY = threading.local()
_realpath = os.path.realpath


def _close():
    global _FH
    with _LOCK:
        if _FH is not None:
            try:
                _FH.flush()
                _FH.close()
            except Exception:
                pass
            _FH = None


atexit.register(_close)


_SELF = {_realpath(__file__)} | {_realpath(p) for p in _WANT}


def _from():
    frm = {"source": "tests"}
    try:
        current = os.environ.get("PYTEST_CURRENT_TEST")
        if current:
            frm["test"] = current.rsplit(" (", 1)[0]
        cwd = os.getcwd()
        fallback = None
        f = sys._getframe(1)
        while f is not None:
            path = f.f_code.co_filename
            if (
                path.startswith("<")
                or "site-packages" in path
                or _realpath(path) in _SELF
            ):
                f = f.f_back
                continue
            rel = os.path.relpath(path, cwd) if os.path.isabs(path) else path
            base = os.path.basename(path)
            if base.startswith("test") or base.endswith("_test.py") or "tests" in rel.split(os.sep)[:-1]:
                frm["file"], frm["line"] = rel, f.f_lineno
                if "test" not in frm and f.f_code.co_name.startswith("test"):
                    frm["test"] = getattr(f.f_code, "co_qualname", f.f_code.co_name)
                return frm
            if fallback is None:
                fallback = (rel, f.f_lineno)
            f = f.f_back
        if fallback is not None:
            frm["file"], frm["line"] = fallback
    except Exception:
        pass
    return frm


def _record_line(name, key, case):
    global _FH, _PID, _SEEN_BYTES, _CAPPED
    with _LOCK:
        if _CAPPED or not _OUT:
            return
        pid = os.getpid()
        if _PID != pid:
            if _FH is not None:
                try:
                    _FH.close()
                except Exception:
                    pass
                _FH = None
            _PID = pid
        seen = _SEEN.get(name)
        if seen is None:
            seen = set()
            _SEEN[name] = seen
        if key in seen:
            return
        line = json.dumps({**case, "from": _from()}, ensure_ascii=False, allow_nan=False)
        nbytes = len(line.encode("utf-8")) + 1
        if len(seen) < _MAX_SEEN and _SEEN_BYTES < _MAX_SEEN_BYTES:
            seen.add(key)
            _SEEN_BYTES += nbytes
        if _FH is None:
            _FH = open(_OUT, "a", encoding="utf-8", newline="\n", buffering=1)
        if os.fstat(_FH.fileno()).st_size + nbytes > _CAP:
            _CAPPED = True
            _FH.write('{"__ra_capped":true}\n')
            return
        _FH.write(line + "\n")


def _wrap(name, orig):
    try:
        sig = inspect.signature(orig)
    except (TypeError, ValueError):
        sig = None

    @functools.wraps(orig)
    def wrapped(*args, **kwargs):
        # Deduplicated identical calls stay in memory; distinct calls write through the open handle
        # up to `_CAP` bytes, and the reservoir in `record` samples across the run (issue #1071).
        if sig is not None and not _CAPPED and not getattr(_BUSY, "on", False):
            _BUSY.on = True
            try:
                bound = sig.bind(*args, **kwargs)
                # The case calls the original again, which takes an enum member's value.
                case = {"fn": name, "args": enc(list(bound.args), values=True)}
                # Keyword-only arguments, and those named after a skipped default.
                if bound.kwargs:
                    case["kwargs"] = {k: enc(v, values=True) for k, v in bound.kwargs.items()}
                key = json.dumps(case, ensure_ascii=False, allow_nan=False)
                _record_line(name, key, case)
            except Exception:
                pass
            finally:
                _BUSY.on = False
        return orig(*args, **kwargs)

    return wrapped


class _Loader(importlib.abc.Loader):
    def __init__(self, inner, names):
        self.inner = inner
        self.names = names

    def create_module(self, spec):
        return self.inner.create_module(spec)

    def exec_module(self, module):
        self.inner.exec_module(module)
        _wrap_module(module, self.names)


def _wrap_module(module, names):
    for name in names:
        orig = getattr(module, name, None)
        if callable(orig):
            setattr(module, name, _wrap(name, orig))


class _Finder(importlib.abc.MetaPathFinder):
    def find_spec(self, fullname, path, target=None):
        spec = importlib.machinery.PathFinder.find_spec(fullname, path)
        if spec is None or spec.origin is None or spec.loader is None:
            return None
        names = _WANT.get(_realpath(spec.origin))
        if not names:
            return None
        spec.loader = _Loader(spec.loader, names)
        return spec


if _OUT and _WANT:
    sys.meta_path.insert(0, _Finder())
    # The finder sees only imports from now on: a unit already loaded, by the hook's own imports
    # or before the hook ran, is wrapped where it is.
    _loaded = []
    for _module in list(sys.modules.values()):
        try:
            _origin = object.__getattribute__(_module, "__dict__").get("__file__")
            _names = _WANT.get(_realpath(_origin)) if isinstance(_origin, str) else None
        except Exception:
            continue
        if _names:
            _loaded.append((_module, _names))
    for _module, _names in _loaded:
        _wrap_module(_module, _names)
"#;

#[cfg(test)]
mod tests {
    use super::*;

    const LIB: &str = "export function add(a: number, b: number): number {\n  return a + b\n}\n";

    #[test]
    fn the_python_hook_captures_a_dataclass_argument() {
        let Some(python) = find_python() else {
            return;
        };
        let dir = crate::app::temp_dir("from-tests-dataclass").unwrap();
        let hook = dir.join("hook.py");
        std::fs::write(&hook, python_hook()).unwrap();
        let capture = dir.join("capture.jsonl");
        // `enc` reaches `dataclasses.is_dataclass` for an object; the call must not be dropped.
        let script = "import dataclasses, importlib.util, json, sys\n\
            spec = importlib.util.spec_from_file_location('hook', sys.argv[1])\n\
            m = importlib.util.module_from_spec(spec)\n\
            spec.loader.exec_module(m)\n\
            @dataclasses.dataclass\n\
            class Point:\n    x: int\n    y: int\n\
            def norm(p):\n    return p.x + p.y\n\
            m._wrap('norm', norm)(Point(1, 2))\n\
            case = json.loads(open(sys.argv[2], encoding='utf-8').readline())\n\
            if case['args'] != [{'$object': 'Point', 'attrs': {'x': 1, 'y': 2}}]:\n\
            \x20   raise SystemExit(repr(case))\n";
        let output = Command::new(python)
            .arg("-c")
            .arg(script)
            .arg(&hook)
            .arg(&capture)
            .env("RUST_ANYTHING_CAPTURE", &capture)
            .env_remove("RUST_ANYTHING_CAPTURE_FUNCS")
            .env_remove(MAX_BYTES_ENV)
            .output()
            .unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    fn the_python_hook_wraps_a_unit_loaded_before_it() {
        let Some(python) = find_python() else {
            return;
        };
        let dir = crate::app::temp_dir("from-tests-loaded").unwrap();
        let hook = dir.join("hook.py");
        std::fs::write(&hook, python_hook()).unwrap();
        let unit = dir.join("early_unit.py");
        std::fs::write(&unit, "def bump(x):\n    return x + 1\n").unwrap();
        let unit = std::fs::canonicalize(&unit).unwrap();
        let capture = dir.join("capture.jsonl");
        // The unit is in `sys.modules` before the hook runs, as one its own imports load would be.
        let script = "import importlib.util, json, sys\n\
            sys.path.insert(0, sys.argv[3])\n\
            import early_unit\n\
            spec = importlib.util.spec_from_file_location('hook', sys.argv[1])\n\
            m = importlib.util.module_from_spec(spec)\n\
            spec.loader.exec_module(m)\n\
            early_unit.bump(41)\n\
            case = json.loads(open(sys.argv[2], encoding='utf-8').readline())\n\
            if (case['fn'], case['args']) != ('bump', [41]):\n\
            \x20   raise SystemExit(repr(case))\n";
        let output = Command::new(python)
            .arg("-c")
            .arg(script)
            .arg(&hook)
            .arg(&capture)
            .arg(&dir)
            .env("RUST_ANYTHING_CAPTURE", &capture)
            .env(
                "RUST_ANYTHING_CAPTURE_FUNCS",
                serde_json::json!({ unit.to_string_lossy(): ["bump"] }).to_string(),
            )
            .env_remove(MAX_BYTES_ENV)
            .output()
            .unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    fn the_python_hook_captures_an_enum_member_argument_as_its_value() {
        let Some(python) = find_python() else {
            return;
        };
        let dir = crate::app::temp_dir("from-tests-enum").unwrap();
        let hook = dir.join("hook.py");
        std::fs::write(&hook, python_hook()).unwrap();
        let capture = dir.join("capture.jsonl");
        // The original is called again with what the hook captured: it takes the member's value.
        let script = "import enum, importlib.util, json, sys\n\
            spec = importlib.util.spec_from_file_location('hook', sys.argv[1])\n\
            m = importlib.util.module_from_spec(spec)\n\
            spec.loader.exec_module(m)\n\
            class Level(enum.IntEnum):\n    HIGH = 2\n\
            class Color(str, enum.Enum):\n    RED = 'red'\n\
            def pick(level, *, color):\n    return level\n\
            m._wrap('pick', pick)(Level.HIGH, color=Color.RED)\n\
            case = json.loads(open(sys.argv[2], encoding='utf-8').readline())\n\
            if (case['args'], case['kwargs']) != ([2], {'color': 'red'}):\n\
            \x20   raise SystemExit(repr(case))\n";
        let output = Command::new(python)
            .arg("-c")
            .arg(script)
            .arg(&hook)
            .arg(&capture)
            .env("RUST_ANYTHING_CAPTURE", &capture)
            .env_remove("RUST_ANYTHING_CAPTURE_FUNCS")
            .env_remove(MAX_BYTES_ENV)
            .output()
            .unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    fn go_hook_imports_shared_helper_dependencies() {
        let hook = go_hook("example", "[]");
        assert!(
            hook.contains("\n\trustAnythingCapUnicode \"unicode\"\n"),
            "{hook}"
        );
        assert!(hook.contains("rustAnythingCapUnicode.IsLetter"), "{hook}");
        assert!(!hook.contains("\n\t\"unicode\"\n"), "{hook}");
    }

    #[test]
    fn the_python_hook_records_a_module_it_uses_itself() {
        let Some(python) = find_python() else {
            return;
        };
        let dir = crate::app::temp_dir("from-tests-own-module").unwrap();
        let hook = dir.join("hook.py");
        std::fs::write(&hook, python_hook()).unwrap();
        let capture = dir.join("capture.jsonl");
        let script = "import importlib.util, json, os, sys, types\n\
            class Lazy(types.ModuleType):\n\
            \x20   def __getattr__(self, name):\n\
            \x20       raise RuntimeError(name)\n\
            sys.modules['lazy_unit'] = Lazy('lazy_unit')\n\
            want = {os.path.realpath(os.path.__file__): ['realpath', 'relpath', 'basename']}\n\
            os.environ['RUST_ANYTHING_CAPTURE_FUNCS'] = json.dumps(want)\n\
            spec = importlib.util.spec_from_file_location('hook', sys.argv[1])\n\
            m = importlib.util.module_from_spec(spec)\n\
            spec.loader.exec_module(m)\n\
            os.path.basename('marker/leaf')\n\
            cases = [json.loads(l) for l in open(sys.argv[2], encoding='utf-8')]\n\
            if not any(c['fn'] == 'basename' and c['args'] == ['marker/leaf'] for c in cases):\n\
            \x20   raise SystemExit(repr(cases))\n";
        let output = Command::new(python)
            .arg("-c")
            .arg(script)
            .arg(&hook)
            .arg(&capture)
            .env("RUST_ANYTHING_CAPTURE", &capture)
            .env_remove(MAX_BYTES_ENV)
            .output()
            .unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    fn unit(name: &str, source: &str) -> (PathBuf, Manifest) {
        let root = std::env::temp_dir().join(format!(
            "rust-anything-from-tests-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("lib.ts"), source).unwrap();
        let manifest = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: root.clone(),
            root_written: None,
            unit: "lib.ts".into(),
            language: Lang::Ts,
            kind: crate::bridge::Kind::Napi,
            crate_name: "lib-rs".into(),
            exports: vec![crate::ts::exports::ExportedFn {
                name: "add".into(),
                file: "lib.ts".into(),
                line: 1,
                ..Default::default()
            }],
            classes: Vec::new(),
            js_only: Vec::new(),
            batches: Vec::new(),
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        (root.join("lib.ts"), manifest)
    }

    fn read(path: &Path) -> String {
        std::fs::read_to_string(path).unwrap()
    }

    /// A run killed in its tests: no `Drop` runs, so the capture block and the backup stay.
    fn killed_run(m: &Manifest) {
        let mut run = instrument_js(m, &mut Vec::new()).unwrap();
        run.files.clear();
    }

    #[cfg(unix)]
    #[test]
    fn two_names_for_one_source_share_one_lock_and_both_are_wrapped() {
        let source = format!(
            "{LIB}export function sub(a: number, b: number): number {{\n  return a - b\n}}\n"
        );
        let (path, mut m) = unit("symlinked", &source);
        std::os::unix::fs::symlink(&path, m.root.join("alias.ts")).unwrap();
        m.exports.push(crate::ts::exports::ExportedFn {
            name: "sub".into(),
            file: "alias.ts".into(),
            line: 4,
            ..Default::default()
        });
        let (tx, rx) = std::sync::mpsc::channel();
        let root = m.root.clone();
        std::thread::spawn(move || {
            let run = instrument_js(&m, &mut Vec::new()).map(|_| read(&path));
            let _ = tx.send(run.map_err(|e| e.to_string()));
        });
        let text = rx.recv_timeout(std::time::Duration::from_secs(20));
        let _ = std::fs::remove_dir_all(root);
        let text = text.expect("the capture waited on its own lock").unwrap();
        assert!(text.contains("add = __raWrap('add', add)"), "{text}");
        assert!(text.contains("sub = __raWrap('sub', sub)"), "{text}");
    }

    #[test]
    fn a_killed_capture_never_puts_its_copy_over_newer_edits() {
        let (path, m) = unit("edited", LIB);
        killed_run(&m);
        assert!(read(&path).contains(CAPTURE_HEAD));
        let edited = format!(
            "{LIB}\nexport function mul(a: number, b: number): number {{\n  return a * b\n}}\n"
        );
        std::fs::write(&path, &edited).unwrap();
        let run = instrument_js(&m, &mut Vec::new()).unwrap();
        assert!(read(&path).contains("function mul"), "{}", read(&path));
        drop(run);
        assert_eq!(read(&path), edited);
        assert!(!backup_of(&path).exists());
        let _ = std::fs::remove_dir_all(m.root);
    }

    #[test]
    fn the_next_capture_puts_back_what_a_killed_one_changed() {
        let (path, m) = unit("untouched", LIB);
        killed_run(&m);
        let run = instrument_js(&m, &mut Vec::new()).unwrap();
        assert_eq!(read(&path).matches(CAPTURE_HEAD).count(), 1);
        drop(run);
        assert_eq!(read(&path), LIB);
        assert!(!backup_of(&path).exists());
        let _ = std::fs::remove_dir_all(m.root);
    }

    #[test]
    fn a_file_edited_with_a_stale_capture_block_is_left_for_the_user() {
        let (path, m) = unit("block-edited", LIB);
        killed_run(&m);
        let edited = format!("{}// mine\n", read(&path));
        std::fs::write(&path, &edited).unwrap();
        let err = instrument_js(&m, &mut Vec::new()).err().expect("refused");
        assert!(format!("{err:#}").contains("capture block"), "{err:#}");
        assert_eq!(read(&path), edited);
        assert_eq!(read(&backup_of(&path)), LIB);
        let _ = std::fs::remove_dir_all(m.root);
    }

    #[test]
    fn const_functions_are_not_wrapped_from_a_comment_or_expression() {
        for (tag, source) in [
            (
                "const-expression",
                "export const add = function add(a: number, b: number): number {\n  return a + b\n}\n",
            ),
            (
                "comment",
                "// old: function add(a: number, b: number): number { return a + b }\nexport const add = (a: number, b: number): number => a + b\n",
            ),
        ] {
            let (path, m) = unit(tag, source);
            let mut skipped = Vec::new();
            let run = instrument_js(&m, &mut skipped).unwrap();
            let after = read(&path);
            drop(run);
            let _ = std::fs::remove_dir_all(m.root);
            assert_eq!(after, source, "{tag}");
            assert!(
                skipped
                    .iter()
                    .any(|s| s.contains("add") && s.contains("not a function declaration")),
                "{tag}: {skipped:?}"
            );
        }
    }

    #[test]
    fn the_shebang_stays_the_first_line() {
        let source = format!("#!/usr/bin/env node\n{LIB}");
        let (path, m) = unit("shebang", &source);
        let run = instrument_js(&m, &mut Vec::new()).unwrap();
        assert!(
            read(&path).starts_with("#!/usr/bin/env node\n// @ts-nocheck\n"),
            "{}",
            read(&path)
        );
        drop(run);
        assert_eq!(read(&path), source);
        let _ = std::fs::remove_dir_all(m.root);
    }

    #[test]
    fn two_captures_of_one_file_take_turns() {
        let (path, m) = unit("two", LIB);
        let first = instrument_js(&m, &mut Vec::new()).unwrap();
        let (done_tx, done_rx) = std::sync::mpsc::channel();
        let second_m = m.clone();
        let second = std::thread::spawn(move || {
            let run = instrument_js(&second_m, &mut Vec::new()).unwrap();
            done_tx.send(()).unwrap();
            drop(run);
        });
        assert!(
            done_rx
                .recv_timeout(std::time::Duration::from_millis(100))
                .is_err(),
            "the second capture instrumented the file while the first ran"
        );
        drop(first);
        second.join().unwrap();
        assert_eq!(read(&path), LIB);
        assert!(!backup_of(&path).exists());
        let _ = std::fs::remove_dir_all(m.root);
    }

    #[test]
    fn the_reservoir_keeps_a_sample_of_the_whole_run() {
        // Issue #1071: the first 1,000 calls of a function that walks one source after another all
        // came from the first source. A reservoir keeps the sample spread over the run.
        let mut r = Reservoir::new("translate");
        for i in 0..PER_FUNCTION {
            r.offer(&format!("{{\"fn\":\"translate\",\"args\":[{i}]}}"));
        }
        assert_eq!(r.slots.len(), PER_FUNCTION, "the reservoir fills first");
        // Everything after the fill is a candidate for replacement.
        for i in PER_FUNCTION..(PER_FUNCTION * 4) {
            r.offer(&format!("{{\"fn\":\"translate\",\"args\":[{i}]}}"));
        }
        assert_eq!(r.slots.len(), PER_FUNCTION, "and never grows");
        let kept: Vec<usize> = r
            .slots
            .iter()
            .filter_map(|l| {
                l.split_once("args\":[")
                    .and_then(|(_, rest)| rest.split(']').next())
            })
            .filter_map(|n| n.parse().ok())
            .collect();
        assert_eq!(kept.len(), PER_FUNCTION);
        let late = kept.iter().filter(|i| **i >= PER_FUNCTION).count();
        // Three quarters of the run is after the fill, so most of the sample has to come from there:
        // keeping the first N would give 0.
        assert!(
            late > PER_FUNCTION / 2,
            "{late} of {} came from the tail",
            kept.len()
        );
    }

    #[test]
    fn the_reservoir_is_reproducible_for_the_same_function() {
        let draw = || {
            let mut r = Reservoir::new("slug");
            for i in 0..(PER_FUNCTION * 2) {
                r.offer(&format!("{i}"));
            }
            r.slots
        };
        assert_eq!(draw(), draw(), "the same name keeps the same sample");
    }

    /// `CODEC_JS` and the capture hook's copy of its `enc` must not drift apart in silence.
    #[test]
    fn the_capture_codec_is_the_record_codec_with_its_changes() {
        let codec = crate::harness::CODEC_JS;
        let end = codec.find("\nconst dec = ").expect("CODEC_JS defines dec");
        for (from, _) in JS_CAPTURE_ENC {
            let found = codec[..end].matches(from).count();
            assert_eq!(found, 1, "enc no longer has {from:?}");
        }
        assert!(JS_CAPTURE.starts_with(CAPTURE_HEAD) && JS_CAPTURE.ends_with(CAPTURE_TAIL));
        let capture = js_codec();
        for marker in ["$function", "$symbol", "$cycle", "$error"] {
            assert!(!capture.contains(marker), "{marker} is written:\n{capture}");
        }
        // Every top-level name is prefixed, and nothing after `enc` came along.
        let declared: Vec<&str> = capture
            .lines()
            .filter_map(|l| l.strip_prefix("const "))
            .filter_map(|l| l.split([' ', '=']).next())
            .collect();
        let prefixed = ["__raEnc", "__raMarkers", "__raLooksLikeMarker"];
        assert_eq!(declared, prefixed, "{capture}");
        // Built-ins outside strings and comments are read from `globalThis`; strings stay.
        let globals = regex::Regex::new(&format!(
            r"'[^']*'|//[^\n]*|(globalThis\.)?\b(enc|{JS_GLOBALS})\b"
        ))
        .unwrap();
        for c in globals.captures_iter(&capture) {
            let bare = c.get(2).is_some() && c.get(1).is_none();
            assert!(!bare, "bare {}:\n{capture}", &c[0]);
        }
        assert!(capture.contains("'[object Object]'"), "{capture}");
    }

    fn have_node() -> bool {
        Command::new("node")
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success())
    }

    fn find_python() -> Option<&'static str> {
        ["python3", "python"].into_iter().find(|p| {
            Command::new(p)
                .arg("--version")
                .output()
                .is_ok_and(|o| o.status.success())
        })
    }

    fn save_manifest(crate_dir: &Path, m: &Manifest) {
        std::fs::create_dir_all(crate_dir).unwrap();
        m.save(crate_dir).unwrap();
    }

    #[test]
    fn parses_and_formats_byte_caps() {
        assert_eq!(parse_max_bytes(None), DEFAULT_MAX_BYTES);
        assert_eq!(parse_max_bytes(Some("")), DEFAULT_MAX_BYTES);
        assert_eq!(parse_max_bytes(Some("0")), DEFAULT_MAX_BYTES);
        assert_eq!(parse_max_bytes(Some("nope")), DEFAULT_MAX_BYTES);
        assert_eq!(parse_max_bytes(Some(" 4096 ")), 4096);
        assert_eq!(format_bytes(1024 * 1024 * 1024), "1 GiB");
        assert_eq!(format_bytes(2 * 1024 * 1024), "2 MiB");
        assert_eq!(format_bytes(4096), "4 KiB");
        assert_eq!(format_bytes(1500), "1500 B");
    }

    #[test]
    fn js_hook_deduplicates_repeated_calls() {
        if !have_node() {
            return;
        }
        let (_, m) = unit("js-dedup", LIB);
        std::fs::write(m.root.join("package.json"), r#"{"type":"module"}"#).unwrap();
        std::fs::write(
            m.root.join("test.ts"),
            "import { add } from './lib.ts'\n\
             for (let i = 0; i < 100000; i++) add(1, 2)\n\
             for (let i = 0; i < 10; i++) add(1, 100 + i)\n",
        )
        .unwrap();
        let crate_dir = m.root.join("port");
        save_manifest(&crate_dir, &m);
        let (cap, stats) = capture_with_max_bytes(
            &crate_dir,
            &["node".into(), "test.ts".into()],
            DEFAULT_MAX_BYTES,
        )
        .unwrap();
        let _ = std::fs::remove_dir_all(&m.root);
        assert!(cap.tests_passed);
        assert_eq!(stats.lines, 11);
        assert_eq!(cap.per_function.get("add"), Some(&11));
        assert_eq!(cap.stopped_at_bytes, None);
        assert_eq!(cap.capped_notice(), None);
    }

    #[test]
    fn js_hook_keeps_the_test_file_and_line_of_each_call() {
        if !have_node() {
            return;
        }
        let (_, m) = unit("js-from", LIB);
        std::fs::write(m.root.join("package.json"), r#"{"type":"module"}"#).unwrap();
        std::fs::write(
            m.root.join("add.test.ts"),
            "import { add } from './lib.ts'\nadd(1, 2)\nadd(1, 2)\nadd(3, 4)\n",
        )
        .unwrap();
        let crate_dir = m.root.join("port");
        save_manifest(&crate_dir, &m);
        let (cap, _) = capture_with_max_bytes(
            &crate_dir,
            &["node".into(), "add.test.ts".into()],
            DEFAULT_MAX_BYTES,
        )
        .unwrap();
        let inputs = read(&cap.inputs);
        let _ = std::fs::remove_dir_all(&m.root);
        assert_eq!(
            inputs,
            "{\"fn\":\"add\",\"args\":[1,2],\"from\":{\"source\":\"tests\",\"file\":\"add.test.ts\",\"line\":2}}\n\
             {\"fn\":\"add\",\"args\":[3,4],\"from\":{\"source\":\"tests\",\"file\":\"add.test.ts\",\"line\":4}}\n"
        );
    }

    #[test]
    fn python_hook_keeps_the_test_name_file_and_line() {
        let Some(py) = find_python() else {
            return;
        };
        let root = std::env::temp_dir().join(format!(
            "rust-anything-from-tests-py-from-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("tests")).unwrap();
        std::fs::write(root.join("tests/__init__.py"), "").unwrap();
        std::fs::write(
            root.join("lib.py"),
            "def add(a: int, b: int) -> int:\n    return a + b\n",
        )
        .unwrap();
        std::fs::write(
            root.join("tests/test_add.py"),
            "import unittest\nfrom lib import add\n\nclass T(unittest.TestCase):\n    def test_sum(self):\n        add(1, 2)\n        add(1, 2)\n",
        )
        .unwrap();
        let m = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: root.clone(),
            root_written: None,
            unit: "lib.py".into(),
            language: Lang::Python,
            kind: crate::bridge::Kind::Pyo3,
            crate_name: "lib-rs".into(),
            exports: vec![crate::ts::exports::ExportedFn {
                name: "add".into(),
                file: "lib.py".into(),
                line: 1,
                ..Default::default()
            }],
            classes: Vec::new(),
            js_only: Vec::new(),
            batches: Vec::new(),
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        let crate_dir = root.join("port");
        save_manifest(&crate_dir, &m);
        let (cap, _) = capture_with_max_bytes(
            &crate_dir,
            &[py.into(), "-m".into(), "unittest".into()],
            DEFAULT_MAX_BYTES,
        )
        .unwrap();
        let inputs = read(&cap.inputs);
        let _ = std::fs::remove_dir_all(&root);
        let line: Value = serde_json::from_str(inputs.trim()).unwrap();
        assert_eq!(inputs.lines().count(), 1, "{inputs}");
        assert_eq!(line["from"]["source"], "tests");
        assert_eq!(line["from"]["file"], "tests/test_add.py");
        assert_eq!(line["from"]["line"], 6);
        assert!(
            line["from"]["test"]
                .as_str()
                .is_some_and(|t| t.ends_with("test_sum")),
            "{inputs}"
        );
    }

    #[test]
    fn a_captured_call_is_one_call_whatever_test_made_it() {
        let a: Value = serde_json::from_str(r#"{"fn":"f","args":[1],"from":{"line":1}}"#).unwrap();
        let b: Value = serde_json::from_str(r#"{"fn":"f","args":[1],"from":{"line":2}}"#).unwrap();
        assert_eq!(call_key(&a, ""), call_key(&b, ""));
        let plain = r#"{"fn":"f","args":[1]}"#;
        assert_eq!(
            call_key(&serde_json::from_str(plain).unwrap(), plain),
            plain
        );
    }

    #[test]
    fn own_inputs_keep_their_file_and_line() {
        let dir = std::env::temp_dir().join(format!(
            "rust-anything-from-tests-own-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let own = dir.join("own.jsonl");
        let captured = dir.join("captured.jsonl");
        std::fs::write(
            &own,
            "{\"fn\":\"f\",\"args\":[1]}\n\n{\"fn\":\"f\",\"args\":[2]}",
        )
        .unwrap();
        std::fs::write(
            &captured,
            "{\"fn\":\"f\",\"args\":[3],\"from\":{\"source\":\"tests\"}}\n",
        )
        .unwrap();
        let combined = read(&with_own_inputs(&dir, Some(&own), &captured).unwrap());
        let _ = std::fs::remove_dir_all(&dir);
        let lines: Vec<&str> = combined.lines().collect();
        assert!(
            lines[0].ends_with(&format!(
                ",\"from\":{{\"source\":\"inputs\",\"file\":{:?},\"line\":1}}}}",
                own.display().to_string()
            )),
            "{combined}"
        );
        assert_eq!(lines[1], "");
        assert!(lines[2].contains("\"line\":3}"), "{combined}");
        assert!(lines[3].ends_with("{\"source\":\"tests\"}}"), "{combined}");
    }

    #[test]
    fn python_hook_deduplicates_repeated_calls() {
        let Some(py) = find_python() else {
            return;
        };
        let root = std::env::temp_dir().join(format!(
            "rust-anything-from-tests-py-dedup-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(
            root.join("lib.py"),
            "def add(a: int, b: int) -> int:\n    return a + b\n",
        )
        .unwrap();
        std::fs::write(
            root.join("test_add.py"),
            "from lib import add\n\
             for _ in range(100000):\n    add(1, 2)\n\
             for i in range(10):\n    add(1, 100 + i)\n",
        )
        .unwrap();
        let m = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: root.clone(),
            root_written: None,
            unit: "lib.py".into(),
            language: Lang::Python,
            kind: crate::bridge::Kind::Pyo3,
            crate_name: "lib-rs".into(),
            exports: vec![crate::ts::exports::ExportedFn {
                name: "add".into(),
                file: "lib.py".into(),
                line: 1,
                ..Default::default()
            }],
            classes: Vec::new(),
            js_only: Vec::new(),
            batches: Vec::new(),
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        let crate_dir = root.join("port");
        save_manifest(&crate_dir, &m);
        let (cap, stats) = capture_with_max_bytes(
            &crate_dir,
            &[py.into(), "test_add.py".into()],
            DEFAULT_MAX_BYTES,
        )
        .unwrap();
        let _ = std::fs::remove_dir_all(&root);
        assert!(cap.tests_passed);
        assert_eq!(stats.lines, 11);
        assert_eq!(cap.per_function.get("add"), Some(&11));
        assert_eq!(cap.stopped_at_bytes, None);
        assert_eq!(cap.capped_notice(), None);
    }

    #[test]
    fn python_hook_captures_dicts_and_escapes_marker_shaped_ones() {
        let Some(py) = find_python() else {
            return;
        };
        let root = std::env::temp_dir().join(format!(
            "rust-anything-from-tests-py-dicts-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(
            root.join("lib.py"),
            "def echo(d: dict) -> dict:
    return d
",
        )
        .unwrap();
        std::fs::write(
            root.join("test_echo.py"),
            "from lib import echo
echo({'a': 1})
echo({'$set': {'b': 2}})
",
        )
        .unwrap();
        let m = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: root.clone(),
            root_written: None,
            unit: "lib.py".into(),
            language: Lang::Python,
            kind: crate::bridge::Kind::Pyo3,
            crate_name: "lib-rs".into(),
            exports: vec![crate::ts::exports::ExportedFn {
                name: "echo".into(),
                file: "lib.py".into(),
                line: 1,
                ..Default::default()
            }],
            classes: Vec::new(),
            js_only: Vec::new(),
            batches: Vec::new(),
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        let crate_dir = root.join("port");
        save_manifest(&crate_dir, &m);
        let (cap, _) = capture_with_max_bytes(
            &crate_dir,
            &[py.into(), "test_echo.py".into()],
            DEFAULT_MAX_BYTES,
        )
        .unwrap();
        let inputs = std::fs::read_to_string(&cap.inputs).unwrap_or_default();
        let _ = std::fs::remove_dir_all(&root);
        assert!(cap.tests_passed);
        assert_eq!(cap.per_function.get("echo"), Some(&2), "{inputs}");
        assert!(inputs.contains(r#"[{"a": 1}]"#), "{inputs}");
        assert!(
            inputs.contains(r#"[{"$object": {"$set": {"b": 2}}}]"#),
            "{inputs}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn python_hook_keeps_forked_worker_calls_once() {
        let Some(py) = find_python() else {
            return;
        };
        let root = std::env::temp_dir().join(format!(
            "rust-anything-from-tests-py-fork-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(
            root.join("lib.py"),
            "def add(a: int, b: int) -> int:\n    return a + b\n",
        )
        .unwrap();
        std::fs::write(
            root.join("test_fork.py"),
            "import multiprocessing\n\
             from lib import add\n\
             add(1, 2)\n\
             p = multiprocessing.get_context('fork').Process(target=add, args=(3, 4))\n\
             p.start()\n\
             p.join()\n\
             assert p.exitcode == 0\n\
             add(5, 6)\n",
        )
        .unwrap();
        let m = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: root.clone(),
            root_written: None,
            unit: "lib.py".into(),
            language: Lang::Python,
            kind: crate::bridge::Kind::Pyo3,
            crate_name: "lib-rs".into(),
            exports: vec![crate::ts::exports::ExportedFn {
                name: "add".into(),
                file: "lib.py".into(),
                line: 1,
                ..Default::default()
            }],
            classes: Vec::new(),
            js_only: Vec::new(),
            batches: Vec::new(),
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        let crate_dir = root.join("port");
        save_manifest(&crate_dir, &m);
        let (cap, stats) = capture_with_max_bytes(
            &crate_dir,
            &[py.into(), "test_fork.py".into()],
            DEFAULT_MAX_BYTES,
        )
        .unwrap();
        let _ = std::fs::remove_dir_all(&root);
        assert!(cap.tests_passed);
        assert_eq!(stats.lines, 3);
        assert_eq!(cap.per_function.get("add"), Some(&3));
    }

    #[test]
    fn capture_stops_at_byte_cap_and_reports_it() {
        const CAP: u64 = 4096;
        if have_node() {
            let source = "export function echo(s: string): string {\n  return s\n}\n";
            let (_, mut m) = unit("js-cap", source);
            m.exports[0].name = "echo".into();
            std::fs::write(m.root.join("package.json"), r#"{"type":"module"}"#).unwrap();
            std::fs::write(
                m.root.join("test.ts"),
                "import { echo } from './lib.ts'\n\
                 for (let i = 0; i < 500; i++) echo('item-' + String(i).padStart(4, '0') + '-xxxxxxxxxxxxxxxxxxxx')\n",
            )
            .unwrap();
            let crate_dir = m.root.join("port");
            save_manifest(&crate_dir, &m);
            let (cap, stats) =
                capture_with_max_bytes(&crate_dir, &["node".into(), "test.ts".into()], CAP)
                    .unwrap();
            let _ = std::fs::remove_dir_all(&m.root);
            assert!(cap.tests_passed);
            assert!(stats.bytes <= CAP + 64, "bytes={}", stats.bytes);
            assert!(
                stats.lines > 0 && stats.lines < 500,
                "lines={}",
                stats.lines
            );
            assert_eq!(cap.stopped_at_bytes, Some(CAP));
            assert_eq!(
                cap.capped_notice().as_deref(),
                Some("capture stopped at 4 KiB: later calls were not sampled")
            );
        }

        if let Some(py) = find_python() {
            let root = std::env::temp_dir().join(format!(
                "rust-anything-from-tests-py-cap-{}",
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&root);
            std::fs::create_dir_all(&root).unwrap();
            std::fs::write(
                root.join("lib.py"),
                "def echo(s: str) -> str:\n    return s\n",
            )
            .unwrap();
            std::fs::write(
                root.join("test_cap.py"),
                "from lib import echo\n\
                 for i in range(500):\n    echo(f'item-{i:04d}-xxxxxxxxxxxxxxxxxxxx')\n",
            )
            .unwrap();
            let m = Manifest {
                proved: Vec::new(),
                schema: String::new(),
                root: root.clone(),
                root_written: None,
                unit: "lib.py".into(),
                language: Lang::Python,
                kind: crate::bridge::Kind::Pyo3,
                crate_name: "lib-rs".into(),
                exports: vec![crate::ts::exports::ExportedFn {
                    name: "echo".into(),
                    file: "lib.py".into(),
                    line: 1,
                    ..Default::default()
                }],
                classes: Vec::new(),
                js_only: Vec::new(),
                batches: Vec::new(),
                allocator: Default::default(),
                float_tolerance: None,
                ignore_key_order: false,
                messages: false,
                no_messages: false,
                end_state: None,
                domain: Default::default(),
            };
            let crate_dir = root.join("port");
            save_manifest(&crate_dir, &m);
            let (cap, stats) =
                capture_with_max_bytes(&crate_dir, &[py.into(), "test_cap.py".into()], CAP)
                    .unwrap();
            let _ = std::fs::remove_dir_all(&root);
            assert!(cap.tests_passed);
            assert!(stats.bytes <= CAP + 64, "bytes={}", stats.bytes);
            assert!(
                stats.lines > 0 && stats.lines < 500,
                "lines={}",
                stats.lines
            );
            assert_eq!(cap.stopped_at_bytes, Some(CAP));
            assert_eq!(
                cap.capped_notice().as_deref(),
                Some("capture stopped at 4 KiB: later calls were not sampled")
            );
        }
    }
}
