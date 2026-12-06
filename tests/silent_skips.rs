//! A file that cannot be read cleanly must show up in `analyze` and stop `bridge`, not shorten the
//! export list or make the unit look ready.

use rust_anything::analyze::{Status, analyze};
use rust_anything::bridge;
use rust_anything::lang::Lang;

fn folder(name: &str, files: &[(&str, &[u8])]) -> std::path::PathBuf {
    let root =
        std::env::temp_dir().join(format!("rust-anything-skips-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    for (path, bytes) in files {
        let full = root.join(path);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, bytes).unwrap();
    }
    root
}

fn options<'a>(root: &'a std::path::Path, unit: &'a str, force: bool) -> bridge::Options<'a> {
    bridge::Options {
        root,
        unit,
        kind: None,
        out: Some(root.join("port")),
        name: Some("sample-rs".into()),
        force,
        keep: Vec::new(),
        lang: Some(Lang::Python),
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    }
}

#[test]
fn bridge_refuses_a_unit_with_a_syntax_error_unless_forced() {
    let root = folder(
        "py-error",
        &[(
            "m.py",
            b"def ident(x: int) -> int:\n    return x\n\ndef broken(x: int -> int:\n    return x\n\ndef after(s: str) -> str:\n    return s\n",
        )],
    );
    let err = bridge::bridge(&options(&root, "m.py", false))
        .unwrap_err()
        .to_string();
    assert!(err.contains("parse error"), "{err}");
    assert!(err.contains("--force"), "{err}");
    let out = bridge::bridge(&options(&root, "m.py", true)).unwrap();
    assert!(
        out.notes.iter().any(|n| n.contains("parse error")),
        "{:?}",
        out.notes
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn analyze_reads_a_latin_1_file_and_says_it_was_not_utf_8() {
    // `eval` is dynamic code: the unit used to be an empty, ready one when its file was skipped.
    let root = folder(
        "latin1",
        &[
            ("package.json", b"{\"name\":\"p\"}"),
            (
                "src/u/latin1.js",
                b"// caf\xe9\nexport function run(s) { return eval(s) }\n",
            ),
            ("src/v/ok.js", b"export function ok(n) { return n + 1 }\n"),
        ],
    );
    let report = analyze(&root).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    let u = report.units.iter().find(|u| u.id == "src/u/").unwrap();
    assert_ne!(u.status, Status::Ready, "{u:?}");
    assert!(u.parse_errors > 0, "{u:?}");
    assert!(u.loc > 0, "the file was read, not skipped: {u:?}");
    assert!(
        report
            .warnings
            .iter()
            .any(|w| w.contains("not valid UTF-8")),
        "{:?}",
        report.warnings
    );
}

#[test]
fn one_not_utf_8_file_is_one_file_and_says_what_holds_for_a_unit_that_has_it() {
    // The note read "results for their units are partial" for a single file, and a file that is a
    // test is in no unit at all: one file is one file, and the note may only speak about the units
    // that do hold one.
    let one = folder(
        "utf8-one",
        &[
            ("package.json", b"{\"name\":\"p\"}"),
            (
                "src/u/latin1.js",
                b"// caf\xe9\nexport function run(s) { return eval(s) }\n",
            ),
        ],
    );
    let report = analyze(&one).unwrap();
    let _ = std::fs::remove_dir_all(&one);
    let note = report
        .warnings
        .iter()
        .find(|w| w.contains("not valid UTF-8"))
        .unwrap_or_else(|| panic!("no not-UTF-8 note: {:?}", report.warnings));
    assert!(note.starts_with("1 source file is"), "{note}");
    assert!(!note.contains("their units"), "{note}");
    assert!(
        note.contains("units that hold one have partial results"),
        "{note}"
    );
    assert!(note.contains("Save it as UTF-8 to analyze it"), "{note}");

    // Two files still read as files, and a folder with none says nothing.
    let two = folder(
        "utf8-two",
        &[
            ("package.json", b"{\"name\":\"p\"}"),
            (
                "src/u/latin1.js",
                b"// caf\xe9\nexport function run(s) { return eval(s) }\n",
            ),
            (
                "src/v/latin2.js",
                b"// na\xefve\nexport function go(s) { return s }\n",
            ),
        ],
    );
    let plural = analyze(&two).unwrap();
    let _ = std::fs::remove_dir_all(&two);
    let both = plural
        .warnings
        .iter()
        .find(|w| w.contains("not valid UTF-8"))
        .unwrap_or_else(|| panic!("no not-UTF-8 note: {:?}", plural.warnings));
    assert!(both.starts_with("2 source files are"), "{both}");
    assert!(
        both.contains("Save them as UTF-8 to analyze them"),
        "{both}"
    );
    let clean = folder(
        "utf8-none",
        &[
            ("package.json", b"{\"name\":\"p\"}"),
            (
                "src/u/plain.js",
                b"// cafe\nexport function run(s) { return eval(s) }\n",
            ),
        ],
    );
    let quiet = analyze(&clean).unwrap();
    let _ = std::fs::remove_dir_all(&clean);
    assert!(
        !quiet.warnings.iter().any(|w| w.contains("not valid UTF-8")),
        "{:?}",
        quiet.warnings
    );
}

#[test]
fn files_scanned_on_many_threads_keep_their_order_and_their_not_utf_8_flag() {
    // Enough files for every scan thread to take several; each imports the one before it, so a
    // result stored under the wrong file changes the waves, and only the odd file is Latin-1.
    let mut files: Vec<(String, Vec<u8>)> =
        vec![("package.json".into(), b"{\"name\":\"p\"}".to_vec())];
    for i in 0..120 {
        let import = if i == 0 {
            String::new()
        } else {
            format!("import {{ f{} }} from './m{:03}.js'\n", i - 1, i - 1)
        };
        let mut body =
            format!("{import}export function f{i}(n) {{ return n + {i} }}\n").into_bytes();
        if i == 77 {
            body.splice(0..0, b"// caf\xe9\n".iter().copied());
        }
        files.push((format!("src/m{i:03}.js"), body));
    }
    let listed: Vec<(&str, &[u8])> = files
        .iter()
        .map(|(p, b)| (p.as_str(), b.as_slice()))
        .collect();
    let root = folder("order", &listed);
    let first = analyze(&root).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    let flagged: Vec<&str> = first
        .units
        .iter()
        .filter(|u| u.parse_errors > 0)
        .map(|u| u.id.as_str())
        .collect();
    assert_eq!(flagged, ["src/m077.js"]);
    let wave = |id: &str| first.units.iter().find(|u| u.id == id).unwrap().wave;
    assert_eq!(wave("src/m000.js"), 0);
    assert_eq!(wave("src/m119.js"), 119);
}

#[test]
fn analyze_decodes_a_utf_16_file_with_a_byte_order_mark() {
    let mut text = vec![0xff, 0xfe];
    for unit in "export function run(s) { return eval(s) }\n".encode_utf16() {
        text.extend(unit.to_le_bytes());
    }
    let root = folder(
        "utf16",
        &[("package.json", b"{\"name\":\"p\"}"), ("src/u/a.js", &text)],
    );
    let report = analyze(&root).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    let u = report.units.iter().find(|u| u.id == "src/u/").unwrap();
    assert!(
        u.risks
            .iter()
            .any(|r| r.risk == rust_anything::risks::Risk::DynamicCode),
        "{u:?}"
    );
}

#[test]
fn a_utf_16_file_cut_in_the_middle_of_a_code_unit_is_flagged() {
    let mut text = vec![0xff, 0xfe];
    for unit in "def run(s):\n    return s\n".encode_utf16() {
        text.extend(unit.to_le_bytes());
    }
    let whole = folder("utf16-whole", &[("m.py", &text)]);
    let mut cut = text.clone();
    cut.push(b'x');
    let broken = folder("utf16-cut", &[("m.py", &cut)]);
    let read = |root: &std::path::Path| rust_anything::analyze::read_source(&root.join("m.py"));
    let (_, whole_flag) = read(&whole).unwrap();
    let (_, cut_flag) = read(&broken).unwrap();
    let _ = std::fs::remove_dir_all(&whole);
    let _ = std::fs::remove_dir_all(&broken);
    assert!(!whole_flag, "an even-length UTF-16 file is read as it is");
    assert!(cut_flag, "a trailing odd byte is a lossy read");
}

#[test]
fn one_file_of_a_unit_is_judged_by_its_own_syntax() {
    let root = folder(
        "one-file",
        &[
            ("pkg/good.py", b"def ident(x: int) -> int:\n    return x\n"),
            ("pkg/bad.py", b"def broken(x: int -> int:\n    return x\n"),
        ],
    );
    let good = bridge::bridge(&options(&root, "pkg/good.py", false));
    let bad = bridge::bridge(&options(&root, "pkg/bad.py", false));
    let _ = std::fs::remove_dir_all(&root);
    assert!(good.is_ok(), "the good file bridges on its own: {good:?}");
    let err = bad.unwrap_err().to_string();
    assert!(err.contains("parse error"), "{err}");
}
