//! `fuzz` finds what the recording missed, and `record --pin-clock` makes clock and random
//! numbers recordable. The TS tests build a real napi port (`node` and cargo), and the Python
//! tests build a real PyO3 port (`python3` and cargo).

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;
#[cfg(unix)]
use std::process::{Child, ExitStatus};

use rust_anything::bridge::{self, Kind};
use rust_anything::harness::{self, DiffOptions, RecordOptions};

/// A TS repository with one file, bridged with napi into `<repo>/rust/unit`.
fn bridged(name: &str, file: &str, source: &str, port: &str) -> (PathBuf, PathBuf) {
    let repo = std::env::temp_dir().join(format!("rust-anything-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&repo);
    std::fs::create_dir_all(repo.join("src")).unwrap();
    std::fs::write(
        repo.join("package.json"),
        format!(r#"{{ "name": "{name}", "private": true, "type": "module" }}"#),
    )
    .unwrap();
    std::fs::write(repo.join("src").join(file), source).unwrap();
    let dir = repo.join("rust/unit");
    bridge::bridge(&bridge::Options {
        root: &repo,
        unit: &format!("src/{file}"),
        kind: Some(Kind::Napi),
        out: Some(dir.clone()),
        // One package name per test: tests that share a name share a library in the build cache
        // while they run side by side, and one that plants a bug in `sum3` must not load the
        // `sum3` another test built correctly.
        name: Some(format!("{name}-rs")),
        force: false,
        keep: Vec::new(),
        lang: None,
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    })
    .unwrap();
    std::fs::write(dir.join("src/port.rs"), port).unwrap();
    bridge::refresh(&dir).unwrap();
    (repo, dir)
}

/// A Python repository with one file, bridged with PyO3 into `<repo>/rust/unit`.
fn bridged_py(
    name: &str,
    file: &str,
    crate_name: &str,
    source: &str,
    port: &str,
) -> (PathBuf, PathBuf) {
    let repo = std::env::temp_dir().join(format!("rust-anything-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&repo);
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(
        repo.join("pyproject.toml"),
        format!("[project]\nname = \"{name}\"\nversion = \"0.1.0\"\n"),
    )
    .unwrap();
    std::fs::write(repo.join(file), source).unwrap();
    let dir = repo.join("rust/unit");
    bridge::bridge(&bridge::Options {
        root: &repo,
        unit: file,
        kind: Some(Kind::Pyo3),
        out: Some(dir.clone()),
        name: Some(crate_name.into()),
        force: false,
        keep: Vec::new(),
        lang: None,
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    })
    .unwrap();
    std::fs::write(dir.join("src/port.rs"), port).unwrap();
    bridge::refresh(&dir).unwrap();
    (repo, dir)
}

fn record(dir: &Path, count: usize) -> harness::RecordOutcome {
    harness::record(&RecordOptions {
        crate_dir: dir,
        count,
        inputs: None,
        module: None,
        resolve_from: None,
        node_args: &[],
        sandbox: false,
    })
    .unwrap()
}

#[cfg(unix)]
struct ChildGuard(Option<Child>);

#[cfg(unix)]
impl ChildGuard {
    fn child(&mut self) -> &mut Child {
        self.0.as_mut().unwrap()
    }

    fn wait(mut self) -> std::io::Result<ExitStatus> {
        let status = self.child().wait();
        if status.is_ok() {
            drop(self.0.take());
        }
        status
    }
}

#[cfg(unix)]
impl Drop for ChildGuard {
    fn drop(&mut self) {
        if let Some(mut child) = self.0.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

#[cfg(unix)]
#[test]
fn child_guard_kills_and_reaps_child_on_drop() {
    let child = Command::new("sleep").arg("30").spawn().unwrap();
    let pid = child.id().to_string();
    drop(ChildGuard(Some(child)));

    let status = Command::new("kill").args(["-0", &pid]).status().unwrap();
    assert!(!status.success(), "child process {pid} survived guard drop");
}

fn diff(dir: &Path) -> harness::DiffOutcome {
    harness::diff(&DiffOptions {
        crate_dir: dir,
        module: None,
        ignore_key_order: false,
        float_tolerance: None,
        node_args: &[],
    })
    .unwrap()
}

/// What a failing test needs to say about the library it ran: CI could not show why a fuzz run
/// found nothing in a port that has a bug, so say which library was loaded, when it was built, and
/// who owns the shared build folder for this package name.
fn evidence(dir: &Path) -> String {
    use sha2::{Digest, Sha256};
    let mut out = String::new();
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|e| e == "node") {
            let bytes = std::fs::read(&path).unwrap_or_default();
            let hash = Sha256::digest(&bytes);
            let modified = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
            out += &format!(
                "{}: {} bytes, sha256 {:x?}, modified {:?}\n",
                path.display(),
                bytes.len(),
                &hash[..6],
                modified
            );
        }
    }
    let port = std::fs::read_to_string(dir.join("src/port.rs")).unwrap_or_default();
    out += &format!(
        "port.rs has the planted branch: {}\n",
        port.contains("a > 1.0")
    );
    if let Ok(target) = rust_anything::cache::target_for(dir) {
        out += &format!(
            "target: {} (shared: {})\n",
            target.dir.display(),
            target.shared
        );
    }
    let owners = rust_anything::cache::shared_dir().join("owners.json");
    out += &format!(
        "owners.json: {}\n",
        std::fs::read_to_string(owners)
            .unwrap_or_default()
            .replace('\n', " ")
    );
    out
}

fn behavior(dir: &Path) -> bool {
    let gate = rust_anything::gate::gate(dir, &[]).unwrap();
    let check = gate
        .checks
        .iter()
        .find(|c| c.name == "behavior")
        .unwrap_or_else(|| panic!("no behavior check: {:?}", gate.checks));
    if !check.passed {
        // Say why: the checks around it show a stale build or a recording problem.
        eprintln!("behavior failed: {}\n{}", check.detail, evidence(dir));
        for c in &gate.checks {
            eprintln!(
                "  {} {}: {}",
                if c.passed { "pass" } else { "FAIL" },
                c.name,
                c.detail
            );
        }
    }
    check.passed
}

#[test]
fn fuzz_finds_a_mismatch_the_recording_missed_and_keep_makes_gate_fail() {
    if !common::have("node") {
        return;
    }
    let (repo, dir) = bridged(
        "fuzz",
        "calc.ts",
        "export function sum3(a: number, b: number, c: number): number {\n  return a + b + c\n}\n",
        "pub fn sum3(a: f64, b: f64, c: f64) -> Result<f64, String> {\n    \
         if a > 1.0 && b > 1.0 && c > 1.0 {\n        Ok(a + b)\n    } else {\n        \
         Ok(a + b + c)\n    }\n}\n",
    );
    record(&dir, 2);
    harness::build(&dir).unwrap();
    let recorded = diff(&dir);
    assert_eq!(recorded.failed, 0, "{:?}", recorded.mismatches);
    assert!(behavior(&dir), "the recorded cases all match");
    let before = std::fs::read_to_string(dir.join(harness::CASES)).unwrap();

    let fuzz = |extra: &[&str]| {
        let out = common::cli()
            .args(["fuzz", "--seed", "7", "--cases", "100", "--json"])
            .args(extra)
            .arg(&dir)
            .output()
            .unwrap();
        let report: serde_json::Value = serde_json::from_slice(&out.stdout)
            .unwrap_or_else(|_| panic!("{}", String::from_utf8_lossy(&out.stderr)));
        (out.status.code(), report)
    };
    let (code, found) = fuzz(&[]);
    assert_eq!(code, Some(1), "{found}\n{}", evidence(&dir));
    assert_eq!(found["seed"], 7);
    let failed = found["failed"].as_u64().unwrap();
    assert!(failed > 0, "{found}");
    assert!(
        found["mismatches"]
            .as_array()
            .unwrap()
            .iter()
            .all(|m| m["fn"] == "sum3"),
        "{found}"
    );
    assert_eq!(found["kept"], 0);
    assert_eq!(
        std::fs::read_to_string(dir.join(harness::CASES)).unwrap(),
        before,
        "fuzz without --keep leaves the recording as it was"
    );

    let (_, again) = fuzz(&[]);
    assert_eq!(again["failed"], found["failed"], "a seed replays");

    let (code, kept) = fuzz(&["--keep"]);
    assert_eq!(code, Some(1));
    assert_eq!(kept["kept"].as_u64().unwrap(), failed, "{kept}");
    let after = std::fs::read_to_string(dir.join(harness::CASES)).unwrap();
    assert!(after.starts_with(&before));
    assert_eq!(
        after.lines().count(),
        before.lines().count() + usize::try_from(failed).unwrap()
    );
    assert!(!behavior(&dir), "gate checks the kept cases");

    // Each gate appended its result to the repository's audit log.
    let log = rust_anything::audit::read(&repo).unwrap();
    let gates: Vec<_> = log.entries.iter().filter(|e| e.change == "gate").collect();
    assert_eq!(gates.len(), 2, "{:?}", log.entries);
    assert!(
        gates
            .iter()
            .all(|e| e.crate_dir.as_deref() == Some("rust/unit"))
    );
    let cases = |e: &rust_anything::audit::Entry| e.cases.map(|c| (c.matched, c.total));
    let (matched, total) = cases(gates[0]).unwrap();
    assert_eq!(matched, total, "{:?}", gates[0]);
    let (matched, total) = cases(gates[1]).unwrap();
    assert_eq!(
        total - matched,
        usize::try_from(failed).unwrap(),
        "{:?}",
        gates[1]
    );
    let result = gates[1].gate.as_ref().unwrap();
    assert!(!result.passed);
    assert!(result.failed.iter().any(|f| f == "behavior"), "{result:?}");
    assert!(result.checks_passed < result.checks);

    // The last gate is saved in the crate, stamped with the port version it ran on, with the
    // behavior check as numbers and no absolute repository path.
    let saved: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(dir.join(rust_anything::state::LAST_GATE)).unwrap(),
    )
    .unwrap();
    assert_eq!(saved["schema"], "rust-anything/gate@1");
    assert_eq!(saved["passed"], false);
    assert!(
        saved["failed"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f == "behavior"),
        "{saved}"
    );
    assert_eq!(saved["port"], rust_anything::state::port_version(&dir));
    let total_now = saved["behavior"]["total"].as_u64().unwrap();
    assert_eq!(
        total_now - saved["behavior"]["matched"].as_u64().unwrap(),
        failed
    );
    let repo_path = repo.to_string_lossy().to_string();
    assert!(!saved.to_string().contains(&repo_path), "{saved}");

    // Check `gate --json-events` on the kept-mismatch crate and on a missing crate folder.
    let ev_out = common::cli()
        .args(["gate", "--json-events"])
        .arg(&dir)
        .output()
        .unwrap();
    assert_eq!(
        ev_out.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&ev_out.stderr)
    );
    let ev_stdout = String::from_utf8_lossy(&ev_out.stdout);
    let ev_lines: Vec<serde_json::Value> = ev_stdout
        .lines()
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("bad json line {l:?}: {e}")))
        .collect();
    assert!(ev_lines.len() >= 2, "{ev_stdout}");
    let (check_events, last) = ev_lines.split_at(ev_lines.len() - 1);
    let result_ev = &last[0];
    assert_eq!(result_ev["event"], "result", "{result_ev}");
    assert_eq!(result_ev["schema"], "rust-anything/gate@1", "{result_ev}");
    assert_eq!(result_ev["passed"], false, "{result_ev}");
    assert!(
        result_ev["failed"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f == "behavior"),
        "{result_ev}"
    );
    let mut emitted_names = Vec::new();
    let mut seen_names = std::collections::HashSet::new();
    for ev in check_events {
        assert_eq!(ev["event"], "check", "{ev}");
        let name = ev["name"].as_str().unwrap();
        assert!(
            seen_names.insert(name),
            "duplicate check event {name}: {ev}"
        );
        emitted_names.push(name);
    }
    let result_names: Vec<&str> = result_ev["checks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap())
        .collect();
    assert_eq!(emitted_names, result_names, "{ev_stdout}");

    let missing_out = common::cli()
        .args(["gate", "--json-events"])
        .arg(dir.join("missing-crate"))
        .output()
        .unwrap();
    assert_eq!(
        missing_out.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&missing_out.stderr)
    );
    let missing_stdout = String::from_utf8_lossy(&missing_out.stdout);
    let missing_lines: Vec<&str> = missing_stdout.lines().collect();
    assert_eq!(missing_lines.len(), 1, "{missing_stdout}");
    let err_ev: serde_json::Value = serde_json::from_str(missing_lines[0]).unwrap();
    assert_eq!(err_ev["schema"], "rust-anything/error@1", "{err_ev}");

    // Also check the printed line once without --json.
    std::fs::write(dir.join(harness::CASES), &before).unwrap();
    let raw = common::cli()
        .args(["fuzz", "--seed", "7", "--cases", "100", "--keep"])
        .arg(&dir)
        .output()
        .unwrap();
    assert_eq!(raw.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&raw.stdout);
    let case_noun = if failed == 1 { "case" } else { "cases" };
    assert!(
        stdout.contains(&format!("Kept {failed} {case_noun} in ")),
        "{stdout}"
    );

    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn fuzz_finds_a_python_mismatch_the_recording_missed_and_keep_makes_gate_fail() {
    if !common::have("python3") {
        return;
    }
    let (repo, dir) = bridged_py(
        "pyfuzz",
        "pyfuzz_calc.py",
        "pyfuzz-calc-rs",
        "def sum3(a: float, b: float, *, c: float) -> float:\n    return float(a) + float(b) + float(c)\n\n\n\
         def tag(text: str, *, suffix: str = \"!\") -> str:\n    return text + suffix\n",
        "pub fn sum3(a: f64, b: f64, c: f64) -> Result<f64, String> {\n    \
         if a > 1.0 && b > 1.0 && c > 1.0 {\n        Ok(a + b)\n    } else {\n        \
         Ok(a + b + c)\n    }\n}\n\n\
         pub fn tag(text: String, suffix: String) -> Result<String, String> {\n    \
         Ok(format!(\"{text}{suffix}\"))\n}\n",
    );
    record(&dir, 2);
    harness::build(&dir).unwrap();
    let recorded = diff(&dir);
    assert_eq!(recorded.failed, 0, "{:?}", recorded.mismatches);
    assert!(behavior(&dir), "the recorded cases all match");
    let before = std::fs::read_to_string(dir.join(harness::CASES)).unwrap();
    assert!(before.contains("\"kwargs\""), "{before}");

    let fuzz = |extra: &[&str]| {
        let out = common::cli()
            .args(["fuzz", "--seed", "7", "--cases", "100", "--json"])
            .args(extra)
            .arg(&dir)
            .output()
            .unwrap();
        let report: serde_json::Value = serde_json::from_slice(&out.stdout)
            .unwrap_or_else(|_| panic!("{}", String::from_utf8_lossy(&out.stderr)));
        (out.status.code(), report)
    };
    let (code, found) = fuzz(&[]);
    assert_eq!(code, Some(1), "{found}");
    assert_eq!(found["seed"], 7);
    let failed = found["failed"].as_u64().unwrap();
    assert!(failed > 0, "{found}");
    assert!(
        found["mismatches"]
            .as_array()
            .unwrap()
            .iter()
            .all(|m| m["fn"] == "sum3"),
        "{found}"
    );
    assert_eq!(found["kept"], 0);
    assert_eq!(
        std::fs::read_to_string(dir.join(harness::CASES)).unwrap(),
        before,
        "fuzz without --keep leaves the recording as it was"
    );

    let (_, again) = fuzz(&[]);
    assert_eq!(again["failed"], found["failed"], "a seed replays");
    assert_eq!(again["passed"], found["passed"], "a seed replays");
    assert_eq!(again["cases"], found["cases"], "a seed replays");

    let (code, kept) = fuzz(&["--keep"]);
    assert_eq!(code, Some(1));
    assert_eq!(kept["kept"].as_u64().unwrap(), failed, "{kept}");
    let after = std::fs::read_to_string(dir.join(harness::CASES)).unwrap();
    assert!(after.starts_with(&before));
    let appended: Vec<&str> = after[before.len()..]
        .lines()
        .filter(|l| !l.trim().is_empty())
        .collect();
    assert_eq!(appended.len(), usize::try_from(failed).unwrap(), "{after}");
    for line in &appended {
        let case: serde_json::Value = serde_json::from_str(line).unwrap();
        assert_eq!(case["fn"], "sum3", "{line}");
        assert!(
            case["kwargs"]
                .as_object()
                .is_some_and(|k| k.contains_key("c")),
            "kept kwargs case should preserve keyword-only parameter: {line}"
        );
    }

    let replayed = diff(&dir);
    assert_eq!(
        replayed.failed,
        usize::try_from(failed).unwrap(),
        "{:?}",
        replayed.mismatches
    );
    assert!(
        replayed.mismatches.iter().all(|m| m["fn"] == "sum3"),
        "{:?}",
        replayed.mismatches
    );
    assert!(!behavior(&dir), "gate checks the kept cases");

    let log = rust_anything::audit::read(&repo).unwrap();
    let gates: Vec<_> = log.entries.iter().filter(|e| e.change == "gate").collect();
    assert_eq!(gates.len(), 2, "{:?}", log.entries);
    assert!(
        gates
            .iter()
            .all(|e| e.crate_dir.as_deref() == Some("rust/unit"))
    );
    let cases = |e: &rust_anything::audit::Entry| e.cases.map(|c| (c.matched, c.total));
    let (matched, total) = cases(gates[0]).unwrap();
    assert_eq!(matched, total, "{:?}", gates[0]);
    let (matched, total) = cases(gates[1]).unwrap();
    assert_eq!(
        total - matched,
        usize::try_from(failed).unwrap(),
        "{:?}",
        gates[1]
    );
    let result = gates[1].gate.as_ref().unwrap();
    assert!(!result.passed);
    assert!(result.failed.iter().any(|f| f == "behavior"), "{result:?}");

    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn fuzz_keeps_python_kwargs_cases_with_same_positional_args() {
    if !common::have("python3") {
        return;
    }
    let (repo, dir) = bridged_py(
        "pyfuzz-kw",
        "pyfuzz_kw.py",
        "pyfuzz-kw-rs",
        "def pick(flag: bool, *, a: float, b: float) -> float:\n    \
         return float(a) + float(b) if flag else float(a) - float(b)\n",
        "pub fn pick(flag: bool, a: f64, b: f64) -> Result<f64, String> {\n    \
         Ok(if flag { a + b } else { a - b })\n}\n",
    );
    record(&dir, 4);
    harness::build(&dir).unwrap();
    let before = std::fs::read_to_string(dir.join(harness::CASES)).unwrap();

    let out = common::cli()
        .args([
            "fuzz",
            "--seed",
            "7",
            "--cases",
            "20",
            "--keep=all",
            "--json",
        ])
        .arg(&dir)
        .output()
        .unwrap();
    let report: serde_json::Value = serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|_| panic!("{}", String::from_utf8_lossy(&out.stderr)));
    assert_eq!(out.status.code(), Some(0), "{report}");
    assert_eq!(report["failed"], 0, "{report}");
    let cases = report["cases"].as_u64().unwrap();
    assert!(
        cases >= 10,
        "expected fresh kwargs cases to survive dedup: {report}"
    );
    assert_eq!(report["kept"].as_u64().unwrap(), cases, "{report}");

    let after = std::fs::read_to_string(dir.join(harness::CASES)).unwrap();
    assert!(after.starts_with(&before));
    let appended: Vec<&str> = after[before.len()..]
        .lines()
        .filter(|l| !l.trim().is_empty())
        .collect();
    assert_eq!(appended.len(), usize::try_from(cases).unwrap(), "{after}");
    let mut by_pos = [0usize; 2];
    for line in &appended {
        let case: serde_json::Value = serde_json::from_str(line).unwrap();
        assert_eq!(case["fn"], "pick", "{line}");
        assert!(
            case["kwargs"]
                .as_object()
                .is_some_and(|k| k.contains_key("a") && k.contains_key("b")),
            "{line}"
        );
        if case["args"] == serde_json::json!([true]) {
            by_pos[0] += 1;
        } else if case["args"] == serde_json::json!([false]) {
            by_pos[1] += 1;
        }
    }
    assert!(
        by_pos.into_iter().max().unwrap_or(0) >= 2,
        "expected multiple kwargs cases with the same positional args: {by_pos:?}"
    );

    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_fuzz_run_with_no_fresh_cases_says_so_instead_of_reading_like_a_pass() {
    if !common::have("node") {
        return;
    }
    let (repo, dir) = bridged(
        "fuzz-nothing-fresh",
        "calc.ts",
        "export function add(a: number, b: number): number {\n  return a + b\n}\n",
        "pub fn add(a: f64, b: f64) -> Result<f64, String> {\n    Ok(a + b)\n}\n",
    );
    record(&dir, 2);
    harness::build(&dir).unwrap();
    let fuzz = |extra: &[&str]| {
        common::cli()
            .args(["fuzz", "--seed", "5", "--cases", "3"])
            .args(extra)
            .arg(&dir)
            .output()
            .unwrap()
    };
    // A first run finds fresh cases and saves them (`--keep=all`); the same seed and size again
    // generates the same cases, all of them already recorded, so it has nothing left to try.
    let first = fuzz(&["--keep=all"]);
    let first_out = String::from_utf8_lossy(&first.stdout);
    assert!(first_out.contains("fresh cases match"), "{first_out}");
    let text = fuzz(&[]);
    let stdout = String::from_utf8_lossy(&text.stdout);
    assert_eq!(text.status.code(), Some(0), "{stdout}");
    assert!(stdout.contains("No fresh cases"), "{stdout}");
    assert!(
        stdout.contains("larger --cases or another --seed"),
        "{stdout}"
    );
    assert!(!stdout.contains("0/0"), "{stdout}");
    // The JSON keeps its fields: no new case was generated, and nothing failed.
    let json: serde_json::Value = serde_json::from_slice(&fuzz(&["--json"]).stdout).unwrap();
    assert_eq!(json["cases"], 0, "{json}");
    assert_eq!(json["failed"], 0, "{json}");
    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_failing_later_round_keeps_the_cases_earlier_rounds_kept() {
    if !common::have("node") {
        return;
    }
    let marker = std::env::temp_dir().join(format!(
        "rust-anything-fuzz-later-round-{}.marker",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&marker);
    let port = format!(
        "pub fn add(a: f64, b: f64) -> Result<f64, String> {{\n    \
         static LOOPS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();\n    \
         let marker = std::path::Path::new({marker:?});\n    \
         if *LOOPS.get_or_init(|| {{ let seen = marker.exists(); let _ = std::fs::write(marker, \"\"); seen }}) {{\n        \
         loop {{ std::thread::sleep(std::time::Duration::from_secs(1)); }}\n    \
         }}\n    \
         Ok(a + b)\n}}\n"
    );
    let (repo, dir) = bridged(
        "fuzz-later-round",
        "calc.ts",
        "export function add(a: number, b: number): number {\n  return a + b\n}\n",
        &port,
    );
    record(&dir, 2);
    harness::build(&dir).unwrap();
    let recording = dir.join(harness::CASES);
    let before = std::fs::read_to_string(&recording).unwrap();
    let out = common::cli()
        .env("RUST_ANYTHING_COMMAND_TIMEOUT", "5")
        .args([
            "fuzz",
            "--seed",
            "5",
            "--cases",
            "3",
            "--time",
            "600",
            "--keep=all",
        ])
        .arg(&dir)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    let after = std::fs::read_to_string(&recording).unwrap();
    let _ = std::fs::remove_file(&marker);
    std::fs::remove_dir_all(&repo).unwrap();
    assert!(!out.status.success(), "{stderr}");
    assert!(stderr.contains("round 2 failed"), "{stderr}");
    assert!(
        after.starts_with(&before) && after.lines().count() > before.lines().count(),
        "the first round's cases were not kept:\n{stderr}"
    );
}

#[test]
fn pinned_clock_and_random_numbers_are_recorded_and_matched_by_a_rust_port() {
    if !common::have("node") {
        return;
    }
    let (repo, dir) = bridged(
        "pinned",
        "stamp.ts",
        "export function stamp(utc: boolean): string {\n  \
         const id = Math.floor(Math.random() * 1000000)\n  \
         return `${utc}@${Date.now()}/${new Date().getTime()}#${id}`\n}\n\n\
         export function roll(sides: number): number {\n  \
         return Math.floor(Math.random() * sides) + Math.floor(Math.random() * sides)\n}\n",
        "mod pinned;\n\n\
         pub fn stamp(utc: bool) -> Result<String, String> {\n    \
         let id = (pinned::random() * 1_000_000.0).floor();\n    \
         Ok(format!(\"{utc}@{}/{}#{id}\", pinned::now_ms(), pinned::now_ms()))\n}\n\n\
         pub fn roll(sides: f64) -> Result<f64, String> {\n    \
         let first = (pinned::random() * sides).floor();\n    \
         Ok(first + (pinned::random() * sides).floor())\n}\n",
    );
    let helper = rust_anything::pin::set(&dir, true).unwrap();
    assert_eq!(helper, Some(dir.join(rust_anything::pin::HELPER)));
    let first = record(&dir, 20);
    assert_eq!(first.pinned, Some(rust_anything::pin::Pin::default()));
    let cases = std::fs::read_to_string(dir.join(harness::CASES)).unwrap();
    assert!(cases.contains("@1700000000000/1700000000000#"), "{cases}");
    record(&dir, 20);
    assert_eq!(
        std::fs::read_to_string(dir.join(harness::CASES)).unwrap(),
        cases,
        "a pinned recording is the same every time"
    );

    harness::build(&dir).unwrap();
    let matched = diff(&dir);
    assert_eq!(matched.failed, 0, "{:?}", matched.mismatches);
    assert!(matched.total > 20);
    let fmt = Command::new("cargo")
        .arg("fmt")
        .current_dir(&dir)
        .status()
        .unwrap();
    assert!(fmt.success());
    let gate = rust_anything::gate::gate(&dir, &[]).unwrap();
    assert!(gate.passed, "{:?}", gate.checks);

    rust_anything::pin::set(&dir, false).unwrap();
    assert!(!dir.join(rust_anything::pin::FILE).exists());
    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn pinned_clock_and_random_numbers_are_recorded_and_matched_by_a_python_port() {
    if !common::have("python3") {
        return;
    }
    let (repo, dir) = bridged_py(
        "pypinned",
        "pypinned_stamp.py",
        "pypinned-stamp-rs",
        "import random\n\
         import time as time_mod\n\
         from datetime import date, datetime, timezone\n\
         from time import time\n\n\n\
         def stamp(utc: bool) -> str:\n    \
         n = int(random.random() * 1_000_000)\n    \
         t1 = int(time_mod.time())\n    \
         t2 = int(time())\n    \
         dt_utc = datetime.now(timezone.utc).isoformat()\n    \
         dt_naive = datetime.now().isoformat()\n    \
         today = date.today().isoformat()\n    \
         return f\"{utc}@{t1}/{t2}|{dt_utc}|{dt_naive}|{today}#{n}\"\n\n\n\
         def roll(low: int, high: int) -> int:\n    \
         if low < 0 or high < low or high > 1_000_000:\n        \
         return 0\n    \
         span = high - low + 1\n    \
         return int(random.random() * span) + random.randint(low, high)\n",
        "mod pinned;\n\n\
         fn utc_parts(secs: i64) -> [i64; 6] {\n    \
         let days = secs.div_euclid(86_400);\n    \
         let rem = secs.rem_euclid(86_400);\n    \
         let z = days + 719_468;\n    \
         let era = z.div_euclid(146_097);\n    \
         let doe = z - era * 146_097;\n    \
         let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;\n    \
         let y = yoe + era * 400;\n    \
         let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);\n    \
         let mp = (5 * doy + 2) / 153;\n    \
         let d = doy - (153 * mp + 2) / 5 + 1;\n    \
         let m = if mp < 10 { mp + 3 } else { mp - 9 };\n    \
         let year = y + i64::from(m <= 2);\n    \
         [year, m, d, rem / 3_600, (rem % 3_600) / 60, rem % 60]\n}\n\n\
         pub fn stamp(utc: bool) -> Result<String, String> {\n    \
         let n = (pinned::random() * 1_000_000.0).floor() as i64;\n    \
         let t1 = pinned::now_secs() as i64;\n    \
         let t2 = (pinned::now_ms() / 1_000.0) as i64;\n    \
         let [year, month, day, hour, minute, second] = utc_parts(t2);\n    \
         let dt_naive = format!(\"{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}\");\n    \
         let dt_utc = format!(\"{dt_naive}+00:00\");\n    \
         let today = format!(\"{year:04}-{month:02}-{day:02}\");\n    \
         let flag = if utc { \"True\" } else { \"False\" };\n    \
         Ok(format!(\"{flag}@{t1}/{t2}|{dt_utc}|{dt_naive}|{today}#{n}\"))\n}\n\n\
         pub fn roll(low: i64, high: i64) -> Result<i64, String> {\n    \
         if !(0..=1_000_000).contains(&high) || !(0..=high).contains(&low) {\n        \
         return Ok(0);\n    \
         }\n    \
         let span = high - low + 1;\n    \
         let first = (pinned::random() * span as f64).floor() as i64;\n    \
         let second = low + pinned::randbelow(span as u64) as i64;\n    \
         Ok(first + second)\n}\n",
    );
    let helper = rust_anything::pin::set(&dir, true).unwrap();
    assert_eq!(helper, Some(dir.join(rust_anything::pin::HELPER)));
    let first = record(&dir, 20);
    assert_eq!(first.pinned, Some(rust_anything::pin::Pin::default()));
    let cases = std::fs::read_to_string(dir.join(harness::CASES)).unwrap();
    assert!(
        cases.contains(
            "@1700000000/1700000000|2023-11-14T22:13:20+00:00|2023-11-14T22:13:20|2023-11-14#"
        ),
        "{cases}"
    );
    record(&dir, 20);
    assert_eq!(
        std::fs::read_to_string(dir.join(harness::CASES)).unwrap(),
        cases,
        "a pinned recording is the same every time"
    );

    harness::build(&dir).unwrap();
    let matched = diff(&dir);
    assert_eq!(matched.failed, 0, "{:?}", matched.mismatches);
    assert!(matched.total > 20);
    let fmt = Command::new("cargo")
        .arg("fmt")
        .current_dir(&dir)
        .status()
        .unwrap();
    assert!(fmt.success());
    let gate = rust_anything::gate::gate(&dir, &[]).unwrap();
    assert!(gate.passed, "{:?}", gate.checks);

    rust_anything::pin::set(&dir, false).unwrap();
    assert!(!dir.join(rust_anything::pin::FILE).exists());
    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_negative_or_nan_time_names_the_range_and_the_value() {
    // `--time -1` (with a space) used to be refused by clap as an unexpected argument, and the
    // other spellings got "`--time` takes seconds". The check runs before the crate is read.
    let dir = std::env::temp_dir().join(format!("rust-anything-fuzz-time-{}", std::process::id()));
    let dir_arg = dir.to_str().unwrap();
    for (args, value) in [
        (vec!["fuzz", dir_arg, "--time", "-1"], "-1"),
        (vec!["fuzz", dir_arg, "--time=-1"], "-1"),
        (vec!["fuzz", dir_arg, "--time", "NaN"], "NaN"),
    ] {
        let out = common::cli().args(&args).output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {stderr}");
        assert!(
            stderr.contains(&format!(
                "`--time` must be 0 or more seconds (0 runs one round), not {value}"
            )),
            "{args:?}: {stderr}"
        );
    }
}

#[test]
fn unsupported_bridge_names_the_language_and_the_bridge_in_words() {
    fn error_for(language: &str, kind: &str) -> String {
        let dir = std::env::temp_dir().join(format!(
            "pin-message-{}-{language}-{kind}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let manifest = serde_json::json!({
            "schema": "1",
            "root": dir,
            "unit": "add",
            "language": language,
            "kind": kind,
            "crate_name": "add-rs",
            "exports": [],
        });
        std::fs::write(
            dir.join(rust_anything::bridge::MANIFEST),
            manifest.to_string(),
        )
        .unwrap();
        let err = rust_anything::pin::set(&dir, true).unwrap_err().to_string();
        let _ = std::fs::remove_dir_all(&dir);
        err
    }

    let wasm = error_for("ts", "wasm");
    assert!(
        wasm.contains("this crate is TypeScript/JavaScript with the wasm-bindgen bridge"),
        "{wasm}"
    );

    let ffi = error_for("go", "ffi");
    assert!(
        ffi.contains("this crate is Go with a JSON dispatcher bridge"),
        "{ffi}"
    );

    let c_abi = error_for("c", "c-abi");
    assert!(
        c_abi.contains("this crate is C with the C ABI bridge"),
        "{c_abi}"
    );
}

/// What a gate run says about one check.
fn check_of(gate: &rust_anything::gate::GateOutcome, name: &str) -> Option<bool> {
    gate.checks
        .iter()
        .find(|c| c.name == name)
        .map(|c| c.passed)
}

#[test]
fn gate_fails_closed_on_the_recording_known_diffs_and_a_port_that_runs_the_original() {
    if !common::have("node") {
        return;
    }
    let (repo, dir) = bridged(
        "gate-closed",
        "calc.ts",
        "export function sum3(a: number, b: number, c: number): number {\n  return a + b + c\n}\n",
        "pub fn sum3(a: f64, b: f64, c: f64) -> Result<f64, String> {\n    Ok(a + b + c)\n}\n",
    );
    record(&dir, 5);
    harness::build(&dir).unwrap();
    let gate = |args: &rust_anything::gate::GateOptions| {
        rust_anything::gate::gate_with(&dir, &[], args).unwrap()
    };
    let none = rust_anything::gate::GateOptions::default();

    // A recording as `record` wrote it, and a port that computes: every new check passes.
    let first = gate(&none);
    for name in ["recording", "runtime", "literals", "panics", "behavior"] {
        assert_eq!(
            check_of(&first, name),
            Some(true),
            "{name}: {:?}",
            first.checks
        );
    }
    let text = rust_anything::gate::text(&first);
    assert!(text.starts_with("comparison: exact\n"), "{text}");

    // The fingerprint file is deleted: before, no `recording` row at all and "Gate passed".
    let saved = std::fs::read_to_string(dir.join("recorded-from.json")).unwrap();
    std::fs::remove_file(dir.join("recorded-from.json")).unwrap();
    let g = gate(&none);
    assert!(!g.passed);
    assert_eq!(check_of(&g, "recording"), Some(false), "{:?}", g.checks);
    std::fs::write(dir.join("recorded-from.json"), &saved).unwrap();
    assert!(gate(&none).passed, "restored, it passes again");

    // A known-diffs entry nobody has read fails until it is accepted by number, and the
    // comparison line then says it is there.
    std::fs::write(
        dir.join("known-diffs.jsonl"),
        "{\"fn\":\"sum3\",\"args\":[1,2,3],\"actual\":{\"ok\":7},\"reason\":\"rounding\"}\n",
    )
    .unwrap();
    let g = gate(&none);
    assert_eq!(
        check_of(&g, "accepted diffs"),
        Some(false),
        "{:?}",
        g.checks
    );
    assert!(!g.passed);
    assert!(rust_anything::gate::text(&g).contains("1 known difference in known-diffs.jsonl"));
    std::fs::remove_file(dir.join("known-diffs.jsonl")).unwrap();

    // A port that runs the original: the behavior check was green for it.
    let port = std::fs::read_to_string(dir.join("src/port.rs")).unwrap();
    std::fs::write(
        dir.join("src/port.rs"),
        format!(
            "{port}\nfn original() {{ let _ = std::process::Command::new(\"node\").arg(\"calc.js\").output(); }}\n"
        ),
    )
    .unwrap();
    let g = gate(&none);
    assert_eq!(check_of(&g, "runtime"), Some(false), "{:?}", g.checks);
    assert!(!g.passed);
    std::fs::remove_dir_all(repo).unwrap();
}

const PAYLOAD_TS: &str = r#"export function payloadDate(raw: string): string | null {
  try {
    const at = JSON.parse(Buffer.from(raw, "base64url").toString("utf8")).at;
    const ms = Date.parse(at);
    return Number.isFinite(ms) ? new Date(ms).toISOString() : null;
  } catch { return null; }
}
"#;

const ISO_ONLY_PORT: &str = r#"#![forbid(unsafe_code)]

fn b64url(s: &str) -> Option<Vec<u8>> {
    let a = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let (mut acc, mut bits, mut out) = (0u32, 0u32, Vec::new());
    for c in s.bytes() {
        let v = a.iter().position(|&x| x == c)? as u32;
        acc = (acc << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    Some(out)
}

fn days(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}

fn iso(s: &str) -> Option<String> {
    let b = s.as_bytes();
    if b.len() < 20 || b[4] != b'-' || b[7] != b'-' || b[10] != b'T' || *b.last()? != b'Z' {
        return None;
    }
    let n = |r: std::ops::Range<usize>| s.get(r)?.parse::<i64>().ok();
    let (y, mo, d, h, mi, se) = (n(0..4)?, n(5..7)?, n(8..10)?, n(11..13)?, n(14..16)?, n(17..19)?);
    let ms = if b[19] == b'.' { n(20..23)? } else { 0 };
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || se > 59 {
        return None;
    }
    let t = days(y, mo, d) * 86_400_000 + ((h * 60 + mi) * 60 + se) * 1000 + ms;
    let dd = t.div_euclid(86_400_000);
    let r = t.rem_euclid(86_400_000);
    let z = dd + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let mon = if mp < 10 { mp + 3 } else { mp - 9 };
    let yr = yoe + era * 400 + i64::from(mon <= 2);
    Some(format!(
        "{yr:04}-{mon:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z",
        r / 3_600_000,
        r / 60_000 % 60,
        r / 1000 % 60,
        r % 1000
    ))
}

pub fn payload_date(raw: String) -> Result<Option<String>, String> {
    let Some(bytes) = b64url(&raw) else { return Ok(None) };
    let text = String::from_utf8_lossy(&bytes);
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) else { return Ok(None) };
    Ok(v.get("at").and_then(|a| a.as_str()).and_then(iso))
}
"#;

fn inner_at(raw: &serde_json::Value) -> Option<String> {
    let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let (mut acc, mut bits, mut bytes) = (0u32, 0u32, Vec::new());
    for c in raw.as_str()?.bytes() {
        acc = (acc << 6) | alphabet.iter().position(|&x| x == c)? as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push((acc >> bits) as u8);
        }
    }
    let payload: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    payload["at"].as_str().map(str::to_string)
}

fn missed_dates(mismatches: &[serde_json::Value]) -> Vec<String> {
    mismatches
        .iter()
        .filter(|m| m["fn"] == "payloadDate" && m["expected"]["ok"].is_string())
        .filter_map(|m| inner_at(&m["args"][0]))
        .collect()
}

#[test]
fn record_and_fuzz_vary_a_date_inside_a_base64url_json_argument() {
    if !common::have("node") {
        return;
    }
    let (repo, dir) = bridged("payload", "payload.ts", PAYLOAD_TS, ISO_ONLY_PORT);
    let inputs = repo.join("inputs.jsonl");
    std::fs::write(
        &inputs,
        "{\"fn\":\"payloadDate\",\"args\":[\"eyJhdCI6IjIwMjYtMTEtMjVUMTA6MDA6MDBaIn0\"]}\n",
    )
    .unwrap();
    harness::record(&RecordOptions {
        crate_dir: &dir,
        count: 20,
        inputs: Some(&inputs),
        module: None,
        resolve_from: None,
        node_args: &[],
        sandbox: false,
    })
    .unwrap();
    harness::build(&dir).unwrap();
    let recorded = diff(&dir);
    let missed = missed_dates(&recorded.mismatches);
    assert!(
        recorded.failed > 0 && !missed.is_empty(),
        "the recording varies the date inside the payload: {:?}",
        recorded.mismatches
    );

    std::fs::write(
        dir.join(harness::CASES),
        std::fs::read_to_string(&inputs)
            .unwrap()
            .replace("]}", "],\"ok\":\"2026-11-25T10:00:00.000Z\"}"),
    )
    .unwrap();
    let out = common::cli()
        .args(["fuzz", "--seed", "1", "--cases", "30", "--json"])
        .arg(&dir)
        .output()
        .unwrap();
    let report: serde_json::Value = serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|_| panic!("{}", String::from_utf8_lossy(&out.stderr)));
    let fuzzed = missed_dates(report["mismatches"].as_array().unwrap());
    assert!(
        report["failed"].as_u64().unwrap() > 0 && !fuzzed.is_empty(),
        "fuzz varies the date inside a recorded payload: {report}"
    );
    std::fs::remove_dir_all(&repo).unwrap();
}

/// Ctrl-C (SIGINT) in the middle of a round: no `Drop` runs, so the round's fresh cases stay in
/// `cases.jsonl` unless the next command puts the recording back.
#[cfg(unix)]
#[test]
fn ctrl_c_during_fuzz_leaves_the_recording_as_it_was() {
    use std::os::unix::process::CommandExt as _;
    use std::time::{Duration, Instant};

    if !common::have("node") {
        return;
    }
    let (repo, dir) = bridged(
        "fuzzint",
        "calc.ts",
        "export function sum3(a: number, b: number, c: number): number {\n  return a + b + c\n}\n",
        "pub fn sum3(a: f64, b: f64, c: f64) -> Result<f64, String> {\n    Ok(a + b + c)\n}\n",
    );
    record(&dir, 2);
    harness::build(&dir).unwrap();
    let before = std::fs::read(dir.join(harness::CASES)).unwrap();

    let mut child = ChildGuard(Some(
        common::cli()
            .args(["fuzz", "--time", "600", "--cases", "100", "--seed", "7"])
            .arg(&dir)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .process_group(0)
            .spawn()
            .unwrap(),
    ));
    let group = format!("-{}", child.child().id());
    let started = Instant::now();
    // Wait until a round has written its fresh cases over the recording.
    while std::fs::read(dir.join(harness::CASES)).unwrap() == before {
        assert!(
            child.child().try_wait().unwrap().is_none(),
            "fuzz ended before a round wrote its cases"
        );
        assert!(
            started.elapsed() < Duration::from_secs(240),
            "no round wrote its cases"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    let status = Command::new("kill")
        .args(["-INT", "--", &group])
        .status()
        .unwrap();
    assert!(status.success());
    child.wait().unwrap();
    let _ = Command::new("kill")
        .args(["-KILL", "--", &group])
        .stderr(std::process::Stdio::null())
        .status();

    // The next command that reads the recording puts it back, and says so.
    let out = common::cli().arg("diff").arg(&dir).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(
        std::fs::read(dir.join(harness::CASES)).unwrap(),
        before,
        "cases.jsonl was not put back after an interrupted fuzz round: {stderr}"
    );
    assert!(stderr.contains("restored"), "{stderr}");
    std::fs::remove_dir_all(&repo).unwrap();
}

/// A generator that prints `count` calls of `tag` on strings shaped like `ID-<n>`, a domain the
/// built-in generator never draws from, picked from `RUST_ANYTHING_SEED`.
const ID_GENERATOR: &str = "\
const seed = Number(process.env.RUST_ANYTHING_SEED)
const count = Number(process.env.RUST_ANYTHING_CASES)
if (!Number.isInteger(seed) || !Number.isInteger(count)) process.exit(2)
let x = seed
for (let i = 0; i < count; i++) {
  x = (x * 1103515245 + 12345) % 2147483648
  console.log(JSON.stringify({ fn: 'tag', args: [`ID-${seed}-${i}-${x % 1000}`] }))
}
";

const TAG_SOURCE: &str = "export function tag(s: string): number {\n  return s.length\n}\n";

#[test]
fn fuzz_generator_finds_a_mismatch_the_built_in_generator_misses_and_a_seed_replays_it() {
    if !common::have("node") {
        return;
    }
    // The port is wrong only for strings starting with `ID-`.
    let (repo, dir) = bridged(
        "fuzz-generator",
        "tag.ts",
        TAG_SOURCE,
        "pub fn tag(s: String) -> Result<f64, String> {\n    \
         let n = s.encode_utf16().count() as f64;\n    \
         Ok(if s.starts_with(\"ID-\") { n + 1.0 } else { n })\n}\n",
    );
    record(&dir, 2);
    harness::build(&dir).unwrap();
    assert_eq!(diff(&dir).failed, 0);
    let generator = repo.join("gen.mjs");
    std::fs::write(&generator, ID_GENERATOR).unwrap();
    let command = format!("node '{}'", generator.display());
    let before = std::fs::read_to_string(dir.join(harness::CASES)).unwrap();

    let fuzz = |extra: &[&str]| {
        let out = common::cli()
            .args(["fuzz", "--cases", "20", "--json"])
            .args(extra)
            .arg(&dir)
            .output()
            .unwrap();
        let report: serde_json::Value = serde_json::from_slice(&out.stdout)
            .unwrap_or_else(|_| panic!("{}", String::from_utf8_lossy(&out.stderr)));
        (out.status.code(), report)
    };

    // The built-in generator never makes an `ID-` string, so it finds nothing.
    let (code, built_in) = fuzz(&["--seed", "7"]);
    assert_eq!(code, Some(0), "{built_in}");
    assert_eq!(built_in["failed"], 0, "{built_in}");

    let (code, found) = fuzz(&["--seed", "7", "--generator", &command]);
    assert_eq!(code, Some(1), "{found}");
    assert_eq!(found["seed"], 7);
    assert_eq!(found["cases"], 20, "{found}");
    assert_eq!(found["failed"], 20, "{found}");
    let mismatches = found["mismatches"].as_array().unwrap();
    assert!(
        mismatches
            .iter()
            .all(|m| m["fn"] == "tag" && m["args"][0].as_str().unwrap().starts_with("ID-")),
        "{found}"
    );
    assert_eq!(
        std::fs::read_to_string(dir.join(harness::CASES)).unwrap(),
        before,
        "fuzz without --keep leaves the recording as it was"
    );

    // The same seed runs the generator with the same seed: the same report.
    let (_, again) = fuzz(&["--seed", "7", "--generator", &command]);
    assert_eq!(again, found, "a seed replays a generator run");
    // Another seed reaches the generator, which draws other strings.
    let (_, other) = fuzz(&["--seed", "8", "--generator", &command]);
    assert_ne!(other["mismatches"], found["mismatches"], "{other}");

    // `--keep` appends the generator's mismatching cases, as for the built-in generator.
    let (code, kept) = fuzz(&["--seed", "7", "--generator", &command, "--keep"]);
    assert_eq!(code, Some(1));
    assert_eq!(kept["kept"], 20, "{kept}");
    let after = std::fs::read_to_string(dir.join(harness::CASES)).unwrap();
    assert!(after.starts_with(&before));
    assert_eq!(after.lines().count(), before.lines().count() + 20);
    assert_eq!(diff(&dir).failed, 20);
    // Cases already in the recording are not run again.
    let (code, nothing) = fuzz(&["--seed", "7", "--generator", &command]);
    assert_eq!(code, Some(0), "{nothing}");
    assert_eq!(nothing["cases"], 0, "{nothing}");

    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_bad_generator_line_or_exit_fails_fuzz_with_the_line_and_leaves_the_recording() {
    if !common::have("node") {
        return;
    }
    let (repo, dir) = bridged(
        "fuzz-generator-bad",
        "tag.ts",
        TAG_SOURCE,
        "pub fn tag(s: String) -> Result<f64, String> {\n    \
         Ok(s.encode_utf16().count() as f64)\n}\n",
    );
    record(&dir, 2);
    harness::build(&dir).unwrap();
    let before = std::fs::read_to_string(dir.join(harness::CASES)).unwrap();
    let run = |script: &str| {
        let path = repo.join("gen.mjs");
        std::fs::write(&path, script).unwrap();
        let out = common::cli()
            .args(["fuzz", "--seed", "1", "--generator"])
            .arg(format!("node '{}'", path.display()))
            .arg(&dir)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        assert_eq!(
            out.status.code(),
            Some(2),
            "an error, not a mismatch: {stderr}"
        );
        assert_eq!(
            std::fs::read_to_string(dir.join(harness::CASES)).unwrap(),
            before
        );
        stderr
    };

    let not_json = run(
        "console.log('{\"fn\": \"tag\", \"args\": [\"a\"]}')\nconsole.log('')\n\
                        console.log('tag(\"b\")')\n",
    );
    assert!(not_json.contains("line 3"), "{not_json}");
    assert!(not_json.contains("generator"), "{not_json}");

    let unknown = run("console.log('{\"fn\": \"untag\", \"args\": [\"a\"]}')\n");
    assert!(unknown.contains("line 1"), "{unknown}");
    assert!(unknown.contains("untag"), "{unknown}");

    let no_args = run("console.log('{\"fn\": \"tag\"}')\n");
    assert!(no_args.contains("line 1"), "{no_args}");
    assert!(no_args.contains("\"args\""), "{no_args}");

    let exit = run("console.error('no seed file'); process.exit(3)\n");
    assert!(exit.contains("generator"), "{exit}");
    assert!(exit.contains('3'), "{exit}");
    assert!(exit.contains("no seed file"), "{exit}");

    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_generator_that_prints_nothing_fails_with_the_command_and_seed() {
    if !common::have("node") {
        return;
    }
    let (repo, dir) = bridged(
        "fuzz-generator-empty",
        "tag.ts",
        TAG_SOURCE,
        "pub fn tag(s: String) -> Result<f64, String> {\n    \
         Ok(s.encode_utf16().count() as f64)\n}\n",
    );
    record(&dir, 2);
    harness::build(&dir).unwrap();
    let before = std::fs::read_to_string(dir.join(harness::CASES)).unwrap();
    let path = repo.join("gen.mjs");
    std::fs::write(&path, "// prints nothing\n").unwrap();
    let command = format!("node '{}'", path.display());
    let out = common::cli()
        .args(["fuzz", "--seed", "1", "--generator"])
        .arg(&command)
        .arg(&dir)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(out.status.code(), Some(2), "an error, not a pass: {stderr}");
    assert!(stderr.contains("printed no inputs"), "{stderr}");
    assert!(stderr.contains(&command), "{stderr}");
    assert!(stderr.contains("seed 1"), "{stderr}");
    assert_eq!(
        std::fs::read_to_string(dir.join(harness::CASES)).unwrap(),
        before
    );

    std::fs::remove_dir_all(&repo).unwrap();
}
