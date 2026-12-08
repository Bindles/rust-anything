//! `record` keeps what a call did besides returning: the arguments after it and what it printed.
//! `diff` compares both with the port's, so a no-op port of an in-place mutator or a printer
//! fails. A recording without them (made before) is compared by return value only, and says so.
//!
//! A hand-written JS or Python module stands in for the built Rust module, so these tests check
//! the drivers without compiling a native crate.

mod common;

use std::path::{Path, PathBuf};

use rust_anything::bridge::{self, Kind};
use rust_anything::harness::{self, DiffOptions, DiffOutcome, RecordOptions};
use rust_anything::lang::Lang;
use rust_anything::shadow;
use rust_anything::walk::Canonical;

const TS_SOURCE: &str = "\
export function sortInPlace(xs: number[]): void { xs.sort((a, b) => a - b) }
export function bump(o: { n: number }): number { o.n += 1; return o.n }
export function shout(s: string): string { console.log(s); return s.toUpperCase() }
export function total(xs: number[]): number { let t = 0; for (const x of xs) t += x; return t }
";

const PY_SOURCE: &str = "\
def sort_in_place(xs: list[int]) -> None:
    xs.sort()


def bump(itemCounts: dict[str, int]) -> int:
    itemCounts['n'] = itemCounts.get('n', 0) + 1
    return itemCounts['n']


def shout(s: str) -> str:
    print(s)
    return s.upper()


def total(xs: list[int]) -> int:
    return sum(xs)
";

const TS_INPUTS: &str = "\
{\"fn\":\"sortInPlace\",\"args\":[[3,1,2]]}
{\"fn\":\"sortInPlace\",\"args\":[[]]}
{\"fn\":\"bump\",\"args\":[{\"n\":1}]}
{\"fn\":\"shout\",\"args\":[\"hi\"]}
{\"fn\":\"total\",\"args\":[[1,2,3]]}
";

const PY_INPUTS: &str = "\
{\"fn\":\"sort_in_place\",\"args\":[[3,1,2]]}
{\"fn\":\"sort_in_place\",\"args\":[[]]}
{\"fn\":\"bump\",\"args\":[],\"kwargs\":{\"itemCounts\":{\"n\":1}}}
{\"fn\":\"shout\",\"args\":[\"hi\"]}
{\"fn\":\"total\",\"args\":[[1,2,3]]}
";

struct Project {
    root: PathBuf,
    crate_dir: PathBuf,
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn project(name: &str, file: &str, source: &str, kind: Option<Kind>, lang: Lang) -> Project {
    let root =
        std::env::temp_dir().join(format!("rust-anything-post-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join(file), source).unwrap();
    let crate_dir = root.join("port");
    let outcome = bridge::bridge(&bridge::Options {
        root: &root,
        unit: file,
        kind,
        out: Some(crate_dir.clone()),
        name: Some("sample-rs".into()),
        force: false,
        keep: Vec::new(),
        lang: Some(lang),
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    })
    .unwrap();
    assert_eq!(
        outcome.exports.len(),
        4,
        "every function is bridged now that mutation and output are recorded: {outcome:?}"
    );
    common::mark_built(&crate_dir);
    Project { root, crate_dir }
}

fn record(p: &Project, inputs: &str) -> String {
    let path = p.root.join("inputs.jsonl");
    std::fs::write(&path, inputs).unwrap();
    harness::record(&RecordOptions {
        crate_dir: &p.crate_dir,
        count: 0,
        inputs: Some(&path),
        module: None,
        resolve_from: None,
        node_args: &[],
        sandbox: false,
    })
    .unwrap();
    std::fs::read_to_string(p.crate_dir.join(harness::CASES)).unwrap()
}

fn diff(p: &Project) -> DiffOutcome {
    harness::diff(&DiffOptions {
        crate_dir: &p.crate_dir,
        module: None,
        ignore_key_order: false,
        float_tolerance: None,
        node_args: &[],
    })
    .unwrap()
}

fn failed_functions(outcome: &DiffOutcome) -> Vec<String> {
    let mut names: Vec<String> = outcome
        .mismatches
        .iter()
        .map(|m| m["fn"].as_str().unwrap_or_default().to_string())
        .collect();
    names.sort();
    names.dedup();
    names
}

fn case_of(cases: &str, name: &str, nth: usize) -> serde_json::Value {
    cases
        .lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
        .filter(|c| c["fn"] == name)
        .nth(nth)
        .unwrap_or_else(|| panic!("no case {nth} of {name} in {cases}"))
}

// ---- TS/JS -----------------------------------------------------------------------------------

fn ts_stand_in(dir: &Path, port: &str) {
    std::fs::write(dir.join("index.cjs"), port).unwrap();
}

const TS_NO_OP: &str = "\
exports.sortInPlace = xs => undefined
exports.bump = o => o.n + 1
exports.shout = s => s.toUpperCase()
exports.total = xs => xs.reduce((a, b) => a + b, 0)
";

const TS_FAITHFUL: &str = "\
exports.sortInPlace = xs => { xs.sort((a, b) => a - b) }
exports.bump = o => { o.n += 1; return o.n }
exports.shout = s => { process.stdout.write(s + '\\n'); return s.toUpperCase() }
exports.total = xs => xs.reduce((a, b) => a + b, 0)
";

#[test]
fn ts_record_keeps_the_arguments_after_the_call_and_what_it_printed() {
    if !common::have("node") {
        return;
    }
    let p = project("ts-record", "m.ts", TS_SOURCE, Some(Kind::Napi), Lang::Ts);
    let cases = record(&p, TS_INPUTS);
    let sorted = case_of(&cases, "sortInPlace", 0);
    assert_eq!(sorted["args"], serde_json::json!([[3, 1, 2]]));
    assert_eq!(
        sorted["args_after"],
        serde_json::json!([[1, 2, 3]]),
        "{sorted}"
    );
    assert_eq!(sorted["post"], true, "{sorted}");
    let bumped = case_of(&cases, "bump", 0);
    assert_eq!(
        bumped["args_after"],
        serde_json::json!([{ "n": 2 }]),
        "{bumped}"
    );
    let shouted = case_of(&cases, "shout", 0);
    assert_eq!(shouted["stdout"], "hi\n", "{shouted}");
    assert!(shouted.get("args_after").is_none(), "unchanged: not stored");
    let total = case_of(&cases, "total", 0);
    assert_eq!(total["post"], true);
    assert!(total.get("args_after").is_none() && total.get("stdout").is_none());
}

#[test]
fn ts_a_no_op_port_of_a_mutator_and_a_printer_fails_diff() {
    if !common::have("node") {
        return;
    }
    let p = project("ts-noop", "m.ts", TS_SOURCE, Some(Kind::Napi), Lang::Ts);
    record(&p, TS_INPUTS);
    ts_stand_in(&p.crate_dir, TS_NO_OP);
    let outcome = diff(&p);
    assert!(
        outcome.failed > 0,
        "a no-op port must not pass: {outcome:?}"
    );
    assert_eq!(failed_functions(&outcome), ["bump", "shout", "sortInPlace"]);
    let by = |name: &str| outcome.mismatches.iter().find(|m| m["fn"] == name).unwrap();
    // The mismatch shows what the arguments were after the call, in the original and in the port.
    assert_eq!(
        by("sortInPlace")["expected"]["args_after"],
        serde_json::json!([[1, 2, 3]])
    );
    assert_eq!(
        by("sortInPlace")["actual"]["args_after"],
        serde_json::json!([[3, 1, 2]])
    );
    assert_eq!(by("shout")["expected"]["stdout"], "hi\n");
    assert_eq!(by("shout")["actual"]["stdout"], "");
    assert!(
        outcome.notes.iter().all(|n| !n.contains("legacy")),
        "{:?}",
        outcome.notes
    );
}

#[test]
fn ts_a_port_that_mutates_and_prints_like_the_original_passes() {
    if !common::have("node") {
        return;
    }
    let p = project("ts-ok", "m.ts", TS_SOURCE, Some(Kind::Napi), Lang::Ts);
    record(&p, TS_INPUTS);
    ts_stand_in(&p.crate_dir, TS_FAITHFUL);
    let outcome = diff(&p);
    assert_eq!(outcome.failed, 0, "{:?}", outcome.mismatches);
    assert_eq!(outcome.passed, 5);
}

#[test]
fn ts_a_port_that_mutates_the_wrong_way_or_prints_the_wrong_text_fails() {
    if !common::have("node") {
        return;
    }
    let p = project("ts-wrong", "m.ts", TS_SOURCE, Some(Kind::Napi), Lang::Ts);
    record(&p, TS_INPUTS);
    ts_stand_in(
        &p.crate_dir,
        "exports.sortInPlace = xs => { xs.sort((a, b) => b - a) }\n\
         exports.bump = o => { o.n += 1; o.extra = true; return o.n }\n\
         exports.shout = s => { process.stdout.write(s); return s.toUpperCase() }\n\
         exports.total = xs => xs.reduce((a, b) => a + b, 0)\n",
    );
    let outcome = diff(&p);
    assert_eq!(failed_functions(&outcome), ["bump", "shout", "sortInPlace"]);
}

#[test]
fn ts_a_recording_without_post_call_state_is_compared_by_return_value_and_says_so() {
    if !common::have("node") {
        return;
    }
    let p = project("ts-legacy", "m.ts", TS_SOURCE, Some(Kind::Napi), Lang::Ts);
    let cases = record(&p, TS_INPUTS);
    let legacy: String = cases
        .lines()
        .map(|l| {
            let mut c: serde_json::Value = serde_json::from_str(l).unwrap();
            for key in ["post", "args_after", "stdout"] {
                c.as_object_mut().unwrap().remove(key);
            }
            format!("{c}\n")
        })
        .collect();
    std::fs::write(p.crate_dir.join(harness::CASES), legacy).unwrap();
    ts_stand_in(&p.crate_dir, TS_NO_OP);
    let outcome = diff(&p);
    // Return values only: `sortInPlace` returned nothing in both, and the rest agree.
    assert_eq!(outcome.failed, 0, "{:?}", outcome.mismatches);
    assert!(
        outcome
            .notes
            .iter()
            .any(|n| n.contains("legacy recording") && n.contains("5 of 5")),
        "{:?}",
        outcome.notes
    );
}

// ---- Python ----------------------------------------------------------------------------------

fn py_stand_in(p: &Project, code: &str) {
    let lib = bridge::Manifest::load(&p.crate_dir).unwrap().lib_name();
    std::fs::write(
        p.crate_dir.join("python").join(lib).join("__init__.py"),
        code,
    )
    .unwrap();
}

const PY_NO_OP: &str = "\
def sort_in_place(xs):
    return None


def bump(item_counts):
    return item_counts.get('n', 0) + 1


def shout(s):
    return s.upper()


def total(xs):
    return sum(xs)
";

const PY_FAITHFUL: &str = "\
import sys


def sort_in_place(xs):
    xs.sort()


def bump(item_counts):
    item_counts['n'] = item_counts.get('n', 0) + 1
    return item_counts['n']


def shout(s):
    sys.stdout.write(s + '\\n')
    return s.upper()


def total(xs):
    return sum(xs)
";

#[test]
fn python_record_keeps_the_arguments_after_the_call_and_what_it_printed() {
    if common::python().is_none() {
        return;
    }
    let p = project("py-record", "m.py", PY_SOURCE, None, Lang::Python);
    let cases = record(&p, PY_INPUTS);
    let sorted = case_of(&cases, "sort_in_place", 0);
    assert_eq!(
        sorted["args_after"],
        serde_json::json!([[1, 2, 3]]),
        "{sorted}"
    );
    assert_eq!(sorted["post"], true, "{sorted}");
    let bumped = case_of(&cases, "bump", 0);
    assert_eq!(
        bumped["kwargs_after"],
        serde_json::json!({"itemCounts": {"n": 2}}),
        "{bumped}"
    );
    let shouted = case_of(&cases, "shout", 0);
    assert_eq!(shouted["stdout"], "hi\n", "{shouted}");
    let total = case_of(&cases, "total", 0);
    assert!(total.get("args_after").is_none() && total.get("stdout").is_none());
}

#[test]
fn python_a_no_op_port_of_a_mutator_and_a_printer_fails_diff() {
    if common::python().is_none() {
        return;
    }
    let p = project("py-noop", "m.py", PY_SOURCE, None, Lang::Python);
    record(&p, PY_INPUTS);
    py_stand_in(&p, PY_NO_OP);
    let outcome = diff(&p);
    assert!(
        outcome.failed > 0,
        "a no-op port must not pass: {outcome:?}"
    );
    assert_eq!(
        failed_functions(&outcome),
        ["bump", "shout", "sort_in_place"]
    );
    let by = |name: &str| outcome.mismatches.iter().find(|m| m["fn"] == name).unwrap();
    assert_eq!(
        by("sort_in_place")["expected"]["args_after"],
        serde_json::json!([[1, 2, 3]])
    );
    assert_eq!(by("shout")["expected"]["stdout"], "hi\n");
}

#[test]
fn python_a_port_that_mutates_and_prints_like_the_original_passes() {
    if common::python().is_none() {
        return;
    }
    let p = project("py-ok", "m.py", PY_SOURCE, None, Lang::Python);
    record(&p, PY_INPUTS);
    py_stand_in(&p, PY_FAITHFUL);
    let outcome = diff(&p);
    assert_eq!(outcome.failed, 0, "{:?}", outcome.mismatches);
    assert_eq!(outcome.passed, 5);
}

#[test]
fn python_an_empty_write_is_recorded_and_named_in_diff() {
    if common::python().is_none() {
        return;
    }
    // The original writes only an empty string: no text reaches the recording, so the call itself
    // has to be kept, and `diff` has to say that a port's `stdout` cannot show it.
    let source = PY_SOURCE.replace(
        "def shout(s: str) -> str:\n    print(s)\n    return s.upper()",
        "def shout(s: str) -> str:\n    print('', end='')\n    return s.upper()",
    );
    assert_ne!(source, PY_SOURCE, "the shout body moved");
    let p = project("py-empty-write", "m.py", &source, None, Lang::Python);
    let cases = record(&p, PY_INPUTS);
    let shouted = case_of(&cases, "shout", 0);
    assert_eq!(shouted["stdout"], "", "{shouted}");
    let faithful = PY_FAITHFUL.replace("    sys.stdout.write(s + '\\n')\n", "");
    assert_ne!(faithful, PY_FAITHFUL, "the stand-in body moved");
    py_stand_in(&p, &faithful);
    let outcome = diff(&p);
    assert_eq!(outcome.failed, 0, "{:#?}", outcome.mismatches);
    let note = outcome
        .notes
        .iter()
        .find(|n| n.contains("sys.stdout.write"))
        .unwrap_or_else(|| panic!("no note about the empty write: {:?}", outcome.notes));
    assert!(note.contains("1 case"), "{note}");
    // A gate that says nothing about it would be the silent pass the issue is about.
    let gate = rust_anything::gate::gate_with(
        &p.crate_dir,
        &[],
        &rust_anything::gate::GateOptions {
            held_out_cases: 0,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(
        gate.notes.iter().any(|n| n.contains("sys.stdout.write")),
        "gate must print the note: {:?}",
        gate.notes
    );
}

#[test]
fn python_an_empty_write_beside_printed_text_is_recorded_too() {
    if common::python().is_none() {
        return;
    }
    // The call prints text after the empty write, so `stdout` holds the text alone: the write
    // itself is kept aside, and `diff` names it even though a port's text matches.
    let source = format!(
        "import sys\n{}",
        PY_SOURCE.replace(
            "def shout(s: str) -> str:\n    print(s)\n    return s.upper()",
            "def shout(s: str) -> str:\n    sys.stdout.write('')\n    print(s)\n    return s.upper()",
        )
    );
    assert_ne!(
        source,
        format!("import sys\n{PY_SOURCE}"),
        "the shout body moved"
    );
    let p = project("py-empty-write-mixed", "m.py", &source, None, Lang::Python);
    let cases = record(&p, PY_INPUTS);
    let shouted = case_of(&cases, "shout", 0);
    assert_eq!(shouted["stdout"], "hi\n", "{shouted}");
    assert_eq!(shouted["stdout_empty"], true, "{shouted}");
    py_stand_in(&p, PY_FAITHFUL);
    let outcome = diff(&p);
    assert_eq!(outcome.failed, 0, "{:#?}", outcome.mismatches);
    let note = outcome
        .notes
        .iter()
        .find(|n| n.contains("sys.stdout.write"))
        .unwrap_or_else(|| panic!("no note about the empty write: {:?}", outcome.notes));
    assert!(note.contains("1 case"), "{note}");
}

#[test]
fn python_diff_distinguishes_bool_from_equal_int_in_a_mutated_argument() {
    if common::python().is_none() {
        return;
    }
    let source = PY_SOURCE.replace(
        "def sort_in_place(xs: list[int]) -> None:\n    xs.sort()",
        "def sort_in_place(xs: list[int | bool]) -> None:\n    if xs:\n        xs[0] = True",
    );
    let original = format!("from __future__ import annotations\n\n{source}");
    let p = project("py-bool-mutation", "m.py", &original, None, Lang::Python);
    let cases = record(
        &p,
        concat!(
            r#"{"fn":"sort_in_place","args":[[1]]}"#,
            "\n",
            r#"{"fn":"sort_in_place","args":[[true]]}"#,
            "\n",
        ),
    );

    py_stand_in(&p, "def sort_in_place(xs):\n    return None\n");
    let outcome = diff(&p);
    assert_eq!((outcome.passed, outcome.failed), (1, 1), "{outcome:?}");
    assert_eq!(
        case_of(&cases, "sort_in_place", 0)["args_after"],
        serde_json::json!([[true]])
    );
    assert!(
        case_of(&cases, "sort_in_place", 1)
            .get("args_after")
            .is_none()
    );

    py_stand_in(&p, "def sort_in_place(xs):\n    xs[0] = True\n");
    let outcome = diff(&p);
    assert_eq!((outcome.passed, outcome.failed), (2, 0), "{outcome:?}");
}

#[test]
fn python_diff_observes_mutated_dict_order_unless_ignored() {
    if common::python().is_none() {
        return;
    }
    let original = PY_SOURCE.replace(
        "itemCounts['n'] = itemCounts.get('n', 0) + 1",
        "itemCounts['n'] = itemCounts.pop('n')",
    );
    let p = project("py-order-mutation", "m.py", &original, None, Lang::Python);
    let cases = record(
        &p,
        concat!(
            r#"{"fn":"bump","args":[{"n":1,"other":2}]}"#,
            "\n",
            r#"{"fn":"bump","args":[],"kwargs":{"itemCounts":{"n":1,"other":2}}}"#,
            "\n",
            r#"{"fn":"bump","args":[{"other":2,"n":1}]}"#,
            "\n",
        ),
    );

    let unordered = || {
        harness::diff(&DiffOptions {
            crate_dir: &p.crate_dir,
            module: None,
            ignore_key_order: true,
            float_tolerance: None,
            node_args: &[],
        })
        .unwrap()
    };
    py_stand_in(&p, "def bump(item_counts):\n    return item_counts['n']\n");
    let outcome = diff(&p);
    assert_eq!((outcome.passed, outcome.failed), (1, 2), "{outcome:?}");
    assert_eq!(
        outcome.mismatches[0]["at"]["channel"],
        "arguments after the call"
    );
    assert_eq!(
        outcome.mismatches[1]["at"]["channel"],
        "keyword arguments after the call"
    );
    assert!(
        outcome
            .mismatches
            .iter()
            .all(|m| m["at"]["kind"] == "key order")
    );
    let positional = case_of(&cases, "bump", 0);
    let keyword = case_of(&cases, "bump", 1);
    for state in [
        &positional["args_after"][0],
        &keyword["kwargs_after"]["itemCounts"],
    ] {
        assert!(
            state
                .as_object()
                .unwrap()
                .keys()
                .map(String::as_str)
                .eq(["other", "n"]),
            "{state}"
        );
    }
    let outcome = unordered();
    assert_eq!((outcome.passed, outcome.failed), (3, 0), "{outcome:?}");

    py_stand_in(
        &p,
        "def bump(item_counts):\n    item_counts['other'] += 1\n    return item_counts['n']\n",
    );
    let outcome = unordered();
    assert_eq!((outcome.passed, outcome.failed), (0, 3), "{outcome:?}");

    py_stand_in(
        &p,
        "def bump(item_counts):\n    item_counts['n'] = item_counts.pop('n')\n    return item_counts['n']\n",
    );
    let outcome = diff(&p);
    assert_eq!((outcome.passed, outcome.failed), (3, 0), "{outcome:?}");
}

#[test]
fn python_a_recording_without_post_call_state_is_compared_by_return_value_and_says_so() {
    if common::python().is_none() {
        return;
    }
    let p = project("py-legacy", "m.py", PY_SOURCE, None, Lang::Python);
    let cases = record(&p, PY_INPUTS);
    let legacy: String = cases
        .lines()
        .map(|l| {
            let mut c: serde_json::Value = serde_json::from_str(l).unwrap();
            for key in ["post", "args_after", "stdout"] {
                c.as_object_mut().unwrap().remove(key);
            }
            format!("{c}\n")
        })
        .collect();
    std::fs::write(p.crate_dir.join(harness::CASES), legacy).unwrap();
    py_stand_in(&p, PY_NO_OP);
    let outcome = diff(&p);
    assert_eq!(outcome.failed, 0, "{:?}", outcome.mismatches);
    assert!(
        outcome
            .notes
            .iter()
            .any(|n| n.contains("legacy recording") && n.contains("5 of 5")),
        "{:?}",
        outcome.notes
    );
}

// ---- shadow ----------------------------------------------------------------------------------

/// Runs `sortInPlace`, `bump` and `shout` through the generated shadow module in `mode` and
/// returns what the script printed and the shadow's own report.
fn shadow_run(p: &Project, mode: &str) -> (String, serde_json::Value) {
    let out = shadow::shadow(&p.crate_dir, None).unwrap();
    let module = out
        .path
        .canonical()
        .unwrap()
        .strip_prefix(p.crate_dir.canonical().unwrap())
        .unwrap()
        .to_string_lossy()
        .replace('\\', "/");
    let script = p.crate_dir.join("use.ts");
    std::fs::write(
        &script,
        format!(
            "import {{ sortInPlace, bump, shout, shadowStats, onMismatch }} from './{module}'\n\
             const seen: string[] = []\n\
             onMismatch(m => seen.push(m.fn))\n\
             const xs = [3, 1, 2]\n\
             const o = {{ n: 1 }}\n\
             sortInPlace(xs)\n\
             const n = bump(o)\n\
             const loud = shout('hi')\n\
             process.stderr.write(JSON.stringify({{ xs, o, n, loud, calls: shadowStats.calls, seen }}))\n"
        ),
    )
    .unwrap();
    let run = std::process::Command::new("node")
        .arg(&script)
        .env("RUST_ANYTHING_MODE", mode)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&run.stderr);
    let report = stderr
        .lines()
        .rev()
        .find_map(|l| serde_json::from_str(l).ok())
        .unwrap_or_else(|| panic!("{stderr}"));
    (String::from_utf8_lossy(&run.stdout).into_owned(), report)
}

#[test]
fn ts_shadow_runs_rust_on_copies_and_compares_arguments_and_output() {
    if !common::have("node") {
        return;
    }
    let p = project("ts-shadow", "m.ts", TS_SOURCE, Some(Kind::Napi), Lang::Ts);
    ts_stand_in(&p.crate_dir, TS_FAITHFUL);
    // The original's answers and effects reach the caller once, and Rust agrees.
    let (printed, report) = shadow_run(&p, "shadow");
    assert_eq!(
        printed, "hi\n",
        "the original prints once; Rust's copy is held back"
    );
    assert_eq!(report["xs"], serde_json::json!([1, 2, 3]));
    assert_eq!(report["o"], serde_json::json!({ "n": 2 }));
    assert_eq!(report["calls"], 3, "{report}");
    assert_eq!(report["seen"], serde_json::json!([]), "{report}");
    std::fs::remove_dir_all(p.crate_dir.join("shadow")).unwrap();
    // A no-op port is reported, and callers still get the original's effects.
    ts_stand_in(&p.crate_dir, TS_NO_OP);
    let (printed, report) = shadow_run(&p, "shadow");
    assert_eq!(printed, "hi\n");
    assert_eq!(report["xs"], serde_json::json!([1, 2, 3]), "{report}");
    assert_eq!(
        report["seen"],
        serde_json::json!(["sortInPlace", "bump", "shout"]),
        "{report}"
    );
}

// ---- Ruby ------------------------------------------------------------------------------------

const RB_SOURCE: &str = "\
module M
  # @param xs [Array<Integer>]
  # @return [nil]
  def self.sort_in_place(xs)
    xs.sort!
    nil
  end

  # @param s [String]
  # @return [Integer]
  def self.mark(s)
    s << \"!\"
    s.length
  end

  # @param s [String]
  # @return [String]
  def self.shout(s)
    puts s
    s.upcase
  end

  # @param xs [Array<Integer>]
  # @return [Integer]
  def self.total(xs)
    xs.sum
  end
end
";

const RB_INPUTS: &str = "\
{\"fn\":\"sort_in_place\",\"args\":[[3,1,2]]}
{\"fn\":\"mark\",\"args\":[\"ab\"]}
{\"fn\":\"shout\",\"args\":[\"hi\"]}
{\"fn\":\"total\",\"args\":[[1,2,3]]}
";

fn rb_stand_in(p: &Project, body: &str) {
    let lib = bridge::Manifest::load(&p.crate_dir).unwrap().lib_name();
    std::fs::create_dir_all(p.crate_dir.join("ruby")).unwrap();
    std::fs::write(
        p.crate_dir.join("ruby").join(format!("{lib}.rb")),
        format!("class << M\n{body}end\n"),
    )
    .unwrap();
}

const RB_NO_OP: &str = "\
  def sort_in_place(xs) = nil
  def mark(s) = s.length + 1
  def shout(s) = s.upcase
  def total(xs) = xs.sum
";

const RB_FAITHFUL: &str = "\
  def sort_in_place(xs)
    xs.sort!
    nil
  end

  def mark(s)
    s << \"!\"
    s.length
  end

  def shout(s)
    puts s
    s.upcase
  end

  def total(xs) = xs.sum
";

#[test]
fn ruby_record_keeps_the_arguments_after_the_call_and_what_it_printed() {
    if !common::have_ruby_3() {
        return;
    }
    let p = project("rb-record", "m.rb", RB_SOURCE, None, Lang::Ruby);
    let cases = record(&p, RB_INPUTS);
    let sorted = case_of(&cases, "sort_in_place", 0);
    assert_eq!(
        sorted["args_after"],
        serde_json::json!([[1, 2, 3]]),
        "{sorted}"
    );
    assert_eq!(sorted["post"], true, "{sorted}");
    // The case keeps the arguments the call was given, not what it left behind.
    let marked = case_of(&cases, "mark", 0);
    assert_eq!(marked["args"], serde_json::json!(["ab"]), "{marked}");
    assert_eq!(marked["args_after"], serde_json::json!(["ab!"]), "{marked}");
    assert_eq!(case_of(&cases, "shout", 0)["stdout"], "hi\n");
    assert!(case_of(&cases, "total", 0).get("args_after").is_none());
}

#[test]
fn ruby_a_no_op_port_of_a_mutator_and_a_printer_fails_diff() {
    if !common::have_ruby_3() {
        return;
    }
    let p = project("rb-noop", "m.rb", RB_SOURCE, None, Lang::Ruby);
    record(&p, RB_INPUTS);
    rb_stand_in(&p, RB_NO_OP);
    let outcome = diff(&p);
    assert_eq!(
        failed_functions(&outcome),
        ["mark", "shout", "sort_in_place"],
        "{outcome:?}"
    );
    rb_stand_in(&p, RB_FAITHFUL);
    let outcome = diff(&p);
    assert_eq!(outcome.failed, 0, "{:?}", outcome.mismatches);
    assert_eq!(outcome.passed, 4);
}
