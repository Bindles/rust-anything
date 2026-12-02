//! The imports that the registry's closure follows or turns into a site: `tsconfig` aliases,
//! declared packages, modules of another Python package of the repository; and the `recognised`
//! rule.

use std::path::{Path, PathBuf};

use rust_anything::obligations::{
    self, Completeness, Family, Ledger,
    surface::{Surface, UnresolvedInFile},
};

/// A throwaway repository that holds `files`, removed at the end of the test.
struct Repo(PathBuf);

impl Repo {
    fn new(tag: &str, files: &[(&str, &str)]) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "rust-anything-core-closure-{}-{tag}",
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

fn ids(ledger: &Ledger, family: Family) -> Vec<&str> {
    ledger
        .obligations
        .iter()
        .filter(|o| o.family == family)
        .map(|o| o.id.as_str())
        .collect()
}

fn family(ledger: &Ledger, family: Family) -> &obligations::FamilyReport {
    ledger.families.iter().find(|f| f.family == family).unwrap()
}

/// The distinct reasons (a site that hides every family is written there six times).
fn not_followed(ledger: &Ledger) -> Vec<&str> {
    let reasons: std::collections::BTreeSet<&str> = ledger
        .unresolved
        .iter()
        .filter(|u| u.reason.contains("is not followed"))
        .map(|u| u.reason.as_str())
        .collect();
    reasons.into_iter().collect()
}

const WITH_DEPENDENCY: &str =
    r#"{"name":"t","version":"1.0.0","main":"src/index.ts","dependencies":{"express":"^4"}}"#;

#[test]
fn a_tsconfig_alias_brings_the_aliased_file_into_the_closure() {
    let repo = Repo::new(
        "alias",
        &[
            ("package.json", WITH_DEPENDENCY),
            (
                "tsconfig.json",
                r#"{"compilerOptions":{"baseUrl":".","paths":{"@/*":["src/*"]}}}"#,
            ),
            (
                "src/index.ts",
                "import { cfg } from \"@/app.config\";\nexport function f() { return cfg; }\n",
            ),
            (
                "src/app.config.ts",
                "export const cfg = { secret: process.env.ALIAS_SECRET };\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    assert_eq!(ids(&ledger, Family::Env), ["env:ALIAS_SECRET"]);
    assert!(not_followed(&ledger).is_empty(), "{:?}", ledger.unresolved);
}

#[test]
fn a_config_file_nothing_imports_is_read_for_its_surface_only() {
    let repo = Repo::new(
        "config",
        &[
            ("package.json", WITH_DEPENDENCY),
            ("src/index.ts", "export function f() { return 1; }\n"),
            (
                "next.config.js",
                "const { helper } = require(\"./config/helper.js\");\n\
                 module.exports = { basePath: process.env.BASE_PATH, port: process.env[name()] };\n\
                 function broken() { throw new Error(\"bad config\"); }\n",
            ),
            (
                "config/helper.js",
                "exports.helper = () => process.env.HELPER_FLAG;\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    // The environment that the configuration reads is named, and the file it loads is read.
    assert_eq!(
        ids(&ledger, Family::Env),
        ["env:BASE_PATH", "env:HELPER_FLAG"]
    );
    // The computed name stays a site, on the configuration file.
    assert!(
        ledger
            .unresolved
            .iter()
            .any(|u| u.family == Family::Env && u.site.starts_with("next.config.js:2")),
        "{:?}",
        ledger.unresolved
    );
    assert!(family(&ledger, Family::Env).completeness.is_open());
    // What the configuration exports or raises is not a function of the application.
    for family in [Family::Export, Family::ErrorPath] {
        assert!(
            !ids(&ledger, family)
                .iter()
                .any(|id| id.contains("next.config.js")),
            "{family:?}: {:?}",
            ids(&ledger, family)
        );
        assert!(
            !ledger
                .unresolved
                .iter()
                .any(|u| u.family == family && u.site.starts_with("next.config.js")),
            "{family:?}: {:?}",
            ledger.unresolved
        );
    }
}

#[test]
fn a_config_file_that_reads_nothing_adds_nothing() {
    let files = [
        ("package.json", WITH_DEPENDENCY),
        ("src/index.ts", "export function f() { return 1; }\n"),
    ];
    let without = Repo::new("config-none", &files).ledger();
    let mut with_config = files.to_vec();
    with_config.push(("app.config.js", "module.exports = { port: 3000 };\n"));
    let with = Repo::new("config-inert", &with_config).ledger();
    assert_eq!(with.obligations, without.obligations);
    assert_eq!(with.unresolved, without.unresolved);
}

#[test]
fn an_import_nothing_resolves_is_a_site_when_the_repository_declares_packages() {
    let repo = Repo::new(
        "unresolved",
        &[
            ("package.json", WITH_DEPENDENCY),
            (
                "src/index.ts",
                "import { a } from \"@app/shared\";\nimport { b } from \"~/lib\";\nimport express from \"express\";\nimport fs from \"node:fs\";\nimport path from \"path\";\nimport { c } from \"@types/node/sub\";\nexport const x = [a, b, express, fs, path, c];\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    let reasons = not_followed(&ledger);
    assert_eq!(reasons.len(), 3, "{reasons:?}");
    for spec in ["@app/shared", "~/lib", "@types/node/sub"] {
        assert!(
            reasons.iter().any(|r| r.contains(&format!("\"{spec}\""))),
            "{spec}: {reasons:?}"
        );
    }
    assert!(
        !reasons.iter().any(|r| r.contains("express")),
        "{reasons:?}"
    );
    assert!(
        !reasons.iter().any(|r| r.contains("node:fs")),
        "{reasons:?}"
    );
    assert!(family(&ledger, Family::Env).completeness.is_open());
}

#[test]
fn declared_packages_subpaths_and_workspace_packages_are_not_sites() {
    let repo = Repo::new(
        "declared",
        &[
            (
                "package.json",
                r#"{"name":"root","version":"1.0.0","devDependencies":{"vitest":"1"},"peerDependencies":{"@scope/peer":"1"},"optionalDependencies":{"opt":"1"}}"#,
            ),
            (
                "packages/lib/package.json",
                r#"{"name":"@me/lib","version":"1.0.0"}"#,
            ),
            ("packages/lib/src/index.ts", "export const lib = 1;\n"),
            (
                "src/index.ts",
                "import a from \"vitest/config\";\nimport b from \"@scope/peer/sub/deep\";\nimport c from \"opt\";\nimport d from \"@me/lib/feature\";\nexport const x = [a, b, c, d];\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    assert!(not_followed(&ledger).is_empty(), "{:?}", ledger.unresolved);
}

#[test]
fn a_type_only_import_never_makes_a_site() {
    let repo = Repo::new(
        "type-only",
        &[
            ("package.json", WITH_DEPENDENCY),
            (
                "src/index.ts",
                "import type { T } from \"@app/types\";\nexport const x: T | undefined = undefined;\n",
            ),
        ],
    );
    assert!(not_followed(&repo.ledger()).is_empty());
}

#[test]
fn an_ordinary_fixture_produces_no_site_of_this_kind() {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    for name in [
        "obligations-ts-cli",
        "obligations-ts-server",
        "obligations-ts-raw",
        "obligations-errors",
        "aliases",
        "monorepo",
        "mini",
        "lib",
        "cli/ts",
        "http/ts",
    ] {
        let dir = fixtures.join(name);
        if !dir.is_dir() {
            continue;
        }
        let ledger = obligations::ledger(&dir, None).unwrap();
        assert!(
            not_followed(&ledger).is_empty(),
            "{name}: {:?}",
            not_followed(&ledger)
        );
    }
}

#[test]
fn a_python_module_of_another_package_of_the_repository_is_read() {
    let repo = Repo::new(
        "py-monorepo",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"t\"\nversion = \"1.0.0\"\n",
            ),
            (
                "apps/a/main.py",
                "from shared.util import home\n\ndef run():\n    return home()\n",
            ),
            ("libs/shared/shared/__init__.py", ""),
            (
                "libs/shared/shared/util.py",
                "import os\n\ndef home():\n    return os.environ['SHARED_HOME']\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    assert_eq!(ids(&ledger, Family::Env), ["env:SHARED_HOME"]);
    assert!(
        ids(&ledger, Family::Export).contains(&"export:libs/shared/shared/util.py#home"),
        "{:?}",
        ids(&ledger, Family::Export)
    );
}

/// A fake detector: `a.ts` makes a parser recognised without declaring anything; `b.ts`, if it
/// exists, has a command site that it cannot enumerate.
fn fake(path: &str, _text: &str) -> Surface {
    let mut surface = Surface::default();
    if path.ends_with("a.ts") {
        surface
            .recognised
            .insert((Family::Command, "fake-parser".into()));
    }
    if path.ends_with("b.ts") {
        surface.unresolved.push(UnresolvedInFile {
            family: Family::Command,
            line: 1,
            reason: "commands are declared elsewhere".into(),
        });
    }
    surface
}

#[test]
fn a_recognised_parser_proves_nothing_while_another_file_has_a_command_site() {
    let alone = Repo::new(
        "recognised-alone",
        &[
            ("package.json", r#"{"name":"t","version":"1.0.0"}"#),
            ("src/a.ts", "export const a = 1\n"),
        ],
    );
    let ledger = obligations::ledger_with(&alone.0, None, &fake).unwrap();
    assert_eq!(
        family(&ledger, Family::Command).completeness,
        Completeness::NoneFound
    );

    let split = Repo::new(
        "recognised-split",
        &[
            ("package.json", r#"{"name":"t","version":"1.0.0"}"#),
            ("src/a.ts", "export const a = 1\n"),
            ("src/b.ts", "export const b = 1\n"),
        ],
    );
    let ledger = obligations::ledger_with(&split.0, None, &fake).unwrap();
    let command = family(&ledger, Family::Command);
    assert_eq!(command.completeness, Completeness::Unknown);
    assert!(
        command.reason.as_deref().unwrap().contains("src/b.ts:1"),
        "{command:?}"
    );
    // The other families are not touched by a command site.
    assert_ne!(
        family(&ledger, Family::Env).completeness,
        Completeness::Unknown
    );
}

/// Every family is open: `partial` or `unknown`.
fn all_open(ledger: &Ledger) {
    for f in Family::ALL {
        let c = family(ledger, f).completeness;
        assert!(
            matches!(c, Completeness::Partial | Completeness::Unknown),
            "{f:?} is {c:?}: {:#?}",
            ledger.unresolved
        );
    }
}

/// The reasons of the sites that touch every family, without duplicates.
fn reasons(ledger: &Ledger) -> Vec<&str> {
    let all: std::collections::BTreeSet<&str> = ledger
        .unresolved
        .iter()
        .filter(|u| u.family == Family::Route)
        .map(|u| u.reason.as_str())
        .collect();
    all.into_iter().collect()
}

#[test]
fn a_require_of_a_computed_name_is_a_site_even_when_it_is_not_relative() {
    let repo = Repo::new(
        "computed-require",
        &[
            ("package.json", r#"{"name":"t","version":"1.0.0"}"#),
            (
                "src/index.js",
                "const path = require('path')\nfunction load(name) { return require(path.join(__dirname, 'commands', name)) }\nconst tpl = import(`plugin`)\nexports.load = load\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    all_open(&ledger);
    let found = reasons(&ledger);
    // The template without substitution (`plugin`) is also a package name for the detector, which
    // cannot classify it: a second site on the same line.
    assert_eq!(
        found,
        [
            "an import whose specifier is not a literal: the module it loads is not known",
            "package plugin is not one rust-anything knows: it may declare commands, flags or routes, or read the environment"
        ],
        "{:#?}",
        ledger.unresolved
    );
    let lines: Vec<&str> = ledger
        .unresolved
        .iter()
        .filter(|u| u.family == Family::Route)
        .map(|u| u.site.as_str())
        .collect();
    assert_eq!(
        lines,
        ["src/index.js:2", "src/index.js:3", "src/index.js:3"]
    );
}

#[test]
fn a_relative_import_of_a_file_the_scan_skips_or_cannot_find_is_a_site() {
    let repo = Repo::new(
        "relative-unread",
        &[
            ("package.json", r#"{"name":"t","version":"1.0.0"}"#),
            (
                "src/index.ts",
                "import { gen } from '../build/gen'\nimport { routes } from './routes.generated'\nimport data from './data.json'\nimport type { T } from './types-only'\nimport { I } from './declared'\nexport const x: T | undefined = [gen, routes, data, I] as any\n",
            ),
            ("build/gen.ts", "export const gen = process.env.HIDDEN\n"),
            ("src/data.json", "{}\n"),
            ("src/declared.d.ts", "export interface I {}\n"),
        ],
    );
    let ledger = repo.ledger();
    all_open(&ledger);
    assert_eq!(
        reasons(&ledger),
        [
            "import \"../build/gen\" is not followed: it loads build/gen.ts, which the scan does not read",
            "import \"./routes.generated\" is not followed: no file of the repository backs it (a generated file?)",
        ],
        "{:#?}",
        ledger.unresolved
    );
}

#[test]
fn a_python_module_loaded_by_name_is_a_site() {
    let repo = Repo::new(
        "py-import-module",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"t\"\nversion = \"1.0.0\"\n",
            ),
            (
                "main.py",
                "import importlib\n\ndef load(name):\n    return importlib.import_module(name)\n\nPLUGIN = __import__(\"plugins.extra\")\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    all_open(&ledger);
    let sites: Vec<(&str, &str)> = ledger
        .unresolved
        .iter()
        .filter(|u| u.family == Family::Env)
        .map(|u| (u.site.as_str(), u.reason.as_str()))
        .collect();
    // The Python detector reports the same lines in its own words (computed name, unknown
    // `plugins` package): two extra sites on one line are better than silence.
    for want in [
        (
            "main.py:4",
            "`importlib.import_module(...)` loads a module whose name is not a literal: it is not read",
        ),
        (
            "main.py:6",
            "`__import__(\"plugins.extra\")` loads a module by name: it is not followed",
        ),
    ] {
        assert!(sites.contains(&want), "{want:?}: {sites:#?}");
    }
    assert!(
        sites
            .iter()
            .all(|(site, _)| ["main.py:4", "main.py:6"].contains(site)),
        "{sites:#?}"
    );
}

#[test]
fn python_starred_targets_and_decorated_nested_classes_are_exports() {
    let repo = Repo::new(
        "py-targets",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"t\"\nversion = \"1.0.0\"\n",
            ),
            (
                "m.py",
                "FIRST, *REST = (1, 2, 3)\n\nclass Box:\n    @staticmethod\n    def make():\n        return Box()\n\n    @decorate\n    class Inner:\n        pass\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    let exports = ids(&ledger, Family::Export);
    for want in [
        "export:m.py#FIRST",
        "export:m.py#REST",
        "export:m.py#Box.Inner",
    ] {
        assert!(exports.contains(&want), "{want}: {exports:#?}");
    }
}

#[test]
fn a_relative_python_import_no_file_backs_is_a_site_unless_it_is_a_namespace_folder() {
    const PYPROJECT: &str = "[project]\nname = \"t\"\nversion = \"1.0.0\"\n";
    // `pkg/_speed` has no `.py`: only a compiled module carries it.
    let repo = Repo::new(
        "py-relative-missing",
        &[
            ("pyproject.toml", PYPROJECT),
            ("pkg/__init__.py", ""),
            (
                "pkg/main.py",
                "import os\nfrom ._speed import run\n\nrun(os.environ.get(\"PORT\"))\n",
            ),
            ("pkg/_speed.cpython-313-x86_64-linux-gnu.so", "\u{7f}ELF"),
        ],
    );
    let ledger = repo.ledger();
    assert_eq!(
        not_followed(&ledger),
        [
            "import \"._speed\" is not followed: no file of the repository backs it \
             (a compiled or generated module?)"
        ]
    );
    for report in &ledger.families {
        assert!(report.completeness.is_open(), "{:?}", report.family);
    }

    // A folder without `__init__.py` is a namespace package: its modules are read.
    let repo = Repo::new(
        "py-relative-namespace",
        &[
            ("pyproject.toml", PYPROJECT),
            ("pkg/__init__.py", ""),
            ("pkg/main.py", "from .parts import worker\n\nworker.run()\n"),
            ("pkg/parts/worker.py", "def run():\n    pass\n"),
        ],
    );
    let ledger = repo.ledger();
    assert!(not_followed(&ledger).is_empty(), "{:#?}", ledger.unresolved);
    assert!(
        ids(&ledger, Family::Export).contains(&"export:pkg/parts/worker.py#run"),
        "{:#?}",
        ids(&ledger, Family::Export)
    );
}
