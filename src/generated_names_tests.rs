use crate::bridge::{Kind, Manifest};
use crate::lang::Lang;
use crate::ts::exports::{ExportedFn, Param};

fn manifest(lang: Lang, kind: Kind, unit: &str, exports: Vec<ExportedFn>) -> Manifest {
    Manifest {
        schema: String::new(),
        root: std::path::PathBuf::new(),
        root_written: None,
        unit: unit.into(),
        language: lang,
        kind,
        crate_name: "demo-rs".into(),
        exports,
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
        proved: Vec::new(),
    }
}

fn export(name: &str, prototype: &str) -> ExportedFn {
    ExportedFn {
        name: name.into(),
        prototype: Some(prototype.into()),
        params: vec![Param {
            name: "text".into(),
            ts_type: "string".into(),
            ..Default::default()
        }],
        returns: "number".into(),
        ..Default::default()
    }
}

fn api(m: &Manifest) -> crate::codegen::PortApi {
    let mut api = crate::codegen::parse_port(&crate::codegen::port_rs(m));
    crate::bridge::match_export_names(m, &mut api);
    api
}

#[test]
fn go_driver_quotes_the_export_name() {
    let m = manifest(
        Lang::Go,
        Kind::Ffi,
        "calc/calc.go",
        vec![export("Count\"x", "func Count(text string) int")],
    );
    let d = crate::codegen_go::driver(&m, "example.com/calc");
    assert!(
        !d.contains("case \"Count\"x\":"),
        "unescaped name in driver.go:\n{d}"
    );
    assert!(d.contains(r#"case "Count\"x":"#), "{d}");
}

#[test]
fn php_wrapper_quotes_the_export_name() {
    let m = manifest(
        Lang::Php,
        Kind::Ffi,
        "src/Words.php",
        vec![export("count'x", "count(string $text)")],
    );
    let w = crate::codegen_php::wrapper(&m, &Default::default());
    assert!(
        !w.contains("call('count'x'"),
        "unescaped name in the PHP wrapper:\n{w}"
    );
    assert!(w.contains(r"call('count\'x'"), "{w}");
}

#[test]
fn csharp_wrapper_quotes_the_export_name() {
    let m = manifest(
        Lang::Csharp,
        Kind::Ffi,
        "Demo/Words.cs",
        vec![export("Count\"x", "public static int Count(string text)")],
    );
    let w = crate::codegen_csharp::wrapper(&m, &Default::default());
    assert!(
        !w.contains("(\"Count\"x\""),
        "unescaped name in the C# wrapper:\n{w}"
    );
    assert!(w.contains(r#"("Count\"x""#), "{w}");

    let mut printing = export("Count\"x", "public static int Count(string text)");
    printing.prints = true;
    let m = manifest(Lang::Csharp, Kind::Ffi, "Demo/Words.cs", vec![printing]);
    let w = crate::codegen_csharp::wrapper(&m, &Default::default());
    assert!(w.contains("Effects("), "{w}");
    assert!(
        !w.contains("Effects(\"Count\"x\""),
        "unescaped name in Effects:\n{w}"
    );
}

#[test]
fn swift_wrapper_quotes_the_export_name() {
    let m = manifest(
        Lang::Swift,
        Kind::Ffi,
        "Sources/Demo/Words.swift",
        vec![export(
            "count\"x",
            "public func count(_ text: String) -> Int",
        )],
    );
    let w = crate::codegen_swift::wrapper(&m).unwrap_or_else(|e| e);
    assert!(
        !w.contains("raCall(\"count\"x\""),
        "unescaped name in the Swift wrapper:\n{w}"
    );
    assert!(w.contains(r#"raCall("count\"x""#), "{w}");
}

#[test]
fn java_wrapper_quotes_the_export_name() {
    let m = manifest(
        Lang::Java,
        Kind::Ffi,
        "acme/Words.java",
        vec![export("count\"x", "public static int count(String text)")],
    );
    let all: String = crate::codegen_java::wrappers(&m, &api(&m))
        .into_iter()
        .map(|(_, text)| text)
        .collect();
    assert!(
        !all.contains("invoke(\"count\"x\""),
        "unescaped name in the Java wrapper:\n{all}"
    );
    assert!(all.contains(r#"invoke("count\"x""#), "{all}");
}

#[test]
fn cargo_toml_description_is_one_toml_string() {
    let unit = "src/a\"\nmarker = \"x\" #.ts";
    let m = manifest(
        Lang::Ts,
        Kind::Napi,
        unit,
        vec![export("count", "count(text)")],
    );
    let text = crate::codegen::cargo_toml(&m, &api(&m));
    let doc: toml_edit::DocumentMut = text.parse().expect("generated Cargo.toml parses");
    assert!(
        doc["package"].get("marker").is_none(),
        "the unit path added a key to [package]:\n{text}"
    );
    let description = doc["package"]["description"].as_str().unwrap_or_default();
    assert!(
        description.contains(unit),
        "description lost the unit path:\n{text}"
    );
}

#[test]
fn a_manifest_with_a_name_that_is_not_a_name_is_refused() {
    let dir = crate::app::temp_dir("manifest-names").unwrap();
    let good = manifest(
        Lang::Go,
        Kind::Ffi,
        "calc/calc.go",
        vec![export("Count", "func Count(text string) int")],
    );
    let text = serde_json::to_string(&good).unwrap();
    assert!(Manifest::parse(&text, &dir).is_ok());
    for (from, to) in [
        ("\"Count\"", r#""Count\"x""#),
        ("\"Count\"", r#""Count(a0) }\nfunc init() { x""#),
        ("\"text\"", r#""text\nx""#),
    ] {
        let bad = text.replacen(from, to, 1);
        assert_ne!(bad, text);
        let err = Manifest::parse(&bad, &dir).expect_err(&bad);
        assert!(format!("{err:#}").contains("invalid"), "{err:#}");
    }
    for name in [
        "Get-Thing",
        "empty?",
        "save!",
        "Words::count",
        "pkg.Count",
        "_x$1",
        "größe",
        "@ref",
        "`in`",
    ] {
        assert!(crate::bridge::plain_name(name), "{name}");
    }
    for name in [
        "",
        "@",
        "``",
        "`a`b`",
        "a b",
        "a\u{2028}b",
        "a#{b}",
        "a/*",
        "a\\b",
    ] {
        assert!(!crate::bridge::plain_name(name), "{name:?}");
    }
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_path_that_would_end_a_generated_comment_is_refused() {
    let dir = crate::app::temp_dir("manifest-paths").unwrap();
    let parse = |lang: Lang, unit: &str, file: &str| {
        let mut f = export("count", "count(text)");
        f.file = file.into();
        let m = manifest(lang, Kind::Ffi, unit, vec![f]);
        Manifest::parse(&serde_json::to_string(&m).unwrap(), &dir)
    };
    for good in [
        "src/words.php",
        "src/my file's \"x\" #1.php",
        "src/größe.php",
    ] {
        parse(Lang::Php, good, good).unwrap();
    }
    for bad in [
        "a\nsystem('x');.php",
        "a\r.php",
        "a\u{2028}b.php",
        "a*/b.php",
        "a\"\"\"b.py",
    ] {
        for (unit, file) in [(bad, "a.php"), ("a.php", bad)] {
            let err = format!("{:#}", parse(Lang::Php, unit, file).unwrap_err());
            assert!(err.contains("path"), "{err}");
        }
    }
    if cfg!(not(windows)) {
        assert!(parse(Lang::Java, "a\\u000ab.java", "a.java").is_err());
    }
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn every_cargo_toml_quotes_the_unit_path() {
    let unit = "src/a\" # b.x";
    for text in [
        crate::codegen_c::cargo_toml(&manifest(Lang::C, Kind::CAbi, unit, vec![])),
        crate::codegen_ffi::cargo_toml(&manifest(Lang::Go, Kind::Ffi, unit, vec![])),
        crate::codegen_ruby::cargo_toml(&manifest(Lang::Ruby, Kind::Ffi, unit, vec![])),
    ] {
        let doc: toml_edit::DocumentMut = text.parse().expect("generated Cargo.toml parses");
        let description = doc["package"]["description"].as_str().unwrap();
        assert!(description.contains(unit), "{text}");
    }
}
