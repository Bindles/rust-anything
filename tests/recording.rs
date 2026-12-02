//! `record` fingerprints the original, so a recording made before the original changed is
//! reported as stale instead of passing against old behavior.

mod common;

use rust_anything::bridge::Manifest;
use rust_anything::recording;
use std::process::Command;

#[test]
fn a_changed_original_makes_the_recording_stale() {
    if !common::have("python3") {
        return;
    }
    let root = std::env::temp_dir().join(format!("rust-anything-stale-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(
        root.join("pyproject.toml"),
        "[project]\nname = \"twice\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    std::fs::write(
        root.join("twice.py"),
        "def twice(n: int) -> int:\n    return n * 2\n",
    )
    .unwrap();
    let crate_dir = root.join("port");
    let run = |args: &[&std::ffi::OsStr]| {
        let out = common::cli().args(args).output().unwrap();
        assert!(out.status.success(), "{out:?}");
    };
    run(&[
        "bridge".as_ref(),
        root.as_os_str(),
        "twice.py".as_ref(),
        "--out".as_ref(),
        crate_dir.as_os_str(),
    ]);
    run(&["record".as_ref(), crate_dir.as_os_str()]);
    let manifest = Manifest::load(&crate_dir).unwrap();
    assert!(crate_dir.join(recording::RECORDED_FROM).is_file());
    let fresh = recording::stale(&crate_dir, &manifest);
    std::fs::write(
        root.join("twice.py"),
        "def twice(n: int) -> int:\n    return n + n\n",
    )
    .unwrap();
    let changed = recording::stale(&crate_dir, &manifest);
    std::fs::remove_dir_all(&root).unwrap();
    assert_eq!(fresh, None);
    assert!(changed.is_some_and(|why| why.contains("twice.py changed")));
}

fn project(name: &str, files: &[(&str, &str)]) -> std::path::PathBuf {
    let root = std::env::temp_dir().join(format!(
        "rust-anything-from-tests-{name}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    for (path, text) in files {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    root
}

/// Bridges `unit`, records with `--from-tests -- <test>`, and returns what `record` printed and
/// the captured inputs.
fn from_tests(root: &std::path::Path, unit: &str, test: &[&str]) -> (String, String) {
    let crate_dir = root.join("port");
    let bridged = common::cli()
        .arg("bridge")
        .arg(root)
        .arg(unit)
        .arg("--out")
        .arg(&crate_dir)
        .output()
        .unwrap();
    assert!(bridged.status.success(), "{bridged:?}");
    let recorded = common::cli()
        .arg("record")
        .arg(&crate_dir)
        .args(["--count", "5", "--from-tests", "--"])
        .args(test)
        .output()
        .unwrap();
    assert!(recorded.status.success(), "{recorded:?}");
    (
        String::from_utf8_lossy(&recorded.stdout).into_owned(),
        std::fs::read_to_string(crate_dir.join("test-inputs.jsonl")).unwrap(),
    )
}

#[test]
fn records_the_calls_a_python_test_suite_makes() {
    if !common::have("python3") {
        return;
    }
    let root = project(
        "py",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"twice\"\nversion = \"0.1.0\"\n",
            ),
            (
                "twice.py",
                "def twice(n: float) -> float:\n    return n * 2\n",
            ),
            (
                "test_twice.py",
                "import math\nimport unittest\nfrom twice import twice\n\n\
                 class T(unittest.TestCase):\n    def test_it(self):\n        \
                 self.assertEqual(twice(21), 42)\n        self.assertEqual(twice(n=1.5), 3.0)\n        \
                 self.assertTrue(math.isnan(twice(float('nan'))))\n",
            ),
        ],
    );
    let (printed, inputs) = from_tests(&root, "twice.py", &["python3", "-m", "unittest"]);
    std::fs::remove_dir_all(&root).unwrap();
    assert!(printed.contains("Captured 3 calls"), "{printed}");
    assert!(
        inputs.contains(r#"{"fn": "twice", "args": [21]}"#),
        "{inputs}"
    );
    assert!(inputs.contains(r#""args": [1.5]"#), "{inputs}");
    assert!(inputs.contains(r#"{"$num": "NaN"}"#), "{inputs}");
}

#[test]
fn records_python_test_calls_that_pass_arguments_by_keyword() {
    if !common::have("python3") {
        return;
    }
    let root = project(
        "py-kw",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"shape\"\nversion = \"0.1.0\"\n",
            ),
            (
                "shape.py",
                "def scale(n: float, *, by: float = 2.0) -> float:\n    return n * by\n\n\n\
                 def pad(s: str, width: int = 4, fill: str = ' ') -> str:\n    return s.ljust(width, fill)\n",
            ),
            (
                "test_shape.py",
                "import unittest\nfrom shape import pad, scale\n\n\
                 class T(unittest.TestCase):\n    def test_it(self):\n        \
                 self.assertEqual(scale(3), 6)\n        self.assertEqual(scale(3, by=10), 30)\n        \
                 self.assertEqual(pad('a', fill='*'), 'a***')\n",
            ),
        ],
    );
    let (printed, inputs) = from_tests(&root, "shape.py", &["python3", "-m", "unittest"]);
    let cases = std::fs::read_to_string(root.join("port").join("cases.jsonl")).unwrap();
    std::fs::remove_dir_all(&root).unwrap();
    // The original ran with the keyword arguments when the cases were recorded.
    assert!(
        cases.contains(r#""args": [3], "kwargs": {"by": 10}, "ok": 30"#),
        "{cases}"
    );
    assert!(
        cases.contains(r#""args": ["a"], "kwargs": {"fill": "*"}, "ok": "a***""#),
        "{cases}"
    );
    // A keyword-only argument, and one passed by name after a skipped default.
    assert!(printed.contains("Captured 3 calls"), "{printed}");
    assert!(
        inputs.contains(r#"{"fn": "scale", "args": [3], "kwargs": {"by": 10}}"#),
        "{inputs}"
    );
    assert!(
        inputs.contains(r#"{"fn": "pad", "args": ["a"], "kwargs": {"fill": "*"}}"#),
        "{inputs}"
    );
}

#[test]
fn diff_replays_python_keyword_arguments_by_their_binding_names() {
    if !common::have("python3") {
        return;
    }
    let root = project(
        "py-kw-diff",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"shape\"\nversion = \"0.1.0\"\n",
            ),
            (
                "shape.py",
                "def scale(n: float, *, scaleBy: float = 2.0) -> float:\n    return n * scaleBy\n\n\n\
                 def pad(s: str, width: int = 4, fill: str = ' ') -> str:\n    return s.ljust(width, fill)\n",
            ),
            (
                "test_shape.py",
                "import unittest\nfrom shape import pad, scale\n\n\
                 class T(unittest.TestCase):\n    def test_it(self):\n        \
                 self.assertEqual(scale(3, scaleBy=10), 30)\n        \
                 self.assertEqual(pad('a'), 'a   ')\n        self.assertEqual(pad('a', fill='*'), 'a***')\n",
            ),
        ],
    );
    let (printed, _) = from_tests(&root, "shape.py", &["python3", "-m", "unittest"]);
    assert!(printed.contains("Captured 3 calls"), "{printed}");
    let crate_dir = root.join("port");
    let lib = std::fs::read_to_string(crate_dir.join("src/lib.rs")).unwrap();
    // The bindings name the parameter in snake_case.
    assert!(lib.contains("signature = (n, *, scale_by="), "{lib}");
    // A pure-Python stand-in for the built package, with the bindings' parameter names: `scale`
    // is right, and `pad` ignores a `fill` of `*`.
    let manifest = Manifest::load(&crate_dir).unwrap();
    let package = crate_dir.join("python").join(manifest.lib_name());
    std::fs::create_dir_all(&package).unwrap();
    // An empty file marks the crate as built, which `diff` checks before it starts python.
    let native = if cfg!(windows) {
        "_native.pyd"
    } else {
        "_native.abi3.so"
    };
    std::fs::write(package.join(native), "").unwrap();
    std::fs::write(
        package.join("__init__.py"),
        "def scale(n, *, scale_by=2.0):\n    return n * scale_by\n\n\n\
         def pad(s, width=4, fill=' '):\n    return s.ljust(width, ' ' if fill == '*' else fill)\n",
    )
    .unwrap();
    let outcome = rust_anything::harness::diff(&rust_anything::harness::DiffOptions {
        crate_dir: &crate_dir,
        module: None,
        ignore_key_order: false,
        float_tolerance: None,
        node_args: &[],
    })
    .unwrap();
    // A known difference for `pad('a')` does not explain `pad('a', fill='*')`.
    let known = [serde_json::json!({
        "fn": "pad", "args": ["a"], "actual": {"ok": "a   "}, "reason": "x"
    })];
    let (failed, mismatches) = (outcome.failed, outcome.mismatches.clone());
    let accepted = recording::apply_known(outcome, &known);
    std::fs::remove_dir_all(&root).unwrap();
    // `scaleBy=10` reached the bindings as `scale_by=10`.
    assert_eq!(failed, 1, "{mismatches:?}");
    // The mismatch shows the keyword argument, as Ruby's do.
    assert_eq!(mismatches[0]["fn"], "pad");
    assert_eq!(
        mismatches[0]["args"],
        serde_json::json!(["a", {"fill": "*"}])
    );
    assert_eq!((accepted.failed, accepted.accepted), (1, 0));
}

#[test]
fn records_the_calls_a_js_test_suite_makes_and_restores_the_source() {
    if !common::have("node") {
        return;
    }
    let source = "export function label(n: number): string {\n  return `${n}u`;\n}\n\nexport const unwrapped = (s: string): string => s;\n";
    let root = project(
        "ts",
        &[
            (
                "package.json",
                r#"{"name":"label","version":"0.1.0","type":"module"}"#,
            ),
            ("src/label.ts", source),
            (
                "test.ts",
                "import { label, unwrapped } from './src/label.ts'\nif (label(-0) !== '0u' || label(7) !== '7u' || unwrapped('a') !== 'a') process.exit(1)\n",
            ),
        ],
    );
    let (printed, inputs) = from_tests(&root, "src/label.ts", &["node", "test.ts"]);
    let after = std::fs::read_to_string(root.join("src/label.ts")).unwrap();
    let backups = std::fs::read_dir(root.join("src")).unwrap().count();
    std::fs::remove_dir_all(&root).unwrap();
    assert_eq!(after, source);
    assert_eq!(backups, 1);
    assert!(
        printed.contains("Captured 2 calls from the tests:"),
        "{printed}"
    );
    assert!(printed.contains("not captured: unwrapped"), "{printed}");
    assert!(
        inputs.contains(r#"{"fn":"label","args":[{"$num":"-0"}]}"#),
        "{inputs}"
    );
    assert!(inputs.contains(r#"{"fn":"label","args":[7]}"#), "{inputs}");
}

#[test]
fn js_test_calls_are_captured_with_the_codec_record_uses() {
    if !common::have("node") {
        return;
    }
    let root = project(
        "ts-codec",
        &[
            (
                "package.json",
                r#"{"name":"bin","version":"0.1.0","type":"module"}"#,
            ),
            (
                "src/bin.ts",
                "export function hex(b: Buffer): string {\n  return b.toString('hex')\n}\n\n\
                 export function total(xs: Float64Array): number {\n  let s = 0\n  for (const x of xs) s += x\n  return s\n}\n\n\
                 export function tag(o: { $date: string }): string {\n  return typeof o.$date\n}\n\n\
                 export function hole(xs: (number | undefined)[]): boolean {\n  return xs[1] === undefined\n}\n\n\
                 export function enc(s: string): string {\n  return s + '!'\n}\n\n\
                 export function looksLikeMarker(s: string): string {\n  return s + '?'\n}\n\n\
                 export function kind(v: unknown): string {\n  return Object.prototype.toString.call(v)\n}\n\n\
                 export function Buffer(s: string): string {\n  return s + '#'\n}\n",
            ),
            (
                "test.ts",
                "import { hex, total, tag, hole, enc, looksLikeMarker, kind, Buffer as B } from './src/bin.ts'\n\
                 class Sub extends Float64Array {}\n\
                 class Tagged extends Float64Array { get [Symbol.toStringTag]() { return 'Tagged' } }\n\
                 class T { a = 1; toJSON() { return 1 } }\n\
                 const cyclic: any = {}\ncyclic.self = cyclic\n\
                 if (hex(Buffer.from('hi')) !== '6869') process.exit(1)\n\
                 if (total(new Float64Array([1.5, 2])) !== 3.5) process.exit(1)\n\
                 if (total(new Sub([1, 2])) !== 3 || total(new Tagged([2, 2])) !== 4) process.exit(1)\n\
                 if (B('c') !== 'c#') process.exit(1)\n\
                 if (tag({ $date: 'x' }) !== 'string') process.exit(1)\n\
                 if (!hole([1, , 3])) process.exit(1)\n\
                 if (enc('a') !== 'a!' || looksLikeMarker('b') !== 'b?') process.exit(1)\n\
                 for (const v of [() => 1, Symbol('s'), cyclic, /a/, new Error('e'), { r: /a/ },\n\
                   new URL('https://example.com/'), new ArrayBuffer(2), new String('s'), new T()]) kind(v)\n\
                 if (kind([0]) !== '[object Array]') process.exit(1)\n",
            ),
        ],
    );
    let (printed, inputs) = from_tests(&root, "src/bin.ts", &["node", "test.ts"]);
    // What `record` adds besides the result (`post`: the call changed and printed nothing) is
    // not what this test is about.
    let cases = std::fs::read_to_string(root.join("port").join("cases.jsonl"))
        .unwrap()
        .replace(r#","post":true"#, "");
    std::fs::remove_dir_all(&root).unwrap();
    // Values `dec` cannot give back (a function, symbol, cycle, RegExp, Error, URL, ArrayBuffer,
    // boxed string, or anything with `toJSON`, also nested) leave their call out; functions of
    // the unit named like the codec's `enc` and `looksLikeMarker` are still wrapped, and one
    // named `Buffer` does not stop the codec from telling a `Buffer`.
    assert!(printed.contains("Captured 10 calls"), "{printed}\n{inputs}");
    assert_eq!(inputs.matches(r#"{"fn":"kind""#).count(), 1, "{inputs}");
    // Replayed through `dec`, each captured input gives the original what the test passed.
    for line in [
        r#"{"fn":"hex","args":[{"$buffer":[104,105]}],"ok":"6869"}"#,
        r#"{"fn":"total","args":[{"$typed":{"kind":"Float64Array","values":[1.5,2]}}],"ok":3.5}"#,
        r#"{"fn":"total","args":[{"$typed":{"kind":"Float64Array","values":[1,2]}}],"ok":3}"#,
        r#"{"fn":"total","args":[{"$typed":{"kind":"Float64Array","values":[2,2]}}],"ok":4}"#,
        r#"{"fn":"Buffer","args":["c"],"ok":"c#"}"#,
        r#"{"fn":"tag","args":[{"$object":{"$date":"x"}}],"ok":"string"}"#,
        r#"{"fn":"hole","args":[[1,{"$undefined":true},3]],"ok":true}"#,
        r#"{"fn":"enc","args":["a"],"ok":"a!"}"#,
        r#"{"fn":"looksLikeMarker","args":["b"],"ok":"b?"}"#,
        r#"{"fn":"kind","args":[[0]],"ok":"[object Array]"}"#,
    ] {
        assert!(cases.contains(line), "{line}\n{cases}");
    }
}

#[test]
fn record_reports_lines_of_the_original_no_case_reached() {
    if !common::have("node") {
        return;
    }
    let root = project(
        "coverage",
        &[
            (
                "package.json",
                "{\"name\": \"sign\", \"type\": \"module\"}\n",
            ),
            (
                "sign.ts",
                "export function sign(n: number, word: string): string {\n  if (word === 'xyzzy-never-generated') {\n    return 'magic'\n  }\n  return n < 0 ? 'negative' : 'other'\n}\n",
            ),
        ],
    );
    let crate_dir = root.join("port");
    let run = |args: &[&std::ffi::OsStr]| {
        let out = common::cli().args(args).output().unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    run(&[
        "bridge".as_ref(),
        root.as_os_str(),
        "sign.ts".as_ref(),
        "--out".as_ref(),
        crate_dir.as_os_str(),
    ]);
    let printed = run(&["record".as_ref(), crate_dir.as_os_str()]);
    let coverage = recording::saved_coverage(&crate_dir);
    std::fs::remove_dir_all(&root).unwrap();
    let coverage = coverage.expect("record saves coverage");
    assert_eq!(coverage["lines"], 6, "{coverage}");
    assert_eq!(coverage["reached"], 4, "{coverage}");
    assert_eq!(coverage["files"][0]["missed"], "3-4", "{coverage}");
    assert!(
        printed.contains("ran 4 of the original's 6 lines"),
        "{printed}"
    );
    assert!(printed.contains("sign.ts: 3-4"), "{printed}");
}

#[test]
fn record_reports_lines_of_a_python_original_no_case_reached() {
    if !common::have("python3") {
        return;
    }
    // Docstrings, the comment and the blank lines are not counted. The class annotation and the
    // annotations in `_is_magic`'s signature run on import before Python 3.14 (so they count, and
    // are reached); from 3.14 they run only when something reads the annotations, and are left out.
    let deferred = Command::new("python3")
        .args(["-c", "import sys; print(sys.version_info >= (3, 14))"])
        .output()
        .is_ok_and(|o| String::from_utf8_lossy(&o.stdout).trim() == "True");
    let (lines, reached) = if deferred { (7, 6) } else { (10, 9) };
    let root = project(
        "coverage-py",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"sign\"\nversion = \"0.1.0\"\n",
            ),
            (
                "sign.py",
                "\"\"\"Signs.\"\"\"\n\n\nclass _Words:\n    \"\"\"Words no case holds.\"\"\"\n\n    magic: str\n\n\ndef _is_magic(\n    word: str,\n) -> bool:\n    return word == \"xyzzy-never-generated\"\n\n\ndef sign(n: int, word: str) -> str:\n    \"\"\"The sign of n.\"\"\"\n    # only a word no case holds takes the first branch\n\n    if _is_magic(word):\n        return \"magic\"\n    return \"negative\" if n < 0 else \"other\"\n",
            ),
        ],
    );
    let cli = env!("CARGO_BIN_EXE_rust-anything");
    let crate_dir = root.join("port");
    let run = |args: &[&std::ffi::OsStr]| {
        let out = Command::new(cli).args(args).output().unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    run(&[
        "bridge".as_ref(),
        root.as_os_str(),
        "sign.py".as_ref(),
        "--out".as_ref(),
        crate_dir.as_os_str(),
    ]);
    let printed = run(&["record".as_ref(), crate_dir.as_os_str()]);
    let coverage = recording::saved_coverage(&crate_dir);
    std::fs::remove_dir_all(&root).unwrap();
    let coverage = coverage.expect("record saves coverage");
    assert_eq!(coverage["lines"], lines, "{coverage}");
    assert_eq!(coverage["reached"], reached, "{coverage}");
    assert_eq!(coverage["files"][0]["file"], "sign.py", "{coverage}");
    assert_eq!(coverage["files"][0]["missed"], "21", "{coverage}");
    assert!(
        printed.contains(&format!("ran {reached} of the original's {lines} lines")),
        "{printed}"
    );
    assert!(printed.contains("sign.py: 21"), "{printed}");
}

#[test]
fn record_prints_one_case_in_the_singular() {
    if !common::have("node") {
        return;
    }
    let root = project(
        "one-case",
        &[
            (
                "package.json",
                "{\"name\": \"one\", \"type\": \"module\"}\n",
            ),
            ("one.ts", "export function one(): number {\n  return 1\n}\n"),
        ],
    );
    let crate_dir = root.join("port");
    let run = |args: &[&std::ffi::OsStr]| {
        let out = common::cli().args(args).output().unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    run(&[
        "bridge".as_ref(),
        root.as_os_str(),
        "one.ts".as_ref(),
        "--out".as_ref(),
        crate_dir.as_os_str(),
    ]);
    let printed = run(&["record".as_ref(), crate_dir.as_os_str()]);
    std::fs::remove_dir_all(&root).unwrap();
    assert!(
        printed.starts_with("Recorded 1 case (0 threw)"),
        "{printed}"
    );
}

#[test]
fn record_count_zero_without_inputs_is_refused_and_keeps_the_cases() {
    // `--count 0` with nothing else to record used to replace cases.jsonl with an empty file and
    // exit 0, losing the earlier recording.
    let dir = std::env::temp_dir().join(format!("rust-anything-count-zero-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let cases = dir.join("cases.jsonl");
    let recorded = "{\"fn\":\"add\",\"args\":[1,2],\"ok\":3}\n";
    std::fs::write(&cases, recorded).unwrap();
    let out = common::cli()
        .args([
            "record".as_ref(),
            dir.as_os_str(),
            "--count".as_ref(),
            "0".as_ref(),
        ])
        .output()
        .unwrap();
    let kept = std::fs::read_to_string(&cases).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("`--count 0` records nothing"), "{stderr}");
    assert!(stderr.contains("--inputs or --from-tests"), "{stderr}");
    assert_eq!(kept, recorded);
}

#[test]
fn record_count_zero_with_inputs_records_only_given_cases() {
    if !common::have("node") {
        return;
    }
    let root = project(
        "count-zero-inputs",
        &[
            (
                "package.json",
                "{\"name\": \"twice\", \"type\": \"module\"}\n",
            ),
            (
                "twice.ts",
                "export function twice(n: number): number {\n  return n * 2\n}\n",
            ),
            ("inputs.jsonl", "{\"fn\": \"twice\", \"args\": [21]}\n"),
        ],
    );
    let crate_dir = root.join("port");
    let inputs = root.join("inputs.jsonl");
    let run_ok = |args: &[&std::ffi::OsStr]| {
        let out = common::cli().args(args).output().unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    run_ok(&[
        "bridge".as_ref(),
        root.as_os_str(),
        "twice.ts".as_ref(),
        "--out".as_ref(),
        crate_dir.as_os_str(),
    ]);
    let printed = run_ok(&[
        "record".as_ref(),
        crate_dir.as_os_str(),
        "--count".as_ref(),
        "0".as_ref(),
        "--inputs".as_ref(),
        inputs.as_os_str(),
    ]);
    let cases = std::fs::read_to_string(crate_dir.join("cases.jsonl")).unwrap();
    let _ = std::fs::remove_dir_all(&root);

    assert!(
        printed.starts_with("Recorded 1 case (0 threw)"),
        "{printed}"
    );
    assert_eq!(cases.lines().count(), 1, "{cases}");
}

#[test]
fn record_inputs_rejects_missing_or_non_array_args() {
    let dir =
        std::env::temp_dir().join(format!("rust-anything-inputs-args-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let manifest_json = serde_json::json!({
        "schema": "rust-anything/bridge@1",
        "root": ".",
        "unit": "math.ts",
        "language": "ts",
        "kind": "napi",
        "crate_name": "math-rs",
        "exports": [
            {
                "name": "add",
                "file": "math.ts",
                "line": 1,
                "params": [],
                "returns": "number",
                "is_async": false,
                "is_generator": false,
                "type_params": [],
                "uses_instanceof": false
            }
        ]
    });
    std::fs::write(
        dir.join(rust_anything::bridge::MANIFEST),
        manifest_json.to_string(),
    )
    .unwrap();

    // 1. Missing args
    let in_file = dir.join("in_missing.jsonl");
    std::fs::write(&in_file, "{\"fn\":\"add\"}\n").unwrap();
    let err = rust_anything::harness::record(&rust_anything::harness::RecordOptions {
        crate_dir: &dir,
        count: 1,
        inputs: Some(&in_file),
        module: None,
        resolve_from: None,
        node_args: &[],
        sandbox: false,
    })
    .unwrap_err();
    assert_eq!(
        err.to_string(),
        format!(
            "{}:1: \"args\" must be an array of arguments",
            in_file.display()
        )
    );

    // 2. Non-array args (string)
    let in_file2 = dir.join("in_str.jsonl");
    std::fs::write(&in_file2, "{\"fn\":\"add\",\"args\":\"oops\"}\n").unwrap();
    let err = rust_anything::harness::record(&rust_anything::harness::RecordOptions {
        crate_dir: &dir,
        count: 1,
        inputs: Some(&in_file2),
        module: None,
        resolve_from: None,
        node_args: &[],
        sandbox: false,
    })
    .unwrap_err();
    assert_eq!(
        err.to_string(),
        format!(
            "{}:1: \"args\" must be an array of arguments",
            in_file2.display()
        )
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn record_inputs_says_what_a_kept_function_or_a_class_only_unit_does_have() {
    let dir =
        std::env::temp_dir().join(format!("rust-anything-inputs-names-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // A class `Counter`, no exports, and one function kept in the original (`bridge --keep`).
    let manifest_json = serde_json::json!({
        "schema": "rust-anything/bridge@1",
        "root": ".",
        "unit": "counter.ts",
        "language": "ts",
        "kind": "napi",
        "crate_name": "counter-rs",
        "exports": [],
        "classes": [{
            "name": "Counter", "file": "counter.ts", "line": 1,
            "constructor": [], "methods": [], "blocker": null
        }],
        "js_only": [{ "name": "whisper", "file": "counter.ts", "line": 9, "reason": "uses locale" }]
    });
    std::fs::write(
        dir.join(rust_anything::bridge::MANIFEST),
        manifest_json.to_string(),
    )
    .unwrap();
    let refused = |n: usize, line: &str| {
        let in_file = dir.join(format!("in_{n}.jsonl"));
        std::fs::write(&in_file, format!("{line}\n")).unwrap();
        let err = rust_anything::harness::record(&rust_anything::harness::RecordOptions {
            crate_dir: &dir,
            count: 0,
            inputs: Some(&in_file),
            module: None,
            resolve_from: None,
            node_args: &[],
            sandbox: false,
        })
        .unwrap_err()
        .to_string();
        err.strip_prefix(&format!("{}:1: ", in_file.display()))
            .unwrap_or(&err)
            .to_string()
    };
    // A function that stays in the original: it is not "not an export", and the message does not
    // blame `--keep`, since `bridge` also keeps blocked functions out by itself.
    assert_eq!(
        refused(0, r#"{"fn":"whisper","args":["Hi"]}"#),
        "`whisper` stays in the original (uses locale), so it is not recorded"
    );
    // A class-only unit used to print `(exports: )`.
    let unknown = refused(1, r#"{"fn":"inc","args":[1]}"#);
    assert!(unknown.contains("classes: Counter"), "{unknown}");
    assert!(!unknown.contains("exports:"), "{unknown}");
    // A misspelled class names the ported ones.
    assert_eq!(
        refused(2, r#"{"class":"Cnt","ctor":[],"calls":[]}"#),
        "`Cnt` is not a ported class of this unit (classes: Counter)"
    );
    assert!(!dir.join("cases.jsonl").exists(), "nothing was recorded");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn record_inputs_rejects_missing_fn() {
    let dir =
        std::env::temp_dir().join(format!("rust-anything-inputs-no-fn-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let manifest_json = serde_json::json!({
        "schema": "rust-anything/bridge@1",
        "root": ".",
        "unit": "math.ts",
        "language": "ts",
        "kind": "napi",
        "crate_name": "math-rs",
        "exports": [
            {
                "name": "add",
                "file": "math.ts",
                "line": 1,
                "params": [],
                "returns": "number",
                "is_async": false,
                "is_generator": false,
                "type_params": [],
                "uses_instanceof": false
            }
        ]
    });
    std::fs::write(
        dir.join(rust_anything::bridge::MANIFEST),
        manifest_json.to_string(),
    )
    .unwrap();

    let in_file = dir.join("in_no_fn.jsonl");
    std::fs::write(&in_file, "{\"args\":[1, 2]}\n").unwrap();
    let err = rust_anything::harness::record(&rust_anything::harness::RecordOptions {
        crate_dir: &dir,
        count: 1,
        inputs: Some(&in_file),
        module: None,
        resolve_from: None,
        node_args: &[],
        sandbox: false,
    })
    .unwrap_err();
    assert_eq!(
        err.to_string(),
        format!("{}:1: \"fn\" is missing", in_file.display())
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn record_inputs_rejects_unknown_export_and_lists_known() {
    let dir = std::env::temp_dir().join(format!(
        "rust-anything-inputs-unknown-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let manifest_json = serde_json::json!({
        "schema": "rust-anything/bridge@1",
        "root": ".",
        "unit": "math.ts",
        "language": "ts",
        "kind": "napi",
        "crate_name": "math-rs",
        "exports": [
            {
                "name": "add",
                "file": "math.ts",
                "line": 1,
                "params": [],
                "returns": "number",
                "is_async": false,
                "is_generator": false,
                "type_params": [],
                "uses_instanceof": false
            },
            {
                "name": "scale",
                "file": "math.ts",
                "line": 5,
                "params": [],
                "returns": "number",
                "is_async": false,
                "is_generator": false,
                "type_params": [],
                "uses_instanceof": false
            }
        ]
    });
    std::fs::write(
        dir.join(rust_anything::bridge::MANIFEST),
        manifest_json.to_string(),
    )
    .unwrap();

    let in_file = dir.join("in_unknown.jsonl");
    std::fs::write(&in_file, "{\"fn\":\"nope\",\"args\":[1, 2]}\n").unwrap();
    let err = rust_anything::harness::record(&rust_anything::harness::RecordOptions {
        crate_dir: &dir,
        count: 1,
        inputs: Some(&in_file),
        module: None,
        resolve_from: None,
        node_args: &[],
        sandbox: false,
    })
    .unwrap_err();
    assert_eq!(
        err.to_string(),
        format!(
            "{}:1: `nope` is not an export of this unit (exports: add, scale)",
            in_file.display()
        )
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn record_inputs_rejects_kwargs_on_a_typescript_unit() {
    let dir = std::env::temp_dir().join(format!(
        "rust-anything-inputs-kwargs-ts-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("pad.ts"),
        "export function pad(s: string, width: number = 4): string { return s.padStart(width); }\n",
    )
    .unwrap();
    let manifest_json = serde_json::json!({
        "schema": "rust-anything/bridge@1",
        "root": ".",
        "unit": "pad.ts",
        "language": "ts",
        "kind": "napi",
        "crate_name": "pad-rs",
        "exports": [
            {
                "name": "pad",
                "file": "pad.ts",
                "line": 1,
                "params": [],
                "returns": "string",
                "is_async": false,
                "is_generator": false,
                "type_params": [],
                "uses_instanceof": false
            }
        ]
    });
    std::fs::write(
        dir.join(rust_anything::bridge::MANIFEST),
        manifest_json.to_string(),
    )
    .unwrap();

    // An object and a non-object `kwargs` are both refused: the second would otherwise be dropped.
    for (file, line) in [
        (
            "in_kwargs.jsonl",
            "{\"fn\":\"pad\",\"args\":[\"x\"],\"kwargs\":{\"width\":10}}\n",
        ),
        (
            "in_kwargs_str.jsonl",
            "{\"fn\":\"pad\",\"args\":[\"x\"],\"kwargs\":\"width\"}\n",
        ),
    ] {
        let in_file = dir.join(file);
        std::fs::write(&in_file, line).unwrap();
        let outcome = rust_anything::harness::record(&rust_anything::harness::RecordOptions {
            crate_dir: &dir,
            count: 1,
            inputs: Some(&in_file),
            module: None,
            resolve_from: None,
            node_args: &[],
            sandbox: false,
        });
        let message = match outcome {
            Err(e) => e.to_string(),
            Ok(_) => "recorded without error".to_string(),
        };
        assert_eq!(
            message,
            format!(
                "{}:1: \"kwargs\" is only for Python and Ruby, and this unit is TypeScript/JavaScript: pass these arguments in \"args\"",
                in_file.display()
            )
        );
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn from_tests_singular_one_call() {
    if !common::have("python3") {
        return;
    }
    let root = project(
        "single",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"twice\"\nversion = \"0.1.0\"\n",
            ),
            (
                "twice.py",
                "def twice(n: float) -> float:\n    return n * 2\n",
            ),
            (
                "test_twice.py",
                "import unittest\nfrom twice import twice\n\nclass T(unittest.TestCase):\n    def test_one(self):\n        self.assertEqual(twice(21), 42)\n",
            ),
        ],
    );
    let (printed, _) = from_tests(&root, "twice.py", &["python3", "-m", "unittest"]);
    std::fs::remove_dir_all(&root).unwrap();
    assert!(
        printed.contains("Captured 1 call from the tests:"),
        "{printed}"
    );
}

#[test]
fn record_inputs_rejects_non_object_kwargs_on_python_and_ruby() {
    let dir = std::env::temp_dir().join(format!(
        "rust-anything-inputs-kwargs-bad-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("scale.py"),
        "def scale(n: float, *, by: float = 2.0) -> float:\n    return n * by\n",
    )
    .unwrap();
    let py_manifest = serde_json::json!({
        "schema": "rust-anything/bridge@1",
        "root": ".",
        "unit": "scale.py",
        "language": "python",
        "kind": "pyo3",
        "crate_name": "scale-rs",
        "exports": [
            {
                "name": "scale",
                "file": "scale.py",
                "line": 1,
                "params": [
                    {"name": "n", "ts_type": "number", "optional": false, "rest": false},
                    {"name": "by", "ts_type": "number", "optional": true, "rest": false, "keyword_only": true}
                ],
                "returns": "number",
                "is_async": false,
                "is_generator": false,
                "type_params": [],
                "uses_instanceof": false
            }
        ]
    });
    std::fs::write(
        dir.join(rust_anything::bridge::MANIFEST),
        py_manifest.to_string(),
    )
    .unwrap();

    for (file, line) in [
        (
            "str.jsonl",
            "{\"fn\":\"scale\",\"args\":[3],\"kwargs\":\"by\"}\n",
        ),
        (
            "arr.jsonl",
            "{\"fn\":\"scale\",\"args\":[3],\"kwargs\":[10]}\n",
        ),
        (
            "num.jsonl",
            "{\"fn\":\"scale\",\"args\":[3],\"kwargs\":10}\n",
        ),
        (
            "bool.jsonl",
            "{\"fn\":\"scale\",\"args\":[3],\"kwargs\":true}\n",
        ),
    ] {
        let in_file = dir.join(file);
        std::fs::write(&in_file, line).unwrap();
        let err = rust_anything::harness::record(&rust_anything::harness::RecordOptions {
            crate_dir: &dir,
            count: 0,
            inputs: Some(&in_file),
            module: None,
            resolve_from: None,
            node_args: &[],
            sandbox: false,
        })
        .unwrap_err();
        assert_eq!(
            err.to_string(),
            format!(
                "{}:1: \"kwargs\" must be an object of argument names to values",
                in_file.display()
            )
        );
    }

    if common::have("python3") {
        let ok_file = dir.join("ok.jsonl");
        std::fs::write(
            &ok_file,
            "{\"fn\":\"scale\",\"args\":[3],\"kwargs\":{\"by\":10}}\n\
             {\"fn\":\"scale\",\"args\":[3],\"kwargs\":{}}\n\
             {\"fn\":\"scale\",\"args\":[3],\"kwargs\":null}\n",
        )
        .unwrap();
        let outcome = rust_anything::harness::record(&rust_anything::harness::RecordOptions {
            crate_dir: &dir,
            count: 0,
            inputs: Some(&ok_file),
            module: None,
            resolve_from: None,
            node_args: &[],
            sandbox: false,
        })
        .unwrap();
        assert_eq!(outcome.cases, 3);
    }

    let rb_manifest = serde_json::json!({
        "schema": "rust-anything/bridge@1",
        "root": ".",
        "unit": "scale.rb",
        "language": "ruby",
        "kind": "ffi",
        "crate_name": "scale-rs",
        "exports": [
            {
                "name": "scale",
                "file": "scale.rb",
                "line": 1,
                "params": [],
                "returns": "number",
                "is_async": false,
                "is_generator": false,
                "type_params": [],
                "uses_instanceof": false
            }
        ]
    });
    std::fs::write(
        dir.join(rust_anything::bridge::MANIFEST),
        rb_manifest.to_string(),
    )
    .unwrap();
    let rb_in = dir.join("rb_bad.jsonl");
    std::fs::write(&rb_in, "{\"fn\":\"scale\",\"args\":[3],\"kwargs\":[1]}\n").unwrap();
    let err = rust_anything::harness::record(&rust_anything::harness::RecordOptions {
        crate_dir: &dir,
        count: 0,
        inputs: Some(&rb_in),
        module: None,
        resolve_from: None,
        node_args: &[],
        sandbox: false,
    })
    .unwrap_err();
    assert_eq!(
        err.to_string(),
        format!(
            "{}:1: \"kwargs\" must be an object of argument names to values",
            rb_in.display()
        )
    );

    let _ = std::fs::remove_dir_all(&dir);
}

/// An original that ends the process with status 0 part-way through used to leave a shorter
/// recording, say "Recorded 14 cases" and replace the good one.
#[test]
fn record_fails_and_keeps_the_old_recording_when_the_original_ends_the_run_early() {
    if !common::have("node") {
        return;
    }
    let root = project(
        "exit-early",
        &[
            (
                "package.json",
                "{\"name\": \"half\", \"type\": \"module\"}\n",
            ),
            (
                "half.ts",
                "export function half(n: number): number {\n  if (n === 42) process.exit(0)\n  return n / 2\n}\n",
            ),
            (
                "inputs.jsonl",
                "{\"fn\": \"half\", \"args\": [2]}\n{\"fn\": \"half\", \"args\": [42]}\n{\"fn\": \"half\", \"args\": [8]}\n",
            ),
        ],
    );
    let crate_dir = root.join("port");
    let bridged = common::cli()
        .arg("bridge")
        .arg(&root)
        .arg("half.ts")
        .arg("--out")
        .arg(&crate_dir)
        .output()
        .unwrap();
    assert!(bridged.status.success(), "{bridged:?}");
    let inputs = root.join("inputs.jsonl");
    let record = |allow: Option<&str>| {
        let mut cmd = common::cli();
        cmd.arg("record")
            .arg(&crate_dir)
            .args(["--count", "0", "--inputs"])
            .arg(&inputs);
        if let Some(n) = allow {
            cmd.env("RUST_ANYTHING_ALLOW_DROPPED", n);
        }
        cmd.output().unwrap()
    };
    let cases = crate_dir.join("cases.jsonl");
    let good = "{\"fn\":\"half\",\"args\":[1],\"ok\":0.5}\n";
    std::fs::write(&cases, good).unwrap();

    let refused = record(None);
    let stderr = String::from_utf8_lossy(&refused.stderr).into_owned();
    let kept = std::fs::read_to_string(&cases).unwrap();
    assert!(!refused.status.success(), "{refused:?}");
    assert!(
        stderr.contains("2 of 3 generated inputs are not in the recording"),
        "{stderr}"
    );
    assert!(stderr.contains("half (input "), "{stderr}");
    assert!(
        stderr.contains("the original ended the run early"),
        "{stderr}"
    );
    assert_eq!(kept, good, "the previous recording must be kept");

    // Accepted on purpose: recorded, counted in recorded-from.json.
    let allowed = record(Some("2"));
    assert!(allowed.status.success(), "{allowed:?}");
    let saved: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(crate_dir.join(recording::RECORDED_FROM)).unwrap(),
    )
    .unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(saved["generated"], 3, "{saved}");
    assert_eq!(saved["dropped"], 2, "{saved}");
}

#[test]
fn a_failed_record_puts_its_comparison_settings_back_from_the_cli_and_mcp() {
    if !common::have("node") {
        return;
    }
    let root = project(
        "settings-back",
        &[
            (
                "package.json",
                "{\"name\": \"half\", \"type\": \"module\"}\n",
            ),
            (
                "half.ts",
                "export function half(n: number): number {\n  if (n === 42) process.exit(0)\n  return n / 2\n}\n",
            ),
            (
                "inputs.jsonl",
                "{\"fn\": \"half\", \"args\": [2]}\n{\"fn\": \"half\", \"args\": [42]}\n",
            ),
        ],
    );
    let crate_dir = root.join("port");
    let bridged = common::cli()
        .arg("bridge")
        .arg(&root)
        .arg("half.ts")
        .arg("--out")
        .arg(&crate_dir)
        .output()
        .unwrap();
    assert!(bridged.status.success(), "{bridged:?}");
    let inputs = root.join("inputs.jsonl");
    let manifest_path = crate_dir.join(rust_anything::bridge::MANIFEST);
    let manifest = std::fs::read(&manifest_path).unwrap();
    let pin = crate_dir.join(rust_anything::pin::FILE);

    let refused = common::cli()
        .arg("record")
        .arg(&crate_dir)
        .args(["--count", "0", "--inputs"])
        .arg(&inputs)
        .args([
            "--float-tolerance",
            "0.5",
            "--allow-large-tolerance",
            "--ignore-key-order",
            "--pin-clock",
        ])
        .output()
        .unwrap();
    assert!(!refused.status.success(), "{refused:?}");
    assert_eq!(std::fs::read(&manifest_path).unwrap(), manifest);
    assert!(!pin.exists());

    let response = rust_anything::mcp::handle(&serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": {
            "name": "record",
            "arguments": {
                "crate": crate_dir,
                "count": 0,
                "inputs": inputs,
                "float_tolerance": 0.5,
                "allow_large_tolerance": true,
                "ignore_key_order": true,
                "pin_clock": true,
            },
        },
    }))
    .unwrap();
    let manifest_after = std::fs::read(&manifest_path).unwrap();
    let pinned = pin.exists();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(response["result"]["isError"], true, "{response}");
    assert_eq!(
        String::from_utf8_lossy(&manifest_after),
        String::from_utf8_lossy(&manifest)
    );
    assert!(!pinned);
}

/// The fingerprint covers what the unit imports: a changed helper outside the unit file makes
/// the recording stale too.
#[test]
fn a_changed_helper_makes_the_recording_stale() {
    for (name, language) in [("py", "python"), ("ts", "node")] {
        if !common::have(if language == "python" {
            "python3"
        } else {
            "node"
        }) {
            continue;
        }
        let (unit, unit_text, helper, helper_text, helper_changed) = if name == "py" {
            (
                "calc.py",
                "from helper import double\n\n\ndef calc(n: int) -> int:\n    return double(n) + 1\n",
                "helper.py",
                "def double(n: int) -> int:\n    return n * 2\n",
                "def double(n: int) -> int:\n    return n * 3\n",
            )
        } else {
            (
                "calc.ts",
                "import { double } from './helper.ts'\n\nexport function calc(n: number): number {\n  return double(n) + 1\n}\n",
                "helper.ts",
                "export function double(n: number): number {\n  return n * 2\n}\n",
                "export function double(n: number): number {\n  return n * 3\n}\n",
            )
        };
        let root = project(
            &format!("helper-{name}"),
            &[
                if name == "py" {
                    (
                        "pyproject.toml",
                        "[project]\nname = \"calc\"\nversion = \"0.1.0\"\n",
                    )
                } else {
                    (
                        "package.json",
                        "{\"name\": \"calc\", \"version\": \"0.1.0\", \"type\": \"module\"}\n",
                    )
                },
                (unit, unit_text),
                (helper, helper_text),
            ],
        );
        let crate_dir = root.join("port");
        let run = |args: &[&std::ffi::OsStr]| {
            let out = common::cli().args(args).output().unwrap();
            assert!(out.status.success(), "{name}: {out:?}");
        };
        run(&[
            "bridge".as_ref(),
            root.as_os_str(),
            unit.as_ref(),
            "--out".as_ref(),
            crate_dir.as_os_str(),
        ]);
        run(&["record".as_ref(), crate_dir.as_os_str()]);
        let manifest = Manifest::load(&crate_dir).unwrap();
        let fresh = recording::stale(&crate_dir, &manifest);
        std::fs::write(root.join(helper), helper_changed).unwrap();
        let changed = recording::stale(&crate_dir, &manifest);
        std::fs::remove_dir_all(&root).unwrap();
        assert_eq!(fresh, None, "{name}");
        assert!(
            changed.is_some(),
            "{name}: a changed helper left the recording fresh"
        );
    }
}

/// A bridged and recorded Python unit, for the checks `gate` makes on the recording itself.
fn recorded_twice(name: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    let root = project(
        name,
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"twice\"\nversion = \"0.1.0\"\n",
            ),
            ("twice.py", "def twice(n: int) -> int:\n    return n * 2\n"),
        ],
    );
    let crate_dir = root.join("port");
    for args in [
        vec![
            "bridge".as_ref(),
            root.as_os_str(),
            "twice.py".as_ref(),
            "--out".as_ref(),
            crate_dir.as_os_str(),
        ],
        vec!["record".as_ref(), crate_dir.as_os_str()],
    ] {
        let out = common::cli().args(&args).output().unwrap();
        assert!(out.status.success(), "{out:?}");
    }
    (root, crate_dir)
}

#[test]
fn a_recording_without_recorded_from_cannot_be_verified() {
    if !common::have("python3") {
        return;
    }
    let (root, crate_dir) = recorded_twice("unverifiable");
    let manifest = Manifest::load(&crate_dir).unwrap();
    let verify = || recording::verify(&crate_dir, &manifest, recording::VerifyOptions::default());
    assert!(verify().ok(), "{:?}", verify().problems);
    std::fs::remove_file(crate_dir.join(recording::RECORDED_FROM)).unwrap();
    let why = verify().refusal();
    assert!(
        why.contains("recorded-from.json is missing or unreadable"),
        "{why}"
    );
    // No cases, nothing to verify.
    std::fs::remove_file(crate_dir.join(rust_anything::harness::CASES)).unwrap();
    assert!(verify().ok(), "{:?}", verify().problems);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_float_tolerance_changed_after_recording_is_tampering() {
    if !common::have("python3") {
        return;
    }
    let (root, crate_dir) = recorded_twice("tolerance");
    let verify = || {
        let manifest = Manifest::load(&crate_dir).unwrap();
        recording::verify(&crate_dir, &manifest, recording::VerifyOptions::default())
    };
    assert!(verify().ok(), "{:?}", verify().problems);
    let mut manifest = Manifest::load(&crate_dir).unwrap();
    manifest.float_tolerance = Some(0.5);
    manifest.save(&crate_dir).unwrap();
    let why = verify().refusal();
    assert!(
        why.contains("loosened after `record`: float tolerance none -> 0.5"),
        "{why}"
    );
    // Recording under the tolerance makes it the recorded one; any later change is refused.
    let out = common::cli()
        .args([
            "record",
            "--float-tolerance",
            "0.5",
            "--allow-large-tolerance",
        ])
        .arg(&crate_dir)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(verify().ok(), "{:?}", verify().problems);
    manifest.float_tolerance = Some(0.25);
    manifest.save(&crate_dir).unwrap();
    assert!(
        verify().refusal().contains("float tolerance 0.5 -> 0.25"),
        "{}",
        verify().refusal()
    );
    // A recording made before the comparison settings were saved has nothing to compare with.
    let path = crate_dir.join(recording::RECORDED_FROM);
    let mut saved: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    saved.as_object_mut().unwrap().remove("loosened");
    std::fs::write(&path, saved.to_string()).unwrap();
    manifest.float_tolerance = Some(0.9);
    manifest.save(&crate_dir).unwrap();
    assert!(verify().ok(), "{:?}", verify().problems);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn concurrent_python_from_tests_captures_isolate_each_runs_calls_and_leave_no_raw_file() {
    let Some(py) = common::python() else {
        return;
    };
    let root = project(
        "concurrent-capture",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"twice\"\nversion = \"0.1.0\"\n",
            ),
            ("twice.py", "def twice(n: int) -> int:\n    return n * 2\n"),
            (
                "test_a.py",
                "import pathlib, time\nfrom twice import twice\npathlib.Path('a.ready').write_text('1')\ndeadline = time.monotonic() + 5.0\nwhile not pathlib.Path('b.ready').exists() and time.monotonic() < deadline:\n    time.sleep(0.01)\ntwice(101)\ntime.sleep(0.05)\ntwice(102)\n",
            ),
            (
                "test_b.py",
                "import pathlib, time\nfrom twice import twice\npathlib.Path('b.ready').write_text('1')\ndeadline = time.monotonic() + 5.0\nwhile not pathlib.Path('a.ready').exists() and time.monotonic() < deadline:\n    time.sleep(0.01)\ntwice(201)\ntime.sleep(0.05)\ntwice(202)\n",
            ),
        ],
    );
    let crate_dir = root.join("port");
    let bridged = common::cli()
        .arg("bridge")
        .arg(&root)
        .arg("twice.py")
        .arg("--out")
        .arg(&crate_dir)
        .output()
        .unwrap();
    assert!(bridged.status.success(), "{bridged:?}");

    let dir_a = crate_dir.clone();
    let dir_b = crate_dir.clone();
    let py_a = py.to_string();
    let py_b = py.to_string();
    let t_a = std::thread::spawn(move || {
        rust_anything::from_tests::capture(&dir_a, &[py_a, "test_a.py".into()])
    });
    let t_b = std::thread::spawn(move || {
        rust_anything::from_tests::capture(&dir_b, &[py_b, "test_b.py".into()])
    });
    let cap_a = t_a.join().unwrap().unwrap();
    let cap_b = t_b.join().unwrap().unwrap();
    assert!(cap_a.tests_passed, "{cap_a:?}");
    assert!(cap_b.tests_passed, "{cap_b:?}");

    let inputs_a = std::fs::read_to_string(&cap_a.inputs).unwrap();
    let inputs_b = std::fs::read_to_string(&cap_b.inputs).unwrap();

    assert!(
        inputs_a.contains("[101]") && inputs_a.contains("[102]"),
        "run A missing calls:\n{inputs_a}"
    );
    assert!(
        !inputs_a.contains("[201]") && !inputs_a.contains("[202]"),
        "run A saw run B's calls:\n{inputs_a}"
    );
    assert!(
        inputs_b.contains("[201]") && inputs_b.contains("[202]"),
        "run B missing calls:\n{inputs_b}"
    );
    assert!(
        !inputs_b.contains("[101]") && !inputs_b.contains("[102]"),
        "run B saw run A's calls:\n{inputs_b}"
    );

    let stray_raw: Vec<_> = std::fs::read_dir(crate_dir.join("target/from-tests"))
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with("test-calls") && n.ends_with(".raw.jsonl"))
        .collect();
    assert!(
        stray_raw.is_empty(),
        "leftover raw capture files: {stray_raw:?}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn failed_from_tests_spawn_leaves_no_raw_capture_file() {
    let Some(_py) = common::python() else {
        return;
    };
    let root = project(
        "failed-spawn",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"twice\"\nversion = \"0.1.0\"\n",
            ),
            ("twice.py", "def twice(n: int) -> int:\n    return n * 2\n"),
        ],
    );
    let crate_dir = root.join("port");
    let bridged = common::cli()
        .arg("bridge")
        .arg(&root)
        .arg("twice.py")
        .arg("--out")
        .arg(&crate_dir)
        .output()
        .unwrap();
    assert!(bridged.status.success(), "{bridged:?}");

    let err = rust_anything::from_tests::capture(
        &crate_dir,
        &["rust-anything-no-such-test-runner-xyz".into()],
    );
    assert!(err.is_err());

    let stray_raw: Vec<_> = std::fs::read_dir(crate_dir.join("target/from-tests"))
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with("test-calls") && n.ends_with(".raw.jsonl"))
        .collect();
    assert!(
        stray_raw.is_empty(),
        "leftover raw capture files: {stray_raw:?}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn record_from_tests_reports_capture_byte_cap_from_env() {
    let Some(py) = common::python() else {
        return;
    };
    let root = project(
        "cap-env",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"echo\"\nversion = \"0.1.0\"\n",
            ),
            ("echo.py", "def echo(s: str) -> str:\n    return s\n"),
            (
                "test_cap.py",
                "from echo import echo\n\
                 for i in range(500):\n    echo(f'item-{i:04d}-xxxxxxxxxxxxxxxxxxxx')\n",
            ),
        ],
    );
    let crate_dir = root.join("port");
    let bridged = common::cli()
        .arg("bridge")
        .arg(&root)
        .arg("echo.py")
        .arg("--out")
        .arg(&crate_dir)
        .output()
        .unwrap();
    assert!(bridged.status.success(), "{bridged:?}");

    let recorded = common::cli()
        .arg("record")
        .arg(&crate_dir)
        .args(["--count", "0", "--from-tests", "--", py, "test_cap.py"])
        .env(rust_anything::from_tests::MAX_BYTES_ENV, "4096")
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert!(recorded.status.success(), "{recorded:?}");
    let stdout = String::from_utf8_lossy(&recorded.stdout);
    assert!(
        stdout.contains("capture stopped at 4 KiB: later calls were not sampled"),
        "{stdout}"
    );
}
