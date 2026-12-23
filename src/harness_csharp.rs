//! The C# side of record, build, diff and bench. A generated console project compiles the unit's
//! project sources with a driver that calls the static methods by reflection: the originals to
//! record, and the P/Invoke wrapper over the Rust library to diff.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use anyhow::{Context, Result, bail};
use serde_json::Value;

use crate::bridge::Manifest;
use crate::harness::{BenchRow, CASES, DiffOutcome};

const WORK_DIR: &str = ".rust-anything";

fn quiet(cmd: &mut Command) -> &mut Command {
    cmd.env("DOTNET_CLI_TELEMETRY_OPTOUT", "1")
        .env("DOTNET_NOLOGO", "1")
        .env("DOTNET_SKIP_FIRST_TIME_EXPERIENCE", "1")
}

fn run(cmd: &mut Command, what: &str) -> Result<()> {
    let _scratch = crate::harness::scratch_cwd(cmd)?;
    let output = quiet(cmd)
        .output()
        .with_context(|| format!("running {what} (is `dotnet` on PATH?)"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let tail: Vec<&str> = stderr
            .lines()
            .chain(stdout.lines())
            .filter(|l| !l.trim().is_empty())
            .rev()
            .take(30)
            .collect();
        bail!(
            "{what} failed ({}):\n{}",
            output.status,
            tail.into_iter().rev().collect::<Vec<_>>().join("\n")
        );
    }
    Ok(())
}

/// `net<major>.0` of the installed SDK.
fn framework() -> Result<String> {
    static FRAMEWORK: OnceLock<Option<String>> = OnceLock::new();
    FRAMEWORK
        .get_or_init(|| {
            let out = quiet(&mut Command::new("dotnet"))
                .arg("--version")
                .output()
                .ok()?;
            let version = String::from_utf8_lossy(&out.stdout);
            let major = version.trim().split('.').next()?.parse::<u32>().ok()?;
            Some(format!("net{major}.0"))
        })
        .clone()
        .context("`dotnet --version` did not answer: the .NET SDK is needed to record and diff C#")
}

/// The non-test sources of the projects holding the unit's exports, and the first project file.
fn sources(m: &Manifest) -> Result<(Vec<PathBuf>, Option<String>)> {
    let ws = crate::lang::csharp::discover(&m.root)?;
    let mut packages: Vec<usize> = Vec::new();
    for f in m.exports.iter().map(|f| &f.file) {
        if let Some(file) = ws.files.iter().find(|s| &s.path == f)
            && !packages.contains(&file.package)
        {
            packages.push(file.package);
        }
    }
    let unit_files: Vec<String> = m.exports.iter().map(|f| f.file.clone()).collect();
    let mut files: Vec<PathBuf> = crate::lang::csharp::driver_source_files(&ws, &unit_files)
        .into_iter()
        .map(|file| m.root.join(file))
        .collect();
    files.sort();
    let project = packages.first().and_then(|&i| {
        let dir = m.root.join(&ws.packages[i].dir);
        std::fs::read_dir(dir)
            .ok()?
            .flatten()
            .map(|e| e.path())
            .find(|p| p.extension().is_some_and(|e| e == "csproj"))
            .and_then(|p| std::fs::read_to_string(p).ok())
    });
    Ok((files, project))
}

/// A built driver: its assembly, and whether it calls the Rust wrapper.
struct Driver {
    dll: PathBuf,
    rust: bool,
}

/// The C# wrapper of the crate, or an error that names the file and the crate to refresh.
fn wrapper(crate_dir: &Path, m: &Manifest) -> Result<PathBuf> {
    let rel = crate::codegen_csharp::wrapper_path(m);
    let path = crate_dir.join(&rel);
    if !path.exists() {
        bail!(
            "the C# wrapper {rel} is missing (run `rust-anything refresh {}`)",
            crate::app::cli_path(crate_dir)
        );
    }
    Ok(path.canonicalize()?)
}

/// Builds the driver (with the wrapper when `rust`).
fn prepare(crate_dir: &Path, m: &Manifest, rust: bool) -> Result<Driver> {
    let dir = crate_dir
        .join(WORK_DIR)
        .join(if rust { "cs-rust" } else { "cs-original" });
    std::fs::create_dir_all(&dir)?;
    let (mut files, project) = sources(m)?;
    if rust {
        files.push(wrapper(crate_dir, m)?);
    }
    std::fs::write(dir.join("Driver.cs"), crate::codegen_csharp::driver())?;
    std::fs::write(
        dir.join("Driver.csproj"),
        crate::codegen_csharp::project(&framework()?, &files, project.as_deref()),
    )?;
    let out = dir.join("bin");
    run(
        Command::new("dotnet")
            .arg("build")
            .arg(dir.join("Driver.csproj"))
            .args([
                "-c",
                "Release",
                "--nologo",
                "-v",
                "q",
                "-clp:ErrorsOnly",
                "-o",
            ])
            .arg(&out),
        if rust {
            "dotnet build (driver with the Rust wrapper)"
        } else {
            "dotnet build (driver with the original)"
        },
    )?;
    Ok(Driver {
        dll: out.join("RustAnythingDriver.dll"),
        rust,
    })
}

fn write_targets(crate_dir: &Path, m: &Manifest) -> Result<PathBuf> {
    let work = crate_dir.join(WORK_DIR);
    std::fs::create_dir_all(&work)?;
    let targets = work.join("targets.json");
    std::fs::write(&targets, crate::codegen_csharp::targets(m).to_string())?;
    Ok(targets)
}

fn driver_command(
    crate_dir: &Path,
    m: &Manifest,
    driver: &Driver,
    mode: &str,
    cases: &Path,
    out: &Path,
    min_ms: u64,
) -> Result<Command> {
    let targets = write_targets(crate_dir, m)?;
    let mut cmd = Command::new("dotnet");
    quiet(&mut cmd)
        .arg(&driver.dll)
        .arg(mode)
        .arg(&targets)
        .arg(cases)
        .arg(out)
        .arg(min_ms.to_string());
    if driver.rust {
        let lib = built_file(crate_dir, m).with_context(|| {
            format!(
                "no built library in {} (run `rust-anything build {}` first)",
                crate_dir.join("cs").display(),
                crate::app::cli_path(crate_dir)
            )
        })?;
        cmd.arg(m.lib_name()).arg(lib.canonicalize()?);
    }
    Ok(cmd)
}

pub fn record(
    crate_dir: &Path,
    m: &Manifest,
    cases: &[Value],
    sandbox: Option<&Path>,
) -> Result<PathBuf> {
    let _lock = crate::harness_c::driver_lock(crate_dir)?;
    let driver = prepare(crate_dir, m, false)?;
    let out = crate_dir.join(CASES);
    let pending = crate_dir.join(WORK_DIR).join("recording.jsonl");
    crate::harness::record_cases(
        cases,
        &crate_dir.join(WORK_DIR),
        &pending,
        "C# driver (record)",
        sandbox,
        |inputs, part| driver_command(crate_dir, m, &driver, "record", inputs, part, 0),
    )?;
    let recorded: std::collections::HashSet<String> = std::fs::read_to_string(&pending)?
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter_map(|c| c["fn"].as_str().map(str::to_string))
        .collect();
    let mut asked: Vec<&str> = cases.iter().filter_map(|c| c["fn"].as_str()).collect();
    asked.sort_unstable();
    asked.dedup();
    if let Some(name) = asked.into_iter().find(|name| !recorded.contains(*name)) {
        bail!(
            "no case of {name} was recorded: none of its inputs converts to the parameter types \
             (pass cases that fit with `--inputs`); kept the previous {CASES}"
        );
    }
    std::fs::rename(&pending, &out).with_context(|| format!("publishing {}", out.display()))?;
    Ok(out)
}

fn need_cases(crate_dir: &Path) -> Result<PathBuf> {
    let cases = crate_dir.join(CASES);
    if !cases.exists() {
        bail!(
            "no {CASES} in {} (run `rust-anything record` first)",
            crate_dir.display()
        );
    }
    Ok(cases)
}

pub fn built_file(crate_dir: &Path, m: &Manifest) -> Option<PathBuf> {
    let lib = m.lib_name();
    let name = if cfg!(target_os = "macos") {
        format!("lib{lib}.dylib")
    } else if cfg!(windows) {
        format!("{lib}.dll")
    } else {
        format!("lib{lib}.so")
    };
    Some(crate_dir.join("cs").join(name)).filter(|p| p.exists())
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
    if built_file(crate_dir, m).is_none() {
        bail!(
            "no built library in {} (run `rust-anything build {}` first)",
            crate_dir.join("cs").display(),
            crate::app::cli_path(crate_dir)
        );
    }
    let _lock = crate::harness_c::driver_lock(crate_dir)?;
    let driver = prepare(crate_dir, m, true)?;
    let out = crate::harness::fresh_result(crate_dir, "diff")?;
    let mut cmd = driver_command(crate_dir, m, &driver, "diff", &cases, &out, 0)?;
    crate::harness::pass_error_text(&mut cmd, m);
    run(&mut cmd, "C# driver (diff)")?;
    crate::harness::read_result(crate_dir, &out, "C# driver (diff)")
}

pub fn bench(crate_dir: &Path, m: &Manifest, min_ms: u64) -> Result<Vec<BenchRow>> {
    let cases = need_cases(crate_dir)?;
    let _lock = crate::harness_c::driver_lock(crate_dir)?;
    let mut timings = Vec::new();
    for rust in [false, true] {
        let driver = prepare(crate_dir, m, rust)?;
        let out = crate_dir.join(WORK_DIR).join(if rust {
            "bench-rust.json"
        } else {
            "bench-original.json"
        });
        timings.push(crate::harness_c::timings(&out, || {
            let mut cmd = driver_command(crate_dir, m, &driver, "bench", &cases, &out, min_ms)?;
            run(&mut cmd, "C# driver (bench)")
        })?);
    }
    Ok(crate::harness::bench_rows(m, &timings[0], &timings[1]))
}

pub fn build(crate_dir: &Path, m: &Manifest) -> Result<PathBuf> {
    let started = std::time::SystemTime::now();
    let lib = crate::harness_c::build(crate_dir, m)?;
    let name = lib.file_name().context("library has no file name")?;
    std::fs::create_dir_all(crate_dir.join("cs"))?;
    let target = crate_dir.join("cs").join(name);
    crate::harness::install_dated(&lib, &target, crate_dir, started)?;
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lang::Lang;
    use crate::ts::exports::ExportedFn;

    const CSPROJ_A: &str = "<Project Sdk=\"Microsoft.NET.Sdk\"><PropertyGroup><AssemblyName>Alpha</AssemblyName></PropertyGroup></Project>";
    const CSPROJ_B: &str = "<Project Sdk=\"Microsoft.NET.Sdk\"><PropertyGroup><AssemblyName>Beta</AssemblyName></PropertyGroup></Project>";

    fn manifest(root: &Path, export_files: &[&str]) -> Manifest {
        Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: root.to_path_buf(),
            root_written: None,
            unit: "Text.cs".into(),
            language: Lang::Csharp,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "text-tools".into(),
            exports: export_files
                .iter()
                .map(|f| ExportedFn {
                    name: "F".into(),
                    file: (*f).into(),
                    ..Default::default()
                })
                .collect(),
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
        }
    }

    fn write(root: &Path, rel: &str, text: &str) {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn two_projects(tag: &str) -> PathBuf {
        let root = crate::app::temp_dir(tag).unwrap();
        write(&root, "Alpha/Alpha.csproj", CSPROJ_A);
        write(&root, "Alpha/Text.cs", "class T {}");
        write(&root, "Alpha/Extra.cs", "class E {}");
        write(&root, "Beta/Beta.csproj", CSPROJ_B);
        write(&root, "Beta/Other.cs", "class O {}");
        root
    }

    #[test]
    fn only_the_exporting_projects_files_come_back_with_its_csproj() {
        let root = two_projects("cs-sources-a");
        let (files, project) = sources(&manifest(&root, &["Alpha/Text.cs"])).unwrap();
        std::fs::remove_dir_all(&root).ok();
        assert_eq!(
            files,
            vec![root.join("Alpha/Extra.cs"), root.join("Alpha/Text.cs")]
        );
        assert_eq!(project.as_deref(), Some(CSPROJ_A));
    }

    #[test]
    fn the_other_project_is_chosen_by_where_the_export_lives() {
        let root = two_projects("cs-sources-b");
        let (files, project) = sources(&manifest(&root, &["Beta/Other.cs"])).unwrap();
        std::fs::remove_dir_all(&root).ok();
        assert_eq!(files, vec![root.join("Beta/Other.cs")]);
        assert_eq!(project.as_deref(), Some(CSPROJ_B));
    }

    #[test]
    fn test_files_are_left_out_and_the_result_is_sorted() {
        let root = two_projects("cs-sources-c");
        write(&root, "Alpha/AaTests.cs", "class AaTests {}");
        write(&root, "Alpha/Zed.cs", "class Z {}");
        let (files, _) = sources(&manifest(&root, &["Alpha/Text.cs"])).unwrap();
        std::fs::remove_dir_all(&root).ok();
        assert_eq!(
            files,
            vec![
                root.join("Alpha/Extra.cs"),
                root.join("Alpha/Text.cs"),
                root.join("Alpha/Zed.cs"),
            ]
        );
    }

    #[test]
    fn exports_in_two_projects_use_the_first_projects_csproj() {
        let root = two_projects("cs-sources-d");
        let (files, project) =
            sources(&manifest(&root, &["Beta/Other.cs", "Alpha/Text.cs"])).unwrap();
        std::fs::remove_dir_all(&root).ok();
        assert_eq!(files.len(), 3);
        assert_eq!(project.as_deref(), Some(CSPROJ_B));
    }

    #[test]
    fn an_export_in_no_known_file_gives_nothing() {
        let root = two_projects("cs-sources-e");
        let (files, project) = sources(&manifest(&root, &["Missing/Nope.cs"])).unwrap();
        std::fs::remove_dir_all(&root).ok();
        assert!(files.is_empty());
        assert_eq!(project, None);
    }

    #[test]
    fn a_folder_without_a_csproj_gives_its_files_and_no_project_text() {
        let root = crate::app::temp_dir("cs-sources-f").unwrap();
        write(&root, "Text.cs", "class T {}");
        write(&root, "Zed.cs", "class Z {}");
        let (files, project) = sources(&manifest(&root, &["Text.cs"])).unwrap();
        std::fs::remove_dir_all(&root).ok();
        assert_eq!(files, vec![root.join("Text.cs"), root.join("Zed.cs")]);
        assert_eq!(project, None);
    }

    #[test]
    fn built_file_uses_only_the_current_platforms_library_name() {
        let root = crate::app::temp_dir("cs-built-file-platform").unwrap();
        let m = manifest(&root, &[]);
        std::fs::create_dir_all(root.join("cs")).unwrap();
        let lib = m.lib_name();
        let names = [
            format!("lib{lib}.dylib"),
            format!("lib{lib}.so"),
            format!("{lib}.dll"),
        ];
        for name in &names {
            write(&root, &format!("cs/{name}"), "x");
        }
        let expected = if cfg!(target_os = "macos") {
            &names[0]
        } else if cfg!(windows) {
            &names[2]
        } else {
            &names[1]
        };
        let got = built_file(&root, &m);
        std::fs::remove_dir_all(&root).ok();
        assert_eq!(got, Some(root.join("cs").join(expected)));
    }
}
