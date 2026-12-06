//! `disable`, `report` and `shadow` on a crate folder that does not exist name the folder and
//! say to run `bridge` first, like the commands that read the manifest straight away.

mod common;

use std::path::PathBuf;

use rust_anything::{card, enable, harness, shadow};

fn missing(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "rust-anything-missing-{name}-{}",
        std::process::id()
    ))
}

fn assert_hint(err: anyhow::Error, dir: &std::path::Path) {
    let msg = format!("{err:#}");
    assert!(msg.contains(&dir.display().to_string()), "{msg}");
    assert!(msg.contains("run `rust-anything bridge` first"), "{msg}");
}

#[test]
fn disable_on_a_missing_folder_says_to_bridge_first() {
    let dir = missing("disable");
    assert_hint(enable::disable(&dir).unwrap_err(), &dir);
}

#[test]
fn report_takes_resolve_from_like_bench_and_fuzz() {
    // A repo whose node_modules lives elsewhere: `bench` and `fuzz` take `--resolve-from`, and
    // `report` runs bench internally, so it has to take it too.
    let dir = missing("report-resolve");
    let err = card::report(&card::Options {
        crate_dir: &dir,
        out: None,
        min_ms: 1,
        node_args: &[],
        resolve_from: Some(&dir),
    })
    .unwrap_err();
    // The folder is missing, so the report stops before any npm lookup: the flag is accepted and
    // carried, which is what this asserts.
    assert_hint(err, &dir);
}

#[test]
fn report_on_a_missing_folder_says_to_bridge_first() {
    let dir = missing("report");
    let err = card::report(&card::Options {
        crate_dir: &dir,
        out: None,
        min_ms: 1,
        node_args: &[],
        resolve_from: None,
    })
    .unwrap_err();
    assert_hint(err, &dir);
}

#[test]
fn shadow_on_a_missing_folder_says_to_bridge_first() {
    let dir = missing("shadow");
    assert_hint(shadow::shadow(&dir, None).unwrap_err(), &dir);
}

#[test]
fn a_folder_without_a_manifest_still_names_the_manifest() {
    let dir = missing("no-manifest");
    std::fs::create_dir_all(&dir).unwrap();
    let err = enable::disable(&dir).unwrap_err();
    let _ = std::fs::remove_dir_all(&dir);
    let msg = format!("{err:#}");
    assert!(msg.contains("rust-anything.json"), "{msg}");
    assert!(msg.contains("run `rust-anything bridge` first"), "{msg}");
}

#[test]
fn enable_partial_without_cases_says_to_record_first() {
    // `enable --partial` and `enable --only` (without `--force`) count passes per function through
    // `diff_full_with_counts`, which read `cases.jsonl` straight away and failed with a bare
    // "No such file or directory" instead of the hint plain `enable` gives.
    let dir = missing("no-cases");
    std::fs::create_dir_all(&dir).unwrap();
    let err = harness::diff_full_with_counts(&harness::DiffOptions {
        crate_dir: &dir,
        module: None,
        ignore_key_order: false,
        node_args: &[],
        float_tolerance: None,
    })
    .unwrap_err();
    let _ = std::fs::remove_dir_all(&dir);
    let msg = format!("{err:#}");
    assert!(
        msg.contains(&format!("no cases.jsonl in {}", dir.display())),
        "{msg}"
    );
    assert!(msg.contains("run `rust-anything record` first"), "{msg}");
}

#[test]
fn bench_and_report_reject_zero_min_ms() {
    let dir = missing("zero-min-ms");
    let err = harness::bench(&harness::BenchOptions {
        crate_dir: &dir,
        min_ms: 0,
        resolve_from: None,
        node_args: &[],
    })
    .unwrap_err();
    let msg = format!("{err:#}");
    assert!(msg.contains("--min-ms"), "{msg}");
    assert!(msg.contains("at least 1"), "{msg}");

    let err = card::report(&card::Options {
        crate_dir: &dir,
        out: None,
        min_ms: 0,
        node_args: &[],
        resolve_from: None,
    })
    .unwrap_err();
    let msg = format!("{err:#}");
    assert!(msg.contains("--min-ms"), "{msg}");
    assert!(msg.contains("at least 1"), "{msg}");
}

#[test]
fn bench_on_missing_resolve_from_names_the_folder() {
    let crate_dir = missing("bench-crate");
    let resolve_dir = missing("bench-resolve");
    let err = harness::bench(&harness::BenchOptions {
        crate_dir: &crate_dir,
        min_ms: 1,
        resolve_from: Some(&resolve_dir),
        node_args: &[],
    })
    .unwrap_err();
    let msg = format!("{err:#}");
    assert!(
        msg.contains(&format!("resolving {}", resolve_dir.display())),
        "{msg}"
    );
}

#[test]
fn app_spec_map_and_obligations_name_a_missing_folder_once() {
    // The words `analyze` uses (#948): `no folder <path>`, with no operating system error after.
    let dir = missing("no-folder");
    let path = dir.display().to_string();
    for args in [
        vec!["app", "replay", &path],
        vec!["app", "lift", &path],
        vec!["spec", "check", &path],
        vec!["map", &path],
        vec!["obligations", &path],
        vec!["obligations", "--check", &path],
    ] {
        let out = common::cli().args(&args).output().unwrap();
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(err.trim(), format!("error: no folder {path}"), "{args:?}");
    }
}

#[test]
fn app_wire_and_lift_name_a_folder_with_no_front_door_once() {
    // The folder is there, `app front-door` has not run: say so with the folder in the command,
    // no operating system error, and not the `not_found` code a missing folder gets.
    let dir = missing("no-front-door");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.display().to_string();
    // The commands canonicalize the folder (macOS's temp folder sits behind a symlink).
    let real = rust_anything::walk::Canonical::canonical(dir.as_path()).unwrap();
    let hint = format!(
        "no front door in {}: run `rust-anything app front-door {}` first",
        rust_anything::app::cli_path(real.join("rust/app")),
        rust_anything::app::cli_path(&real),
    );
    for args in [
        vec!["app", "wire", &path, "some-unit"],
        vec!["app", "lift", &path],
    ] {
        let out = common::cli().args(&args).output().unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {err}");
        assert_eq!(err.trim(), format!("error: {hint}"), "{args:?}");
        assert!(!err.contains("os error"), "{args:?}: {err}");
        let out = common::cli().args(&args).arg("--json").output().unwrap();
        let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(json["error"]["code"], "failed", "{args:?}: {json}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn crate_commands_name_a_missing_or_empty_folder_once() {
    // A folder that is not there, and one with no manifest: one line each, no operating system
    // error, and the `bridge` hint that `--json` keys `not_bridged` on.
    let missing_dir = missing("crate-commands");
    let empty_dir = missing("crate-commands-empty");
    let _ = std::fs::remove_dir_all(&empty_dir);
    std::fs::create_dir_all(&empty_dir).unwrap();
    for (dir, line) in [
        (&missing_dir, "no folder"),
        (&empty_dir, "no rust-anything.json in"),
    ] {
        let path = dir.display().to_string();
        let expected = format!("error: {line} {path} (run `rust-anything bridge` first)");
        for command in [
            "diff", "gate", "record", "build", "fuzz", "bench", "report", "shadow", "enable",
            "disable", "refresh", "package",
        ] {
            let out = common::cli().args([command, &path]).output().unwrap();
            assert_eq!(out.status.code(), Some(2), "{command} {path}");
            let err = String::from_utf8_lossy(&out.stderr);
            assert_eq!(err.trim(), expected, "{command} {path}");
        }
    }
    let _ = std::fs::remove_dir_all(&empty_dir);
}

#[test]
fn a_manifest_that_cannot_be_read_keeps_its_os_error() {
    let dir = missing("unreadable-manifest");
    let _ = std::fs::remove_dir_all(&dir);
    // A directory where the file should be: it exists, so it is not "missing".
    std::fs::create_dir_all(dir.join("rust-anything.json")).unwrap();
    let out = common::cli()
        .args(["gate", &dir.display().to_string()])
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(out.status.code(), Some(2), "{err}");
    assert!(err.contains("reading"), "{err}");
    assert!(!err.contains("no rust-anything.json"), "{err}");
}
