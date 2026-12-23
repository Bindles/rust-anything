//! The Go side of record, build, diff and bench. A generated driver calls the package's
//! functions by name: built against the original package to record, and against the cgo
//! wrapper over the Rust library to diff. Both builds are separate modules under `.rust-anything/`
//! with `replace` directives, so nothing is written into the original repository.

use crate::walk::Canonical;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use serde_json::Value;

use crate::bridge::Manifest;
use crate::harness::{BenchRow, CASES, DiffOutcome};

const WORK_DIR: &str = ".rust-anything";

fn run(cmd: &mut Command, what: &str) -> Result<()> {
    let _scratch = crate::harness::scratch_cwd(cmd)?;
    let output = cmd.output().with_context(|| format!("running {what}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let tail: Vec<&str> = stderr.lines().rev().take(30).collect();
        bail!(
            "{what} failed ({}):\n{}",
            output.status,
            tail.into_iter().rev().collect::<Vec<_>>().join("\n")
        );
    }
    Ok(())
}

/// The folder of the unit's package.
fn unit_dir(m: &Manifest) -> PathBuf {
    let dir = m.root.join(m.unit.trim_end_matches('/'));
    if dir.is_file() {
        dir.parent().map(Path::to_path_buf).unwrap_or(dir)
    } else {
        dir
    }
}

/// The module that holds the unit: its folder, `go.mod` text and module path.
pub(crate) fn module_of(m: &Manifest) -> Result<(PathBuf, String, String)> {
    let mut dir = unit_dir(m);
    loop {
        let go_mod = dir.join("go.mod");
        if go_mod.try_exists()? {
            let bytes = std::fs::read(&go_mod)?;
            let text = String::from_utf8_lossy(&bytes).into_owned();
            let path = crate::lang::go::module_path(&text)
                .with_context(|| format!("no `module` line in {}", go_mod.display()))?;
            return Ok((dir, text, path));
        }
        if !dir.pop() {
            bail!("no go.mod above {}", unit_dir(m).display());
        }
    }
}

/// The import path of the unit's package.
pub fn import_path(m: &Manifest) -> Result<String> {
    let (dir, _, module) = module_of(m)?;
    let rel = unit_dir(m)
        .strip_prefix(&dir)
        .map(|r| r.to_string_lossy().replace('\\', "/"))
        .unwrap_or_default();
    Ok(if rel.is_empty() {
        module
    } else {
        format!("{module}/{rel}")
    })
}

/// The `go` directive of the driver module: the original's, but never older than 1.21, the
/// version the wrapper module declares and the tool writes when there is no directive. A module
/// with an older directive (say `go 1.16`) still builds with a newer toolchain, but the generated
/// driver is compiled at the declared language version and uses `any` (Go 1.18), so it fails.
fn go_version(go_mod: &str) -> &str {
    let declared = crate::lang::go::mod_directive(go_mod, "go").unwrap_or("1.21");
    let minor = declared
        .strip_prefix("1.")
        .and_then(|rest| rest.split(|c: char| !c.is_ascii_digit()).next())
        .and_then(|minor| minor.parse::<u32>().ok());
    match minor {
        Some(minor) if minor < 21 => "1.21",
        _ => declared,
    }
}

/// The wrapper module's path.
pub fn wrapper_module(m: &Manifest) -> String {
    format!("rust-anything.local/{}", m.lib_name())
}

pub fn wrapper_go_mod(m: &Manifest) -> String {
    format!("module {}\n\ngo 1.21\n", wrapper_module(m))
}

fn go() -> Command {
    let mut cmd = Command::new("go");
    cmd.env("GOWORK", "off");
    cmd
}

/// A local replacement still requires a version compatible with the module path.
fn local_module_version(module: &str) -> String {
    let suffix = if module.starts_with("gopkg.in/") {
        module.trim_end_matches("-unstable").rsplit_once(".v")
    } else {
        module.rsplit_once("/v")
    };
    suffix
        .and_then(|(_, major)| major.parse::<u64>().ok())
        .map_or_else(|| "v0.0.0".into(), |major| format!("v{major}.0.0"))
}

/// Writes and builds a driver module for the original (`rust: false`) or the wrapper.
fn build_driver(crate_dir: &Path, m: &Manifest, rust: bool) -> Result<PathBuf> {
    let crate_dir = &crate_dir.canonical()?;
    let name = if rust { "go-rust" } else { "go-original" };
    let dir = crate_dir.join(WORK_DIR).join(name);
    std::fs::create_dir_all(&dir)?;
    // A Rust replay may have only the generated crate. Both the driver module
    // and the sentinel lookup must describe the wrapper it actually imports.
    let (target_dir, go_mod, target_module, source) = if rust {
        let wrapper = crate_dir.join("go").canonical()?;
        let bytes = std::fs::read(wrapper.join("go.mod")).context("reading wrapper go/go.mod")?;
        let text = String::from_utf8_lossy(&bytes).into_owned();
        let module = wrapper_module(m);
        anyhow::ensure!(
            crate::lang::go::module_path(&text).as_ref() == Some(&module),
            "go/go.mod must declare the generated wrapper module {module}"
        );
        let source = crate::codegen_go::wrapper_driver(m, &module, &wrapper);
        (wrapper, text, module, source)
    } else {
        let (dir, text, module) = module_of(m)?;
        let source = crate::codegen_go::driver(m, &import_path(m)?);
        (dir, text, module, source)
    };
    let driver_module = format!("{target_module}/rust-anything-driver");
    let text = format!(
        "module {driver_module}\n\ngo {}\n\nrequire {target_module} {}\n\nreplace {target_module} => {}\n",
        go_version(&go_mod),
        local_module_version(&target_module),
        serde_json::to_string(&target_dir.to_str().context("Go module path is not UTF-8")?)?
    );
    std::fs::write(dir.join("go.mod"), text)?;
    // Never carry the original module's checksums into a wrapper-only build.
    let sum = dir.join("go.sum");
    match std::fs::read(target_dir.join("go.sum")) {
        Ok(bytes) => std::fs::write(sum, bytes)?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            if sum.try_exists()? {
                std::fs::remove_file(sum)?;
            }
        }
        Err(e) => return Err(e.into()),
    }
    std::fs::write(dir.join("main.go"), source)?;
    let bin = dir.join("driver");
    remove_stale(crate_dir, m, &bin, rust)?;
    let mut command = go();
    command.args(["build", "-mod=mod"]);
    if let Some(tags) = crate::lang::go::workload_build_tags() {
        command.arg(format!("-tags={tags}"));
    }
    command.arg("-o").arg(&bin).arg(".").current_dir(&dir);
    if rust {
        command.env("CGO_ENABLED", "1");
    }
    run(
        &mut command,
        if rust {
            "go build (driver over the Rust wrapper)"
        } else {
            "go build (driver over the original package)"
        },
    )?;
    Ok(bin)
}

fn remove_stale(crate_dir: &Path, m: &Manifest, bin: &Path, rust: bool) -> Result<()> {
    let mut stale = vec![bin.to_path_buf()];
    if rust {
        let release = crate_dir.join("target/release");
        stale.push(release.join(format!("lib{}.a", m.lib_name())));
        stale.push(release.join(format!("{}.lib", m.lib_name())));
    }
    for path in stale.into_iter().filter(|p| p.is_file()) {
        std::fs::remove_file(&path).with_context(|| format!("removing {}", path.display()))?;
    }
    Ok(())
}

/// The driver built over the Rust wrapper loads the port's shared library. Windows finds a DLL
/// through `PATH`, not a path recorded in the binary, so its folder goes first there.
fn driver_command(crate_dir: &Path, bin: &Path) -> Command {
    let mut cmd = Command::new(bin);
    if cfg!(windows) {
        let mut dirs = vec![crate_dir.join("target").join("release")];
        dirs.extend(std::env::split_paths(
            &std::env::var_os("PATH").unwrap_or_default(),
        ));
        if let Ok(path) = std::env::join_paths(dirs) {
            cmd.env("PATH", path);
        }
    }
    cmd
}

pub fn record(
    crate_dir: &Path,
    m: &Manifest,
    cases: &[Value],
    sandbox: Option<&Path>,
) -> Result<PathBuf> {
    let _lock = crate::harness_c::driver_lock(crate_dir)?;
    let bin = build_driver(crate_dir, m, false)?;
    let slim: Vec<Value> = cases
        .iter()
        .map(|c| serde_json::json!({ "fn": c["fn"], "args": c["args"] }))
        .collect();
    let out = crate_dir.join(CASES);
    crate::harness::record_cases(
        &slim,
        &crate_dir.join(WORK_DIR),
        &out,
        "Go driver (record)",
        sandbox,
        |inputs, part| {
            let mut cmd = Command::new(&bin);
            cmd.arg("record").arg(inputs).arg(part);
            Ok(cmd)
        },
    )?;
    Ok(out)
}

pub fn diff(crate_dir: &Path, m: &Manifest) -> Result<DiffOutcome> {
    crate::harness::with_recording(crate_dir, |input| diff_from(crate_dir, m, input))
        .map(|(result, _)| result)
}

pub(crate) fn diff_from(
    crate_dir: &Path,
    m: &Manifest,
    cases: std::path::PathBuf,
) -> Result<DiffOutcome> {
    if !cases.exists() {
        bail!(
            "no {CASES} in {} (run `rust-anything record` first)",
            crate_dir.display()
        );
    }
    crate::harness_c::built_library(crate_dir, m)?;
    let _lock = crate::harness_c::driver_lock(crate_dir)?;
    let bin = build_driver(crate_dir, m, true)?;
    let out = crate::harness::fresh_result(crate_dir, "diff")?;
    let mut cmd = driver_command(crate_dir, &bin);
    crate::harness::pass_error_text(&mut cmd, m);
    let output = crate::harness::watched(
        cmd.arg("diff").arg(&cases).arg(&out),
        &crate_dir.join(WORK_DIR),
        &cases,
    );
    crate::harness::read_driver_result(crate_dir, &out, "Go driver (diff)", output)
}

pub fn bench(crate_dir: &Path, m: &Manifest, min_ms: u64) -> Result<Vec<BenchRow>> {
    let cases = crate_dir.join(CASES);
    if !cases.exists() {
        bail!(
            "no {CASES} in {} (run `rust-anything record` first)",
            crate_dir.display()
        );
    }
    crate::harness_c::built_library(crate_dir, m)?;
    let _lock = crate::harness_c::driver_lock(crate_dir)?;
    let mut timings = Vec::new();
    for rust in [false, true] {
        let bin = build_driver(crate_dir, m, rust)?;
        let out = crate_dir.join(WORK_DIR).join(if rust {
            "bench-rust.json"
        } else {
            "bench-original.json"
        });
        timings.push(crate::harness_c::timings(&out, || {
            run(
                driver_command(crate_dir, &bin)
                    .arg("bench")
                    .arg(&cases)
                    .arg(&out)
                    .arg(min_ms.to_string()),
                "Go driver (bench)",
            )
        })?);
    }
    Ok(crate::harness::bench_rows(m, &timings[0], &timings[1]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_of_reads_a_go_mod_with_a_non_utf8_comment() {
        let dir = crate::app::temp_dir("go-mod-non-utf8-comment").unwrap();
        std::fs::write(
            dir.join("go.mod"),
            b"module example.com/app\n\n// written by Andr\xe9\n",
        )
        .unwrap();
        let m = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: dir.clone(),
            root_written: None,
            unit: ".".into(),
            language: crate::lang::Lang::Go,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "app-rs".into(),
            exports: Vec::new(),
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
        };
        let (root, text, module) = module_of(&m).unwrap();
        assert_eq!(root, dir);
        assert_eq!(module, "example.com/app");
        assert!(text.contains("Andr"), "{text}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_driver_for_a_module_before_go_1_18_still_builds() {
        assert_eq!(
            go_version("module example.com/old\n\ngo 1.16\n"),
            "1.21",
            "an older directive would compile the generated `any` at Go 1.16"
        );
        assert_eq!(
            go_version("module example.com/new\n\ngo 1.22\n"),
            "1.22",
            "a newer directive is kept"
        );
        assert_eq!(
            go_version("module example.com/none\n"),
            "1.21",
            "no directive keeps the fallback"
        );
        assert_eq!(
            go_version("module example.com/patch\n\ngo 1.20.14\n"),
            "1.21",
            "a patch-qualified directive below the floor is raised"
        );
        match Command::new("go").arg("version").output() {
            Ok(output) if output.status.success() => {}
            Ok(output) => panic!(
                "go version failed: {}\n{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            ),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
            Err(error) => panic!("running go version: {error}"),
        }
        let dir = crate::app::temp_dir("go-old-language-version").unwrap();
        std::fs::write(dir.join("go.mod"), "module example.com/old\n\ngo 1.16\n").unwrap();
        std::fs::write(
            dir.join("old.go"),
            "package old\n\nfunc Hello() string { return \"hi\" }\n",
        )
        .unwrap();
        let crate_dir = dir.join("rust");
        std::fs::create_dir_all(&crate_dir).unwrap();
        let m = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: dir.clone(),
            root_written: None,
            unit: ".".into(),
            language: crate::lang::Lang::Go,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "old-rs".into(),
            exports: vec![crate::ts::exports::ExportedFn {
                name: "Hello".into(),
                file: "old.go".into(),
                returns: "string".into(),
                ..Default::default()
            }],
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
        };
        let built = build_driver(&crate_dir, &m, false);
        let driver = String::from_utf8_lossy(
            &std::fs::read(crate_dir.join(WORK_DIR).join("go-original").join("go.mod"))
                .unwrap_or_default(),
        )
        .into_owned();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(built.is_ok(), "{driver}\n{:#}", built.err().unwrap());
    }

    #[test]
    fn local_module_version_follows_the_major_version_in_the_path() {
        for (module, version) in [
            ("example.com/m", "v0.0.0"),
            ("example.com/m/v2", "v2.0.0"),
            ("gopkg.in/yaml.v3", "v3.0.0"),
            ("gopkg.in/check.v1-unstable", "v1.0.0"),
            ("example.com/v2ray", "v0.0.0"),
        ] {
            assert_eq!(local_module_version(module), version, "{module}");
        }
    }

    #[test]
    fn a_rebuild_relinks_the_driver_and_drops_foreign_static_libraries() {
        let dir = crate::app::temp_dir("go-stale").unwrap();
        let m = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: dir.clone(),
            root_written: None,
            unit: "fx".into(),
            language: crate::lang::Lang::Go,
            kind: crate::bridge::Kind::CAbi,
            crate_name: "fx-rs".into(),
            exports: Vec::new(),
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
        };
        let release = dir.join("target/release");
        std::fs::create_dir_all(&release).unwrap();
        let lib = m.lib_name();
        let bin = dir.join("driver");
        let files = [
            bin.clone(),
            release.join(format!("lib{lib}.a")),
            release.join(format!("{lib}.lib")),
            release.join(format!("lib{lib}.dylib")),
        ];
        for f in &files {
            std::fs::write(f, "x").unwrap();
        }
        remove_stale(&dir, &m, &bin, true).unwrap();
        let left: Vec<bool> = files.iter().map(|f| f.exists()).collect();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(left, [false, false, false, true]);
    }
}
