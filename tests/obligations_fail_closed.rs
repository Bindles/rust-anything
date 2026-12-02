//! The obligation ledger fails closed: what can be named is an obligation, what exists without a
//! name is listed as not enumerated, and a family is `complete`, `enumerated` or `none-found` only with
//! evidence.

use std::path::PathBuf;

use rust_anything::obligations::{
    self, Completeness, Family, FamilyReport, Ledger, surface::Found, surface::Surface,
};

/// A throwaway repository holding `files`, removed when the test ends.
struct Repo(PathBuf);

impl Repo {
    fn new(tag: &str, files: &[(&str, &str)]) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "rust-anything-fail-closed-{}-{tag}",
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

fn report(ledger: &Ledger, family: Family) -> &FamilyReport {
    ledger.families.iter().find(|f| f.family == family).unwrap()
}

fn unresolved(ledger: &Ledger, family: Family) -> Vec<(&str, &str)> {
    ledger
        .unresolved
        .iter()
        .filter(|u| u.family == family)
        .map(|u| (u.site.as_str(), u.reason.as_str()))
        .collect()
}

const PACKAGE: &str = r#"{"name":"t","version":"1.0.0"}"#;

/// Every family is lowered to `partial` or `unknown`.
fn assert_all_families_open(ledger: &Ledger) {
    for f in Family::ALL {
        let c = report(ledger, f).completeness;
        assert!(
            matches!(c, Completeness::Partial | Completeness::Unknown),
            "{f:?} is {c:?}: {:#?}",
            ledger.unresolved
        );
    }
}

#[test]
fn a_ts_file_is_enumerated_in_full() {
    let repo = Repo::new(
        "ts-full",
        &[
            ("package.json", PACKAGE),
            (
                "src/api.ts",
                "export function fn1() {}\n\
                 export const arrow = () => 1;\n\
                 export const { a1, b1: b2 } = obj;\n\
                 export const [c1, ...rest1] = arr;\n\
                 export let counter = 0;\n\
                 export enum Color { Red }\n\
                 export namespace NS { export function inner() {} export const K = 1 }\n\
                 export class Svc { static make() {} run() {} get size() { return 1 } private hidden() {} #secret = 1; field = 2; static count = 0 }\n\
                 export class Empty {}\n\
                 export default class Main { go() {} }\n\
                 const local = 1; function lf() {}\n\
                 export { local, lf as renamed }\n\
                 export { x as y } from './other'\n\
                 export type T = number; export interface I {}\n\
                 export declare function ambient(): void\n",
            ),
            ("src/other.ts", "export const x = 1\n"),
        ],
    );
    let ledger = repo.ledger();
    let want = [
        "export:src/api.ts#Color",
        "export:src/api.ts#Empty",
        "export:src/api.ts#NS.K",
        "export:src/api.ts#NS.inner",
        "export:src/api.ts#Svc.count",
        "export:src/api.ts#Svc.field",
        "export:src/api.ts#Svc.make",
        "export:src/api.ts#Svc.run",
        "export:src/api.ts#Svc.size",
        "export:src/api.ts#a1",
        "export:src/api.ts#arrow",
        "export:src/api.ts#b2",
        "export:src/api.ts#c1",
        "export:src/api.ts#counter",
        "export:src/api.ts#default",
        "export:src/api.ts#default.go",
        "export:src/api.ts#fn1",
        "export:src/api.ts#local",
        "export:src/api.ts#renamed",
        "export:src/api.ts#rest1",
        "export:src/api.ts#y",
        "export:src/other.ts#x",
    ];
    assert_eq!(ids(&ledger, Family::Export), want);
    // Private members, types and ambient declarations are no runtime surface; nothing is lost.
    assert!(ledger.unresolved.is_empty(), "{:#?}", ledger.unresolved);
    assert_eq!(
        report(&ledger, Family::Export).completeness,
        Completeness::Complete
    );
}

#[test]
fn commonjs_keeps_the_last_assignment_and_reports_what_it_cannot_follow() {
    let repo = Repo::new(
        "cjs",
        &[
            ("package.json", PACKAGE),
            (
                "src/cjs.js",
                "exports.a = 1;\n\
                 exports.a = 2;\n\
                 module.exports.b = function () { return 1 };\n\
                 Object.defineProperty(exports, 'c', { value: 1 });\n\
                 function helper() { exports.late = 1 }\n\
                 const alias = exports;\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    assert_eq!(
        ids(&ledger, Family::Export),
        [
            "export:src/cjs.js#a",
            "export:src/cjs.js#b",
            "export:src/cjs.js#c"
        ]
    );
    let a = ledger
        .obligations
        .iter()
        .find(|o| o.id == "export:src/cjs.js#a")
        .unwrap();
    assert_eq!(a.site, "src/cjs.js:2", "the last assignment wins");
    let lost = unresolved(&ledger, Family::Export);
    assert_eq!(lost.len(), 2, "{lost:?}");
    assert!(lost[0].0 == "src/cjs.js:5" && lost[0].1.contains("late"));
    assert!(lost[1].0 == "src/cjs.js:6");
    assert_eq!(
        report(&ledger, Family::Export).completeness,
        Completeness::Partial
    );
}

#[test]
fn relative_star_reexports_are_resolved_against_the_inventory() {
    let repo = Repo::new(
        "star",
        &[
            ("package.json", PACKAGE),
            (
                "src/index.ts",
                "export * from './more'\nexport * from './more.js'\nexport * from './nothere'\nexport * from 'pkg'\n",
            ),
            ("src/more.ts", "export const m = 1\n"),
        ],
    );
    let ledger = repo.ledger();
    assert_eq!(ids(&ledger, Family::Export), ["export:src/more.ts#m"]);
    let lost = unresolved(&ledger, Family::Export);
    // `./nothere`: its names are not listed, and the missing file is not read (a generated file
    // may be there at run time).
    assert_eq!(lost.len(), 3, "{lost:?}");
    assert_eq!(lost[0].0, "src/index.ts:3");
    assert!(lost[0].1.contains("./nothere"));
    assert_eq!(lost[1].0, "src/index.ts:3");
    assert!(lost[1].1.contains("\"./nothere\" is not followed"));
    assert_eq!(lost[2].0, "src/index.ts:4");
    assert!(lost[2].1.contains("'pkg'"));
}

#[test]
fn python_lists_dunder_all_values_and_package_reexports() {
    let repo = Repo::new(
        "py-exports",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"p\"\nversion = \"1\"\n",
            ),
            (
                "pkg/__init__.py",
                "from .a import f, g as h\nfrom .b import *\nfrom other import *\nVERSION = '1'\n",
            ),
            ("pkg/a.py", "def f():\n    pass\n\ndef g():\n    pass\n"),
            ("pkg/b.py", "def only_b():\n    pass\n"),
            (
                "pkg/c.py",
                "from .a import f\n__all__ = ['f', 'LIMIT', 'Thing']\nLIMIT = 3\nclass Thing:\n    KIND = 'x'\n    class Inner:\n        pass\n    def run(self):\n        pass\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    let got = ids(&ledger, Family::Export);
    for want in [
        "export:pkg/__init__.py#VERSION",
        "export:pkg/__init__.py#f",
        "export:pkg/__init__.py#h",
        "export:pkg/a.py#f",
        "export:pkg/b.py#only_b",
        "export:pkg/c.py#LIMIT",
        "export:pkg/c.py#Thing.run",
        "export:pkg/c.py#Thing.KIND",
        "export:pkg/c.py#Thing.Inner",
        "export:pkg/c.py#f",
    ] {
        assert!(got.contains(&want), "{want} is missing from {got:#?}");
    }
    // `from .b import *` leads to an inventoried file; `from other import *` leads nowhere known.
    let lost = unresolved(&ledger, Family::Export);
    assert_eq!(lost.len(), 1, "{lost:?}");
    assert!(lost[0].1.contains("from other import *"));
}

#[test]
fn a_built_dunder_all_is_reported() {
    let repo = Repo::new(
        "py-dynamic-all",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"p\"\nversion = \"1\"\n",
            ),
            ("m.py", "__all__ = sorted(['a'])\nA = 1\n"),
        ],
    );
    let ledger = repo.ledger();
    let lost = unresolved(&ledger, Family::Export);
    assert_eq!(lost.len(), 1, "{lost:?}");
    assert_eq!(lost[0].0, "m.py:1");
    assert_eq!(
        report(&ledger, Family::Export).completeness,
        Completeness::Partial
    );
}

#[test]
fn ui_files_lower_every_family() {
    let repo = Repo::new(
        "ui",
        &[
            ("package.json", PACKAGE),
            ("src/a.ts", "export const a = 1\n"),
            ("src/View.tsx", "export const View = () => null\n"),
        ],
    );
    let ledger = repo.ledger();
    assert_all_families_open(&ledger);
    let lost = unresolved(&ledger, Family::Env);
    assert_eq!(lost.len(), 1);
    assert!(lost[0].1.contains("UI file"), "{lost:?}");
}

#[test]
fn a_manifest_target_that_no_source_backs_lowers_the_families_it_can_hide() {
    let repo = Repo::new(
        "targets",
        &[
            (
                "package.json",
                r#"{"name":"t","version":"1.0.0","bin":{"t":"dist/cli.js"},"main":"src/index.ts","exports":{".":"./src/index.ts","./x":"./dist/x/*.js"}}"#,
            ),
            ("src/index.ts", "export const a = 1\n"),
        ],
    );
    let ledger = repo.ledger();
    let command = unresolved(&ledger, Family::Command);
    assert_eq!(command.len(), 1, "{command:?}");
    assert!(command[0].1.contains("`bin` points at `dist/cli.js`"));
    assert!(report(&ledger, Family::Command).completeness.is_open());
    // The pattern covers files that are not listed.
    let export = unresolved(&ledger, Family::Export);
    assert!(
        export.iter().any(|(_, r)| r.contains("is a pattern")),
        "{export:?}"
    );
    // `main` and the first export point at an inventoried file: no gap for them.
    assert!(!export.iter().any(|(_, r)| r.contains("src/index.ts")));
}

#[test]
fn a_source_backing_the_compiled_bin_target_is_no_gap() {
    let repo = Repo::new(
        "bin-backed",
        &[
            (
                "package.json",
                r#"{"name":"t","version":"1.0.0","bin":{"t":"dist/cli.js"}}"#,
            ),
            ("src/cli.ts", "export const run = 1\n"),
        ],
    );
    let ledger = repo.ledger();
    assert!(ledger.unresolved.is_empty(), "{:#?}", ledger.unresolved);
    // The manifest declares a command and nothing was recognised: unknown, not applicable.
    assert_eq!(
        report(&ledger, Family::Command).completeness,
        Completeness::Unknown
    );
}

#[test]
fn files_of_another_language_and_skipped_folders_below_source_are_gaps() {
    let repo = Repo::new(
        "other",
        &[
            ("package.json", PACKAGE),
            ("src/a.ts", "export const a = 1\n"),
            ("scripts/tool.py", "print('x')\n"),
            ("src/fixtures/inner.ts", "export const hidden = 1\n"),
            ("dist/out.js", "exports.x = 1\n"),
        ],
    );
    let ledger = repo.ledger();
    assert_all_families_open(&ledger);
    let lost = unresolved(&ledger, Family::Export);
    assert_eq!(lost.len(), 2, "{lost:?}");
    assert!(
        lost.iter()
            .any(|(s, r)| s.starts_with("scripts/tool.py") && r.contains("Python"))
    );
    assert!(
        lost.iter()
            .any(|(s, r)| s.starts_with("src/fixtures/inner.ts") && r.contains("`fixtures`"))
    );
    // The top-level `dist` is build output, not a hole.
    assert!(!lost.iter().any(|(s, _)| s.starts_with("dist/")));
}

/// Discovery skips a build-output name only at the root or beside a `package.json`
/// (`src/commands/build` is code). The registry asks discovery's own rule, so it reads what
/// discovery reads and reports what discovery leaves out.
#[test]
fn a_build_output_name_is_skipped_only_at_the_root_or_beside_a_manifest() {
    let repo = Repo::new(
        "output-names",
        &[
            ("package.json", PACKAGE),
            ("src/a.ts", "export const a = 1\n"),
            ("src/build/inner.ts", "export const built = 1\n"),
            (
                "packages/x/package.json",
                r#"{"name":"x","version":"1.0.0"}"#,
            ),
            ("packages/x/index.ts", "export const x = 1\n"),
            ("packages/x/dist/inner.ts", "export const hidden = 1\n"),
        ],
    );
    let ledger = repo.ledger();
    let exports = ids(&ledger, Family::Export);
    let lost = unresolved(&ledger, Family::Export);
    // `src/build` has no manifest beside it: it is read, and nothing calls it skipped.
    assert!(
        exports.contains(&"export:src/build/inner.ts#built"),
        "{exports:?}"
    );
    assert!(
        !lost.iter().any(|(s, _)| s.starts_with("src/build/")),
        "{lost:?}"
    );
    // `packages/x/dist` sits beside a manifest: not read, and reported, since its parent holds
    // source.
    assert!(
        !exports.iter().any(|id| id.contains("packages/x/dist/")),
        "{exports:?}"
    );
    assert!(
        lost.iter()
            .any(|(s, r)| s.starts_with("packages/x/dist/inner.ts") && r.contains("`dist`")),
        "{lost:?}"
    );
}

/// `target` is a build-output name like the others: discovery reads `src/target` as code, so the
/// registry follows an import into it and looks for gaps there; a `target` at the root stays
/// outside every walk.
#[test]
fn a_target_folder_that_discovery_reads_is_walked_and_followed() {
    let repo = Repo::new(
        "nested-target",
        &[
            ("package.json", PACKAGE),
            (
                "src/a.ts",
                "import { aim } from './target/aim'\nexport const a = aim\n",
            ),
            ("src/target/aim.ts", "export const aim = 1\n"),
            ("src/target/tool.py", "print('x')\n"),
            ("target/debug/build.py", "print('y')\n"),
        ],
    );
    let ledger = repo.ledger();
    let exports = ids(&ledger, Family::Export);
    assert!(
        exports.contains(&"export:src/target/aim.ts#aim"),
        "{exports:?}"
    );
    // The import leads to a file that is read: no site says otherwise.
    assert!(
        !ledger
            .unresolved
            .iter()
            .any(|u| u.reason.contains("./target/aim")),
        "{:#?}",
        ledger.unresolved
    );
    // A file of another language in a folder that is read is a gap; the root `target` is not
    // walked at all.
    let lost = unresolved(&ledger, Family::Export);
    assert!(
        lost.iter()
            .any(|(s, r)| s.starts_with("src/target/tool.py") && r.contains("Python")),
        "{lost:?}"
    );
    assert!(
        !ledger
            .unresolved
            .iter()
            .any(|u| u.site.starts_with("target/") || u.reason.contains("target/debug")),
        "{:#?}",
        ledger.unresolved
    );
}

#[test]
fn a_file_that_does_not_parse_lowers_every_family_in_python_too() {
    let repo = Repo::new(
        "py-broken",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"p\"\nversion = \"1\"\n",
            ),
            ("ok.py", "def ok():\n    pass\n"),
            ("bad.py", "def (:\n"),
        ],
    );
    let ledger = repo.ledger();
    assert_all_families_open(&ledger);
}

#[test]
fn nothing_found_is_none_found_only_without_the_entry_point() {
    let library = Repo::new(
        "app-library",
        &[
            ("package.json", PACKAGE),
            ("src/a.ts", "export const a = 1\n"),
        ],
    );
    let ledger = library.ledger();
    for f in [Family::Command, Family::Flag, Family::Route] {
        let r = report(&ledger, f);
        assert_eq!(r.completeness, Completeness::NoneFound, "{f:?}");
        assert!(r.reason.as_deref().unwrap().contains("entry point"));
    }
    assert_eq!(
        report(&ledger, Family::Env).completeness,
        Completeness::NoneFound
    );

    // A package with a `bin` and a `main`: the detectors found nothing, the evidence says a CLI
    // exists, so command and flag are unknown while the route has no server to hide in.
    let cli = Repo::new(
        "app-cli",
        &[
            (
                "package.json",
                r#"{"name":"t","version":"1.0.0","bin":{"t":"src/cli.js"},"main":"src/index.js"}"#,
            ),
            (
                "src/cli.js",
                "#!/usr/bin/env node\nconst lib = require('./index')\nlib.start(process.argv.slice(2))\n",
            ),
            (
                "src/index.js",
                "exports.start = function (args) { return args }\n",
            ),
        ],
    );
    let ledger = cli.ledger();
    assert_eq!(ledger.shape, "cli");
    for f in [Family::Command, Family::Flag] {
        assert_eq!(
            report(&ledger, f).completeness,
            Completeness::Unknown,
            "{f:?}"
        );
    }
    assert_eq!(
        report(&ledger, Family::Route).completeness,
        Completeness::NoneFound
    );
}

fn fake(path: &str, _text: &str) -> Surface {
    let mut surface = Surface::default();
    surface.found.push(Found {
        family: Family::Command,
        name: "build".into(),
        line: 1,
        scope: None,
        detail: None,
    });
    surface.found.push(Found {
        family: Family::Flag,
        name: "--out".into(),
        line: 2,
        scope: Some("build".into()),
        detail: Some(path.to_string()),
    });
    surface.found.push(Found {
        family: Family::Route,
        name: "GET /".into(),
        line: 3,
        scope: None,
        detail: None,
    });
    surface.found.push(Found {
        family: Family::Env,
        name: "TOKEN".into(),
        line: 4,
        scope: None,
        detail: None,
    });
    surface
        .recognised
        .insert((Family::Command, "fake-parser".into()));
    surface
}

const TWO_PACKAGES: [(&str, &str); 5] = [
    ("package.json", r#"{"name":"root","version":"1.0.0"}"#),
    (
        "packages/a/package.json",
        r#"{"name":"pkg-a","version":"1.0.0"}"#,
    ),
    (
        "packages/a/src/x.ts",
        "export const x = 1
",
    ),
    (
        "packages/b/package.json",
        r#"{"name":"pkg-b","version":"1.0.0"}"#,
    ),
    (
        "packages/b/src/y.ts",
        "export const y = 1
",
    ),
];

#[test]
fn surface_ids_name_the_file_that_declares_them_and_no_package() {
    let two = Repo::new("qualified", &TWO_PACKAGES);
    let ledger = obligations::ledger_with(&two.0, None, &fake).unwrap();
    assert_eq!(
        ids(&ledger, Family::Command),
        [
            "command:packages/a/src/x.ts#build",
            "command:packages/b/src/y.ts#build"
        ]
    );
    assert_eq!(
        ids(&ledger, Family::Flag),
        [
            "flag:packages/a/src/x.ts#build/--out",
            "flag:packages/b/src/y.ts#build/--out"
        ]
    );
    assert_eq!(
        ids(&ledger, Family::Route),
        [
            "route:packages/a/src/x.ts#GET /",
            "route:packages/b/src/y.ts#GET /"
        ]
    );
    // An environment variable belongs to the process: one id, the first reader as its site.
    assert_eq!(ids(&ledger, Family::Env), ["env:TOKEN"]);
    let token = ledger
        .obligations
        .iter()
        .find(|o| o.id == "env:TOKEN")
        .unwrap();
    assert_eq!(token.site, "packages/a/src/x.ts:4");
    assert_eq!(report(&ledger, Family::Command).detectors[1], "fake-parser");
}

#[test]
fn the_same_repository_under_two_folder_names_gives_the_same_ledger() {
    let json = |tag: &str| {
        let repo = Repo::new(tag, &TWO_PACKAGES);
        serde_json::to_string_pretty(&obligations::ledger_with(&repo.0, None, &fake).unwrap())
            .unwrap()
    };
    assert_eq!(json("folder-one"), json("folder-two-with-a-longer-name"));
}

#[test]
fn adding_a_package_or_a_binary_renames_no_existing_obligation() {
    let one = Repo::new(
        "one-package",
        &[
            ("package.json", PACKAGE),
            (
                "packages/a/src/x.ts",
                "export const x = 1
",
            ),
        ],
    );
    let before = obligations::ledger_with(&one.0, None, &fake).unwrap();
    let more = Repo::new(
        "two-packages",
        &[
            ("package.json", PACKAGE),
            (
                "packages/a/src/x.ts",
                "export const x = 1
",
            ),
            (
                "packages/b/package.json",
                r#"{"name":"pkg-b","version":"1.0.0","bin":{"b":"src/y.ts"}}"#,
            ),
            (
                "packages/b/src/y.ts",
                "export const y = 1
",
            ),
        ],
    );
    let after = obligations::ledger_with(&more.0, None, &fake).unwrap();
    for family in [Family::Command, Family::Flag, Family::Route, Family::Env] {
        for id in ids(&before, family) {
            assert!(ids(&after, family).contains(&id), "{id} was renamed");
        }
    }
}

#[test]
fn two_binaries_two_scripts_and_two_routers_stay_distinct() {
    let ts = Repo::new(
        "two-binaries",
        &[
            (
                "package.json",
                r#"{"name":"t","version":"1.0.0","bin":{"a":"src/a.ts","b":"src/b.ts"}}"#,
            ),
            (
                "src/a.ts",
                "import { Command } from 'commander'
const p = new Command()
p.command('run').option('--fast')
",
            ),
            (
                "src/b.ts",
                "import { Command } from 'commander'
const p = new Command()
p.command('run').option('--fast')
",
            ),
        ],
    );
    let ledger = ts.ledger();
    assert_eq!(
        ids(&ledger, Family::Command),
        ["command:src/a.ts#run", "command:src/b.ts#run"]
    );
    assert_eq!(
        ids(&ledger, Family::Flag),
        ["flag:src/a.ts#run/--fast", "flag:src/b.ts#run/--fast"]
    );

    let py = Repo::new(
        "two-scripts",
        &[
            (
                "pyproject.toml",
                "[project]
name = \"t\"
version = \"1.0.0\"
[project.scripts]
a = \"t.a:main\"
b = \"t.b:main\"
",
            ),
            ("t/__init__.py", ""),
            (
                "t/a.py",
                "import argparse
p = argparse.ArgumentParser()
s = p.add_subparsers()
r = s.add_parser('run')
r.add_argument('--fast')
",
            ),
            (
                "t/b.py",
                "import argparse
p = argparse.ArgumentParser()
s = p.add_subparsers()
r = s.add_parser('run')
r.add_argument('--fast')
",
            ),
        ],
    );
    let ledger = py.ledger();
    assert_eq!(
        ids(&ledger, Family::Command),
        ["command:t/a.py#run", "command:t/b.py#run"]
    );

    let routers = Repo::new(
        "two-routers",
        &[
            ("package.json", PACKAGE),
            (
                "src/users.ts",
                "import express from 'express'
const r = express.Router()
r.get('/', list)
function list() {}
",
            ),
            (
                "src/items.ts",
                "import express from 'express'
const r = express.Router()
r.get('/', list)
function list() {}
",
            ),
        ],
    );
    let ledger = routers.ledger();
    assert_eq!(
        ids(&ledger, Family::Route),
        ["route:src/items.ts#GET /", "route:src/users.ts#GET /"]
    );
}

#[test]
fn two_declarations_of_one_name_in_a_file_are_two_obligations() {
    let repo = Repo::new(
        "same-name-twice",
        &[
            ("package.json", PACKAGE),
            (
                "src/cli.ts",
                "import { Command } from 'commander'
const p = new Command()
p.command('run')
p.command('run')
",
            ),
        ],
    );
    assert_eq!(
        ids(&repo.ledger(), Family::Command),
        ["command:src/cli.ts#run", "command:src/cli.ts#run~2"]
    );
}

#[test]
fn a_parse_failure_in_one_file_does_not_hide_what_a_detector_found_elsewhere() {
    let repo = Repo::new(
        "detector-and-broken",
        &[
            ("package.json", PACKAGE),
            ("src/ok.ts", "export const ok = 1\n"),
            ("src/bad.ts", "export const = ;\n"),
        ],
    );
    let ledger = obligations::ledger_with(&repo.0, None, &fake).unwrap();
    assert_eq!(ids(&ledger, Family::Env), ["env:TOKEN"]);
    assert_all_families_open(&ledger);
}

#[test]
fn every_throw_of_every_file_is_an_error_path_with_its_owner() {
    let repo = Repo::new(
        "ts-errors",
        &[
            ("package.json", PACKAGE),
            (
                "src/e.ts",
                "const wrap = () => { throw new Error('in arrow') };\n\
                 function helper() { throw new TypeError('helper') }\n\
                 export function outer() {\n\
                 \x20 function inner() { throw new Error('inner') }\n\
                 \x20 try { inner() } catch (e) { throw e }\n\
                 }\n\
                 export class K { m() { throw new Error('m') } static s = () => { throw new Error('s') } }\n\
                 export const o = { method() { throw new Error('om') } };\n\
                 export function twice(x: number) {\n\
                 \x20 if (x) throw new Error('same')\n\
                 \x20 if (!x) throw new Error('same')\n\
                 }\n\
                 throw new Error('top')\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    assert_eq!(
        ids(&ledger, Family::ErrorPath),
        [
            "error:src/e.ts#(module):throw new Error('top')",
            "error:src/e.ts#K.m:throw new Error('m')",
            "error:src/e.ts#K.s:throw new Error('s')",
            "error:src/e.ts#helper:throw new TypeError('helper')",
            "error:src/e.ts#inner:throw new Error('inner')",
            "error:src/e.ts#method:throw new Error('om')",
            "error:src/e.ts#outer:throw e",
            "error:src/e.ts#twice:throw new Error('same')",
            "error:src/e.ts#twice:throw new Error('same')~2",
            "error:src/e.ts#wrap:throw new Error('in arrow')",
        ]
    );
    assert_eq!(
        report(&ledger, Family::ErrorPath).completeness,
        Completeness::Partial
    );
    assert_eq!(report(&ledger, Family::ErrorPath).detectors, ["oxc-throw"]);
}

#[test]
fn every_raise_of_every_python_file_is_an_error_path_with_its_owner() {
    let repo = Repo::new(
        "py-errors",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"p\"\nversion = \"1\"\n",
            ),
            (
                "m.py",
                "def a():\n    raise ValueError('x')\n\n\
                 class C:\n    def m(self):\n        def inner():\n            raise KeyError\n        raise\n\n\
                 def twice(x):\n    if x:\n        raise OSError('same')\n    raise OSError('same')\n\n\
                 raise SystemExit(1)\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    assert_eq!(
        ids(&ledger, Family::ErrorPath),
        [
            "error:m.py#(module):raise SystemExit(1)",
            "error:m.py#C.m:raise",
            "error:m.py#a:raise ValueError('x')",
            "error:m.py#inner:raise KeyError",
            "error:m.py#twice:raise OSError('same')",
            "error:m.py#twice:raise OSError('same')~2",
        ]
    );
    assert_eq!(
        report(&ledger, Family::ErrorPath).detectors,
        ["tree-sitter-raise"]
    );
}

#[test]
fn the_languages_read_without_a_tree_are_partial_for_error_paths_and_exports() {
    for lang in [
        "go",
        "java",
        "ruby",
        "php",
        "kotlin",
        "csharp",
        "powershell-module",
    ] {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(lang);
        let ledger = obligations::ledger(&dir, None).unwrap();
        let export = report(&ledger, Family::Export);
        assert_eq!(export.completeness, Completeness::Partial, "{lang}");
        assert!(
            export.reason.as_deref().unwrap().contains("not listed"),
            "{lang}"
        );
        let errors = report(&ledger, Family::ErrorPath);
        assert!(
            matches!(
                errors.completeness,
                Completeness::Partial | Completeness::Unknown
            ),
            "{lang}"
        );
    }
}

/// The ledger certifies nothing it cannot prove: on every fixture, with or without sites it could
/// not enumerate, only `export` may read `complete`, and a surface family nothing unknown was
/// seen in says so and asks for a person.
#[test]
fn no_fixture_has_a_surface_family_the_ledger_calls_complete() {
    let fixtures = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut seen = 0;
    let mut unproven = 0;
    for entry in std::fs::read_dir(&fixtures).unwrap() {
        let dir = entry.unwrap().path();
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        if !name.starts_with("obligations-") {
            continue;
        }
        seen += 1;
        let ledger = obligations::ledger(&dir, None).unwrap();
        let text = obligations::text(&ledger);
        let mut waiting = Vec::new();
        for f in &ledger.families {
            if f.family != Family::Export {
                assert_ne!(
                    f.completeness,
                    Completeness::Complete,
                    "{name} {:?}",
                    f.family
                );
            }
            if f.completeness.needs_attestation() {
                assert!(!f.completeness.is_open());
                assert!(f.reason.is_some(), "{name} {:?}", f.family);
                waiting.push(f.family.label());
            }
        }
        unproven += waiting.len();
        let asked = text.contains("a person attests them");
        assert_eq!(asked, !waiting.is_empty(), "{name}: {text}");
        if asked {
            let line = format!(
                "{} rest on what the detectors recognise",
                waiting.join(", ")
            );
            assert!(text.contains(&line), "{name}: {text}");
        }
    }
    assert!(seen >= 9, "{seen} fixtures");
    assert!(unproven > 0);
}
