//! What the obligation ledger reads: the import closure beyond the inventory, importable `testing`
//! subpackages, directories and files no reader opens, explicit failures, Python module-level
//! forms. (Inputs nested deeper than the readers follow are covered by unit tests of the file
//! readers: `analyze`, which runs first, overflows its own stack on them.)

use std::path::PathBuf;

use rust_anything::obligations::{self, Completeness, Family, Ledger};

/// A throwaway repository holding `files`, removed when the test ends.
struct Repo(PathBuf);

impl Repo {
    fn new(tag: &str, files: &[(&str, &str)]) -> Self {
        let dir =
            std::env::temp_dir().join(format!("rust-anything-reach-{}-{tag}", std::process::id()));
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

fn ids(ledger: &Ledger, family: Family) -> Vec<&str> {
    ledger
        .obligations
        .iter()
        .filter(|o| o.family == family)
        .map(|o| o.id.as_str())
        .collect()
}

fn completeness(ledger: &Ledger, family: Family) -> Completeness {
    ledger
        .families
        .iter()
        .find(|f| f.family == family)
        .unwrap()
        .completeness
}

fn reasons(ledger: &Ledger, family: Family) -> Vec<&str> {
    ledger
        .unresolved
        .iter()
        .filter(|u| u.family == family)
        .map(|u| u.reason.as_str())
        .collect()
}

const PACKAGE: &str = r#"{"name":"t","version":"1.0.0"}"#;

#[test]
fn a_config_file_a_read_file_imports_is_read_whole_and_one_nothing_imports_for_its_surface() {
    let repo = Repo::new(
        "closure-ts",
        &[
            ("package.json", PACKAGE),
            (
                "src/main.ts",
                "import { url } from './database.config'\nexport function connect() { return url }\n",
            ),
            (
                "src/database.config.ts",
                "export const url = process.env.DB_URL\n",
            ),
            (
                "src/unused.config.ts",
                "export const other = process.env.UNUSED_URL\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    assert_eq!(ids(&ledger, Family::Env), ["env:DB_URL", "env:UNUSED_URL"]);
    let exports = ids(&ledger, Family::Export);
    assert!(exports.contains(&"export:src/database.config.ts#url"));
    // Nothing imports `unused.config.ts`: what it exports is not an obligation.
    assert!(
        !exports.iter().any(|id| id.contains("unused.config.ts")),
        "{exports:?}"
    );
}

#[test]
fn a_non_literal_relative_import_stays_a_site() {
    let repo = Repo::new(
        "closure-dynamic",
        &[
            ("package.json", PACKAGE),
            (
                "src/main.ts",
                "export async function load(name: string) { return import(`./plugins/${name}`) }\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    assert!(
        reasons(&ledger, Family::Export)
            .iter()
            .any(|r| r.contains("import")),
        "{:?}",
        ledger.unresolved
    );
    assert!(completeness(&ledger, Family::Export).is_open());
}

#[test]
fn a_python_module_imported_by_a_read_file_is_read_through_the_closure() {
    let repo = Repo::new(
        "closure-py",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"t\"\nversion = \"1.0.0\"\n",
            ),
            ("pkg/__init__.py", ""),
            (
                "pkg/main.py",
                "from pkg.testing import helpers\n\ndef run():\n    return helpers.make()\n",
            ),
            ("pkg/testing/__init__.py", ""),
            (
                "pkg/testing/helpers.py",
                "import os\n\ndef make():\n    return os.environ['MAKE_HOME']\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    assert_eq!(ids(&ledger, Family::Env), ["env:MAKE_HOME"]);
    assert!(ids(&ledger, Family::Export).contains(&"export:pkg/testing/helpers.py#make"));
    assert!(
        !reasons(&ledger, Family::Export)
            .iter()
            .any(|r| r.contains("importable but classified as tests")),
        "{:?}",
        ledger.unresolved
    );
}

#[test]
fn an_unread_importable_testing_subpackage_is_a_site_unless_it_holds_tests() {
    let base = [
        (
            "pyproject.toml",
            "[project]\nname = \"t\"\nversion = \"1.0.0\"\n",
        ),
        ("pkg/__init__.py", ""),
        ("pkg/main.py", "def run():\n    return 1\n"),
        ("pkg/testing/__init__.py", ""),
        ("pkg/testing/helpers.py", "def make():\n    return 1\n"),
    ];
    let ledger = Repo::new("testing-pkg", &base).ledger();
    let hidden: Vec<&str> = reasons(&ledger, Family::Export)
        .into_iter()
        .filter(|r| r.contains("pkg/testing is importable but classified as tests"))
        .collect();
    assert_eq!(hidden.len(), 1, "{:?}", ledger.unresolved);
    assert!(hidden[0].contains("2 files are not read"), "{}", hidden[0]);
    assert!(completeness(&ledger, Family::Export).is_open());

    let mut with_tests = base.to_vec();
    with_tests.push((
        "pkg/testing/test_helpers.py",
        "def test_make():\n    pass\n",
    ));
    let ledger = Repo::new("testing-pkg-tests", &with_tests).ledger();
    assert!(
        !reasons(&ledger, Family::Export)
            .iter()
            .any(|r| r.contains("importable but classified as tests")),
        "{:?}",
        ledger.unresolved
    );
}

#[cfg(unix)]
#[test]
fn a_symlinked_directory_is_a_site() {
    let repo = Repo::new(
        "symlink",
        &[
            ("package.json", PACKAGE),
            ("src/a.ts", "export const a = 1\n"),
            ("elsewhere/b.ts", "export const b = process.env.B_HOME\n"),
        ],
    );
    std::os::unix::fs::symlink(repo.0.join("elsewhere"), repo.0.join("src/linked")).unwrap();
    let ledger = repo.ledger();
    assert!(
        reasons(&ledger, Family::Env)
            .iter()
            .any(|r| r.contains("symlinked")),
        "{:?}",
        ledger.unresolved
    );
    assert!(completeness(&ledger, Family::Env).is_open());
}

#[test]
fn a_cython_file_is_a_site() {
    let repo = Repo::new(
        "pyx",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"t\"\nversion = \"1.0.0\"\n",
            ),
            ("pkg/__init__.py", ""),
            ("pkg/fast.pyx", "def f(): return 1\n"),
        ],
    );
    let ledger = repo.ledger();
    for family in [Family::Export, Family::Env, Family::ErrorPath] {
        assert!(
            reasons(&ledger, family)
                .iter()
                .any(|r| r.contains("1 .pyx file is not read (pkg/fast.pyx)")),
            "{family:?}: {:?}",
            ledger.unresolved
        );
    }
}

#[test]
fn explicit_exits_are_error_paths_and_the_family_is_never_complete() {
    let ts = Repo::new(
        "exits-ts",
        &[
            ("package.json", PACKAGE),
            (
                "src/run.ts",
                "export function run(ok: boolean) {\n  if (!ok) process.exit(2)\n  process.exit(0)\n}\nexport function later() {\n  return Promise.reject(new Error('late'))\n}\n",
            ),
        ],
    );
    let ledger = ts.ledger();
    let errors = ids(&ledger, Family::ErrorPath);
    assert!(
        errors.iter().any(|i| i.contains("process.exit(2)")),
        "{errors:?}"
    );
    assert!(
        errors.iter().any(|i| i.contains("Promise.reject")),
        "{errors:?}"
    );
    assert!(
        !errors.iter().any(|i| i.contains("process.exit(0)")),
        "{errors:?}"
    );
    assert_eq!(
        completeness(&ledger, Family::ErrorPath),
        Completeness::Partial
    );

    let py = Repo::new(
        "exits-py",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"t\"\nversion = \"1.0.0\"\n",
            ),
            (
                "run.py",
                "import sys\n\ndef run(ok):\n    if not ok:\n        sys.exit('usage')\n    sys.exit(0)\n",
            ),
        ],
    );
    let ledger = py.ledger();
    let errors = ids(&ledger, Family::ErrorPath);
    assert!(
        errors.iter().any(|i| i.contains("sys.exit('usage')")),
        "{errors:?}"
    );
    assert!(
        !errors.iter().any(|i| i.contains("sys.exit(0)")),
        "{errors:?}"
    );
    assert_eq!(
        completeness(&ledger, Family::ErrorPath),
        Completeness::Partial
    );
}

#[test]
fn python_module_level_forms_are_read_as_exports_or_as_sites() {
    let repo = Repo::new(
        "py-forms",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"t\"\nversion = \"1.0.0\"\n",
            ),
            ("pkg/__init__.py", "from . import views\n"),
            ("pkg/views.py", "def index():\n    return 1\n"),
            (
                "pkg/main.py",
                "def run():\n    return 1\n\nif __name__ == '__main__':\n    def cli():\n        return 2\n",
            ),
            (
                "pkg/lazy.py",
                "def __getattr__(name):\n    return globals()[name]\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    let exports = ids(&ledger, Family::Export);
    assert!(exports.contains(&"export:pkg/main.py#run"), "{exports:?}");
    assert!(!exports.iter().any(|i| i.ends_with("#cli")), "{exports:?}");
    assert!(
        !exports
            .iter()
            .any(|i| i.starts_with("export:pkg/__init__.py")),
        "{exports:?}"
    );
    assert!(
        ledger
            .unresolved
            .iter()
            .any(|u| u.family == Family::Export && u.site.starts_with("pkg/lazy.py")),
        "{:?}",
        ledger.unresolved
    );
    assert!(completeness(&ledger, Family::Export).is_open());
}
