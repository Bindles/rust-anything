//! `app record --fresh` for a CLI: every case starts from a snapshot of a project folder, written
//! files are what differs from it, removed files are compared, and a case can remove a file of
//! the snapshot before it runs. A front door built in a `rust/` that is a symlink still runs the
//! original from the repository.

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use rust_anything::app::{self, RecordOptions, ReplayOptions};
#[cfg(unix)]
use rust_anything::front_door::{self, FrontDoorOptions};

const TOOL: &str = r#"#!/bin/sh
cat config.txt || exit 3
rm -rf stale
echo built > out.txt
cp keep.txt keep.tmp && mv keep.tmp keep.txt
"#;

fn repo() -> PathBuf {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let repo = std::env::temp_dir().join(format!(
        "rust-anything-app-fresh-{}-{n}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&repo);
    let project = repo.join("fixtures/project");
    std::fs::create_dir_all(project.join("stale")).unwrap();
    std::fs::write(project.join("config.txt"), "name = demo\n").unwrap();
    std::fs::write(project.join("keep.txt"), "same\n").unwrap();
    std::fs::write(project.join("stale/old.txt"), "old\n").unwrap();
    std::fs::write(repo.join("tool.sh"), TOOL).unwrap();
    std::fs::write(repo.join("buggy.sh"), TOOL.replace("rm -rf stale\n", "")).unwrap();
    std::fs::write(
        repo.join("inputs.jsonl"),
        concat!(
            r#"{"name": "build", "args": []}"#,
            "\n",
            r#"{"name": "no-config", "args": ["x"], "remove": ["config.txt"], "files": {"extra.txt": "x\n"}}"#,
            "\n",
        ),
    )
    .unwrap();
    repo
}

fn record(repo: &Path) -> app::RecordOutcome {
    let inputs = repo.join("inputs.jsonl");
    app::record(&RecordOptions {
        repo,
        run: &["sh".to_string(), "tool.sh".to_string()],
        inputs: Some(&inputs),
        normalize: &[],
        name: Some("tool"),
        traps: false,
        timeout_secs: None,
        http: None,
        server_args: None,
        fresh: Some(&["fixtures/project/".to_string()]),
        pace_ms: None,
        port: None,
        float_tolerance: None,
        float_files: &[],
        effects: None,
        ready_secs: None,
        ready_request: None,
        sandbox: false,
    })
    .unwrap()
}

fn replay(repo: &Path, build: &str) -> app::ReplayOutcome {
    app::replay(&ReplayOptions {
        repo,
        build: Some(build),
        case: None,
        timeout_secs: None,
        port: None,
    })
    .unwrap()
}

#[test]
fn cli_cases_start_from_the_fresh_snapshot() {
    let repo = repo();
    let outcome = record(&repo);
    assert_eq!(outcome.cases, 2, "{outcome:?}");
    assert!(outcome.unstable.is_empty(), "{outcome:?}");

    let dir = app::cases_dir(&repo);
    let read = |name: &str| std::fs::read_to_string(dir.join(name)).unwrap();
    assert_eq!(read("files/config.txt"), "name = demo\n");
    assert_eq!(read("build.stdout"), "name = demo\n");
    assert_eq!(read("build.out/out.txt"), "built\n");
    assert!(
        !dir.join("build.out/keep.txt").exists(),
        "a file rewritten with the same bytes is not a written file"
    );
    assert!(!dir.join("build.out/config.txt").exists());
    assert_eq!(read("build.removed"), "stale/old.txt\n");
    let config = read("rust-anything.json");
    assert!(config.contains("\"fixtures/project/\""), "{config}");
    assert!(!config.contains("\"http\""), "{config}");

    let no_config = read("no-config.toml");
    assert!(
        no_config.contains("remove = [\"config.txt\"]"),
        "{no_config}"
    );
    assert!(no_config.contains("status.code = 3"), "{no_config}");
    assert_eq!(read("no-config.in/extra.txt"), "x\n");

    let good = replay(&repo, "sh tool.sh");
    assert_eq!((good.passed, good.total), (2, 2), "{good:?}");

    let bad = replay(&repo, "sh buggy.sh");
    assert_eq!((bad.passed, bad.total), (1, 2), "{bad:?}");
    let report = std::fs::read_to_string(&bad.report).unwrap();
    assert!(report.contains("removed files"), "{report}");
    assert!(report.contains("stale/old.txt"), "{report}");

    let _ = std::fs::remove_dir_all(&repo);
}

#[test]
fn a_failed_record_keeps_the_last_snapshot() {
    let repo = repo();
    record(&repo);
    std::fs::write(repo.join("fixtures/project/config.txt"), "name = changed\n").unwrap();
    std::fs::write(repo.join("wild.sh"), "cat config.txt\necho \"[..] $$\"\n").unwrap();
    let err = app::record(&RecordOptions {
        repo: &repo,
        run: &["sh".to_string(), "wild.sh".to_string()],
        inputs: None,
        normalize: &[],
        name: Some("tool"),
        traps: false,
        timeout_secs: None,
        http: None,
        server_args: None,
        fresh: Some(&["fixtures/project/".to_string()]),
        pace_ms: None,
        port: None,
        float_tolerance: None,
        float_files: &[],
        effects: None,
        ready_secs: None,
        ready_request: None,
        sandbox: false,
    })
    .unwrap_err();
    let dir = app::cases_dir(&repo);
    let snapshot = std::fs::read_to_string(dir.join("files/config.txt")).unwrap_or_default();
    let pending = dir.join("files.pending").exists();
    std::fs::write(repo.join("fixtures/project/config.txt"), "name = demo\n").unwrap();
    let good = replay(&repo, "sh tool.sh");
    let _ = std::fs::remove_dir_all(&repo);
    assert!(format!("{err:#}").contains("prints `[..]`"), "{err:#}");
    assert_eq!(
        snapshot, "name = demo\n",
        "the failed record replaced the snapshot"
    );
    assert!(!pending, "the failed record left its snapshot behind");
    assert_eq!((good.passed, good.total), (2, 2), "{good:?}");
}

#[test]
fn replay_needs_the_snapshot() {
    let repo = repo();
    record(&repo);
    std::fs::remove_dir_all(app::cases_dir(&repo).join("files")).unwrap();
    let err = app::replay(&ReplayOptions {
        repo: &repo,
        build: Some("sh tool.sh"),
        case: None,
        timeout_secs: None,
        port: None,
    })
    .unwrap_err();
    assert!(err.to_string().contains("record again"), "{err}");
    let _ = std::fs::remove_dir_all(&repo);
}

#[cfg(unix)]
#[test]
fn a_front_door_in_a_symlinked_rust_dir_finds_the_original() {
    if Command::new("cargo").arg("--version").output().is_err() {
        return;
    }
    let repo = repo();
    let elsewhere = repo.with_extension("elsewhere");
    let _ = std::fs::remove_dir_all(&elsewhere);
    std::fs::create_dir_all(&elsewhere).unwrap();
    std::os::unix::fs::symlink(&elsewhere, repo.join("rust")).unwrap();
    record(&repo);
    let door = front_door::front_door(&FrontDoorOptions {
        repo: &repo,
        library: false,
        check: true,
        commands: &[],
    })
    .unwrap();
    let replay = door.replay.unwrap();
    assert_eq!(replay.passed, replay.total, "{:?}", replay.failures);
    assert_eq!(replay.fallback.unwrap().cases, replay.total);
    let _ = std::fs::remove_dir_all(&repo);
    let _ = std::fs::remove_dir_all(&elsewhere);
}

#[cfg(unix)]
#[test]
fn a_case_that_reads_the_folder_keeps_the_snapshot_when_the_list_is_cleared() {
    // Issue #749 review: `fs.base = "."` reaches `files/` through an ancestor, so removing the
    // snapshot would break a case that stays. The cleanup used to look only inside the folder.
    let repo = repo();
    record(&repo);
    let cases = app::cases_dir(&repo);
    // A case of its own, read through the case folder, that no recording wrote.
    std::fs::write(
        cases.join("by-hand.toml"),
        "fs.base = \".\"\nstdout = \"...\"\n",
    )
    .unwrap();

    app::record(&RecordOptions {
        repo: &repo,
        run: &["sh".to_string(), "tool.sh".to_string()],
        inputs: Some(&repo.join("inputs.jsonl")),
        normalize: &[],
        name: Some("tool"),
        traps: false,
        timeout_secs: None,
        http: None,
        server_args: None,
        fresh: Some(&[]),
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

    let snapshot = cases.join("files");
    let kept = snapshot.is_dir();
    let _ = std::fs::remove_dir_all(&repo);
    assert!(
        kept,
        "the snapshot is gone although by-hand.toml reads it through `fs.base = \".\"`"
    );
}

#[test]
fn concurrent_fresh_records_of_one_repo_succeed_and_leave_no_pending_folder() {
    if !common::have("node") {
        return;
    }
    let repo = std::env::temp_dir().join(format!(
        "rust-anything-app-fresh-concurrent-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&repo);
    std::fs::create_dir_all(repo.join("fixtures/project")).unwrap();
    std::fs::write(repo.join("fixtures/project/config.txt"), "name = demo\n").unwrap();
    std::fs::write(
        repo.join("tool.mjs"),
        "import fs from 'node:fs';\n\
         fs.appendFileSync(new URL('runs.txt', import.meta.url), process.ppid + '\\n');\n\
         const text = fs.readFileSync('config.txt', 'utf8');\n\
         setTimeout(() => {\n\
           fs.writeFileSync('out.txt', text);\n\
           process.stdout.write(text);\n\
         }, 80);\n",
    )
    .unwrap();
    std::fs::write(
        repo.join("inputs.jsonl"),
        "{\"name\": \"build\", \"args\": []}\n",
    )
    .unwrap();

    let start = |path: &Path, temp: &str| {
        let temp = repo.join(temp);
        std::fs::create_dir(&temp).unwrap();
        common::cli()
            .args(["app", "record"])
            .arg(path)
            .args([
                "--no-traps",
                "--fresh",
                "fixtures/project/",
                "--name",
                "tool",
                "--inputs",
            ])
            .arg(repo.join("inputs.jsonl"))
            .args(["--json", "--", "node", "tool.mjs"])
            .env("TMPDIR", &temp)
            .env("TMP", &temp)
            .env("TEMP", &temp)
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap()
    };

    let lock_dir = repo.join("rust/.app-record");
    std::fs::create_dir_all(&lock_dir).unwrap();
    let ignore = lock_dir.join(".gitignore");
    // A previous recorder stopped halfway through the second rule. Keep custom rules,
    // including bytes which need not be UTF-8, and recognize an existing CRLF rule.
    let partial = b"/cache-\xff\r\n/.gitignore\r\n/app-rec";
    std::fs::write(&ignore, partial).unwrap();
    std::fs::write(lock_dir.join(".gitignore.rust-anything.321.0.tmp"), partial).unwrap();
    std::fs::write(
        lock_dir.join(".gitignore.rust-anything.user.notes.tmp"),
        "user notes",
    )
    .unwrap();
    let first = start(&repo, "tmp1");
    let second = start(&repo.join("fixtures/.."), "tmp2");
    for child in [first, second] {
        let output = child.wait_with_output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let outcome: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(outcome["cases"], 1, "{outcome}");
    }
    let log = std::fs::read_to_string(repo.join("runs.txt")).unwrap();
    let runs: Vec<_> = log.lines().collect();
    assert_eq!(runs.len(), 4, "{runs:?}");
    assert_eq!(runs[0], runs[1], "recordings overlapped: {runs:?}");
    assert_eq!(runs[2], runs[3], "recordings overlapped: {runs:?}");
    assert!(!repo.join("target").exists(), "record created target/");
    assert_eq!(
        std::fs::read(&ignore).unwrap(),
        [
            partial.as_slice(),
            b"\n/app-record.lock\n/.gitignore.rust-anything.[0-9]*.[0-9]*.tmp\n"
        ]
        .concat()
    );
    if common::have("git") {
        let git = |args: &[&str]| {
            let out = Command::new("git")
                .current_dir(&repo)
                .args(args)
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
            String::from_utf8(out.stdout).unwrap()
        };
        git(&["init", "-q"]);
        let visible = git(&[
            "ls-files",
            "--others",
            "--exclude-per-directory=.gitignore",
            "--",
            "rust",
        ]);
        assert!(visible.contains("rust/app-cases/build.stdout"), "{visible}");
        assert!(
            visible
                .lines()
                .filter(|p| !p.starts_with("rust/app-cases/"))
                .eq(["rust/.app-record/.gitignore.rust-anything.user.notes.tmp"]),
            "{visible}"
        );
    }

    let cases = app::cases_dir(&repo);
    assert_eq!(
        std::fs::read_to_string(cases.join("files/config.txt")).unwrap(),
        "name = demo\n"
    );
    assert_eq!(
        std::fs::read_to_string(cases.join("build.stdout")).unwrap(),
        "name = demo\n"
    );
    let leftovers: Vec<_> = std::fs::read_dir(&cases)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.contains(".pending") || n.contains(".old"))
        .collect();
    let _ = std::fs::remove_dir_all(&repo);
    assert!(leftovers.is_empty(), "leftover staging dirs: {leftovers:?}");
}
