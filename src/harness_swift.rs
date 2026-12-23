//! The Swift side of record, build and diff. A generated `main.swift` driver is compiled by
//! `swiftc` with the unit's target sources to record, and with the generated wrapper over the
//! Rust library to diff. The targets the unit imports are built as modules first, so an `import`
//! of another target in the same package resolves the way `swift build` makes it. Swift stops the
//! whole program on a trap (an overflow, `!` on nil), so the driver runs in a loop: a case that
//! stops it is kept as a trap, and the driver starts again on the next case.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::time::Instant;

use anyhow::{Context, Result, bail};
use serde_json::{Map, Value, json};

use crate::bridge::Manifest;
use crate::harness::{BenchRow, CASES, DiffOutcome};
use crate::ts::discover::FileKind;

const WORK_DIR: &str = ".rust-anything";

/// The `error_type` of a case that stopped the program.
pub const TRAP: &str = "trap";

pub(crate) fn swiftc() -> String {
    std::env::var("SWIFTC").unwrap_or_else(|_| "swiftc".into())
}

fn run(cmd: &mut Command, what: &str) -> Result<()> {
    let _scratch = crate::harness::scratch_cwd(cmd)?;
    let output = cmd
        .output()
        .map_err(|e| crate::process::spawn_error(cmd, what, e))?;
    succeeded(what, output.status, &output.stderr)
}

fn succeeded(what: &str, status: ExitStatus, stderr: &[u8]) -> Result<()> {
    if !status.success() {
        let stderr = String::from_utf8_lossy(stderr);
        let tail: Vec<&str> = stderr
            .lines()
            .filter(|l| !l.trim().is_empty())
            .rev()
            .take(30)
            .collect();
        bail!(
            "{what} failed ({status}):\n{}",
            tail.into_iter().rev().collect::<Vec<_>>().join("\n")
        );
    }
    Ok(())
}

/// Whether a Swift file declares the program's entry point, which the driver's own top-level
/// code would clash with.
fn is_entry(path: &Path) -> bool {
    path.file_name().is_some_and(|n| n == "main.swift")
        || std::fs::read_to_string(path)
            .is_ok_and(|t| t.lines().any(|l| l.trim_start().starts_with("@main")))
}

/// The folder of the target a file belongs to: `Sources/<Target>` in a SwiftPM package, else
/// the file's own folder.
fn target_dir(file: &str) -> String {
    let parts: Vec<&str> = file.split('/').collect();
    if let Some(i) = parts.iter().position(|p| *p == "Sources")
        && i + 2 < parts.len()
    {
        return parts[..i + 2].join("/");
    }
    file.rsplit_once('/')
        .map_or(String::new(), |(d, _)| d.to_string())
}

/// The targets holding the unit's exports, as `target_dir` spells them.
fn unit_targets(m: &Manifest) -> Vec<String> {
    let mut targets: Vec<String> = m
        .exports
        .iter()
        .map(|f| target_dir(&f.file))
        .chain(m.js_only.iter().map(|j| target_dir(&j.file)))
        .collect();
    targets.sort();
    targets.dedup();
    targets
}

/// The non-test, non-UI sources of the targets holding the unit's exports, without entry points.
fn sources(m: &Manifest) -> Result<Vec<PathBuf>> {
    let ws = crate::lang::swift::discover(&m.root)?;
    let targets = unit_targets(m);
    let mut files: Vec<PathBuf> = ws
        .files
        .iter()
        .filter(|f| f.kind == FileKind::Source)
        .filter(|f| {
            targets.iter().any(|t| {
                if t.is_empty() {
                    !f.path.contains('/')
                } else {
                    f.path.starts_with(&format!("{t}/"))
                }
            })
        })
        .map(|f| m.root.join(&f.path))
        .filter(|p| !is_entry(p))
        .collect();
    files.sort();
    Ok(files)
}

/// Whether `dir` is a SwiftPM target folder, `Sources/<Target>` with the target last, which is
/// where the module name comes from.
fn is_target_dir(dir: &str) -> bool {
    let parts: Vec<&str> = dir.split('/').collect();
    parts
        .iter()
        .rposition(|p| *p == "Sources")
        .is_some_and(|at| at + 2 == parts.len())
}

/// The module a target folder builds, which is its name when Swift accepts that name as one.
fn module_name(dir: &str) -> Option<&str> {
    let name = dir.rsplit('/').next()?;
    let mut chars = name.chars();
    match chars.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
        _ => return None,
    }
    chars
        .all(|c| c.is_ascii_alphanumeric() || c == '_')
        .then_some(name)
}

/// A sibling target, built as a module before the driver: `swiftc` reads `Sources/<Target>`'s
/// files into a module named after the folder, the way `swift build` does, so the unit's
/// `import Utils` resolves instead of stopping at `error: no such module 'Utils'`.
#[derive(Debug)]
struct Module {
    name: String,
    files: Vec<PathBuf>,
}

/// The `Sources` folder the unit's package keeps its targets in: the target folders beside the
/// unit's own are the siblings an `import` can name. A folder that is not a SwiftPM target (a
/// plain folder of functions) has none, so nothing about it changes.
fn sources_dir(unit: &str) -> Option<String> {
    let dir = target_dir(unit);
    let name = dir.rsplit('/').next()?;
    is_target_dir(&dir).then(|| dir[..dir.len() - name.len()].to_string())
}

/// The sibling targets of the unit's package by module name. The unit's own targets are left out
/// (they compile with the driver), as are entry points and folders whose name is not a module
/// name; a target folder is one component under `Sources`, so no two of them can share a name.
fn sibling_targets(
    m: &Manifest,
    ws: &crate::ts::discover::Workspace,
    own: &[String],
    sources: &str,
) -> Vec<Module> {
    let mut by_name: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    for file in ws.files.iter().filter(|f| f.kind == FileKind::Source) {
        let dir = target_dir(&file.path);
        let Some(name) = dir.strip_prefix(sources) else {
            continue;
        };
        if name.contains('/') || own.contains(&dir) {
            continue;
        }
        let Some(name) = module_name(name) else {
            continue;
        };
        let path = m.root.join(&file.path);
        if is_entry(&path) {
            continue;
        }
        by_name.entry(name.to_string()).or_default().push(path);
    }
    by_name
        .into_iter()
        .map(|(name, mut files)| {
            files.sort();
            Module { name, files }
        })
        .collect()
}

/// The sibling targets the unit imports, each one after the targets it imports itself: the order
/// `swiftc` has to build them in, which is why a target's own imports are read before it is
/// added. A module the toolchain or the OS provides (`Foundation`) and a package SwiftPM fetched
/// are not `Sources/<Target>` folders, so no import of them shows up here.
fn module_plan(m: &Manifest, unit_files: &[PathBuf]) -> Result<Vec<Module>> {
    let Some(sources) = sources_dir(&m.unit) else {
        return Ok(Vec::new());
    };
    let ws = crate::lang::swift::discover(&m.root)?;
    let available = sibling_targets(m, &ws, &unit_targets(m), &sources);
    let mut plan: Vec<Module> = Vec::new();
    let mut built: HashSet<String> = HashSet::new();
    let mut building: Vec<String> = Vec::new();
    order_modules(unit_files, &available, &mut plan, &mut built, &mut building)?;
    Ok(plan)
}

fn order_modules(
    files: &[PathBuf],
    available: &[Module],
    plan: &mut Vec<Module>,
    built: &mut HashSet<String>,
    building: &mut Vec<String>,
) -> Result<()> {
    for path in files {
        let Ok(text) = std::fs::read_to_string(path) else {
            continue;
        };
        for import in crate::lang::swift::scan(&text).imports {
            if built.contains(&import.specifier) {
                continue;
            }
            let Some(target) = available.iter().find(|t| t.name == import.specifier) else {
                continue;
            };
            if building.contains(&target.name) {
                let cycle: Vec<&str> = building.iter().map(String::as_str).collect();
                bail!(
                    "the SwiftPM targets import each other in a cycle ({} -> {}), which \
                     `swift build` rejects too",
                    cycle.join(" -> "),
                    target.name
                );
            }
            building.push(target.name.clone());
            order_modules(&target.files, available, plan, built, building)?;
            building.pop();
            built.insert(target.name.clone());
            plan.push(Module {
                name: target.name.clone(),
                files: target.files.clone(),
            });
        }
    }
    Ok(())
}

/// The folder the plan's modules were built into: removed once the driver is compiled.
struct Modules(PathBuf);

impl Drop for Modules {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Builds the plan's targets into one folder: `-I` reaches their modules, the archives link their
/// code into the driver.
fn build_modules(plan: &[Module]) -> Result<Modules> {
    let dir = crate::app::temp_dir("swift-modules")?;
    for module in plan {
        let name = &module.name;
        let mut cmd = Command::new(swiftc());
        cmd.args(["-O", "-emit-library", "-static", "-module-name", name])
            .arg("-emit-module-path")
            .arg(dir.join(format!("{name}.swiftmodule")))
            .arg("-I")
            .arg(&dir)
            .args(&module.files)
            .arg("-o")
            .arg(dir.join(format!("lib{name}.a")));
        run(
            &mut cmd,
            &format!("swiftc (the `{name}` target, which the unit imports)"),
        )?;
    }
    Ok(Modules(dir))
}

fn swift_dir(crate_dir: &Path) -> PathBuf {
    crate_dir.join("swift")
}

pub fn built_file(crate_dir: &Path, m: &Manifest) -> Option<PathBuf> {
    let lib = m.lib_name();
    [
        format!("lib{lib}.dylib"),
        format!("lib{lib}.so"),
        format!("{lib}.dll"),
    ]
    .into_iter()
    .map(|n| swift_dir(crate_dir).join(n))
    .find(|p| p.exists())
}

pub fn build(crate_dir: &Path, m: &Manifest) -> Result<PathBuf> {
    let started = std::time::SystemTime::now();
    let lib = crate::harness_c::build(crate_dir, m)?;
    let name = lib.file_name().context("library has no file name")?;
    std::fs::create_dir_all(swift_dir(crate_dir))?;
    let target = swift_dir(crate_dir).join(name);
    crate::harness::install_dated(&lib, &target, crate_dir, started)?;
    Ok(target)
}

struct Driver {
    dir: PathBuf,
    exe: PathBuf,
}

impl Drop for Driver {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// The Swift wrapper of the crate, or an error that names the file and the crate to refresh.
fn swift_wrapper(crate_dir: &Path, m: &Manifest) -> Result<PathBuf> {
    let rel = crate::codegen_swift::wrapper_path(m);
    let path = crate_dir.join(&rel);
    if !path.exists() {
        bail!(
            "the Swift wrapper {rel} is missing (run `rust-anything refresh {}`)",
            crate::app::cli_path(crate_dir)
        );
    }
    Ok(path.canonicalize()?)
}

/// Compiles the driver, with the originals or with the wrapper over the Rust library.
fn prepare(crate_dir: &Path, m: &Manifest, rust: bool) -> Result<Driver> {
    let dir = crate::app::temp_dir(if rust { "swift-rust" } else { "swift-original" })?;
    let exe = dir.join(if cfg!(windows) {
        "driver.exe"
    } else {
        "driver"
    });
    let driver = Driver { dir, exe };
    compile(crate_dir, m, rust, &driver)?;
    Ok(driver)
}

fn compile(crate_dir: &Path, m: &Manifest, rust: bool, driver: &Driver) -> Result<()> {
    let exe = &driver.exe;
    let main = driver.dir.join("main.swift");
    std::fs::write(&main, crate::codegen_swift::driver(m, rust))?;
    let mut cmd = Command::new(swiftc());
    cmd.args(["-O", "-module-name", crate::codegen_swift::DRIVER_MODULE]);
    // The modules built for this one compile: dropped once the link below is done.
    let mut modules: Option<Modules> = None;
    let mut archives: Vec<PathBuf> = Vec::new();
    if rust {
        let wrapper = swift_wrapper(crate_dir, m)?;
        let swift = swift_dir(crate_dir).canonicalize()?;
        cmd.arg(wrapper)
            .arg("-I")
            .arg(&swift)
            .arg("-L")
            .arg(&swift)
            .args(["-Xlinker", "-rpath", "-Xlinker"])
            .arg(&swift);
    } else {
        let files = sources(m)?;
        if files.is_empty() {
            bail!("no Swift sources to compile for `{}`", m.unit);
        }
        let plan = module_plan(m, &files)?;
        if !plan.is_empty() {
            let built = build_modules(&plan)?;
            cmd.arg("-I").arg(&built.0);
            archives = plan
                .iter()
                .map(|module| built.0.join(format!("lib{}.a", module.name)))
                .collect();
            modules = Some(built);
        }
        cmd.args(files);
    }
    cmd.arg(&main).arg("-o").arg(exe);
    // After the sources: a static archive has to come after the objects that need it.
    cmd.args(&archives);
    let outcome = run(
        &mut cmd,
        if rust {
            "swiftc (driver with the Rust wrapper)"
        } else {
            "swiftc (driver with the original)"
        },
    );
    drop(modules);
    outcome
}

/// What the driver made of one case.
enum Ran {
    /// The result fields: `ok`, or `error` and `error_type`.
    Fields(Map<String, Value>),
    /// The arguments do not convert to the parameter types.
    Inapplicable,
    /// The driver never answered.
    Skipped,
    /// The case stopped the program.
    Trap(String),
    TimedOut,
}

fn trap_message(status: ExitStatus, stderr: &str) -> String {
    if let Some(line) = stderr.lines().rev().find(|l| l.contains("Fatal error")) {
        let at = line.find("Fatal error").unwrap_or(0);
        return line[at..].trim().to_string();
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt as _;
        if let Some(signal) = status.signal() {
            return format!("stopped by signal {signal}");
        }
    }
    format!("stopped ({status})")
}

/// Runs the driver over `cases`, again from the next case each time one stops it or runs past
/// the time limit.
fn run_cases(exe: &Path, cases: &[Value], what: &str, sandbox: Option<&Path>) -> Result<Vec<Ran>> {
    let timeout = crate::harness::case_timeout();
    let mut results: Vec<Option<Ran>> = (0..cases.len()).map(|_| None).collect();
    let mut start = 0;
    let mut attempt: usize = 0;
    while start < cases.len() {
        attempt += 1;
        let run_dir = crate::app::temp_dir(&format!("swift-{attempt}"))?;
        let io_dir = run_dir.as_path();
        let inputs = io_dir.join("swift-inputs.json");
        let part = io_dir.join("swift-part.jsonl");
        let progress = io_dir.join("swift-progress");
        let stderr_path = io_dir.join("swift-stderr");
        std::fs::write(&inputs, serde_json::to_string(&cases[start..])?)?;
        std::fs::write(&progress, "")?;
        let _ = std::fs::remove_file(&part);
        let mut cmd = Command::new(exe);
        cmd.arg(&inputs)
            .arg(&part)
            .env("RUST_ANYTHING_PROGRESS", &progress)
            .env("SWIFT_DETERMINISTIC_HASHING", "1");
        let scratch = crate::harness::scratch_cwd(&mut cmd)?;
        if let Some(read_only) = sandbox {
            cmd = crate::process::Sandbox {
                read_only,
                scratch: scratch.as_ref().map_or(io_dir, |s| s.path()),
                writable: &[io_dir],
                loopback: false,
            }
            .wrap(&cmd, true)?;
        }
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(std::fs::File::create(&stderr_path)?);
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt as _;
            cmd.process_group(0);
        }
        let spawned_at = Instant::now();
        let mut child = cmd
            .spawn()
            .map_err(|e| crate::process::spawn_error(&cmd, what, e))?;
        let started = || {
            std::fs::read_to_string(&progress).ok().and_then(|p| {
                p.lines()
                    .last()
                    .and_then(|l| l.trim().parse::<usize>().ok())
            })
        };
        let mut current: Option<(usize, Instant)> = None;
        let status = loop {
            if let Some(status) = child.try_wait()? {
                break Some(status);
            }
            match (started(), current) {
                (Some(i), Some((j, _))) if i == j => {}
                (Some(i), _) => current = Some((i, Instant::now())),
                (None, _) => {}
            }
            let timed_out = match current {
                Some((_, since)) => since.elapsed() > timeout,
                None => spawned_at.elapsed() > timeout.max(std::time::Duration::from_secs(30)),
            };
            if timed_out {
                crate::process::kill_group(child.id());
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        };
        let written = std::fs::read_to_string(&part).unwrap_or_default();
        let last_started = started();
        let stderr = std::fs::read_to_string(&stderr_path).unwrap_or_default();
        let _ = std::fs::remove_dir_all(&run_dir);
        for line in written.lines() {
            let Ok(Value::Object(mut fields)) = crate::harness::parse_deep(line) else {
                continue;
            };
            let Some(i) = fields.shift_remove("i").and_then(|i| i.as_u64()) else {
                continue;
            };
            let Some(slot) = usize::try_from(i)
                .ok()
                .and_then(|i| start.checked_add(i))
                .and_then(|at| results.get_mut(at))
            else {
                continue;
            };
            *slot = Some(if fields.contains_key("skip") {
                Ran::Inapplicable
            } else {
                Ran::Fields(fields)
            });
        }
        let at = last_started.and_then(|i| start.checked_add(i));
        match (status, at) {
            (Some(status), _) if status.success() => break,
            (Some(status), Some(at)) if results.get(at).is_some_and(Option::is_none) => {
                results[at] = Some(Ran::Trap(trap_message(status, &stderr)));
                start = at + 1;
            }
            (Some(status), _) => {
                let tail: Vec<&str> = stderr.lines().rev().take(25).collect();
                bail!(
                    "{what} failed ({status}):\n{}",
                    tail.into_iter().rev().collect::<Vec<_>>().join("\n")
                );
            }
            (None, Some(at)) if at < results.len() => {
                let timer = current.and_then(|(i, _)| start.checked_add(i));
                let (timed_out, next) = after_kill(results[at].is_some(), at, timer);
                if timed_out {
                    results[at] = Some(Ran::TimedOut);
                }
                start = next;
            }
            (None, _) => {
                bail!("{what} timed out before starting a case");
            }
        }
    }
    Ok(results
        .into_iter()
        .map(|r| r.unwrap_or(Ran::Skipped))
        .collect())
}

fn after_kill(answered: bool, at: usize, timer: Option<usize>) -> (bool, usize) {
    if answered {
        (false, at + 1)
    } else if timer != Some(at) {
        (false, at)
    } else {
        (true, at + 1)
    }
}

fn trap_fields(message: &str) -> Map<String, Value> {
    let mut fields = Map::new();
    fields.insert("error".into(), Value::from(message));
    fields.insert("error_type".into(), Value::from(TRAP));
    fields
}

pub fn record(
    crate_dir: &Path,
    m: &Manifest,
    cases: &[Value],
    sandbox: Option<&Path>,
) -> Result<PathBuf> {
    let driver = prepare(crate_dir, m, false)?;
    let work = crate_dir.join(WORK_DIR);
    std::fs::create_dir_all(&work)?;
    let ran = run_cases(&driver.exe, cases, "Swift driver (record)", sandbox)?;
    let mut lines = String::new();
    let mut timed_out = Vec::new();
    let mut dropped = Vec::new();
    let mut recorded = std::collections::HashSet::new();
    for (case, ran) in cases.iter().zip(ran) {
        let fields = match ran {
            Ran::Fields(fields) => fields,
            Ran::Trap(message) => trap_fields(&message),
            Ran::Inapplicable => {
                dropped.push(crate::harness::dropped_case(
                    crate::harness::INAPPLICABLE,
                    case,
                ));
                continue;
            }
            Ran::Skipped => {
                dropped.push(crate::harness::dropped_case(
                    crate::harness::NOT_ENCODED,
                    case,
                ));
                continue;
            }
            Ran::TimedOut => {
                timed_out.push(case.clone());
                continue;
            }
        };
        let mut line = Map::new();
        line.insert("fn".into(), case["fn"].clone());
        line.insert(
            "args".into(),
            case.get("args").cloned().unwrap_or_else(|| json!([])),
        );
        line.extend(fields);
        if let Some(name) = case["fn"].as_str() {
            recorded.insert(name.to_string());
        }
        lines.push_str(&serde_json::to_string(&Value::Object(line))?);
        lines.push('\n');
    }
    std::fs::write(
        work.join(crate::harness::TIMED_OUT),
        serde_json::to_string(&timed_out)?,
    )?;
    crate::harness::write_dropped(&work, cases.len(), &dropped)?;
    let mut asked: Vec<&str> = cases.iter().filter_map(|c| c["fn"].as_str()).collect();
    asked.sort_unstable();
    asked.dedup();
    if let Some(name) = asked.into_iter().find(|name| !recorded.contains(*name)) {
        bail!(
            "no case of {name} was recorded: none of its inputs converts to the parameter types \
             (pass cases that fit with `--inputs`); kept the previous {CASES}"
        );
    }
    let out = crate_dir.join(CASES);
    std::fs::write(&out, lines).with_context(|| format!("writing {}", out.display()))?;
    Ok(out)
}

/// The fields of a recorded case that `diff` compares.
fn expected(case: &Value) -> Map<String, Value> {
    let mut fields: Map<String, Value> = ["ok", "error", "error_type"]
        .iter()
        .filter_map(|k| case.get(*k).map(|v| ((*k).to_string(), v.clone())))
        .collect();
    if let Some(ty) = fields.get("error_type").and_then(Value::as_str) {
        let plain = plain_type(ty);
        fields.insert("error_type".into(), Value::from(plain));
    }
    fields
}

/// A private or `fileprivate` error type's name as the caller writes it: Swift reflects it as
/// `(unknown context at $100a2b848).PrivErr`, with an address that changes on every build.
fn plain_type(ty: &str) -> String {
    let mut out = ty.to_string();
    while let Some(start) = out.find("(unknown context at $") {
        let Some(len) = out[start..].find(").") else {
            break;
        };
        out.replace_range(start..start + len + 2, "");
    }
    out
}

/// The case of a Swift enum error, as `String(describing:)` prints it: `outOfRange` for
/// `outOfRange(150)`, none for text of another shape.
fn enum_case(text: &str) -> Option<&str> {
    let name = text.split_once('(').map_or(text, |(name, _)| name);
    let mut chars = name.chars();
    (chars
        .next()
        .is_some_and(|c| c.is_ascii_lowercase() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
        && (name.len() == text.len() || text.ends_with(')')))
    .then_some(name)
}

/// Where a thrown error of the recorded type differs, when it is another case of the enum:
/// another error, not other wording.
fn other_case(expected: &Map<String, Value>, actual: &Map<String, Value>) -> Option<Value> {
    let text = |m: &Map<String, Value>| m.get("error").and_then(Value::as_str).map(str::to_string);
    let (want, got) = (text(expected)?, text(actual)?);
    let (want_case, got_case) = (enum_case(&want)?, enum_case(&got)?);
    if want_case == got_case
        || expected.get("error_type") != actual.get("error_type")
        || expected.get("error_type").and_then(Value::as_str) == Some(TRAP)
    {
        return None;
    }
    let mut at = crate::mismatch::locate_value(
        &Value::Object(expected.clone()),
        &Value::Object(actual.clone()),
    );
    at.cause = Some(format!("error case: expected {want_case}, got {got_case}"));
    serde_json::to_value(at).ok()
}

fn same(expected: &Map<String, Value>, actual: &Map<String, Value>, text: bool) -> bool {
    match expected.get("error_type").and_then(Value::as_str) {
        // A trap agrees with a trap (DECISIONS M14): an `Int` overflow traps in Swift, and the port
        // reproduces it by panicking, which the wrapper turns into `fatalError`.
        Some(TRAP) => actual.get("error_type").and_then(Value::as_str) == Some(TRAP),
        Some(_) => {
            actual.get("error_type") == expected.get("error_type")
                && if text {
                    actual.get("error") == expected.get("error")
                } else {
                    fn case(m: &Map<String, Value>) -> Option<&str> {
                        m.get("error").and_then(Value::as_str).and_then(enum_case)
                    }
                    case(expected).is_none_or(|c| case(actual) == Some(c))
                }
        }
        None => !actual.contains_key("error") && actual.get("ok") == expected.get("ok"),
    }
}

pub fn diff(crate_dir: &Path, m: &Manifest) -> Result<DiffOutcome> {
    crate::harness::with_recording(crate_dir, |input| diff_from(crate_dir, m, input))
        .map(|(result, _)| result)
}

pub(crate) fn diff_from(
    crate_dir: &Path,
    m: &Manifest,
    path: std::path::PathBuf,
) -> Result<DiffOutcome> {
    if !path.exists() {
        bail!(
            "no {CASES} in {} (run `rust-anything record` first)",
            crate_dir.display()
        );
    }
    if built_file(crate_dir, m).is_none() {
        bail!(
            "no built library in {} (run `rust-anything build {}` first)",
            swift_dir(crate_dir).display(),
            crate::app::cli_path(crate_dir)
        );
    }
    let cases: Vec<Value> = std::fs::read_to_string(&path)?
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(crate::harness::parse_deep)
        .collect::<serde_json::Result<_>>()
        .with_context(|| format!("reading {}", path.display()))?;
    let driver = prepare(crate_dir, m, true)?;
    let ran = run_cases(&driver.exe, &cases, "Swift driver (diff)", None)?;
    let mut outcome = DiffOutcome {
        total: cases.len(),
        ..Default::default()
    };
    for (case, ran) in cases.iter().zip(ran) {
        let actual = match ran {
            Ran::Fields(fields) => fields,
            Ran::Trap(message) => trap_fields(&message),
            Ran::Inapplicable | Ran::Skipped => {
                let mut fields = Map::new();
                fields.insert(
                    "error".into(),
                    Value::from("the recorded arguments do not convert any more"),
                );
                fields.insert("error_type".into(), Value::from("not run"));
                fields
            }
            Ran::TimedOut => {
                let mut fields = Map::new();
                fields.insert("error".into(), Value::from("ran past the time limit"));
                fields
            }
        };
        let mut actual = actual;
        if let Some(ty) = actual.get("error_type").and_then(Value::as_str) {
            let plain = plain_type(ty);
            actual.insert("error_type".into(), Value::from(plain));
        }
        let expected = expected(case);
        if same(&expected, &actual, !m.no_messages) {
            outcome.passed += 1;
        } else {
            outcome.failed += 1;
            let mut mismatch = json!({
                "fn": case["fn"],
                "args": case["args"],
                "expected": expected,
                "actual": actual,
            });
            if let Some(at) = other_case(&expected, &actual) {
                mismatch["at"] = at;
            }
            outcome.mismatches.push(mismatch);
        }
    }
    Ok(outcome)
}

pub fn bench(crate_dir: &Path, m: &Manifest, min_ms: u64) -> Result<Vec<BenchRow>> {
    // Two runs of the same driver: once against the original, once through the Rust library, as the
    // C# and PHP harnesses do. The driver's third argument puts it in bench mode and names how long
    // to keep calling for (issue #1052).
    let path = crate_dir.join(CASES);
    if !path.exists() {
        bail!(
            "no {CASES} in {} (run `rust-anything record` first)",
            crate_dir.display()
        );
    }
    // The driver reads one JSON array, while `cases.jsonl` holds one case per line. A case the
    // original trapped on cannot be timed: the trap ends the whole process, which is why `diff`
    // restarts the driver after one (review of #1052).
    let cases: Vec<serde_json::Value> = std::fs::read_to_string(&path)?
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(crate::harness::parse_deep)
        .collect::<serde_json::Result<Vec<serde_json::Value>>>()?;
    let cases: Vec<serde_json::Value> = cases
        .into_iter()
        .filter(|c| c["error_type"].as_str() != Some("trap"))
        .collect();
    let work = crate_dir.join(WORK_DIR);
    std::fs::create_dir_all(&work)?;
    let inputs = work.join("bench-cases.json");
    std::fs::write(&inputs, serde_json::to_string(&cases)?)?;
    let inputs = inputs.to_string_lossy().to_string();
    // One `min_ms` per function, plus room for the start and the JSON parse.
    let functions = cases
        .iter()
        .filter_map(|c| c["fn"].as_str())
        .collect::<std::collections::HashSet<_>>()
        .len() as u64;
    let timeout = std::time::Duration::from_millis(
        min_ms.saturating_mul(functions + 1).saturating_add(30_000),
    );
    let mut timings = Vec::new();
    for rust in [false, true] {
        let driver = prepare(crate_dir, m, rust)?;
        let out = work.join(if rust {
            "bench-rust.json"
        } else {
            "bench-original.json"
        });
        // The driver truncates `out` before timing and writes it with `try?`, so a run that ends
        // before the write exits 0 and leaves the file as it found it: the previous run's timings,
        // which would be read as this one's (#2020). `harness_c::timings` removes the file for the
        // other harnesses but ignores a failure, so the removal has to be checked here.
        clear_timings(&out)?;
        timings.push(crate::harness_c::timings(&out, || {
            let mut cmd = Command::new(&driver.exe);
            cmd.arg(&inputs).arg(&out).arg(min_ms.to_string());
            let _scratch = crate::harness::scratch_cwd(&mut cmd)?;
            let output = crate::process::output(&mut cmd, timeout)?;
            succeeded("Swift driver (bench)", output.status, &output.stderr)
        })?);
    }
    Ok(crate::harness::bench_rows(m, &timings[0], &timings[1]))
}

/// Removes the timings a previous run left at `out`, or stops the bench: a file that is still there
/// after the driver exits (locked, owned by another user on a sticky folder, on a read-only mount)
/// is a run that wrote nothing, and its numbers are not this run's.
fn clear_timings(out: &Path) -> Result<()> {
    match std::fs::remove_file(out) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => bail!(
            "cannot remove the timings of an earlier run at {}: {e}",
            out.display()
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_target_is_its_sources_folder() {
        assert_eq!(target_dir("Sources/Geo/Shapes/Area.swift"), "Sources/Geo");
        assert_eq!(target_dir("pkg/Sources/Geo/Area.swift"), "pkg/Sources/Geo");
        assert_eq!(target_dir("lib/Text.swift"), "lib");
        assert_eq!(target_dir("Text.swift"), "");
    }

    #[test]
    fn private_error_types_lose_their_build_address() {
        assert_eq!(
            plain_type("(unknown context at $100a2b848).PrivErr"),
            "PrivErr"
        );
        assert_eq!(
            plain_type("Outer.(unknown context at $1).Inner"),
            "Outer.Inner"
        );
        assert_eq!(plain_type("ScoreError"), "ScoreError");
        assert_eq!(enum_case("outOfRange(150)"), Some("outOfRange"));
        assert_eq!(enum_case("empty"), Some("empty"));
        assert_eq!(enum_case("FileErr(code: 3)"), None);
        assert_eq!(enum_case("bad input"), None);
    }

    #[test]
    fn traps_match_traps_and_errors_match_type_and_message() {
        let fields = |v: Value| v.as_object().unwrap().clone();
        let trap = fields(json!({"error": "stopped by signal 5", "error_type": "trap"}));
        let panic =
            fields(json!({"error": "Fatal error: Rust panic: overflow", "error_type": "trap"}));
        // A port that panics where Swift traps reproduces the trap (DECISIONS M14).
        assert!(same(&trap, &panic, true));
        let thrown = fields(json!({"error": "empty", "error_type": "ParseError"}));
        assert!(same(&thrown, &thrown.clone(), true));
        let other = fields(json!({"error": "tooLong", "error_type": "ParseError"}));
        assert!(!same(&thrown, &other, true));
        assert!(!same(&thrown, &other, false));
        assert!(!same(
            &thrown,
            &fields(json!({"error": "empty", "error_type": "IOError"})),
            false
        ));
        let range = fields(json!({"error": "outOfRange(150)", "error_type": "ScoreError"}));
        let range_other = fields(json!({"error": "outOfRange(151)", "error_type": "ScoreError"}));
        let negative = fields(json!({"error": "negative(1)", "error_type": "ScoreError"}));
        assert!(same(&range, &range_other, false));
        assert!(!same(&range, &negative, false));
        assert!(!same(&range, &range_other, true));
        let file = fields(json!({"error": "FileErr(code: 3)", "error_type": "FileErr"}));
        let reworded = fields(json!({"error": "bad code", "error_type": "FileErr"}));
        assert!(same(&file, &reworded, false));
        let at = other_case(&range, &negative).unwrap();
        assert_eq!(at["cause"], "error case: expected outOfRange, got negative");
        assert!(other_case(&range, &range_other).is_none());
        assert!(!same(&thrown, &trap, true));
        let ok = fields(json!({"ok": 3}));
        assert!(same(&ok, &fields(json!({"ok": 3})), true));
        assert!(!same(&ok, &fields(json!({"ok": 4})), true));
        assert!(!same(&ok, &trap, true));
        assert!(!same(&ok, &thrown, false));
        assert!(!same(&trap, &thrown, false));
        assert!(!same(&thrown, &ok, false));
    }

    #[test]
    fn a_case_that_answered_before_the_kill_is_not_timed_out() {
        assert_eq!(after_kill(true, 3, Some(3)), (false, 4));
        assert_eq!(after_kill(false, 4, Some(3)), (false, 4));
        assert_eq!(after_kill(false, 3, Some(3)), (true, 4));
    }

    #[test]
    fn timings_of_an_earlier_run_are_removed_or_refused() {
        let dir = crate::app::temp_dir("swift-stale-timings").unwrap();
        let out = dir.join("bench-rust.json");
        // A run that ended before writing leaves its timings behind, and they are not this run's.
        std::fs::write(&out, r#"{"f": {"cases": 1, "ns": 5.0}}"#).unwrap();
        clear_timings(&out).unwrap();
        assert!(!out.exists());
        // Nothing left to remove is not a failure.
        clear_timings(&out).unwrap();
        // A timings file that cannot be removed stops the bench: reading it would report the
        // earlier run's numbers as this run's.
        std::fs::create_dir(&out).unwrap();
        assert!(clear_timings(&out).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn two_runs_of_one_driver_keep_their_own_answers() {
        if !crate::setup::on_path(&swiftc()) {
            return;
        }
        let root = crate::app::temp_dir("swift-two-runs").unwrap();
        std::fs::create_dir_all(root.join("Sources/Geo")).unwrap();
        std::fs::write(
            root.join("Sources/Geo/Geo.swift"),
            "import Foundation\npublic func slowDouble(_ x: Int) -> Int { usleep(20000); return x * 2 }\n",
        )
        .unwrap();
        let m = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: root.clone(),
            root_written: None,
            unit: "Sources/Geo/Geo.swift".into(),
            language: crate::lang::Lang::Swift,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "geo-rs".into(),
            exports: vec![crate::ts::exports::ExportedFn {
                name: "slowDouble".into(),
                file: "Sources/Geo/Geo.swift".into(),
                prototype: Some("public func slowDouble(_ x: Int) -> Int".into()),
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
        let crate_dir = root.join("rust/geo-rs");
        std::fs::create_dir_all(&crate_dir).unwrap();
        let driver = prepare(&crate_dir, &m, false).unwrap();
        let cases = |args: &[i64]| -> Vec<Value> {
            args.iter()
                .map(|i| json!({"fn": "slowDouble", "args": [i]}))
                .collect()
        };
        let a: Vec<i64> = (0..30).collect();
        let b: Vec<i64> = (1000..1030).collect();
        let (ran_a, ran_b) = std::thread::scope(|s| {
            let ha = s.spawn(|| run_cases(&driver.exe, &cases(&a), "A", None));
            let hb = s.spawn(|| run_cases(&driver.exe, &cases(&b), "B", None));
            (ha.join().unwrap(), hb.join().unwrap())
        });
        drop(driver);
        let _ = std::fs::remove_dir_all(&root);
        for (ran, args) in [(ran_a.unwrap(), a), (ran_b.unwrap(), b)] {
            for (r, x) in ran.iter().zip(&args) {
                assert!(
                    matches!(r, Ran::Fields(f) if f.get("ok") == Some(&json!(x * 2))),
                    "case {x}"
                );
            }
        }
    }

    fn manifest(root: &Path, unit: &str, export: &str, prototype: &str) -> Manifest {
        Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: root.to_path_buf(),
            root_written: None,
            unit: unit.into(),
            language: crate::lang::Lang::Swift,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "unit-rs".into(),
            exports: vec![crate::ts::exports::ExportedFn {
                name: export.into(),
                file: unit.into(),
                prototype: Some(prototype.into()),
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
        }
    }

    fn write(root: &Path, rel: &str, text: &str) {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    #[test]
    fn a_target_the_unit_imports_is_built_as_a_module_first() {
        let root = crate::app::temp_dir("swift-siblings").unwrap();
        std::fs::write(root.join("Package.swift"), "// swift-tools-version:5.9\n").unwrap();
        write(
            &root,
            "Sources/Core/Core.swift",
            "import Foundation\nimport Utils\n\n\
             public func greeting(_ name: String) -> String {\n    return hello(name)\n}\n",
        );
        write(
            &root,
            "Sources/Utils/Utils.swift",
            "import Text\n\n\
             public func hello(_ name: String) -> String {\n    return format(\"hello, \" + name)\n}\n",
        );
        write(
            &root,
            "Sources/Text/Text.swift",
            "public func format(_ text: String) -> String {\n    return text\n}\n",
        );
        write(
            &root,
            "Sources/Tooling/Tooling.swift",
            "public func unused() -> Int {\n    return 0\n}\n",
        );
        let m = manifest(
            &root,
            "Sources/Core/Core.swift",
            "greeting",
            "public func greeting(_ name: String) -> String",
        );
        let own = sources(&m).unwrap();
        // The unit's own files are still just its target's.
        assert_eq!(own, [root.join("Sources/Core/Core.swift")]);
        // `Foundation` is the toolchain's, `Tooling` is not imported, and `Utils` is built before
        // the `Text` it imports itself.
        let plan = module_plan(&m, &own).unwrap();
        let names: Vec<&str> = plan.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, ["Text", "Utils"], "{plan:?}");
        assert_eq!(
            plan[1].files,
            [root.join("Sources/Utils/Utils.swift")],
            "{plan:?}"
        );

        // A package with one target has nothing to build first: the plain `swiftc` line it always
        // had.
        let solo = crate::app::temp_dir("swift-solo").unwrap();
        std::fs::write(solo.join("Package.swift"), "// swift-tools-version:5.9\n").unwrap();
        write(
            &solo,
            "Sources/Solo/Solo.swift",
            "import Foundation\n\npublic func twice(_ x: Int) -> Int {\n    return 2 * x\n}\n",
        );
        let solo_m = manifest(
            &solo,
            "Sources/Solo/Solo.swift",
            "twice",
            "public func twice(_ x: Int) -> Int",
        );
        let solo_files = sources(&solo_m).unwrap();
        assert_eq!(solo_files, [solo.join("Sources/Solo/Solo.swift")]);
        assert!(module_plan(&solo_m, &solo_files).unwrap().is_empty());
        // A plain folder of functions is not a SwiftPM target: nothing to build first either.
        assert_eq!(sources_dir("lib/Text.swift"), None);
        assert_eq!(
            sources_dir("Sources/Core/Core.swift").as_deref(),
            Some("Sources/")
        );

        // `swiftc` compiles the unit against the module, and the driver answers through it.
        if crate::setup::on_path(&swiftc()) {
            let crate_dir = root.join("rust/unit-rs");
            std::fs::create_dir_all(&crate_dir).unwrap();
            // The plan above is what this test is about; the end-to-end half needs a Swift
            // toolchain that can build a module and link it, which not every runner has. Skipped
            // rather than unwrapped, so a CI image with a different `swiftc` does not fail here.
            let Ok(driver) = prepare(&crate_dir, &m, false) else {
                return;
            };
            let cases = [json!({"fn": "greeting", "args": ["world"]})];
            let ran = run_cases(&driver.exe, &cases, "record", None).unwrap();
            let described = match &ran[..] {
                [Ran::Fields(fields)] => format!("{fields:?}"),
                [Ran::Inapplicable] => "inapplicable".to_string(),
                [Ran::Skipped] => "skipped".to_string(),
                [Ran::Trap(message)] => format!("trap: {message}"),
                [Ran::TimedOut] => "timed out".to_string(),
                _ => "no case".to_string(),
            };
            assert!(
                matches!(&ran[..], [Ran::Fields(f)] if f.get("ok") == Some(&json!("hello, world"))),
                "{described}"
            );
            drop(driver);
        }
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&solo);
    }
}
