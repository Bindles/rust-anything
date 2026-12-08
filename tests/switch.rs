//! `enable` and `disable` on real source files: the switched-on block must reach every caller,
//! honor the kill switch, and come out byte for byte. Stand-in modules play the built Rust, so
//! nothing is compiled; the shared build folder is checked with two tiny crates of one name.

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use rust_anything::walk::Canonical;
use rust_anything::{bridge, cache, enable};

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap().flatten() {
        let path = entry.path();
        if entry.file_name() == "node_modules" || entry.file_name() == "rust" {
            continue;
        }
        if path.is_dir() {
            copy_tree(&path, &to.join(entry.file_name()));
        } else {
            std::fs::copy(&path, to.join(entry.file_name())).unwrap();
        }
    }
}

fn scratch(name: &str, fixture: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "rust-anything-switch-{name}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    copy_tree(
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(fixture),
        &dir,
    );
    // Without Windows' `\\?\` prefix, as the paths `enable` and `disable` report.
    dir.canonical().unwrap()
}

fn bridged(root: &Path, unit: &str, name: &str, keep: &[&str]) -> PathBuf {
    let out = root.join("rust").join(name);
    bridge::bridge(&bridge::Options {
        root,
        unit,
        kind: None,
        out: Some(out.clone()),
        name: Some(name.into()),
        force: false,
        keep: keep.iter().map(|k| k.to_string()).collect(),
        lang: None,
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    })
    .unwrap();
    out
}

fn bridged_as(root: &Path, unit: &str, name: &str, kind: bridge::Kind) -> PathBuf {
    let out = root.join("rust").join(name);
    bridge::bridge(&bridge::Options {
        root,
        unit,
        kind: Some(kind),
        out: Some(out.clone()),
        name: Some(name.into()),
        force: false,
        keep: Vec::new(),
        lang: None,
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    })
    .unwrap();
    out
}

/// A stand-in for the built module of a TS crate: `enable` loads the module before it edits a
/// file, so the tests of the block's text need one that provides the functions.
fn stand_in_node(crate_dir: &Path, names: &[&str]) {
    let body: String = names
        .iter()
        .map(|n| format!("exports[{n:?}] = () => 0\n"))
        .collect();
    std::fs::write(crate_dir.join("index.cjs"), body).unwrap();
}

/// The same for a Python crate.
fn stand_in_python(crate_dir: &Path, package: &str, names: &[&str]) {
    let body: String = names
        .iter()
        .map(|n| format!("def {n}(*args):\n    return None\n\n"))
        .collect();
    let dir = crate_dir.join("python").join(package);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("__init__.py"), body).unwrap();
}

fn run(cmd: &mut Command) -> String {
    let out = cmd.output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

#[test]
fn python_callers_get_rust_until_disabled() {
    let Some(python) = common::python() else {
        return;
    };
    let root = scratch("python", "go-fuzzy");
    let crate_dir = bridged(&root, "fuzzy.py", "dedupe-rs", &["levenshtein"]);
    let package = crate_dir.join("python/dedupe_rs");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(
        package.join("__init__.py"),
        "def dedupe(names, limit):\n    return [[\"from rust\"]]\n",
    )
    .unwrap();
    let before = std::fs::read(root.join("fuzzy.py")).unwrap();
    let call = |switch: Option<&str>| {
        let mut cmd = Command::new(python);
        cmd.args(["-c", "import fuzzy; print(fuzzy.dedupe(['ab', 'ac'], 1))"])
            .current_dir(&root)
            .env("PYTHONDONTWRITEBYTECODE", "1")
            .env_remove("RUST_ANYTHING_MODE");
        if let Some(v) = switch {
            cmd.env("RUST_ANYTHING_UNIT_DEDUPE", v);
        }
        run(&mut cmd)
    };
    assert_eq!(call(None), "[['ab', 'ac']]");

    let on = enable::enable(&crate_dir).unwrap();
    assert_eq!(on.functions, ["dedupe"]);
    assert_eq!(on.switch, "RUST_ANYTHING_UNIT_DEDUPE");
    assert!(enable::is_enabled(&crate_dir).unwrap());
    let text = std::fs::read_to_string(root.join("fuzzy.py")).unwrap();
    assert!(
        !text.contains(root.to_str().unwrap()),
        "no absolute path:\n{text}"
    );
    assert_eq!(call(None), "[['from rust']]");
    assert_eq!(call(Some("original")), "[['ab', 'ac']]");
    enable::enable(&crate_dir).unwrap();
    assert_eq!(
        std::fs::read_to_string(root.join("fuzzy.py")).unwrap(),
        text,
        "enabling twice adds one block"
    );

    let off = enable::disable(&crate_dir).unwrap();
    assert_eq!(off.files, [root.join("fuzzy.py")]);
    assert_eq!(std::fs::read(root.join("fuzzy.py")).unwrap(), before);
    assert!(!enable::is_enabled(&crate_dir).unwrap());
    assert_eq!(call(None), "[['ab', 'ac']]");
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn enabling_a_unit_that_is_already_on_says_so_and_the_log_does_not_show_a_second_switch() {
    if common::python().is_none() {
        return;
    }
    let root = scratch("already-on", "go-fuzzy");
    let crate_dir = bridged(&root, "fuzzy.py", "dedupe-rs", &["levenshtein"]);
    let package = crate_dir.join("python/dedupe_rs");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(
        package.join("__init__.py"),
        "def dedupe(names, limit):\n    return []\n",
    )
    .unwrap();
    // `--force` skips the build and the diff: only the switch itself is under test.
    let enable_it = || {
        let mut cmd = common::cli();
        cmd.args(["enable", "--force"]).arg(&crate_dir);
        run(&mut cmd)
    };
    let first = enable_it();
    assert!(first.contains("On: dedupe runs in Rust"), "{first}");
    let written = std::fs::read(root.join("fuzzy.py")).unwrap();

    let second = enable_it();
    assert!(
        second.contains("dedupe-rs was already on; nothing changed"),
        "{second}"
    );
    assert!(!second.contains("On: "), "{second}");
    assert_eq!(std::fs::read(root.join("fuzzy.py")).unwrap(), written);

    let mut cmd = common::cli();
    cmd.args(["log"]).arg(&root);
    let log = run(&mut cmd);
    assert!(log.contains("switched on, FORCED"), "{log}");
    assert!(log.contains("switched on (it was already on)"), "{log}");
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_mcp_enable_tool_waits_for_the_recording_lock() {
    if common::python().is_none() {
        return;
    }
    let root = scratch("mcp-enable-lock", "go-fuzzy");
    let crate_dir = bridged(&root, "fuzzy.py", "dedupe-rs", &["levenshtein"]);
    stand_in_python(&crate_dir, "dedupe_rs", &["dedupe"]);
    let lock = rust_anything::fuzz::RecordingLock::take(&crate_dir).unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    let dir = crate_dir.clone();
    let call = std::thread::spawn(move || {
        let response = rust_anything::mcp::handle(&serde_json::json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/call",
            "params": { "name": "enable", "arguments": { "crate": dir, "force": true } },
        }));
        tx.send(response).unwrap();
    });
    assert!(
        rx.recv_timeout(std::time::Duration::from_millis(500))
            .is_err(),
        "enable ran while another run held the recording"
    );
    drop(lock);
    let response = rx
        .recv_timeout(std::time::Duration::from_secs(120))
        .unwrap()
        .unwrap();
    call.join().unwrap();
    std::fs::remove_dir_all(root).unwrap();
    assert_eq!(response["result"]["isError"], false, "{response}");
}

#[test]
fn typescript_callers_get_rust_until_disabled() {
    if !common::have("node") {
        return;
    }
    let root = scratch("ts", "mini");
    let crate_dir = bridged(&root, "packages/a/src/util.ts", "util-rs", &[]);
    std::fs::write(
        crate_dir.join("index.cjs"),
        "exports.count = () => 42\nexports.words = () => ['rust']\nexports.rangeOf = () => null\n",
    )
    .unwrap();
    let file = root.join("packages/a/src/util.ts");
    let before = std::fs::read(&file).unwrap();
    let call = |switch: Option<&str>| {
        let mut cmd = Command::new("node");
        cmd.args([
            "--no-warnings",
            "--input-type=module",
            "-e",
            "const u = await import('./packages/a/src/util.ts'); console.log(u.count('a b c'), u.words('$x'))",
        ])
        .current_dir(&root)
        .env_remove("RUST_ANYTHING_MODE");
        if let Some(v) = switch {
            cmd.env("RUST_ANYTHING_UNIT_UTIL", v);
        }
        run(&mut cmd)
    };
    assert_eq!(call(None), "2 [ 'x' ]");

    let on = enable::enable(&crate_dir).unwrap();
    assert_eq!(on.functions, ["rangeOf", "words", "count"]);
    assert_eq!(call(None), "42 [ 'rust' ]");
    assert_eq!(call(Some("original")), "2 [ 'x' ]");

    enable::disable(&crate_dir).unwrap();
    assert_eq!(std::fs::read(&file).unwrap(), before);
    assert_eq!(call(None), "2 [ 'x' ]");
    std::fs::remove_dir_all(root).unwrap();
}

/// A wasm crate's raw wasm-bindgen module takes pre-serialized JSON strings; its `index.cjs` is
/// the wrapper that accepts ordinary JS values. `enable` must bind the wrapper, or every call with
/// an object corrupts wasm memory.
#[test]
fn a_wasm_crate_is_switched_on_through_its_wrapper() {
    if !common::have("node") {
        return;
    }
    let root = scratch("wasm", "mini");
    let crate_dir = bridged_as(
        &root,
        "packages/a/src/util.ts",
        "util-rs",
        bridge::Kind::Wasm,
    );
    assert!(
        crate_dir.join("index.cjs").is_file(),
        "a wasm bridge writes the wrapper next to the crate"
    );
    // The wrapper answers calls the way the real one does; the raw `pkg/` module does not exist
    // here, so binding it leaves the callers on the original.
    std::fs::write(
        crate_dir.join("index.cjs"),
        "exports.count = () => 42\nexports.words = () => ['rust']\nexports.rangeOf = () => null\n",
    )
    .unwrap();
    let file = root.join("packages/a/src/util.ts");
    let before = std::fs::read(&file).unwrap();
    enable::enable(&crate_dir).unwrap();
    let marked = std::fs::read_to_string(&file).unwrap();
    assert!(
        marked.contains("index.cjs"),
        "the block binds the crate's wrapper:\n{marked}"
    );
    assert!(
        !marked.contains("pkg/"),
        "the raw wasm-bindgen module takes JSON strings, not JS values:\n{marked}"
    );
    let mut cmd = Command::new("node");
    cmd.args([
        "--no-warnings",
        "--input-type=module",
        "-e",
        "const u = await import('./packages/a/src/util.ts'); console.log(u.count('a b c'), u.words('$x'))",
    ])
    .current_dir(&root)
    .env_remove("RUST_ANYTHING_MODE");
    assert_eq!(run(&mut cmd), "42 [ 'rust' ]");
    enable::disable(&crate_dir).unwrap();
    assert_eq!(std::fs::read(&file).unwrap(), before);
    std::fs::remove_dir_all(root).unwrap();
}

/// A crate's library file is named after its package alone, so two crates with one name must
/// not share it: the second builds in its own `target/`, and each keeps its own library.
#[test]
fn two_crates_with_one_name_keep_their_own_library() {
    let root = std::env::temp_dir().join(format!("rust-anything-shared-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let shared = root.join("shared");
    let krate = |dir: &str, value: u32| -> PathBuf {
        let dir = root.join(dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname = \"same-rs\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[lib]\ncrate-type = [\"cdylib\"]\n\n[workspace]\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("src/lib.rs"),
            format!("#[no_mangle]\npub extern \"C\" fn value() -> u32 {{ {value} }}\n"),
        )
        .unwrap();
        dir
    };
    let build = |dir: &Path| -> Vec<u8> {
        let target = cache::target_in(&shared, dir).unwrap();
        let status = Command::new("cargo")
            .args(["build", "--release", "--quiet", "--manifest-path"])
            .arg(dir.join("Cargo.toml"))
            .env("CARGO_TARGET_DIR", &target.dir)
            .status()
            .unwrap();
        assert!(status.success());
        let own = cache::publish(
            &target,
            dir,
            "same_rs",
            &target.dir.join("release"),
            std::time::SystemTime::now(),
        )
        .unwrap();
        let lib = ["libsame_rs.so", "libsame_rs.dylib", "same_rs.dll"]
            .iter()
            .map(|n| own.join(n))
            .find(|p| p.exists())
            .unwrap();
        std::fs::read(lib).unwrap()
    };
    let (a, b) = (krate("a", 1), krate("b", 2));
    let first = build(&a);
    assert!(cache::target_in(&shared, &a).unwrap().shared);
    assert!(!cache::target_in(&shared, &b).unwrap().shared);
    let second = build(&b);
    assert_ne!(first, second, "each crate links its own code");
    assert_eq!(
        build(&a),
        first,
        "a rebuild after the other crate keeps a's library"
    );
    assert!(b.join("target/release").is_dir());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn go_takes_the_root_as_profile_does() {
    let cwd = common::Scratch::new(
        std::env::temp_dir().join(format!("rust-anything-go-args-{}", std::process::id())),
    );
    let parse = |args: &[&str]| {
        let out = common::cli()
            .args(args)
            .current_dir(&*cwd)
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stderr).into_owned()
    };
    for args in [
        &["go", ".", "--", "true"][..],
        &["go", "--root", ".", "--", "true"][..],
    ] {
        let err = parse(args);
        assert!(!err.contains("unexpected argument"), "{args:?}: {err}");
    }
    let both = parse(&["go", "a", "--root", "b", "--", "true"]);
    assert!(both.contains("cannot be used with"), "{both}");

    let err0 = parse(&["go", ".", "--rounds", "0", "--", "true"]);
    assert!(err0.contains("`--rounds` must be at least 1"), "{err0}");

    let err_no_agent = parse(&["go", ".", "--rounds", "2", "--", "true"]);
    assert!(
        err_no_agent.contains("rounds are agent turns"),
        "{err_no_agent}"
    );
}

#[test]
fn enable_only_rebinds_selected_functions_and_updates_when_expanded() {
    let Some(python) = common::python() else {
        return;
    };
    let root = scratch("python-partial", "go-fuzzy");
    let crate_dir = bridged(&root, "fuzzy.py", "fuzzy-rs", &[]);
    let package = crate_dir.join("python/fuzzy_rs");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(
        package.join("__init__.py"),
        "def dedupe(names, limit):\n    return [[\"from rust\"]]\n\
         def levenshtein(a, b):\n    return 999\n",
    )
    .unwrap();
    let before = std::fs::read(root.join("fuzzy.py")).unwrap();
    let call = |expr: &str| {
        let mut cmd = Command::new(python);
        cmd.args(["-c", expr])
            .current_dir(&root)
            .env("PYTHONDONTWRITEBYTECODE", "1")
            .env_remove("RUST_ANYTHING_MODE");
        run(&mut cmd)
    };

    // Enable only `dedupe`: `dedupe` runs Rust while `levenshtein` stays in Python.
    let partial = enable::enable_only(&crate_dir, Some(&["dedupe".into()]), &[]).unwrap();
    assert_eq!(partial.functions, ["dedupe"]);
    assert!(
        partial
            .skipped
            .iter()
            .any(|s| s.contains("levenshtein") && s.contains("kept in the original")),
        "{:?}",
        partial.skipped
    );
    assert_eq!(
        call("import fuzzy; print(fuzzy.dedupe(['ab', 'ac'], 1))"),
        "[['from rust']]"
    );
    assert_eq!(
        call("import fuzzy; print(fuzzy.levenshtein('ab', 'ac'))"),
        "1"
    );

    // Expanding to all exports updates the existing block in place so `levenshtein` switches on too.
    let full = enable::enable(&crate_dir).unwrap();
    assert_eq!(full.functions.len(), 2);
    assert_eq!(
        call("import fuzzy; print(fuzzy.levenshtein('ab', 'ac'))"),
        "999"
    );

    // Disabling removes the block and restores the original file byte for byte.
    enable::disable(&crate_dir).unwrap();
    assert_eq!(std::fs::read(root.join("fuzzy.py")).unwrap(), before);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn disable_after_enable_only_reports_only_what_was_on() {
    let root = scratch("ts-partial-disable", "mini");
    let crate_dir = bridged(&root, "packages/a/src/util.ts", "util-rs", &[]);
    stand_in_node(&crate_dir, &["count", "words", "rangeOf"]);
    let file = root.join("packages/a/src/util.ts");
    let before = std::fs::read(&file).unwrap();

    let on = enable::enable_only(&crate_dir, Some(&["count".into()]), &[]).unwrap();
    assert_eq!(on.functions, ["count"]);

    let mut cmd = common::cli();
    cmd.args(["disable"]).arg(&crate_dir);
    let printed = run(&mut cmd);
    assert!(
        printed.contains("Off: count runs in the original again"),
        "{printed}"
    );
    assert!(!printed.contains("words"), "{printed}");
    assert_eq!(std::fs::read(&file).unwrap(), before);

    // The JSON form reports the same list.
    enable::enable_only(&crate_dir, Some(&["count".into()]), &[]).unwrap();
    let mut cmd = common::cli();
    cmd.args(["disable", "--json"]).arg(&crate_dir);
    let printed = run(&mut cmd);
    let json: serde_json::Value = serde_json::from_str(&printed).unwrap();
    assert_eq!(json["functions"], serde_json::json!(["count"]), "{printed}");
    assert_eq!(json["on"], false, "{printed}");
    assert_eq!(std::fs::read(&file).unwrap(), before);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn disable_after_enable_only_work_does_not_report_old() {
    // The Python block itself says `"old"` (`mode == "old"`), so an export of that
    // name is only on when it is in the block's own list of names.
    let root = std::env::temp_dir().join(format!(
        "rust-anything-switch-work-old-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(
        root.join("pyproject.toml"),
        "[project]\nname = \"work\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    std::fs::write(
        root.join("work.py"),
        "def work(text: str) -> str:\n    return text.upper()\n\ndef old(text: str) -> str:\n    return text\n",
    )
    .unwrap();
    let crate_dir = root.join("rust/work-rs");
    bridge::bridge(&bridge::Options {
        root: &root,
        unit: "work.py",
        kind: None,
        out: Some(crate_dir.clone()),
        name: Some("work-rs".into()),
        force: false,
        keep: Vec::new(),
        lang: None,
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    })
    .unwrap();
    stand_in_python(&crate_dir, "work_rs", &["work", "old"]);
    let before = std::fs::read(root.join("work.py")).unwrap();

    let on = enable::enable_only(&crate_dir, Some(&["work".into()]), &[]).unwrap();
    assert_eq!(on.functions, ["work"]);
    let off = enable::disable(&crate_dir).unwrap();
    assert_eq!(off.functions, ["work"], "{off:?}");
    assert_eq!(std::fs::read(root.join("work.py")).unwrap(), before);

    let on = enable::enable_only(&crate_dir, Some(&["work".into(), "old".into()]), &[]).unwrap();
    assert_eq!(on.functions, ["work", "old"]);
    let off = enable::disable(&crate_dir).unwrap();
    assert_eq!(off.functions, ["work", "old"], "{off:?}");
    assert_eq!(std::fs::read(root.join("work.py")).unwrap(), before);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn disable_after_enable_only_sum_sum_does_not_report_sum() {
    let root = std::env::temp_dir().join(format!(
        "rust-anything-switch-sum-sum-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(
        root.join("package.json"),
        "{\"name\":\"t\",\"version\":\"1.0.0\"}\n",
    )
    .unwrap();
    std::fs::write(
        root.join("math.ts"),
        "export function sum(a: number, b: number): number { return a + b }\n\
         export function sum_sum(a: number, b: number): number { return a + b + a + b }\n",
    )
    .unwrap();
    let crate_dir = root.join("rust/math-rs");
    bridge::bridge(&bridge::Options {
        root: &root,
        unit: "math.ts",
        kind: None,
        out: Some(crate_dir.clone()),
        name: Some("math-rs".into()),
        force: false,
        keep: Vec::new(),
        lang: None,
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    })
    .unwrap();
    stand_in_node(&crate_dir, &["sum", "sum_sum"]);
    let before = std::fs::read(root.join("math.ts")).unwrap();

    // `sum_sum = ...sum_sum` holds `sum = ...sum` as a substring, twice over: only the
    // complete assignment counts.
    let on = enable::enable_only(&crate_dir, Some(&["sum_sum".into()]), &[]).unwrap();
    assert_eq!(on.functions, ["sum_sum"]);
    let off = enable::disable(&crate_dir).unwrap();
    assert_eq!(off.functions, ["sum_sum"], "{off:?}");
    assert_eq!(std::fs::read(root.join("math.ts")).unwrap(), before);

    let on = enable::enable_only(&crate_dir, Some(&["sum".into(), "sum_sum".into()]), &[]).unwrap();
    assert_eq!(on.functions, ["sum", "sum_sum"]);
    let off = enable::disable(&crate_dir).unwrap();
    assert_eq!(off.functions, ["sum", "sum_sum"], "{off:?}");
    assert_eq!(std::fs::read(root.join("math.ts")).unwrap(), before);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn disable_after_enable_only_a_multibyte_name_restores_the_file() {
    let root = std::env::temp_dir().join(format!(
        "rust-anything-switch-multibyte-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(
        root.join("package.json"),
        "{\"name\":\"t\",\"version\":\"1.0.0\"}\n",
    )
    .unwrap();
    std::fs::write(
        root.join("math.ts"),
        "export function é(a: number): number { return a }\n\
         export function é_é(a: number): number { return a + a }\n",
    )
    .unwrap();
    let crate_dir = root.join("rust/math-rs");
    bridge::bridge(&bridge::Options {
        root: &root,
        unit: "math.ts",
        kind: None,
        out: Some(crate_dir.clone()),
        name: Some("math-rs".into()),
        force: false,
        keep: Vec::new(),
        lang: None,
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    })
    .unwrap();
    stand_in_node(&crate_dir, &["é", "é_é"]);
    let before = std::fs::read(root.join("math.ts")).unwrap();

    // Checking `é` against the `é_é` assignment rejects a match that starts on a
    // multibyte character; stepping over it must not slice into that character.
    let on = enable::enable_only(&crate_dir, Some(&["é_é".into()]), &[]).unwrap();
    assert_eq!(on.functions, ["é_é"]);
    let off = enable::disable(&crate_dir).unwrap();
    assert_eq!(off.functions, ["é_é"], "{off:?}");
    assert_eq!(std::fs::read(root.join("math.ts")).unwrap(), before);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn enable_on_a_crate_without_shadow_names_the_generated_wrapper() {
    let fixtures = [
        (
            "sum.php",
            "<?php\nfunction add(int $a, int $b): int { return $a + $b; }\n",
            "php/sum_rs.php",
            "require",
        ),
        (
            "Sum.cs",
            "public static class Sum { public static int Add(int a, int b) => a + b; }\n",
            "cs/SumRs.cs",
            "compile",
        ),
        (
            "sum.swift",
            "public func add(_ a: Int, _ b: Int) -> Int { a + b }\n",
            "swift/SumRs.swift",
            "compile",
        ),
    ];

    for (unit, source, wrapper, verb) in fixtures {
        let project = common::Scratch::new(std::env::temp_dir().join(format!(
            "rust-anything-switch-wrapper-{}-{unit}",
            std::process::id()
        )));
        std::fs::write(project.0.join(unit), source).unwrap();
        let dir = project.0.join("custom port");
        bridge::bridge(&bridge::Options {
            root: &project.0,
            unit,
            kind: None,
            out: Some(dir.clone()),
            name: Some("sum-rs".into()),
            force: false,
            keep: vec![],
            lang: None,
            batch: vec![],
            as_json: vec![],
            allocator: Default::default(),
        })
        .unwrap();

        let expected = dir.canonical().unwrap().join(wrapper);
        assert!(expected.is_file(), "missing {}", expected.display());
        let enable = common::cli().arg("enable").arg(&dir).output().unwrap();
        let shadow = common::cli().arg("shadow").arg(&dir).output().unwrap();
        assert!(!enable.status.success(), "{enable:?}");
        assert!(!shadow.status.success(), "{shadow:?}");
        let advice = format!("{verb} {}", expected.display());
        let enabled = String::from_utf8(enable.stderr).unwrap();
        assert!(enabled.contains(&advice), "{unit}: {enabled}");
        assert_eq!(enabled, String::from_utf8(shadow.stderr).unwrap());

        let library = enable::enable(&dir).unwrap_err().to_string();
        assert!(library.contains(&advice), "{unit}: {library}");
        let manifest = bridge::Manifest::load(&dir).unwrap();
        let old_api = enable::supported(&manifest).unwrap_err().to_string();
        assert!(
            old_api.contains("use the shadow module"),
            "{unit}: {old_api}"
        );

        let response = rust_anything::mcp::handle(&serde_json::json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/call",
            "params": { "name": "enable", "arguments": { "crate": dir } },
        }))
        .unwrap();
        let result = &response["result"];
        assert_eq!(result["isError"], true, "{response}");
        let message = result["content"][0]["text"].as_str().unwrap();
        assert!(message.contains(&advice), "{unit}: {message}");
    }
}

#[test]
fn enable_on_a_go_crate_says_use_the_shadow_module_before_any_build() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/go");
    let dir = std::env::temp_dir().join(format!(
        "rust-anything-switch-go-enable-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    bridge::bridge(&bridge::Options {
        root: &root,
        unit: "strkit/",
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
    assert_eq!(
        bridge::Manifest::load(&dir).unwrap().language,
        rust_anything::lang::Lang::Go
    );

    for extra in [
        Vec::new(),
        vec!["--force"],
        vec!["--only", "Slugify"],
        vec!["--partial"],
    ] {
        let out = common::cli()
            .args(["enable"])
            .arg(&dir)
            .args(&extra)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        assert!(!out.status.success(), "{stderr}");
        assert!(stderr.contains("for Go use the shadow module"), "{stderr}");
        // The issue asks that Go keeps today's sentence, so pin its tail too.
        assert!(
            stderr.contains("original, and RUST_ANYTHING_MODE=old|shadow|new"),
            "{stderr}"
        );
        assert!(!stderr.contains("recorded cases match"), "{stderr}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn enable_on_a_java_kotlin_or_ruby_crate_names_the_switch_its_shadow_reads() {
    let refusal = |dir: &Path| {
        let out = common::cli().arg("enable").arg(dir).output().unwrap();
        assert!(!out.status.success(), "{out:?}");
        String::from_utf8_lossy(&out.stderr).into_owned()
    };

    let java_root = scratch("java-enable", "java");
    let java = bridged(
        &java_root,
        "src/main/java/com/example/text/",
        "text-rs",
        &[],
    );
    let stderr = refusal(&java);
    assert!(stderr.contains("run `rust-anything shadow`"), "{stderr}");
    assert!(
        stderr.contains("`<Class>Shadow` classes in place of the originals"),
        "{stderr}"
    );
    assert!(
        stderr.contains("`-Drust-anything.mode=old|shadow|new`"),
        "{stderr}"
    );
    assert!(!stderr.contains("RUST_ANYTHING_MODE"), "{stderr}");

    let kotlin_root = scratch("kotlin-enable", "kotlin");
    let kotlin = bridged(
        &kotlin_root,
        "src/main/kotlin/com/example/text/",
        "text-rs",
        &[],
    );
    let stderr = refusal(&kotlin);
    assert!(
        stderr.contains("for Kotlin run `rust-anything shadow`"),
        "{stderr}"
    );
    assert!(!stderr.contains("RUST_ANYTHING_MODE"), "{stderr}");

    let ruby_root = scratch("ruby-enable", "ruby");
    let ruby = bridged(&ruby_root, "lib/textkit/", "textkit-rs", &[]);
    let stderr = refusal(&ruby);
    assert!(stderr.contains("run `rust-anything shadow`"), "{stderr}");
    assert!(
        stderr.contains("require the shadow file after the original files"),
        "{stderr}"
    );
    assert!(
        stderr.contains("`RUST_ANYTHING_MODE=old|shadow|new`"),
        "{stderr}"
    );

    for dir in [java_root, kotlin_root, ruby_root] {
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn the_python_shadow_reports_the_keyword_arguments_of_a_mismatching_call() {
    let Some(python) = common::python() else {
        return;
    };
    let root = scratch("shadow-kwargs", "go-fuzzy");
    let crate_dir = bridged(&root, "fuzzy.py", "dedupe-rs", &["levenshtein"]);
    let package = crate_dir.join("python/dedupe_rs");
    std::fs::create_dir_all(&package).unwrap();
    // A port that answers differently from the original, so every call is a mismatch.
    std::fs::write(
        package.join("__init__.py"),
        "def dedupe(names, limit):\n    return [[\"from rust\"]]\n",
    )
    .unwrap();
    let shadow = rust_anything::shadow::shadow(&crate_dir, None).unwrap();
    let script = "import json, sys\n\
                  sys.path.insert(0, sys.argv[1])\n\
                  import dedupe_shadow as s\n\
                  seen = []\n\
                  s.on_mismatch(seen.append)\n\
                  s.dedupe(['ab', 'ac'], limit=1)\n\
                  s.dedupe(['ab', 'ac'], 1)\n\
                  print(json.dumps(seen))\n";
    let mut cmd = Command::new(python);
    cmd.args(["-c", script])
        .arg(shadow.path.parent().unwrap())
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env_remove("RUST_ANYTHING_MODE");
    let reports: serde_json::Value = serde_json::from_str(&run(&mut cmd)).unwrap();
    let reports = reports.as_array().unwrap();
    assert_eq!(reports.len(), 2, "{reports:?}");
    // Called with a keyword: the report shows it, so the call can be replayed.
    assert_eq!(reports[0]["args"], serde_json::json!([["ab", "ac"]]));
    assert_eq!(reports[0]["kwargs"], serde_json::json!({ "limit": 1 }));
    // Called by position: no `kwargs` key at all.
    assert_eq!(reports[1]["args"], serde_json::json!([["ab", "ac"], 1]));
    assert!(reports[1].get("kwargs").is_none(), "{:?}", reports[1]);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_python_shadow_counts_an_empty_write_it_cannot_compare() {
    let Some(python) = common::python() else {
        return;
    };
    let root = scratch("shadow-empty-write", "python");
    std::fs::write(
        root.join("quiet.py"),
        "import sys\n\n\ndef whisper(s: str) -> str:\n    sys.stdout.write('')\n    return s\n",
    )
    .unwrap();
    let crate_dir = bridged(&root, "quiet.py", "quiet-rs", &[]);
    let package = crate_dir.join("python/quiet_rs");
    std::fs::create_dir_all(&package).unwrap();
    // The port prints nothing, so the text matches; the empty write a caller's replaced stream
    // would see cannot be compared, and the shadow says so instead of passing it silently.
    std::fs::write(
        package.join("__init__.py"),
        "def whisper(s):\n    return s\n",
    )
    .unwrap();
    let shadow = rust_anything::shadow::shadow(&crate_dir, None).unwrap();
    let script = "import json, sys\n\
                  sys.path.insert(0, sys.argv[1])\n\
                  import quiet_shadow as s\n\
                  print(json.dumps({'out': s.whisper('x'), 'stats': s.stats}))\n";
    let mut cmd = Command::new(python);
    cmd.args(["-c", script])
        .arg(shadow.path.parent().unwrap())
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env_remove("RUST_ANYTHING_MODE");
    let report: serde_json::Value = serde_json::from_str(&run(&mut cmd)).unwrap();
    assert_eq!(report["out"], "x");
    assert_eq!(report["stats"]["mismatches"], 0, "{report}");
    assert_eq!(report["stats"]["uncompared_empty_writes"], 1, "{report}");
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_python_shadow_reports_keyword_arguments_of_methods_and_constructors_too() {
    let Some(python) = common::python() else {
        return;
    };
    let root = scratch("shadow-kwargs-class", "python");
    let crate_dir = bridged(&root, "src/textkit/stack.py", "stack-rs", &[]);
    let package = crate_dir.join("python/stack_rs");
    std::fs::create_dir_all(&package).unwrap();
    // A port that refuses a capacity of 10 and answers `push` differently.
    std::fs::write(
        package.join("__init__.py"),
        "class Stack:\n    def __init__(self, capacity=8):\n        if capacity > 5:\n            \
         raise ValueError('too big')\n\n    def push(self, item):\n        return 99\n",
    )
    .unwrap();
    let shadow = rust_anything::shadow::shadow(&crate_dir, None).unwrap();
    let script = "import json, sys\n\
                  sys.path.insert(0, sys.argv[1])\n\
                  import stack_shadow as s\n\
                  seen = []\n\
                  s.on_mismatch(seen.append)\n\
                  s.Stack(capacity=10)\n\
                  s.Stack(capacity=3).push(item='x')\n\
                  print(json.dumps(seen))\n";
    let mut cmd = Command::new(python);
    cmd.args(["-c", script])
        .arg(shadow.path.parent().unwrap())
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env_remove("RUST_ANYTHING_MODE");
    let reports: serde_json::Value = serde_json::from_str(&run(&mut cmd)).unwrap();
    let reports = reports.as_array().unwrap();
    assert_eq!(reports.len(), 2, "{reports:?}");
    assert_eq!(reports[0]["fn"], "Stack constructor");
    assert_eq!(reports[0]["kwargs"], serde_json::json!({ "capacity": 10 }));
    assert_eq!(reports[1]["fn"], "Stack.push");
    assert_eq!(reports[1]["kwargs"], serde_json::json!({ "item": "x" }));
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_python_shadow_reports_keyword_arguments_as_they_were_before_the_call() {
    let Some(python) = common::python() else {
        return;
    };
    let root = std::env::temp_dir().join(format!(
        "rust-anything-switch-kw-mutate-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    // An original that changes the list it is given: the report must still show the input.
    std::fs::write(
        root.join("grow.py"),
        // Bridged as a function that changes nothing (`bridge` keeps one that changes its argument in
        // Python); the mutating original replaces it below, as the shadow reads it when it is called.
        "def grow(items):\n    return len(items) + 1\n",
    )
    .unwrap();
    let crate_dir = bridged(&root, "grow.py", "grow-rs", &[]);
    std::fs::write(
        root.join("grow.py"),
        "def grow(items):\n    items.append('x')\n    return len(items)\n",
    )
    .unwrap();
    let package = crate_dir.join("python/grow_rs");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(
        package.join("__init__.py"),
        "def grow(items):\n    return 99\n",
    )
    .unwrap();
    let shadow = rust_anything::shadow::shadow(&crate_dir, None).unwrap();
    let script = "import json, sys\n\
                  sys.path.insert(0, sys.argv[1])\n\
                  import grow_shadow as s\n\
                  seen = []\n\
                  s.on_mismatch(seen.append)\n\
                  s.grow(items=[])\n\
                  print(json.dumps(seen))\n";
    let mut cmd = Command::new(python);
    cmd.args(["-c", script])
        .arg(shadow.path.parent().unwrap())
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env_remove("RUST_ANYTHING_MODE");
    let reports: serde_json::Value = serde_json::from_str(&run(&mut cmd)).unwrap();
    assert_eq!(reports.as_array().unwrap().len(), 1, "{reports}");
    // `[]` as it was passed in, not `["x"]` as the original left it.
    assert_eq!(reports[0]["kwargs"], serde_json::json!({ "items": [] }));
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_python_shadow_never_fails_a_call_because_a_keyword_cannot_be_encoded() {
    let Some(python) = common::python() else {
        return;
    };
    let root = std::env::temp_dir().join(format!(
        "rust-anything-switch-kw-unencodable-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(
        root.join("grow.py"),
        // Bridged as a function that changes nothing (`bridge` keeps one that changes its argument in
        // Python); the mutating original replaces it below, as the shadow reads it when it is called.
        "def grow(items):\n    return len(items) + 1\n",
    )
    .unwrap();
    let crate_dir = bridged(&root, "grow.py", "grow-rs", &[]);
    std::fs::write(
        root.join("grow.py"),
        "def grow(items):\n    items.append('x')\n    return len(items)\n",
    )
    .unwrap();
    let package = crate_dir.join("python/grow_rs");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(
        package.join("__init__.py"),
        "def grow(items):\n    return 99\n",
    )
    .unwrap();
    let shadow = rust_anything::shadow::shadow(&crate_dir, None).unwrap();
    // The caller's value can be read by the function but not iterated by the shadow's encoder: the
    // shadow must still return the original's answer, and say what it could not show.
    let script = "import json, sys\n\
                  sys.path.insert(0, sys.argv[1])\n\
                  import grow_shadow as s\n\
                  seen = []\n\
                  s.on_mismatch(seen.append)\n\
                  class Items(list):\n    \
                      def __iter__(self):\n        \
                          raise RuntimeError('no iteration')\n\
                  result = s.grow(items=Items())\n\
                  print(json.dumps([result, seen]))\n";
    let mut cmd = Command::new(python);
    cmd.args(["-c", script])
        .arg(shadow.path.parent().unwrap())
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env_remove("RUST_ANYTHING_MODE");
    let out: serde_json::Value = serde_json::from_str(&run(&mut cmd)).unwrap();
    assert_eq!(out[0], 1, "the original's answer: {out}");
    assert_eq!(out[1].as_array().unwrap().len(), 1, "{out}");
    assert_eq!(
        out[1][0]["kwargs"],
        serde_json::json!({ "items": { "$unencodable": "Items" } })
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_ruby_shadow_written_elsewhere_still_finds_the_built_extension() {
    if !common::have("ruby") {
        return;
    }
    let root = scratch("ruby-shadow-out", "ruby");
    let crate_dir = bridged(&root, "lib/textkit/nums.rb", "nums-rs", &[]);
    // `build` puts the extension in `<crate>/ruby`; a plain Ruby file stands in for it.
    let ruby_dir = crate_dir.join("ruby");
    std::fs::create_dir_all(&ruby_dir).unwrap();
    std::fs::write(
        ruby_dir.join("nums_rs_native.rb"),
        "module RustAnythingNativeNumsRs\n  def self.method_missing(_name, *_args)\n    4\n  end\n\n  \
         def self.respond_to_missing?(*)\n    true\n  end\nend\n",
    )
    .unwrap();
    let original = root.join("lib/textkit/nums.rb");
    let load = |shadow: &Path| {
        let mut cmd = Command::new("ruby");
        cmd.args([
            "-e",
            "require ARGV[0]; require ARGV[1]; puts Textkit::Nums.page_count(10, 3)",
        ])
        .arg(&original)
        .arg(shadow)
        .env_remove("RUST_ANYTHING_MODE");
        run(&mut cmd)
    };

    let native_line = |shadow: &Path| {
        std::fs::read_to_string(shadow)
            .unwrap()
            .lines()
            .find(|l| l.starts_with("require_relative"))
            .unwrap_or_default()
            .to_string()
    };

    // The default place, next to the extension: the name alone, as before.
    let default = rust_anything::shadow::shadow(&crate_dir, None).unwrap();
    assert_eq!(
        native_line(&default.path),
        "require_relative \"nums_rs_native\""
    );
    assert_eq!(load(&default.path), "4");

    // Anywhere else: where the extension is, from the shadow's own folder.
    let elsewhere = root.join("elsewhere/nums_shadow.rb");
    let out = rust_anything::shadow::shadow(&crate_dir, Some(&elsewhere)).unwrap();
    assert_eq!(
        native_line(&out.path),
        "require_relative \"../rust/nums-rs/ruby/nums_rs_native\""
    );
    assert_eq!(load(&out.path), "4");
    std::fs::remove_dir_all(root).unwrap();
}

/// A bridged Python unit with a recording of its one export, written the way `record` writes it
/// (the cases, then the fingerprint file), and a stand-in module for the built Rust.
fn recorded_unit(name: &str) -> (PathBuf, PathBuf) {
    let root = scratch(name, "go-fuzzy");
    let crate_dir = bridged(&root, "fuzzy.py", "dedupe-rs", &["levenshtein"]);
    let package = crate_dir.join("python/dedupe_rs");
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(
        package.join("__init__.py"),
        "def dedupe(names, limit):\n    return []\n",
    )
    .unwrap();
    std::fs::write(
        crate_dir.join("cases.jsonl"),
        "{\"fn\":\"dedupe\",\"args\":[[\"ab\",\"ac\"],1],\"ok\":[[\"ab\",\"ac\"]]}\n\
         {\"fn\":\"dedupe\",\"args\":[[],1],\"ok\":[]}\n",
    )
    .unwrap();
    let manifest = bridge::Manifest::load(&crate_dir).unwrap();
    rust_anything::recording::save_fingerprint(&crate_dir, &manifest, None).unwrap();
    (root, crate_dir)
}

fn enable_cli(crate_dir: &Path, extra: &[&str]) -> std::process::Output {
    common::cli()
        .arg("enable")
        .arg(crate_dir)
        .args(extra)
        .output()
        .unwrap()
}

#[test]
fn enable_names_the_crate_in_the_diff_it_points_at() {
    if common::python().is_none() {
        return;
    }
    let (root, crate_dir) = recorded_unit("enable-diff-hint");
    let original = std::fs::read(root.join("fuzzy.py")).unwrap();

    let out = enable_cli(&crate_dir, &[]);
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(!out.status.success(), "{stderr}");
    assert!(
        stderr.contains("recorded cases match; switch it on once they all do"),
        "{stderr}"
    );
    assert!(
        stderr.contains(&format!(
            "(`rust-anything diff {}` shows them)",
            rust_anything::app::cli_path(&crate_dir)
        )),
        "{stderr}"
    );
    assert_eq!(std::fs::read(root.join("fuzzy.py")).unwrap(), original);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn enable_checks_the_recording_before_it_edits_a_source_file() {
    if common::python().is_none() {
        return;
    }
    let (root, crate_dir) = recorded_unit("enable-guard");
    let manifest = bridge::Manifest::load(&crate_dir).unwrap();
    let original = std::fs::read(root.join("fuzzy.py")).unwrap();

    // A freshly bridged crate and an untouched recording pass the same checks `gate` runs.
    enable::guard(&crate_dir, &manifest, false, true).expect("a recording as `record` wrote it");

    // The fingerprint file is deleted, and a failing line with it: `enable` went on before.
    std::fs::remove_file(crate_dir.join("recorded-from.json")).unwrap();
    let out = enable_cli(&crate_dir, &[]);
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(!out.status.success(), "{stderr}");
    assert!(stderr.contains("cannot be verified"), "{stderr}");
    assert_eq!(std::fs::read(root.join("fuzzy.py")).unwrap(), original);

    // `--force` goes on, and says what it went past, in the output and in the audit log.
    let out = enable_cli(&crate_dir, &["--force"]);
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(stdout.contains("FORCED past a failing check"), "{stdout}");
    assert!(stdout.contains("comparison: exact"), "{stdout}");
    let log = common::cli().arg("log").arg(&root).output().unwrap();
    let log = String::from_utf8_lossy(&log.stdout).into_owned();
    assert!(log.contains("note: FORCED past a failing check"), "{log}");

    enable::disable(&crate_dir).unwrap();
    std::fs::remove_file(crate_dir.join("cases.jsonl")).unwrap();
    let out = enable_cli(&crate_dir, &[]);
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(!out.status.success(), "{stderr}");
    assert!(
        stderr.contains("no cases.jsonl: nothing was recorded"),
        "{stderr}"
    );
    assert_eq!(std::fs::read(root.join("fuzzy.py")).unwrap(), original);
    let out = enable_cli(&crate_dir, &["--force"]);
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        stdout.contains("FORCED past a failing check: no cases.jsonl"),
        "{stdout}"
    );
    let log = common::cli().arg("log").arg(&root).output().unwrap();
    let log = String::from_utf8_lossy(&log.stdout).into_owned();
    assert!(
        log.contains("note: FORCED past a failing check: no cases.jsonl"),
        "{log}"
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn enable_prints_a_loosened_comparison_once_and_keeps_it_in_json() {
    if common::python().is_none() {
        return;
    }
    let (root, crate_dir) = recorded_unit("enable-loosened-output");
    std::fs::write(
        crate_dir.join("known-diffs.jsonl"),
        "{\"fn\":\"dedupe\",\"args\":[[\"ab\",\"ac\"],1],\"actual\":{\"ok\":[]},\"reason\":\"demo\"}\n",
    )
    .unwrap();
    let line = "comparison loosened: 1 known difference in known-diffs.jsonl";

    let out = enable_cli(&crate_dir, &["--force"]);
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(stdout.matches(line).count(), 1, "{stdout}");

    let out = enable_cli(&crate_dir, &["--force", "--json"]);
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert!(
        json["notes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|note| note == line),
        "{stdout}"
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn enable_refuses_a_stale_an_edited_and_a_cheating_port() {
    if common::python().is_none() {
        return;
    }
    let (root, crate_dir) = recorded_unit("enable-guard2");
    let manifest = bridge::Manifest::load(&crate_dir).unwrap();
    let refused = |why: &str| {
        let err = enable::guard(&crate_dir, &manifest, false, true).unwrap_err();
        let text = format!("{err:#}");
        assert!(text.contains(why), "{why}: {text}");
        // With force the same problem is a note, not an error.
        let notes = enable::guard(&crate_dir, &manifest, true, true).unwrap();
        assert!(
            notes
                .iter()
                .any(|n| n.starts_with("FORCED past a failing check")),
            "{notes:?}"
        );
    };
    // A case removed from the recording.
    let cases = std::fs::read_to_string(crate_dir.join("cases.jsonl")).unwrap();
    std::fs::write(
        crate_dir.join("cases.jsonl"),
        cases.lines().skip(1).collect::<Vec<_>>().join("\n") + "\n",
    )
    .unwrap();
    refused("edited or removed");
    std::fs::write(crate_dir.join("cases.jsonl"), &cases).unwrap();
    // The original changed after it was recorded.
    let source = std::fs::read_to_string(root.join("fuzzy.py")).unwrap();
    std::fs::write(
        root.join("fuzzy.py"),
        format!("{source}\n# upstream change\n"),
    )
    .unwrap();
    refused("changed since it was recorded");
    std::fs::write(root.join("fuzzy.py"), &source).unwrap();
    enable::guard(&crate_dir, &manifest, false, true).unwrap();
    // A port that starts the original instead of porting it.
    std::fs::write(
        crate_dir.join("src/port.rs"),
        "pub fn dedupe() { let _ = std::process::Command::new(\"python3\").arg(\"fuzzy.py\").output(); }\n",
    )
    .unwrap();
    refused("starts a program");
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn switching_a_unit_on_does_not_make_its_recording_look_stale() {
    if common::python().is_none() {
        return;
    }
    // `enable` writes a block into the original, and `gate` then failed on `recording` for every
    // enabled unit (and `go` could not run twice).
    let (root, crate_dir) = recorded_unit("enable-stale");
    let manifest = bridge::Manifest::load(&crate_dir).unwrap();
    enable::enable(&crate_dir).unwrap();
    assert!(enable::is_enabled(&crate_dir).unwrap());
    assert_eq!(rust_anything::recording::stale(&crate_dir, &manifest), None);
    enable::guard(&crate_dir, &manifest, false, true)
        .expect("still the recording of this original");
    enable::disable(&crate_dir).unwrap();
    assert_eq!(rust_anything::recording::stale(&crate_dir, &manifest), None);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn switching_a_ts_unit_on_does_not_create_error_paths_from_the_enable_block() {
    if !common::have("node") {
        return;
    }
    let root = scratch("enable-error-paths", "mini");
    let crate_dir = bridged(&root, "packages/a/src/util.ts", "util-rs", &[]);
    let manifest = bridge::Manifest::load(&crate_dir).unwrap();
    stand_in_node(&crate_dir, &["rangeOf", "words", "count"]);
    enable::enable(&crate_dir).unwrap();
    assert!(enable::is_enabled(&crate_dir).unwrap());

    let exports: Vec<(String, String, u32)> = manifest
        .exports
        .iter()
        .map(|f| (f.name.clone(), f.file.clone(), f.line))
        .collect();
    let raised = rust_anything::error_paths::raises(manifest.language, &manifest.root, &exports);
    assert!(
        raised.is_empty(),
        "enable block should not look like an export error path: {raised:?}"
    );
    let sites =
        rust_anything::error_paths::raise_sites(manifest.language, &manifest.root, &exports);
    assert!(
        sites.is_empty(),
        "enable block should not produce raise sites: {sites:?}"
    );

    enable::disable(&crate_dir).unwrap();
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn bridging_an_already_enabled_ts_file_records_original_export_lines() {
    if !common::have("node") {
        return;
    }
    let root = scratch("bridge-enabled-lines", "mini");
    let first_dir = bridged(&root, "packages/a/src/util.ts", "util-rs", &[]);
    let first = bridge::Manifest::load(&first_dir).unwrap();
    stand_in_node(&first_dir, &["rangeOf", "words", "count"]);
    enable::enable(&first_dir).unwrap();

    let second_dir = bridged(&root, "packages/a/src/util.ts", "util-rs-2", &[]);
    let second = bridge::Manifest::load(&second_dir).unwrap();
    let first_lines: Vec<(String, u32)> = first
        .exports
        .iter()
        .map(|f| (f.name.clone(), f.line))
        .collect();
    let second_lines: Vec<(String, u32)> = second
        .exports
        .iter()
        .map(|f| (f.name.clone(), f.line))
        .collect();
    assert_eq!(second_lines, first_lines);

    enable::disable(&first_dir).unwrap();
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn enable_says_the_module_does_not_load_instead_of_printing_on() {
    // The block falls back to the original on any load error. A unit shipped without its module
    // therefore runs the original everywhere, and `enable` used to say "On".
    if common::have("node") {
        let root = scratch("probe-ts", "mini");
        let crate_dir = bridged(&root, "packages/a/src/util.ts", "util-rs", &[]);
        let file = root.join("packages/a/src/util.ts");
        let before = std::fs::read(&file).unwrap();
        let err = enable::enable(&crate_dir).unwrap_err().to_string();
        assert!(err.contains("does not load"), "{err}");
        assert!(err.contains("rust-anything build"), "{err}");
        assert_eq!(std::fs::read(&file).unwrap(), before, "no file was edited");
        // A module that lacks one of the functions would rebind it to `undefined`.
        stand_in_node(&crate_dir, &["count", "words"]);
        let err = enable::enable(&crate_dir).unwrap_err().to_string();
        assert!(err.contains("does not provide rangeOf"), "{err}");
        assert_eq!(std::fs::read(&file).unwrap(), before);
        std::fs::remove_dir_all(root).unwrap();
    }
    if common::python().is_some() {
        let root = scratch("probe-py", "go-fuzzy");
        let crate_dir = bridged(&root, "fuzzy.py", "dedupe-rs", &["levenshtein"]);
        let before = std::fs::read(root.join("fuzzy.py")).unwrap();
        let err = enable::enable(&crate_dir).unwrap_err().to_string();
        assert!(err.contains("does not load"), "{err}");
        assert_eq!(std::fs::read(root.join("fuzzy.py")).unwrap(), before);
        stand_in_python(&crate_dir, "dedupe_rs", &["dedupe"]);
        enable::enable(&crate_dir).unwrap();
        std::fs::remove_dir_all(root).unwrap();
    }
}

#[test]
fn the_python_shadow_compares_the_calls_where_the_original_raises() {
    // Validation failures are where a port most likely differs, and they were never compared:
    // the original's exception left `_call` before Rust ran, and `stats["calls"]` stayed 0.
    let Some(python) = common::python() else {
        return;
    };
    let root = scratch("shadow-raises", "go-fuzzy");
    let crate_dir = bridged(&root, "fuzzy.py", "dedupe-rs", &["levenshtein"]);
    let package = crate_dir.join("python/dedupe_rs");
    std::fs::create_dir_all(&package).unwrap();
    // `dedupe(None, 1)` raises TypeError in the original. The port raises it the same way for
    // `None`, and returns an empty list for a number.
    std::fs::write(
        package.join("__init__.py"),
        "def dedupe(names, limit):\n    if names is None:\n        raise TypeError(\"object of type 'NoneType' has no len()\")\n    return []\n",
    )
    .unwrap();
    let shadow = rust_anything::shadow::shadow(&crate_dir, None).unwrap();
    let script = "import json, sys\n\
                  sys.path.insert(0, sys.argv[1])\n\
                  import dedupe_shadow as s\n\
                  seen = []\n\
                  s.on_mismatch(seen.append)\n\
                  caught = []\n\
                  for bad in (None, 5):\n\
                  \x20   try:\n\
                  \x20       s.dedupe(bad, 1)\n\
                  \x20   except TypeError as e:\n\
                  \x20       caught.append(str(e))\n\
                  print(json.dumps({'caught': caught, 'seen': seen, 'calls': s.stats['calls']}))\n";
    let mut cmd = Command::new(python);
    cmd.args(["-c", script])
        .arg(shadow.path.parent().unwrap())
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env_remove("RUST_ANYTHING_MODE");
    let out: serde_json::Value = serde_json::from_str(&run(&mut cmd)).unwrap();
    // Callers still get the original's exception both times.
    assert_eq!(out["caught"].as_array().unwrap().len(), 2, "{out}");
    // Both calls were compared: the first agrees, the second is a mismatch (the port returned
    // where the original raised).
    assert_eq!(out["calls"], 2, "{out}");
    let seen = out["seen"].as_array().unwrap();
    assert_eq!(seen.len(), 1, "{out}");
    assert!(seen[0]["expected"]["error"].as_str().is_some(), "{out}");
    assert_eq!(seen[0]["actual"], serde_json::json!({ "ok": [] }), "{out}");
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_python_shadow_uses_the_driver_encoder_for_paths_and_decimals() {
    let Some(python) = common::python() else {
        return;
    };
    let raw_root = std::env::temp_dir().join(format!(
        "rust-anything-switch-shadow-driver-enc-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&raw_root);
    std::fs::create_dir_all(&raw_root).unwrap();
    let root = raw_root.canonical().unwrap();
    std::fs::write(
        root.join("places.py"),
        "import decimal\nimport pathlib\n\n\
         def where(name: str) -> pathlib.Path:\n    return pathlib.Path(\"/srv\") / name\n\n\
         def amount(text: str) -> decimal.Decimal:\n    return decimal.Decimal(text)\n",
    )
    .unwrap();
    let crate_dir = bridged(&root, "places.py", "places-rs", &[]);
    let package = crate_dir.join("python/places_rs");
    std::fs::create_dir_all(&package).unwrap();
    // Wrong port: different Path root and different Decimal value. Without the driver's `enc`,
    // both collapsed to `{"$repr": "<type>"}` and compared equal with zero mismatches.
    std::fs::write(
        package.join("__init__.py"),
        "import decimal\nimport pathlib\n\n\
         def where(name):\n    return pathlib.Path(\"/tmp\") / name\n\n\
         def amount(_text):\n    return decimal.Decimal(\"2\")\n",
    )
    .unwrap();
    let shadow = rust_anything::shadow::shadow(&crate_dir, None).unwrap();
    let script = "import json, sys\n\
                  sys.path.insert(0, sys.argv[1])\n\
                  import places_shadow as s\n\
                  seen = []\n\
                  s.on_mismatch(seen.append)\n\
                  got_path = str(s.where('a'))\n\
                  got_dec = str(s.amount('1.10'))\n\
                  print(json.dumps({'path': got_path, 'dec': got_dec, 'seen': seen, 'stats': s.stats}))\n";
    let mut wrong_cmd = Command::new(python);
    wrong_cmd
        .args(["-c", script])
        .arg(shadow.path.parent().unwrap())
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env_remove("RUST_ANYTHING_MODE");
    let wrong: serde_json::Value = serde_json::from_str(&run(&mut wrong_cmd)).unwrap();
    assert_eq!(wrong["path"], "/srv/a");
    assert_eq!(wrong["dec"], "1.10");
    assert_eq!(
        wrong["stats"],
        serde_json::json!({ "calls": 2, "mismatches": 2 }),
        "{wrong}"
    );
    let seen = wrong["seen"].as_array().unwrap();
    assert_eq!(seen.len(), 2, "{wrong}");
    assert_eq!(
        seen[0]["expected"],
        serde_json::json!({ "ok": { "$path": "/srv/a" } }),
        "{wrong}"
    );
    assert_eq!(
        seen[0]["actual"],
        serde_json::json!({ "ok": { "$path": "/tmp/a" } }),
        "{wrong}"
    );
    assert_eq!(
        seen[1]["expected"],
        serde_json::json!({ "ok": { "$decimal": "1.10" } }),
        "{wrong}"
    );
    assert_eq!(
        seen[1]["actual"],
        serde_json::json!({ "ok": { "$decimal": "2" } }),
        "{wrong}"
    );

    // Matching port: reports zero mismatches.
    std::fs::write(
        package.join("__init__.py"),
        "import decimal\nimport pathlib\n\n\
         def where(name):\n    return pathlib.Path(\"/srv\") / name\n\n\
         def amount(text):\n    return decimal.Decimal(text)\n",
    )
    .unwrap();
    let mut right_cmd = Command::new(python);
    right_cmd
        .args(["-c", script])
        .arg(shadow.path.parent().unwrap())
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env_remove("RUST_ANYTHING_MODE");
    let right: serde_json::Value = serde_json::from_str(&run(&mut right_cmd)).unwrap();
    assert_eq!(
        right["stats"],
        serde_json::json!({ "calls": 2, "mismatches": 0 }),
        "{right}"
    );
    assert_eq!(right["seen"], serde_json::json!([]), "{right}");
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn the_typescript_shadow_compares_the_calls_where_the_original_throws() {
    if !common::have("node") {
        return;
    }
    let root = scratch("shadow-throws", "mini");
    let crate_dir = bridged(&root, "packages/a/src/util.ts", "util-rs", &[]);
    let source = std::fs::read_to_string(root.join("packages/a/src/util.ts")).unwrap();
    // Any export of the fixture works: make `count` throw on a non-string in the original.
    assert!(source.contains("count"), "{source}");
    let shadow = rust_anything::shadow::shadow(&crate_dir, None).unwrap();
    let text = std::fs::read_to_string(&shadow.path).unwrap();
    // The generated module runs the original inside a try, and compares what it threw.
    assert!(
        text.contains("catch (error) {\n    check(name, args, thrown(error)"),
        "{text}"
    );
    assert!(text.contains("function thrown("), "{text}");
    assert!(
        !text.contains("const expected = legacy(...args)\n"),
        "the original must not run outside the try:\n{text}"
    );
    // And it runs: the port does not throw where the original does, which is a mismatch the
    // callers never see, and the caller still gets the original's error.
    stand_in_node(&crate_dir, &["count", "words", "rangeOf"]);
    let out = Command::new("node")
        .args(["--no-warnings", "--input-type=module", "-e"])
        .arg("import { pathToFileURL } from 'node:url'; const s = await import(pathToFileURL(process.argv[1]).href); let threw = false; try { s.count(undefined) } catch (e) { threw = true } console.log(threw, JSON.stringify(s.shadowStats))")
        .arg(&shadow.path)
        .current_dir(&root)
        .env_remove("RUST_ANYTHING_MODE")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "true {\"calls\":1,\"mismatches\":1}"
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn enable_on_a_c_crate_says_how_c_switches_not_import_or_mode() {
    let dir = std::env::temp_dir().join(format!(
        "rust-anything-switch-c-enable-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("calc.c"),
        "int add(int a, int b) { return a + b; }\n",
    )
    .unwrap();
    let crate_dir = bridge::bridge(&bridge::Options {
        root: &dir,
        unit: "calc.c",
        kind: None,
        out: None,
        name: None,
        force: true,
        keep: Vec::new(),
        lang: Some(rust_anything::lang::Lang::C),
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    })
    .unwrap()
    .crate_dir;

    let out = common::cli()
        .args(["enable"])
        .arg(&crate_dir)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(!out.status.success(), "{stderr}");
    assert!(stderr.contains("shadow/flags.txt"), "{stderr}");
    assert!(stderr.contains("libcalc_rs.a"), "{stderr}");
    assert!(
        stderr.contains(crate_dir.to_string_lossy().as_ref()),
        "{stderr}"
    );
    assert!(
        stderr.contains("compile the original C sources"),
        "{stderr}"
    );
    assert!(
        stderr.contains("link the shadow with those compiled objects"),
        "{stderr}"
    );
    assert!(!stderr.contains("RUST_ANYTHING_MODE"), "{stderr}");
    assert!(!stderr.contains("import"), "{stderr}");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_java_shadow_names_the_support_folder_that_bridge_wrote() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/java");
    let dir = common::Scratch::new(std::env::temp_dir().join(format!(
        "rust-anything-switch-java-support-{}",
        std::process::id()
    )));
    bridge::bridge(&bridge::Options {
        root: &root,
        unit: "src/main/java/com/example/text/Strings.java",
        kind: None,
        out: Some(dir.join("strings-rs")),
        name: None,
        force: false,
        keep: Vec::new(),
        lang: None,
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    })
    .unwrap();
    let crate_dir = dir.join("strings-rs");
    let out = common::cli()
        .arg("shadow")
        .arg(&crate_dir)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(out.status.success(), "{stdout}{:?}", out.stderr);

    let support = crate_dir.join("java").join("rustanything");
    assert!(support.is_dir(), "missing {}", support.display());
    assert!(
        stdout.contains(&format!(
            "originals and {}.",
            rust_anything::app::cli_path(&support)
        )),
        "{stdout}"
    );
    assert!(!stdout.contains("java/rust-anything"), "{stdout}");
}
