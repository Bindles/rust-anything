//! `rust/obligations-source.toml`: the language and the executables of an original that the
//! repository keeps out of sight (issue #1477, a Python CLI with no extension in an ignored
//! `reference/` folder of a Rust workspace), and the commands and flags no detector can see.

use std::path::{Path, PathBuf};
use std::process::Command;

use rust_anything::obligations::standing::standing;
use rust_anything::obligations::{self, Completeness, Family, Ledger};

const CLI: &str = env!("CARGO_BIN_EXE_rust-anything");

const SCRIPT: &str = "\
#!/usr/bin/env python3
import cmd
import os

def htmlescape(s):
    return s.replace('&', '&amp;')

class Shell(cmd.Cmd):
    def do_status(self, arg):
        if os.environ.get('SRC_DEBUG'):
            print('debug')

    def do_commit(self, arg):
        raise ValueError('nothing to commit')

if __name__ == '__main__':
    Shell().cmdloop()
";

/// A Rust workspace whose original sits in an ignored folder, with no extension.
struct Repo(PathBuf);

impl Repo {
    fn new(tag: &str, source: Option<&str>) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "rust-anything-obligations-source-{}-{tag}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let mut files = vec![
            (
                "Cargo.toml",
                "[package]\nname = \"srrc\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
            ),
            ("src/main.rs", "fn main() {}\n"),
            (".gitignore", "reference/\n"),
            ("reference/src/src", SCRIPT),
        ];
        if let Some(text) = source {
            files.push(("rust/obligations-source.toml", text));
        }
        for (path, text) in files {
            let full = dir.join(path);
            std::fs::create_dir_all(full.parent().unwrap()).unwrap();
            std::fs::write(full, text).unwrap();
        }
        Self(dir)
    }

    fn path(&self) -> &Path {
        &self.0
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

const ENTRY: &str = "lang = \"python\"\nentry = [\"reference/src/src\"]\n";

fn ids(ledger: &Ledger, family: Family) -> Vec<&str> {
    let mut ids: Vec<&str> = ledger
        .obligations
        .iter()
        .filter(|o| o.family == family)
        .map(|o| o.id.as_str())
        .collect();
    ids.sort_unstable();
    ids
}

fn state(ledger: &Ledger, family: Family) -> Completeness {
    ledger
        .families
        .iter()
        .find(|f| f.family == family)
        .unwrap()
        .completeness
}

#[test]
fn an_ignored_extensionless_entry_is_read_as_the_python_cli_it_is() {
    let repo = Repo::new("entry", Some(ENTRY));
    let ledger = repo.ledger();
    assert_eq!(ledger.language, rust_anything::lang::Lang::Python);
    assert_eq!(ledger.shape, "cli");
    assert_eq!(ids(&ledger, Family::Env), ["env:SRC_DEBUG"]);
    assert_eq!(
        ids(&ledger, Family::ErrorPath),
        ["error:reference/src/src#Shell.do_commit:raise ValueError('nothing to commit')"]
    );
    assert!(
        ids(&ledger, Family::Export).is_empty(),
        "an executable's functions are not exports: {:?}",
        ids(&ledger, Family::Export)
    );
}

#[test]
fn an_entry_whose_commands_no_detector_sees_says_so_instead_of_calling_it_a_library() {
    let repo = Repo::new("undetected", Some(ENTRY));
    let ledger = repo.ledger();
    for family in [Family::Command, Family::Flag] {
        assert_eq!(state(&ledger, family), Completeness::Unknown);
        let site = ledger
            .unresolved
            .iter()
            .find(|u| u.family == family)
            .unwrap();
        assert_eq!(site.site, "reference/src/src:1");
        assert!(
            site.reason.contains("was detected in this entry point")
                && site.reason.contains("rust/obligations-source.toml"),
            "{}",
            site.reason
        );
    }
}

#[test]
fn declared_commands_and_flags_become_obligations_and_close_the_site() {
    let repo = Repo::new(
        "declared",
        Some(&format!(
            "{ENTRY}commands = [\"status\", \"commit\"]\nflags = [\"--verbose\", \"commit --message\"]\n"
        )),
    );
    let ledger = repo.ledger();
    assert_eq!(
        ids(&ledger, Family::Command),
        [
            "command:reference/src/src#commit",
            "command:reference/src/src#status"
        ]
    );
    assert_eq!(
        ids(&ledger, Family::Flag),
        [
            "flag:reference/src/src#--verbose",
            "flag:reference/src/src#commit/--message"
        ]
    );
    assert!(
        ledger
            .unresolved
            .iter()
            .all(|u| u.family != Family::Command && u.family != Family::Flag),
        "{:#?}",
        ledger.unresolved
    );
    assert_eq!(state(&ledger, Family::Command), Completeness::Enumerated);
    let family = ledger
        .families
        .iter()
        .find(|f| f.family == Family::Command)
        .unwrap();
    assert!(
        family
            .detectors
            .contains(&"rust/obligations-source.toml".to_string()),
        "{:?}",
        family.detectors
    );
}

#[test]
fn the_check_and_lift_read_the_same_language_as_the_ledger() {
    let repo = Repo::new("standing", Some(ENTRY));
    assert_eq!(
        standing(repo.path()).unwrap().language,
        rust_anything::lang::Lang::Python
    );
}

#[test]
fn check_with_lang_points_to_the_file_lift_reads() {
    let repo = Repo::new("check-lang", None);
    let path = repo.path().to_str().unwrap();
    let refused = Command::new(CLI)
        .args(["obligations", path, "--check", "--lang", "python"])
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&refused.stderr);
    assert!(!refused.status.success());
    assert!(
        stderr.contains("rust/obligations-source.toml") && stderr.contains("lang = \"python\""),
        "{stderr}"
    );

    std::fs::create_dir_all(repo.path().join("rust")).unwrap();
    std::fs::write(repo.path().join("rust/obligations-source.toml"), ENTRY).unwrap();
    let checked = Command::new(CLI)
        .args(["obligations", path, "--check", "--lang", "python", "--json"])
        .output()
        .unwrap();
    let standing: serde_json::Value = serde_json::from_slice(&checked.stdout).unwrap_or_else(|e| {
        panic!("{e}: {}", String::from_utf8_lossy(&checked.stderr));
    });
    assert_eq!(standing["language"], "python");
}

#[test]
fn a_faulty_source_file_is_an_error_not_an_empty_ledger() {
    let repo = Repo::new(
        "faulty",
        Some("lang = \"python\"\nentry = [\"reference/missing\"]\n"),
    );
    let err = obligations::ledger(repo.path(), None)
        .unwrap_err()
        .to_string();
    assert!(
        err.contains("entry `reference/missing` does not exist"),
        "{err}"
    );
}
