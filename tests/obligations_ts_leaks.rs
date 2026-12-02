//! The tracked objects that pass from one file to another, end to end: a commander program
//! exported or passed as a parameter, an exported environment, a command built in one file and
//! attached elsewhere, a client of another package that looks like a route.

use std::path::PathBuf;

use rust_anything::obligations::{self, Completeness, Family, Ledger};

/// A throwaway repository containing `files`, removed at the end of the test.
struct Repo(PathBuf);

impl Repo {
    fn new(tag: &str, files: &[(&str, &str)]) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "rust-anything-ts-leaks-{}-{tag}",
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
    let mut out: Vec<&str> = ledger
        .obligations
        .iter()
        .filter(|o| o.family == family)
        .map(|o| o.id.as_str())
        .collect();
    out.sort_unstable();
    out
}

fn completeness(ledger: &Ledger, family: Family) -> Completeness {
    ledger
        .families
        .iter()
        .find(|f| f.family == family)
        .unwrap()
        .completeness
}

/// The files of the unenumerated sites of a family.
fn site_files(ledger: &Ledger, family: Family) -> Vec<String> {
    let mut out: Vec<String> = ledger
        .unresolved
        .iter()
        .filter(|u| u.family == family)
        .map(|u| u.site.split(':').next().unwrap_or_default().to_string())
        .collect();
    out.sort();
    out.dedup();
    out
}

fn reasons(ledger: &Ledger, family: Family) -> Vec<&str> {
    ledger
        .unresolved
        .iter()
        .filter(|u| u.family == family)
        .map(|u| u.reason.as_str())
        .collect()
}

const PACKAGE: &str = r#"{"name":"t","version":"1.0.0","type":"module"}"#;

#[test]
fn an_exported_program_is_named_in_the_file_that_extends_it_and_flagged_on_both_sides() {
    let repo = Repo::new(
        "exported-program",
        &[
            ("package.json", PACKAGE),
            (
                "src/program.js",
                "import { Command } from \"commander\";\n\
                 export const program = new Command();\n\
                 program.option(\"--root-flag\");\n",
            ),
            (
                "src/cli.js",
                "import { program } from \"./program.js\";\n\
                 program.command(\"build\").option(\"--watch\");\n\
                 program.parse();\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    assert_eq!(ids(&ledger, Family::Command), ["command:src/cli.js#build"]);
    assert_eq!(
        ids(&ledger, Family::Flag),
        [
            "flag:src/cli.js#build/--watch",
            "flag:src/program.js#--root-flag"
        ]
    );
    for family in [Family::Command, Family::Flag] {
        assert_eq!(
            site_files(&ledger, family),
            ["src/cli.js", "src/program.js"],
            "{family:?}"
        );
        assert!(completeness(&ledger, family).is_open());
    }
}

#[test]
fn a_program_passed_to_a_register_function_is_named_where_it_is_extended() {
    let repo = Repo::new(
        "register",
        &[
            ("package.json", PACKAGE),
            (
                "src/cli.js",
                "import { Command } from \"commander\";\n\
                 import { register } from \"./sub.js\";\n\
                 const program = new Command();\n\
                 register(program);\n\
                 program.parse();\n",
            ),
            (
                "src/sub.js",
                "export function register(p) {\n  p.command(\"deploy\").option(\"--force\");\n}\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    assert_eq!(ids(&ledger, Family::Command), ["command:src/sub.js#deploy"]);
    assert_eq!(
        ids(&ledger, Family::Flag),
        ["flag:src/sub.js#deploy/--force"]
    );
    for family in [Family::Command, Family::Flag] {
        assert_eq!(
            site_files(&ledger, family),
            ["src/cli.js", "src/sub.js"],
            "{family:?}"
        );
        assert!(completeness(&ledger, family).is_open());
    }
}

#[test]
fn an_exported_environment_is_a_site_where_it_is_exported_and_nothing_is_invented_elsewhere() {
    let repo = Repo::new(
        "exported-env",
        &[
            ("package.json", PACKAGE),
            ("src/config.js", "export const env = process.env;\n"),
            ("src/alias.js", "const e = process.env;\nexport { e };\n"),
            (
                "src/main.js",
                "import { env } from \"./config.js\";\nimport { e } from \"./alias.js\";\n\
                 console.log(env.CROSS_FILE, e.OTHER);\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    assert!(ids(&ledger, Family::Env).is_empty());
    assert_eq!(
        site_files(&ledger, Family::Env),
        ["src/alias.js", "src/config.js"]
    );
    assert!(completeness(&ledger, Family::Env).is_open());
}

#[test]
fn process_handed_to_another_module_keeps_env_command_and_flag_open() {
    let repo = Repo::new(
        "process-leak",
        &[
            ("package.json", PACKAGE),
            (
                "src/main.js",
                "import { boot } from \"./boot.js\";\nboot(process);\n",
            ),
            (
                "src/boot.js",
                "export function boot(p) { return p.env.HIDDEN + p.argv[2]; }\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    for family in [Family::Env, Family::Command, Family::Flag] {
        assert_eq!(site_files(&ledger, family), ["src/main.js"], "{family:?}");
        assert!(completeness(&ledger, family).is_open());
    }
}

#[test]
fn a_named_command_built_in_one_file_and_attached_in_another_scopes_its_flags() {
    let repo = Repo::new(
        "detached",
        &[
            ("package.json", PACKAGE),
            (
                "src/sub.js",
                "import { Command } from \"commander\";\n\
                 export function makeSub() {\n  return new Command(\"sub\").option(\"--deep\");\n}\n",
            ),
            (
                "src/cli.js",
                "import { Command } from \"commander\";\n\
                 import { makeSub } from \"./sub.js\";\n\
                 const program = new Command();\n\
                 program.addCommand(makeSub());\n\
                 program.parse();\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    assert!(ids(&ledger, Family::Command).is_empty());
    assert_eq!(ids(&ledger, Family::Flag), ["flag:src/sub.js#sub/--deep"]);
    assert!(
        reasons(&ledger, Family::Command).iter().any(
            |r| r.starts_with("command sub is declared here but attached elsewhere or nowhere")
        )
    );
    assert!(completeness(&ledger, Family::Command).is_open());
    assert!(completeness(&ledger, Family::Flag).is_open());
}

#[test]
fn a_client_from_another_package_is_never_a_route() {
    let repo = Repo::new(
        "memjs",
        &[
            ("package.json", PACKAGE),
            (
                "src/client.js",
                "import memjs from \"memjs\";\n\
                 export function fetchUser(client, id) {\n\
                 \x20 client.get(\"/users/\" + id, (err, v) => v);\n\
                 \x20 client.get(\"/cache\", (err, v) => v);\n\
                 }\n\
                 export const shared = memjs.createClient();\n\
                 shared.get(\"/session\", (err, v) => v);\n",
            ),
            (
                "src/api.js",
                "import axios from \"axios\";\nexport const load = () => axios.get(\"/api\");\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    assert!(ids(&ledger, Family::Route).is_empty());
    assert_eq!(site_files(&ledger, Family::Route), ["src/client.js"]);
    // The computed path (`"/users/" + id`) may be a route: it stays a site, like the two literal
    // paths. The fourth is the `memjs` package itself, which the detector cannot classify.
    let reasons = reasons(&ledger, Family::Route);
    assert_eq!(reasons.len(), 4, "{reasons:#?}");
    assert!(
        reasons
            .iter()
            .any(|r| r.starts_with("package memjs is not one rust-anything knows")),
        "{reasons:#?}"
    );
    assert!(completeness(&ledger, Family::Route).is_open());
}
