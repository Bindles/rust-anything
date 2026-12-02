//! Port rules: `rules --add` appends to rust/RULES.md once per rule, a crate folder stands for its
//! original's repository, and the agent prompt `go` writes carries them.

mod common;

use std::path::{Path, PathBuf};

use rust_anything::bridge::{self, Manifest};
use rust_anything::go::{self, Pick};
use rust_anything::rules;

fn temp(name: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("rust-anything-rules-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A crate folder under `repo/rust/` whose manifest points back at `repo`.
fn crate_in(repo: &Path) -> PathBuf {
    let dir = repo.join("rust/util-rs");
    std::fs::create_dir_all(&dir).unwrap();
    let manifest: Manifest = serde_json::from_value(serde_json::json!({
        "schema": bridge::SCHEMA,
        "root": repo,
        "unit": "util.ts",
        "crate_name": "util-rs",
        "kind": "napi",
        "exports": [],
    }))
    .unwrap();
    manifest.save(&dir).unwrap();
    dir
}

#[test]
fn rules_are_added_once_and_listed() {
    let repo = temp("add");
    let added = rules::add(
        &repo,
        &[
            "Dates print in the user's local time zone.".into(),
            "Dates print in the user's local time zone.".into(),
        ],
    )
    .unwrap();
    assert_eq!(added.added, ["Dates print in the user's local time zone."]);
    assert_eq!(
        added.skipped,
        ["Dates print in the user's local time zone."]
    );

    let out = common::cli()
        .args([
            "rules",
            "--add",
            "Dates print in the user's local time zone.",
        ])
        .args([
            "--add",
            "Empty input prints nothing, not a blank line.",
            "--json",
        ])
        .arg(&repo)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(
        json["added"],
        serde_json::json!(["Empty input prints nothing, not a blank line."])
    );
    assert_eq!(json["rules"].as_array().unwrap().len(), 2);

    let text = std::fs::read_to_string(repo.join(rules::FILE)).unwrap();
    assert!(text.starts_with("# Port rules\n"), "{text}");
    assert_eq!(text.matches("- Dates print").count(), 1, "{text}");

    let shown = common::cli().arg("rules").arg(&repo).output().unwrap();
    let shown = String::from_utf8_lossy(&shown.stdout);
    assert!(
        shown.contains("- Empty input prints nothing, not a blank line."),
        "{shown}"
    );
    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_missing_folder_is_named_and_nothing_is_created() {
    let parent = temp("missing");
    let missing = parent.join("no-such-repo");

    for add in [Vec::new(), vec!["keep NaN as null".to_string()]] {
        let err = rules::add(&missing, &add).unwrap_err();
        assert!(
            format!("{err:#}").contains(&format!("no folder {}", missing.display())),
            "{err:#}"
        );
        assert!(!missing.exists(), "a missing root must not be created");
    }

    for args in [vec!["rules"], vec!["rules", "--add", "keep NaN as null"]] {
        let mut cmd = common::cli();
        cmd.args(args).arg(&missing);
        let out = cmd.output().unwrap();
        assert!(!out.status.success(), "{out:?}");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains(&format!("no folder {}", missing.display())),
            "{stderr}"
        );
        assert!(!missing.exists(), "a missing root must not be created");
    }
    std::fs::remove_dir_all(&parent).unwrap();
}

#[test]
fn a_crate_folder_adds_to_its_repository_and_task_md_carries_the_rules() {
    let repo = temp("crate");
    let dir = crate_in(&repo);
    let pick = Pick {
        function: "count".into(),
        file: "util.ts".into(),
        line: 1,
        total_pct: 90.0,
        batch: None,
        caller: None,
        why: String::new(),
    };
    let before = go::task(&dir, &pick, &["node".into(), "bench.mjs".into()]);
    assert!(!before.contains("## Project rules"), "{before}");
    assert!(
        before.contains("Never hard-code recorded outputs or weaken tests"),
        "{before}"
    );

    rules::add(&dir, &["Tabs count as one column.".into()]).unwrap();
    assert!(repo.join(rules::FILE).is_file());
    assert!(!dir.join(rules::FILE).exists());
    assert_eq!(rules::load(&dir), ["Tabs count as one column."]);
    assert_eq!(rules::load(&repo), ["Tabs count as one column."]);

    let task = go::task(&dir, &pick, &["node".into(), "bench.mjs".into()]);
    let at = task.find("## Project rules").expect("rules section");
    assert!(at < task.find("## Loop").unwrap(), "{task}");
    assert!(task.contains("- Tabs count as one column.\n"), "{task}");
    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn empty_rules_hint_includes_passed_folder_unless_dot() {
    let repo = temp("empty hint");
    let shown = common::cli().arg("rules").arg(&repo).output().unwrap();
    assert!(shown.status.success());
    let stdout = String::from_utf8_lossy(&shown.stdout);
    let expected = format!(
        "rust-anything rules {} --add",
        rust_anything::app::cli_path(&repo)
    );
    assert!(stdout.contains(&expected), "{stdout}");

    let dot = common::cli()
        .args(["rules", "."])
        .current_dir(&repo)
        .output()
        .unwrap();
    assert!(dot.status.success());
    let dot_out = String::from_utf8_lossy(&dot.stdout);
    assert!(
        dot_out.contains("Add one with `rust-anything rules --add \"...\"`."),
        "{dot_out}"
    );
    std::fs::remove_dir_all(&repo).unwrap();
}

#[cfg(windows)]
#[test]
fn a_native_shell_can_run_the_printed_rule_command() {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    let bin = Path::new(env!("CARGO_BIN_EXE_rust-anything"))
        .parent()
        .unwrap();
    let path = std::env::join_paths(
        std::iter::once(bin.to_path_buf())
            .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    for shell in ["cmd.exe", "powershell.exe"] {
        let parent = temp(shell);
        for relative in [r"base\ notes$team", " notes$team", "O'Brien $team"] {
            let repo = parent.join(relative);
            std::fs::create_dir_all(&repo).unwrap();
            let hint = common::cli()
                .env_remove("MSYSTEM")
                .current_dir(&parent)
                .arg("rules")
                .arg(relative)
                .output()
                .unwrap();
            let text = String::from_utf8(hint.stdout).unwrap();
            let (_, command) = text.split_once("Add one with `").unwrap();
            let (command, _) = command.split_once("`.").unwrap();
            let mut run = Command::new(shell);
            if shell == "cmd.exe" {
                run.args(["/d", "/v:off", "/c"]).raw_arg(command);
            } else {
                run.args(["-NoProfile", "-NonInteractive", "-Command", command]);
            }
            let output = run
                .current_dir(&parent)
                .env("PATH", &path)
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
            assert!(repo.join("rust/RULES.md").is_file(), "{command}");
        }
        std::fs::remove_dir_all(parent).unwrap();
    }
}
