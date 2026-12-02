//! The obligation ledger: what the original offers, listed from its source.

use std::path::{Path, PathBuf};
use std::process::Command;

use rust_anything::lang::Lang;
use rust_anything::obligations::{self, Completeness, Family, Ledger, Obligation};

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
        "rust-anything-obligations-it-{}-{tag}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn of(ledger: &Ledger, id: &str) -> Obligation {
    ledger
        .obligations
        .iter()
        .find(|o| o.id == id)
        .unwrap_or_else(|| panic!("no obligation {id} in {:#?}", ids(ledger)))
        .clone()
}

fn ids(ledger: &Ledger) -> Vec<&str> {
    ledger.obligations.iter().map(|o| o.id.as_str()).collect()
}

fn family(ledger: &Ledger, family: Family) -> (Completeness, usize, Option<String>) {
    let f = ledger.families.iter().find(|f| f.family == family).unwrap();
    (f.completeness, f.count, f.reason.clone())
}

#[test]
fn exports_are_listed_with_stable_ids_sites_and_units() {
    let ledger = obligations::ledger(&fixture("mini"), None).unwrap();
    assert_eq!(ledger.schema, obligations::SCHEMA);
    assert_eq!(ledger.language, Lang::Ts);
    assert_eq!(ledger.shape, "library");

    let words = of(&ledger, "export:packages/a/src/util.ts#words");
    assert_eq!(words.family, Family::Export);
    assert_eq!(words.name, "words");
    assert_eq!(words.site, "packages/a/src/util.ts:8");
    assert_eq!(words.unit.as_deref(), Some("packages/a/src/util.ts"));
    let load = of(&ledger, "export:packages/a/src/parse/index.ts#load");
    assert_eq!(load.unit.as_deref(), Some("packages/a/src/parse/"));

    // Neither the test files nor the Vue component are part of the original's surface.
    assert!(
        ids(&ledger)
            .iter()
            .all(|id| !id.contains("App.vue") && !id.contains("/test/"))
    );
    // The Vue component is not read, so the app may offer more than the 8 exports listed.
    let (completeness, count, reason) = family(&ledger, Family::Export);
    assert_eq!((completeness, count), (Completeness::Partial, 8));
    assert!(reason.unwrap().contains("App.vue"));
    // Family order and the sort of obligations are fixed.
    let order: Vec<Family> = ledger.families.iter().map(|f| f.family).collect();
    assert_eq!(order, Family::ALL);
    let mut sorted = ledger.obligations.clone();
    sorted.sort_by(|a, b| a.family.cmp(&b.family).then_with(|| a.id.cmp(&b.id)));
    assert_eq!(sorted, ledger.obligations);
}

#[test]
fn class_methods_are_exports_and_a_class_without_methods_is_one_itself() {
    let ledger = obligations::ledger(&fixture("classes"), None).unwrap();
    let add = of(&ledger, "export:src/stats.ts#TextStats.add");
    assert_eq!(add.site, "src/stats.ts:14");
    assert_eq!(add.name, "TextStats.add");
    assert_eq!(
        of(&ledger, "export:src/stats.ts#Blocked").site,
        "src/stats.ts:78"
    );
    assert!(!ids(&ledger).contains(&"export:src/stats.ts#TextStats"));
}

#[test]
fn every_raise_site_of_an_export_is_an_error_path() {
    let ledger = obligations::ledger(&fixture("obligations-errors"), None).unwrap();
    let errors: Vec<(String, String)> = ledger
        .obligations
        .iter()
        .filter(|o| o.family == Family::ErrorPath)
        .map(|o| (o.id.clone(), o.site.clone()))
        .collect();
    let want = [
        (
            "error:src/parse.ts#Counter.step:throw new Error('negative step')",
            "src/parse.ts:26",
        ),
        (
            "error:src/parse.ts#check:throw new Error('bad')",
            "src/parse.ts:18",
        ),
        (
            "error:src/parse.ts#check:throw new Error('bad')~2",
            "src/parse.ts:20",
        ),
        (
            "error:src/parse.ts#parse:throw new Error('empty input')",
            "src/parse.ts:3",
        ),
        (
            "error:src/parse.ts#parse:throw new RangeError('not a number')",
            "src/parse.ts:7",
        ),
    ];
    let want: Vec<(String, String)> = want
        .iter()
        .map(|(i, s)| (i.to_string(), s.to_string()))
        .collect();
    assert_eq!(errors, want);
    // The export that never throws has no error path; the family is never `complete`.
    assert!(!errors.iter().any(|(id, _)| id.contains("#double")));
    let (completeness, count, _) = family(&ledger, Family::ErrorPath);
    assert_eq!((completeness, count), (Completeness::Partial, 5));
    let first = of(
        &ledger,
        "error:src/parse.ts#parse:throw new Error('empty input')",
    );
    assert_eq!(first.name, "parse");
    assert_eq!(
        first.detail.as_deref(),
        Some("throw new Error('empty input')")
    );
}

#[test]
fn python_error_paths_are_listed_with_the_class_method_name() {
    let ledger = obligations::ledger(&fixture("python"), None).unwrap();
    assert_eq!(ledger.language, Lang::Python);
    let chunk = of(
        &ledger,
        "error:src/textkit/words.py#chunk:raise ValueError(\"size must be positive\")",
    );
    assert_eq!(chunk.site, "src/textkit/words.py:34");
    assert_eq!(chunk.unit.as_deref(), Some("src/textkit/"));
    let push = of(
        &ledger,
        "error:src/textkit/stack.py#Stack.push:raise OverflowError(\"stack is full\")",
    );
    assert_eq!(push.site, "src/textkit/stack.py:15");
    // Every `raise` of every file counts, the module-level one and the helper's included.
    assert_eq!(family(&ledger, Family::ErrorPath).1, 3);
}

#[test]
fn a_language_without_detectors_is_unknown_not_empty() {
    for (name, lang) in [("go", Lang::Go), ("c", Lang::C)] {
        let ledger = obligations::ledger(&fixture(name), None).unwrap();
        assert_eq!(ledger.language, lang);
        for f in [Family::Command, Family::Flag, Family::Route, Family::Env] {
            let (completeness, count, reason) = family(&ledger, f);
            assert_eq!(completeness, Completeness::Unknown, "{name} {f:?}");
            assert_eq!(count, 0);
            assert!(reason.unwrap().contains(lang.name()), "{name} {f:?}");
        }
        // Only functions are listed for these languages: never `complete`, and the reason says why.
        let (completeness, _, reason) = family(&ledger, Family::Export);
        assert_eq!(completeness, Completeness::Partial, "{name}");
        assert!(reason.unwrap().contains(lang.name()), "{name}");
    }
    let c = obligations::ledger(&fixture("c"), None).unwrap();
    assert_eq!(family(&c, Family::ErrorPath).0, Completeness::Unknown);
    let go = obligations::ledger(&fixture("go"), None).unwrap();
    assert_eq!(family(&go, Family::ErrorPath).0, Completeness::Partial);
    assert!(go.obligations.iter().any(|o| o.family == Family::ErrorPath));
}

#[test]
fn exports_the_helpers_cannot_list_are_reported_not_dropped() {
    let dir = scratch("gaps");
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("package.json"),
        r#"{"name":"gaps","version":"1.0.0"}"#,
    )
    .unwrap();
    std::fs::write(
        dir.join("src/api.ts"),
        "export function listed() {}\nexport const VERSION = 3\nexport * from 'other-package'\nexport default function main() {}\n",
    )
    .unwrap();
    let ledger = obligations::ledger(&dir, None).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();

    let (completeness, count, reason) = family(&ledger, Family::Export);
    // The value and the default export are named; only the star re-export cannot be.
    assert_eq!((completeness, count), (Completeness::Partial, 3));
    assert!(reason.unwrap().contains("1 site "));
    assert!(ledger.unresolved.iter().all(|u| u.site == "src/api.ts:3"));
    let exports: Vec<&str> = ledger
        .unresolved
        .iter()
        .filter(|u| u.family == Family::Export)
        .map(|u| u.reason.as_str())
        .collect();
    assert_eq!(exports.len(), 1, "{exports:?}");
    // `other-package` is not a package the detector can class: besides the names it re-exports,
    // it may declare commands, flags or routes, or read the environment.
    let others: Vec<(Family, &str)> = ledger
        .unresolved
        .iter()
        .filter(|u| u.family != Family::Export)
        .map(|u| (u.family, u.reason.as_str()))
        .collect();
    let unknown = "package other-package is not one rust-anything knows: it may declare commands, flags or routes, or read the environment";
    assert_eq!(
        others,
        [
            (Family::Command, unknown),
            (Family::Flag, unknown),
            (Family::Route, unknown),
            (Family::Env, unknown),
        ]
    );
    // Error paths are read from every file's tree, whatever the exports lose.
    assert_eq!(family(&ledger, Family::ErrorPath).0, Completeness::Partial);
}

#[test]
fn a_file_with_syntax_errors_makes_the_exports_partial() {
    let ledger = obligations::ledger(&fixture("broken-source"), None).unwrap();
    let broken: Vec<&str> = ledger
        .unresolved
        .iter()
        .filter(|u| u.site.starts_with("src/broken.ts"))
        .map(|u| u.reason.as_str())
        .collect();
    // A file that does not parse may hide any kind of surface: every family is lowered.
    assert_eq!(broken.len(), Family::ALL.len(), "{:#?}", ledger.unresolved);
    assert!(broken.iter().all(|r| r.contains("syntax error")));
    for f in Family::ALL {
        assert!(family(&ledger, f).0.is_open(), "{f:?}");
    }
}

#[test]
fn write_stores_the_same_bytes_every_time_and_no_absolute_path() {
    let repo = scratch("write");
    copy_dir(&fixture("obligations-errors"), &repo);
    let ledger = obligations::ledger(&repo, None).unwrap();
    let path = obligations::write(&repo, &ledger).unwrap();
    assert!(
        path.ends_with(obligations::LEDGER_FILE),
        "{}",
        path.display()
    );
    let first = std::fs::read_to_string(&path).unwrap();

    // A second run, with the first one's file in the tree, gives the same bytes.
    let again = obligations::ledger(&repo, None).unwrap();
    obligations::write(&repo, &again).unwrap();
    let second = std::fs::read_to_string(&path).unwrap();
    assert_eq!(first, second);
    assert!(first.ends_with("}\n"));

    let shown = repo.to_string_lossy().replace('\\', "/");
    let canonical = repo
        .canonicalize()
        .unwrap()
        .to_string_lossy()
        .replace('\\', "/");
    assert!(
        !first.contains(&shown) && !first.contains(&canonical),
        "{first}"
    );
    assert!(!first.contains('\\') && !first.contains(".."), "{first}");
    let read: Ledger = serde_json::from_str(&first).unwrap();
    assert_eq!(read, ledger);
    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn the_command_prints_text_and_json() {
    let repo = fixture("mini");
    let text = Command::new(CLI)
        .arg("obligations")
        .arg(&repo)
        .output()
        .unwrap();
    assert!(text.status.success());
    let text = String::from_utf8(text.stdout).unwrap();
    assert!(text.contains("export      partial"), "{text}");
    assert!(text.contains("command     unknown"), "{text}");
    assert!(text.contains("detectors: oxc-exports"), "{text}");
    assert!(
        text.contains("8 obligations; 6 families are not fully enumerated"),
        "{text}"
    );

    let json = Command::new(CLI)
        .args(["obligations", "--json"])
        .arg(&repo)
        .output()
        .unwrap();
    assert!(json.status.success());
    let ledger: Ledger = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(ledger, obligations::ledger(&repo, None).unwrap());
    let raw: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(raw["schema"], "rust-anything/obligations@1");
    assert_eq!(raw["families"][5]["family"], "error-path");
    assert_eq!(raw["families"][1]["completeness"], "unknown");
    assert_eq!(raw["families"][0]["detectors"][0], "oxc-exports");
}

#[test]
fn the_command_writes_the_file_and_refuses_write_with_json() {
    let repo = scratch("cli-write");
    copy_dir(&fixture("python"), &repo);
    let out = Command::new(CLI)
        .args(["obligations", "--write", "--lang", "python"])
        .arg(&repo)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8(out.stdout).unwrap().starts_with("Wrote "));
    let written: Ledger =
        serde_json::from_str(&std::fs::read_to_string(repo.join("rust/OBLIGATIONS.json")).unwrap())
            .unwrap();
    assert_eq!(written.language, Lang::Python);

    let both = Command::new(CLI)
        .args(["obligations", "--write", "--json"])
        .arg(&repo)
        .output()
        .unwrap();
    assert!(!both.status.success());
    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn a_missing_folder_is_an_error() {
    let out = Command::new(CLI)
        .args(["obligations", "no/such/folder"])
        .output()
        .unwrap();
    assert!(!out.status.success());
}
