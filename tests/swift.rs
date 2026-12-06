//! Swift units: bridge, record, build, diff and gate on a SwiftPM target's top-level functions,
//! through `swiftc` (skipped without it).

mod common;

use std::path::{Path, PathBuf};

use rust_anything::bridge::{self, Kind, Manifest};
use rust_anything::harness::{self, DiffOptions, RecordOptions};

const SIGNATURES: [&str; 5] = [
    "pub fn add_counts(a: i64, b: i64) -> Result<i64, String>",
    "pub fn visible_length(text: String) -> Result<i64, String>",
    "pub fn parse_score(text: String, limit: i64) -> Result<i64, String>",
    "pub fn average(values: Vec<f64>) -> Result<Option<f64>, String>",
    "pub fn word_counts(text: String, stop: Vec<String>) -> Result<serde_json::Value, String>",
];

const PORT: &str = r#"//! The Rust port of `TextKit.swift`.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};
use unicode_segmentation::UnicodeSegmentation;

pub fn add_counts(a: i64, b: i64) -> Result<i64, String> {
    Ok(a + b)
}

pub fn visible_length(text: String) -> Result<i64, String> {
    Ok(text.graphemes(true).count() as i64)
}

pub fn parse_score(text: String, limit: i64) -> Result<i64, String> {
    if text.is_empty() {
        return Err("ScoreError: empty".into());
    }
    let Ok(n) = text.parse::<i64>() else {
        return Err("ScoreError: notANumber".into());
    };
    if n < 0 || n > limit {
        return Err(format!("ScoreError: outOfRange({n})"));
    }
    Ok(n)
}

pub fn average(values: Vec<f64>) -> Result<Option<f64>, String> {
    if values.is_empty() {
        return Ok(None);
    }
    let mut sum = 0.0;
    for v in &values {
        sum += v;
    }
    Ok(Some(sum / values.len() as f64))
}

pub fn word_counts(text: String, stop: Vec<String>) -> Result<Value, String> {
    let mut counts = Map::new();
    for word in text.split(' ').filter(|w| !w.is_empty()) {
        // Swift lower-cases each character on its own: no final sigma.
        let key: String = word.chars().flat_map(char::to_lowercase).collect();
        if !stop.contains(&key) {
            let n = counts.get(&key).and_then(Value::as_i64).unwrap_or(0);
            counts.insert(key, Value::from(n + 1));
        }
    }
    Ok(Value::Object(counts))
}
"#;

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/swift-package")
}

fn options<'a>(root: &'a Path, out: &Path, batch: Vec<String>) -> bridge::Options<'a> {
    bridge::Options {
        root,
        unit: "Sources/TextKit/TextKit.swift",
        kind: None,
        out: Some(out.to_path_buf()),
        name: Some("textkit-rs".into()),
        force: false,
        keep: Vec::new(),
        lang: None,
        batch,
        as_json: Vec::new(),
        allocator: Default::default(),
    }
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

fn with_segmentation(dir: &Path) {
    let path = dir.join("Cargo.toml");
    let toml = std::fs::read_to_string(&path).unwrap();
    if !toml.contains("unicode-segmentation") {
        std::fs::write(
            &path,
            toml.replace(
                "[dependencies]\n",
                "[dependencies]\nunicode-segmentation = \"1\"\n",
            ),
        )
        .unwrap();
    }
}

fn port(dir: &Path, text: &str) {
    std::fs::write(dir.join("src/port.rs"), text).unwrap();
    harness::build(dir).unwrap();
}

#[test]
fn a_target_is_bridged_with_its_labels_and_throws() {
    let dir =
        std::env::temp_dir().join(format!("rust-anything-swift-bridge-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let batch = bridge::bridge(&options(&fixture(), &dir, vec!["average:values".into()]))
        .unwrap_err()
        .to_string();
    assert!(batch.contains("not available for Swift"), "{batch}");
    let outcome = bridge::bridge(&options(&fixture(), &dir, Vec::new())).unwrap();
    assert_eq!(outcome.kind, Kind::Ffi);
    let manifest = Manifest::load(&dir).unwrap();
    assert_eq!(manifest.language, rust_anything::lang::Lang::Swift);
    let kept: Vec<(&str, &str)> = manifest
        .js_only
        .iter()
        .map(|j| (j.name.as_str(), j.reason.as_str()))
        .collect();
    assert_eq!(kept, [("applyTwice", "takes or returns a closure")]);
    let port = std::fs::read_to_string(dir.join("src/port.rs")).unwrap();
    for signature in SIGNATURES {
        assert!(port.contains(signature), "{signature}\n{port}");
    }
    let cargo = std::fs::read_to_string(dir.join("Cargo.toml")).unwrap();
    assert!(cargo.contains("overflow-checks = true"), "{cargo}");
    let wrapper = std::fs::read_to_string(dir.join("swift/TextkitRs.swift")).unwrap();
    assert!(
        wrapper.contains(
            "public func parseScore(_ text: String, max limit: Int = 100) throws -> Int {"
        ),
        "{wrapper}"
    );
    assert!(!wrapper.contains("func applyTwice"), "{wrapper}");
    assert!(
        dir.join("swift/TextkitRsNative/module.modulemap").is_file(),
        "the wrapper's C module"
    );
    let refused = rust_anything::shadow::shadow(&dir, None)
        .unwrap_err()
        .to_string();
    assert!(refused.contains("no shadow module for Swift"), "{refused}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_target_records_diffs_and_gates() {
    if !common::have("swiftc") {
        return;
    }
    let dir = std::env::temp_dir().join(format!("rust-anything-swift-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let repo_copy =
        std::env::temp_dir().join(format!("rust-anything-swift-repo-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&repo_copy);
    std::fs::create_dir_all(repo_copy.join("Sources/TextKit")).unwrap();
    std::fs::copy(
        fixture().join("Package.swift"),
        repo_copy.join("Package.swift"),
    )
    .unwrap();
    std::fs::copy(
        fixture().join("Sources/TextKit/TextKit.swift"),
        repo_copy.join("Sources/TextKit/TextKit.swift"),
    )
    .unwrap();
    bridge::bridge(&options(&repo_copy, &dir, Vec::new())).unwrap();

    let inputs = dir.join("inputs.jsonl");
    std::fs::write(
        &inputs,
        "{\"fn\": \"addCounts\", \"args\": [9223372036854775807, 1]}\n\
         {\"fn\": \"addCounts\", \"args\": [2, 3]}\n\
         {\"fn\": \"visibleLength\", \"args\": [\"👍🏽\"]}\n\
         {\"fn\": \"visibleLength\", \"args\": [\"e\\u0301\"]}\n\
         {\"fn\": \"visibleLength\", \"args\": [\"🇹🇷 ok\"]}\n\
         {\"fn\": \"parseScore\", \"args\": [\"\", 100]}\n\
         {\"fn\": \"parseScore\", \"args\": [\"x1\", 100]}\n\
         {\"fn\": \"parseScore\", \"args\": [\"150\", 100]}\n\
         {\"fn\": \"parseScore\", \"args\": [\"+42\", 100]}\n\
         {\"fn\": \"average\", \"args\": [[]]}\n\
         {\"fn\": \"average\", \"args\": [[1.5, 2.5, 4]]}\n\
         {\"fn\": \"wordCounts\", \"args\": [\"To be or not to be\", [\"or\"]]}\n",
    )
    .unwrap();
    let recorded = harness::record(&RecordOptions {
        crate_dir: &dir,
        count: 20,
        inputs: Some(&inputs),
        module: None,
        resolve_from: None,
        node_args: &[],
        sandbox: false,
    })
    .unwrap();
    assert!(recorded.cases > 50, "{recorded:?}");
    let cases = std::fs::read_to_string(dir.join("cases.jsonl")).unwrap();
    for line in [
        r#"{"fn":"addCounts","args":[2,3],"ok":5}"#,
        r#"{"fn":"visibleLength","args":["👍🏽"],"ok":1}"#,
        "{\"fn\":\"visibleLength\",\"args\":[\"e\u{301}\"],\"ok\":1}",
        r#"{"fn":"visibleLength","args":["🇹🇷 ok"],"ok":4}"#,
        r#"{"fn":"parseScore","args":["",100],"error":"empty","error_type":"ScoreError"}"#,
        r#"{"fn":"parseScore","args":["x1",100],"error":"notANumber","error_type":"ScoreError"}"#,
        r#"{"fn":"parseScore","args":["150",100],"error":"outOfRange(150)","error_type":"ScoreError"}"#,
        r#"{"fn":"parseScore","args":["+42",100],"ok":42}"#,
        r#"{"fn":"average","args":[[]],"ok":null}"#,
        r#"{"fn":"average","args":[[1.5,2.5,4]],"ok":2.6666666666666665}"#,
        r#"{"fn":"wordCounts","args":["To be or not to be",["or"]],"ok":{"be":2,"not":1,"to":2}}"#,
    ] {
        assert!(cases.lines().any(|l| l == line), "{line}\n{cases}");
    }
    let trap = cases
        .lines()
        .find(|l| l.starts_with(r#"{"fn":"addCounts","args":[9223372036854775807,1]"#))
        .unwrap_or_else(|| panic!("the overflow is recorded\n{cases}"));
    assert!(trap.ends_with(r#""error_type":"trap"}"#), "{trap}");

    with_segmentation(&dir);
    port(&dir, PORT);
    let outcome = diff(&dir);
    assert_eq!(outcome.total, recorded.cases);
    assert_eq!(outcome.passed, outcome.total, "{:?}", outcome.mismatches);

    let gate = rust_anything::gate::gate(&dir, &[]).unwrap();
    assert!(gate.passed, "{:?}", gate.checks);
    // `gate` appends to `<repo>/rust/audit.jsonl`. The bridge above works on a copy, so the committed
    // fixture must still have no output folder of its own (issue #1059: a run used to add a tracked file
    // holding this machine's temp path).
    assert!(
        !fixture().join("rust").exists(),
        "the test wrote into the committed fixture: {}",
        fixture().display()
    );

    port(
        &dir,
        &PORT.replace("text.graphemes(true).count()", "text.chars().count()"),
    );
    let scalars = diff(&dir);
    assert!(scalars.failed > 0);
    assert!(
        scalars
            .mismatches
            .iter()
            .all(|m| m["fn"].as_str() == Some("visibleLength")),
        "{:?}",
        scalars.mismatches
    );

    port(&dir, &PORT.replace("Ok(a + b)", "Ok(a.wrapping_add(b))"));
    let wrapped = diff(&dir);
    assert!(wrapped.failed > 0);
    assert!(
        wrapped
            .mismatches
            .iter()
            .all(|m| m["fn"].as_str() == Some("addCounts")
                && m["expected"]["error_type"].as_str() == Some("trap")),
        "{:?}",
        wrapped.mismatches
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_array_of_optionals_records_its_left_out_items_as_nil() {
    if !common::have("swiftc") {
        return;
    }
    let root = common::Scratch::new(
        std::env::temp_dir().join(format!("rust-anything-swift-opts-{}", std::process::id())),
    );
    std::fs::create_dir_all(root.join("Sources/Opts")).unwrap();
    std::fs::write(
        root.join("Package.swift"),
        "// swift-tools-version:5.9\nimport PackageDescription\n\n\
         let package = Package(name: \"Opts\", targets: [.target(name: \"Opts\")])\n",
    )
    .unwrap();
    std::fs::write(
        root.join("Sources/Opts/Opts.swift"),
        "public func filled(_ xs: [Int?]) -> Int {\n    xs.compactMap { $0 }.count\n}\n",
    )
    .unwrap();
    let dir = root.join("rust/opts-rs");
    bridge::bridge(&bridge::Options {
        root: &root,
        unit: "Sources/Opts/Opts.swift",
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
    let inputs = root.join("inputs.jsonl");
    std::fs::write(
        &inputs,
        "{\"fn\": \"filled\", \"args\": [[1, {\"$undefined\": true}, 3]]}\n",
    )
    .unwrap();
    let recorded = harness::record(&RecordOptions {
        crate_dir: &dir,
        count: 30,
        inputs: Some(&inputs),
        module: None,
        resolve_from: None,
        node_args: &[],
        sandbox: false,
    })
    .unwrap();
    assert!(recorded.dropped.is_empty(), "{recorded:?}");
    let cases = std::fs::read_to_string(dir.join("cases.jsonl")).unwrap();
    let line = r#"{"fn":"filled","args":[[1,{"$undefined":true},3]],"ok":2}"#;
    assert!(cases.lines().any(|l| l == line), "{line}\n{cases}");
}

#[test]
fn inputs_out_of_a_small_integer_range_are_inapplicable_not_dropped() {
    if !common::have("swiftc") {
        return;
    }
    let root =
        std::env::temp_dir().join(format!("rust-anything-swift-uint8-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("Sources/Levels")).unwrap();
    std::fs::write(
        root.join("Package.swift"),
        "// swift-tools-version:5.9\nimport PackageDescription\n\n\
         let package = Package(name: \"Levels\", targets: [.target(name: \"Levels\")])\n",
    )
    .unwrap();
    std::fs::write(
        root.join("Sources/Levels/Levels.swift"),
        "public func louder(_ level: UInt8) -> UInt8 {\n    \
         return level == 255 ? 255 : level + 1\n}\n",
    )
    .unwrap();
    let dir = root.join("rust/levels");
    bridge::bridge(&bridge::Options {
        unit: "Sources/Levels/Levels.swift",
        name: Some("levels-rs".into()),
        ..options(&root, &dir, Vec::new())
    })
    .unwrap();
    let inputs = dir.join("inputs.jsonl");
    std::fs::write(
        &inputs,
        "{\"fn\": \"louder\", \"args\": [-7]}\n\
         {\"fn\": \"louder\", \"args\": [256]}\n\
         {\"fn\": \"louder\", \"args\": [3]}\n",
    )
    .unwrap();
    let recorded = harness::record(&RecordOptions {
        crate_dir: &dir,
        count: 5,
        inputs: Some(&inputs),
        module: None,
        resolve_from: None,
        node_args: &[],
        sandbox: false,
    })
    .unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert!(recorded.inapplicable >= 2, "{recorded:?}");
    assert!(recorded.dropped.is_empty(), "{recorded:?}");
    assert!(recorded.cases > 0, "{recorded:?}");
}

#[test]
fn a_swift_crate_is_benched_with_a_row_per_function() {
    // Issue #1052: `bench` used to refuse Swift outright.
    if !common::have("swiftc") {
        return;
    }
    let dir =
        std::env::temp_dir().join(format!("rust-anything-swift-bench-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    // Bridging reads the fixture; only `gate` writes into it, and this test does not gate.
    bridge::bridge(&options(&fixture(), &dir, Vec::new())).unwrap();
    with_segmentation(&dir);
    port(&dir, PORT);
    harness::record(&RecordOptions {
        crate_dir: &dir,
        count: 12,
        inputs: None,
        module: None,
        resolve_from: None,
        node_args: &[],
        sandbox: false,
    })
    .unwrap();
    harness::build(&dir).unwrap();
    let manifest = Manifest::load(&dir).unwrap();
    let rows = rust_anything::harness_swift::bench(&dir, &manifest, 20).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(!rows.is_empty(), "a row per function");
    for row in &rows {
        assert!(
            row.original_ns > 0.0,
            "{}: original time is positive",
            row.name
        );
        assert!(row.rust_ns > 0.0, "{}: port time is positive", row.name);
        // Each function reports its own case count: a slow case cannot starve a fast one.
        assert!(row.cases > 0, "{}: has cases", row.name);
    }
}
