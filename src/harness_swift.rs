//! The Swift side of record, build and diff. A generated `main.swift` driver is compiled by
//! `swiftc` with the unit's target sources to record, and with the generated wrapper over the
//! Rust library to diff. Swift stops the whole program on a trap (an overflow, `!` on nil), so
//! the driver runs in a loop: a case that stops it is kept as a trap, and the driver starts
//! again on the next case.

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

fn swiftc() -> String {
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

/// The non-test, non-UI sources of the targets holding the unit's exports, without entry points.
fn sources(m: &Manifest) -> Result<Vec<PathBuf>> {
    let ws = crate::lang::swift::discover(&m.root)?;
    let mut targets: Vec<String> = m
        .exports
        .iter()
        .map(|f| target_dir(&f.file))
        .chain(m.js_only.iter().map(|j| target_dir(&j.file)))
        .collect();
    targets.sort();
    targets.dedup();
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
    if rust {
        let wrapper = crate_dir
            .join(crate::codegen_swift::wrapper_path(m))
            .canonicalize()
            .context("the Swift wrapper is missing (run `rust-anything refresh`)")?;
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
        cmd.args(files);
    }
    cmd.arg(&main).arg("-o").arg(exe);
    run(
        &mut cmd,
        if rust {
            "swiftc (driver with the Rust wrapper)"
        } else {
            "swiftc (driver with the original)"
        },
    )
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
            .env("RUST_ANYTHING_PROGRESS", &progress);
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
                #[cfg(unix)]
                {
                    let _ = Command::new("/bin/kill")
                        .args(["-KILL", "--", &format!("-{}", child.id())])
                        .stderr(Stdio::null())
                        .status();
                }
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
    ["ok", "error", "error_type"]
        .iter()
        .filter_map(|k| case.get(*k).map(|v| ((*k).to_string(), v.clone())))
        .collect()
}

fn same(expected: &Map<String, Value>, actual: &Map<String, Value>) -> bool {
    match expected.get("error_type").and_then(Value::as_str) {
        // A trap agrees with a trap (DECISIONS M14): an `Int` overflow traps in Swift, and the port
        // reproduces it by panicking, which the wrapper turns into `fatalError`.
        Some(TRAP) => actual.get("error_type").and_then(Value::as_str) == Some(TRAP),
        Some(_) => {
            actual.get("error_type") == expected.get("error_type")
                && actual.get("error") == expected.get("error")
        }
        None => !actual.contains_key("error") && actual.get("ok") == expected.get("ok"),
    }
}

pub fn diff(crate_dir: &Path, m: &Manifest) -> Result<DiffOutcome> {
    let path = crate_dir.join(CASES);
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
                trap_fields("the recorded arguments do not convert any more")
            }
            Ran::TimedOut => {
                let mut fields = Map::new();
                fields.insert("error".into(), Value::from("ran past the time limit"));
                fields
            }
        };
        let expected = expected(case);
        if same(&expected, &actual) {
            outcome.passed += 1;
        } else {
            outcome.failed += 1;
            outcome.mismatches.push(json!({
                "fn": case["fn"],
                "args": case["args"],
                "expected": expected,
                "actual": actual,
            }));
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
        let mut cmd = Command::new(&driver.exe);
        cmd.arg(&inputs).arg(&out).arg(min_ms.to_string());
        let _scratch = crate::harness::scratch_cwd(&mut cmd)?;
        let output = crate::process::output(&mut cmd, timeout)?;
        succeeded("Swift driver (bench)", output.status, &output.stderr)?;
        timings.push(serde_json::from_str::<serde_json::Value>(
            &std::fs::read_to_string(&out)?,
        )?);
    }
    let (Some(original), Some(rust)) = (timings[0].as_object(), timings[1].as_object()) else {
        bail!("the Swift bench wrote something that is not a JSON object");
    };
    Ok(crate::harness::bench_rows(m, original, rust))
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
    fn traps_match_traps_and_errors_match_type_and_message() {
        let fields = |v: Value| v.as_object().unwrap().clone();
        let trap = fields(json!({"error": "stopped by signal 5", "error_type": "trap"}));
        let panic =
            fields(json!({"error": "Fatal error: Rust panic: overflow", "error_type": "trap"}));
        // A port that panics where Swift traps reproduces the trap (DECISIONS M14).
        assert!(same(&trap, &panic));
        let thrown = fields(json!({"error": "empty", "error_type": "ParseError"}));
        assert!(same(&thrown, &thrown.clone()));
        let other = fields(json!({"error": "tooLong", "error_type": "ParseError"}));
        assert!(!same(&thrown, &other));
        assert!(!same(&thrown, &trap));
        let ok = fields(json!({"ok": 3}));
        assert!(same(&ok, &fields(json!({"ok": 3}))));
        assert!(!same(&ok, &fields(json!({"ok": 4}))));
        assert!(!same(&ok, &trap));
    }

    #[test]
    fn a_case_that_answered_before_the_kill_is_not_timed_out() {
        assert_eq!(after_kill(true, 3, Some(3)), (false, 4));
        assert_eq!(after_kill(false, 4, Some(3)), (false, 4));
        assert_eq!(after_kill(false, 3, Some(3)), (true, 4));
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
            end_state: None,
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
}
