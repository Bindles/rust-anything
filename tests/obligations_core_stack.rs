//! The registry does not crash on very deeply nested files, and its reasons tell the truth:
//! `analyze`, called first, ran on the main thread and overflowed its stack.

use std::path::PathBuf;
use std::process::Command;

use rust_anything::obligations::{self, Family, Ledger};

/// A throwaway repository that holds `files`, removed at the end of the test.
struct Repo(PathBuf);

impl Repo {
    fn new(tag: &str, files: &[(&str, &str)]) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "rust-anything-core-stack-{}-{tag}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        for (path, text) in files {
            let full = dir.join(path);
            std::fs::create_dir_all(full.parent().unwrap()).unwrap();
            std::fs::write(full, text).unwrap();
        }
        Self(dir)
    }

    fn ledger(&self) -> Ledger {
        obligations::ledger(&self.0, None).unwrap()
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const PACKAGE: &str = r#"{"name":"t","version":"1.0.0","main":"src/index.js"}"#;
const PYPROJECT: &str = "[project]\nname = \"t\"\nversion = \"1.0.0\"\n";

/// Runs `rust-anything obligations --json` on `repo`: a stack overflow would kill the process
/// there, which a library call would not let us observe.
fn run(repo: &Repo) -> (bool, String, Vec<String>) {
    let out = Command::new(env!("CARGO_BIN_EXE_rust-anything"))
        .args(["obligations", "--json"])
        .arg(&repo.0)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let written = repo.0.join("rust/OBLIGATIONS.json").exists();
    (
        out.status.success() && !written,
        String::from_utf8_lossy(&out.stderr).to_string(),
        vec![stdout],
    )
}

fn deep_js(tag: &str, expression: &str) -> Repo {
    Repo::new(
        tag,
        &[
            ("package.json", PACKAGE),
            (
                "src/index.js",
                &format!("export const a = {expression};\nexport const K = process.env.K;\n"),
            ),
        ],
    )
}

fn assert_survives(repo: &Repo, what: &str) {
    let (ok, stderr, stdout) = run(repo);
    assert!(ok, "{what}: {stderr}");
    let ledger: Ledger = serde_json::from_str(&stdout[0]).unwrap();
    // The file is read in full or becomes a site: never a registry that passes over it in silence.
    let read = ledger
        .obligations
        .iter()
        .any(|o| o.id == "export:src/index.js#a");
    let site = ledger
        .unresolved
        .iter()
        .any(|u| u.family == Family::Export && u.site.starts_with("src/index.js"));
    assert!(read || site, "{what}: {ledger:#?}");
}

#[test]
fn nested_calls_do_not_crash_the_command() {
    assert_survives(
        &deep_js(
            "calls",
            &format!("{}{}", "f(".repeat(2000), ")".repeat(2000)),
        ),
        "f( x 2000",
    );
}

#[test]
fn nested_arrow_functions_do_not_crash_the_command() {
    assert_survives(
        &deep_js(
            "arrows",
            &format!("{}1{}", "(()=>".repeat(2000), ")".repeat(2000)),
        ),
        "(()=> x 2000",
    );
}

#[test]
fn nested_brackets_do_not_crash_the_command() {
    assert_survives(
        &deep_js(
            "brackets",
            &format!("{}{}", "[".repeat(5000), "]".repeat(5000)),
        ),
        "[ x 5000",
    );
}

#[test]
fn long_prefix_attribute_and_sum_chains_do_not_crash_the_command() {
    assert_survives(
        &deep_js("not", &format!("{}x", "!".repeat(20_000))),
        "! x 20000",
    );
    assert_survives(
        &deep_js("dots", &format!("x{}", ".b".repeat(20_000))),
        ".b x 20000",
    );
    assert_survives(
        &deep_js("sums", &format!("1{}", "+1".repeat(20_000))),
        "+1 x 20000",
    );
}

#[test]
fn deep_python_does_not_crash_the_command() {
    for (tag, source) in [
        (
            "par",
            format!("a = {}1{}\n", "(".repeat(5000), ")".repeat(5000)),
        ),
        ("chain", format!("a = x{}\n", ".b".repeat(20_000))),
    ] {
        let repo = Repo::new(
            tag,
            &[("pyproject.toml", PYPROJECT), ("app/main.py", &source)],
        );
        let (ok, stderr, _) = run(&repo);
        assert!(ok, "{tag}: {stderr}");
    }
}

#[test]
fn a_python_file_too_deep_to_read_says_so_and_not_that_all_is_built() {
    let source = format!(
        "import os\nK = os.getenv('K')\na = {}1{}\n",
        "(".repeat(600),
        ")".repeat(600)
    );
    let repo = Repo::new(
        "py-reason",
        &[("pyproject.toml", PYPROJECT), ("app/main.py", &source)],
    );
    let ledger = repo.ledger();
    let reasons: Vec<&str> = ledger
        .unresolved
        .iter()
        .filter(|u| u.family == Family::Export)
        .map(|u| u.reason.as_str())
        .collect();
    assert!(
        reasons
            .iter()
            .any(|r| r.contains("nests deeper than 256 levels")),
        "{reasons:?}"
    );
    assert!(
        !reasons.iter().any(|r| r.contains("__all__")),
        "{reasons:?}"
    );
}

#[test]
fn the_error_path_reason_is_the_exact_sentence() {
    let repo = Repo::new(
        "reason",
        &[
            ("package.json", PACKAGE),
            (
                "src/index.js",
                "export function f() { throw new Error('x') }\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    let report = ledger
        .families
        .iter()
        .find(|f| f.family == Family::ErrorPath)
        .unwrap();
    assert_eq!(
        report.reason.as_deref(),
        Some(
            "explicit failure statements of every inventoried file (throw/raise, exit calls, \
             rejected promises); errors raised by called code, error callbacks and HTTP error \
             responses are not followed"
        )
    );
}
