mod common;

use std::path::Path;

use rust_anything::spec::{self, Standing};

fn temp(name: &str) -> common::Scratch {
    common::Scratch::new(
        std::env::temp_dir().join(format!("rust-anything-spec-{name}-{}", std::process::id())),
    )
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

const GREETER: &str = r#"fn main() {
    let name = std::env::args().nth(1).unwrap_or_default();
    if name.is_empty() {
        eprintln!("usage: greet <name>");
        std::process::exit(2);
    }
    println!("Hello, {name}!");
}
"#;

fn standing(outcome: &spec::CheckOutcome, case: &str) -> (Standing, bool) {
    let c = outcome.cases.iter().find(|c| c.name == case).unwrap();
    (c.standing, c.passed)
}

#[test]
fn a_new_app_is_done_only_when_every_approved_case_passes_unchanged() {
    let root = temp("flow");
    let app = root.join("greet");
    spec::new_app(&app, None).unwrap();

    let first = spec::check(&app, None).unwrap();
    assert!(!first.done);
    assert_eq!(standing(&first, "hello"), (Standing::Draft, false));
    assert_eq!(first.approved.total, 0, "a draft is not proof");

    spec::approve(&app, &[]).unwrap();
    let stub = spec::check(&app, None).unwrap();
    assert!(!stub.done);
    assert_eq!((stub.approved.passed, stub.approved.total), (0, 1));
    let stub_next = stub.next.as_deref().unwrap();
    assert!(stub_next.contains("hello"), "{stub_next}");
    assert!(!stub_next.contains("1 of 1 approved cases"), "{stub_next}");
    assert!(stub_next.contains("the approved case fails"), "{stub_next}");

    write(&app.join("src/main.rs"), GREETER);
    let written = spec::check(&app, None).unwrap();
    assert!(written.done, "{}", spec::text(&written));
    assert_eq!((written.approved.passed, written.approved.total), (1, 1));

    write(&app.join(spec::CASES).join("hello.stdout"), "Hi, world!\n");
    let edited = spec::check(&app, None).unwrap();
    assert!(!edited.done);
    assert_eq!(standing(&edited, "hello"), (Standing::Changed, false));
    let edited_next = edited.next.as_deref().unwrap();
    assert!(edited_next.contains("changed"), "{edited_next}");
    assert!(
        !edited_next.contains("approved cases changed"),
        "{edited_next}"
    );
    assert!(
        edited_next.contains("the approved case `hello` changed since the user approved it"),
        "{edited_next}"
    );

    write(
        &app.join(spec::CASES).join("hello.stdout"),
        "Hello, world!\n",
    );
    write(
        &app.join(spec::CASES).join("no-name.toml"),
        "bin.name = \"greet\"\nargs = []\nstatus.code = 2\nfs.sandbox = true\n",
    );
    write(
        &app.join(spec::CASES).join("no-name.stderr"),
        "usage: greet <name>\n",
    );
    let drafted = spec::check(&app, None).unwrap();
    assert!(!drafted.done, "a passing draft still waits for the user");
    assert_eq!(standing(&drafted, "no-name"), (Standing::Draft, true));

    spec::approve(&app, &["no-name".to_string()]).unwrap();
    assert!(spec::check(&app, None).unwrap().done);

    let spec_md = app.join(spec::SPEC);
    let text = std::fs::read_to_string(&spec_md).unwrap();
    write(
        &spec_md,
        &format!("{text}\n- [ ] Should a name with spaces be quoted?\n"),
    );
    let asked = spec::check(&app, None).unwrap();
    assert!(!asked.done);
    assert_eq!(
        asked.open_questions,
        ["Should a name with spaces be quoted?"]
    );
    // Markdown's other task-item markers are the same open question (#1764).
    for marker in ["*", "+"] {
        write(
            &spec_md,
            &format!("{text}\n{marker} [ ] Should a name with spaces be quoted?\n"),
        );
        let asked = spec::check(&app, None).unwrap();
        assert!(!asked.done, "`{marker} [ ]` is an open question");
        assert_eq!(
            asked.open_questions,
            ["Should a name with spaces be quoted?"]
        );
    }
    for marker in ["-", "*", "+"] {
        write(
            &spec_md,
            &format!("{text}\n{marker} [x] Should a name with spaces be quoted? No.\n"),
        );
        assert!(
            spec::check(&app, None).unwrap().done,
            "`{marker} [x]` is answered"
        );
    }

    std::fs::remove_file(app.join(spec::CASES).join("no-name.toml")).unwrap();
    std::fs::remove_file(app.join(spec::CASES).join("no-name.stderr")).unwrap();
    let removed = spec::check(&app, None).unwrap();
    assert!(!removed.done, "an approved case cannot be deleted away");
    assert_eq!(removed.removed, ["no-name"]);

    // Issue #1490: with every case gone, `spec/cases` is empty and `spec approve` refuses it, so
    // the advice has to be to write cases instead.
    // Every case file goes; `rust-anything.json` in the same folder is the spec's own record.
    for entry in std::fs::read_dir(app.join(spec::CASES)).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "toml") {
            std::fs::remove_file(&path).unwrap();
        }
    }
    for entry in std::fs::read_dir(app.join(spec::CASES)).unwrap() {
        let path = entry.unwrap().path();
        if matches!(
            path.extension().and_then(|e| e.to_str()),
            Some("stdout" | "stderr" | "in" | "out")
        ) {
            std::fs::remove_file(&path).unwrap();
        }
    }
    let empty = spec::check(&app, None).unwrap();
    assert!(!empty.done, "removing every case is still not done");
    let next = spec::text(&empty);
    assert!(next.contains("write new cases in"), "{next}");
    assert!(!next.contains("spec approve"), "{next}");
    assert!(next.contains("approved cases: none yet"), "{next}");
}

#[test]
fn the_cli_starts_an_app_once_and_check_fails_until_done() {
    let root = temp("cli");
    let app = root.join("tool");
    let made = common::cli().arg("new").arg(&app).output().unwrap();
    assert!(made.status.success());
    assert!(app.join(spec::SPEC).is_file());
    let stdout = String::from_utf8_lossy(&made.stdout);
    let approve = format!(
        "`rust-anything spec approve {}`",
        rust_anything::app::cli_path(&app)
    );
    assert!(stdout.contains(&approve), "{approve} not in {stdout}");
    let cases = app.join("spec").join("cases");
    assert!(
        stdout.contains(&format!("its cases in {} ", cases.display())),
        "{stdout}"
    );

    let again = common::cli().arg("new").arg(&app).output().unwrap();
    assert!(!again.status.success(), "new never writes over files");

    let check = common::cli()
        .args(["spec", "check", "--json"])
        .arg(&app)
        .output()
        .unwrap();
    assert!(!check.status.success());
    let json: serde_json::Value = serde_json::from_slice(&check.stdout).unwrap();
    assert_eq!(json["schema"], "rust-anything/spec-check@1");
    assert_eq!(json["done"], false);

    let added = common::cli()
        .args(["rules", "--add", "Names keep their case."])
        .arg(&app)
        .output()
        .unwrap();
    assert!(added.status.success());
    let rules = std::fs::read_to_string(app.join(spec::RULES)).unwrap();
    assert!(rules.contains("- Names keep their case."));
    assert!(!app.join("rust").exists());
}

#[test]
fn new_quotes_a_folder_with_a_space_in_its_next_step() {
    let root = temp("space");
    let app = root.join("my tool");
    let made = common::cli()
        .arg("new")
        .arg(&app)
        .args(["--name", "my-tool"])
        .output()
        .unwrap();
    assert!(made.status.success(), "{made:?}");
    let stdout = String::from_utf8_lossy(&made.stdout);
    let quoted = rust_anything::app::cli_path(&app);
    assert_ne!(quoted, app.display().to_string(), "a space is quoted");
    assert!(
        stdout.contains(&format!("`rust-anything spec approve {quoted}`")),
        "{stdout}"
    );
}

#[test]
fn a_name_cargo_would_refuse_is_refused_before_any_file_is_written() {
    let root = temp("name");
    let dir = root.join("2fast");
    let from_folder = spec::new_app(&dir, None).unwrap_err().to_string();
    assert!(from_folder.contains("(pass --name)"), "{from_folder}");
    assert!(!dir.join("Cargo.toml").exists());
    let from_flag = spec::new_app(&dir, Some("2fast")).unwrap_err().to_string();
    assert!(from_flag.contains("--name 2fast"), "{from_flag}");
    assert!(!from_flag.contains("pass --name"), "{from_flag}");
    assert!(spec::new_app(&dir, Some("fast")).is_ok());
}

#[test]
fn new_rejects_cargo_reserved_binary_names_before_writing() {
    let root = temp("reserved-bin");
    for name in ["deps", "examples", "build", "incremental"] {
        let dir = root.join(name);
        for explicit_name in [None, Some(name)] {
            let error = spec::new_app(&dir, explicit_name).unwrap_err().to_string();
            assert!(error.contains("--name") && error.contains(name), "{error}");
            assert!(!dir.exists(), "new wrote to {}", dir.display());
        }
        assert!(spec::new_app(&dir, Some("my-tool")).is_ok());
    }
}

#[test]
fn one_changed_case_reads_singular_and_two_changed_cases_keep_the_plural() {
    let root = temp("changed-count");
    let app = root.join("greet");
    spec::new_app(&app, None).unwrap();
    spec::approve(&app, &[]).unwrap();

    write(
        &app.join(spec::CASES).join("no-name.toml"),
        "bin.name = \"greet\"\nargs = []\nstatus.code = 2\nfs.sandbox = true\n",
    );
    write(&app.join(spec::CASES).join("no-name.stderr"), "usage\n");
    spec::approve(&app, &["no-name".to_string()]).unwrap();

    write(&app.join(spec::CASES).join("hello.stdout"), "Hi, world!\n");
    let one = spec::check(&app, None).unwrap();
    let one_next = one.next.as_deref().unwrap();
    assert!(
        one_next.contains("the approved case `hello` changed since the user approved it"),
        "{one_next}"
    );
    assert!(!one_next.contains("approved cases changed"), "{one_next}");

    write(&app.join(spec::CASES).join("no-name.stderr"), "usage!\n");
    let two = spec::check(&app, None).unwrap();
    let two_next = two.next.as_deref().unwrap();
    assert!(
        two_next.contains("approved cases changed since the user approved them"),
        "{two_next}"
    );
    assert!(!two_next.contains("the approved case `"), "{two_next}");
}

fn copy_case(app: &Path, from: &str, to: &str) {
    let cases = app.join(spec::CASES);
    for ext in ["toml", "stdout"] {
        std::fs::copy(
            cases.join(format!("{from}.{ext}")),
            cases.join(format!("{to}.{ext}")),
        )
        .unwrap();
    }
}

fn remove_case(app: &Path, name: &str) {
    let cases = app.join(spec::CASES);
    for ext in ["toml", "stdout"] {
        std::fs::remove_file(cases.join(format!("{name}.{ext}"))).unwrap();
    }
}

#[test]
fn one_removed_case_reads_singular_and_two_removed_cases_keep_the_plural() {
    let root = temp("removed-count");
    let app = root.join("greet");
    spec::new_app(&app, None).unwrap();
    copy_case(&app, "hello", "bye");
    copy_case(&app, "hello", "later");
    spec::approve(&app, &[]).unwrap();

    remove_case(&app, "bye");
    let one = spec::check(&app, None).unwrap();
    let one_next = one.next.as_deref().unwrap();
    assert!(
        one_next.contains(
            "the approved case `bye` was removed. Put it back, or ask the user to approve the spec without it"
        ),
        "{one_next}"
    );
    assert!(!one_next.contains("cases were removed"), "{one_next}");

    remove_case(&app, "later");
    let two = spec::check(&app, None).unwrap();
    let two_next = two.next.as_deref().unwrap();
    assert!(
        two_next.contains("approved cases were removed: bye, later. Put them back, or ask the user to approve the spec without them"),
        "{two_next}"
    );

    remove_case(&app, "hello");
    let none_left = spec::check(&app, None).unwrap();
    let none_next = none_left.next.as_deref().unwrap();
    assert!(
        none_next.contains(
            "approved cases were removed: bye, hello, later. Put them back, or write new cases"
        ),
        "{none_next}"
    );
}

#[test]
fn one_removed_case_with_no_cases_left_reads_singular() {
    let root = temp("removed-last");
    let app = root.join("greet");
    spec::new_app(&app, None).unwrap();
    spec::approve(&app, &[]).unwrap();
    remove_case(&app, "hello");
    let next = spec::check(&app, None).unwrap().next.unwrap();
    assert!(
        next.contains("the approved case `hello` was removed. Put it back, or write new cases"),
        "{next}"
    );
    assert!(next.contains("then ask the user to approve them"), "{next}");
}

#[test]
fn one_draft_case_reads_singular_and_two_drafts_keep_the_plural() {
    let root = temp("draft-count");
    let app = root.join("greet");
    spec::new_app(&app, None).unwrap();
    write(&app.join("src/main.rs"), SIMPLE_HELLO);
    spec::approve(&app, &[]).unwrap();

    copy_case(&app, "hello", "bye");
    let one = spec::check(&app, None).unwrap();
    let one_next = one.next.as_deref().unwrap();
    assert!(
        one_next.contains("`bye` is not approved: show the user and ask them to run `"),
        "{one_next}"
    );
    assert!(
        one_next.ends_with(", or delete it if they reject it"),
        "{one_next}"
    );

    copy_case(&app, "hello", "later");
    let two = spec::check(&app, None).unwrap();
    let two_next = two.next.as_deref().unwrap();
    assert!(
        two_next.contains("bye, later not approved: show the user and ask them to run `"),
        "{two_next}"
    );
    assert!(
        two_next.ends_with(", or delete the ones they reject"),
        "{two_next}"
    );
}

const SIMPLE_HELLO: &str = r#"fn main() {
    println!("Hello, world!");
}
"#;

fn app_with_hello_and_no_name(root: &Path, name: &str, app_src: &str) -> std::path::PathBuf {
    let app = root.join(name);
    spec::new_app(&app, None).unwrap();
    write(&app.join("src/main.rs"), app_src);
    write(
        &app.join(spec::CASES).join("hello.toml"),
        "bin.name = \"greet\"\nargs = []\nstatus.code = 0\nfs.sandbox = true\n",
    );
    write(
        &app.join(spec::CASES).join("hello.stdout"),
        "Hello, world!\n",
    );
    write(
        &app.join(spec::CASES).join("no-name.toml"),
        "bin.name = \"greet\"\nargs = []\nstatus.code = 2\nfs.sandbox = true\n",
    );
    spec::approve(&app, &[]).unwrap();
    app
}

#[test]
fn failed_count_reads_fails_for_one_failure_and_fail_for_more() {
    let root = temp("failed-count");

    let one_failure = app_with_hello_and_no_name(&root, "one-failure", SIMPLE_HELLO);
    let one = spec::check(&one_failure, None).unwrap();
    let one_next = one.next.as_deref().unwrap();
    assert!(
        one_next.contains("1 of 2 approved cases fails"),
        "{one_next}"
    );
    assert_eq!(one.approved.total, 2);

    let both_fail = app_with_hello_and_no_name(&root, "both-fail", "fn main() {}\n");
    let two = spec::check(&both_fail, None).unwrap();
    let two_next = two.next.as_deref().unwrap();
    assert!(
        two_next.contains("2 of 2 approved cases fail"),
        "{two_next}"
    );
    assert!(
        !two_next.contains("2 of 2 approved cases fails"),
        "{two_next}"
    );
    assert_eq!(two.approved.total, 2);
}

#[test]
fn a_changed_case_that_still_passes_is_not_reported_as_failing() {
    let root = temp("changed-passing");
    let app = root.join("greet");
    spec::new_app(&app, None).unwrap();
    write(&app.join("src/main.rs"), SIMPLE_HELLO);
    write(
        &app.join(spec::CASES).join("hello.toml"),
        "bin.name = \"greet\"\nargs = []\nstatus.code = 0\nfs.sandbox = true\n",
    );
    write(
        &app.join(spec::CASES).join("hello.stdout"),
        "Hello, world!\n",
    );
    spec::approve(&app, &[]).unwrap();

    // A comment is an edit to the case, so the approval is stale, but the app still matches it.
    write(
        &app.join(spec::CASES).join("hello.toml"),
        "bin.name = \"greet\"\nargs = []\nstatus.code = 0\nfs.sandbox = true\n\n# edited\n",
    );
    let check = spec::check(&app, None).unwrap();
    assert_eq!(standing(&check, "hello"), (Standing::Changed, true));
    assert!(!check.done, "a changed case still waits for the user");
    assert_eq!(
        (check.approved.passed, check.approved.total),
        (1, 1),
        "the case passes, so the status line cannot name a failure"
    );
    let text = spec::text(&check);
    assert!(text.contains("approved cases: 1 of 1 pass"), "{text}");
    assert!(!text.contains("failing hello"), "{text}");
}

#[test]
fn a_failing_stdout_is_named_by_where_it_differs_not_by_a_matching_line() {
    let root = temp("failing-at");
    let app = root.join("greet");
    spec::new_app(&app, None).unwrap();
    write(&app.join("src/main.rs"), SIMPLE_HELLO);
    write(
        &app.join(spec::CASES).join("hello.toml"),
        "bin.name = \"greet\"
args = []
status.code = 0
fs.sandbox = true
",
    );
    write(
        &app.join(spec::CASES).join("hello.stdout"),
        "Hello, world!
Bye
",
    );
    spec::approve(&app, &[]).unwrap();

    let check = spec::check(&app, None).unwrap();
    let text = spec::text(&check);
    let failing = text.lines().find(|l| l.contains("failing hello")).unwrap();
    assert!(
        failing.contains("at stdout (lines missing), line 2"),
        "{text}"
    );
    assert!(!failing.contains("stdout:   Hello, world!"), "{text}");
    let next = check.next.as_deref().unwrap();
    assert!(next.contains("at stdout (lines missing), line 2"), "{next}");
    assert!(!next.contains("stdout:   Hello, world!"), "{next}");
}

#[test]
fn spec_check_with_case_reads_the_approved_case_singular() {
    let root = temp("with-case");
    let app = root.join("greet");
    spec::new_app(&app, None).unwrap();
    spec::approve(&app, &[]).unwrap();

    let scoped = spec::check(&app, Some("hello")).unwrap();
    let next = scoped.next.as_deref().unwrap();
    assert_eq!(scoped.approved.total, 1);
    assert!(next.contains("the approved case fails"), "{next}");
    assert!(!next.contains("1 of 1 approved cases"), "{next}");
}

#[test]
fn the_cli_approve_shows_each_argument_unambiguously() {
    let root = temp("approve-args");
    let app = root.join("tool");
    spec::new_app(&app, None).unwrap();
    let cases = app.join(spec::CASES);
    write(
        &cases.join("spaced.toml"),
        "bin.name = \"tool\"\nargs = [\"a b\", \"\", \"c\"]\nstatus.code = 0\nfs.sandbox = true\n",
    );
    write(&cases.join("spaced.stdout"), "x\n");
    write(
        &cases.join("bare.toml"),
        "bin.name = \"tool\"\nargs = []\nstatus.code = 0\nfs.sandbox = true\n",
    );
    write(&cases.join("bare.stdout"), "x\n");

    let out = common::cli()
        .args(["spec", "approve"])
        .arg(&app)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("Approved spaced: 'a b' '' c\n"), "{stdout}");
    assert!(
        stdout.contains("Approved bare: (no arguments)\n"),
        "{stdout}"
    );
    assert!(stdout.contains("Approved hello: world\n"), "{stdout}");
}
