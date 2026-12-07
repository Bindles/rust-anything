mod common;

use rust_anything::{bridge, codegen_ruby, harness};

#[test]
fn ruby_recording_fails_on_unencodable_results_and_preserves_cases() {
    if !common::have_ruby_3() {
        return;
    }

    let root =
        std::env::temp_dir().join(format!("rust-anything-ruby-record-{}", std::process::id()));
    let lib = root.join("lib");
    std::fs::create_dir_all(&lib).unwrap();
    std::fs::write(root.join("textkit.gemspec"), "").unwrap();
    let source = lib.join("textkit.rb");
    std::fs::write(
        &source,
        "module Textkit\n  def self.value(s)\n    s\n  end\nend\n",
    )
    .unwrap();
    let port = root.join("port");
    bridge::bridge(&bridge::Options {
        root: &root,
        unit: "lib/textkit.rb",
        kind: None,
        out: Some(port.clone()),
        name: None,
        force: false,
        keep: Vec::new(),
        lang: Some(rust_anything::lang::Lang::Ruby),
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    })
    .unwrap();
    let opts = harness::RecordOptions {
        crate_dir: &port,
        count: 2,
        inputs: None,
        module: None,
        resolve_from: None,
        node_args: &[],
        sandbox: false,
    };
    let first = harness::record(&opts).unwrap();
    assert!(first.cases > 0);
    let original = std::fs::read(&first.path).unwrap();
    assert_eq!(first.errors, 0, "{}", String::from_utf8_lossy(&original));
    std::fs::write(
        &source,
        "module Textkit\n  def self.value(s)\n    [255].pack('C').force_encoding('UTF-8')\n  end\nend\n",
    )
    .unwrap();
    let result = harness::record(&opts);
    let retained = std::fs::read(&first.path).unwrap();
    std::fs::remove_dir_all(root).unwrap();

    let err = result.unwrap_err();
    assert!(
        format!("{err:#}").contains("cannot encode recorded result"),
        "{err:#}"
    );
    assert_eq!(retained, original);
}

#[test]
fn ruby_diff_reports_missing_wrapper_target_even_if_the_error_type_matches() {
    if !common::have("ruby") {
        return;
    }

    let root = std::env::temp_dir().join(format!("rust-anything-ruby-diff-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let targets = root.join("targets.json");
    let cases = root.join("cases.jsonl");
    let summary = root.join("diff.json");
    std::fs::write(&targets, "{}").unwrap();
    std::fs::write(
        &cases,
        r#"{"fn":"removed","args":[],"error":"missing key","error_type":"KeyError"}"#,
    )
    .unwrap();

    let output = std::process::Command::new("ruby")
        .arg("-e")
        .arg(codegen_ruby::driver())
        .arg("diff")
        .arg(targets)
        .arg(cases)
        .arg(&summary)
        .arg("0")
        .env("RUST_ANYTHING_WRAPPER", root.join("wrapper.rb"))
        .output()
        .unwrap();
    let report = std::fs::read(&summary);
    std::fs::remove_dir_all(root).unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&report.unwrap()).unwrap();
    assert_eq!(report["total"], 1);
    assert_eq!(report["passed"], 0);
    assert_eq!(report["failed"], 1);
    assert_eq!(report["mismatches"][0]["fn"], "removed");
    assert_eq!(report["mismatches"][0]["actual"]["error_type"], "KeyError");
}

#[test]
fn ruby_records_nil_for_a_required_nilable_parameter() {
    if !common::have_ruby_3() {
        return;
    }

    let root = common::Scratch::new(
        std::env::temp_dir().join(format!("rust-anything-ruby-nilable-{}", std::process::id())),
    );
    let lib = root.join("lib");
    std::fs::create_dir_all(&lib).unwrap();
    std::fs::write(
        lib.join("pick.rb"),
        "module Pick\n  # @param x [Integer, nil]\n  # @param add [Integer]\n  # @return [Integer]\n  \
         def self.or_zero(x, add = 0)\n    (x || 0) + add\n  end\nend\n",
    )
    .unwrap();
    let port = root.join("port");
    bridge::bridge(&bridge::Options {
        root: &root,
        unit: "lib/pick.rb",
        kind: None,
        out: Some(port.clone()),
        name: None,
        force: false,
        keep: Vec::new(),
        lang: Some(rust_anything::lang::Lang::Ruby),
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    })
    .unwrap();
    let inputs = root.join("inputs.jsonl");
    std::fs::write(
        &inputs,
        "{\"fn\": \"or_zero\", \"args\": [{\"$undefined\": true}]}\n\
         {\"fn\": \"or_zero\", \"args\": [{\"$undefined\": true}, {\"$undefined\": true}]}\n\
         {\"fn\": \"or_zero\", \"args\": [{\"$undefined\": true}, 2]}\n",
    )
    .unwrap();
    let recorded = harness::record(&harness::RecordOptions {
        crate_dir: &port,
        count: 0,
        inputs: Some(&inputs),
        module: None,
        resolve_from: None,
        node_args: &[],
        sandbox: false,
    })
    .unwrap();
    let cases = std::fs::read_to_string(&recorded.path)
        .unwrap()
        .replace(r#","post":true"#, "");
    assert_eq!((recorded.cases, recorded.errors), (3, 0), "{cases}");
    for line in [
        r#"{"fn":"or_zero","args":[{"$undefined":true}],"ok":0}"#,
        r#"{"fn":"or_zero","args":[{"$undefined":true},{"$undefined":true}],"ok":0}"#,
        r#"{"fn":"or_zero","args":[{"$undefined":true},2],"ok":2}"#,
    ] {
        assert!(cases.contains(line), "{line}\n{cases}");
    }
}

/// Bridges `lib/store.rb` (written from `source`), records the original, ports `bodies` (Rust
/// name, body) into the stubs, builds the magnus extension and diffs it. The recording is read
/// back before the port replaces anything, so its `fn` names are the ones the original was
/// recorded under.
fn record_port_and_diff(
    tag: &str,
    source: &str,
    bodies: &[(&str, &str)],
) -> (
    common::Scratch,
    String,
    harness::DiffOutcome,
    harness::FunctionCounts,
) {
    let root = common::Scratch::new(
        std::env::temp_dir().join(format!("rust-anything-ruby-{tag}-{}", std::process::id())),
    );
    std::fs::create_dir_all(root.join("lib")).unwrap();
    std::fs::write(root.join("store.gemspec"), "").unwrap();
    std::fs::write(root.join("lib/store.rb"), source).unwrap();
    let port = root.join("port");
    bridge::bridge(&bridge::Options {
        root: &root,
        unit: "lib/store.rb",
        kind: None,
        out: Some(port.clone()),
        // Its own package name: two of these build at once (`docs/pitfalls.md`).
        name: Some(format!("store-{tag}-rs")),
        force: false,
        keep: Vec::new(),
        lang: Some(rust_anything::lang::Lang::Ruby),
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    })
    .unwrap();
    let recorded = harness::record(&harness::RecordOptions {
        crate_dir: &port,
        count: 30,
        inputs: None,
        module: None,
        resolve_from: None,
        node_args: &[],
        sandbox: false,
    })
    .unwrap();
    assert!(recorded.cases > 0, "{recorded:?}");
    let cases = std::fs::read_to_string(&recorded.path).unwrap();
    assert_eq!(recorded.errors, 0, "{cases}");
    let mut text = std::fs::read_to_string(port.join("src/port.rs")).unwrap();
    for (name, body) in bodies {
        let stub = format!("unimplemented!(\"port `{name}` from lib/store.rb\")");
        assert!(text.contains(&stub), "{stub} not in\n{text}");
        text = text.replace(&stub, body);
    }
    std::fs::write(port.join("src/port.rs"), &text).unwrap();
    // The bindings register one function per signature in the port, so regenerate them first.
    bridge::refresh(&port).unwrap();
    harness::build(&port).unwrap();
    let (outcome, counts) = harness::diff_full_with_counts(&harness::DiffOptions {
        crate_dir: &port,
        module: None,
        ignore_key_order: false,
        float_tolerance: None,
        node_args: &[],
    })
    .unwrap();
    (root, cases, outcome, counts)
}

/// Every name the recording holds was compared, and matched.
fn assert_names_match(counts: &harness::FunctionCounts, names: &[&str]) {
    for name in names {
        let (passed, total) = counts
            .get(*name)
            .copied()
            .unwrap_or_else(|| panic!("{name} not in {counts:?}"));
        assert!(total > 0 && passed == total, "{name}: {passed}/{total}");
    }
}

#[test]
fn ruby_records_and_diffs_bang_and_predicate_names() {
    if cfg!(windows) {
        eprintln!(
            "skipped: RubyInstaller's Ruby is built with MinGW, and an MSVC Rust extension cannot load into it"
        );
        return;
    }
    if !common::have_ruby_3() {
        return;
    }
    let (root, cases, diff, counts) =
        record_port_and_diff("names", &common::store_rb(false), &common::store_ports());
    // The original was recorded under its own names, so the driver calls `Store.save!` and
    // `Store.empty?` by them, and the wrapper's `public_send` reaches the extension's registration.
    for name in ["save", "save!", "save_extra", "empty", "empty?"] {
        assert!(
            cases.contains(&format!(r#""fn":"{name}""#)),
            "{name}\n{cases}"
        );
    }
    assert_eq!(diff.failed, 0, "{:#?}", diff.mismatches);
    assert_eq!(diff.passed, diff.total, "{diff:?}");
    assert_names_match(&counts, &["save", "save!", "save_extra", "empty", "empty?"]);
    let _ = std::fs::remove_dir_all(&root.0);
}

#[test]
fn ruby_records_and_diffs_a_private_class_method_fixture() {
    if cfg!(windows) {
        eprintln!(
            "skipped: RubyInstaller's Ruby is built with MinGW, and an MSVC Rust extension cannot load into it"
        );
        return;
    }
    if !common::have_ruby_3() {
        return;
    }
    let bodies: Vec<(&str, &str)> = common::store_ports()
        .into_iter()
        .filter(|(name, _)| *name != "save_bang")
        .collect();
    let (root, cases, diff, counts) =
        record_port_and_diff("private", &common::store_rb(true), &bodies);
    // Nothing is recorded for the hidden method, and the extension has no registration for it.
    assert!(!cases.contains(r#""fn":"save!""#), "{cases}");
    for name in ["save", "save_extra", "empty", "empty?"] {
        assert!(
            cases.contains(&format!(r#""fn":"{name}""#)),
            "{name}\n{cases}"
        );
    }
    assert!(!counts.contains_key("save!"), "{counts:?}");
    assert_eq!(diff.failed, 0, "{:#?}", diff.mismatches);
    assert_eq!(diff.passed, diff.total, "{diff:?}");
    assert_names_match(&counts, &["save", "save_extra", "empty", "empty?"]);
    let _ = std::fs::remove_dir_all(&root.0);
}
