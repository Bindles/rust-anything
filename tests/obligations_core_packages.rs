//! The packages that a surface detector cannot classify (`Surface::unknown_packages`) and the
//! source files that are symlinks: the registry turns them into sites, never into silence.

use std::path::PathBuf;

use rust_anything::obligations::{self, Completeness, Family, Ledger, surface::Surface};

/// A throwaway repository that holds `files`, removed at the end of the test.
struct Repo(PathBuf);

impl Repo {
    fn new(tag: &str, files: &[(&str, &str)]) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "rust-anything-core-packages-{}-{tag}",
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

    /// The registry read with the fake `uses` detector.
    fn ledger(&self) -> Ledger {
        obligations::ledger_with(&self.0, None, &uses).unwrap()
    }
}

impl Drop for Repo {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A fake detector: each `uses:<package>` on a line is a package it cannot classify, at that
/// line. It finds nothing else.
fn uses(_path: &str, text: &str) -> Surface {
    let mut surface = Surface::default();
    for (i, line) in text.lines().enumerate() {
        if let Some((_, rest)) = line.split_once("uses:") {
            let name = rest.split_whitespace().next().unwrap_or_default();
            surface
                .unknown_packages
                .push((name.to_string(), u32::try_from(i + 1).unwrap()));
        }
    }
    surface
}

const SURFACE: [Family; 4] = [Family::Command, Family::Flag, Family::Route, Family::Env];

const PACKAGE: &str = r#"{"name":"t","version":"1.0.0"}"#;

fn report(ledger: &Ledger, family: Family) -> &obligations::FamilyReport {
    ledger.families.iter().find(|f| f.family == family).unwrap()
}

/// The unknown-package sites of a family: (site, reason).
fn unknown(ledger: &Ledger, family: Family) -> Vec<(&str, &str)> {
    ledger
        .unresolved
        .iter()
        .filter(|u| u.family == family && u.reason.contains("is not one rust-anything knows"))
        .map(|u| (u.site.as_str(), u.reason.as_str()))
        .collect()
}

fn reason(package: &str) -> String {
    format!(
        "package {package} is not one rust-anything knows: it may declare commands, flags or \
         routes, or read the environment"
    )
}

#[test]
fn an_unknown_package_is_a_site_on_the_four_surface_families() {
    let repo = Repo::new(
        "one",
        &[
            ("package.json", PACKAGE),
            (
                "src/a.ts",
                "import m from \"mystery\" // uses:mystery\nexport const a = m\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    let want = reason("mystery");
    for family in SURFACE {
        assert_eq!(
            unknown(&ledger, family),
            [("src/a.ts:1", want.as_str())],
            "{family:?}"
        );
        let c = report(&ledger, family).completeness;
        assert!(c.is_open(), "{family:?} is {c:?}");
    }
    // A package declares neither an export nor an error path of the repository.
    for family in [Family::Export, Family::ErrorPath] {
        assert!(unknown(&ledger, family).is_empty(), "{family:?}");
    }
}

#[test]
fn an_unknown_package_beats_the_proof_that_no_entry_point_exists() {
    // Same repository without a package detector: the families are `none-found`.
    // The site alone makes the difference.
    let repo = Repo::new(
        "proof",
        &[
            ("package.json", PACKAGE),
            (
                "src/a.ts",
                "import m from \"mystery\"\nexport const a = m\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    assert_eq!(
        report(&ledger, Family::Route).completeness,
        Completeness::NoneFound
    );
    assert_eq!(
        report(&ledger, Family::Env).completeness,
        Completeness::NoneFound
    );
}

#[test]
fn one_package_in_three_files_is_one_site_per_family_at_the_first_import() {
    let repo = Repo::new(
        "three",
        &[
            ("package.json", PACKAGE),
            ("src/c.ts", "// uses:shared-thing\nexport const c = 1\n"),
            (
                "src/a.ts",
                "export const a = 1\n// uses:shared-thing\n// uses:shared-thing\n",
            ),
            ("src/b.ts", "// uses:shared-thing\nexport const b = 1\n"),
        ],
    );
    let ledger = repo.ledger();
    let want = format!("{} (imported by 3 files)", reason("shared-thing"));
    for family in SURFACE {
        assert_eq!(
            unknown(&ledger, family),
            [("src/a.ts:2", want.as_str())],
            "{family:?}"
        );
    }
}

#[test]
fn packages_of_the_repository_are_not_sites() {
    let ts = Repo::new(
        "own-ts",
        &[
            ("package.json", PACKAGE),
            (
                "tsconfig.json",
                r#"{"compilerOptions":{"baseUrl":".","paths":{"@app/*":["src/*"]}}}"#,
            ),
            (
                "packages/lib/package.json",
                r#"{"name":"@me/lib","version":"1.0.0"}"#,
            ),
            ("packages/lib/src/index.ts", "export const lib = 1\n"),
            ("src/util.ts", "export const u = 1\n"),
            (
                "src/index.ts",
                "import { lib } from \"@me/lib\" // uses:@me/lib\nimport { u } from \"@app/util\" // uses:@app/util\nexport const x = [lib, u]\n",
            ),
        ],
    );
    let ledger = ts.ledger();
    assert!(
        unknown(&ledger, Family::Env).is_empty(),
        "{:#?}",
        ledger.unresolved
    );

    let py = Repo::new(
        "own-py",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"t\"\nversion = \"1.0.0\"\n",
            ),
            ("mylib/__init__.py", "VALUE = 1\n"),
            ("nsdir/tool.py", "def tool():\n    return 1\n"),
            ("solo.py", "def solo():\n    return 1\n"),
            (
                "main.py",
                "import mylib  # uses:mylib\nimport nsdir.tool  # uses:nsdir\nimport solo  # uses:solo\n\ndef run():\n    return mylib.VALUE\n",
            ),
        ],
    );
    let ledger = py.ledger();
    assert!(
        unknown(&ledger, Family::Env).is_empty(),
        "{:#?}",
        ledger.unresolved
    );
}

#[test]
fn a_package_the_closure_already_reports_is_not_reported_twice() {
    let repo = Repo::new(
        "not-followed",
        &[
            (
                "package.json",
                r#"{"name":"t","version":"1.0.0","dependencies":{"express":"^4"}}"#,
            ),
            (
                "src/a.ts",
                "import m from \"undeclared/sub\" // uses:undeclared\nexport const a = m\n",
            ),
            ("src/b.ts", "// uses:undeclared\nexport const b = 1\n"),
        ],
    );
    let ledger = repo.ledger();
    for family in SURFACE {
        assert!(unknown(&ledger, family).is_empty(), "{family:?}");
        assert!(
            ledger
                .unresolved
                .iter()
                .any(|u| u.family == family
                    && u.reason.contains("\"undeclared/sub\" is not followed")),
            "{family:?}"
        );
    }
}

#[test]
fn two_runs_give_the_same_ledger() {
    let files = [
        ("package.json", PACKAGE),
        ("src/z.ts", "// uses:beta\n// uses:alpha\n"),
        ("src/a.ts", "// uses:gamma\n\n// uses:beta\n"),
        ("src/m/n.ts", "// uses:alpha\n"),
    ];
    let repo = Repo::new("twice", &files);
    let first = serde_json::to_string_pretty(&repo.ledger()).unwrap();
    let second = serde_json::to_string_pretty(&repo.ledger()).unwrap();
    assert_eq!(first, second);
    let ledger = repo.ledger();
    let sites: Vec<(&str, &str)> = unknown(&ledger, Family::Env);
    assert_eq!(
        sites,
        [
            ("src/a.ts:1", reason("gamma").as_str()),
            (
                "src/a.ts:3",
                format!("{} (imported by 2 files)", reason("beta")).as_str()
            ),
            (
                "src/m/n.ts:1",
                format!("{} (imported by 2 files)", reason("alpha")).as_str()
            ),
        ]
    );
}

#[cfg(unix)]
mod symlinks {
    use super::*;

    /// A file outside the repository that reads an environment variable.
    fn outside(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "rust-anything-core-packages-outside-{}-{tag}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("realfile.js");
        std::fs::write(&file, "exports.secret = process.env.LINKED_SECRET\n").unwrap();
        file
    }

    #[test]
    fn a_symlinked_source_file_that_nothing_reads_is_a_site() {
        let target = outside("unread");
        let repo = Repo::new(
            "link-unread",
            &[
                ("package.json", PACKAGE),
                ("src/index.js", "exports.a = 1\n"),
            ],
        );
        std::os::unix::fs::symlink(&target, repo.0.join("src/other.js")).unwrap();
        let ledger = obligations::ledger(&repo.0, None).unwrap();
        let _ = std::fs::remove_dir_all(target.parent().unwrap());
        for family in Family::ALL {
            assert!(
                ledger.unresolved.iter().any(|u| u.family == family
                    && u.site == "src/other.js:1"
                    && u.reason == "1 symlinked file(s) are not read (src/other.js)"),
                "{family:?}: {:#?}",
                ledger.unresolved
            );
        }
        assert!(report(&ledger, Family::Env).completeness.is_open());
    }

    const IMPORTER: &str = "const other = require('./other')\nexports.a = other.secret\n";

    fn env(ledger: &Ledger) -> Vec<&str> {
        ledger
            .obligations
            .iter()
            .filter(|o| o.family == Family::Env)
            .map(|o| o.id.as_str())
            .collect()
    }

    #[test]
    fn a_symlinked_file_that_an_import_reaches_is_read() {
        // The link stays inside the repository, and its target does not have an extension that
        // discovery reads: the variable can only come from the link.
        let repo = Repo::new(
            "link-read",
            &[
                ("package.json", PACKAGE),
                ("src/index.js", IMPORTER),
                (
                    "store/realfile.txt",
                    "exports.secret = process.env.LINKED_SECRET\n",
                ),
            ],
        );
        std::os::unix::fs::symlink(
            repo.0.join("store/realfile.txt"),
            repo.0.join("src/other.js"),
        )
        .unwrap();
        let ledger = obligations::ledger(&repo.0, None).unwrap();
        assert_eq!(env(&ledger), ["env:LINKED_SECRET"]);
        assert!(
            !ledger
                .unresolved
                .iter()
                .any(|u| u.reason.contains("symlinked") || u.reason.contains("leaves")),
            "{:#?}",
            ledger.unresolved
        );
    }

    #[test]
    fn a_package_json_that_is_a_link_out_of_the_repository_is_a_site() {
        // Read, this manifest would leave a site that names `gone-cli.js`.
        let outside = Repo::new(
            "manifest-outside",
            &[(
                "package.json",
                r#"{"name":"o","version":"1.0.0","bin":"./gone-cli.js"}"#,
            )],
        );
        let repo = Repo::new(
            "manifest-link",
            &[("src/index.js", "exports.a = process.env.INDEX_HOME\n")],
        );
        std::os::unix::fs::symlink(outside.0.join("package.json"), repo.0.join("package.json"))
            .unwrap();
        let ledger = obligations::ledger(&repo.0, None).unwrap();
        assert_eq!(env(&ledger), ["env:INDEX_HOME"]);
        assert!(
            !ledger
                .unresolved
                .iter()
                .any(|u| u.reason.contains("gone-cli")),
            "{:#?}",
            ledger.unresolved
        );
        for family in Family::ALL {
            assert!(
                ledger.unresolved.iter().any(|u| u.family == family
                    && u.site == "package.json:1"
                    && u.reason
                        == "package.json is a link that leaves the repository, so its entry points are unknown"),
                "{family:?}: {:#?}",
                ledger.unresolved
            );
        }
    }

    #[test]
    fn a_symlinked_file_that_leaves_the_repository_is_not_read_even_when_imported() {
        let target = outside("imported");
        let repo = Repo::new(
            "link-imported",
            &[("package.json", PACKAGE), ("src/index.js", IMPORTER)],
        );
        std::os::unix::fs::symlink(&target, repo.0.join("src/other.js")).unwrap();
        let ledger = obligations::ledger(&repo.0, None).unwrap();
        let _ = std::fs::remove_dir_all(target.parent().unwrap());
        assert_eq!(env(&ledger), [] as [&str; 0]);
        for family in Family::ALL {
            assert!(
                ledger.unresolved.iter().any(|u| u.family == family
                    && u.site == "src/other.js:1"
                    && u.reason == "the file is a link that leaves the repository; it is not read"),
                "{family:?}: {:#?}",
                ledger.unresolved
            );
        }
        assert!(report(&ledger, Family::Env).completeness.is_open());
    }
}
