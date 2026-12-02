//! The Python forms that a third review found lost in silence: each tracked object (environment,
//! parser, click group, typer application, settings class) that leaves the file or enters it
//! without being consumed by a recognised form leaves a site.

use std::path::PathBuf;

use rust_anything::obligations::{self, Completeness, Family, Ledger};

/// A throwaway repository containing `files`, removed at the end of the test.
struct Repo(PathBuf);

impl Repo {
    fn new(tag: &str, files: &[(&str, &str)]) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "rust-anything-py-leaks-{}-{tag}",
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
    let mut ids: Vec<&str> = ledger
        .obligations
        .iter()
        .filter(|o| o.family == family)
        .map(|o| o.id.as_str())
        .collect();
    ids.sort_unstable();
    ids
}

fn completeness(ledger: &Ledger, family: Family) -> Completeness {
    ledger
        .families
        .iter()
        .find(|f| f.family == family)
        .unwrap()
        .completeness
}

fn sites(ledger: &Ledger, family: Family) -> Vec<(&str, &str)> {
    ledger
        .unresolved
        .iter()
        .filter(|u| u.family == family)
        .map(|u| (u.site.as_str(), u.reason.as_str()))
        .collect()
}

const PYPROJECT: &str = "[project]\nname = \"app\"\nversion = \"0.1\"\n";

fn package(tag: &str, files: &[(&str, &str)]) -> Repo {
    let mut all = vec![("pyproject.toml", PYPROJECT), ("app/__init__.py", "")];
    all.extend_from_slice(files);
    Repo::new(tag, &all)
}

#[test]
fn a_settings_class_inheriting_an_imported_settings_class_is_a_site() {
    let repo = package(
        "a5-inherit",
        &[
            (
                "app/base.py",
                "from pydantic_settings import BaseSettings\n\
                 class AppSettings(BaseSettings):\n\
                 \x20   debug: bool = False\n",
            ),
            (
                "app/prod.py",
                "from .base import AppSettings\n\
                 \n\
                 \n\
                 class ProdSettings(AppSettings):\n\
                 \x20   sentry_dsn: str = \"\"\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    assert_eq!(ids(&ledger, Family::Env), ["env:DEBUG"]);
    assert_eq!(completeness(&ledger, Family::Env), Completeness::Partial);
    assert_eq!(
        sites(&ledger, Family::Env),
        [(
            "app/prod.py:4",
            "settings class inherits from imported AppSettings; its fields are not followed"
        )]
    );
}

#[test]
fn nested_settings_and_case_sensitive_names_are_named_as_pydantic_reads_them() {
    let source = "\
from pydantic import BaseModel
from pydantic_settings import BaseSettings, SettingsConfigDict
class Db(BaseModel):
    host: str = \"x\"
    port: int = 5432
class Settings(BaseSettings):
    model_config = SettingsConfigDict(env_nested_delimiter=\"__\", case_sensitive=True)
    db: Db = Db()
    apiKey: str = \"\"
class Loose(BaseSettings):
    model_config = SettingsConfigDict(env_prefix=\"L_\", env_nested_delimiter=\"__\")
    db: Db = Db()
";
    let repo = package("a5-nested", &[("app/settings.py", source)]);
    let ledger = repo.ledger();
    assert_eq!(
        ids(&ledger, Family::Env),
        [
            "env:L_DB",
            "env:L_DB__HOST",
            "env:L_DB__PORT",
            "env:apiKey",
            "env:db",
            "env:db__host",
            "env:db__port",
        ]
    );
    assert_eq!(completeness(&ledger, Family::Env), Completeness::Enumerated);
}

#[test]
fn byte_environments_and_the_posix_module_are_the_environment() {
    let source = "\
import os
import posix
def f():
    return os.environb[b\"BYTES\"]
def g():
    return posix.environ[b\"POSIX\"]
def h():
    return os.getenvb(b\"GETB\")
def k(name):
    return os.environb[name]
";
    let repo = package("a9-bytes", &[("app/main.py", source)]);
    let ledger = repo.ledger();
    assert_eq!(
        ids(&ledger, Family::Env),
        ["env:BYTES", "env:GETB", "env:POSIX"]
    );
    assert_eq!(
        sites(&ledger, Family::Env),
        [(
            "app/main.py:10",
            "environment variable name is not a string literal"
        )]
    );
}

#[test]
fn parse_known_args_leaves_undeclared_arguments_to_the_program() {
    let source = "\
import argparse
def main():
    p = argparse.ArgumentParser()
    p.add_argument(\"--known\")
    args, rest = p.parse_known_args()
    if \"--magic\" in rest:
        print(\"m\")
if __name__ == \"__main__\":
    main()
";
    let repo = package("a6-known", &[("app/cli.py", source)]);
    let ledger = repo.ledger();
    assert_eq!(ids(&ledger, Family::Flag), ["flag:app/cli.py#--known"]);
    assert_eq!(completeness(&ledger, Family::Flag), Completeness::Partial);
    assert_eq!(
        sites(&ledger, Family::Flag),
        [(
            "app/cli.py:5",
            "parse_known_args leaves arguments it does not declare to the program"
        )]
    );
}

#[test]
fn parent_parsers_give_their_flags_to_every_parser_that_inherits_them() {
    let source = "\
import argparse
PARENT = argparse.ArgumentParser(add_help=False)
PARENT.add_argument(\"--shared\")
def main():
    p = argparse.ArgumentParser(parents=[PARENT])
    p.add_argument(\"--known\")
    sub = p.add_subparsers()
    s = sub.add_parser(\"run\", parents=[PARENT], aliases=[\"r\"])
    s.add_argument(\"target\", nargs=\"?\")
    p.parse_args()
if __name__ == \"__main__\":
    main()
";
    let repo = package("a8-parents", &[("app/cli.py", source)]);
    let ledger = repo.ledger();
    assert_eq!(
        ids(&ledger, Family::Flag),
        [
            "flag:app/cli.py#--known",
            "flag:app/cli.py#--shared",
            "flag:app/cli.py#run/--shared",
            "flag:app/cli.py#run/[target]",
        ]
    );
    assert_eq!(
        completeness(&ledger, Family::Flag),
        Completeness::Enumerated
    );
    // A parser that only serves as the parent of a subcommand gives nothing at the root.
    let only_sub = "\
import argparse
PARENT = argparse.ArgumentParser(add_help=False)
PARENT.add_argument(\"--shared\")
p = argparse.ArgumentParser()
sub = p.add_subparsers()
sub.add_parser(\"run\", parents=[PARENT])
p.parse_args()
";
    let repo = package("a8-only-sub", &[("app/cli.py", only_sub)]);
    let ledger = repo.ledger();
    assert_eq!(ids(&ledger, Family::Flag), ["flag:app/cli.py#run/--shared"]);
    // Parents that come from elsewhere: a site.
    let foreign = "\
import argparse
from .common import COMMON
p = argparse.ArgumentParser(parents=[COMMON])
p.add_argument(\"--known\")
p.parse_args()
";
    let repo = package("a8-foreign", &[("app/cli.py", foreign)]);
    let ledger = repo.ledger();
    assert_eq!(completeness(&ledger, Family::Flag), Completeness::Partial);
    // `app/common.py` does not exist: the relative import without a file is a site on its own (a
    // compiled or generated module may hide there), in addition to the one for the parents.
    assert_eq!(
        sites(&ledger, Family::Flag),
        [
            (
                "app/cli.py:2",
                "import \".common\" is not followed: no file of the repository backs it \
                 (a compiled or generated module?)"
            ),
            (
                "app/cli.py:3",
                "parent parsers are not all created in this file; the flags they give are not enumerated"
            )
        ]
    );
}

#[test]
fn a_typer_app_mounted_from_another_file_is_not_the_program() {
    let repo = package(
        "b2-typer",
        &[
            (
                "app/cli.py",
                "import typer\n\
                 from .users import app as users_app\n\
                 app = typer.Typer()\n\
                 app.add_typer(users_app, name=\"users\")\n\
                 @app.command()\n\
                 def hello(name: str):\n\
                 \x20   pass\n\
                 if __name__ == \"__main__\":\n\
                 \x20   app()\n",
            ),
            (
                "app/users.py",
                "import typer\n\
                 app = typer.Typer()\n\
                 @app.command()\n\
                 def create(email: str, admin: bool = typer.Option(False, \"--admin\")):\n\
                 \x20   pass\n",
            ),
        ],
    );
    let ledger = repo.ledger();
    assert_eq!(
        ids(&ledger, Family::Flag),
        [
            "flag:app/cli.py#hello/<name>",
            "flag:app/users.py#create/--admin",
            "flag:app/users.py#create/<email>",
        ]
    );
    let reason = "typer app app is declared here but run or mounted elsewhere";
    for family in [Family::Command, Family::Flag] {
        assert!(
            sites(&ledger, family).contains(&("app/users.py:2", reason)),
            "{family:?}: {:?}",
            sites(&ledger, family)
        );
        assert!(completeness(&ledger, family).is_open());
    }
}

#[test]
fn a_click_command_attached_nowhere_keeps_its_families_from_complete() {
    let source = "\
import click
@click.command()
@click.option(\"--known\")
def main(known):
    pass
@click.command()
@click.option(\"--orphan\")
def other(orphan):
    pass
if __name__ == \"__main__\":
    main()
";
    let repo = package("b2-click", &[("app/cli.py", source)]);
    let ledger = repo.ledger();
    assert!(ids(&ledger, Family::Command).is_empty());
    assert_eq!(
        ids(&ledger, Family::Flag),
        ["flag:app/cli.py#--known", "flag:app/cli.py#other/--orphan"]
    );
    let reason = "click command other is declared here but attached or run elsewhere";
    for family in [Family::Command, Family::Flag] {
        assert_eq!(sites(&ledger, family), [("app/cli.py:8", reason)]);
        assert!(completeness(&ledger, family).is_open());
    }
}
