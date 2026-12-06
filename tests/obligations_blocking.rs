//! What blocks a `lift`: the obligations that no recorded case exercises, the families that nobody
//! attested, and the expected outputs that carry a `...` line. Each one is waived only by a
//! decision that a person wrote (`rust/DECISIONS.md` and `rust/obligations-decisions.toml`).
//!
//! Each test builds a small repository in a temporary folder, copied from an `obligations-*`
//! fixture, and writes the recorded cases into it by hand: the rules are tested without the
//! recorders.

mod common;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use rust_anything::obligations::standing::{
    ADR_FILE, DECISIONS_FILE, Standing, attest, check, standing, standing_text, waive,
};
use rust_anything::obligations::{Completeness, Family};
use serde_json::Value;

const CLI: &str = env!("CARGO_BIN_EXE_rust-anything");

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let dest = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &dest);
        } else {
            std::fs::copy(entry.path(), &dest).unwrap();
        }
    }
}

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "rust-anything-blocking-it-{}-{tag}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A copy of the `obligations-<name>` fixture, in its own folder.
fn repo(name: &str, tag: &str) -> PathBuf {
    let root = scratch(tag);
    copy_dir(&fixture(&format!("obligations-{name}")), &root);
    root
}

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn get(root: &Path, rel: &str) -> String {
    std::fs::read_to_string(root.join(rel)).unwrap()
}

/// A recorded CLI case, as `app record` writes it.
fn cli_case(root: &Path, name: &str, args: &[&str]) {
    let list: Vec<String> = args
        .iter()
        .map(|a| serde_json::to_string(a).unwrap())
        .collect();
    put(
        root,
        &format!("rust/app-cases/{name}.toml"),
        &format!("args = [{}]\n", list.join(", ")),
    );
}

const BUILD: &str = "command:src/cli.ts#build";

fn uncovered(s: &Standing, id: &str) -> bool {
    s.blocking.uncovered.iter().any(|u| u.id == id)
}

fn waived(s: &Standing, id: &str) -> bool {
    s.waived.iter().any(|w| w.id == id)
}

fn family(
    s: &Standing,
    which: Family,
) -> Option<&rust_anything::obligations::standing::UnattestedFamily> {
    s.blocking.families.iter().find(|f| f.family == which)
}

/// Waives everything that has no case and attests every family: the repository is decided.
fn decide(root: &Path) {
    common::decide_obligations(root);
}

fn nothing_written(root: &Path) {
    assert!(
        !root.join(ADR_FILE).exists() && !root.join(DECISIONS_FILE).exists(),
        "a refusal writes nothing"
    );
}

fn run(args: &[&str]) -> Output {
    Command::new(CLI).args(args).output().unwrap()
}

fn out(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

// ---------------------------------------------------------------------------------------------
// The obligations that no case exercises.

#[test]
fn an_obligation_no_case_exercises_blocks_until_it_is_waived() {
    let root = repo("ts-cli", "waive");
    let before = standing(&root).unwrap();
    assert!(before.blocks());
    assert!(uncovered(&before, BUILD), "{before:#?}");

    let done = waive(&root, &[BUILD.to_string()], "built by hand in the demo").unwrap();
    assert_eq!(done.adr, "ADR-001");
    assert_eq!(done.items, [BUILD]);

    let after = standing(&root).unwrap();
    assert!(!uncovered(&after, BUILD), "{after:#?}");
    assert!(waived(&after, BUILD), "{after:#?}");
    // Only that one was waived.
    assert_eq!(
        after.blocking.uncovered.len() + 1,
        before.blocking.uncovered.len()
    );

    let adr = get(&root, ADR_FILE);
    assert!(adr.starts_with("# Decisions\n"), "{adr}");
    assert!(adr.contains("## ADR-001: Waive 1 obligation"), "{adr}");
    assert!(
        adr.contains(BUILD) && adr.contains("built by hand in the demo"),
        "{adr}"
    );
    let toml = get(&root, DECISIONS_FILE);
    assert!(
        toml.contains("[[waive]]") && toml.contains("adr = \"ADR-001\""),
        "{toml}"
    );
    assert!(
        toml.contains(BUILD) && toml.contains("built by hand in the demo"),
        "{toml}"
    );
}

#[test]
fn a_covered_obligation_does_not_block() {
    let root = repo("ts-cli", "covered");
    assert!(uncovered(&standing(&root).unwrap(), BUILD));
    cli_case(&root, "build", &["build"]);
    let s = standing(&root).unwrap();
    assert!(!uncovered(&s, BUILD), "{s:#?}");
}

#[test]
fn removing_the_adr_makes_the_decisions_file_invalid() {
    let root = repo("ts-cli", "adr-gone");
    waive(&root, &[BUILD.to_string()], "because").unwrap();
    let adr = get(&root, ADR_FILE).replace("## ADR-001", "## NOTE-001");
    put(&root, ADR_FILE, &adr);
    let err = format!("{:#}", standing(&root).unwrap_err());
    assert!(
        err.starts_with("invalid rust/obligations-decisions.toml:"),
        "{err}"
    );
    assert!(
        err.contains(
            "ADR-001 is not in rust/DECISIONS.md: a waiver only holds with its decision record"
        ),
        "{err}"
    );
}

#[test]
fn a_pattern_stores_the_ids_it_expanded_to_and_a_later_obligation_blocks() {
    let root = repo("ts-cli", "pattern");
    let done = waive(&root, &["command:src/cli.ts#*".to_string()], "all commands").unwrap();
    assert!(
        done.items
            .iter()
            .all(|i| i.starts_with("command:src/cli.ts#"))
    );
    assert!(done.items.len() >= 2, "{:?}", done.items);
    assert_eq!(done.pattern.as_deref(), Some("command:src/cli.ts#*"));
    let toml = get(&root, DECISIONS_FILE);
    assert!(
        toml.contains("pattern = \"command:src/cli.ts#*\""),
        "{toml}"
    );
    for id in &done.items {
        assert!(toml.contains(id.as_str()), "{id} not stored: {toml}");
    }
    let s = standing(&root).unwrap();
    assert!(
        !s.blocking
            .uncovered
            .iter()
            .any(|u| u.id.starts_with("command:"))
    );

    // A command added afterwards is not covered by what was written.
    let path = root.join("src/cli.ts");
    let text = std::fs::read_to_string(&path).unwrap().replace(
        "program.parse(process.argv);",
        "const lint = program.command(\"lint\");\nlint.option(\"--fix\");\nprogram.parse(process.argv);",
    );
    std::fs::write(&path, text).unwrap();
    let later = standing(&root).unwrap();
    assert!(uncovered(&later, "command:src/cli.ts#lint"), "{later:#?}");
}

#[test]
fn a_pattern_matches_a_reexported_class_through_its_alias() {
    let root = scratch("python-alias-pattern");
    copy_dir(&fixture("python"), &root);
    let done = waive(
        &root,
        &["export:src/textkit/__init__.py#Sta*".to_string()],
        "the re-export is the same class",
    )
    .unwrap();
    assert_eq!(done.items, ["export:src/textkit/stack.py#Stack"]);
    assert!(waived(
        &standing(&root).unwrap(),
        "export:src/textkit/stack.py#Stack"
    ));
}

#[test]
fn a_pattern_that_matches_nothing_blocking_is_refused() {
    let root = repo("ts-cli", "pattern-none");
    let err = format!(
        "{:#}",
        waive(&root, &["nothing:*".to_string()], "x").unwrap_err()
    );
    assert!(err.contains("nothing to waive"), "{err}");
    nothing_written(&root);
}

#[test]
fn waiving_what_cannot_be_waived_is_refused_and_writes_nothing() {
    let root = repo("ts-cli", "refuse");
    cli_case(&root, "build", &["build"]);
    let err = format!("{:#}", waive(&root, &[BUILD.to_string()], "x").unwrap_err());
    assert!(
        err.contains(&format!("nothing to waive: `{BUILD}` has a recorded case")),
        "{err}"
    );
    let err = format!(
        "{:#}",
        waive(&root, &["export:src/none.ts#f".to_string()], "x").unwrap_err()
    );
    assert!(
        err.contains("nothing to waive: `export:src/none.ts#f` is not in the ledger"),
        "{err}"
    );
    nothing_written(&root);

    // One bad argument among good ones refuses the whole call.
    let err = waive(
        &root,
        &["command:src/cli.ts#serve".to_string(), BUILD.to_string()],
        "x",
    );
    assert!(err.is_err());
    nothing_written(&root);

    // Waived once, a second time is refused.
    waive(&root, &["command:src/cli.ts#serve".to_string()], "why").unwrap();
    let before = (get(&root, ADR_FILE), get(&root, DECISIONS_FILE));
    let err = format!(
        "{:#}",
        waive(&root, &["command:src/cli.ts#serve".to_string()], "again").unwrap_err()
    );
    assert!(
        err.contains("nothing to waive: `command:src/cli.ts#serve` is already waived"),
        "{err}"
    );
    assert_eq!(before, (get(&root, ADR_FILE), get(&root, DECISIONS_FILE)));
}

#[test]
fn an_empty_or_multi_line_reason_is_refused() {
    let root = repo("ts-cli", "reason");
    for reason in ["", "   ", "first line\nsecond line"] {
        let err = waive(&root, &[BUILD.to_string()], reason);
        assert!(err.is_err(), "{reason:?} must be refused");
        nothing_written(&root);
    }
    let err = attest(&root, &[Family::Flag], "");
    assert!(err.is_err());
    nothing_written(&root);
}

#[test]
fn a_second_decision_gets_the_next_adr_number() {
    let root = repo("ts-cli", "adr-number");
    waive(&root, &[BUILD.to_string()], "first").unwrap();
    let second = waive(&root, &["command:src/cli.ts#serve".to_string()], "second").unwrap();
    assert_eq!(second.adr, "ADR-002");
    let adr = get(&root, ADR_FILE);
    assert_eq!(adr.matches("## ADR-").count(), 2, "{adr}");
    assert_eq!(adr.matches("# Decisions").count(), 1, "{adr}");
}

#[test]
fn an_adr_speaks_of_one_item_in_the_singular_and_of_two_in_the_plural() {
    let root = repo("ts-cli", "adr-number-words");
    waive(&root, &["env:PORT".to_string()], "one").unwrap();
    waive(
        &root,
        &["command:src/cli.ts#serve".to_string(), BUILD.to_string()],
        "two",
    )
    .unwrap();
    attest(&root, &[Family::Flag], "one family").unwrap();
    attest(&root, &[Family::Env, Family::Command], "two families").unwrap();
    let adr = get(&root, ADR_FILE);
    let consequences = |n: usize| -> String {
        let section = adr.split("## ADR-").nth(n).unwrap();
        section
            .lines()
            .find(|l| l.contains("Consequences"))
            .unwrap()
            .to_string()
    };
    let one = consequences(1);
    assert!(
        one.contains("no longer stops on it,") && one.contains("reproduces it;"),
        "{adr}"
    );
    assert!(
        one.contains("make it block again") && !one.contains("them"),
        "{adr}"
    );
    let two = consequences(2);
    assert!(
        two.contains("no longer stops on them,") && two.contains("make them block again"),
        "{adr}"
    );
    assert!(adr.contains("cannot prove this family complete"), "{adr}");
    assert!(
        adr.contains("cannot prove these families complete"),
        "{adr}"
    );
    let one = consequences(3);
    assert!(
        one.contains("accepts the family as it is listed today"),
        "{adr}"
    );
    assert!(one.contains("ledger of the family changes"), "{adr}");
    let two = consequences(4);
    assert!(
        two.contains("accepts the families as they are listed today"),
        "{adr}"
    );
    assert!(two.contains("ledger of any of them changes"), "{adr}");
}

#[test]
fn an_adr_cites_at_most_ten_ids() {
    let root = repo("ts-cli", "adr-ten");
    let all: Vec<String> = standing(&root)
        .unwrap()
        .blocking
        .uncovered
        .iter()
        .map(|u| u.id.clone())
        .collect();
    assert!(all.len() > 10, "{all:?}");
    waive(&root, &all, "the whole demo").unwrap();
    let adr = get(&root, ADR_FILE);
    let more = all.len() - 10;
    assert!(
        adr.contains(&format!(
            "and {more} more, listed in rust/obligations-decisions.toml"
        )),
        "{adr}"
    );
    assert_eq!(
        adr.matches("`export:").count()
            + adr.matches("`command:").count()
            + adr.matches("`flag:").count()
            + adr.matches("`env:").count()
            + adr.matches("`route:").count()
            + adr.matches("`error-path:").count(),
        10,
        "{adr}"
    );
}

#[test]
fn a_waived_id_that_no_longer_exists_is_a_note_not_a_block() {
    let root = repo("ts-cli", "gone");
    waive(&root, &[BUILD.to_string()], "because").unwrap();
    let path = root.join("src/cli.ts");
    let text = std::fs::read_to_string(&path)
        .unwrap()
        .replace("program.command(\"build\")", "program.command(\"compile\")");
    std::fs::write(&path, text).unwrap();
    let s = standing(&root).unwrap();
    assert!(!uncovered(&s, BUILD));
    assert!(s.notes.iter().any(|n| n.contains(BUILD)), "{:#?}", s.notes);
}

// ---------------------------------------------------------------------------------------------
// The families that nobody attested.

#[test]
fn every_family_the_ledger_cannot_prove_complete_blocks_until_it_is_attested() {
    let root = repo("ts-cli", "families");
    let s = standing(&root).unwrap();
    let names: Vec<Family> = s.blocking.families.iter().map(|f| f.family).collect();
    assert!(
        names.contains(&Family::Command) && names.contains(&Family::Flag),
        "{names:?}"
    );
    assert!(
        s.blocking
            .families
            .iter()
            .all(|f| f.state != Completeness::Complete && f.stale.is_none()),
        "{s:#?}"
    );

    let done = attest(
        &root,
        &[Family::Command],
        "the command table is read by hand",
    )
    .unwrap();
    assert_eq!(done.adr, "ADR-001");
    let after = standing(&root).unwrap();
    assert!(family(&after, Family::Command).is_none(), "{after:#?}");
    assert!(family(&after, Family::Flag).is_some());
    let attested = after
        .attested
        .iter()
        .find(|a| a.family == Family::Command)
        .unwrap();
    assert_eq!(attested.adr, "ADR-001");

    let toml = get(&root, DECISIONS_FILE);
    assert!(
        toml.contains("[[attest]]") && toml.contains("family = \"command\""),
        "{toml}"
    );
    assert!(toml.contains("fingerprint = \""), "{toml}");
    let adr = get(&root, ADR_FILE);
    assert!(
        adr.contains("## ADR-001: Attest 1 family: command"),
        "{adr}"
    );
}

#[test]
fn an_attestation_goes_stale_when_the_source_changes() {
    let root = repo("ts-cli", "stale");
    let families: Vec<Family> = standing(&root)
        .unwrap()
        .blocking
        .families
        .iter()
        .map(|f| f.family)
        .collect();
    attest(&root, &families, "read by hand").unwrap();
    assert!(standing(&root).unwrap().blocking.families.is_empty());

    // One more flag: the flags family is no longer the one that was attested.
    let path = root.join("src/cli.ts");
    let text = std::fs::read_to_string(&path).unwrap().replace(
        "build.option(\"--out <dir>\");",
        "build.option(\"--out <dir>\");\nbuild.option(\"--extra\");",
    );
    assert!(text.contains("--extra"));
    std::fs::write(&path, text).unwrap();
    let s = standing(&root).unwrap();
    let flag = family(&s, Family::Flag).unwrap_or_else(|| panic!("{s:#?}"));
    let stale = flag.stale.as_ref().expect("a stale attestation");
    assert_eq!(stale.adr, "ADR-001");
    assert!(stale.obligations < flag.obligations, "{stale:?} {flag:?}");
    assert!(
        family(&s, Family::Command).is_none(),
        "an untouched family stays attested"
    );

    // The message gives the two numbers and the ADR.
    let text = standing_text(&s, &root);
    assert!(
        text.contains("ADR-001") && text.contains(&stale.obligations.to_string()),
        "{text}"
    );

    // Attesting again appends: the file keeps the history, and the last attestation prevails.
    attest(&root, &[Family::Flag], "read again").unwrap();
    assert!(standing(&root).unwrap().blocking.families.is_empty());
    let toml = get(&root, DECISIONS_FILE);
    assert_eq!(toml.matches("family = \"flag\"").count(), 2, "{toml}");
}

#[test]
fn shifting_lines_does_not_make_an_attestation_stale() {
    let root = repo("ts-server", "shift");
    let families: Vec<Family> = standing(&root)
        .unwrap()
        .blocking
        .families
        .iter()
        .map(|f| f.family)
        .collect();
    assert!(families.contains(&Family::Route), "{families:?}");
    attest(&root, &families, "read by hand").unwrap();
    assert!(standing(&root).unwrap().blocking.families.is_empty());

    let path = root.join("src/server.ts");
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(
        &path,
        format!("// a new first line\n// and another\n{text}"),
    )
    .unwrap();
    let s = standing(&root).unwrap();
    assert!(s.blocking.families.is_empty(), "{s:#?}");
}

#[test]
fn a_changed_alias_makes_an_attestation_stale() {
    let root = repo("ts-cli", "alias");
    attest(&root, &[Family::Flag], "read by hand").unwrap();
    assert!(family(&standing(&root).unwrap(), Family::Flag).is_none());

    // Same ids, same number: only the alias changes (`-p` becomes `-P`).
    let path = root.join("src/cli.ts");
    let text = std::fs::read_to_string(&path)
        .unwrap()
        .replace("\"-p, --port <number>\"", "\"-P, --port <number>\"");
    assert!(text.contains("-P, --port"), "{text}");
    std::fs::write(&path, text).unwrap();
    let s = standing(&root).unwrap();
    let flag = family(&s, Family::Flag).unwrap_or_else(|| panic!("{s:#?}"));
    let stale = flag.stale.as_ref().expect("a stale attestation");
    assert_eq!(stale.obligations, flag.obligations, "{stale:?} {flag:?}");
}

#[test]
fn a_complete_family_cannot_be_attested() {
    let root = repo("errors", "complete");
    let s = standing(&root).unwrap();
    assert!(
        family(&s, Family::Export).is_none(),
        "export is complete here, so nothing asks for it: {s:#?}"
    );
    let err = format!("{:#}", attest(&root, &[Family::Export], "x").unwrap_err());
    assert!(
        err.contains("nothing to attest: export is complete"),
        "{err}"
    );
    nothing_written(&root);
}

#[test]
fn a_folder_with_no_source_cannot_be_attested_waived_or_checked() {
    // With no source every family but `export` is `none-found`: a typo in `--repo` would sign
    // for code that does not exist.
    let root = scratch("no-source");
    put(&root, "README.md", "# docs only\n");
    let refused = |verb: &str, err: &str| {
        assert!(
            err.contains(&format!("nothing to {verb} under `"))
                && err.contains(rust_anything::analyze::NO_SOURCE),
            "{verb}: {err}"
        );
    };
    let err = attest(
        &root,
        &[Family::Route, Family::Env],
        "no server, no env reads",
    )
    .unwrap_err();
    refused("attest", &format!("{err:#}"));
    let err = waive(&root, &["env:HOME".to_string()], "x").unwrap_err();
    refused("waive", &format!("{err:#}"));
    refused("check", &format!("{:#}", check(&root).unwrap_err()));
    // Not even the lock of `waive` and `attest`.
    nothing_written(&root);
    assert!(!root.join("rust").exists());

    // `--check` says so instead of printing the commands that attest every family.
    let o = run(&["obligations", root.to_str().unwrap(), "--check"]);
    assert_eq!(o.status.code(), Some(2), "{}", out(&o));
    refused("check", &out(&o));
    assert!(!out(&o).contains("obligations attest"), "{}", out(&o));
    let o = run(&[
        "obligations",
        "attest",
        "env",
        "--reason",
        "x",
        "--repo",
        root.to_str().unwrap(),
    ]);
    assert_eq!(o.status.code(), Some(2), "{}", out(&o));
    refused("attest", &out(&o));
    // The MCP `obligations_check` refuses it the same way.
    let answer = rust_anything::mcp::handle(&serde_json::json!({ "jsonrpc": "2.0", "id": 1,
        "method": "tools/call",
        "params": { "name": "obligations_check", "arguments": { "repo": root } } }))
    .unwrap()["result"]
        .clone();
    assert_eq!(answer["isError"], true, "{answer}");
    refused("check", &answer.to_string());
    assert!(!root.join("rust").exists());

    // The language declared: `analyze` does not call the folder source-less, so a person may
    // still attest what they know, and `--check` lists the families.
    let declared = scratch("no-source-lang");
    put(&declared, "README.md", "# docs only\n");
    put(
        &declared,
        "rust/obligations-source.toml",
        "lang = \"python\"\n",
    );
    attest(&declared, &[Family::Env], "no env reads").unwrap();
    assert!(declared.join(ADR_FILE).is_file());
    assert!(family(&check(&declared).unwrap(), Family::Route).is_some());

    // An original with no source but with a recorded case (a binary): its families can only be
    // attested, and what its cases hold can be waived.
    let binary = scratch("no-source-case");
    cli_case(&binary, "c1", &["--version"]);
    put(&binary, "rust/app-cases/c1.stdout", "v1\n...\n");
    let s = check(&binary).unwrap();
    let wildcard = s.blocking.wildcards[0].id.clone();
    assert!(
        wildcard.starts_with("wildcard:cli:c1#stdout@"),
        "{wildcard}"
    );
    waive(&binary, &[wildcard], "any trailing line").unwrap();
    attest(&binary, &[Family::Env], "a binary reads no variable").unwrap();
    // A recorded request is a recorded case too.
    let server = scratch("no-source-request");
    put(
        &server,
        "rust/app-cases/http/h.toml",
        "[request]\nmethod = \"GET\"\npath = \"/health\"\n\n[response]\nstatus = 200\n",
    );
    attest(&server, &[Family::Route], "one route, recorded").unwrap();
    // A case that could not be read is still a case: the standing lists it.
    let unread = scratch("no-source-unread-case");
    put(&unread, "README.md", "# docs only\n");
    std::fs::create_dir_all(unread.join("rust/app-cases")).unwrap();
    std::fs::write(unread.join("rust/app-cases/c1.toml"), [0xff, 0xfe, b'\n']).unwrap();
    check(&unread).unwrap();
    attest(&unread, &[Family::Env], "a binary reads no variable").unwrap();
    // Stored fallbacks and bindings are reported as before, not as an empty folder.
    let stored = scratch("no-source-fallbacks");
    put(&stored, "rust/obligations-fallbacks.jsonl", "{}\n");
    let err = format!("{:#}", check(&stored).unwrap_err());
    assert!(err.contains("app front-door"), "{err}");
    let bound = scratch("no-source-bindings");
    put(&bound, "rust/obligations-bindings.toml", "nonsense = [\n");
    let err = format!("{:#}", attest(&bound, &[Family::Env], "x").unwrap_err());
    assert!(
        err.contains("invalid rust/obligations-bindings.toml"),
        "{err}"
    );

    // A bad decisions file is still reported first, and nothing is locked.
    let bad = scratch("no-source-bad-decisions");
    put(&bad, DECISIONS_FILE, "nonsense = [\n");
    let err = format!("{:#}", attest(&bad, &[Family::Env], "x").unwrap_err());
    assert!(err.contains(&format!("invalid {DECISIONS_FILE}")), "{err}");
    assert!(!bad.join("rust/.rust-anything").exists());
}

#[test]
fn a_family_attested_with_the_current_ledger_is_not_attested_twice() {
    let root = repo("ts-cli", "twice");
    attest(&root, &[Family::Env], "first").unwrap();
    let before = (get(&root, ADR_FILE), get(&root, DECISIONS_FILE));
    let err = format!("{:#}", attest(&root, &[Family::Env], "second").unwrap_err());
    assert!(
        err.contains("nothing to attest: env is already attested"),
        "{err}"
    );
    assert_eq!(before, (get(&root, ADR_FILE), get(&root, DECISIONS_FILE)));
}

// ---------------------------------------------------------------------------------------------
// The lines that match anything.

fn wildcard_ids(s: &Standing) -> Vec<String> {
    s.blocking.wildcards.iter().map(|w| w.id.clone()).collect()
}

fn wildcard_repo(tag: &str) -> PathBuf {
    let root = repo("ts-cli", tag);
    cli_case(&root, "c1", &["build"]);
    put(&root, "rust/app-cases/c1.stdout", "a\n...\nb\n");
    root
}

#[test]
fn a_dots_line_in_an_expected_file_blocks_until_it_is_waived_by_id() {
    let root = wildcard_repo("wildcard");
    let s = standing(&root).unwrap();
    let ids = wildcard_ids(&s);
    assert_eq!(ids.len(), 1, "{s:#?}");
    assert!(ids[0].starts_with("wildcard:cli:c1#stdout@"), "{}", ids[0]);
    assert_eq!(ids[0].len(), "wildcard:cli:c1#stdout@".len() + 16);
    assert_eq!(s.blocking.wildcards[0].case, "cli:c1");

    waive(&root, &ids, "the output carries a timing line").unwrap();
    let after = standing(&root).unwrap();
    assert!(after.blocking.wildcards.is_empty(), "{after:#?}");
    assert!(waived(&after, &ids[0]));
}

#[test]
fn a_dots_line_the_original_printed_in_a_recorded_case_does_not_block() {
    // A case that `app record` wrote has an entry in `rust-anything.cases.json`: `replay` reads
    // `...` there as a wildcard only in the fields of `wild`. Elsewhere the line is text of the
    // original, compared as written, and there is nothing to waive.
    let root = wildcard_repo("wildcard-recorded");
    let entries = "rust/app-cases/rust-anything.cases.json";
    put(
        &root,
        entries,
        r#"{"schema":"rust-anything-cases/1","cases":{"c1":{"digest":"0","wild":["stderr"]}}}"#,
    );
    let s = standing(&root).unwrap();
    assert!(s.blocking.wildcards.is_empty(), "{s:#?}");

    // The same file blocks as soon as the recording says it made a wildcard of that field.
    put(
        &root,
        entries,
        r#"{"schema":"rust-anything-cases/1","cases":{"c1":{"digest":"0","wild":["stdout"]}}}"#,
    );
    let ids = wildcard_ids(&standing(&root).unwrap());
    assert_eq!(ids.len(), 1, "{ids:?}");
    assert!(ids[0].starts_with("wildcard:cli:c1#stdout@"), "{}", ids[0]);

    // An entry for another case says nothing about this one: it reads its wildcards everywhere.
    put(
        &root,
        entries,
        r#"{"schema":"rust-anything-cases/1","cases":{"other":{"digest":"0","wild":[]}}}"#,
    );
    assert_eq!(wildcard_ids(&standing(&root).unwrap()).len(), 1);
}

#[test]
fn cases_that_replay_reads_from_spec_cases_stop_the_standing() {
    // `replay` reads `spec/cases` when that folder has a configuration and `rust/app-cases` does
    // not exist. The registry reads only `rust/app-cases`: it does not answer "no wildcard" for a
    // repository whose cases it did not read.
    let root = wildcard_repo("wildcard-spec-cases");
    assert_eq!(wildcard_ids(&standing(&root).unwrap()).len(), 1);
    std::fs::create_dir_all(root.join("spec")).unwrap();
    std::fs::rename(root.join("rust/app-cases"), root.join("spec/cases")).unwrap();
    put(&root, "spec/cases/rust-anything.json", "{}");
    let err = format!("{:#}", standing(&root).unwrap_err());
    assert!(err.contains("spec/cases"), "{err}");
}

#[test]
fn a_changed_expected_file_blocks_again_and_the_old_id_is_a_note() {
    let root = wildcard_repo("wildcard-changed");
    let old = wildcard_ids(&standing(&root).unwrap());
    waive(&root, &old, "timing").unwrap();
    assert!(standing(&root).unwrap().blocking.wildcards.is_empty());

    put(
        &root,
        "rust/app-cases/c1.stdout",
        "a\n...\nsomething else\n",
    );
    let s = standing(&root).unwrap();
    let now = wildcard_ids(&s);
    assert_eq!(now.len(), 1, "{s:#?}");
    assert_ne!(now, old);
    assert!(
        s.notes.iter().any(|n| n.contains(&old[0])),
        "{:#?}",
        s.notes
    );

    // A file without the line no longer blocks at all.
    put(&root, "rust/app-cases/c1.stdout", "a\nb\n");
    assert!(standing(&root).unwrap().blocking.wildcards.is_empty());
}

#[test]
fn an_http_body_with_a_dots_line_blocks_too() {
    let root = repo("ts-server", "wildcard-http");
    put(
        &root,
        "rust/app-cases/http/h.toml",
        "[request]\nmethod = \"GET\"\npath = \"/health\"\n\n[response]\nstatus = 200\n",
    );
    put(&root, "rust/app-cases/http/h.body", "ok\n...\n");
    let s = standing(&root).unwrap();
    let ids = wildcard_ids(&s);
    assert_eq!(ids.len(), 1, "{s:#?}");
    assert!(ids[0].starts_with("wildcard:http:h#body@"), "{}", ids[0]);
}

#[cfg(unix)]
#[test]
fn an_expected_file_that_is_a_link_out_of_the_repository_blocks_and_cannot_be_waived() {
    let root = repo("ts-cli", "wildcard-link");
    let outside = scratch("wildcard-link-outside");
    put(&outside, "secret.txt", "...\n");
    cli_case(&root, "c1", &["build"]);
    std::os::unix::fs::symlink(
        outside.join("secret.txt"),
        root.join("rust/app-cases/c1.stdout"),
    )
    .unwrap();
    let s = standing(&root).unwrap();
    let id = "wildcard:unread:rust/app-cases/c1.stdout";
    let item = s
        .blocking
        .wildcards
        .iter()
        .find(|w| w.id == id)
        .unwrap_or_else(|| panic!("{s:#?}"));
    assert!(item.unread.is_some());

    let err = format!("{:#}", waive(&root, &[id.to_string()], "x").unwrap_err());
    assert!(err.contains(id), "{err}");
    nothing_written(&root);

    // Written by hand, with a real ADR that names it, the waiver still does not waive it.
    put(
        &root,
        ADR_FILE,
        &format!("# Decisions\n\n## ADR-001: by hand\nStatus: accepted\nDecision: `{id}`\n"),
    );
    put(
        &root,
        DECISIONS_FILE,
        &format!(
            "[[waive]]\nadr = \"ADR-001\"\ndate = \"2026-01-02\"\nreason = \"because\"\nitems = [\"{id}\"]\n"
        ),
    );
    let s = standing(&root).unwrap();
    assert!(s.blocking.wildcards.iter().any(|w| w.id == id), "{s:#?}");
    assert_eq!(
        std::fs::read_to_string(outside.join("secret.txt")).unwrap(),
        "...\n"
    );
}

// ---------------------------------------------------------------------------------------------
// The decisions file.

#[test]
fn a_faulty_decisions_file_lists_every_fault_and_applies_nothing() {
    let root = repo("ts-cli", "faults");
    put(&root, ADR_FILE, "# Decisions\n\n## ADR-001: one\n");
    put(
        &root,
        DECISIONS_FILE,
        concat!(
            "[[waive]]\nadr = \"ADR-012\"\ndate = \"2026-01-02\"\nreason = \"fine\"\nitems = [\"command:src/cli.ts#build\"]\n\n",
            "[[waive]]\nadr = \"ADR-001\"\ndate = \"yesterday\"\nreason = \"\"\nitems = []\nextra = 1\n\n",
            "[[attest]]\nadr = \"ADR-001\"\ndate = \"2026-01-02\"\nfamily = \"flag\"\nreason = \"fine\"\nstate = \"enumerated\"\nobligations = 3\nunlisted = 0\nfingerprint = \"XYZ\"\n",
        ),
    );
    let err = format!("{:#}", standing(&root).unwrap_err());
    assert!(
        err.starts_with("invalid rust/obligations-decisions.toml:\n"),
        "{err}"
    );
    for fault in [
        "ADR-012 is not in rust/DECISIONS.md: a waiver only holds with its decision record",
        "`date` `yesterday` is not a date written YYYY-MM-DD",
        "`items` is empty",
        "unknown key `extra`",
        "`fingerprint` `XYZ` is not 16 lowercase hexadecimal digits",
    ] {
        assert!(err.contains(fault), "`{fault}` missing from:\n{err}");
    }
    // Nothing of the file is applied: the build command still blocks, in the same answer.
    let err = format!(
        "{:#}",
        waive(&root, &["command:src/cli.ts#serve".to_string()], "x").unwrap_err()
    );
    assert!(
        err.starts_with("invalid rust/obligations-decisions.toml:"),
        "{err}"
    );
}

#[test]
fn a_decisions_file_that_is_not_toml_is_invalid() {
    let root = repo("ts-cli", "not-toml");
    put(&root, DECISIONS_FILE, "this is [not toml\n");
    let err = format!("{:#}", standing(&root).unwrap_err());
    assert!(
        err.starts_with("invalid rust/obligations-decisions.toml:"),
        "{err}"
    );
}

#[test]
fn an_absent_decisions_file_means_no_decision() {
    let root = repo("ts-cli", "absent");
    let s = standing(&root).unwrap();
    assert!(s.waived.is_empty() && s.attested.is_empty());
    assert!(
        !root.join(DECISIONS_FILE).exists(),
        "reading writes nothing"
    );
}

#[cfg(unix)]
#[test]
fn a_decisions_file_or_a_log_that_is_a_link_out_is_refused_and_left_alone() {
    let outside = scratch("link-out-files");
    put(&outside, "other.md", "# not ours\n");
    put(&outside, "other.toml", "# not ours either\n");

    // The journal is a link: the ADR cannot be written, so nothing is written.
    let root = repo("ts-cli", "link-adr");
    std::fs::create_dir_all(root.join("rust")).unwrap();
    std::os::unix::fs::symlink(outside.join("other.md"), root.join(ADR_FILE)).unwrap();
    assert!(waive(&root, &[BUILD.to_string()], "x").is_err());
    assert!(attest(&root, &[Family::Flag], "x").is_err());
    assert!(!root.join(DECISIONS_FILE).exists());
    assert_eq!(get(&outside, "other.md"), "# not ours\n");

    // The decisions file is a link: refused, and the journal is not touched either.
    let root = repo("ts-cli", "link-toml");
    std::fs::create_dir_all(root.join("rust")).unwrap();
    std::os::unix::fs::symlink(outside.join("other.toml"), root.join(DECISIONS_FILE)).unwrap();
    assert!(waive(&root, &[BUILD.to_string()], "x").is_err());
    assert!(!root.join(ADR_FILE).exists());
    assert_eq!(get(&outside, "other.toml"), "# not ours either\n");
    assert!(standing(&root).is_err());

    // A link that points nowhere yet: writing would create the file outside the repository.
    let root = repo("ts-cli", "link-dangling");
    std::fs::create_dir_all(root.join("rust")).unwrap();
    std::os::unix::fs::symlink(outside.join("new.md"), root.join(ADR_FILE)).unwrap();
    std::os::unix::fs::symlink(outside.join("new.toml"), root.join(DECISIONS_FILE)).unwrap();
    assert!(waive(&root, &[BUILD.to_string()], "x").is_err());
    assert!(attest(&root, &[Family::Flag], "x").is_err());
    assert!(!outside.join("new.md").exists() && !outside.join("new.toml").exists());

    // `rust` itself leaves the repository.
    let root = repo("ts-cli", "link-rust");
    let elsewhere = scratch("link-rust-outside");
    std::os::unix::fs::symlink(&elsewhere, root.join("rust")).unwrap();
    assert!(waive(&root, &[BUILD.to_string()], "x").is_err());
    assert_eq!(std::fs::read_dir(&elsewhere).unwrap().count(), 0);
}

#[test]
fn an_id_that_is_in_the_registry_is_exact_even_with_a_star_in_it() {
    let root = repo("ts-server", "star-ids");
    put(
        &root,
        "src/server.ts",
        "import express from \"express\";\nconst app = express();\napp.get(\"/files/*\", a);\napp.get(\"/files/*/meta\", b);\napp.get(\"/files/x\", c);\nfunction a() {}\nfunction b() {}\nfunction c() {}\n",
    );
    let star = "route:src/server.ts#GET /files/*";
    let meta = "route:src/server.ts#GET /files/*/meta";
    let plain = "route:src/server.ts#GET /files/x";
    let s = standing(&root).unwrap();
    for id in [star, meta, plain] {
        assert!(uncovered(&s, id), "{id} must block: {s:#?}");
    }

    // The id that blocks is itself: neither `/files/*/meta` nor `/files/x` is waived.
    let done = waive(&root, &[star.to_string()], "only the star route").unwrap();
    assert_eq!(done.items, [star], "{done:?}");
    assert_eq!(done.pattern, None);
    let s = standing(&root).unwrap();
    assert!(
        waived(&s, star) && !waived(&s, meta) && !waived(&s, plain),
        "{s:#?}"
    );
    assert!(uncovered(&s, meta) && uncovered(&s, plain));

    // Once waived, it is known and stays exact: refused, without waiving anything else.
    let before = get(&root, DECISIONS_FILE);
    let err = format!(
        "{:#}",
        waive(&root, &[star.to_string()], "again").unwrap_err()
    );
    assert!(err.contains("is already waived"), "{err}");
    assert_eq!(get(&root, DECISIONS_FILE), before);
    let s = standing(&root).unwrap();
    assert!(uncovered(&s, meta) && uncovered(&s, plain), "{s:#?}");
}

#[test]
fn an_id_with_a_star_that_has_a_case_is_refused_and_does_not_act_as_a_pattern() {
    let root = repo("ts-server", "star-bound");
    put(
        &root,
        "src/server.ts",
        "import express from \"express\";\nconst app = express();\napp.get(\"/files/*\", a);\napp.get(\"/files/*/meta\", b);\napp.get(\"/files/x\", c);\nfunction a() {}\nfunction b() {}\nfunction c() {}\n",
    );
    let star = "route:src/server.ts#GET /files/*";
    let meta = "route:src/server.ts#GET /files/*/meta";
    let plain = "route:src/server.ts#GET /files/x";
    // The route `/files/*` is covered by a declared binding; the other two block.
    cli_case(&root, "files", &["files"]);
    put(
        &root,
        "rust/obligations-bindings.toml",
        &format!(
            "[[bind]]\nobligation = \"{star}\"\ncases = [\"cli:files\"]\nreason = \"checked by hand\"\n"
        ),
    );
    let s = standing(&root).unwrap();
    assert!(!uncovered(&s, star), "the bound route is covered: {s:#?}");
    assert!(uncovered(&s, meta) && uncovered(&s, plain), "{s:#?}");

    // A known id is not a pattern: refused (it has a case), nothing is written, and the other two
    // routes, which `/files/*` would have caught as a pattern, are still to be waived.
    let err = format!(
        "{:#}",
        waive(&root, &[star.to_string()], "should not match").unwrap_err()
    );
    assert!(err.contains("has a recorded case"), "{err}");
    nothing_written(&root);
    let s = standing(&root).unwrap();
    assert!(
        !waived(&s, meta) && !waived(&s, plain),
        "nothing is waived: {s:#?}"
    );
    assert!(uncovered(&s, meta) && uncovered(&s, plain), "{s:#?}");
}

#[test]
fn a_journal_that_ends_in_an_unclosed_code_block_is_refused_and_left_alone() {
    let root = repo("ts-cli", "unclosed");
    let journal =
        "# Decisions\n\n## ADR-001: real\nStatus: accepted\n\n```md\n## ADR-002: example\n";
    put(&root, ADR_FILE, journal);
    // The new ADR would be written inside the block, where its own reading would not see it.
    let err = format!(
        "{:#}",
        waive(&root, &[BUILD.to_string()], "by hand").unwrap_err()
    );
    assert!(err.contains("not closed"), "{err}");
    assert!(err.contains("nothing was written"), "{err}");
    assert_eq!(get(&root, ADR_FILE), journal);
    assert!(!root.join(DECISIONS_FILE).exists());
    let err = format!(
        "{:#}",
        attest(&root, &[Family::Command], "by hand").unwrap_err()
    );
    assert!(err.contains("not closed"), "{err}");
    assert_eq!(get(&root, ADR_FILE), journal);
    assert!(!root.join(DECISIONS_FILE).exists());

    // With the block closed, the same request is written.
    put(&root, ADR_FILE, &format!("{journal}```\n"));
    let done = waive(&root, &[BUILD.to_string()], "by hand").unwrap();
    assert_eq!(done.adr, "ADR-002");
}

/// A waiver written by hand for `id`, under ADR-001.
fn hand_waive(id: &str) -> String {
    format!(
        "[[waive]]\nadr = \"ADR-001\"\ndate = \"2026-01-02\"\nreason = \"because\"\nitems = [\"{id}\"]\n"
    )
}

#[test]
fn an_adr_titled_twice_or_not_naming_the_decision_or_only_in_a_code_block_does_not_hold() {
    // Titled twice: ambiguous for any decision that cites it.
    let root = repo("ts-cli", "adr-twice");
    put(
        &root,
        ADR_FILE,
        &format!("# Decisions\n\n## ADR-001: a\n`{BUILD}`\n\n## ADR-001: b\n`{BUILD}`\n"),
    );
    put(&root, DECISIONS_FILE, &hand_waive(BUILD));
    let err = format!("{:#}", standing(&root).unwrap_err());
    assert!(
        err.contains("ADR-001 is titled 2 times in rust/DECISIONS.md (lines 3, 6)"),
        "{err}"
    );

    // Titled once but without naming what it decides.
    let root = repo("ts-cli", "adr-silent");
    put(
        &root,
        ADR_FILE,
        "# Decisions\n\n## ADR-001: unrelated\nnotes\n",
    );
    put(&root, DECISIONS_FILE, &hand_waive(BUILD));
    let err = format!("{:#}", standing(&root).unwrap_err());
    assert!(
        err.contains(&format!("ADR-001 does not mention `{BUILD}`")),
        "{err}"
    );

    // A heading inside a code block is not a heading.
    let root = repo("ts-cli", "adr-fenced");
    put(
        &root,
        ADR_FILE,
        &format!("# Decisions\n\n```\n## ADR-001: example\n`{BUILD}`\n```\n"),
    );
    put(&root, DECISIONS_FILE, &hand_waive(BUILD));
    let err = format!("{:#}", standing(&root).unwrap_err());
    assert!(err.contains("ADR-001 is not in rust/DECISIONS.md"), "{err}");
}

#[test]
fn an_adr_written_by_waive_names_the_first_id_even_past_the_cited_ten() {
    let root = repo("ts-cli", "adr-first");
    let all: Vec<String> = standing(&root)
        .unwrap()
        .blocking
        .uncovered
        .iter()
        .map(|u| u.id.clone())
        .collect();
    assert!(all.len() > 10);
    let done = waive(&root, &all, "the whole demo").unwrap();
    // The next read checks again that the section names the first id.
    standing(&root).unwrap();
    let first = &done.items[0];
    let adr = get(&root, ADR_FILE);
    assert!(adr.contains(&format!("`{first}`")), "{adr}");
}

#[cfg(unix)]
#[test]
fn a_link_to_a_file_inside_the_repository_is_replaced_not_followed() {
    let root = repo("ts-cli", "link-inside");
    std::fs::create_dir_all(root.join("rust")).unwrap();
    put(&root, "rust/real.md", "# Decisions\n\n## ADR-001: old\n");
    put(&root, "rust/real.toml", "");
    std::os::unix::fs::symlink("real.md", root.join(ADR_FILE)).unwrap();
    std::os::unix::fs::symlink("real.toml", root.join(DECISIONS_FILE)).unwrap();

    waive(&root, &[BUILD.to_string()], "because").unwrap();

    for rel in [ADR_FILE, DECISIONS_FILE] {
        let meta = std::fs::symlink_metadata(root.join(rel)).unwrap();
        assert!(
            meta.is_file() && !meta.file_type().is_symlink(),
            "{rel} is now an ordinary file"
        );
    }
    assert_eq!(
        get(&root, "rust/real.md"),
        "# Decisions\n\n## ADR-001: old\n"
    );
    assert_eq!(get(&root, "rust/real.toml"), "");
    assert!(get(&root, ADR_FILE).contains("## ADR-002: Waive 1 obligation"));
    assert!(get(&root, DECISIONS_FILE).contains("adr = \"ADR-002\""));
}

// ---------------------------------------------------------------------------------------------
// The command line.

#[test]
fn check_fails_while_something_blocks_and_passes_once_it_is_decided() {
    let root = repo("ts-cli", "cli-check");
    let repo_arg = root.to_str().unwrap();

    let first = run(&["obligations", repo_arg, "--check"]);
    assert_eq!(first.status.code(), Some(1), "{}", out(&first));
    let text = out(&first);
    assert!(text.contains(BUILD), "{text}");
    assert!(text.contains("rust-anything obligations waive"), "{text}");
    assert!(text.contains("rust-anything obligations attest"), "{text}");

    // Waive and attest through the command line.
    let ids: Vec<String> = standing(&root)
        .unwrap()
        .blocking
        .uncovered
        .iter()
        .map(|u| u.id.clone())
        .collect();
    let mut args = vec!["obligations", "waive"];
    args.extend(ids.iter().map(String::as_str));
    args.extend(["--reason", "demo has no cases", "--repo", repo_arg]);
    let done = run(&args);
    assert!(done.status.success(), "{}", out(&done));
    assert!(out(&done).contains("under ADR-001"), "{}", out(&done));

    let still = run(&["obligations", repo_arg, "--check"]);
    assert_eq!(
        still.status.code(),
        Some(1),
        "families still block: {}",
        out(&still)
    );

    let families: Vec<&str> = standing(&root)
        .unwrap()
        .blocking
        .families
        .iter()
        .map(|f| f.family.label())
        .collect();
    let mut args = vec!["obligations", "attest"];
    args.extend(families.iter().copied());
    args.extend(["--reason", "read by hand", "--repo", repo_arg]);
    let done = run(&args);
    assert!(done.status.success(), "{}", out(&done));
    assert!(out(&done).contains("under ADR-002"), "{}", out(&done));

    let last = run(&["obligations", repo_arg, "--check"]);
    assert_eq!(last.status.code(), Some(0), "{}", out(&last));
}

#[test]
fn check_json_has_a_schema_and_the_blocking_items() {
    let root = repo("ts-cli", "cli-json");
    let o = run(&["obligations", root.to_str().unwrap(), "--check", "--json"]);
    assert_eq!(o.status.code(), Some(1));
    let v: Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(v["schema"], "rust-anything/standing@1");
    assert!(
        v["blocking"]["uncovered"]
            .as_array()
            .unwrap()
            .iter()
            .any(|u| u["id"] == BUILD),
        "{v}"
    );
    assert!(v["blocking"]["families"].as_array().is_some());
    assert!(v["blocking"]["wildcards"].as_array().is_some());
}

#[test]
fn check_is_refused_next_to_the_options_it_does_not_take() {
    let root = repo("ts-cli", "cli-conflict");
    for extra in ["--write", "--evidence"] {
        let args = ["obligations", root.to_str().unwrap(), "--check", extra];
        let o = run(&args);
        assert_eq!(o.status.code(), Some(2), "{args:?}: {}", out(&o));
        assert!(out(&o).contains("cannot be used with"), "{}", out(&o));
    }
    // `--lang` that rust/obligations-source.toml does not give points there: `app lift` reads it.
    let o = run(&[
        "obligations",
        root.to_str().unwrap(),
        "--check",
        "--lang",
        "ts",
    ]);
    assert!(!o.status.success(), "{}", out(&o));
    assert!(
        out(&o).contains("rust/obligations-source.toml") && out(&o).contains("lang = \"ts\""),
        "{}",
        out(&o)
    );
}

#[test]
fn the_cli_refuses_what_the_library_refuses() {
    let root = repo("ts-cli", "cli-refuse");
    let repo_arg = root.to_str().unwrap();
    cli_case(&root, "build", &["build"]);
    let o = run(&[
        "obligations",
        "waive",
        BUILD,
        "--reason",
        "x",
        "--repo",
        repo_arg,
    ]);
    assert!(!o.status.success());
    assert!(out(&o).contains("has a recorded case"), "{}", out(&o));
    let o = run(&[
        "obligations",
        "attest",
        "flag",
        "--reason",
        "",
        "--repo",
        repo_arg,
    ]);
    assert!(!o.status.success());
    nothing_written(&root);
}

// ---------------------------------------------------------------------------------------------
// What `app lift` says (the lift itself is run end to end in `tests/app.rs`, `tests/http.rs`
// and `tests/library.rs`, which decide through the public API before succeeding).

#[test]
fn the_lift_lines_say_which_command_unblocks_and_are_one_per_group() {
    use rust_anything::obligations::standing::lift_blockers;
    let root = repo("ts-cli", "lift-lines");
    cli_case(&root, "c1", &["build"]);
    put(&root, "rust/app-cases/c1.stdout", "a\n...\nb\n");
    let s = standing(&root).unwrap();
    assert!(!s.blocking.uncovered.is_empty());
    assert!(!s.blocking.families.is_empty());
    assert_eq!(s.blocking.wildcards.len(), 1);

    let lines = lift_blockers(&s, "my-repo");
    assert_eq!(lines.len(), 3, "{lines:#?}");
    assert!(
        lines[0].contains("no recorded case exercises"),
        "{}",
        lines[0]
    );
    assert!(
        lines[0].contains("rust-anything obligations waive <id>... --reason"),
        "{}",
        lines[0]
    );
    assert!(
        lines[1].contains("rust-anything obligations attest"),
        "{}",
        lines[1]
    );
    assert!(lines[2].contains("`...` line"), "{}", lines[2]);
    for line in &lines {
        assert!(
            line.ends_with("`rust-anything obligations my-repo --check` lists them all"),
            "{line}"
        );
        assert!(
            line.contains("--repo my-repo") || line.contains("obligations attest"),
            "{line}"
        );
    }
    // At most ten ids are cited, then "and N more" counts the rest.
    let total = s.blocking.uncovered.len();
    assert!(total > 10, "the fixture must have more than ten: {total}");
    let head = lines[0]
        .split("): record a case")
        .next()
        .expect("split gives one part at least");
    let list = head.rsplit_once(" (").expect("a parenthesised list").1;
    let (ids, more) = match list.rsplit_once(" and ") {
        Some((ids, tail)) if tail.ends_with(" more") => (
            ids,
            tail.trim_end_matches(" more")
                .parse::<usize>()
                .expect("a number before `more`"),
        ),
        _ => (list, 0),
    };
    assert_eq!(ids.split(", ").count(), 10, "{}", lines[0]);
    assert_eq!(more, total - 10, "{}", lines[0]);
    for id in ids.split(", ") {
        assert!(
            s.blocking.uncovered.iter().any(|u| u.id == id),
            "`{id}` is not an uncovered id: {}",
            lines[0]
        );
    }

    // Once decided, there is nothing left to say.
    decide(&root);
    assert!(lift_blockers(&standing(&root).unwrap(), "my-repo").is_empty());
}

#[test]
fn a_stale_attestation_is_named_in_the_lift_line() {
    use rust_anything::obligations::standing::lift_blockers;
    let root = repo("ts-cli", "lift-stale");
    decide(&root);
    let path = root.join("src/cli.ts");
    let text = std::fs::read_to_string(&path).unwrap().replace(
        "build.option(\"--out <dir>\");",
        "build.option(\"--out <dir>\");\nbuild.option(\"--extra\");",
    );
    std::fs::write(&path, text).unwrap();
    let s = standing(&root).unwrap();
    let lines = lift_blockers(&s, ".");
    assert!(
        lines
            .iter()
            .any(|l| l.contains("with an attestation that no longer matches")),
        "{lines:#?}"
    );
}

#[test]
fn a_route_whose_path_holds_a_line_break_cannot_forge_an_adr_title() {
    let root = repo("ts-server", "forged-title");
    let path = root.join("src/server.ts");
    let text = get(&root, "src/server.ts").replace(
        "app.get(\"/health\", (_req, res) => res.send(\"ok\"));",
        "app.get(\"/health\", (_req, res) => res.send(\"ok\"));\napp.get(\"/x\\n## ADR-900: forged\\n\", status);",
    );
    std::fs::write(&path, text).unwrap();
    let err = format!(
        "{:#}",
        waive(&root, &["route:*".to_string()], "test").unwrap_err()
    );
    assert!(
        err.contains("more of rust/DECISIONS.md than its own section"),
        "{err}"
    );
    assert!(!root.join(ADR_FILE).exists());
    assert!(!root.join(DECISIONS_FILE).exists());
}

#[test]
fn a_reason_with_a_control_character_is_refused() {
    let root = repo("ts-server", "control-reason");
    let err = format!(
        "{:#}",
        waive(&root, &["env:PORT".to_string()], "red \u{1b}[31m text").unwrap_err()
    );
    assert!(err.contains("control character"), "{err}");
    assert!(!root.join(ADR_FILE).exists());
}

#[test]
fn waives_run_at_the_same_time_each_keep_their_decision() {
    let root = repo("ts-server", "parallel-waives");
    let ids = [
        "env:PORT",
        "env:API_PREFIX",
        "env:STATUS_TEXT",
        "route:src/server.ts#GET /health",
        "route:src/server.ts#POST /users",
        "route:src/server.ts#GET /users/:id",
    ];
    std::thread::scope(|s| {
        for id in ids {
            let root = &root;
            s.spawn(move || waive(root, &[id.to_string()], "in parallel").unwrap());
        }
    });
    let journal = get(&root, ADR_FILE);
    assert_eq!(journal.matches("\n## ADR-").count(), ids.len(), "{journal}");
    let s = standing(&root).unwrap();
    for id in ids {
        assert!(s.waived.iter().any(|w| w.id == id), "{id}: {s:#?}");
    }
}

#[cfg(unix)]
#[test]
fn write_does_not_follow_a_ledger_link_out_of_the_repository() {
    let root = repo("ts-server", "ledger-link");
    let outside = scratch("ledger-link-outside").join("victim.txt");
    std::fs::write(&outside, "keep").unwrap();
    std::fs::create_dir_all(root.join("rust")).unwrap();
    std::os::unix::fs::symlink(&outside, root.join("rust/OBLIGATIONS.json")).unwrap();
    let ledger = rust_anything::obligations::ledger(&root, None).unwrap();
    assert!(rust_anything::obligations::write(&root, &ledger).is_err());
    assert_eq!(std::fs::read_to_string(&outside).unwrap(), "keep");
}
