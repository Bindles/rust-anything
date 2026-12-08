//! The evidence of the obligation ledger: which recorded cases exercise which obligation.
//!
//! Every test builds a small repository in a temp folder from a copy of an `obligations-*` fixture,
//! writes the recorded cases by hand in the formats `app record`, `app record --http` and `record`
//! leave (so the rules are tested apart from the recorders), and reads the evidence. One test goes
//! through the real recorder.

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use rust_anything::app::{self, RecordOptions};
use rust_anything::obligations::evidence::{
    self, BINDINGS_FILE, EVIDENCE_FILE, EVIDENCE_SCHEMA, Entry, Evidence, Link,
};
use rust_anything::obligations::{self, Family, Ledger};
use rust_anything::walk::Canonical;
use serde_json::{Value, json};

const CLI: &str = env!("CARGO_BIN_EXE_rust-anything");

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let dest = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &dest);
        } else {
            std::fs::copy(entry.path(), &dest).unwrap();
        }
    }
}

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "rust-anything-evidence-it-{}-{tag}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A copy of the `obligations-<name>` fixture, in its own folder.
fn repo(name: &str, tag: &str) -> PathBuf {
    let root = scratch(tag);
    let dir = if name == "classes" {
        "classes".to_string()
    } else {
        format!("obligations-{name}")
    };
    copy_dir(&fixture(&dir), &root);
    root
}

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn quoted(s: &str) -> String {
    serde_json::to_string(s).unwrap()
}

/// A recorded CLI case, as `app record` writes it.
fn cli_case(root: &Path, name: &str, args: &[&str], env: &[&str], status: Option<&str>) {
    let list: Vec<String> = args.iter().map(|a| quoted(a)).collect();
    let mut text = format!("args = [{}]\n", list.join(", "));
    if let Some(status) = status {
        text += &format!("status = {}\n", quoted(status));
    }
    if !env.is_empty() {
        text += "[env.add]\n";
        for var in env {
            text += &format!("{var} = \"x\"\n");
        }
    }
    put(root, &format!("rust/app-cases/{name}.toml"), &text);
}

/// A recorded HTTP case, as `app record --http` writes it.
fn http_case(root: &Path, name: &str, method: &str, path: &str, status: u16) {
    let text = format!(
        "[request]\nmethod = {}\npath = {}\n\n[response]\nstatus = {status}\n",
        quoted(method),
        quoted(path)
    );
    put(root, &format!("rust/app-cases/http/{name}.toml"), &text);
}

fn app_config(root: &Path, http: Option<Value>) {
    let mut config = json!({
        "schema": "rust-anything/app-cases@1",
        "name": "t",
        "run": ["node", "server.js"],
    });
    if let Some(http) = http {
        config["http"] = http;
    }
    put(
        root,
        "rust/app-cases/rust-anything.json",
        &serde_json::to_string_pretty(&config).unwrap(),
    );
}

fn export_fn(name: &str, file: &str, line: u32) -> Value {
    json!({
        "name": name, "file": file, "line": line, "params": [], "returns": "number",
        "is_async": false,
    })
}

fn class(name: &str, file: &str, methods: &[&str]) -> Value {
    json!({
        "name": name, "file": file, "line": 1, "constructor": [],
        "methods": methods.iter().map(|m| export_fn(m, file, 1)).collect::<Vec<_>>(),
        "blocker": null,
    })
}

/// A bridged crate `rust/<name>` for the unit `unit`, with the lines of its `cases.jsonl`.
fn unit_crate(
    root: &Path,
    name: &str,
    unit: &str,
    exports: Vec<Value>,
    classes: Vec<Value>,
    js_only: Vec<Value>,
    cases: &[&str],
) {
    let manifest = json!({
        "schema": "rust-anything/bridge@1",
        "root": "../..",
        "unit": unit,
        "language": "ts",
        "kind": "napi",
        "crate_name": name,
        "exports": exports,
        "classes": classes,
        "js_only": js_only,
    });
    put(
        root,
        &format!("rust/{name}/rust-anything.json"),
        &serde_json::to_string_pretty(&manifest).unwrap(),
    );
    put(
        root,
        &format!("rust/{name}/cases.jsonl"),
        &format!("{}\n", cases.join("\n")),
    );
}

fn read(root: &Path) -> (Ledger, Evidence) {
    let ledger = obligations::ledger(root, None).unwrap();
    let ev = evidence::evidence(root, &ledger).unwrap();
    (ledger, ev)
}

fn entry<'a>(ev: &'a Evidence, id: &str) -> &'a Entry {
    ev.entries.iter().find(|e| e.id == id).unwrap_or_else(|| {
        panic!(
            "no entry {id}; entries: {:#?}",
            ev.entries.iter().map(|e| &e.id).collect::<Vec<_>>()
        )
    })
}

/// The id of the one obligation whose id holds `needle`.
fn id_with(ledger: &Ledger, needle: &str) -> String {
    let found: Vec<&str> = ledger
        .obligations
        .iter()
        .map(|o| o.id.as_str())
        .filter(|id| id.contains(needle))
        .collect();
    assert_eq!(found.len(), 1, "{needle}: {found:?}");
    found[0].to_string()
}

#[track_caller]
fn assert_matched(ev: &Evidence, id: &str, rule: &str, cases: &[&str]) {
    let e = entry(ev, id);
    assert_eq!(e.state, Link::Matched, "{id}: {e:#?}");
    assert_eq!(e.rule.as_deref(), Some(rule), "{id}: {e:#?}");
    assert_eq!(e.cases, cases, "{id}: {e:#?}");
    assert_eq!(e.case_count, cases.len(), "{id}: {e:#?}");
    assert!(e.note.is_none() && e.candidate.is_none(), "{id}: {e:#?}");
}

/// The entry has no case; its note says why and (unless it is a module-level raise) it carries a
/// candidate.
#[track_caller]
fn assert_uncovered<'a>(ev: &'a Evidence, id: &str) -> &'a Entry {
    let e = entry(ev, id);
    assert_eq!(e.state, Link::Uncovered, "{id}: {e:#?}");
    assert!(
        e.rule.is_none() && e.cases.is_empty() && e.case_count == 0,
        "{id}: {e:#?}"
    );
    assert!(
        e.note.as_deref().is_some_and(|n| !n.is_empty()),
        "{id}: {e:#?}"
    );
    e
}

#[track_caller]
fn assert_note(ev: &Evidence, id: &str, needle: &str) {
    let e = assert_uncovered(ev, id);
    let note = e.note.as_deref().unwrap();
    assert!(note.contains(needle), "{id}: `{needle}` not in `{note}`");
}

// ---------------------------------------------------------------------------------------------
// Unit crates: exports, classes, methods, error paths.

const PARSE: &str = "src/parse.ts";

fn parse_crate(root: &Path, cases: &[&str]) {
    unit_crate(
        root,
        "parse-port",
        PARSE,
        vec![
            export_fn("parse", PARSE, 1),
            export_fn("double", PARSE, 12),
            export_fn("check", PARSE, 16),
        ],
        vec![class("Counter", PARSE, &["step"])],
        vec![],
        cases,
    );
}

#[test]
fn a_function_export_is_linked_to_the_cases_that_call_it() {
    let root = repo("errors", "unit-fn");
    parse_crate(
        &root,
        &[
            r#"{"fn":"parse","args":["7"],"ok":7}"#,
            r#"{"fn":"parse","args":[""],"error":"empty input"}"#,
            r#"{"fn":"check","args":[-1,1],"error":"bad"}"#,
            r#"{"fn":"other","args":[],"ok":1}"#,
        ],
    );
    let (_, ev) = read(&root);
    let unit = "rust/parse-port";
    assert_matched(
        &ev,
        "export:src/parse.ts#parse",
        "unit-fn",
        &[&format!("unit:{unit}:1"), &format!("unit:{unit}:2")],
    );
    assert_matched(
        &ev,
        "export:src/parse.ts#check",
        "unit-fn",
        &[&format!("unit:{unit}:3")],
    );
    // Bridged, but no case calls it: the note says so and names the crate.
    assert_note(
        &ev,
        "export:src/parse.ts#double",
        "no recorded case calls `double`",
    );
    assert_note(&ev, "export:src/parse.ts#double", "rust/parse-port");
    assert!(
        entry(&ev, "export:src/parse.ts#double")
            .candidate
            .as_deref()
            .is_some_and(|c| c.contains("\"fn\":\"double\""))
    );
    assert_eq!(ev.sources.units.len(), 1);
    assert_eq!(ev.sources.units[0].folder, unit);
    assert_eq!(ev.sources.units[0].unit, PARSE);
    assert_eq!(ev.sources.units[0].cases, 4);
}

#[test]
fn a_line_of_cases_jsonl_counts_blank_lines_in_its_reference() {
    let root = repo("errors", "unit-lines");
    parse_crate(&root, &["", r#"{"fn":"double","args":[2],"ok":4}"#]);
    let (_, ev) = read(&root);
    assert_matched(
        &ev,
        "export:src/parse.ts#double",
        "unit-fn",
        &["unit:rust/parse-port:2"],
    );
}

#[test]
fn classes_and_methods_are_linked_only_when_the_results_line_up() {
    let root = repo("classes", "unit-class");
    let file = "src/stats.ts";
    unit_crate(
        &root,
        "stats-port",
        file,
        vec![],
        vec![
            class("TextStats", file, &["add", "stats", "longestWord", "reset"]),
            class("LruCache", file, &["get", "set", "keys"]),
            class("Blocked", file, &[]),
        ],
        vec![],
        &[
            r#"{"class":"TextStats","ctor":["\n"],"calls":[{"method":"add","args":["a b"]},{"method":"stats","args":[]}],"results":[{"ok":null},{"ok":2},{"ok":{"words":2,"lines":1}}]}"#,
            r#"{"class":"LruCache","ctor":[0],"calls":[{"method":"get","args":["a"]}],"results":[{"error":"capacity must be at least 1"}]}"#,
            r#"{"class":"Blocked","ctor":[],"calls":[],"results":[{"ok":null}]}"#,
        ],
    );
    let (_, ev) = read(&root);
    let c = "unit:rust/stats-port";
    assert_matched(
        &ev,
        "export:src/stats.ts#TextStats.add",
        "unit-method",
        &[&format!("{c}:1")],
    );
    assert_matched(
        &ev,
        "export:src/stats.ts#TextStats.stats",
        "unit-method",
        &[&format!("{c}:1")],
    );
    assert_note(
        &ev,
        "export:src/stats.ts#TextStats.reset",
        "no recorded case calls",
    );
    assert_matched(
        &ev,
        "export:src/stats.ts#Blocked",
        "unit-class",
        &[&format!("{c}:3")],
    );
    // The constructor failed, so which result goes with which call is unknown: not linked.
    assert_note(&ev, "export:src/stats.ts#LruCache.get", "do not line up");
    // A constructor is never linked on its own.
    assert_note(
        &ev,
        "export:src/stats.ts#TextStats.constructor",
        "constructor is not linked automatically",
    );
    // The error path of a constructor is not a method the bridge lists.
    let ctor_error = ev
        .entries
        .iter()
        .find(|e| e.family == Family::ErrorPath)
        .unwrap();
    assert_eq!(ctor_error.state, Link::Uncovered, "{ctor_error:#?}");
}

#[test]
fn a_class_with_no_case_that_constructs_it_stays_uncovered() {
    let root = repo("classes", "unit-class-none");
    let file = "src/stats.ts";
    unit_crate(
        &root,
        "stats-port",
        file,
        vec![],
        vec![class("Blocked", file, &[])],
        vec![],
        &[r#"{"class":"TextStats","ctor":[],"calls":[],"results":[{"ok":null}]}"#],
    );
    let (_, ev) = read(&root);
    assert_note(
        &ev,
        "export:src/stats.ts#Blocked",
        "no recorded case constructs",
    );
    // TextStats is not in this crate at all.
    assert_note(
        &ev,
        "export:src/stats.ts#TextStats.add",
        "not an export of any bridged unit",
    );
}

#[test]
fn a_method_error_is_linked_by_its_message_and_its_own_call() {
    let root = repo("errors", "unit-method-error");
    parse_crate(
        &root,
        &[
            r#"{"class":"Counter","ctor":[],"calls":[{"method":"step","args":[-1]},{"method":"step","args":[2]}],"results":[{"ok":null},{"error":"negative step"},{"ok":2}]}"#,
        ],
    );
    let (ledger, ev) = read(&root);
    assert_matched(
        &ev,
        "export:src/parse.ts#Counter.step",
        "unit-method",
        &["unit:rust/parse-port:1"],
    );
    let id = id_with(&ledger, "negative step");
    assert_matched(&ev, &id, "error-message", &["unit:rust/parse-port:1"]);
}

#[test]
fn an_error_path_is_linked_only_by_a_failure_that_carries_its_message() {
    let root = repo("errors", "unit-error");
    parse_crate(
        &root,
        &[
            r#"{"fn":"parse","args":[""],"error":"empty input"}"#,
            r#"{"fn":"parse","args":["7"],"ok":7}"#,
        ],
    );
    let (ledger, ev) = read(&root);
    let empty = id_with(&ledger, "empty input");
    assert_matched(&ev, &empty, "error-message", &["unit:rust/parse-port:1"]);
    // The other path of `parse` was never seen: a success does not exercise it.
    let range = id_with(&ledger, "not a number");
    assert_note(
        &ev,
        &range,
        "no recorded failure of `parse` has exactly this message",
    );
    assert!(entry(&ev, &range).candidate.is_some());
}

#[test]
fn the_type_of_a_recorded_failure_must_be_the_one_the_statement_throws() {
    // `parse` throws `RangeError('not a number')`: a `TypeError` with the same text is another path.
    let root = repo("errors", "unit-error-type");
    parse_crate(
        &root,
        &[r#"{"fn":"parse","args":["x"],"error":{"name":"TypeError","message":"not a number"}}"#],
    );
    let (ledger, ev) = read(&root);
    let range = id_with(&ledger, "not a number");
    assert_note(&ev, &range, "and this type (`RangeError`)");

    let root = repo("errors", "unit-error-type-ok");
    parse_crate(
        &root,
        &[r#"{"fn":"parse","args":["x"],"error":{"name":"RangeError","message":"not a number"}}"#],
    );
    let (ledger, ev) = read(&root);
    let range = id_with(&ledger, "not a number");
    assert_matched(&ev, &range, "error-message", &["unit:rust/parse-port:1"]);
}

#[test]
fn a_longer_message_that_only_contains_the_literal_does_not_link_the_path() {
    // `empty input` is a prefix of `empty input line after trim`: the text is compared whole.
    let root = repo("errors", "unit-error-whole");
    parse_crate(
        &root,
        &[r#"{"fn":"parse","args":[""],"error":"empty input line after trim"}"#],
    );
    let (ledger, ev) = read(&root);
    let empty = id_with(&ledger, "empty input");
    assert_note(&ev, &empty, "no recorded failure of `parse` has exactly");
}

#[test]
fn two_error_paths_with_the_same_message_are_never_told_apart() {
    let root = repo("errors", "unit-error-twins");
    parse_crate(&root, &[r#"{"fn":"check","args":[-1,1],"error":"bad"}"#]);
    let (ledger, ev) = read(&root);
    let first = ledger
        .obligations
        .iter()
        .map(|o| o.id.clone())
        .find(|id| id.ends_with("check:throw new Error('bad')"))
        .unwrap();
    let second = format!("{first}~2");
    for id in [first.as_str(), second.as_str()] {
        assert_note(&ev, id, "same message as another error path of `check`");
    }
    // The export itself is linked: the function was called.
    assert_eq!(entry(&ev, "export:src/parse.ts#check").state, Link::Matched);
}

#[test]
fn of_two_error_paths_the_one_with_a_literal_is_linked_and_the_other_is_not_read() {
    let root = repo("errors", "unit-error-pick");
    put(
        &root,
        "src/pick.ts",
        "const lastError = new Error('boom')\n\
         export function pick(n: number): number {\n\
         \x20 if (n < 0) {\n\
         \x20   throw new Error('negative pick')\n\
         \x20 }\n\
         \x20 if (n > 9) {\n\
         \x20   throw lastError\n\
         \x20 }\n\
         \x20 return n\n\
         }\n",
    );
    unit_crate(
        &root,
        "pick-port",
        "src/pick.ts",
        vec![export_fn("pick", "src/pick.ts", 2)],
        vec![],
        vec![],
        &[r#"{"fn":"pick","args":[-1],"error":"negative pick"}"#],
    );
    let (ledger, ev) = read(&root);
    let with_literal = id_with(&ledger, "negative pick");
    let without = id_with(&ledger, "throw lastError");
    assert_matched(
        &ev,
        &with_literal,
        "error-message",
        &["unit:rust/pick-port:1"],
    );
    let note = assert_uncovered(&ev, &without).note.clone().unwrap();
    assert!(note.contains("bind a case"), "{note}");
}

#[test]
fn a_lone_error_path_without_a_literal_is_never_linked_by_a_failure_of_its_owner() {
    let root = repo("errors", "unit-error-any");
    put(
        &root,
        "src/lone.ts",
        "export function lone(n: number): number {\n\
         \x20 if (n < 0) {\n\
         \x20   throw makeError(n)\n\
         \x20 }\n\
         \x20 return n\n\
         }\n",
    );
    unit_crate(
        &root,
        "lone-port",
        "src/lone.ts",
        vec![export_fn("lone", "src/lone.ts", 1)],
        vec![],
        vec![],
        &[
            r#"{"fn":"lone","args":[1],"ok":1}"#,
            r#"{"fn":"lone","args":[-1],"error":"whatever it says"}"#,
        ],
    );
    let (ledger, ev) = read(&root);
    let id = id_with(&ledger, "throw makeError");
    // Any failure of the owner could come from another line: nothing is linked.
    let note = assert_uncovered(&ev, &id).note.clone().unwrap();
    assert!(note.contains("bind a case"), "{note}");
}

/// A function `load` whose only raise reads its message from elsewhere, with a case that fails.
#[test]
fn a_statement_whose_message_is_not_a_plain_literal_is_not_linked() {
    let root = repo("errors", "unit-error-unreadable");
    put(
        &root,
        "src/load.ts",
        "export function load(text: string, n: number): number {\n\
         \x20 if (n < 0) {\n\
         \x20   throw new Error(`bad ${n}`)\n\
         \x20 }\n\
         \x20 if (n > 9) {\n\
         \x20   throw new Error('too' + 'big')\n\
         \x20 }\n\
         \x20 return JSON.parse(text)\n\
         }\n",
    );
    unit_crate(
        &root,
        "load-port",
        "src/load.ts",
        vec![export_fn("load", "src/load.ts", 1)],
        vec![],
        vec![],
        &[
            r#"{"fn":"load","args":["1",-1],"error":"bad -1"}"#,
            r#"{"fn":"load","args":["1",10],"error":"toobig"}"#,
        ],
    );
    let (ledger, ev) = read(&root);
    let mut checked = 0;
    for o in ledger
        .obligations
        .iter()
        .filter(|o| o.family == Family::ErrorPath)
    {
        let note = assert_uncovered(&ev, &o.id).note.clone().unwrap();
        assert!(note.contains("bind a case"), "{}: {note}", o.id);
        checked += 1;
    }
    assert!(checked >= 1, "no error path read in the ledger");
}

/// The source writes `'a\nb'` (a line feed once evaluated); the case records the four characters
/// `a`, `\`, `n`, `b`. Read as is, the text of the source would equal the case's message and the
/// error would be linked by mistake: a literal with an escape is not read.
#[test]
fn a_message_literal_with_an_escape_is_not_linked_even_if_its_text_equals_the_recorded_one() {
    let root = repo("errors", "unit-error-escape");
    put(
        &root,
        "src/esc.ts",
        "export function esc(n: number): number {\n\
         \x20 if (n < 0) {\n\
         \x20   throw new Error('a\\nb')\n\
         \x20 }\n\
         \x20 return n\n\
         }\n",
    );
    unit_crate(
        &root,
        "esc-port",
        "src/esc.ts",
        vec![export_fn("esc", "src/esc.ts", 1)],
        vec![],
        vec![],
        &[r#"{"fn":"esc","args":[-1],"error":"a\\nb"}"#],
    );
    let (ledger, ev) = read(&root);
    let id = id_with(&ledger, "src/esc.ts#esc:throw");
    let note = assert_uncovered(&ev, &id).note.clone().unwrap();
    assert!(note.contains("a string with an escape"), "{note}");
    assert!(note.contains("bind a case"), "{note}");
}

#[test]
fn an_export_the_bridge_keeps_in_the_original_is_never_linked() {
    let root = repo("errors", "unit-js-only");
    unit_crate(
        &root,
        "parse-port",
        PARSE,
        vec![export_fn("parse", PARSE, 1)],
        vec![],
        vec![json!({
            "name": "double", "file": PARSE, "line": 12, "reason": "takes or returns a function",
        })],
        &[
            r#"{"fn":"double","args":[2],"ok":4}"#,
            r#"{"fn":"parse","args":["1"],"ok":1}"#,
        ],
    );
    let (_, ev) = read(&root);
    assert_note(
        &ev,
        "export:src/parse.ts#double",
        "kept in the original, not bridged",
    );
    assert_note(
        &ev,
        "export:src/parse.ts#double",
        "takes or returns a function",
    );
    assert_eq!(entry(&ev, "export:src/parse.ts#parse").state, Link::Matched);
}

#[test]
fn a_name_defined_in_two_files_is_linked_in_the_file_the_unit_covers() {
    let root = repo("errors", "unit-two-files");
    for file in ["a", "b"] {
        put(
            &root,
            &format!("src/{file}.ts"),
            "export function run(n: number): number {\n  return n\n}\n",
        );
    }
    unit_crate(
        &root,
        "a-port",
        "src/a.ts",
        vec![export_fn("run", "src/a.ts", 1)],
        vec![],
        vec![],
        &[r#"{"fn":"run","args":[1],"ok":1}"#],
    );
    let (_, ev) = read(&root);
    assert_matched(
        &ev,
        "export:src/a.ts#run",
        "unit-fn",
        &["unit:rust/a-port:1"],
    );
    assert_note(
        &ev,
        "export:src/b.ts#run",
        "not an export of any bridged unit",
    );
}

#[test]
fn a_unit_that_is_a_folder_links_only_the_export_of_the_file_the_bridge_lists() {
    let root = repo("errors", "unit-folder");
    for file in ["a", "b"] {
        put(
            &root,
            &format!("src/{file}.ts"),
            "export function run(n: number): number {\n  return n\n}\n",
        );
    }
    // The unit is the folder `src`, so both files are covered, but only `a.ts` is bridged.
    unit_crate(
        &root,
        "src-port",
        "src",
        vec![export_fn("run", "src/a.ts", 1)],
        vec![],
        vec![],
        &[r#"{"fn":"run","args":[1],"ok":1}"#],
    );
    let (_, ev) = read(&root);
    assert_matched(
        &ev,
        "export:src/a.ts#run",
        "unit-fn",
        &["unit:rust/src-port:1"],
    );
    let b = assert_uncovered(&ev, "export:src/b.ts#run");
    assert!(b.cases.is_empty());
}

/// Same folder, another guard: what `b.ts` keeps in JavaScript says nothing about the `run` of
/// `a.ts`.
#[test]
fn what_one_file_of_a_folder_unit_keeps_in_the_original_does_not_reach_the_same_name_of_another() {
    let root = repo("errors", "unit-folder-kept");
    for file in ["a", "b"] {
        put(
            &root,
            &format!("src/{file}.ts"),
            "export function run(n: number): number {\n  return n\n}\n",
        );
    }
    unit_crate(
        &root,
        "src-port",
        "src",
        vec![export_fn("run", "src/a.ts", 1)],
        vec![],
        vec![json!({
            "name": "run", "file": "src/b.ts", "line": 1, "reason": "takes or returns a function",
        })],
        &[r#"{"fn":"run","args":[1],"ok":1}"#],
    );
    let (_, ev) = read(&root);
    assert_matched(
        &ev,
        "export:src/a.ts#run",
        "unit-fn",
        &["unit:rust/src-port:1"],
    );
    assert_note(&ev, "export:src/b.ts#run", "kept in the original");
}

#[test]
fn a_manifest_of_another_schema_or_another_repository_is_not_read() {
    let root = repo("errors", "unit-foreign");
    parse_crate(&root, &[r#"{"fn":"double","args":[2],"ok":4}"#]);
    // A second crate whose manifest points at a different repository.
    unit_crate(
        &root,
        "elsewhere",
        PARSE,
        vec![export_fn("parse", PARSE, 1)],
        vec![],
        vec![],
        &[r#"{"fn":"parse","args":["1"],"ok":1}"#],
    );
    let path = root.join("rust/elsewhere/rust-anything.json");
    let text = std::fs::read_to_string(&path)
        .unwrap()
        .replace("\"../..\"", "\"../../..\"");
    std::fs::write(&path, text).unwrap();
    // A third one with a schema that is not a bridge's.
    put(
        &root,
        "rust/other/rust-anything.json",
        r#"{"schema":"rust-anything/app@1"}"#,
    );
    let (_, ev) = read(&root);
    assert_eq!(ev.sources.units.len(), 1, "{:#?}", ev.sources);
    assert_eq!(ev.sources.units[0].folder, "rust/parse-port");
    assert_note(&ev, "export:src/parse.ts#parse", "no recorded case calls");
}

#[test]
fn a_manifest_of_another_bridge_schema_is_not_read_even_if_it_otherwise_reads() {
    let root = repo("errors", "unit-future");
    unit_crate(
        &root,
        "future-port",
        PARSE,
        vec![export_fn("double", PARSE, 12)],
        vec![],
        vec![],
        &[r#"{"fn":"double","args":[2],"ok":4}"#],
    );
    let path = root.join("rust/future-port/rust-anything.json");
    let text = std::fs::read_to_string(&path)
        .unwrap()
        .replace("rust-anything/bridge@1", "rust-anything/bridge@2");
    assert!(text.contains("bridge@2"));
    std::fs::write(&path, text).unwrap();
    let (_, ev) = read(&root);
    assert!(ev.sources.units.is_empty(), "{:#?}", ev.sources);
    assert_note(
        &ev,
        "export:src/parse.ts#double",
        "no unit crate under rust/ lists it",
    );
}

#[test]
fn a_manifest_file_name_written_with_backslashes_still_names_the_file() {
    let root = repo("errors", "unit-backslash");
    unit_crate(
        &root,
        "win-port",
        PARSE,
        vec![
            export_fn("parse", "src\\parse.ts", 1),
            export_fn("double", "src\\parse.ts", 12),
        ],
        vec![],
        vec![],
        &[r#"{"fn":"double","args":[2],"ok":4}"#],
    );
    let (_, ev) = read(&root);
    assert_matched(
        &ev,
        "export:src/parse.ts#double",
        "unit-fn",
        &["unit:rust/win-port:1"],
    );
}

#[test]
fn a_failure_of_another_method_does_not_link_this_methods_error_path() {
    let root = repo("errors", "unit-other-method");
    put(
        &root,
        "src/two.ts",
        "export class Two {\n\
         \x20 a(n: number): number {\n\
         \x20   if (n < 0) throw new Error('boom')\n\
         \x20   return n\n\
         \x20 }\n\
         \x20 b(n: number): number {\n\
         \x20   if (n < 0) throw new Error('other')\n\
         \x20   return n\n\
         \x20 }\n\
         }\n",
    );
    unit_crate(
        &root,
        "two-port",
        "src/two.ts",
        vec![],
        vec![class("Two", "src/two.ts", &["a", "b"])],
        vec![],
        // The constructor passes, `b` fails with the text of `a`'s statement.
        &[
            r#"{"class":"Two","ctor":[],"calls":[{"method":"b","args":[-1]}],"results":[{"ok":null},{"error":"boom"}]}"#,
        ],
    );
    let (ledger, ev) = read(&root);
    let a = id_with(&ledger, "Two.a:");
    assert_note(&ev, &a, "no recorded case of `Two.a` fails");
}

#[test]
fn a_function_case_without_a_result_is_not_a_call() {
    let root = repo("errors", "unit-no-result");
    parse_crate(
        &root,
        &[r#"{"fn":"parse","args":[""],"note":"empty input"}"#],
    );
    let (ledger, ev) = read(&root);
    let empty = id_with(&ledger, "empty input");
    assert_note(&ev, &empty, "no recorded case of `parse` fails");
    assert_note(
        &ev,
        "export:src/parse.ts#parse",
        "no recorded case calls `parse`",
    );
}

#[test]
fn a_class_case_without_results_does_not_construct_the_class() {
    let root = repo("classes", "unit-class-no-results-ctor");
    let file = "src/stats.ts";
    unit_crate(
        &root,
        "stats-port",
        file,
        vec![],
        vec![class("Blocked", file, &[])],
        vec![],
        &[r#"{"class":"Blocked","ctor":[],"calls":[]}"#],
    );
    let (_, ev) = read(&root);
    assert_note(
        &ev,
        "export:src/stats.ts#Blocked",
        "no recorded case constructs",
    );
}

#[test]
fn a_class_case_without_results_is_not_a_call() {
    let root = repo("errors", "unit-class-no-results");
    parse_crate(
        &root,
        &[r#"{"class":"Counter","ctor":[],"calls":[{"method":"step","args":[-1]}]}"#],
    );
    let (ledger, ev) = read(&root);
    assert_note(
        &ev,
        "export:src/parse.ts#Counter.step",
        "no recorded case calls",
    );
    let negative = id_with(&ledger, "negative step");
    assert_note(&ev, &negative, "no recorded case of `Counter.step` fails");
}

// ---------------------------------------------------------------------------------------------
// CLI cases: commands, flags, environment variables.

#[test]
fn commands_flags_and_variables_are_linked_to_the_cases_that_pass_them() {
    let root = repo("ts-cli", "cli-basic");
    cli_case(&root, "serve-dot", &["serve", "."], &[], None);
    cli_case(
        &root,
        "serve-port",
        &["serve", "--port", "9", "."],
        &[],
        None,
    );
    cli_case(&root, "alias-host", &["s", "-H", "h", "."], &[], None);
    cli_case(&root, "build-out", &["build", "--out=dist"], &[], None);
    cli_case(&root, "verbose", &["build", "-v"], &[], None);
    cli_case(&root, "with-env", &["build"], &["TOOL_HOST"], None);
    let (_, ev) = read(&root);
    let f = "src/cli.ts";

    assert_matched(
        &ev,
        &format!("command:{f}#serve"),
        "cli-command",
        &["cli:alias-host", "cli:serve-dot", "cli:serve-port"],
    );
    assert_matched(
        &ev,
        &format!("command:{f}#build"),
        "cli-command",
        // `build -v` runs `build` with the global `--verbose` after the command.
        &["cli:build-out", "cli:verbose", "cli:with-env"],
    );
    assert_matched(
        &ev,
        &format!("flag:{f}#serve/--port"),
        "cli-flag",
        &["cli:serve-port"],
    );
    // `-H` is the short spelling of `--host`, and `s` an alias of `serve`.
    assert_matched(
        &ev,
        &format!("flag:{f}#serve/--host"),
        "cli-flag",
        &["cli:alias-host"],
    );
    // `--out=dist` names the flag.
    assert_matched(
        &ev,
        &format!("flag:{f}#build/--out"),
        "cli-flag",
        &["cli:build-out"],
    );
    // A global flag, passed before the command.
    assert_matched(
        &ev,
        &format!("flag:{f}#--verbose"),
        "cli-flag",
        &["cli:verbose"],
    );
    assert_note(
        &ev,
        &format!("flag:{f}#build/--watch"),
        "no recorded case passes `--watch` of `build`",
    );
    assert_note(
        &ev,
        &format!("flag:{f}#--no-color"),
        "no recorded case passes",
    );
    // A positional argument is never linked automatically.
    assert_note(&ev, &format!("flag:{f}#serve/<dir>"), "positional");
    // The variable is linked by the case that adds it to the environment.
    assert_matched(&ev, "env:TOOL_HOST", "cli-env", &["cli:with-env"]);
    assert_note(&ev, "env:NODE_ENV", "no recorded CLI case sets `NODE_ENV`");
    assert_eq!(
        entry(&ev, "env:NODE_ENV").candidate.as_deref(),
        Some(r#"{"args":[],"env":{"NODE_ENV":"<value>"}}"#)
    );
    assert_eq!(ev.sources.cli_cases, 6);
    assert_eq!(ev.sources.http_cases, 0);
}

#[test]
fn a_case_that_starts_with_an_option_designates_no_command() {
    let root = repo("ts-cli", "cli-option-first");
    cli_case(&root, "verbose", &["-v", "build"], &[], None);
    let (_, ev) = read(&root);
    let why = "cli:verbose is not read: it puts an option before the command";
    // Neither the command nor the global flag is linked, and both notes name the case.
    assert_uncovered(&ev, "command:src/cli.ts#build");
    assert_uncovered(&ev, "flag:src/cli.ts#--verbose");
    assert_note(&ev, "command:src/cli.ts#build", why);
    assert_note(&ev, "flag:src/cli.ts#--verbose", why);
}

#[test]
fn a_lone_option_or_an_option_with_a_value_before_the_command_links_nothing() {
    // `["-v"]` alone: a program with commands prints help or fails; nothing is linked.
    let root = repo("ts-cli", "cli-lone-option");
    let path = root.join("src/cli.ts");
    let text = std::fs::read_to_string(&path).unwrap().replace(
        ".option(\"--no-color\", \"disable colours\");",
        ".option(\"--no-color\", \"disable colours\")\n  .option(\"-c, --config <file>\", \"config\");",
    );
    assert!(text.contains("--config"));
    std::fs::write(&path, text).unwrap();
    cli_case(&root, "lone", &["-v"], &["PORT"], None);
    // `["--config", "serve"]`: `serve` is the value of `--config`, no command runs.
    cli_case(&root, "cfg", &["--config", "serve"], &[], None);
    let (_, ev) = read(&root);
    let lone = "cli:lone is not read: it puts an option before the command";
    assert_uncovered(&ev, "flag:src/cli.ts#--verbose");
    assert_note(&ev, "flag:src/cli.ts#--verbose", lone);
    assert_uncovered(&ev, "env:PORT");
    assert_note(&ev, "env:PORT", lone);
    assert_uncovered(&ev, "flag:src/cli.ts#--config");
    assert_uncovered(&ev, "command:src/cli.ts#serve");
    assert_note(
        &ev,
        "command:src/cli.ts#serve",
        "cli:cfg is not read: it puts an option before the command",
    );
}

#[test]
fn a_global_flag_after_the_command_is_still_read() {
    let root = repo("ts-cli", "cli-global-after");
    cli_case(&root, "after", &["build", "-v"], &[], None);
    let (_, ev) = read(&root);
    assert_matched(
        &ev,
        "command:src/cli.ts#build",
        "cli-command",
        &["cli:after"],
    );
    assert_matched(&ev, "flag:src/cli.ts#--verbose", "cli-flag", &["cli:after"]);
}

#[test]
fn a_flag_of_another_command_does_not_cover_this_one() {
    let root = repo("ts-cli", "cli-scope");
    cli_case(&root, "wrong-command", &["build", "--port", "1"], &[], None);
    let (_, ev) = read(&root);
    assert_note(
        &ev,
        "flag:src/cli.ts#serve/--port",
        "no recorded case passes `--port` of `serve`",
    );
}

#[test]
fn nothing_after_the_separator_counts_as_a_flag_or_a_command() {
    let root = repo("ts-cli", "cli-separator");
    cli_case(&root, "after", &["build", "--", "--watch"], &[], None);
    cli_case(&root, "before", &["--", "serve"], &[], None);
    let (_, ev) = read(&root);
    assert_note(
        &ev,
        "flag:src/cli.ts#build/--watch",
        "no recorded case passes",
    );
    assert_note(
        &ev,
        "command:src/cli.ts#serve",
        "no recorded case runs `serve`",
    );
    assert_eq!(entry(&ev, "command:src/cli.ts#build").state, Link::Matched);
}

#[test]
fn a_help_or_version_case_exercises_nothing() {
    let root = repo("ts-cli", "cli-help");
    cli_case(&root, "help", &["serve", "--help"], &[], None);
    cli_case(&root, "version", &["--version"], &["PORT"], None);
    let (_, ev) = read(&root);
    assert_note(
        &ev,
        "command:src/cli.ts#serve",
        "cli:help is not read: `--help` is a help or version spelling",
    );
    assert_note(
        &ev,
        "env:PORT",
        "cli:version is not read: `--version` is a help or version spelling",
    );
}

#[test]
fn a_skipped_case_exercises_nothing() {
    let root = repo("ts-cli", "cli-skipped");
    cli_case(&root, "skipped", &["serve", "."], &[], Some("skipped"));
    let (_, ev) = read(&root);
    assert_note(
        &ev,
        "command:src/cli.ts#serve",
        "no recorded case runs `serve`",
    );
}

#[test]
fn a_flag_that_takes_a_value_before_the_command_hides_the_command() {
    let root = repo("ts-cli", "cli-valued");
    let path = root.join("src/cli.ts");
    let text = std::fs::read_to_string(&path).unwrap().replace(
        ".option(\"--no-color\", \"disable colours\");",
        ".option(\"--no-color\", \"disable colours\")\n  .option(\"-c, --config <file>\", \"config\");",
    );
    assert!(text.contains("--config"));
    std::fs::write(&path, text).unwrap();
    // `serve` here is the value of `--config` and the command is `build`, but the rule cannot know
    // whether `--config` takes a value: nothing is read as a command.
    cli_case(
        &root,
        "config-first",
        &["--config", "serve", "build"],
        &[],
        None,
    );
    cli_case(&root, "short-glued", &["-vc", "serve", "build"], &[], None);
    let (_, ev) = read(&root);
    assert!(
        ev.entries
            .iter()
            .any(|e| e.id == "flag:src/cli.ts#--config"),
        "{:#?}",
        ev.entries.iter().map(|e| &e.id).collect::<Vec<_>>()
    );
    // Both cases put an option before the command: neither is read, so `--config` is not either.
    assert_uncovered(&ev, "flag:src/cli.ts#--config");
    for id in ["command:src/cli.ts#build", "command:src/cli.ts#serve"] {
        let e = assert_uncovered(&ev, id);
        let note = e.note.as_deref().unwrap();
        assert!(
            note.contains("is not read: it puts an option before the command"),
            "{id}: {note}"
        );
    }
}

#[test]
fn a_nested_command_is_not_covered_by_a_case_of_its_subcommand() {
    let root = repo("py-click", "cli-nested");
    cli_case(
        &root,
        "migrate",
        &["db", "migrate", "--steps", "3"],
        &[],
        None,
    );
    let (_, ev) = read(&root);
    let f = "shop/cli.py";
    assert_matched(
        &ev,
        &format!("command:{f}#db migrate"),
        "cli-command",
        &["cli:migrate"],
    );
    assert_matched(
        &ev,
        &format!("flag:{f}#db migrate/--steps"),
        "cli-flag",
        &["cli:migrate"],
    );
    assert_note(
        &ev,
        &format!("command:{f}#db"),
        "no recorded case runs `db`",
    );

    // The group itself, run on its own, is not read: it is given no subcommand.
    cli_case(&root, "group", &["db"], &[], None);
    let (_, ev) = read(&root);
    assert_note(
        &ev,
        &format!("command:{f}#db"),
        "cli:group is not read: `db` is given no subcommand",
    );
}
#[test]
fn a_click_flag_and_its_variable_are_linked_through_the_command() {
    let root = repo("py-click", "cli-click");
    cli_case(
        &root,
        "serve",
        &["serve-now", "-p", "1"],
        &["SHOP_PORT"],
        None,
    );
    cli_case(&root, "debug", &["serve-now", "--no-debug"], &[], None);
    let (_, ev) = read(&root);
    let f = "shop/cli.py";
    assert_matched(
        &ev,
        &format!("flag:{f}#serve-now/--port"),
        "cli-flag",
        &["cli:serve"],
    );
    assert_matched(&ev, "env:SHOP_PORT", "cli-env", &["cli:serve"]);
    // `--no-debug` is the other spelling of `--debug`.
    assert_matched(
        &ev,
        &format!("flag:{f}#--debug"),
        "cli-flag",
        &["cli:debug"],
    );
    assert_note(
        &ev,
        &format!("flag:{f}#import/--dry-run"),
        "no recorded case passes",
    );
}

#[test]
fn a_flag_right_after_an_option_may_be_the_value_of_that_option() {
    let root = repo("ts-cli", "cli-after-option");
    // `--host` may be the value of `-H`... here of `--port`: it is not read as passed.
    cli_case(
        &root,
        "after",
        &["serve", "d", "--port", "--host"],
        &[],
        None,
    );
    cli_case(&root, "out-first", &["build", "--out", "-w"], &[], None);
    let (_, ev) = read(&root);
    assert_matched(
        &ev,
        "flag:src/cli.ts#serve/--port",
        "cli-flag",
        &["cli:after"],
    );
    let host = assert_uncovered(&ev, "flag:src/cli.ts#serve/--host");
    assert!(
        host.note
            .as_deref()
            .unwrap()
            .contains("right after an option that may take it as a value (cli:after)"),
        "{host:#?}"
    );
    assert_matched(
        &ev,
        "flag:src/cli.ts#build/--out",
        "cli-flag",
        &["cli:out-first"],
    );
    assert_note(
        &ev,
        "flag:src/cli.ts#build/--watch",
        "right after an option that may take it as a value (cli:out-first)",
    );
    // After `--out=dist` (which has its value), the next option is free; `--watch=1` right after a
    // bare `--out` could still be its value.
    cli_case(&root, "equal", &["build", "--out=dist", "-w"], &[], None);
    cli_case(
        &root,
        "equal-after",
        &["build", "--out", "--watch=1"],
        &[],
        None,
    );
    let (_, ev) = read(&root);
    assert_matched(
        &ev,
        "flag:src/cli.ts#build/--watch",
        "cli-flag",
        &["cli:equal"],
    );
}

#[test]
fn a_help_flag_in_a_case_credits_no_command_and_no_other_flag() {
    let root = repo("ts-cli", "cli-help-flag");
    cli_case(
        &root,
        "help-watch",
        &["build", "-h", "--watch"],
        &["TOOL_HOST"],
        None,
    );
    let (_, ev) = read(&root);
    let why = "cli:help-watch is not read: `-h` is a help or version spelling";
    assert_note(&ev, "command:src/cli.ts#build", why);
    assert_note(&ev, "flag:src/cli.ts#build/--watch", why);
    assert_note(&ev, "env:TOOL_HOST", why);
}

#[test]
fn a_command_and_a_flag_declared_in_two_files_are_not_told_apart() {
    let root = repo("ts-cli", "cli-twins");
    let text = std::fs::read_to_string(root.join("src/cli.ts")).unwrap();
    put(&root, "src/other.ts", &text);
    cli_case(&root, "serve", &["serve", "--port", "9"], &[], None);
    let (ledger, ev) = read(&root);
    let count = |family: Family, name: &str| {
        ledger
            .obligations
            .iter()
            .filter(|o| o.family == family && o.name == name)
            .count()
    };
    assert_eq!(
        count(Family::Command, "serve"),
        2,
        "{:#?}",
        ledger.obligations
    );
    for file in ["src/cli.ts", "src/other.ts"] {
        // The same command twice: no case belongs to one of them rather than the other.
        assert_note(
            &ev,
            &format!("command:{file}#serve"),
            "could run it or another command of the same name",
        );
        // The same flag of the same command twice.
        assert_note(
            &ev,
            &format!("flag:{file}#serve/--port"),
            "2 obligations share this name",
        );
    }
}

#[test]
fn a_declared_version_flag_does_not_credit_the_other_flags_of_its_case() {
    let root = repo("py-cli", "cli-version-declared");
    let path = root.join("tool/cli.py");
    let text = std::fs::read_to_string(&path).unwrap().replace(
        "    sub = parser.add_subparsers",
        "    parser.add_argument(\"--version\", action=\"version\", version=\"1\")\n    sub = parser.add_subparsers",
    );
    assert!(text.contains("action=\"version\""));
    std::fs::write(&path, text).unwrap();
    cli_case(&root, "version", &["-v", "--version"], &[], None);
    let (_, ev) = read(&root);
    // The case is not read: `--verbose` is not credited, and the note says which case and why.
    assert_note(
        &ev,
        "flag:tool/cli.py#--verbose",
        "cli:version is not read: `--version` is a help or version spelling",
    );
    assert_note(
        &ev,
        "flag:tool/cli.py#--version",
        "help and version cases are not read",
    );
}

#[test]
fn a_declared_help_spelling_credits_nothing() {
    let root = repo("ts-cli", "cli-help-declared");
    let path = root.join("src/cli.ts");
    // Declare `-h` on the `build` command as an ordinary flag.
    let text = std::fs::read_to_string(&path).unwrap().replace(
        "build.option(\"-w, --watch\");",
        "build.option(\"-w, --watch\");\nbuild.option(\"-h, --hoist\");",
    );
    assert!(text.contains("--hoist"));
    std::fs::write(&path, text).unwrap();
    cli_case(&root, "hoist", &["build", "--watch=1", "-h"], &[], None);
    let (_, ev) = read(&root);
    // Declared or not, the program may have printed its help and stopped: nothing is credited.
    assert_note(
        &ev,
        "flag:src/cli.ts#build/--hoist",
        "help and version cases are not read: bind a case explicitly",
    );
    let why = "cli:hoist is not read: `-h` is a help or version spelling";
    assert_note(&ev, "flag:src/cli.ts#build/--watch", why);
    assert_note(&ev, "command:src/cli.ts#build", why);
}

// ---------------------------------------------------------------------------------------------
// A case is read only when the registry explains every token before `--`.

#[test]
fn a_cluster_or_a_prefix_that_is_not_a_declared_option_makes_the_case_unread_in_argparse() {
    let root = repo("py-cli", "cli-unread-argparse");
    // argparse runs these as help (`-fh`, `--hel`) or as `--verbose` and a prefix of `--version`.
    cli_case(&root, "c1", &["build", "src", "-fh"], &["PORT"], None);
    cli_case(
        &root,
        "c2",
        &["build", "src", "--fast", "--hel"],
        &["PORT"],
        None,
    );
    cli_case(&root, "c3", &["build", "-v", "--vers"], &[], None);
    let (_, ev) = read(&root);
    let build = "command:tool/cli.py#build";
    assert_note(
        &ev,
        build,
        "cli:c1 is not read: `-fh` is not a declared option",
    );
    assert_note(
        &ev,
        build,
        "cli:c2 is not read: `--hel` is not a declared option",
    );
    assert_note(
        &ev,
        "flag:tool/cli.py#build/--fast",
        "cli:c2 is not read: `--hel` is not a declared option",
    );
    assert_note(
        &ev,
        "flag:tool/cli.py#--verbose",
        "cli:c3 is not read: `--vers` is not a declared option",
    );
    assert_note(
        &ev,
        "env:PORT",
        "cli:c1 is not read: `-fh` is not a declared option",
    );
}

#[test]
fn a_cluster_that_is_not_a_declared_option_makes_the_case_unread_in_commander() {
    let root = repo("ts-cli", "cli-unread-commander");
    cli_case(&root, "wh", &["build", "-wh"], &[], None);
    cli_case(&root, "hv", &["serve", "d", "-hV"], &[], None);
    let (_, ev) = read(&root);
    assert_note(
        &ev,
        "command:src/cli.ts#build",
        "cli:wh is not read: `-wh` is not a declared option",
    );
    assert_note(
        &ev,
        "command:src/cli.ts#serve",
        "cli:hv is not read: `-hV` is not a declared option",
    );
}

#[test]
fn an_unknown_option_and_a_value_that_looks_like_an_option_make_the_case_unread() {
    let root = repo("ts-cli", "cli-unread-value");
    let path = root.join("src/cli.ts");
    let text = std::fs::read_to_string(&path).unwrap().replace(
        "build.option(\"--out <dir>\");",
        "build.option(\"--out <dir>\");\nbuild.option(\"--offset <n>\");",
    );
    assert!(text.contains("--offset"));
    std::fs::write(&path, text).unwrap();
    cli_case(&root, "nope", &["build", "--nope"], &[], None);
    cli_case(&root, "offset", &["build", "--offset", "-5"], &[], None);
    cli_case(&root, "host", &["serve", "d", "--host", "-h"], &[], None);
    let (_, ev) = read(&root);
    let build = "command:src/cli.ts#build";
    assert_note(
        &ev,
        build,
        "cli:nope is not read: `--nope` is not a declared option",
    );
    assert_note(
        &ev,
        build,
        "cli:offset is not read: `-5` is not a declared option",
    );
    assert_note(
        &ev,
        "flag:src/cli.ts#build/--offset",
        "cli:offset is not read: `-5` is not a declared option",
    );
    assert_note(
        &ev,
        "command:src/cli.ts#serve",
        "cli:host is not read: `-h` is a help or version spelling",
    );
    assert_note(
        &ev,
        "flag:src/cli.ts#serve/--host",
        "cli:host is not read: `-h` is a help or version spelling",
    );
}

#[test]
fn a_help_or_version_spelling_with_a_value_makes_the_case_unread_even_when_declared() {
    let root = repo("py-cli", "cli-version-value");
    let path = root.join("tool/cli.py");
    let text = std::fs::read_to_string(&path).unwrap().replace(
        "    sub = parser.add_subparsers",
        "    parser.add_argument(\"--version\", action=\"version\", version=\"1\")\n    sub = parser.add_subparsers",
    );
    std::fs::write(&path, text).unwrap();
    cli_case(&root, "c1", &["serve", "--version=x"], &["PORT"], None);
    let (_, ev) = read(&root);
    let why = "cli:c1 is not read: `--version=x` is a help or version spelling";
    assert_note(&ev, "command:tool/cli.py#serve", why);
    assert_note(&ev, "env:PORT", why);
}

#[test]
fn a_first_word_that_is_not_a_declared_command_makes_the_case_unread() {
    let root = repo("py-cli", "cli-unread-word");
    cli_case(&root, "h1", &["help", "serve"], &["PORT"], None);
    cli_case(&root, "h2", &["help", "--verbose"], &[], None);
    cli_case(&root, "none", &[], &["TOOL_HOME"], None);
    let (_, ev) = read(&root);
    assert_note(
        &ev,
        "env:PORT",
        "cli:h1 is not read: `help` is not a declared command or alias",
    );
    assert_note(
        &ev,
        "flag:tool/cli.py#--verbose",
        "cli:h2 is not read: `help` is not a declared command or alias",
    );
    assert_note(
        &ev,
        "env:TOOL_HOME",
        "cli:none is not read: it has no arguments before `--`",
    );
    assert_note(
        &ev,
        "command:tool/cli.py#serve",
        "no recorded case runs `serve`",
    );
}

#[test]
fn a_word_that_is_not_a_declared_subcommand_makes_the_case_unread() {
    let root = repo("py-click", "cli-unread-sub");
    cli_case(&root, "d", &["db", "help"], &["SHOP_PORT"], None);
    cli_case(&root, "ok", &["db", "migrate", "--steps", "2"], &[], None);
    let (ledger, ev) = read(&root);
    let db = ledger
        .obligations
        .iter()
        .find(|o| o.family == Family::Command && o.name == "db")
        .expect("the group `db` is a command");
    assert_note(
        &ev,
        &db.id,
        "cli:d is not read: `help` is not a declared subcommand of `db`",
    );
    assert_note(
        &ev,
        "env:SHOP_PORT",
        "cli:d is not read: `help` is not a declared subcommand of `db`",
    );
    // The declared subcommand is read.
    let migrate = ledger
        .obligations
        .iter()
        .find(|o| o.family == Family::Command && o.name == "db migrate")
        .expect("`db migrate` is a command");
    assert_matched(&ev, &migrate.id, "cli-command", &["cli:ok"]);
}

#[test]
fn without_a_declared_command_an_empty_case_still_links_its_variable() {
    let root = repo("ts-server", "cli-no-command");
    cli_case(&root, "c", &[], &["PORT"], None);
    let (ledger, ev) = read(&root);
    assert!(
        ledger
            .obligations
            .iter()
            .all(|o| o.family != Family::Command)
    );
    assert_matched(&ev, "env:PORT", "cli-env", &["cli:c"]);
}

#[test]
fn a_python_global_flag_is_not_linked_by_the_same_option_of_its_command() {
    let root = repo("py-click", "cli-click-shadow");
    let path = root.join("shop/cli.py");
    let text = std::fs::read_to_string(&path).unwrap().replace(
        "@click.option(\"--port\", \"-p\", default=8000, envvar=\"SHOP_PORT\")",
        "@click.option(\"--port\", \"-p\", default=8000, envvar=\"SHOP_PORT\")\n@click.option(\"--debug\", is_flag=True)",
    );
    assert!(text.contains("is_flag=True)\ndef serve_now"));
    std::fs::write(&path, text).unwrap();
    cli_case(&root, "debug", &["serve-now", "--debug"], &[], None);
    let (_, ev) = read(&root);
    assert_matched(
        &ev,
        "flag:shop/cli.py#serve-now/--debug",
        "cli-flag",
        &["cli:debug"],
    );
    assert_uncovered(&ev, "flag:shop/cli.py#--debug");
}

#[test]
fn a_case_whose_tokens_are_all_declared_is_still_linked() {
    let root = repo("py-cli", "cli-read-py");
    cli_case(
        &root,
        "serve",
        &["serve", "--port", "9", "--host=h", "-v"],
        &["PORT"],
        None,
    );
    let (_, ev) = read(&root);
    assert_matched(
        &ev,
        "flag:tool/cli.py#--verbose",
        "cli-flag",
        &["cli:serve"],
    );
    assert_matched(
        &ev,
        "flag:tool/cli.py#serve/--port",
        "cli-flag",
        &["cli:serve"],
    );
    assert_matched(
        &ev,
        "flag:tool/cli.py#serve/--host",
        "cli-flag",
        &["cli:serve"],
    );
    assert_matched(&ev, "env:PORT", "cli-env", &["cli:serve"]);

    let root = repo("ts-cli", "cli-read-ts");
    cli_case(
        &root,
        "build",
        &["build", "--watch", "--out", "dist"],
        &[],
        None,
    );
    cli_case(&root, "serve", &["serve", "d", "-p", "1"], &[], None);
    let (_, ev) = read(&root);
    assert_matched(
        &ev,
        "command:src/cli.ts#build",
        "cli-command",
        &["cli:build"],
    );
    assert_matched(
        &ev,
        "command:src/cli.ts#serve",
        "cli-command",
        &["cli:serve"],
    );
    assert_matched(
        &ev,
        "flag:src/cli.ts#build/--watch",
        "cli-flag",
        &["cli:build"],
    );
    assert_matched(
        &ev,
        "flag:src/cli.ts#serve/--port",
        "cli-flag",
        &["cli:serve"],
    );
}

#[test]
fn a_case_that_sets_the_variable_to_an_empty_value_does_not_link_it() {
    let root = repo("ts-cli", "cli-env-empty");
    put(
        &root,
        "rust/app-cases/empty.toml",
        "args = [\"build\"]\n[env.add]\nTOOL_HOST = \"\"\nPORT = \"  \"\n",
    );
    cli_case(&root, "set", &["build"], &["NODE_ENV"], None);
    let (_, ev) = read(&root);
    assert_note(&ev, "env:TOOL_HOST", "set to an empty value in cli:empty");
    assert_note(&ev, "env:PORT", "set to an empty value in cli:empty");
    assert_matched(&ev, "env:NODE_ENV", "cli-env", &["cli:set"]);
}

// ---------------------------------------------------------------------------------------------
// HTTP cases: routes and the port.

/// The `ts-server` fixture without its route built at run time: every route site is read.
fn ts_server_fully_read(tag: &str) -> PathBuf {
    let root = repo("ts-server", tag);
    let path = root.join("src/server.ts");
    let text = std::fs::read_to_string(&path)
        .unwrap()
        .replace("app.get(`${prefix}/status`, status);\n", "");
    assert!(!text.contains("${prefix}/status`, status"));
    std::fs::write(&path, text).unwrap();
    let ledger = obligations::ledger(&root, None).unwrap();
    assert!(
        ledger.unresolved.iter().all(|u| u.family != Family::Route),
        "{:#?}",
        ledger.unresolved
    );
    root
}

#[test]
fn a_route_is_linked_to_the_requests_only_it_can_answer() {
    let root = ts_server_fully_read("http-basic");
    http_case(&root, "health", "GET", "/health", 200);
    http_case(&root, "user", "GET", "/users/7?verbose=1", 200);
    http_case(&root, "create", "POST", "/users", 201);
    http_case(&root, "gone", "DELETE", "/users/7", 200);
    let (_, ev) = read(&root);
    let f = "src/server.ts";
    assert_matched(
        &ev,
        &format!("route:{f}#GET /health"),
        "http-route",
        &["http:health"],
    );
    assert_matched(
        &ev,
        &format!("route:{f}#GET /users/:id"),
        "http-route",
        &["http:user"],
    );
    assert_matched(
        &ev,
        &format!("route:{f}#POST /users"),
        "http-route",
        &["http:create"],
    );
    assert_matched(
        &ev,
        &format!("route:{f}#DELETE /users/:id"),
        "http-route",
        &["http:gone"],
    );
    assert_eq!(ev.sources.http_cases, 4);
    assert_eq!(ev.sources.cli_cases, 0);
}

#[test]
fn a_404_or_405_response_exercises_no_route() {
    let root = repo("ts-server", "http-404");
    http_case(&root, "missing", "GET", "/users/7", 404);
    http_case(&root, "wrong-method", "GET", "/users", 405);
    http_case(&root, "redirect", "GET", "/health", 302);
    http_case(&root, "boom", "GET", "/health", 500);
    let (_, ev) = read(&root);
    let id = "route:src/server.ts#GET /users/:id";
    assert_note(&ev, id, "with a 2xx response");
    assert_note(&ev, id, "not counted for their status: http:missing");
    assert_note(
        &ev,
        "route:src/server.ts#GET /health",
        "http:boom, http:redirect",
    );
    assert_note(
        &ev,
        "route:src/server.ts#POST /users",
        "no recorded request answered",
    );
}

#[test]
fn the_trailing_slash_the_case_and_the_method_are_strict() {
    let root = repo("ts-server", "http-strict");
    http_case(&root, "slash", "GET", "/health/", 200);
    http_case(&root, "upper", "GET", "/Health", 200);
    http_case(&root, "method", "POST", "/health", 200);
    let (_, ev) = read(&root);
    assert_note(
        &ev,
        "route:src/server.ts#GET /health",
        "no recorded request answered",
    );
}

#[test]
fn a_route_declared_under_a_mount_prefix_that_was_not_read_is_never_linked() {
    let root = repo("ts-mount", "http-mount");
    http_case(&root, "users", "GET", "/api/v1/users", 200);
    http_case(&root, "bare", "GET", "/users", 200);
    let (_, ev) = read(&root);
    assert_note(
        &ev,
        "route:src/users.js#GET /users",
        "mount prefix that was not read",
    );
}

#[test]
fn a_route_is_not_linked_when_another_route_can_answer_the_same_request() {
    let root = ts_server_fully_read("http-compete");
    let path = root.join("src/server.ts");
    let text = std::fs::read_to_string(&path).unwrap().replace(
        "app.post(\"/users\", createUser);",
        "app.post(\"/users\", createUser);\napp.get(\"/users/me\", getUser);",
    );
    assert!(text.contains("/users/me"));
    std::fs::write(&path, text).unwrap();
    http_case(&root, "me", "GET", "/users/me", 200);
    http_case(&root, "seven", "GET", "/users/7", 200);
    let (_, ev) = read(&root);
    let f = "src/server.ts";
    // `/users/me` fits both routes: which one answered depends on the order they were declared.
    assert_note(
        &ev,
        &format!("route:{f}#GET /users/me"),
        "also fit another route",
    );
    // `/users/7` fits only `/users/:id`.
    assert_matched(
        &ev,
        &format!("route:{f}#GET /users/:id"),
        "http-route",
        &["http:seven"],
    );
}

#[test]
fn a_route_that_reads_the_request_loosely_competes_with_an_exact_one() {
    let root = ts_server_fully_read("http-loose");
    let path = root.join("src/server.ts");
    let text = std::fs::read_to_string(&path).unwrap().replace(
        "app.post(\"/users\", createUser);",
        "app.post(\"/users\", createUser);\napp.get(\"/about\", getUser);\napp.get(\"/:slug\", getUser);",
    );
    assert!(text.contains("/:slug"));
    std::fs::write(&path, text).unwrap();
    // Exact for `/:slug` only (the case differs from `/about`), but a server that ignores the case
    // would send it to `/about`: the two routes compete.
    http_case(&root, "upper", "GET", "/About", 200);
    http_case(&root, "plain", "GET", "/about", 200);
    let (_, ev) = read(&root);
    let f = "src/server.ts";
    assert_note(
        &ev,
        &format!("route:{f}#GET /:slug"),
        "also fit another route",
    );
    assert_note(
        &ev,
        &format!("route:{f}#GET /about"),
        "also fit another route",
    );
}

#[test]
fn a_trailing_slash_of_the_request_is_ignored_to_find_competitors() {
    let root = ts_server_fully_read("http-slash");
    let path = root.join("src/server.ts");
    let text = std::fs::read_to_string(&path).unwrap().replace(
        "app.post(\"/users\", createUser);",
        "app.post(\"/users\", createUser);\napp.get(\"/users/:id?\", getUser);\napp.get(\"/users/\", getUser);",
    );
    assert!(text.contains("\"/users/\""));
    std::fs::write(&path, text).unwrap();
    // Exact for `/users/` only, but `/users/:id?` also answers `/users` once the final slash of the
    // request is dropped: two routes fit, so nothing is linked. Without that, the optional one is
    // the only competitor counted and `/users/` would be linked by its own count.
    http_case(&root, "slash", "GET", "/users/", 200);
    let (_, ev) = read(&root);
    let id = "route:src/server.ts#GET /users/";
    assert_note(&ev, id, "also fit another route");
}

#[test]
fn a_route_site_that_was_not_read_blocks_a_route_with_a_parameter_only() {
    // The `ts-server` fixture builds a route path at run time: one of its sites is not read.
    let root = repo("ts-server", "http-unread");
    http_case(&root, "health", "GET", "/health", 200);
    http_case(&root, "user", "GET", "/users/7", 200);
    let (ledger, ev) = read(&root);
    assert!(ledger.unresolved.iter().any(|u| u.family == Family::Route));
    let f = "src/server.ts";
    assert_matched(
        &ev,
        &format!("route:{f}#GET /health"),
        "http-route",
        &["http:health"],
    );
    assert_note(
        &ev,
        &format!("route:{f}#GET /users/:id"),
        "route sites were not read",
    );
}

#[test]
fn an_int_converter_refuses_a_segment_that_is_not_digits() {
    let root = repo("py-server", "http-int");
    let path = root.join("shop/app.py");
    let text = std::fs::read_to_string(&path).unwrap().replace(
        "@app.route(PREFIX + \"/dynamic\")\ndef dynamic():\n    return jsonify(dynamic=True)\n\n\n",
        "",
    );
    assert!(!text.contains("PREFIX + "));
    std::fs::write(&path, text).unwrap();
    http_case(&root, "text", "GET", "/users/abc", 200);
    let (_, ev) = read(&root);
    let id = "route:shop/app.py#GET /users/<int:user_id>";
    assert_note(&ev, id, "no recorded request answered");

    http_case(&root, "number", "GET", "/users/42", 200);
    let (_, ev) = read(&root);
    assert_matched(&ev, id, "http-route", &["http:number"]);
}

#[test]
fn the_port_variable_is_linked_when_every_start_takes_it_from_the_environment() {
    let root = repo("ts-server", "http-port");
    http_case(&root, "health", "GET", "/health", 200);
    app_config(&root, Some(json!({})));
    let (_, ev) = read(&root);
    assert_matched(&ev, "env:PORT", "http-port", &["http:health"]);
    assert_note(
        &ev,
        "env:STATUS_TEXT",
        "no recorded CLI case sets `STATUS_TEXT`",
    );
}

#[test]
fn the_port_variable_is_not_linked_when_the_recording_fixes_the_port() {
    let root = repo("ts-server", "http-port-fixed");
    http_case(&root, "health", "GET", "/health", 200);
    app_config(&root, Some(json!({"port": 3000})));
    let (_, ev) = read(&root);
    assert_note(&ev, "env:PORT", "fixes the port");

    let root = repo("ts-server", "http-port-placeholder");
    http_case(&root, "health", "GET", "/health", 200);
    app_config(&root, Some(json!({"args": ["--port", "{port}"]})));
    let (_, ev) = read(&root);
    assert_note(&ev, "env:PORT", "{port}");

    // No configuration, or one for a CLI: nothing says how the port was chosen.
    let root = repo("ts-server", "http-port-none");
    http_case(&root, "health", "GET", "/health", 200);
    let (_, ev) = read(&root);
    assert_note(&ev, "env:PORT", "rust-anything.json");
    app_config(&root, None);
    let (_, ev) = read(&root);
    assert_note(&ev, "env:PORT", "no `http` section");
}

// ---------------------------------------------------------------------------------------------
// Declared bindings.

fn bindings(root: &Path, text: &str) {
    put(root, BINDINGS_FILE, text);
}

#[test]
fn a_declared_binding_links_what_no_rule_could() {
    let root = repo("errors", "bind-valid");
    parse_crate(&root, &[r#"{"fn":"double","args":[2],"ok":4}"#]);
    cli_case(&root, "indirect", &["run"], &[], None);
    bindings(
        &root,
        "[[bind]]\n\
         obligation = \"export:src/parse.ts#parse\"\n\
         cases = [\"cli:indirect\"]\n\
         reason = \"the command calls parse through a wrapper the rules do not follow\"\n",
    );
    let (_, ev) = read(&root);
    let e = entry(&ev, "export:src/parse.ts#parse");
    assert_eq!(e.state, Link::Declared, "{e:#?}");
    assert_eq!(e.rule.as_deref(), Some("binding"));
    assert_eq!(e.cases, ["cli:indirect"]);
    assert_eq!(e.case_count, 1);
    assert!(e.note.is_none() && e.candidate.is_none());
    let totals = ev
        .families
        .iter()
        .find(|f| f.family == Family::Export)
        .unwrap();
    assert_eq!(totals.declared, 1);
    assert_eq!(
        totals.matched + totals.declared + totals.uncovered,
        totals.total
    );
}

#[test]
fn an_obligation_both_matched_and_bound_stays_matched_with_the_declared_cases_added() {
    let root = repo("errors", "bind-both");
    parse_crate(&root, &[r#"{"fn":"parse","args":["7"],"ok":7}"#]);
    cli_case(&root, "indirect", &["run"], &[], None);
    bindings(
        &root,
        "[[bind]]\n\
         obligation = \"export:src/parse.ts#parse\"\n\
         cases = [\"cli:indirect\"]\n\
         reason = \"also reached from the command\"\n",
    );
    let (_, ev) = read(&root);
    let e = entry(&ev, "export:src/parse.ts#parse");
    assert_eq!(e.state, Link::Matched, "{e:#?}");
    assert_eq!(e.rule.as_deref(), Some("unit-fn"));
    assert_eq!(e.cases, ["cli:indirect", "unit:rust/parse-port:1"]);
    assert_eq!(e.case_count, 2);
}

#[test]
fn every_fault_of_the_bindings_file_is_reported_at_once_and_none_is_applied() {
    let root = repo("errors", "bind-faults");
    parse_crate(&root, &[r#"{"fn":"double","args":[2],"ok":4}"#]);
    cli_case(&root, "indirect", &["run"], &[], None);
    bindings(
        &root,
        "[other]\n\
         x = 1\n\
         [[bind]]\n\
         obligation = \"export:src/nope.ts#missing\"\n\
         cases = [\"cli:ghost\"]\n\
         reason = \"\"\n\
         extra = 1\n\
         [[bind]]\n\
         obligation = \"export:src/parse.ts#parse\"\n\
         cases = []\n\
         [[bind]]\n\
         obligation = \"export:src/parse.ts#double\"\n\
         cases = [\"cli:indirect\"]\n\
         reason = \"ok\"\n\
         [[bind]]\n\
         obligation = \"export:src/parse.ts#double\"\n\
         cases = [\"cli:indirect\"]\n\
         reason = \"again\"\n",
    );
    let ledger = obligations::ledger(&root, None).unwrap();
    let err = format!("{:#}", evidence::evidence(&root, &ledger).unwrap_err());
    for needle in [
        "unknown key `other`",
        "#1: obligation `export:src/nope.ts#missing` is not in the ledger",
        "#1: case `cli:ghost` does not exist",
        "#1: `reason` is missing or empty",
        "#1: unknown key `extra`",
        "#2: `cases` is empty",
        "#2: `reason` is missing or empty",
        "#4: obligation `export:src/parse.ts#double` is bound twice",
    ] {
        assert!(err.contains(needle), "`{needle}` not in {err}");
    }
}

#[test]
fn a_bindings_file_that_is_not_toml_is_an_error() {
    let root = repo("errors", "bind-garbage");
    bindings(&root, "[[bind]\nthis is not toml");
    let ledger = obligations::ledger(&root, None).unwrap();
    let err = evidence::evidence(&root, &ledger).unwrap_err().to_string();
    assert!(err.contains(BINDINGS_FILE), "{err}");
}

#[cfg(unix)]
#[test]
fn a_bindings_file_that_is_a_link_leaving_the_repository_is_not_opened() {
    let root = repo("errors", "bind-link");
    let outside = scratch("bind-link-outside");
    std::fs::write(outside.join("b.toml"), "").unwrap();
    std::fs::create_dir_all(root.join("rust")).unwrap();
    std::os::unix::fs::symlink(outside.join("b.toml"), root.join(BINDINGS_FILE)).unwrap();
    let ledger = obligations::ledger(&root, None).unwrap();
    let err = evidence::evidence(&root, &ledger).unwrap_err().to_string();
    assert!(err.contains("leaves the repository"), "{err}");
}

#[test]
fn a_binding_to_a_skipped_case_is_a_fault() {
    let root = repo("errors", "bind-skipped");
    cli_case(&root, "gone", &["run"], &[], Some("skipped"));
    bindings(
        &root,
        "[[bind]]\n\
         obligation = \"export:src/parse.ts#parse\"\n\
         cases = [\"cli:gone\"]\n\
         reason = \"it was meant to run\"\n",
    );
    let ledger = obligations::ledger(&root, None).unwrap();
    let err = format!("{:#}", evidence::evidence(&root, &ledger).unwrap_err());
    assert!(err.contains("case `cli:gone` is skipped"), "{err}");
}

#[cfg(unix)]
#[test]
fn a_bindings_file_that_is_a_dangling_link_is_an_error() {
    let root = repo("errors", "bind-dangling");
    std::fs::create_dir_all(root.join("rust")).unwrap();
    std::os::unix::fs::symlink(root.join("rust/nowhere.toml"), root.join(BINDINGS_FILE)).unwrap();
    let ledger = obligations::ledger(&root, None).unwrap();
    let err = evidence::evidence(&root, &ledger).unwrap_err().to_string();
    assert!(err.contains(BINDINGS_FILE), "{err}");
}

// ---------------------------------------------------------------------------------------------
// Files that leave the repository, or that never end, are not read.

#[cfg(unix)]
mod unreadable {
    use super::*;
    use std::os::unix::fs::symlink;

    fn fifo(path: &Path) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let status = Command::new("mkfifo").arg(path).status().unwrap();
        assert!(status.success());
    }

    /// `read`, with a time limit: a read that opens a FIFO never comes back.
    fn read_within(root: &Path) -> Evidence {
        let root = root.to_path_buf();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(read(&root).1);
        });
        rx.recv_timeout(std::time::Duration::from_secs(30))
            .expect("the evidence did not finish: a file that never ends was opened")
    }

    fn refused(ev: &Evidence, needle: &str) -> String {
        ev.sources
            .refused
            .iter()
            .find(|r| r.contains(needle))
            .unwrap_or_else(|| panic!("nothing refused about `{needle}`: {:#?}", ev.sources))
            .clone()
    }

    #[test]
    fn a_case_folder_that_is_a_link_leaving_the_repository_is_not_read() {
        let root = repo("ts-cli", "link-folder");
        let outside = scratch("link-folder-outside");
        std::fs::write(outside.join("a.toml"), "args = [\"serve\", \".\"]\n").unwrap();
        std::fs::write(outside.join("b.toml"), "args = [\"build\"]\n").unwrap();
        std::fs::create_dir_all(root.join("rust")).unwrap();
        symlink(&outside, root.join("rust/app-cases")).unwrap();
        let ev = read_within(&root);
        assert_eq!(ev.sources.cli_cases, 0);
        // The folder itself is refused, once, and never listed: no line per file inside it.
        assert_eq!(
            ev.sources.refused,
            ["rust/app-cases: a link that leaves the repository"],
            "{:#?}",
            ev.sources
        );
        assert_note(
            &ev,
            "command:src/cli.ts#serve",
            "no recorded case runs `serve`",
        );
        // The report says what was left out.
        assert!(evidence::evidence_text(&ev).contains("Not read"));
    }

    #[test]
    fn a_case_file_that_is_a_link_leaving_the_repository_is_not_read() {
        let root = repo("ts-cli", "link-toml");
        let outside = scratch("link-toml-outside");
        std::fs::write(outside.join("a.toml"), "args = [\"serve\", \".\"]\n").unwrap();
        std::fs::create_dir_all(root.join("rust/app-cases")).unwrap();
        symlink(
            outside.join("a.toml"),
            root.join("rust/app-cases/linked.toml"),
        )
        .unwrap();
        cli_case(&root, "inside", &["build"], &[], None);
        let ev = read_within(&root);
        assert_eq!(ev.sources.cli_cases, 1);
        assert!(refused(&ev, "linked.toml").contains("leaves the repository"));
        assert_note(
            &ev,
            "command:src/cli.ts#serve",
            "no recorded case runs `serve`",
        );
    }

    #[test]
    fn a_cases_jsonl_that_is_a_link_leaving_the_repository_is_not_read() {
        let root = repo("errors", "link-jsonl");
        parse_crate(&root, &[]);
        let outside = scratch("link-jsonl-outside");
        std::fs::write(
            outside.join("cases.jsonl"),
            "{\"fn\":\"double\",\"args\":[2],\"ok\":4}\n",
        )
        .unwrap();
        let path = root.join("rust/parse-port/cases.jsonl");
        std::fs::remove_file(&path).unwrap();
        symlink(outside.join("cases.jsonl"), &path).unwrap();
        let ev = read_within(&root);
        assert!(refused(&ev, "cases.jsonl").contains("leaves the repository"));
        assert_note(
            &ev,
            "export:src/parse.ts#double",
            "no recorded case calls `double`",
        );
    }

    #[test]
    fn a_recorded_case_naming_files_that_never_end_is_read_without_opening_them() {
        let root = repo("ts-cli", "fifo-fs");
        // The text of a case may point anywhere; only the text itself is read.
        put(
            &root,
            "rust/app-cases/odd.toml",
            "args = [\"serve\", \".\"]\n[fs]\nbase = \"/proc/self\"\n",
        );
        put(
            &root,
            "rust/app-cases/up.toml",
            "args = [\"build\"]\n[fs]\nbase = \"../../..\"\n",
        );
        fifo(&root.join("rust/app-cases/odd.stdin"));
        fifo(&root.join("rust/app-cases/http/h.body"));
        http_case(&root, "h", "GET", "/health", 200);
        let ev = read_within(&root);
        assert_eq!(ev.sources.cli_cases, 2);
        assert_eq!(ev.sources.http_cases, 1);
        assert_eq!(entry(&ev, "command:src/cli.ts#serve").state, Link::Matched);
    }

    #[test]
    fn a_case_file_that_is_a_fifo_is_not_a_case_and_the_read_finishes() {
        let root = repo("ts-cli", "fifo-toml");
        fifo(&root.join("rust/app-cases/pipe.toml"));
        cli_case(&root, "inside", &["build"], &[], None);
        let ev = read_within(&root);
        assert_eq!(ev.sources.cli_cases, 1, "{:#?}", ev.sources);
        // It is not opened, and it is listed rather than skipped in silence.
        assert_eq!(
            ev.sources.refused,
            ["rust/app-cases/pipe.toml: not a regular file"],
            "{:#?}",
            ev.sources
        );
    }
}

#[test]
fn a_folder_named_like_a_case_file_is_listed_as_not_read() {
    let root = repo("ts-cli", "dir-toml");
    std::fs::create_dir_all(root.join("rust/app-cases/d.toml")).unwrap();
    std::fs::write(
        root.join("rust/app-cases/d.toml/inner.toml"),
        "args = [\"serve\"]\n",
    )
    .unwrap();
    cli_case(&root, "inside", &["build"], &[], None);
    let (_, ev) = read(&root);
    assert_eq!(ev.sources.cli_cases, 1);
    assert_eq!(
        ev.sources.refused,
        ["rust/app-cases/d.toml: not a regular file"],
        "{:#?}",
        ev.sources
    );
    assert!(evidence::evidence_text(&ev).contains("Not read"));
}

// ---------------------------------------------------------------------------------------------
// The whole evidence.

#[test]
fn a_repository_with_no_recorded_case_has_every_obligation_uncovered_and_no_error() {
    for name in [
        "ts-cli",
        "ts-server",
        "errors",
        "py-click",
        "classes",
        "ts-mount",
    ] {
        let root = repo(name, &format!("empty-{name}"));
        let (ledger, ev) = read(&root);
        assert_eq!(ev.schema, EVIDENCE_SCHEMA);
        assert_eq!(ev.entries.len(), ledger.obligations.len(), "{name}");
        assert!(!ev.entries.is_empty(), "{name}");
        assert_eq!(ev.sources.cli_cases, 0);
        assert_eq!(ev.sources.http_cases, 0);
        assert!(ev.sources.units.is_empty());
        for e in &ev.entries {
            assert_eq!(e.state, Link::Uncovered, "{name}: {e:#?}");
            assert!(e.note.is_some(), "{name}: {e:#?}");
            // A raise at module level has no input that reaches it on its own.
            assert!(
                e.candidate.is_some() || e.id.contains("#(module):"),
                "{name}: {e:#?}"
            );
        }
        let total: usize = ev.families.iter().map(|f| f.total).sum();
        let uncovered: usize = ev.families.iter().map(|f| f.uncovered).sum();
        assert_eq!(
            (total, uncovered),
            (ev.entries.len(), ev.entries.len()),
            "{name}"
        );
    }
}

#[test]
fn the_entries_follow_the_ledger_order_and_two_reads_give_the_same_json() {
    let root = repo("ts-cli", "determinism");
    cli_case(&root, "b", &["build"], &[], None);
    cli_case(&root, "a", &["serve", "."], &["PORT"], None);
    http_case(&root, "h", "GET", "/health", 200);
    let (ledger, first) = read(&root);
    let second = evidence::evidence(&root, &ledger).unwrap();
    assert_eq!(
        serde_json::to_string_pretty(&first).unwrap(),
        serde_json::to_string_pretty(&second).unwrap()
    );
    let ids: Vec<&str> = first.entries.iter().map(|e| e.id.as_str()).collect();
    let ledger_ids: Vec<&str> = ledger.obligations.iter().map(|o| o.id.as_str()).collect();
    assert_eq!(ids, ledger_ids);
    let families: Vec<Family> = first.families.iter().map(|f| f.family).collect();
    assert_eq!(families, Family::ALL);
    // Cases are sorted, whatever order the folder is read in.
    let serve = entry(&first, "command:src/cli.ts#serve");
    assert_eq!(serve.cases, ["cli:a"]);
}

#[test]
fn the_evidence_serializes_with_kebab_case_states_and_reads_back() {
    let root = repo("ts-cli", "json");
    cli_case(&root, "a", &["serve", "."], &[], None);
    let (_, ev) = read(&root);
    let value = serde_json::to_value(&ev).unwrap();
    assert_eq!(value["schema"], EVIDENCE_SCHEMA);
    assert_eq!(value["sources"]["cli_cases"], 1);
    let serve = value["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["id"] == "command:src/cli.ts#serve")
        .unwrap();
    assert_eq!(serve["state"], "matched");
    assert_eq!(serve["rule"], "cli-command");
    assert_eq!(serve["cases"], json!(["cli:a"]));
    assert!(serve.get("note").is_none() && serve.get("candidate").is_none());
    let build = value["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["id"] == "command:src/cli.ts#build")
        .unwrap();
    assert_eq!(build["state"], "uncovered");
    assert!(build.get("rule").is_none());
    assert_eq!(build["candidate"], r#"{"args":["build"]}"#);
    let back: Evidence = serde_json::from_value(value).unwrap();
    assert_eq!(back, ev);
}

#[test]
fn the_text_lists_a_line_per_family_then_the_obligations_without_a_case() {
    let root = repo("ts-cli", "text");
    cli_case(&root, "a", &["serve", "."], &[], None);
    let (_, ev) = read(&root);
    let text = evidence::evidence_text(&ev);
    assert!(text.contains("command"), "{text}");
    assert!(
        text.contains("1 matched / 0 declared / 1 uncovered of 2"),
        "{text}"
    );
    assert!(text.contains("command:src/cli.ts#build"), "{text}");
    assert!(!text.contains("command:src/cli.ts#serve"), "{text}");
    assert!(text.contains("candidate: {\"args\":[\"build\"]}"), "{text}");
    assert!(text.contains("obligations have no recorded case"), "{text}");
}

#[test]
fn the_evidence_file_is_written_with_a_final_newline_next_to_the_ledger() {
    let root = repo("ts-cli", "write");
    let (_, ev) = read(&root);
    let path = evidence::write_evidence(&root, &ev).unwrap();
    // `canonical`, not `canonicalize`: the path comes back without Windows' `\\?\` prefix.
    assert_eq!(path, root.canonical().unwrap().join(EVIDENCE_FILE));
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.ends_with("}\n"), "{text}");
    assert!(text.contains("\n  \"schema\": "), "indented: {text}");
    let back: Evidence = serde_json::from_str(&text).unwrap();
    assert_eq!(back, ev);
}

// ---------------------------------------------------------------------------------------------
// The command line.

fn run(args: &[&str]) -> std::process::Output {
    Command::new(CLI).args(args).output().unwrap()
}

fn stdout(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn the_evidence_flag_prints_the_report_and_exits_0_with_cases_missing() {
    let root = repo("ts-cli", "cmd-text");
    cli_case(&root, "a", &["serve", "."], &[], None);
    let path = root.to_str().unwrap();
    let out = run(&["obligations", "--evidence", path]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = stdout(&out);
    assert!(
        text.contains("1 matched / 0 declared / 1 uncovered of 2"),
        "{text}"
    );
    assert!(text.contains("command:src/cli.ts#build"), "{text}");
    assert!(text.contains("obligations have no recorded case"), "{text}");

    let out = run(&["obligations", "--evidence", "--json", path]);
    assert!(out.status.success());
    let value: Value = serde_json::from_str(&stdout(&out)).unwrap();
    assert_eq!(value["schema"], EVIDENCE_SCHEMA);
    assert_eq!(value["sources"]["cli_cases"], 1);
}

#[test]
fn the_evidence_flag_with_write_writes_the_ledger_and_the_evidence() {
    let root = repo("ts-cli", "cmd-write");
    let out = run(&[
        "obligations",
        "--evidence",
        "--write",
        root.to_str().unwrap(),
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(root.join(obligations::LEDGER_FILE).is_file());
    let text = std::fs::read_to_string(root.join(EVIDENCE_FILE)).unwrap();
    let value: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(value["schema"], EVIDENCE_SCHEMA);
}

#[test]
fn invalid_bindings_or_an_unreadable_recorded_case_are_the_errors_of_the_evidence_flag() {
    let root = repo("ts-cli", "cmd-bad-bindings");
    bindings(&root, "[[bind]]\nobligation = \"env:NOPE\"\n");
    let out = run(&["obligations", "--evidence", root.to_str().unwrap()]);
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("is not in the ledger"), "{err}");
    // Without the flag the bindings are not read.
    let out = run(&["obligations", root.to_str().unwrap()]);
    assert!(out.status.success());

    // A recorded case that does not read as a case is an error too, not a silent gap.
    let root = repo("ts-cli", "cmd-bad-case");
    put(&root, "rust/app-cases/broken.toml", "args = [\"serve\"\n");
    let out = run(&["obligations", "--evidence", root.to_str().unwrap()]);
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("broken"), "{err}");
    let out = run(&["obligations", root.to_str().unwrap()]);
    assert!(out.status.success());

    // A bindings file that does not open is an error too (here a folder, not a regular file).
    let root = repo("ts-cli", "cmd-bindings-folder");
    std::fs::create_dir_all(root.join("rust/obligations-bindings.toml")).unwrap();
    let out = run(&["obligations", "--evidence", root.to_str().unwrap()]);
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("is not opened"), "{err}");

    // A file that is not text is not an error: it is listed under "Not read", and the exit is 0.
    let root = repo("ts-cli", "cmd-binary-case");
    std::fs::create_dir_all(root.join("rust/app-cases")).unwrap();
    std::fs::write(
        root.join("rust/app-cases/binary.toml"),
        [0xff, 0xfe, 0x00, 0x9f],
    )
    .unwrap();
    let out = run(&["obligations", "--evidence", root.to_str().unwrap()]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = stdout(&out);
    assert!(text.contains("Not read"), "{text}");
    assert!(
        text.contains("rust/app-cases/binary.toml: could not be read as text"),
        "{text}"
    );
}

#[test]
fn without_the_evidence_flag_the_output_is_the_ledger_byte_for_byte() {
    let root = repo("ts-cli", "cmd-unchanged");
    cli_case(&root, "a", &["serve", "."], &[], None);
    let ledger = obligations::ledger(&root, None).unwrap();
    let path = root.to_str().unwrap();
    assert_eq!(
        stdout(&run(&["obligations", path])),
        obligations::text(&ledger)
    );
    assert_eq!(
        stdout(&run(&["obligations", "--json", path])),
        format!("{}\n", serde_json::to_string_pretty(&ledger).unwrap())
    );
}

// ---------------------------------------------------------------------------------------------
// The real recorder.

/// The argparse CLI of `obligations-py-cli`, run from its repository so that `tool` imports.
fn py_cli_run(root: &Path) -> Vec<String> {
    let code = format!(
        "import sys; sys.path.insert(0, {}); from tool.cli import main; sys.exit(main())",
        serde_json::to_string(&root.to_string_lossy()).unwrap()
    );
    vec!["python3".to_string(), "-c".to_string(), code]
}

const PY_INPUTS: &str = concat!(
    r#"{"name":"serve-port","args":["serve","--port","9"]}"#,
    "\n",
    r#"{"name":"build-fast","args":["build","x.c","--fast"]}"#,
    "\n",
    r#"{"name":"serve-alias","args":["s","--host","h"],"env":{"PORT":"7"}}"#,
    "\n",
);

#[test]
fn cases_recorded_by_the_real_recorder_are_linked() {
    if !common::have("python3") {
        return;
    }
    let root = repo("py-cli", "recorder");
    let inputs = root.join("inputs.jsonl");
    std::fs::write(&inputs, PY_INPUTS).unwrap();
    let outcome = app::record(&RecordOptions {
        repo: &root,
        run: &py_cli_run(&root),
        inputs: Some(&inputs),
        normalize: &[],
        name: Some("tool"),
        traps: false,
        timeout_secs: None,
        http: Some(false),
        server_args: None,
        fresh: None,
        pace_ms: None,
        port: None,
        float_tolerance: None,
        float_files: &[],
        effects: None,
        ready_secs: None,
        ready_request: None,
        sandbox: false,
    })
    .unwrap();
    assert!(outcome.cases >= 3, "{outcome:?}");

    let (_, ev) = read(&root);
    assert!(ev.sources.cli_cases >= 3, "{:#?}", ev.sources);
    let f = "tool/cli.py";
    let e = entry(&ev, &format!("command:{f}#serve"));
    assert_eq!(e.state, Link::Matched, "{e:#?}");
    assert_eq!(e.rule.as_deref(), Some("cli-command"));
    // The recorder names the cases; the three given names are in the references.
    for name in ["serve-port", "serve-alias"] {
        assert!(e.cases.iter().any(|c| c.ends_with(name)), "{name}: {e:#?}");
    }
    assert_eq!(
        entry(&ev, &format!("command:{f}#build")).state,
        Link::Matched
    );
    assert_eq!(
        entry(&ev, &format!("flag:{f}#serve/--port")).state,
        Link::Matched
    );
    assert_eq!(
        entry(&ev, &format!("flag:{f}#serve/--host")).state,
        Link::Matched
    );
    assert_eq!(
        entry(&ev, &format!("flag:{f}#build/--fast")).state,
        Link::Matched
    );
    assert_eq!(entry(&ev, "env:PORT").state, Link::Matched);
    assert_eq!(entry(&ev, "env:PORT").rule.as_deref(), Some("cli-env"));
    assert_note(
        &ev,
        &format!("flag:{f}#--verbose"),
        "no recorded case passes",
    );
    assert_note(
        &ev,
        &format!("flag:{f}#build/--out"),
        "no recorded case passes",
    );
    assert_note(
        &ev,
        "env:TOOL_HOME",
        "no recorded CLI case sets `TOOL_HOME`",
    );
    // A raise at module level has no candidate.
    let module = ev
        .entries
        .iter()
        .find(|e| e.id.contains("#(module):"))
        .unwrap();
    assert_eq!(module.state, Link::Uncovered);
    assert!(module.candidate.is_none());
}

#[test]
fn http_cases_recorded_by_the_real_node_recorder_are_read() {
    if !common::have("node") {
        return;
    }
    let root = repo("ts-raw", "recorder-node");
    let inputs = root.join("inputs.jsonl");
    std::fs::write(
        &inputs,
        "{\"name\":\"ping\",\"path\":\"/ping\"}\n{\"name\":\"other\",\"path\":\"/other\"}\n",
    )
    .unwrap();
    let outcome = app::record(&RecordOptions {
        repo: &root,
        run: &["node".to_string(), "src/main.js".to_string()],
        inputs: Some(&inputs),
        normalize: &[],
        name: Some("raw"),
        traps: false,
        timeout_secs: None,
        http: Some(true),
        server_args: Some(&["{port}".to_string()]),
        fresh: None,
        pace_ms: None,
        port: None,
        float_tolerance: None,
        float_files: &[],
        effects: None,
        ready_secs: None,
        ready_request: None,
        sandbox: false,
    })
    .unwrap();
    assert_eq!(outcome.cases, 2, "{outcome:?}");

    let (ledger, ev) = read(&root);
    // The recorder's own files are what is read: names, methods, paths and statuses as written.
    assert_eq!(ev.sources.http_cases, 2, "{:#?}", ev.sources);
    assert!(ev.sources.refused.is_empty(), "{:#?}", ev.sources);
    // A raw server has no route the ledger can list, so nothing can be linked by those cases.
    assert!(ledger.unresolved.iter().any(|u| u.family == Family::Route));
    assert!(ev.entries.iter().all(|e| e.family != Family::Route));
}

#[test]
fn app_record_ends_with_the_obligations_that_have_no_case() {
    if !common::have("python3") {
        return;
    }
    let root = repo("py-cli", "record-block");
    let inputs = root.join("inputs.jsonl");
    std::fs::write(&inputs, PY_INPUTS).unwrap();
    let mut args = vec![
        "app".to_string(),
        "record".to_string(),
        root.to_string_lossy().into_owned(),
        "--inputs".to_string(),
        inputs.to_string_lossy().into_owned(),
        "--no-traps".to_string(),
        "--name".to_string(),
        "tool".to_string(),
        "--".to_string(),
    ];
    args.extend(py_cli_run(&root));
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let out = run(&refs);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = stdout(&out);
    assert!(
        text.contains("Obligations without a recorded case: "),
        "{text}"
    );
    assert!(
        text.contains(&format!(
            "run `rust-anything obligations {} --evidence` for candidates",
            rust_anything::app::cli_path(&root)
        )),
        "{text}"
    );
    assert!(text.contains("  flag:tool/cli.py#--verbose"), "{text}");
    assert!(!text.contains("  command:tool/cli.py#serve\n"), "{text}");

    // A bindings file that does not read is one note line, and the recording is still a success.
    bindings(&root, "[[bind]\nnot toml");
    let out = run(&refs);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = stdout(&out);
    assert!(
        text.contains("Obligations without a recorded case: not checked ("),
        "{text}"
    );

    // The machine-readable outcome has nothing added.
    let mut json_args = refs.clone();
    json_args.insert(2 + 1, "--json");
    let out = run(&json_args);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_str::<Value>(&stdout(&out)).unwrap();
}

#[test]
fn app_record_on_a_script_with_no_obligations_says_so_instead_of_0_of_0() {
    if !common::have("python3") {
        return;
    }
    // It reads sys.argv directly, so no command or flag can be listed.
    let root = scratch("record-none");
    put(
        &root,
        "hello.py",
        "import sys\nprint(\"hi \" + sys.argv[1])\n",
    );
    let inputs = root.join("in.jsonl");
    std::fs::write(&inputs, "{\"name\":\"world\",\"args\":[\"world\"]}\n").unwrap();
    let script = root.join("hello.py");
    let out = run(&[
        "app",
        "record",
        root.to_str().unwrap(),
        "--inputs",
        inputs.to_str().unwrap(),
        "--",
        "python3",
        script.to_str().unwrap(),
    ]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = stdout(&out);
    assert!(!text.contains("0 of 0"), "{text}");
    assert!(
        text.contains(
            "No obligations were listed; run `rust-anything obligations` to see which \
             families could not be enumerated\n"
        ),
        "{text}"
    );

    let out = run(&["obligations", "--evidence", root.to_str().unwrap()]);
    let text = stdout(&out);
    assert!(!text.contains("0 of 0"), "{text}");
    assert!(
        text.ends_with(")\n\nNo obligations were listed; run `rust-anything obligations` to see which families could not be enumerated\n"),
        "{text}"
    );
}

// The recorded exit code, the absent subcommands and the scope of same-named options.

/// A CLI case written as is, for the headers that `cli_case` cannot write.
fn cli_case_raw(root: &Path, name: &str, text: &str) {
    put(root, &format!("rust/app-cases/{name}.toml"), text);
}

const BUILD_CASE: &str = "args = [\"build\", \"src\", \"--fast\"]\n[env.add]\nPORT = \"x\"\n";

#[test]
fn only_a_recorded_exit_code_of_zero_proves_a_command_a_flag_or_a_variable() {
    let build = "command:tool/cli.py#build";
    let fast = "flag:tool/cli.py#build/--fast";
    for (tag, header, reason) in [
        ("two", "status = { code = 2 }\n", "it records exit code 2"),
        ("one", "status = { code = 1 }\n", "it records exit code 1"),
        ("failed", "status = \"failed\"\n", "it records a failed run"),
        (
            "interrupted",
            "status = \"interrupted\"\n",
            "it records an interrupted run",
        ),
    ] {
        let root = repo("py-cli", &format!("cli-status-{tag}"));
        cli_case_raw(&root, "c1", &format!("{header}{BUILD_CASE}"));
        let (_, ev) = read(&root);
        let why = format!("cli:c1 is not read: {reason}");
        for id in [build, fast, "env:PORT"] {
            assert_uncovered(&ev, id);
            assert_note(&ev, id, &why);
        }
    }
    // The same case with exit 0, written three ways or absent: everything is linked.
    for (tag, header) in [
        ("absent", ""),
        ("success", "status = \"success\"\n"),
        ("code0", "status = { code = 0 }\n"),
    ] {
        let root = repo("py-cli", &format!("cli-status-ok-{tag}"));
        cli_case_raw(&root, "c1", &format!("{header}{BUILD_CASE}"));
        let (_, ev) = read(&root);
        assert_matched(&ev, build, "cli-command", &["cli:c1"]);
        assert_matched(&ev, fast, "cli-flag", &["cli:c1"]);
        assert_matched(&ev, "env:PORT", "cli-env", &["cli:c1"]);
    }
}

#[test]
fn a_binding_to_a_case_that_is_not_read_still_declares_it() {
    let root = repo("py-cli", "cli-status-bound");
    cli_case_raw(
        &root,
        "boom",
        &format!("status = {{ code = 2 }}\n{BUILD_CASE}"),
    );
    bindings(
        &root,
        "[[bind]]\n\
         obligation = \"command:tool/cli.py#build\"\n\
         cases = [\"cli:boom\"]\n\
         reason = \"the error path of build exists only when it fails\"\n",
    );
    let (_, ev) = read(&root);
    let e = entry(&ev, "command:tool/cli.py#build");
    assert_eq!(e.state, Link::Declared, "{e:#?}");
    assert_eq!(e.cases, ["cli:boom"]);
    // The case stays unread for the other obligations.
    assert_uncovered(&ev, "env:PORT");
}

#[test]
fn a_group_run_without_its_subcommand_is_not_read_even_with_exit_zero() {
    let root = repo("py-click", "cli-no-subcommand");
    cli_case(&root, "group", &["db"], &["SHOP_PORT"], None);
    cli_case(&root, "flag-only", &["db", "--debug"], &[], None);
    cli_case(&root, "separator", &["db", "--", "migrate"], &[], None);
    let (_, ev) = read(&root);
    let f = "shop/cli.py";
    let db = format!("command:{f}#db");
    assert_uncovered(&ev, &db);
    assert_note(
        &ev,
        &db,
        "cli:group is not read: `db` is given no subcommand",
    );
    assert_note(
        &ev,
        &db,
        "cli:flag-only is not read: `db` is given no subcommand",
    );
    assert_uncovered(&ev, "env:SHOP_PORT");
    assert_uncovered(&ev, &format!("flag:{f}#--debug"));
}

#[test]
fn a_lone_dash_is_a_positional_and_the_case_is_read() {
    let root = repo("py-cli", "cli-dash");
    cli_case(&root, "dash", &["build", "-"], &[], None);
    let (_, ev) = read(&root);
    assert_matched(
        &ev,
        "command:tool/cli.py#build",
        "cli-command",
        &["cli:dash"],
    );
}

#[test]
fn an_option_of_a_command_that_exists_twice_is_not_declared_for_the_other_one() {
    let root = repo("ts-cli", "cli-twins-scope");
    let text = std::fs::read_to_string(root.join("src/cli.ts")).unwrap();
    put(&root, "src/other.ts", &text);
    // `--port` is an option of `serve`, not of `build`, in both files.
    cli_case(
        &root,
        "c1",
        &["build", "--port", "9", "-v"],
        &["TOOL_HOST"],
        None,
    );
    let (_, ev) = read(&root);
    let why = "cli:c1 is not read: `--port` is not a declared option";
    assert_uncovered(&ev, "env:TOOL_HOST");
    assert_note(&ev, "env:TOOL_HOST", why);
    for file in ["src/cli.ts", "src/other.ts"] {
        assert_uncovered(&ev, &format!("command:{file}#build"));
        assert_uncovered(&ev, &format!("flag:{file}#--verbose"));
    }
}

// ---------------------------------------------------------------------------------------------
// A positional that takes the rest of the line (argparse.REMAINDER), with the real recorder.

/// The py-cli repository whose `build` also takes `rest`, declared with `nargs`; one case is
/// recorded with the real recorder.
fn recorded_build_with_rest(tag: &str, nargs: &str, args: &[&str]) -> PathBuf {
    let root = repo("py-cli", tag);
    let path = root.join("tool/cli.py");
    let text = std::fs::read_to_string(&path).unwrap();
    let anchor = "    group = build.add_mutually_exclusive_group()";
    assert!(text.contains(anchor));
    let text = text.replace(
        anchor,
        &format!("    build.add_argument(\"rest\", nargs={nargs})\n{anchor}"),
    );
    std::fs::write(&path, text).unwrap();
    let inputs = root.join("inputs.jsonl");
    let list: Vec<String> = args.iter().map(|a| quoted(a)).collect();
    std::fs::write(
        &inputs,
        format!("{{\"name\":\"the-case\",\"args\":[{}]}}\n", list.join(",")),
    )
    .unwrap();
    let outcome = app::record(&RecordOptions {
        repo: &root,
        run: &py_cli_run(&root),
        inputs: Some(&inputs),
        normalize: &[],
        name: Some("tool"),
        traps: false,
        timeout_secs: None,
        http: Some(false),
        server_args: None,
        fresh: None,
        pace_ms: None,
        port: None,
        float_tolerance: None,
        float_files: &[],
        effects: None,
        ready_secs: None,
        ready_request: None,
        sandbox: false,
    })
    .unwrap();
    assert_eq!(outcome.cases, 1, "{outcome:?}");
    root
}

#[test]
fn a_flag_after_a_word_is_not_credited_when_the_command_takes_the_rest_of_the_line() {
    if !common::have("python3") {
        return;
    }
    let fast = "flag:tool/cli.py#build/--fast";
    let build = "command:tool/cli.py#build";
    // `--fast` is swallowed by `rest`: the case exits 0 and the flag was never applied.
    let root = recorded_build_with_rest(
        "remainder-after",
        "argparse.REMAINDER",
        &["build", "src", "x", "--fast"],
    );
    let (_, ev) = read(&root);
    assert_eq!(ev.sources.cli_cases, 1, "{:#?}", ev.sources);
    assert_note(&ev, fast, "takes the rest of the line (`rest`)");
    assert_note(&ev, build, "takes the rest of the line (`rest`)");

    // An option before any word is the parser's own.
    let root = recorded_build_with_rest(
        "remainder-before",
        "argparse.REMAINDER",
        &["build", "--fast", "src", "x"],
    );
    let (_, ev) = read(&root);
    assert_matched(&ev, fast, "cli-flag", &["cli:the-case"]);

    // `nargs="*"` does not take options: the same case applies the flag and is credited.
    let root = recorded_build_with_rest("star-after", "\"*\"", &["build", "src", "x", "--fast"]);
    let (_, ev) = read(&root);
    assert_matched(&ev, fast, "cli-flag", &["cli:the-case"]);

    // The literal `"..."` is REMAINDER itself.
    let root = recorded_build_with_rest("dots-after", "\"...\"", &["build", "src", "x", "--fast"]);
    let (_, ev) = read(&root);
    assert_note(&ev, fast, "takes the rest of the line");
}

// ---------------------------------------------------------------------------------------------
// An option that takes the rest of the line (`nargs=argparse.REMAINDER`), with the real recorder.

/// A CLI whose `build` inherits `--rest` (REMAINDER) and `--fast` from a `parents=[...]` parser,
/// and whose `remote add` has its own `--tail` (`"..."`) and `--fast`.
const REST_OPTION_CLI: &str = r#"import argparse
import sys


def build_parser():
    common = argparse.ArgumentParser(add_help=False)
    common.add_argument("--rest", nargs=argparse.REMAINDER)
    common.add_argument("--fast", action="store_true")
    parser = argparse.ArgumentParser(prog="tool")
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("build", parents=[common])
    remote = sub.add_parser("remote")
    rsub = remote.add_subparsers(dest="action", required=True)
    add = rsub.add_parser("add")
    add.add_argument("--tail", nargs="...")
    add.add_argument("--fast", action="store_true")
    return parser


def main(argv=None):
    build_parser().parse_args(argv or sys.argv[1:])
    return 0
"#;

/// The REST_OPTION_CLI repository with these cases recorded by the real recorder (name, args).
fn recorded_rest_option(tag: &str, cases: &[(&str, &[&str])]) -> PathBuf {
    recorded_py_cli(tag, REST_OPTION_CLI, cases)
}

/// The `py-cli` repository with `source` as its `tool/cli.py` and these cases recorded by the
/// real recorder (name, args).
fn recorded_py_cli(tag: &str, source: &str, cases: &[(&str, &[&str])]) -> PathBuf {
    let root = repo("py-cli", tag);
    put(&root, "tool/cli.py", source);
    let lines: Vec<String> = cases
        .iter()
        .map(|(name, args)| {
            let list: Vec<String> = args.iter().map(|a| quoted(a)).collect();
            format!(
                "{{\"name\":{},\"args\":[{}]}}",
                quoted(name),
                list.join(",")
            )
        })
        .collect();
    let inputs = root.join("inputs.jsonl");
    std::fs::write(&inputs, lines.join("\n") + "\n").unwrap();
    let outcome = app::record(&RecordOptions {
        repo: &root,
        run: &py_cli_run(&root),
        inputs: Some(&inputs),
        normalize: &[],
        name: Some("tool"),
        traps: false,
        timeout_secs: None,
        http: Some(false),
        server_args: None,
        fresh: None,
        pace_ms: None,
        port: None,
        float_tolerance: None,
        float_files: &[],
        effects: None,
        ready_secs: None,
        ready_request: None,
        sandbox: false,
    })
    .unwrap();
    assert_eq!(outcome.cases, cases.len(), "{outcome:?}");
    root
}

#[test]
fn an_option_that_takes_the_rest_of_the_line_swallows_the_options_after_it() {
    if !common::have("python3") {
        return;
    }
    let f = "tool/cli.py";
    let (rest, fast) = (
        format!("flag:{f}#build/--rest"),
        format!("flag:{f}#build/--fast"),
    );
    let (tail, tail_fast) = (
        format!("flag:{f}#remote add/--tail"),
        format!("flag:{f}#remote add/--fast"),
    );
    // Inherited through `parents=[...]` and declared under a nested subcommand, the option keeps
    // its mark; the parser swallows `--fast` and exits 0, so nothing is credited, not even the
    // option that swallowed it.
    let root = recorded_rest_option(
        "rest-option-swallow",
        &[
            ("build-swallow", &["build", "--rest", "a", "--fast"]),
            ("build-swallow-eq", &["build", "--rest=a", "--fast"]),
            ("add-swallow", &["remote", "add", "--tail", "x", "--fast"]),
        ],
    );
    let (_, ev) = read(&root);
    assert_eq!(ev.sources.cli_cases, 3, "{:#?}", ev.sources);
    for id in [&rest, &fast, &tail, &tail_fast] {
        assert_note(&ev, id, "takes the rest of the line");
    }

    // Nothing that looks like an option after it: the option is applied and credited, and a flag
    // written before it is the parser's own.
    let root = recorded_rest_option(
        "rest-option-alone",
        &[
            ("build-alone", &["build", "--rest", "a", "b"]),
            ("build-before", &["build", "--fast", "--rest", "a"]),
            ("add-alone", &["remote", "add", "--tail", "x", "y"]),
            ("add-before", &["remote", "add", "--fast", "--tail", "x"]),
        ],
    );
    let (_, ev) = read(&root);
    assert_eq!(ev.sources.cli_cases, 4, "{:#?}", ev.sources);
    // (`--rest` right after `--fast` could be its value, so only the other case credits it.)
    assert_matched(&ev, &rest, "cli-flag", &["cli:build-alone"]);
    assert_matched(&ev, &fast, "cli-flag", &["cli:build-before"]);
    assert_matched(&ev, &tail, "cli-flag", &["cli:add-alone"]);
    assert_matched(&ev, &tail_fast, "cli-flag", &["cli:add-before"]);
}

/// A CLI whose `--rest` options come from a dictionary the detector does not read.
const SPLAT_CLI: &str = r#"import argparse
import sys

REST = {"nargs": argparse.REMAINDER}


def build_parser():
    parser = argparse.ArgumentParser(prog="tool")
    sub = parser.add_subparsers(dest="command", required=True)
    build = sub.add_parser("build")
    build.add_argument("--rest", **REST)
    build.add_argument("--fast", action="store_true")
    return parser


def main(argv=None):
    build_parser().parse_args(argv or sys.argv[1:])
    return 0
"#;

/// A CLI whose `build` command writes its options with `+` and `-`.
const PLUS_CLI: &str = r#"import argparse
import sys


def build_parser():
    parser = argparse.ArgumentParser(prog="tool")
    sub = parser.add_subparsers(dest="command", required=True)
    build = sub.add_parser("build", prefix_chars="-+")
    build.add_argument("+r", "++rest", nargs=argparse.REMAINDER)
    build.add_argument("--fast", action="store_true")
    return parser


def main(argv=None):
    build_parser().parse_args(argv or sys.argv[1:])
    return 0
"#;

#[test]
fn a_flag_is_not_linked_while_an_option_declaration_is_unpacked_from_a_value() {
    if !common::have("python3") {
        return;
    }
    let f = "tool/cli.py";
    let (rest, fast) = (
        format!("flag:{f}#build/--rest"),
        format!("flag:{f}#build/--fast"),
    );
    // Python gives `rest=['a', '--fast'], fast=False` for this case and exits 0: the rule must
    // not credit `--fast` because its spelling is among the arguments.
    let root = recorded_py_cli(
        "flag-site-splat",
        SPLAT_CLI,
        &[
            ("swallow", &["build", "--rest", "a", "--fast"]),
            ("plain", &["build", "--fast"]),
        ],
    );
    let (ledger, ev) = read(&root);
    assert!(
        ledger.unresolved.iter().any(|u| u.family == Family::Flag),
        "{:#?}",
        ledger.unresolved
    );
    for id in [&rest, &fast] {
        assert_note(&ev, id, "a flag declaration is not read");
        assert_note(&ev, id, "bind a case");
    }
    // The way out stays open: a declared binding is accepted.
    bindings(
        &root,
        &format!(
            "[[bind]]\nobligation = {}\ncases = [\"cli:plain\"]\nreason = \"checked by hand\"\n",
            quoted(&fast)
        ),
    );
    let (_, ev) = read(&root);
    let e = entry(&ev, &fast);
    assert_eq!(e.state, Link::Declared, "{e:#?}");
    assert_eq!(e.cases, ["cli:plain"]);
}

#[test]
fn a_flag_is_not_linked_when_a_parser_writes_its_options_with_another_prefix() {
    if !common::have("python3") {
        return;
    }
    let f = "tool/cli.py";
    let (rest, fast) = (
        format!("flag:{f}#build/+r"),
        format!("flag:{f}#build/--fast"),
    );
    // `build ++rest a --fast`: argparse hands `--fast` to `++rest`; only `-` is known to the rule.
    let root = recorded_py_cli(
        "flag-site-prefix",
        PLUS_CLI,
        &[("swallow", &["build", "++rest", "a", "--fast"])],
    );
    let (ledger, ev) = read(&root);
    assert!(
        ledger
            .unresolved
            .iter()
            .any(|u| u.family == Family::Flag && u.reason.contains("other prefix characters")),
        "{:#?}",
        ledger.unresolved
    );
    assert_note(&ev, &fast, "a flag declaration is not read");
    assert_note(&ev, &rest, "a flag declaration is not read");
}

#[test]
fn a_flag_is_linked_without_a_site_and_unlinked_once_another_file_has_one() {
    if !common::have("python3") {
        return;
    }
    let f = "tool/cli.py";
    let fast = format!("flag:{f}#build/--fast");
    let case = [("fast", &["build", "x.c", "--fast"][..])];
    let root = recorded_py_cli("flag-site-clean", PLAIN_CLI, &case);
    let (ledger, ev) = read(&root);
    assert!(
        !ledger.unresolved.iter().any(|u| u.family == Family::Flag),
        "{:#?}",
        ledger.unresolved
    );
    assert_matched(&ev, &fast, "cli-flag", &["cli:fast"]);

    // The same repository with a second parser file that unpacks its options: the registry has a
    // site anywhere, and nothing is linked by a rule.
    put(
        &root,
        "tool/other.py",
        "import argparse\n\nOPTS = {}\np = argparse.ArgumentParser()\np.add_argument(\"--other\", **OPTS)\n",
    );
    let (ledger, ev) = read(&root);
    assert!(
        ledger.unresolved.iter().any(|u| u.family == Family::Flag),
        "{:#?}",
        ledger.unresolved
    );
    assert_note(&ev, &fast, "a flag declaration is not read");
}

/// A CLI whose declarations are all plain literals.
const PLAIN_CLI: &str = r#"import argparse
import sys


def build_parser():
    parser = argparse.ArgumentParser(prog="tool")
    sub = parser.add_subparsers(dest="command", required=True)
    build = sub.add_parser("build")
    build.add_argument("source")
    build.add_argument("--fast", action="store_true")
    return parser


def main(argv=None):
    build_parser().parse_args(argv or sys.argv[1:])
    return 0
"#;
