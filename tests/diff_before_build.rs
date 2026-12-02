//! `diff`, `bench` and `fuzz` on an unbuilt crate stop before starting node, python or go,
//! with `no built library in <dir> (run `rust-anything build <crate>` first)`.

mod common;

use std::path::{Path, PathBuf};

use rust_anything::bridge::{self, Kind};
use rust_anything::fuzz::{self, FuzzOptions};
use rust_anything::harness::{self, BenchOptions, DiffOptions, RecordOptions};

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mini")
}

fn bridged_ts(name: &str, kind: Kind) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rust-anything-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    bridge::bridge(&bridge::Options {
        root: &fixture(),
        unit: "packages/a/src/util.ts",
        kind: Some(kind),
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
    dir
}

#[test]
fn unbuilt_ts_napi_crate_reports_run_build_first() {
    if !common::have("node") {
        return;
    }
    let dir = bridged_ts("unbuilt-napi", Kind::Napi);
    harness::record(&RecordOptions {
        crate_dir: &dir,
        count: 2,
        inputs: None,
        module: None,
        resolve_from: None,
        node_args: &[],
        sandbox: false,
    })
    .unwrap();

    let expected = format!(
        "no built library in {} (run `rust-anything build {}` first)",
        dir.display(),
        rust_anything::app::cli_path(&dir)
    );

    let diff_err = harness::diff(&DiffOptions {
        crate_dir: &dir,
        module: None,
        ignore_key_order: false,
        float_tolerance: None,
        node_args: &[],
    })
    .unwrap_err();
    assert_eq!(diff_err.to_string(), expected);

    let bench_err = harness::bench(&BenchOptions {
        crate_dir: &dir,
        min_ms: 1,
        resolve_from: None,
        node_args: &[],
    })
    .unwrap_err();
    assert_eq!(bench_err.to_string(), expected);

    let fuzz_err = fuzz::fuzz(&FuzzOptions {
        crate_dir: &dir,
        cases: 2,
        seed: Some(1),
        time: None,
        keep: None,
        resolve_from: None,
        node_args: &[],
        sandbox: false,
        generator: None,
    })
    .unwrap_err();
    assert_eq!(fuzz_err.to_string(), expected);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn unbuilt_ts_wasm_crate_reports_run_build_first() {
    let dir = bridged_ts("unbuilt-wasm", Kind::Wasm);
    std::fs::write(dir.join(harness::CASES), "{\"fn\":\"test\",\"args\":[]}\n").unwrap();

    let expected = format!(
        "no built library in {} (run `rust-anything build {}` first)",
        dir.join("pkg").display(),
        rust_anything::app::cli_path(&dir)
    );

    let diff_err = harness::diff(&DiffOptions {
        crate_dir: &dir,
        module: None,
        ignore_key_order: false,
        float_tolerance: None,
        node_args: &[],
    })
    .unwrap_err();
    assert_eq!(diff_err.to_string(), expected);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn unbuilt_python_crate_reports_run_build_first() {
    let dir = std::env::temp_dir().join(format!("rust-anything-unbuilt-py-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let manifest = serde_json::json!({
        "schema": "rust-anything/bridge@1",
        "root": ".",
        "unit": "test.py",
        "language": "python",
        "kind": "pyo3",
        "crate_name": "test-rs",
        "exports": []
    });
    std::fs::write(
        dir.join(rust_anything::bridge::MANIFEST),
        manifest.to_string(),
    )
    .unwrap();
    std::fs::write(dir.join(harness::CASES), "{\"fn\":\"test\",\"args\":[]}\n").unwrap();

    let expected = format!(
        "no built library in {} (run `rust-anything build {}` first)",
        dir.join("python").join("test_rs").display(),
        rust_anything::app::cli_path(&dir)
    );

    let diff_err = harness::diff(&DiffOptions {
        crate_dir: &dir,
        module: None,
        ignore_key_order: false,
        float_tolerance: None,
        node_args: &[],
    })
    .unwrap_err();
    assert_eq!(diff_err.to_string(), expected);

    let bench_err = harness::bench(&BenchOptions {
        crate_dir: &dir,
        min_ms: 1,
        resolve_from: None,
        node_args: &[],
    })
    .unwrap_err();
    assert_eq!(bench_err.to_string(), expected);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn unbuilt_go_crate_reports_run_build_first() {
    let dir = std::env::temp_dir().join(format!("rust-anything-unbuilt-go-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let manifest = serde_json::json!({
        "schema": "rust-anything/bridge@1",
        "root": ".",
        "unit": "test.go",
        "language": "go",
        "kind": "c-abi",
        "crate_name": "test-rs",
        "exports": []
    });
    std::fs::write(
        dir.join(rust_anything::bridge::MANIFEST),
        manifest.to_string(),
    )
    .unwrap();
    std::fs::write(dir.join(harness::CASES), "{\"fn\":\"test\",\"args\":[]}\n").unwrap();

    let expected = format!(
        "no built library in {} (run `rust-anything build {}` first)",
        dir.join("target/release").display(),
        rust_anything::app::cli_path(&dir)
    );

    let diff_err = harness::diff(&DiffOptions {
        crate_dir: &dir,
        module: None,
        ignore_key_order: false,
        float_tolerance: None,
        node_args: &[],
    })
    .unwrap_err();
    assert_eq!(diff_err.to_string(), expected);

    let bench_err = harness::bench(&BenchOptions {
        crate_dir: &dir,
        min_ms: 1,
        resolve_from: None,
        node_args: &[],
    })
    .unwrap_err();
    assert_eq!(bench_err.to_string(), expected);

    let _ = std::fs::remove_dir_all(&dir);
}

const STAND_IN: &str = "exports.rangeOf = (text, word) => { const start = text.indexOf(word); \
    return { start, end: start + word.length, rest: text.slice(start) } }\n\
    exports.words = text => [...text.matchAll(/(?<=\\$)\\w+/g)].map(m => m[0])\n\
    exports.count = text => text.split(' ').length - 1\n";

fn diff_module(dir: &Path, module: &Path) -> anyhow::Result<harness::DiffOutcome> {
    harness::diff(&DiffOptions {
        crate_dir: dir,
        module: Some(module),
        ignore_key_order: false,
        float_tolerance: None,
        node_args: &[],
    })
}

/// A port that ends the process with status 0 before the driver writes its verdict must not
/// be given the previous run's green result.
#[test]
fn a_port_that_exits_zero_does_not_reuse_the_previous_green_verdict() {
    if !common::have("node") {
        return;
    }
    let dir = bridged_ts("exit-zero", Kind::Napi);
    harness::record(&RecordOptions {
        crate_dir: &dir,
        count: 4,
        inputs: None,
        module: None,
        resolve_from: None,
        node_args: &[],
        sandbox: false,
    })
    .unwrap();
    let good = dir.join("good.cjs");
    std::fs::write(&good, STAND_IN).unwrap();
    let first = diff_module(&dir, &good).unwrap();
    assert!(first.total > 0 && first.passed == first.total, "{first:?}");

    let quits = dir.join("quits.cjs");
    std::fs::write(&quits, "process.exit(0)\n").unwrap();
    let error = diff_module(&dir, &quits).unwrap_err().to_string();
    assert!(error.contains("wrote no result this run"), "{error}");

    let _ = std::fs::remove_dir_all(&dir);
}

fn thrower_project() -> (PathBuf, PathBuf) {
    let root = std::env::temp_dir().join(format!("rust-anything-errors-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(
        root.join("package.json"),
        "{\"name\": \"checks\", \"type\": \"module\"}\n",
    )
    .unwrap();
    std::fs::write(
        root.join("check.ts"),
        "export function check(n: number): number {\n  if (n < 0) throw new RangeError('negative')\n  \
         if (n > 100) throw new Error('too big')\n  return n\n}\n",
    )
    .unwrap();
    std::fs::write(
        root.join("inputs.jsonl"),
        "{\"fn\": \"check\", \"args\": [-1]}\n{\"fn\": \"check\", \"args\": [200]}\n{\"fn\": \"check\", \"args\": [5]}\n",
    )
    .unwrap();
    let dir = root.join("port");
    bridge::bridge(&bridge::Options {
        root: &root,
        unit: "check.ts",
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
    harness::record(&RecordOptions {
        crate_dir: &dir,
        count: 0,
        inputs: Some(&root.join("inputs.jsonl")),
        module: None,
        resolve_from: None,
        node_args: &[],
        sandbox: false,
    })
    .unwrap();
    (root, dir)
}

fn port_throwing(dir: &Path, body: &str) -> harness::DiffOutcome {
    let module = dir.join("stand-in.cjs");
    std::fs::write(&module, format!("exports.check = n => {{ {body} }}\n")).unwrap();
    diff_module(dir, &module).unwrap()
}

/// The error class is part of the recording: a port that throws another class, or a panic, is
/// not "also throwing".
#[test]
fn a_port_must_throw_the_recorded_error_class_and_never_panic() {
    if !common::have("node") {
        return;
    }
    let (root, dir) = thrower_project();
    let recorded = std::fs::read_to_string(dir.join(harness::CASES)).unwrap();
    assert!(
        recorded.contains("\"error_type\":\"RangeError\""),
        "{recorded}"
    );
    assert!(recorded.contains("\"error_type\":\"Error\""), "{recorded}");

    let exact = "if (n < 0) throw new RangeError('x'); if (n > 100) throw new Error('y'); return n";
    let good = port_throwing(&dir, exact);
    assert_eq!((good.passed, good.failed), (3, 0), "{good:?}");
    assert_eq!(good.untyped_errors, 0);

    // Always a TypeError: right that it throws, wrong class for both recorded errors.
    let wrong = port_throwing(
        &dir,
        "if (n < 0 || n > 100) throw new TypeError('x'); return n",
    );
    assert_eq!((wrong.passed, wrong.failed), (1, 2), "{wrong:?}");
    // A plain Error where a RangeError was recorded.
    let plain = port_throwing(&dir, "if (n < 0 || n > 100) throw new Error('x'); return n");
    assert_eq!((plain.passed, plain.failed), (2, 1), "{plain:?}");
    // A wasm trap is how a Rust panic arrives under wasm32: never an agreeing error.
    let trap = port_throwing(
        &dir,
        "if (n < 0 || n > 100) throw new WebAssembly.RuntimeError('unreachable'); return n",
    );
    assert_eq!((trap.passed, trap.failed), (1, 2), "{trap:?}");
    let panic = port_throwing(
        &dir,
        "if (n < 0 || n > 100) throw new Error('Rust panic: boom'); return n",
    );
    assert_eq!((panic.passed, panic.failed), (1, 2), "{panic:?}");

    // A recording from before error classes were kept: any non-panic throw agrees, and the
    // verdict says how many cases it did not hold to a class.
    let stripped = recorded
        .replace(",\"error_type\":\"RangeError\"", "")
        .replace(",\"error_type\":\"Error\"", "");
    std::fs::write(dir.join(harness::CASES), stripped).unwrap();
    let legacy = port_throwing(
        &dir,
        "if (n < 0 || n > 100) throw new TypeError('x'); return n",
    );
    assert_eq!((legacy.passed, legacy.failed), (3, 0), "{legacy:?}");
    assert_eq!(legacy.untyped_errors, 2);
    assert!(
        legacy
            .notes
            .iter()
            .any(|n| n.contains("carry no error class")),
        "{:?}",
        legacy.notes
    );

    let _ = std::fs::remove_dir_all(&root);
}

/// A crate directory for `language`/`kind` whose built library (`library`, relative to it) is
/// older than `src/port.rs` (or than `touch`, a path dependency's source).
fn stale_crate(
    name: &str,
    language: &str,
    kind: &str,
    library: &str,
    with_dependency: bool,
) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("rust-anything-stale-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let manifest = serde_json::json!({
        "schema": "rust-anything/bridge@1",
        "root": ".",
        "unit": "test",
        "language": language,
        "kind": kind,
        "crate_name": "test-rs",
        "exports": []
    });
    std::fs::write(
        dir.join(rust_anything::bridge::MANIFEST),
        manifest.to_string(),
    )
    .unwrap();
    std::fs::write(
        dir.join(harness::CASES),
        "{\"fn\":\"test\",\"args\":[],\"ok\":1}\n",
    )
    .unwrap();
    let dependency = if with_dependency {
        let sibling = dir.join("dep");
        std::fs::create_dir_all(sibling.join("src")).unwrap();
        std::fs::write(sibling.join("Cargo.toml"), "[package]\nname = \"dep\"\n").unwrap();
        std::fs::write(sibling.join("src/lib.rs"), "").unwrap();
        std::fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname = \"test-rs\"\n[dependencies]\ndep = { path = \"dep\" }\n",
        )
        .unwrap();
        std::fs::write(dir.join("src/port.rs"), "").unwrap();
        Some(sibling.join("src/lib.rs"))
    } else {
        std::fs::write(dir.join("Cargo.toml"), "[package]\nname = \"test-rs\"\n").unwrap();
        std::fs::write(dir.join("src/port.rs"), "").unwrap();
        None
    };
    let built = dir.join(library);
    std::fs::create_dir_all(built.parent().unwrap()).unwrap();
    std::fs::write(&built, "").unwrap();
    // The library was built a minute ago; the port, or the crate it depends on, changed since.
    let now = std::time::SystemTime::now();
    let set = |path: &Path, at: std::time::SystemTime| {
        std::fs::OpenOptions::new()
            .write(true)
            .open(path)
            .unwrap()
            .set_modified(at)
            .unwrap();
    };
    let minute = std::time::Duration::from_secs(60);
    set(&built, now - minute);
    for old in ["Cargo.toml", "src/port.rs"] {
        set(&dir.join(old), now - 2 * minute);
    }
    set(&dir.join(rust_anything::bridge::MANIFEST), now - 2 * minute);
    match dependency {
        Some(source) => set(&source, now),
        None => set(&dir.join("src/port.rs"), now),
    }
    dir
}

/// A forgotten `build` must be noticed for every kind of crate, not only napi and PyO3: the
/// previous port would be tested and its verdict shown as this one's.
#[test]
fn diff_refuses_a_library_older_than_the_port_for_every_kind() {
    let shapes = [
        ("wasm", "ts", "wasm", "pkg/test_rs.js", false),
        ("go", "go", "ffi", "target/release/libtest_rs.so", false),
        ("c", "c", "c-abi", "target/release/libtest_rs.so", false),
        ("java", "java", "ffi", "target/release/libtest_rs.so", false),
        (
            "kotlin",
            "kotlin",
            "ffi",
            "target/release/libtest_rs.so",
            false,
        ),
        ("ruby", "ruby", "ffi", "ruby/test_rs_native.so", false),
        // The port lives in a crate it depends on by path.
        ("split", "go", "ffi", "target/release/libtest_rs.so", true),
    ];
    for (name, language, kind, library, split) in shapes {
        let dir = stale_crate(name, language, kind, library, split);
        let error = harness::diff(&DiffOptions {
            crate_dir: &dir,
            module: None,
            ignore_key_order: false,
            float_tolerance: None,
            node_args: &[],
        })
        .unwrap_err()
        .to_string();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(
            error.contains("older than the crate's sources")
                && error.contains("rust-anything build"),
            "{name}: {error}"
        );
    }
}

/// A fuzz run whose inputs the original could not be recorded on tested nothing, and is an error;
/// a run with nothing new to try says so instead (`main` prints "No fresh cases", exit 0).
#[test]
fn a_fuzz_run_that_compared_nothing_is_not_reported_as_a_pass() {
    if !common::have("node") {
        return;
    }
    let dir = bridged_ts("fuzz-nothing", Kind::Napi);
    harness::record(&RecordOptions {
        crate_dir: &dir,
        count: 2,
        inputs: None,
        module: None,
        resolve_from: None,
        node_args: &[],
        sandbox: false,
    })
    .unwrap();
    common::mark_built(&dir);
    std::fs::write(dir.join("index.cjs"), STAND_IN).unwrap();
    let fuzz = |keep: Option<fuzz::Keep>| {
        fuzz::fuzz(&FuzzOptions {
            crate_dir: &dir,
            cases: 3,
            seed: Some(5),
            time: None,
            keep,
            resolve_from: None,
            node_args: &[],
            sandbox: false,
            generator: None,
        })
    };
    // Nothing is kept, so the same seed finds the same fresh cases, and they are all new.
    let first = fuzz(Some(fuzz::Keep::All)).unwrap();
    assert!(first.cases > 0 && first.failed == 0, "{first:?}");
    // The cases it kept are now in the recording: nothing is left to try. That is an honest
    // "no fresh cases" (cases == 0, nothing dropped), never a "0/0 match" pass.
    let again = fuzz(None).unwrap();
    assert_eq!(
        (again.cases, again.failed, again.dropped),
        (0, 0, 0),
        "{again:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
