//! `gate`'s held-out check: inputs the recording does not hold, run through the original and the
//! port. A port that matches every recorded case but not the function must fail; a correct one
//! must pass. Builds real napi ports, so these need `node` and cargo.

mod common;

use std::path::{Path, PathBuf};

use rust_anything::bridge::{self, Kind};
use rust_anything::gate::{self, Check, GateOptions};
use rust_anything::harness::{self, RecordOptions};

const SOURCE: &str =
    "export function sum3(a: number, b: number, c: number): number {\n  return a + b + c\n}\n";

/// Correct: it is what the original computes.
const CORRECT: &str = "pub fn sum3(a: f64, b: f64, c: f64) -> Result<f64, String> {\n    \
                       Ok(a + b + c)\n}\n";

/// Matches the two recorded cases (and every other with an argument that is not above 1) and
/// differs when all three are above 1.
const APPROXIMATE: &str = "pub fn sum3(a: f64, b: f64, c: f64) -> Result<f64, String> {\n    \
                           if a > 1.0 && b > 1.0 && c > 1.0 {\n        Ok(a + b)\n    } else {\n        \
                           Ok(a + b + c)\n    }\n}\n";

/// A TS repository with one file, bridged with napi into `<repo>/rust/unit`, recorded with two
/// cases per function and built.
fn recorded(name: &str, port: &str) -> (PathBuf, PathBuf) {
    recorded_from(name, SOURCE, port, 2)
}

fn recorded_from(name: &str, source: &str, port: &str, count: usize) -> (PathBuf, PathBuf) {
    let repo = std::env::temp_dir().join(format!("rust-anything-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&repo);
    std::fs::create_dir_all(repo.join("src")).unwrap();
    std::fs::write(
        repo.join("package.json"),
        format!(r#"{{ "name": "{name}", "private": true, "type": "module" }}"#),
    )
    .unwrap();
    std::fs::write(repo.join("src/calc.ts"), source).unwrap();
    let dir = repo.join("rust/unit");
    bridge::bridge(&bridge::Options {
        root: &repo,
        unit: "src/calc.ts",
        kind: Some(Kind::Napi),
        out: Some(dir.clone()),
        name: None,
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
    harness::record(&RecordOptions {
        crate_dir: &dir,
        count,
        inputs: None,
        module: None,
        resolve_from: None,
        node_args: &[],
        sandbox: false,
    })
    .unwrap();
    harness::build(&dir).unwrap();
    (repo, dir)
}

/// A Python repository with one file, bridged with PyO3 into `<repo>/rust/unit`, with a port, its
/// recording and a build. Needs `python3` and cargo.
fn recorded_py(name: &str, source: &str, port: &str, count: usize) -> (PathBuf, PathBuf) {
    let repo = std::env::temp_dir().join(format!("rust-anything-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&repo);
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(
        repo.join("pyproject.toml"),
        format!("[project]\nname = \"{name}\"\nversion = \"0.1.0\"\n"),
    )
    .unwrap();
    std::fs::write(repo.join("calc.py"), source).unwrap();
    let dir = repo.join("rust/unit");
    bridge::bridge(&bridge::Options {
        root: &repo,
        unit: "calc.py",
        kind: Some(Kind::Pyo3),
        out: Some(dir.clone()),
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
    harness::record(&RecordOptions {
        crate_dir: &dir,
        count,
        inputs: None,
        module: None,
        resolve_from: None,
        node_args: &[],
        sandbox: false,
    })
    .unwrap();
    harness::build(&dir).unwrap();
    (repo, dir)
}

fn check(checks: &[Check], name: &str) -> Option<(bool, String)> {
    checks
        .iter()
        .find(|c| c.name == name)
        .map(|c| (c.passed, c.detail.clone()))
}

/// A seed whose fresh draw reaches the region where the planted ports differ (all three
/// arguments above 1). A seed from the clock misses it about once in 600 runs (32 of 20,000
/// seeds, measured on the generator), which would fail a test that has nothing wrong.
const SEED: u64 = 7;

fn gate_with(dir: &Path, held_out_cases: usize) -> Vec<Check> {
    gate_seeded(dir, held_out_cases, None)
}

fn gate_seeded(dir: &Path, held_out_cases: usize, held_out_seed: Option<u64>) -> Vec<Check> {
    gate::gate_with(
        dir,
        &[],
        &GateOptions {
            held_out_cases,
            held_out_seed,
            ..GateOptions::default()
        },
    )
    .unwrap()
    .checks
}

#[test]
fn a_port_that_matches_every_recorded_case_but_not_other_inputs_fails_gate() {
    if !common::have("node") {
        return;
    }
    let (repo, dir) = recorded("held-out-approx", APPROXIMATE);
    let before = std::fs::read_to_string(dir.join(harness::CASES)).unwrap();

    let checks = gate_seeded(&dir, 50, Some(SEED));
    let (behavior, _) = check(&checks, "behavior").unwrap();
    assert!(behavior, "every recorded case matches: {checks:?}");
    let (held_out, detail) = check(&checks, "held-out").expect("a held-out check");
    assert!(!held_out, "the port differs on other inputs: {detail}");
    assert!(detail.contains(&format!("seed {SEED}")), "{detail}");
    // The shortest failing input is named, with what each side returned, and the seed.
    assert!(detail.contains("shortest: sum3("), "{detail}");
    assert!(
        detail.contains("expected") && detail.contains("got"),
        "{detail}"
    );
    assert!(detail.contains("seed "), "{detail}");
    assert!(detail.contains("s)"), "the time is logged: {detail}");
    assert_eq!(
        std::fs::read_to_string(dir.join(harness::CASES)).unwrap(),
        before,
        "the held-out inputs are not kept in the recording"
    );

    // The same seed draws the same inputs, so a failure replays: the shortest input is the same.
    let first_line = |d: &str| d.lines().next().unwrap_or_default().to_string();
    let again = gate_seeded(&dir, 50, Some(SEED));
    let (_, replayed) = check(&again, "held-out").unwrap();
    assert_eq!(first_line(&replayed), first_line(&detail), "{replayed}");
    let outcome = gate::gate_with(
        &dir,
        &[],
        &GateOptions {
            held_out_seed: Some(SEED),
            ..GateOptions::default()
        },
    )
    .unwrap();
    assert!(!outcome.passed);
    assert!(outcome.failed.contains(&"held-out"), "{:?}", outcome.failed);
    assert!(
        gate::text(&outcome).contains("FAIL  held-out"),
        "{}",
        gate::text(&outcome)
    );
    // The fix line replays the draw with the seed and the cases.
    let held = outcome
        .checks
        .iter()
        .find(|c| c.name == "held-out")
        .unwrap();
    let fix = held.fix.as_deref().unwrap();
    assert!(
        fix.contains(&format!("--held-out-seed {SEED} --held-out-cases 50")),
        "{fix}"
    );

    // Turned off, the same port passes that check, and the verdict says it is off.
    let (off, detail) = check(&gate_with(&dir, 0), "held-out").unwrap();
    assert!(off);
    assert!(detail.starts_with("off (--held-out-cases 0)"), "{detail}");
    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_correct_port_passes_the_held_out_check_and_says_what_it_tried() {
    if !common::have("node") {
        return;
    }
    let (repo, dir) = recorded("held-out-correct", CORRECT);
    let before = std::fs::read_to_string(dir.join(harness::CASES)).unwrap();
    for _ in 0..2 {
        let checks = gate_with(&dir, 50);
        let (passed, detail) = check(&checks, "held-out").unwrap_or_else(|| panic!("{checks:?}"));
        assert!(passed, "{detail}");
        assert!(
            detail.contains(" fresh and ") && detail.contains(" perturbed inputs match"),
            "{detail}"
        );
        assert!(!detail.starts_with("0 fresh and 0 perturbed"), "{detail}");
    }
    assert_eq!(
        std::fs::read_to_string(dir.join(harness::CASES)).unwrap(),
        before
    );
    // The held-out inputs are not left behind in the driver's scratch files either.
    for name in ["record-inputs.json", "record-part.jsonl", "diff.json"] {
        assert!(!dir.join(".rust-anything").join(name).exists(), "{name}");
    }
    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_port_that_loops_on_an_unseen_input_fails_the_check_instead_of_hanging_gate() {
    if !common::have("node") {
        return;
    }
    let looping = "pub fn sum3(a: f64, b: f64, c: f64) -> Result<f64, String> {\n    \
                   if a > 1.0 && b > 1.0 && c > 1.0 {\n        loop {}\n    }\n    \
                   Ok(a + b + c)\n}\n";
    let (repo, dir) = recorded("held-out-loop", looping);
    // The limit on the port's run is twelve case timeouts: two minutes by default, 12 s here.
    let out = common::cli()
        .args(["gate", "--json", "--held-out-seed", &SEED.to_string()])
        .arg(&dir)
        .env("RUST_ANYTHING_CASE_TIMEOUT", "1")
        .env_remove("RUST_ANYTHING_COMMAND_TIMEOUT")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let result: serde_json::Value = serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|_| panic!("{}", String::from_utf8_lossy(&out.stderr)));
    let held_out = result["checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "held-out")
        .unwrap_or_else(|| panic!("{result}"));
    assert_eq!(held_out["passed"], false, "{held_out}");
    let detail = held_out["detail"].as_str().unwrap();
    assert!(detail.contains("was still running after 12s"), "{detail}");
    std::fs::remove_dir_all(&repo).unwrap();
}

/// A Python caller may pass ints to `float` parameters, and int-ness leaks into an unconverted
/// sum, so `sum3` returns `float(...)` as a port taking `f64` does. `tag` has a keyword-only
/// parameter, to check those cases survive the draws.
const PY_SOURCE: &str = "def sum3(a: float, b: float, c: float) -> float:\n    return float(a + b + c)\n\n\n\
     def tag(text: str, *, suffix: str = \"!\") -> str:\n    return text + suffix\n";

const PY_CORRECT: &str = "pub fn sum3(a: f64, b: f64, c: f64) -> Result<f64, String> {\n    \
                          Ok(a + b + c)\n}\n\n\
                          pub fn tag(text: String, suffix: String) -> Result<String, String> {\n    \
                          Ok(format!(\"{text}{suffix}\"))\n}\n";

/// Matches the recorded cases and differs when all three arguments are above 1.
const PY_APPROXIMATE: &str = "pub fn sum3(a: f64, b: f64, c: f64) -> Result<f64, String> {\n    \
                              if a > 1.0 && b > 1.0 && c > 1.0 {\n        Ok(a + b)\n    } else {\n        \
                              Ok(a + b + c)\n    }\n}\n\n\
                              pub fn tag(text: String, suffix: String) -> Result<String, String> {\n    \
                              Ok(format!(\"{text}{suffix}\"))\n}\n";

#[test]
fn a_python_port_that_matches_every_recorded_case_but_not_other_inputs_fails_gate() {
    if !common::have("python3") {
        return;
    }
    let (repo, dir) = recorded_py("held-out-py-approx", PY_SOURCE, PY_APPROXIMATE, 2);
    let before = std::fs::read_to_string(dir.join(harness::CASES)).unwrap();

    let checks = gate_seeded(&dir, 50, Some(SEED));
    let (behavior, _) = check(&checks, "behavior").unwrap_or_else(|| panic!("{checks:?}"));
    assert!(behavior, "every recorded case matches: {checks:?}");
    let (held_out, detail) = check(&checks, "held-out").expect("a held-out check");
    assert!(!held_out, "the port differs on other inputs: {detail}");
    assert!(detail.contains(&format!("seed {SEED}")), "{detail}");
    assert!(detail.contains("shortest: sum3("), "{detail}");
    assert_eq!(
        std::fs::read_to_string(dir.join(harness::CASES)).unwrap(),
        before,
        "the held-out inputs are not kept in the recording"
    );
    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_correct_python_port_passes_the_held_out_check_with_float_arguments() {
    if !common::have("python3") {
        return;
    }
    let (repo, dir) = recorded_py("held-out-py-correct", PY_SOURCE, PY_CORRECT, 8);
    let cases = std::fs::read_to_string(dir.join(harness::CASES)).unwrap();
    assert!(cases.contains("\"kwargs\""), "keyword-only cases: {cases}");

    let outcome = rust_anything::fuzz::held_out(&rust_anything::fuzz::HeldOutOptions {
        crate_dir: &dir,
        cases: 50,
        seed: Some(SEED),
        node_args: &[],
    })
    .unwrap();
    assert_eq!(
        (outcome.fresh_failed, outcome.perturbed_failed),
        (0, 0),
        "{:?}",
        outcome.mismatches
    );
    assert!(outcome.fresh >= 2, "both functions were drawn: {outcome:?}");
    assert!(outcome.perturbed > 0, "{outcome:?}");

    let checks = gate_seeded(&dir, 50, Some(SEED));
    let (passed, detail) = check(&checks, "held-out").unwrap_or_else(|| panic!("{checks:?}"));
    assert!(passed, "a correct port passes: {detail}");
    assert!(
        detail.contains(" fresh and ") && detail.contains(" perturbed inputs match"),
        "{detail}"
    );
    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn an_all_keyword_python_function_gets_perturbed_held_out_inputs() {
    if !common::have("python3") {
        return;
    }
    let (repo, dir) = recorded_py(
        "held-out-py-all-keyword",
        "def tag(*, text: str, suffix: str = \"!\") -> str:\n    return text + suffix\n",
        "pub fn tag(text: String, suffix: String) -> Result<String, String> {\n    Ok(format!(\"{text}{suffix}\"))\n}\n",
        8,
    );
    let before = std::fs::read(dir.join(harness::CASES)).unwrap();
    let outcome = rust_anything::fuzz::held_out(&rust_anything::fuzz::HeldOutOptions {
        crate_dir: &dir,
        cases: 50,
        seed: Some(SEED),
        node_args: &[],
    })
    .unwrap();
    assert!(outcome.perturbed > 0, "{outcome:?}");
    assert_eq!(
        (outcome.fresh_failed, outcome.perturbed_failed),
        (0, 0),
        "{outcome:?}"
    );
    assert_eq!(std::fs::read(dir.join(harness::CASES)).unwrap(), before);
    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_language_whose_ports_nobody_has_run_skips_the_check_and_says_why() {
    let repo = std::env::temp_dir().join(format!(
        "rust-anything-held-out-skip-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&repo);
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(
        repo.join("calc.py"),
        "def add(a: int, b: int) -> int:\n    return a + b\n",
    )
    .unwrap();
    let dir = repo.join("rust/unit");
    bridge::bridge(&bridge::Options {
        root: &repo,
        unit: "calc.py",
        kind: None,
        out: Some(dir.clone()),
        name: None,
        force: false,
        keep: Vec::new(),
        lang: None,
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    })
    .unwrap();
    let manifest = bridge::Manifest::load(&dir).unwrap();
    assert_eq!(
        rust_anything::fuzz::unsupported(manifest.language, manifest.kind),
        None,
        "a Python PyO3 port is run end to end, so it no longer skips"
    );
    let why = rust_anything::fuzz::unsupported(manifest.language, Kind::Ffi)
        .expect("a JSON dispatcher has not been run end to end");
    assert!(why.contains("Python"), "{why}");
    assert!(why.contains("JSON dispatcher"), "{why}");
    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn inputs_that_cannot_be_recorded_fail_instead_of_reading_as_a_pass() {
    if !common::have("node") {
        return;
    }
    // The original hangs once a flag file exists, as if it timed out on every fresh input.
    let flag = std::env::temp_dir().join(format!("rust-anything-hang-{}", std::process::id()));
    let _ = std::fs::remove_file(&flag);
    let source = format!(
        "import {{ existsSync }} from 'node:fs'\n\
         export function twice(n: number): number {{\n  \
         if (existsSync({:?})) {{ while (true) {{}} }}\n  return n * 2\n}}\n",
        flag.display().to_string()
    );
    let (repo, dir) = recorded_from(
        "held-out-hang",
        &source,
        "pub fn twice(n: f64) -> Result<f64, String> {\n    Ok(n * 2.0)\n}\n",
        2,
    );
    std::fs::write(&flag, "").unwrap();
    let case_timeout = |cmd: &mut std::process::Command| {
        cmd.env("RUST_ANYTHING_CASE_TIMEOUT", "0.5");
    };

    let before = std::fs::read(dir.join(harness::CASES)).unwrap();
    let mut fuzz = common::cli();
    fuzz.args(["fuzz", "--seed", "3", "--cases", "3"]).arg(&dir);
    case_timeout(&mut fuzz);
    let out = fuzz.output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_ne!(out.status.code(), Some(0), "{stderr}");
    assert!(stderr.contains("could not be recorded"), "{stderr}");
    assert_eq!(
        std::fs::read(dir.join(harness::CASES)).unwrap(),
        before,
        "a failed fuzz leaves the recording as it was"
    );

    let held = rust_anything::fuzz::held_out(&rust_anything::fuzz::HeldOutOptions {
        crate_dir: &dir,
        cases: 3,
        seed: Some(3),
        node_args: &[],
    });
    assert!(format!("{:#}", held.unwrap_err()).contains("none could be recorded"));
    assert_eq!(
        std::fs::read(dir.join(harness::CASES)).unwrap(),
        before,
        "a failed held-out run leaves the recording as it was"
    );
    std::fs::remove_file(&flag).unwrap();
    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_run_with_nothing_new_to_try_passes_and_says_so() {
    if !common::have("node") {
        return;
    }
    let (repo, dir) = recorded_from(
        "held-out-nothing-new",
        "export function negate(a: boolean): boolean {\n  return !a\n}\n",
        "pub fn negate(a: bool) -> Result<bool, String> {\n    Ok(!a)\n}\n",
        5,
    );
    let cases = std::fs::read_to_string(dir.join(harness::CASES)).unwrap();
    assert!(cases.contains("true") && cases.contains("false"), "{cases}");
    let (passed, detail) = check(&gate_with(&dir, 50), "held-out").unwrap();
    assert!(passed, "{detail}");
    assert!(detail.starts_with("nothing new to try"), "{detail}");
    assert!(
        detail.contains("only the recorded cases were checked"),
        "{detail}"
    );
    std::fs::remove_dir_all(&repo).unwrap();
}

const PY_ADD: &str = "def add(a: int, b: int) -> int:\n    return a + b\n";

/// What the user decided: `i64` is enough for the real inputs, so the port wraps above it.
const PY_ADD_I64: &str = "pub fn add(a: i64, b: i64) -> Result<i64, String> {\n    \
                          Ok(a.wrapping_add(b))\n}\n";

fn held_out_seeds(
    dir: &Path,
    seeds: std::ops::RangeInclusive<u64>,
) -> Vec<rust_anything::fuzz::HeldOutOutcome> {
    seeds
        .map(|seed| {
            rust_anything::fuzz::held_out(&rust_anything::fuzz::HeldOutOptions {
                crate_dir: dir,
                cases: 50,
                seed: Some(seed),
                node_args: &[],
            })
            .unwrap()
        })
        .collect()
}

#[test]
fn an_int_beyond_i64_entry_keeps_held_out_draws_that_overflow_from_failing_gate() {
    if !common::have("python3") {
        return;
    }
    let (repo, dir) = recorded_py("held-out-py-int-beyond", PY_ADD, PY_ADD_I64, 2);
    let known = dir.join(rust_anything::recording::KNOWN_DIFFS);
    let before = std::fs::read(dir.join(harness::CASES)).unwrap();

    let without = held_out_seeds(&dir, 1..=5);
    assert!(
        without.iter().all(|o| o.failed() > 0),
        "every draw reaches an int beyond i64 without an entry: {without:?}"
    );

    std::fs::write(
        &known,
        "{\"fn\": \"add\", \"when\": \"int-beyond-i64\", \"reason\": \"i64 is enough for the real inputs\"}\n",
    )
    .unwrap();
    let with = held_out_seeds(&dir, 1..=5);
    for o in &with {
        assert_eq!(o.failed(), 0, "{:?}", o.mismatches);
        assert!(o.accepted > 0, "{o:?}");
    }

    let checks = gate_seeded(&dir, 50, Some(SEED));
    let (passed, detail) = check(&checks, "held-out").unwrap_or_else(|| panic!("{checks:?}"));
    assert!(passed, "{detail}");
    let accepted: usize = detail
        .split(" accepted as known differences")
        .next()
        .and_then(|head| head.rsplit(", ").next())
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("the line says how many were accepted: {detail}"));
    let counted = |after: &str, before: &str| -> usize {
        let tail = detail
            .split(after)
            .nth(1)
            .unwrap_or_else(|| panic!("{detail}"));
        tail.split(before)
            .next()
            .unwrap()
            .trim()
            .parse()
            .unwrap_or_else(|_| panic!("{detail}"))
    };
    let (fresh, perturbed) = (
        detail
            .split(" fresh")
            .next()
            .unwrap()
            .parse::<usize>()
            .unwrap(),
        counted(" fresh and ", " perturbed"),
    );
    let matched = counted("perturbed inputs, ", " match the original");
    assert!(accepted > 0, "{detail}");
    assert_eq!(
        matched + accepted,
        fresh + perturbed,
        "accepted inputs are not matches: {detail}"
    );
    assert!(
        detail.contains("accepted as known differences in known-diffs.jsonl"),
        "{detail}"
    );
    assert_eq!(std::fs::read(dir.join(harness::CASES)).unwrap(), before);
    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn an_int_beyond_i64_entry_does_not_hide_a_wrong_port_where_the_result_fits() {
    if !common::have("python3") {
        return;
    }
    let (repo, dir) = recorded_py(
        "held-out-py-int-beyond-wrong",
        PY_ADD,
        "pub fn add(a: i64, b: i64) -> Result<i64, String> {\n    if a > 1 && b > 1 {\n        \
         Ok(a.wrapping_add(b).wrapping_sub(1))\n    } else {\n        Ok(a.wrapping_add(b))\n    }\n}\n",
        2,
    );
    std::fs::write(
        dir.join(rust_anything::recording::KNOWN_DIFFS),
        "{\"fn\": \"add\", \"when\": \"int-beyond-i64\", \"reason\": \"i64 is enough for the real inputs\"}\n",
    )
    .unwrap();
    let outcomes = held_out_seeds(&dir, 1..=3);
    assert!(
        outcomes.iter().all(|o| o.failed() > 0),
        "a wrong sum that fits in i64 still fails: {outcomes:?}"
    );
    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn an_int_beyond_i64_entry_only_held_out_draws_need_is_not_reported_as_unused() {
    if !common::have("python3") {
        return;
    }
    let (repo, dir) = recorded_py("held-out-py-int-beyond-unused", PY_ADD, PY_ADD_I64, 2);
    let cases = dir.join(harness::CASES);
    let fits: String = std::fs::read_to_string(&cases)
        .unwrap()
        .lines()
        .filter(|l| !l.contains("\"$int\""))
        .map(|l| format!("{l}\n"))
        .collect();
    assert!(!fits.is_empty());
    std::fs::write(&cases, fits).unwrap();
    std::fs::write(
        dir.join(rust_anything::recording::KNOWN_DIFFS),
        "{\"fn\": \"add\", \"when\": \"int-beyond-i64\", \"reason\": \"i64 is enough for the real inputs\"}\n",
    )
    .unwrap();
    let recorded = harness::diff(&harness::DiffOptions {
        crate_dir: &dir,
        module: None,
        ignore_key_order: false,
        node_args: &[],
        float_tolerance: None,
    })
    .unwrap();
    assert_eq!(recorded.failed, 0, "{:?}", recorded.mismatches);
    assert_eq!(
        recorded.stale_known.len(),
        1,
        "no recorded case needs the entry: {:?}",
        recorded.stale_known
    );

    let checks = gate_seeded(&dir, 50, Some(SEED));
    let (held_out, detail) = check(&checks, "held-out").unwrap_or_else(|| panic!("{checks:?}"));
    assert!(held_out, "{detail}");
    assert!(detail.contains("accepted as known differences"), "{detail}");
    assert!(
        check(&checks, "known diffs").is_none_or(|(passed, _)| passed),
        "the held-out draws use the entry: {checks:?}"
    );
    std::fs::remove_dir_all(&repo).unwrap();
}
