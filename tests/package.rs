//! `package`: the layouts it writes, and a napi port installed from its npm tarballs that
//! replays its recording, then falls back to the original where no binary fits.

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use rust_anything::bridge::{self, Kind};
use rust_anything::harness::{self, DiffOptions, RecordOptions};
use rust_anything::package::{self, Options, STAMP};

fn project(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "rust-anything-package-{name}-{}",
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

fn bridged(root: &Path, unit: &str, kind: Kind) -> PathBuf {
    let dir = root.join("port");
    bridge::bridge(&bridge::Options {
        root,
        unit,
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

/// Stands in for a finished port in tests that only look at what `package` writes: the stub's
/// `unimplemented!` is what `package` refuses.
fn pretend_ported(crate_dir: &Path) {
    let path = crate_dir.join("src/port.rs");
    let text = std::fs::read_to_string(&path).unwrap();
    let ported = regex::Regex::new(r"unimplemented!\([^)]*\)")
        .unwrap()
        .replace_all(&text, "std::process::abort()")
        .into_owned();
    std::fs::write(path, ported).unwrap();
}

fn options(crate_dir: &Path) -> Options<'_> {
    Options {
        crate_dir,
        name: None,
        version: None,
        out: None,
        dry_run: false,
        fallback: None,
        bin: Vec::new(),
        original: None,
    }
}

fn run(dir: &Path, program: &str, args: &[&str]) -> String {
    let output = Command::new(program)
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap_or_else(|e| panic!("{program}: {e}"));
    assert!(
        output.status.success(),
        "{program} {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

fn replay(crate_dir: &Path, module: &Path) -> (usize, usize) {
    let outcome = harness::diff(&DiffOptions {
        crate_dir,
        module: Some(module),
        ignore_key_order: false,
        node_args: &[],
        float_tolerance: None,
    })
    .unwrap();
    assert_eq!(outcome.failed, 0, "{:#?}", outcome.mismatches);
    (outcome.passed, outcome.total)
}

#[test]
fn napi_package_installs_from_tarballs_and_falls_back_to_the_original() {
    if !common::have("node") || !common::have("npm") {
        return;
    }
    let Some(host) = package::host_key() else {
        return;
    };
    let root = project(
        "napi",
        &[
            ("package.json", r#"{"name":"shout","version":"2.3.4"}"#),
            (
                "src/shout.js",
                "/**\n * @param {string} text\n * @returns {string}\n */\nexport function shout(text) {\n  return text + \"!\";\n}\n",
            ),
        ],
    );
    let dir = bridged(&root, "src/shout.js", Kind::Napi);
    harness::record(&RecordOptions {
        crate_dir: &dir,
        count: 30,
        inputs: None,
        module: None,
        resolve_from: None,
        node_args: &[],
        sandbox: false,
    })
    .unwrap();
    let port_path = dir.join("src/port.rs");
    let port = std::fs::read_to_string(&port_path).unwrap();
    let open = port.find("pub fn shout(").unwrap();
    let open = open + port[open..].find('{').unwrap();
    let close = open + port[open..].find("\n}").unwrap();
    let ported = format!(
        "{}{{\n    Ok(format!(\"{{text}}!\")){}",
        &port[..open],
        &port[close..]
    );
    std::fs::write(&port_path, ported).unwrap();
    harness::build(&dir).unwrap();

    let dry = package::package(&Options {
        dry_run: true,
        ..options(&dir)
    })
    .unwrap();
    assert!(!dir.join("package").exists());
    let outcome = package::package(&options(&dir)).unwrap();
    assert_eq!(outcome.files, dry.files);
    assert!(
        outcome.notes.iter().any(|n| n.starts_with("Verified: all")),
        "the recorded cases ran through the package: {:?}",
        outcome.notes
    );
    assert_eq!(outcome.version, "2.3.4");
    assert_eq!(outcome.name, "shout-rs");
    let out = outcome.out.clone();
    assert!(out.join("fallback/shout.js").exists());
    assert!(out.join(".github/workflows/shout-rs-npm.yml").exists());
    let main: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(out.join("package.json")).unwrap()).unwrap();
    assert_eq!(
        main["optionalDependencies"][format!("shout-rs-{host}")],
        "2.3.4"
    );
    let platform: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(out.join(format!("npm/{host}/package.json"))).unwrap(),
    )
    .unwrap();
    assert_eq!(platform["main"], format!("shout_rs.{host}.node"));

    std::fs::write(out.join("stray.txt"), "kept").unwrap();
    package::package(&options(&dir)).unwrap();
    assert!(out.join("stray.txt").exists());
    let foreign = root.join("not-a-package");
    std::fs::create_dir_all(&foreign).unwrap();
    std::fs::write(foreign.join("x"), "").unwrap();
    let refused = package::package(&Options {
        out: Some(foreign),
        ..options(&dir)
    })
    .unwrap_err();
    assert!(format!("{refused:#}").contains("not empty"), "{refused:#}");

    let tarballs = root.join("tarballs");
    std::fs::create_dir_all(&tarballs).unwrap();
    let dest = tarballs.to_str().unwrap();
    run(
        &out.join("npm").join(host),
        "npm",
        &["pack", "--pack-destination", dest],
    );
    run(&out, "npm", &["pack", "--pack-destination", dest]);
    let app = root.join("app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("package.json"),
        r#"{"name":"app","version":"1.0.0"}"#,
    )
    .unwrap();
    let main_tgz = tarballs.join("shout-rs-2.3.4.tgz");
    let platform_tgz = tarballs.join(format!("shout-rs-{host}-2.3.4.tgz"));
    run(
        &app,
        "npm",
        &[
            "install",
            "--offline",
            "--no-audit",
            "--no-fund",
            platform_tgz.to_str().unwrap(),
            main_tgz.to_str().unwrap(),
        ],
    );
    let installed = app.join("node_modules/shout-rs");
    assert!(!installed.join(STAMP).exists());
    let native = run(
        &app,
        "node",
        &[
            "-e",
            "process.stdout.write(String(!!require('shout-rs/native.cjs').load().binding))",
        ],
    );
    assert_eq!(native, "true");
    let (passed, total) = replay(&dir, &installed.join("index.cjs"));
    assert_eq!(passed, total);
    let backend = "require('shout-rs'); process.stdout.write(String(require.cache[require.resolve('shout-rs')].rustAnythingBackend))";
    assert_eq!(run(&app, "node", &["-e", backend]), "rust");

    std::fs::remove_dir_all(app.join(format!("node_modules/shout-rs-{host}"))).unwrap();
    let native = run(
        &app,
        "node",
        &[
            "-e",
            "process.stdout.write(String(!!require('shout-rs/native.cjs').load().binding))",
        ],
    );
    assert_eq!(native, "false");
    // `diff` through a package that cannot load its Rust build must fail: it used to pass N/N on
    // the original's answers, with no Rust running.
    let through_fallback = harness::diff(&DiffOptions {
        crate_dir: &dir,
        module: Some(&installed.join("index.cjs")),
        ignore_key_order: false,
        node_args: &[],
        float_tolerance: None,
    });
    let error = format!("{:#}", through_fallback.unwrap_err());
    assert!(
        error.contains("does not fall back to the original"),
        "{error}"
    );
    // In ordinary use the package still answers from the original, and says so.
    assert_eq!(run(&app, "node", &["-e", backend]), "original");
    let strict = Command::new("node")
        .args(["-e", backend])
        .env("RUST_ANYTHING_MODE", "new")
        .current_dir(&app)
        .output()
        .unwrap();
    assert!(!strict.status.success());
    assert!(
        String::from_utf8_lossy(&strict.stderr).contains("does not fall back to the original"),
        "{}",
        String::from_utf8_lossy(&strict.stderr)
    );
    let preload = root.join("mode-new.cjs");
    std::fs::write(&preload, "process.env.RUST_ANYTHING_MODE = 'new'\n").unwrap();
    let node_args = vec!["-r".to_string(), preload.to_string_lossy().into_owned()];
    let through_fallback = harness::diff(&DiffOptions {
        crate_dir: &dir,
        module: Some(&installed.join("index.cjs")),
        ignore_key_order: false,
        node_args: &node_args,
        float_tolerance: None,
    });
    assert!(through_fallback.is_err(), "{through_fallback:?}");
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn package_refuses_a_crate_that_is_still_a_stub() {
    if !common::have("node") {
        return;
    }
    let root = project(
        "stub",
        &[
            ("package.json", r#"{"name":"shout","version":"1.0.0"}"#),
            (
                "src/shout.ts",
                "export function shout(text: string): string {\n  return text + \"!\";\n}\n",
            ),
        ],
    );
    let dir = bridged(&root, "src/shout.ts", Kind::Napi);
    let err = package::package(&options(&dir)).unwrap_err();
    let text = format!("{err:#}");
    assert!(text.contains("is not a port yet"), "{text}");
    assert!(!dir.join("package").exists());
    // Listing what would be written is not packaging.
    package::package(&Options {
        dry_run: true,
        ..options(&dir)
    })
    .unwrap();
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn package_dry_run_names_what_it_counts() {
    let root = project(
        "pluralize",
        &[
            ("package.json", r#"{"name":"add-rs","version":"1.0.0"}"#),
            (
                "src/add.ts",
                "export function add(a: number, b: number): number {\n  return a + b;\n}\n",
            ),
        ],
    );
    let dir = bridged(&root, "src/add.ts", Kind::Napi);
    let out = common::cli()
        .args(["package", "--dry-run"])
        .arg(&dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    let first = stdout.lines().next().unwrap_or("");
    let rest = first
        .strip_prefix("Would write ")
        .unwrap_or_else(|| panic!("{first}"));
    let (count_str, rest) = rest.split_once(' ').unwrap_or_else(|| panic!("{first}"));
    let count: usize = count_str.parse().unwrap_or_else(|_| panic!("{first}"));
    let expected_word = if count == 1 { "file" } else { "files" };
    assert!(rest.starts_with(expected_word), "{first}");
    assert!(
        rest[expected_word.len()..].starts_with(" for add-rs@1.0.0 in "),
        "{first}"
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn napi_package_without_a_fallback_says_so() {
    let root = project(
        "napi-imports",
        &[
            ("package.json", r#"{"name":"shout","version":"0.4.0"}"#),
            ("src/util.ts", "export const bang = '!';\n"),
            (
                "src/shout.ts",
                "import { bang } from './util';\nexport function shout(text: string): string {\n  return text + bang;\n}\n",
            ),
        ],
    );
    let dir = bridged(&root, "src/shout.ts", Kind::Napi);
    pretend_ported(&dir);
    let outcome = package::package(&options(&dir)).unwrap();
    assert!(!outcome.files.iter().any(|f| f.starts_with("fallback/")));
    assert!(
        outcome.notes.iter().any(|n| n.contains("No fallback")),
        "{:?}",
        outcome.notes
    );
    let index = std::fs::read_to_string(outcome.out.join("index.cjs")).unwrap();
    assert!(index.contains("has no Rust build"), "{index}");

    let with = package::package(&Options {
        fallback: Some("shout".into()),
        version: Some("9.9.9".into()),
        ..options(&dir)
    })
    .unwrap();
    assert_eq!(with.version, "9.9.9");
    let index = std::fs::read_to_string(with.out.join("index.cjs")).unwrap();
    assert!(index.contains("require(\"shout\")"), "{index}");
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn python_package_is_a_maturin_project_named_like_the_original() {
    let root = project(
        "pyo3",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"shout\"\nversion = \"1.5.0\"\n",
            ),
            ("src/shout/__init__.py", ""),
            (
                "src/shout/words.py",
                "def shout(text: str) -> str:\n    return text + \"!\"\n",
            ),
        ],
    );
    let dir = bridged(&root, "src/shout/words.py", Kind::Pyo3);
    pretend_ported(&dir);
    let out_dir = root.join("wheel output");
    let outcome = package::package(&Options {
        out: Some(out_dir.clone()),
        ..options(&dir)
    })
    .unwrap();
    let install = format!(
        "pip install {} builds",
        rust_anything::app::cli_path(&out_dir)
    );
    assert!(outcome.notes.iter().any(|note| note.starts_with(&install)));
    assert_eq!(outcome.module.as_deref(), Some("shout.words"));
    assert_eq!(outcome.version, "1.5.0");
    let out = &outcome.out;
    for file in [
        "Cargo.toml",
        "src/port.rs",
        "src/lib.rs",
        "python/shout/words/__init__.py",
        ".github/workflows/words-rs-wheels.yml",
    ] {
        assert!(out.join(file).exists(), "{file}: {:?}", outcome.files);
    }
    let pyproject = std::fs::read_to_string(out.join("pyproject.toml")).unwrap();
    assert!(pyproject.contains("module-name = \"shout.words._native\""));
    assert!(pyproject.contains("version = \"1.5.0\""));
    assert!(pyproject.contains("build-backend = \"maturin\""));
    let cargo = std::fs::read_to_string(out.join("Cargo.toml")).unwrap();
    assert!(cargo.contains("abi3-py39"), "{cargo}");
    assert!(cargo.contains("[workspace]"), "{cargo}");
    let workflow =
        std::fs::read_to_string(out.join(".github/workflows/words-rs-wheels.yml")).unwrap();
    for target in [
        "aarch64-apple-darwin",
        "x86_64-apple-darwin",
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-pc-windows-msvc",
    ] {
        assert!(workflow.contains(target), "{target}");
    }
    assert!(workflow.contains("manylinux: auto"));
    assert!(!workflow.contains("command: publish") && !workflow.contains("twine"));
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn wasm_package_needs_a_build() {
    let root = project(
        "wasm",
        &[
            ("package.json", r#"{"name":"shout","version":"0.1.0"}"#),
            (
                "src/shout.ts",
                "export function shout(text: string): string {\n  return text + \"!\";\n}\n",
            ),
        ],
    );
    let dir = bridged(&root, "src/shout.ts", Kind::Wasm);
    pretend_ported(&dir);
    let err = package::package(&options(&dir)).unwrap_err();
    assert!(
        format!("{err:#}").contains("rust-anything build"),
        "{err:#}"
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn cli_package_runs_the_front_door_and_falls_back_to_the_pinned_original() {
    use std::os::unix::fs::PermissionsExt;
    if !common::have("node") {
        return;
    }
    let Some(host) = package::host_key() else {
        return;
    };
    let root = project(
        "cli",
        &[
            (
                "rust/app/rust-anything.json",
                r#"{"schema":"rust-anything/front-door@1","name":"tool","commands":[],"units":[]}"#,
            ),
            (
                "rust/app/Cargo.toml",
                "[package]\nname = \"tool\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[[bin]]\nname = \"tool\"\npath = \"src/main.rs\"\n",
            ),
            (
                "rust/app/src/original.rs",
                "const RUN: &[&str] = &[\"node\", \"node_modules/tool/bin/tool.js\"];\n",
            ),
            ("rust/LICENSE-tool", "MIT notice of tool\n"),
            (
                "node_modules/tool/package.json",
                r#"{"name":"tool","version":"1.2.3","license":"MIT"}"#,
            ),
            (
                "node_modules/tool/bin/tool.js",
                "console.log('original ' + process.argv.slice(2).join(' '))\n",
            ),
            (
                "rust/app/target/release/tool",
                "#!/bin/sh\necho \"rust $* base=$RUST_ANYTHING_ORIGINAL_BASE\"\n",
            ),
        ],
    );
    let fake = root.join("rust/app/target/release/tool");
    std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
    let app = root.join("rust/app");
    let out = root.join("node_modules/tool-rs");
    let outcome = package::package(&Options {
        out: Some(out.clone()),
        ..options(&app)
    })
    .unwrap();
    assert_eq!(outcome.name, "tool-rs");
    assert_eq!(outcome.version, "1.2.3");
    assert_eq!(outcome.bin, ["tool-rs"]);
    assert_eq!(outcome.original.as_deref(), Some("tool@1.2.3"));
    let main: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(out.join("package.json")).unwrap()).unwrap();
    assert_eq!(main["dependencies"]["tool"], "1.2.3");
    assert_eq!(main["bin"]["tool-rs"], "bin/tool");
    assert_eq!(main["license"], "MIT");
    assert_eq!(main["optionalDependencies"].as_object().unwrap().len(), 5);
    assert!(out.join("LICENSE-tool").exists());
    assert!(out.join(format!("npm/{host}/LICENSE-tool")).exists());
    assert!(out.join(format!("npm/{host}/bin/tool")).exists());
    assert!(out.join(".github/workflows/tool-rs-npm.yml").exists());

    let launcher = out.join("bin/tool");
    let launcher = launcher.to_str().unwrap();
    let base = root.canonicalize().unwrap();
    assert_eq!(
        run(&root, "node", &[launcher, "a", "b"]),
        format!("rust a b base={}", base.display())
    );
    let old = Command::new("node")
        .args([launcher, "a"])
        .env("RUST_ANYTHING_MODE", "old")
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&old.stdout).trim(), "original a");

    run(&out, "node", &["lib/install.cjs"]);
    assert_eq!(
        std::fs::read(out.join("bin/tool")).unwrap(),
        std::fs::read(&fake).unwrap()
    );
    assert_eq!(
        run(&root, out.join("bin/tool").to_str().unwrap(), &["c"]),
        "rust c base="
    );

    let wrong = package::package(&Options {
        out: Some(root.join("other")),
        original: Some("tool@^1.2.3".into()),
        ..options(&app)
    });
    assert!(wrong.is_err());
    let _ = std::fs::remove_dir_all(&root);
}

/// A front door whose release binary is a stand-in, with one wired unit crate beside it.
#[cfg(unix)]
fn cli_with_unit(tag: &str) -> PathBuf {
    let root = project(
        tag,
        &[
            (
                "rust/app/rust-anything.json",
                r#"{"schema":"rust-anything/front-door@1","name":"tool","commands":[],"units":[{"name":"u","crate":"u-rs","path":"../u-rs","commands":[],"switch":"RUST_ANYTHING_UNIT_U"}]}"#,
            ),
            (
                "rust/app/Cargo.toml",
                "[package]\nname = \"tool\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[[bin]]\nname = \"tool\"\npath = \"src/main.rs\"\n",
            ),
            (
                "rust/app/src/original.rs",
                "const RUN: &[&str] = &[\"node\", \"node_modules/tool/bin/tool.js\"];\n",
            ),
            (
                "rust/u-rs/Cargo.toml",
                "[package]\nname = \"u-rs\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
            ),
            ("rust/u-rs/src/port.rs", "pub fn f() {}\n"),
            (
                "node_modules/tool/package.json",
                r#"{"name":"tool","version":"1.2.3","license":"MIT"}"#,
            ),
            ("node_modules/tool/bin/tool.js", "console.log('original')\n"),
            ("rust/app/target/release/tool", "#!/bin/sh\necho rust\n"),
        ],
    );
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(
        root.join("rust/app/target/release/tool"),
        std::fs::Permissions::from_mode(0o755),
    )
    .unwrap();
    root
}

#[cfg(unix)]
fn set_modified(path: &Path, when: std::time::SystemTime) {
    std::fs::File::options()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(when)
        .unwrap();
}

#[cfg(unix)]
#[test]
fn cli_package_refuses_a_binary_older_than_the_wired_crates() {
    if !common::have("node") || package::host_key().is_none() {
        return;
    }
    let root = cli_with_unit("cli-stale");
    let app = root.join("rust/app");
    let binary = app.join("target/release/tool");
    let hour = std::time::Duration::from_secs(3600);
    let now = std::time::SystemTime::now();
    // The binary is newer than every source: it packages.
    set_modified(&binary, now + hour);
    package::package(&Options {
        dry_run: true,
        out: Some(root.join("out")),
        ..options(&app)
    })
    .unwrap();
    // A port.rs changed after it was built: the front door's own sources are old, the unit's are not.
    set_modified(&binary, now - hour);
    set_modified(&app.join("Cargo.toml"), now - 2 * hour);
    set_modified(&app.join("src/original.rs"), now - 2 * hour);
    set_modified(&root.join("rust/u-rs/Cargo.toml"), now - 2 * hour);
    set_modified(&root.join("rust/u-rs/src/port.rs"), now);
    let err = package::package(&Options {
        out: Some(root.join("out")),
        ..options(&app)
    })
    .unwrap_err();
    let text = format!("{err:#}");
    assert!(
        text.contains("u-rs") && text.contains("is older than"),
        "{text}"
    );
    assert!(!root.join("out").exists());
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn cli_package_refuses_an_original_that_is_not_the_recorded_one() {
    if !common::have("node") || package::host_key().is_none() {
        return;
    }
    let root = cli_with_unit("cli-version");
    let app = root.join("rust/app");
    set_modified(
        &app.join("target/release/tool"),
        std::time::SystemTime::now() + std::time::Duration::from_secs(3600),
    );
    std::fs::create_dir_all(root.join("rust/app-cases")).unwrap();
    std::fs::write(
        root.join("rust/app-cases/rust-anything.cases.json"),
        r#"{"schema":"rust-anything-cases/1","original":{"package":"tool@1.2.2"},"cases":{}}"#,
    )
    .unwrap();
    let err = package::package(&Options {
        out: Some(root.join("out")),
        ..options(&app)
    })
    .unwrap_err();
    let text = format!("{err:#}");
    assert!(
        text.contains("tool@1.2.2") && text.contains("tool@1.2.3"),
        "{text}"
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn cli_package_replays_the_binary_it_ships() {
    if !common::have("node") || package::host_key().is_none() {
        return;
    }
    let root = cli_with_unit("cli-replay");
    let app = root.join("rust/app");
    let binary = app.join("target/release/tool");
    set_modified(
        &binary,
        std::time::SystemTime::now() + std::time::Duration::from_secs(3600),
    );
    rust_anything::app::record(&rust_anything::app::RecordOptions {
        repo: &root,
        run: &["sh".to_string(), "-c".to_string(), "echo hi".to_string()],
        inputs: None,
        normalize: &[],
        name: Some("tool"),
        traps: false,
        timeout_secs: None,
        http: None,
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
    // The stand-in prints `rust`, the original `hi`: the shipped binary fails the recording.
    let err = package::package(&Options {
        out: Some(root.join("out")),
        ..options(&app)
    })
    .unwrap_err();
    let text = format!("{err:#}");
    assert!(
        text.contains("fail against") && text.contains("ships"),
        "{text}"
    );
    std::fs::write(&binary, "#!/bin/sh\necho hi\n").unwrap();
    set_modified(
        &binary,
        std::time::SystemTime::now() + std::time::Duration::from_secs(3600),
    );
    let outcome = package::package(&Options {
        out: Some(root.join("out")),
        ..options(&app)
    })
    .unwrap();
    assert!(
        outcome.notes.iter().any(|n| n.starts_with("Verified: 1/1")),
        "{:?}",
        outcome.notes
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn package_refuses_invalid_version_in_dry_run() {
    let root = project(
        "invalid-ver",
        &[
            ("package.json", r#"{"name":"calc","version":"1.0.0"}"#),
            ("src/calc.js", "export function calc() { return 1; }\n"),
        ],
    );
    let port = bridged(&root, "src/calc.js", Kind::Napi);
    let err = package::package(&Options {
        crate_dir: &port,
        dry_run: true,
        version: Some("bogus".into()),
        ..options(&port)
    })
    .unwrap_err();
    assert!(
        err.to_string()
            .contains("`bogus` is not a valid package version"),
        "{err}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn package_refuses_non_packaged_crate_kinds_with_language_and_dispatcher() {
    let root = project(
        "go-crate",
        &[
            ("go.mod", "module example.com/pkg\n\ngo 1.22\n"),
            (
                "main.go",
                "package main\n\nfunc Add(a, b int) int { return a + b }\n",
            ),
        ],
    );
    let port = bridged(&root, "main.go", Kind::Ffi);
    let err = package::package(&Options {
        crate_dir: &port,
        dry_run: true,
        version: None,
        ..options(&port)
    })
    .unwrap_err();
    assert_eq!(
        err.to_string(),
        "package covers napi-rs, wasm-bindgen and PyO3 crates; this one is a Go crate (JSON dispatcher)"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn package_refuses_cli_flags_on_unit_crates() {
    let root = project(
        "wasm-cli-flags",
        &[
            ("package.json", r#"{"name":"calc","version":"1.0.0"}"#),
            ("src/calc.js", "export function calc() { return 1; }\n"),
        ],
    );
    let port = bridged(&root, "src/calc.js", Kind::Wasm);
    // Both --bin and --original
    let err = package::package(&Options {
        crate_dir: &port,
        dry_run: true,
        bin: vec!["calc".into()],
        original: Some("calc@1.0.0".into()),
        ..options(&port)
    })
    .unwrap_err();
    assert_eq!(
        err.to_string(),
        "--bin and --original are for CLI front doors (`rust/app`); this is a wasm crate"
    );

    // Only --bin
    let err_bin = package::package(&Options {
        crate_dir: &port,
        dry_run: true,
        bin: vec!["calc".into()],
        ..options(&port)
    })
    .unwrap_err();
    assert_eq!(
        err_bin.to_string(),
        "--bin is for CLI front doors (`rust/app`); this is a wasm crate"
    );

    // Only --original
    let err_orig = package::package(&Options {
        crate_dir: &port,
        dry_run: true,
        original: Some("calc@1.0.0".into()),
        ..options(&port)
    })
    .unwrap_err();
    assert_eq!(
        err_orig.to_string(),
        "--original is for CLI front doors (`rust/app`); this is a wasm crate"
    );

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn package_refuses_fallback_on_wasm_and_pyo3_crates() {
    let root = project(
        "fallback-refusal",
        &[
            ("package.json", r#"{"name":"calc","version":"1.0.0"}"#),
            ("src/calc.js", "export function calc() { return 1; }\n"),
        ],
    );
    let wasm_port = bridged(&root, "src/calc.js", Kind::Wasm);
    let err_wasm = package::package(&Options {
        crate_dir: &wasm_port,
        dry_run: true,
        fallback: Some("./nowhere.js".into()),
        ..options(&wasm_port)
    })
    .unwrap_err();
    assert_eq!(
        err_wasm.to_string(),
        "--fallback is for napi crates; this is a wasm crate"
    );

    let py_root = project(
        "py-fallback",
        &[
            ("src/textkit/__init__.py", ""),
            (
                "src/textkit/words.py",
                "def count(s):\n    return len(s.split())\n",
            ),
        ],
    );
    let py_port = bridged(&py_root, "src/textkit/", Kind::Pyo3);
    let err_py = package::package(&Options {
        crate_dir: &py_port,
        dry_run: true,
        fallback: Some("./nowhere.js".into()),
        ..options(&py_port)
    })
    .unwrap_err();
    assert_eq!(
        err_py.to_string(),
        "--fallback is for napi crates; this is a PyO3 crate"
    );

    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&py_root);
}
