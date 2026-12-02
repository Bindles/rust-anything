//! The surface read by the detectors, end to end: the forms that a review found lost in silence
//! (environment aliases, argv read next to a parser, a router coming from another module, routing
//! by files or by hand, libraries without a detector).

use std::path::PathBuf;

use rust_anything::obligations::{self, Completeness, Family, Ledger};

/// A throwaway repository containing `files`, removed at the end of the test.
struct Repo(PathBuf);

impl Repo {
    fn new(tag: &str, files: &[(&str, &str)]) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "rust-anything-surface-{}-{tag}",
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

fn completeness(ledger: &Ledger, family: Family) -> Completeness {
    ledger
        .families
        .iter()
        .find(|f| f.family == family)
        .unwrap()
        .completeness
}

/// The unenumerated sites of a family: (file:line, reason).
fn sites(ledger: &Ledger, family: Family) -> Vec<(&str, &str)> {
    ledger
        .unresolved
        .iter()
        .filter(|u| u.family == family)
        .map(|u| (u.site.as_str(), u.reason.as_str()))
        .collect()
}

const PACKAGE: &str = r#"{"name":"t","version":"1.0.0"}"#;

#[test]
fn the_environment_is_read_through_every_way_of_reaching_process_env() {
    let repo = Repo::new(
        "env-forms",
        &[
            ("package.json", PACKAGE),
            (
                "src/a.ts",
                "const { env } = process;\nexport const port = env.PORT;\n",
            ),
            (
                "src/b.ts",
                "import { env } from 'node:process';\nexport const host = env.HOST;\n",
            ),
            (
                "src/c.ts",
                "import proc from 'process';\nexport const mode = proc.env.MODE;\n",
            ),
            (
                "src/d.ts",
                "const e = process.env;\nexport function region() { return e.REGION; }\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    assert_eq!(
        ids(&ledger, Family::Env),
        ["env:HOST", "env:MODE", "env:PORT", "env:REGION"]
    );
    assert_eq!(completeness(&ledger, Family::Env), Completeness::Enumerated);
}

#[test]
fn an_environment_library_without_a_detector_keeps_the_family_from_complete() {
    let repo = Repo::new(
        "env-lib",
        &[
            ("package.json", PACKAGE),
            (
                "src/config.ts",
                "import { cleanEnv, str } from 'envalid';\n\
                 export const config = cleanEnv(process.env, { API_KEY: str() });\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    assert!(completeness(&ledger, Family::Env).is_open());
    let reasons: Vec<&str> = sites(&ledger, Family::Env)
        .into_iter()
        .map(|(_, r)| r)
        .collect();
    assert!(
        reasons.contains(&"environment is read through envalid, which has no detector"),
        "{reasons:?}"
    );
}

#[test]
fn argv_read_by_hand_next_to_a_parser_keeps_commands_and_flags_from_complete() {
    let repo = Repo::new(
        "argv-parser",
        &[
            ("package.json", PACKAGE),
            (
                "src/cli.ts",
                "import { Command } from 'commander';\n\
                 if (process.argv[2] === 'doctor') { console.log('ok'); }\n\
                 const program = new Command();\n\
                 program.command('build').option('--out <dir>');\n\
                 program.parse(process.argv);\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    assert_eq!(ids(&ledger, Family::Command), ["command:src/cli.ts#build"]);
    assert_eq!(ids(&ledger, Family::Flag), ["flag:src/cli.ts#build/--out"]);
    for family in [Family::Command, Family::Flag] {
        assert_eq!(
            completeness(&ledger, family),
            Completeness::Partial,
            "{family:?}"
        );
        // The read on line 2 is a site; `program.parse(process.argv)` is not one.
        assert_eq!(
            sites(&ledger, family),
            [("src/cli.ts:2", "process.argv is read directly")],
            "{family:?}"
        );
    }
}

#[test]
fn a_route_on_a_router_required_from_another_module_is_listed() {
    let repo = Repo::new(
        "router-module",
        &[
            ("package.json", PACKAGE),
            (
                "src/router.js",
                "const express = require('express');\nmodule.exports = express.Router();\n",
            ),
            (
                "src/routes.js",
                "const router = require('./router');\n\
                 router.delete('/items/:id', (req, res) => res.end());\n",
            ),
            (
                "src/app.js",
                "const express = require('express');\n\
                 const app = express();\n\
                 require('./routes');\n\
                 app.get('/health', (req, res) => res.end());\n\
                 app.use(require('./router'));\n\
                 app.listen(3000);\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    assert_eq!(
        ids(&ledger, Family::Route),
        [
            "route:src/app.js#GET /health",
            "route:src/routes.js#DELETE /items/:id",
        ]
    );
}

#[test]
fn a_file_based_route_is_a_site_and_the_family_applies() {
    let repo = Repo::new(
        "file-route",
        &[
            ("package.json", PACKAGE),
            (
                "app/api/users/route.ts",
                "export async function GET() { return Response.json([]); }\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    assert!(ids(&ledger, Family::Route).is_empty());
    assert_eq!(completeness(&ledger, Family::Route), Completeness::Unknown);
    let routes = sites(&ledger, Family::Route);
    assert_eq!(routes.len(), 1, "{routes:?}");
    assert_eq!(routes[0].0, "app/api/users/route.ts:1");
    assert!(routes[0].1.starts_with("file-based route ("), "{routes:?}");
}

#[test]
fn a_path_matched_by_hand_in_a_middleware_is_a_site() {
    let repo = Repo::new(
        "koa-manual",
        &[
            ("package.json", PACKAGE),
            (
                "src/server.js",
                "const Koa = require('koa');\n\
                 const app = new Koa();\n\
                 app.use((ctx) => {\n\
                 \x20 if (ctx.path === '/ping') ctx.body = 'pong';\n\
                 });\n\
                 app.listen(3000);\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    assert!(completeness(&ledger, Family::Route).is_open());
    assert!(
        sites(&ledger, Family::Route).contains(&("src/server.js:4", "the path is matched by hand")),
        "{:?}",
        sites(&ledger, Family::Route)
    );
}

#[test]
fn a_ui_component_of_a_file_routed_framework_is_not_a_route_site() {
    let repo = Repo::new(
        "next-ui",
        &[
            ("package.json", PACKAGE),
            // A file that is read (component `.tsx` files are not) outside any convention.
            (
                "src/links.ts",
                "import Link from 'next/link';\nexport const HomeLink = Link;\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    assert!(
        sites(&ledger, Family::Route).is_empty(),
        "{:?}",
        sites(&ledger, Family::Route)
    );
}

const PYPROJECT: &str = "[project]\nname = \"tool\"\nversion = \"1.0.0\"\ndependencies = []\n";

#[test]
fn python_argv_read_next_to_argparse_keeps_commands_and_flags_from_complete() {
    let repo = Repo::new(
        "py-argv-parser",
        &[
            ("pyproject.toml", PYPROJECT),
            ("tool/__init__.py", ""),
            (
                "tool/cli.py",
                "import argparse\n\
                 import sys\n\
                 \n\
                 if \"doctor\" in sys.argv:\n\
                 \x20   print(\"ok\")\n\
                 parser = argparse.ArgumentParser()\n\
                 parser.add_argument(\"path\")\n\
                 parser.add_argument(\"--out\")\n\
                 parser.parse_args()\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    // The positional carries its angle brackets, as on the TypeScript side.
    assert_eq!(
        ids(&ledger, Family::Flag),
        ["flag:tool/cli.py#--out", "flag:tool/cli.py#<path>"]
    );
    assert_eq!(completeness(&ledger, Family::Flag), Completeness::Partial);
    assert!(completeness(&ledger, Family::Command).is_open());
    for family in [Family::Command, Family::Flag] {
        assert_eq!(
            sites(&ledger, family),
            [("tool/cli.py:4", "sys.argv is read directly")],
            "{family:?}"
        );
    }
}

#[test]
fn argv_handed_to_the_python_parser_is_not_a_site() {
    let repo = Repo::new(
        "py-argv-passed",
        &[
            ("pyproject.toml", PYPROJECT),
            ("tool/__init__.py", ""),
            (
                "tool/cli.py",
                "import argparse\n\
                 import sys\n\
                 \n\
                 parser = argparse.ArgumentParser()\n\
                 parser.add_argument(\"--out\")\n\
                 parser.parse_args(sys.argv[1:])\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    assert_eq!(ids(&ledger, Family::Flag), ["flag:tool/cli.py#--out"]);
    assert_eq!(
        completeness(&ledger, Family::Flag),
        Completeness::Enumerated
    );
    assert!(
        sites(&ledger, Family::Flag).is_empty(),
        "{:?}",
        sites(&ledger, Family::Flag)
    );
}

#[test]
fn a_click_command_nobody_attaches_or_calls_scopes_its_flags_and_is_no_command() {
    let repo = Repo::new(
        "py-click-lone",
        &[
            ("pyproject.toml", PYPROJECT),
            ("tool/__init__.py", ""),
            (
                "tool/cmds.py",
                "import click\n\
                 \n\
                 \n\
                 @click.command()\n\
                 @click.option(\"--level\")\n\
                 def first(level):\n\
                 \x20   click.echo(level)\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    // Nothing says that `first` is a subcommand: naming it would be a false obligation.
    assert!(
        ids(&ledger, Family::Command).is_empty(),
        "{:?}",
        ids(&ledger, Family::Command)
    );
    assert_eq!(
        ids(&ledger, Family::Flag),
        ["flag:tool/cmds.py#first/--level"]
    );
}

#[test]
fn a_click_command_called_in_its_file_is_the_program() {
    let repo = Repo::new(
        "py-click-root",
        &[
            ("pyproject.toml", PYPROJECT),
            ("tool/__init__.py", ""),
            (
                "tool/main.py",
                "import click\n\
                 \n\
                 \n\
                 @click.command()\n\
                 @click.option(\"--level\")\n\
                 def main(level):\n\
                 \x20   click.echo(level)\n\
                 \n\
                 \n\
                 if __name__ == \"__main__\":\n\
                 \x20   main()\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    assert!(ids(&ledger, Family::Command).is_empty());
    assert_eq!(ids(&ledger, Family::Flag), ["flag:tool/main.py#--level"]);
    assert_eq!(
        completeness(&ledger, Family::Flag),
        Completeness::Enumerated
    );
}

#[test]
fn a_python_path_matched_by_hand_is_a_site() {
    let repo = Repo::new(
        "py-hand-route",
        &[
            ("pyproject.toml", PYPROJECT),
            (
                "server.py",
                "from http.server import BaseHTTPRequestHandler, HTTPServer\n\
                 \n\
                 \n\
                 class Handler(BaseHTTPRequestHandler):\n\
                 \x20   def do_GET(self):\n\
                 \x20       if self.path == \"/ping\":\n\
                 \x20           self.send_response(200)\n\
                 \n\
                 \n\
                 HTTPServer((\"\", 8000), Handler).serve_forever()\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    assert!(ids(&ledger, Family::Route).is_empty());
    assert_eq!(completeness(&ledger, Family::Route), Completeness::Unknown);
    assert!(
        sites(&ledger, Family::Route).contains(&("server.py:6", "the path is matched by hand")),
        "{:?}",
        sites(&ledger, Family::Route)
    );
}

#[test]
fn a_python_environment_library_names_its_variables() {
    let repo = Repo::new(
        "py-decouple",
        &[
            ("pyproject.toml", PYPROJECT),
            ("tool/__init__.py", ""),
            (
                "tool/settings.py",
                "from decouple import config\n\
                 \n\
                 SECRET = config(\"SECRET_KEY\")\n\
                 DEBUG = config(\"DEBUG\", default=False, cast=bool)\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    assert_eq!(ids(&ledger, Family::Env), ["env:DEBUG", "env:SECRET_KEY"]);
}
