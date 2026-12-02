//! Rules of the Python detector, on small snippets of code.

use super::surface;
use crate::obligations::Family;
use crate::obligations::surface::Surface;

fn run(source: &str) -> Surface {
    surface("app.py", source)
}

/// The items found for a family, `scope/name`, sorted.
fn found(source: &str, family: Family) -> Vec<String> {
    let mut out: Vec<String> = run(source)
        .found
        .into_iter()
        .filter(|f| f.family == family)
        .map(|f| match f.scope {
            Some(scope) => format!("{scope}/{}", f.name),
            None => f.name,
        })
        .collect();
    out.sort();
    out
}

/// The reasons of the unenumerated sites of a family, sorted.
fn unresolved(source: &str, family: Family) -> Vec<String> {
    let mut out: Vec<String> = run(source)
        .unresolved
        .into_iter()
        .filter(|u| u.family == family)
        .map(|u| u.reason)
        .collect();
    out.sort();
    out
}

fn detail(source: &str, family: Family, name: &str) -> Option<String> {
    run(source)
        .found
        .into_iter()
        .find(|f| f.family == family && f.name == name)
        .and_then(|f| f.detail)
}

fn none() -> Vec<String> {
    Vec::new()
}

// ---- environment -------------------------------------------------------------------------------

#[test]
fn flask_config_from_envvar_names_its_variable() {
    let source = "\
from flask import Flask
app = Flask(__name__)
app.config.from_envvar('APP_SETTINGS')
app.config.from_envvar(NAME, silent=True)
cfg = app.config
cfg.from_envvar(variable_name='OTHER')
";
    assert_eq!(found(source, Family::Env), ["APP_SETTINGS", "OTHER"]);
    assert_eq!(
        detail(source, Family::Env, "APP_SETTINGS").as_deref(),
        Some("path of a Flask config file (from_envvar)")
    );
    assert_eq!(
        unresolved(source, Family::Env),
        ["environment variable name is not a string literal"]
    );
}

#[test]
fn flask_config_from_prefixed_env_is_a_site_with_its_prefix() {
    let source = "\
from flask import Flask
app = Flask(__name__)
app.config.from_prefixed_env()
app.config.from_prefixed_env('MYAPP')
app.config.from_prefixed_env(prefix=PREFIX)
";
    assert_eq!(found(source, Family::Env), none());
    assert_eq!(
        unresolved(source, Family::Env),
        [
            "Flask reads every environment variable that starts with FLASK_ (from_prefixed_env); they are not enumerated",
            "Flask reads every environment variable that starts with MYAPP_ (from_prefixed_env); they are not enumerated",
            "Flask reads every environment variable under a prefix that is not a literal (PREFIX) (from_prefixed_env); they are not enumerated",
        ]
    );
}

#[test]
fn starlette_config_reads_are_named_with_their_prefix() {
    let source = "\
from starlette.config import Config
def build():
    return plain('LATE')
plain = Config('.env')
config = Config('.env', env_prefix='APP_')
DEBUG = config('DEBUG', cast=bool, default=False)
URL = config.get('DATABASE_URL')
HOST = plain('HOST', str, 'localhost')
DIRECT = Config(env_prefix='X_')('Y')
";
    assert_eq!(
        found(source, Family::Env),
        ["APP_DATABASE_URL", "APP_DEBUG", "HOST", "LATE", "X_Y"]
    );
    assert_eq!(
        detail(source, Family::Env, "APP_DEBUG").as_deref(),
        Some("default False")
    );
    assert_eq!(
        detail(source, Family::Env, "HOST").as_deref(),
        Some("default 'localhost'")
    );
    assert_eq!(unresolved(source, Family::Env), none());
}

#[test]
fn starlette_config_that_cannot_be_named_is_a_site() {
    let source = "\
from starlette.config import Config
import settings
config = Config('.env', env_prefix=settings.PREFIX)
mapped = Config(environ={'A': '1'})
plain = Config()
A = config('A')
B = mapped('B')
C = plain(name)
setup(plain)
";
    assert_eq!(found(source, Family::Env), none());
    assert_eq!(
        unresolved(source, Family::Env),
        [
            "environment variable name is not a string literal",
            "starlette Config plain is passed on; the variables read through it are not enumerated",
            "starlette Config reads its variables under a prefix that is not known (env_prefix=settings.PREFIX); they are not enumerated",
            "starlette Config reads its variables under a prefix that is not known (environ={'A': '1'}); they are not enumerated",
        ]
    );
}

#[test]
fn environment_reads_are_found_through_every_import_form() {
    let source = "\
import os
import os as o
from os import environ, getenv as ge
from os import environ as env
a = os.environ[\"A\"]
b = os.environ.get(\"B\", \"x\")
c = os.getenv(\"C\")
d = os.environ.setdefault(\"D\", \"1\")
e = \"E\" in os.environ
f = o.getenv(\"F\")
g = environ[\"G\"]
h = ge(\"H\")
i = env.get(\"I\")
j = \"J\" not in os.environ
k = os.environ.pop(\"K\", None)
";
    assert_eq!(
        found(source, Family::Env),
        ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K"]
    );
    assert_eq!(unresolved(source, Family::Env), none());
}

#[test]
fn an_environment_read_keeps_its_default_as_detail() {
    let source =
        "import os\nport = int(os.environ.get(\"PORT\", \"8080\"))\nx = os.getenv(\"X\")\n";
    assert_eq!(
        detail(source, Family::Env, "PORT").as_deref(),
        Some("default \"8080\"")
    );
    assert_eq!(detail(source, Family::Env, "X"), None);
}

#[test]
fn environment_names_in_strings_comments_and_other_objects_are_not_reads() {
    let source = "\
import os
# os.getenv(\"COMMENTED\")
\"\"\"os.environ['DOC']\"\"\"
text = 'os.getenv(\"QUOTED\")'
config = {}
v = config.get(\"NOT_ENV\")
w = settings.getenv(\"ALSO_NOT\")
def environ(): pass
y = environ()
";
    assert_eq!(found(source, Family::Env), none());
    assert_eq!(unresolved(source, Family::Env), none());
}

#[test]
fn an_unrelated_getenv_without_the_os_import_is_not_a_read() {
    assert_eq!(found("x = getenv(\"A\")\n", Family::Env), none());
    assert_eq!(
        found("import foo\nx = foo.environ[\"A\"]\n", Family::Env),
        none()
    );
}

#[test]
fn environment_writes_are_not_obligations() {
    let source = "\
import os
os.environ[\"W1\"] = \"1\"
os.environ[\"W2\"] += \"x\"
del os.environ[\"W3\"]
del os.environ[\"W4\"], os.environ[\"W5\"]
os.environ.update({\"W6\": \"1\"})
os.environ.clear()
os.environ = {}
";
    assert_eq!(found(source, Family::Env), none());
    assert_eq!(unresolved(source, Family::Env), none());
}

#[test]
fn a_non_literal_environment_key_is_unresolved() {
    let source = "import os\nk = 'A'\na = os.environ[k]\nb = os.getenv(k)\nc = os.environ.get(k)\nd = k in os.environ\ne = os.getenv(f\"X_{k}\")\n";
    assert_eq!(found(source, Family::Env), none());
    assert_eq!(unresolved(source, Family::Env).len(), 5);
}

#[test]
fn reading_the_whole_environment_is_unresolved() {
    for expression in [
        "dict(os.environ)",
        "list(os.environ)",
        "os.environ.items()",
        "os.environ.keys()",
        "os.environ.copy()",
        "{**os.environ}",
        "os.environ",
        "map(os.environ.get, names)",
    ] {
        let source = format!("import os\nx = {expression}\n");
        assert_eq!(
            unresolved(&source, Family::Env).len(),
            1,
            "{expression}: {:?}",
            run(&source).unresolved
        );
    }
    let looped = "import os\nfor k in os.environ:\n    print(k)\n";
    assert_eq!(unresolved(looped, Family::Env).len(), 1);
    let from_import = "from os import environ\nx = dict(environ)\n";
    assert_eq!(unresolved(from_import, Family::Env).len(), 1);
}

#[test]
fn forwarding_the_environment_to_a_subprocess_is_not_a_read() {
    for call in [
        "subprocess.run(cmd, env=os.environ)",
        "subprocess.run(cmd, env=os.environ.copy())",
        "subprocess.run(cmd, env={**os.environ, \"X\": \"1\"})",
        "subprocess.run(cmd, env=dict(os.environ, X=\"1\"))",
    ] {
        let source = format!("import os, subprocess\n{call}\n");
        assert_eq!(unresolved(&source, Family::Env), none(), "{call}");
    }
    // Copied into a variable first, it is a read of the whole mapping.
    let copied = "import os\nenv = os.environ.copy()\nenv[\"X\"] = \"1\"\n";
    assert_eq!(unresolved(copied, Family::Env).len(), 1);
    // A keyword other than `env` is not forwarding.
    let other = "import os\nf(environment=os.environ)\n";
    assert_eq!(unresolved(other, Family::Env).len(), 1);
}

#[test]
fn pydantic_settings_classes_give_their_fields() {
    let source = "\
from pydantic_settings import BaseSettings
import pydantic

class Settings(BaseSettings):
    port: int = 80

class Legacy(pydantic.BaseSettings):
    host: str = 'x'

class Derived(Settings):
    extra: int = 1

class Plain(object):
    port: int = 1
";
    // The fields of the classes that inherit from `BaseSettings`, even indirectly.
    assert_eq!(found(source, Family::Env), ["EXTRA", "HOST", "PORT"]);
    assert_eq!(unresolved(source, Family::Env), none());
}

// ---- argparse ----------------------------------------------------------------------------------

const ARGPARSE: &str = "\
import argparse

parser = argparse.ArgumentParser(prog='tool')
parser.add_argument('-v', '--verbose', action='store_true')
parser.add_argument('path')
sub = parser.add_subparsers(dest='cmd')
serve = sub.add_parser('serve', aliases=['s', 'run'])
serve.add_argument('-p', '--port', type=int)
serve.add_argument('--host')
build = sub.add_parser('build')
group = build.add_mutually_exclusive_group()
group.add_argument('--fast', action='store_true')
build.add_argument('-q')
";

#[test]
fn argparse_commands_flags_and_scopes() {
    assert_eq!(found(ARGPARSE, Family::Command), ["build", "serve"]);
    assert_eq!(
        found(ARGPARSE, Family::Flag),
        [
            "--verbose",
            "<path>",
            "build/--fast",
            "build/-q",
            "serve/--host",
            "serve/--port"
        ]
    );
    assert_eq!(unresolved(ARGPARSE, Family::Flag), none());
    assert_eq!(unresolved(ARGPARSE, Family::Command), none());
    assert_eq!(
        detail(ARGPARSE, Family::Command, "serve").as_deref(),
        Some("aliases: s, run")
    );
    assert_eq!(
        detail(ARGPARSE, Family::Flag, "--port").as_deref(),
        Some("-p")
    );
    let recognised = run(ARGPARSE).recognised;
    assert!(recognised.contains(&(Family::Command, "argparse".to_string())));
    assert!(recognised.contains(&(Family::Flag, "argparse".to_string())));
}

#[test]
fn argparse_names_resolve_through_aliases_and_from_imports() {
    let source = "\
import argparse as ap
from argparse import ArgumentParser as AP, BooleanOptionalAction
p = ap.ArgumentParser()
p.add_argument('--a')
q = AP()
q.add_argument('--color', action=BooleanOptionalAction)
";
    assert_eq!(found(source, Family::Flag), ["--a", "--color"]);
    let source = "import argparse\np = argparse.ArgumentParser()\np.add_argument('--color', action=argparse.BooleanOptionalAction)\n";
    assert_eq!(
        detail(source, Family::Flag, "--color").as_deref(),
        Some("--no-color")
    );
}

#[test]
fn nested_subparsers_and_chained_calls_keep_their_scope() {
    let source = "\
import argparse
p = argparse.ArgumentParser()
sub = p.add_subparsers()
remote = sub.add_parser('remote')
rsub = remote.add_subparsers()
rsub.add_parser('add').add_argument('--tags')
sub.add_parser('log').add_argument('-n')
";
    assert_eq!(
        found(source, Family::Command),
        ["log", "remote", "remote add"]
    );
    assert_eq!(found(source, Family::Flag), ["log/-n", "remote add/--tags"]);
}

#[test]
fn a_parser_stored_on_self_is_followed() {
    let source = "\
import argparse
class Cli:
    def __init__(self):
        self.parser = argparse.ArgumentParser()
        self.parser.add_argument('--debug')
";
    assert_eq!(found(source, Family::Flag), ["--debug"]);
    assert_eq!(unresolved(source, Family::Flag), none());
}

#[test]
fn flags_added_to_a_parser_parameter_are_global_and_unresolved_once_per_function() {
    let source = "\
import argparse
def common(parser):
    parser.add_argument('--one')
    parser.add_argument('--two')
def other(p):
    p.add_argument('--three')
";
    assert_eq!(found(source, Family::Flag), ["--one", "--three", "--two"]);
    let reasons = unresolved(source, Family::Flag);
    assert_eq!(reasons.len(), 2, "{reasons:?}");
    assert!(reasons[0].contains("passed as a parameter; its command is not known"));
}

#[test]
fn a_command_registered_through_a_subparsers_parameter_is_found() {
    let source = "\
def register(sub):
    p = sub.add_parser('init')
    p.add_argument('--force')
";
    assert_eq!(found(source, Family::Command), ["init"]);
    assert_eq!(found(source, Family::Flag), ["init/--force"]);
}

#[test]
fn non_literal_argparse_names_are_unresolved() {
    let source = "\
import argparse
p = argparse.ArgumentParser()
for name in names:
    p.add_argument(f'--{name}')
p.add_argument(*spec)
sub = p.add_subparsers()
sub.add_parser(command_name)
";
    assert_eq!(found(source, Family::Flag), none());
    assert_eq!(unresolved(source, Family::Flag).len(), 2);
    assert_eq!(unresolved(source, Family::Command).len(), 1);
}

#[test]
fn positional_arguments_are_flags_and_unrelated_add_argument_calls_are_skipped() {
    let source = "\
import argparse
p = argparse.ArgumentParser()
p.add_argument('path', nargs='?')
";
    assert_eq!(found(source, Family::Flag), ["[path]"]);
    assert_eq!(
        detail(source, Family::Flag, "[path]").as_deref(),
        Some("positional")
    );
    assert_eq!(found("x.add_argument('name')\n", Family::Flag), none());
    assert_eq!(unresolved("x.add_argument(name)\n", Family::Flag), none());
}

#[test]
fn a_positional_that_takes_the_rest_of_the_line_is_marked_in_its_detail() {
    let source = "\
import argparse
from argparse import PARSER
p = argparse.ArgumentParser()
p.add_argument('a', nargs=argparse.REMAINDER)
p.add_argument('b', nargs='...')
p.add_argument('c', nargs=PARSER)
p.add_argument('d', nargs='A...')
p.add_argument('e', nargs='*')
p.add_argument('f', nargs='?')
p.add_argument('g', nargs='+')
p.add_argument('h', nargs=2)
p.add_argument('i')
p.add_argument('j', nargs=None)
p.add_argument('k', nargs=argparse.ZERO_OR_MORE)
";
    let marked = |name: &str| detail(source, Family::Flag, name);
    for name in ["[a...]", "[b...]", "<c...>", "<d...>"] {
        assert_eq!(
            marked(name).as_deref(),
            Some("positional remainder"),
            "{name}"
        );
    }
    for name in ["[e...]", "[f]", "<g...>", "<h...>", "<i>", "<j>", "[k...]"] {
        assert_eq!(marked(name).as_deref(), Some("positional"), "{name}");
    }
}

#[test]
fn an_option_that_takes_the_rest_of_the_line_says_so_in_its_detail() {
    let source = "\
import argparse
from argparse import PARSER
N = compute()
p = argparse.ArgumentParser()
p.add_argument('--a', nargs=argparse.REMAINDER)
p.add_argument('-b', '--bee', nargs='...')
p.add_argument('--c', nargs=PARSER)
p.add_argument('--d', nargs='A...')
p.add_argument('--e', nargs=N)
p.add_argument('--f', nargs=argparse.SUPPRESS)
p.add_argument('--g', nargs='*')
p.add_argument('--h', nargs='?')
p.add_argument('--i', nargs='+')
p.add_argument('--j', nargs=2)
p.add_argument('--k')
p.add_argument('--l', nargs=None)
p.add_argument('--m', nargs=argparse.ZERO_OR_MORE)
p.add_argument('--n', action=argparse.BooleanOptionalAction, nargs='...')
";
    let marked = |name: &str| detail(source, Family::Flag, name);
    for name in ["--a", "--c", "--d", "--e", "--f"] {
        assert_eq!(
            marked(name).as_deref(),
            Some("takes the rest of the line"),
            "{name}"
        );
    }
    // Aliases stay first, the segment comes after them.
    assert_eq!(
        marked("--bee").as_deref(),
        Some("-b; takes the rest of the line")
    );
    assert_eq!(
        marked("--n").as_deref(),
        Some("--no-n; takes the rest of the line")
    );
    for name in ["--g", "--h", "--i", "--j", "--k", "--l", "--m"] {
        assert_eq!(marked(name), None, "{name}");
    }
}

#[test]
fn an_option_that_takes_the_rest_of_the_line_keeps_its_mark_through_parents_and_subcommands() {
    let source = "\
import argparse
common = argparse.ArgumentParser(add_help=False)
common.add_argument('--rest', nargs=argparse.REMAINDER)
p = argparse.ArgumentParser()
sub = p.add_subparsers()
build = sub.add_parser('build', parents=[common])
remote = sub.add_parser('remote')
rsub = remote.add_subparsers()
rsub.add_parser('add').add_argument('--tail', nargs='...')
rsub.add_parser('rm').add_argument('--tail', nargs='*')
p.parse_args()
";
    let rest = Some("takes the rest of the line".to_string());
    let marks: Vec<(String, Option<String>)> = run(source)
        .found
        .into_iter()
        .filter(|f| f.family == Family::Flag)
        .map(|f| {
            (
                format!("{}/{}", f.scope.unwrap_or_default(), f.name),
                f.detail,
            )
        })
        .collect();
    let mark = |id: &str| {
        marks
            .iter()
            .find(|(i, _)| i == id)
            .unwrap_or_else(|| panic!("{id} not in {marks:?}"))
            .1
            .clone()
    };
    assert_eq!(mark("build/--rest"), rest);
    assert_eq!(mark("remote add/--tail"), rest);
    assert_eq!(mark("remote rm/--tail"), None);
}

#[test]
fn a_nargs_the_detector_cannot_read_may_take_the_rest_of_the_line() {
    let source = "\
import argparse
N = compute()
p = argparse.ArgumentParser()
p.add_argument('a', nargs=N)
p.add_argument('b', nargs=argparse.SUPPRESS)
";
    assert_eq!(
        detail(source, Family::Flag, "<a>").as_deref(),
        Some("positional remainder")
    );
    assert_eq!(
        detail(source, Family::Flag, "<b>").as_deref(),
        Some("positional remainder")
    );
}

#[test]
fn argparse_text_in_strings_and_comments_is_not_code() {
    let source = "\
import argparse
# parser.add_argument('--commented')
DOC = \"parser.add_argument('--quoted')\"
";
    assert_eq!(found(source, Family::Flag), none());
}

#[test]
fn parse_args_of_sys_argv_in_an_argparse_file_is_not_unresolved() {
    let source =
        "import argparse, sys\np = argparse.ArgumentParser()\nargs = p.parse_args(sys.argv[1:])\n";
    assert_eq!(unresolved(source, Family::Flag), none());
}

// ---- other parsers and sys.argv ---------------------------------------------------------------

#[test]
fn parsers_without_a_detector_are_one_unresolved_site_each() {
    for package in [
        "docopt", "fire", "optparse", "getopt", "cleo", "cement", "plac", "cyclopts", "tap",
    ] {
        let source = format!("import {package}\n");
        let expected = [format!(
            "arguments are parsed by {package}, which has no detector"
        )];
        assert_eq!(unresolved(&source, Family::Flag), expected);
        assert_eq!(unresolved(&source, Family::Command), expected);
    }
    let from = "from optparse import OptionParser\nimport sys\nx = sys.argv\n";
    // The import and the by-hand read of `sys.argv` are two sites.
    assert_eq!(unresolved(from, Family::Flag).len(), 2);
    assert_eq!(unresolved(from, Family::Command).len(), 2);
}

#[test]
fn raw_sys_argv_is_unresolved_when_no_parser_is_imported() {
    let source = "import sys\nname = sys.argv[1]\nother = sys.argv[2]\n";
    assert_eq!(
        unresolved(source, Family::Command),
        ["sys.argv is read directly"]
    );
    assert_eq!(
        unresolved(source, Family::Flag),
        ["sys.argv is read directly"]
    );
    let from = "from sys import argv\nx = argv[1:]\n";
    assert_eq!(
        unresolved(from, Family::Command),
        ["sys.argv is read directly"]
    );
    assert_eq!(
        unresolved(from, Family::Flag),
        ["sys.argv is read directly"]
    );
    let quoted = "x = 'sys.argv'\n# sys.argv\n";
    assert_eq!(unresolved(quoted, Family::Flag), none());
    assert_eq!(unresolved(quoted, Family::Command), none());
}

// ---- click -------------------------------------------------------------------------------------

const CLICK: &str = "\
import click

@click.group()
@click.option('--debug', is_flag=True)
def cli():
    pass

@cli.command()
@click.option('--port', '-p', default=80, envvar='APP_PORT')
@click.option('--shout/--no-shout')
@click.argument('name')
def serve_now(port, shout, name):
    pass

@cli.command('wipe')
@click.option('--force')
def clean():
    pass

@cli.group()
def db():
    pass

@db.command()
@click.option('--dry-run')
def migrate():
    pass

def main():
    cli(obj={})

if __name__ == '__main__':
    main()
";

#[test]
fn click_groups_commands_and_options() {
    assert_eq!(
        found(CLICK, Family::Command),
        ["db", "db migrate", "serve-now", "wipe"]
    );
    assert_eq!(
        found(CLICK, Family::Flag),
        [
            "--debug",
            "db migrate/--dry-run",
            "serve-now/--port",
            "serve-now/--shout",
            "serve-now/<name>",
            "wipe/--force"
        ]
    );
    assert_eq!(found(CLICK, Family::Env), ["APP_PORT"]);
    assert_eq!(unresolved(CLICK, Family::Command), none());
    assert_eq!(unresolved(CLICK, Family::Flag), none());
    assert_eq!(detail(CLICK, Family::Flag, "--port").as_deref(), Some("-p"));
    assert_eq!(
        detail(CLICK, Family::Flag, "--shout").as_deref(),
        Some("--no-shout")
    );
}

#[test]
fn a_click_command_called_in_the_file_is_the_program() {
    for call in ["hello()", "hello(args=['x'])", "hello.main(['x'])"] {
        let source = format!(
            "\
import click

@click.command()
@click.option('--name', '-n')
@click.version_option()
def hello(name):
    pass

if __name__ == '__main__':
    {call}
"
        );
        assert_eq!(found(&source, Family::Command), none(), "{call}");
        assert_eq!(
            found(&source, Family::Flag),
            ["--name", "--version"],
            "{call}"
        );
    }
}

#[test]
fn click_commands_not_attached_nor_called_have_flags_scoped_by_their_name() {
    let source = "\
import click

@click.command()
@click.option('--level')
def first():
    pass

@click.command('second')
@click.option('--level')
def other():
    pass
";
    assert_eq!(found(source, Family::Command), none());
    assert_eq!(
        found(source, Family::Flag),
        ["first/--level", "second/--level"]
    );
    // A call inside a function does not make the command the program.
    let inner = "\
import click

@click.command()
@click.option('--level')
def first():
    pass

def run():
    first()
";
    assert_eq!(found(inner, Family::Command), none());
    assert_eq!(found(inner, Family::Flag), ["first/--level"]);
}

#[test]
fn a_command_added_to_an_imported_group_keeps_its_unresolved_site() {
    let source = "\
import click
from .groups import main

@click.command()
@click.option('--level')
def extra():
    pass

main.add_command(imported_command)
";
    assert_eq!(found(source, Family::Command), none());
    assert_eq!(found(source, Family::Flag), ["extra/--level"]);
    // `extra` is neither attached nor run here: a site says so, next to the `add_command` one.
    assert_eq!(
        unresolved(source, Family::Command),
        [
            "click command extra is declared here but attached or run elsewhere",
            "command added with add_command is not defined in this file"
        ]
    );
}

#[test]
fn add_command_attaches_a_command_to_a_group() {
    let source = "\
import click

@click.group()
def cli():
    pass

@click.command()
@click.option('--x')
def status():
    pass

@click.group()
def tools():
    pass

cli.add_command(status)
cli.add_command(tools, name='tl')
cli.add_command(imported_cmd, name='remote')
cli.add_command(unknown_cmd)
cli()
";
    assert_eq!(found(source, Family::Command), ["remote", "status", "tl"]);
    assert_eq!(found(source, Family::Flag), ["status/--x"]);
    assert_eq!(
        unresolved(source, Family::Command),
        ["command added with add_command is not defined in this file"]
    );
}

#[test]
fn click_decorators_from_other_modules_and_custom_ones_are_reported() {
    let source = "\
import click
from .common import cli, shared_options

@cli.command()
@shared_options
@click.pass_context
def deploy(ctx):
    pass
";
    assert_eq!(found(source, Family::Command), ["deploy"]);
    // The group comes from elsewhere: the place of `deploy` under it is not known here.
    let reasons = unresolved(source, Family::Flag);
    assert_eq!(reasons.len(), 2, "{reasons:?}");
    assert!(reasons[0].starts_with("click group cli is not created in this file"));
    assert!(reasons[1].contains("shared_options"));
    assert_eq!(unresolved(source, Family::Command), [reasons[0].clone()]);
}

#[test]
fn click_constructors_and_non_literal_names_are_unresolved() {
    let source = "\
import click

@click.command(NAME)
def one():
    pass

cmd = click.Command('built', callback=f)
opt = click.Option(['--x'])
";
    // The non-literal name, the constructor, and `one`, which is run nowhere here.
    assert_eq!(unresolved(source, Family::Command).len(), 3);
    assert_eq!(unresolved(source, Family::Flag).len(), 2);
}

#[test]
fn click_aliased_imports_and_option_names_are_resolved() {
    let source = "\
from click import group, option, command as cmd

@group()
def main():
    pass

@main.command()
@option('-v', '--verbose')
@option(*names)
def run():
    pass
";
    assert_eq!(found(source, Family::Command), ["run"]);
    assert_eq!(found(source, Family::Flag), ["run/--verbose"]);
    // `@option(*names)` and the `main` group, which is run nowhere here.
    assert_eq!(unresolved(source, Family::Flag).len(), 2);
}

// ---- typer -------------------------------------------------------------------------------------

const TYPER: &str = "\
import typer
from typing import Annotated

app = typer.Typer()

@app.callback()
def main(verbose: bool = False):
    pass

@app.command()
def create_user(name: str, age: int = 3, admin: bool = False,
                email: Annotated[str, typer.Option('--mail', '-m', envvar='USER_EMAIL')] = 'x'):
    pass

@app.command('drop')
def remove(force: Annotated[bool, typer.Option()] = False, path: str = typer.Argument('.')):
    pass

if __name__ == '__main__':
    app()
";

#[test]
fn typer_commands_options_and_positionals() {
    assert_eq!(found(TYPER, Family::Command), ["create-user", "drop"]);
    assert_eq!(
        found(TYPER, Family::Flag),
        [
            "--verbose",
            "create-user/--admin",
            "create-user/--age",
            "create-user/--mail",
            "create-user/<name>",
            "drop/--force",
            "drop/[path]"
        ]
    );
    assert_eq!(found(TYPER, Family::Env), ["USER_EMAIL"]);
    assert_eq!(
        detail(TYPER, Family::Flag, "--admin").as_deref(),
        Some("--no-admin")
    );
    assert_eq!(detail(TYPER, Family::Flag, "--mail").as_deref(), Some("-m"));
    assert_eq!(unresolved(TYPER, Family::Command), none());
}

#[test]
fn typer_run_is_the_program() {
    let run = "import typer
def main(name: str, loud: bool = False): pass
typer.run(main)
";
    assert_eq!(found(run, Family::Command), none());
    assert_eq!(found(run, Family::Flag), ["--loud", "<name>"]);
}

#[test]
fn typer_sub_applications_are_resolved_when_defined_here() {
    let source = "\
import typer
app = typer.Typer()
users = typer.Typer()
app.add_typer(users, name='users')

@app.command()
def version(): pass

@users.command('create')
def make(admin: bool = False): pass

if __name__ == '__main__':
    app()
";
    assert_eq!(
        found(source, Family::Command),
        ["users", "users create", "version"]
    );
    assert_eq!(found(source, Family::Flag), ["users create/--admin"]);
    assert_eq!(unresolved(source, Family::Command), none());
}

#[test]
fn typer_sub_applications_from_elsewhere_are_noted() {
    let source = "\
import typer
from .users import app as users_app
app = typer.Typer()
app.add_typer(users_app, name='users')

@app.command()
def other(): pass

@app.command()
def third(): pass

app()
";
    assert_eq!(found(source, Family::Command), ["other", "third", "users"]);
    assert_eq!(
        unresolved(source, Family::Command),
        ["sub-application \"users\" commands are nested; listed commands under it are relative"]
    );
}

#[test]
fn typer_commands_registered_by_hand_and_unnamed_sub_apps() {
    let source = "\
import typer
app = typer.Typer()
def go(x: int = 1): pass
def stop(): pass
app.command('go')(go)
app.command()(stop)
app.command()(missing)
app.add_typer(sub)
app()
";
    assert_eq!(found(source, Family::Command), ["go", "stop"]);
    assert_eq!(found(source, Family::Flag), ["go/--x"]);
    assert_eq!(unresolved(source, Family::Command).len(), 2);
}

// ---- routes ------------------------------------------------------------------------------------

const FLASK: &str = "\
from flask import Flask, Blueprint
app = Flask(__name__)
api = Blueprint('api', __name__)

@app.route('/')
def index(): pass

@app.route('/users/<int:id>', methods=['GET', 'delete'])
def user(id): pass

@app.post('/users')
def create(): pass

@api.route('/ping')
def ping(): pass

app.add_url_rule('/health', 'health', health, methods=['GET', 'HEAD'])
app.add_url_rule('/classy', view_func=Classy.as_view('classy'))
app.register_blueprint(api)
";

#[test]
fn flask_routes() {
    assert_eq!(
        found(FLASK, Family::Route),
        [
            "ANY /classy",
            "DELETE /users/<int:id>",
            "GET /",
            "GET /health",
            "GET /ping",
            "GET /users/<int:id>",
            "HEAD /health",
            "POST /users"
        ]
    );
    assert_eq!(unresolved(FLASK, Family::Route), none());
    assert_eq!(
        detail(FLASK, Family::Route, "POST /users").as_deref(),
        Some("handler create")
    );
    assert!(
        run(FLASK)
            .recognised
            .contains(&(Family::Route, "flask".to_string()))
    );
}

#[test]
fn flask_prefixes_and_dynamic_routes_are_unresolved() {
    let source = "\
from flask import Flask, Blueprint
app = Flask(__name__)
bp = Blueprint('b', __name__, url_prefix='/v1')
other = Blueprint('o', __name__)
app.register_blueprint(other, url_prefix='/o')
app.register_blueprint(bp)
PATH = '/x'

@app.route(PATH)
def a(): pass

@app.route('/y', methods=METHODS)
def b(): pass

@app.route(f'/z/{PATH}')
def c(): pass
";
    assert_eq!(found(source, Family::Route), none());
    // Both blueprints are mounted under literal prefixes: nothing is relative.
    assert_eq!(
        unresolved(source, Family::Route),
        [
            "route methods are not string literals",
            "route path is not a string literal",
            "route path is not a string literal",
        ]
    );
}

const FASTAPI: &str = "\
import fastapi
from fastapi import FastAPI, APIRouter

app = FastAPI()
router = APIRouter()

@app.get('/items/{item_id}')
async def item(item_id: int): ...

@router.post('/items')
def new(): ...

@app.api_route('/multi', methods=['GET', 'POST'])
def multi(): ...

@app.websocket('/ws')
async def ws(sock): ...

@app.delete('/items/{item_id}')
def drop(item_id): ...

router.add_api_route('/added', endpoint, methods=['PUT'])
app.include_router(router)
";

#[test]
fn fastapi_routes() {
    assert_eq!(
        found(FASTAPI, Family::Route),
        [
            "DELETE /items/{item_id}",
            "GET /items/{item_id}",
            "GET /multi",
            "POST /items",
            "POST /multi",
            "PUT /added",
            "WEBSOCKET /ws"
        ]
    );
    assert_eq!(unresolved(FASTAPI, Family::Route), none());
}

#[test]
fn fastapi_prefixes_are_unresolved() {
    let source = "\
from fastapi import FastAPI, APIRouter
app = FastAPI(root_path='/api')
r = APIRouter(prefix='/users')
plain = APIRouter(prefix='')
app.include_router(r, prefix='/v1')
app.include_router(plain)
app.mount('/static', files)

@r.get('/')
def list_users(): ...
";
    assert_eq!(found(source, Family::Route), ["GET /v1/users/"]);
    assert_eq!(
        unresolved(source, Family::Route),
        [
            "routes are mounted under a prefix (root_path); listed paths under it are relative",
            "routes of files, which are not read here, are mounted under a prefix (path \"/static\"); listed paths under it are relative",
        ]
    );
}

// ---- mount prefixes --------------------------------------------------------------------------

/// The routes found with their detail, `name | detail`, sorted.
fn routes_with_detail(source: &str) -> Vec<String> {
    let mut out: Vec<String> = run(source)
        .found
        .into_iter()
        .filter(|f| f.family == Family::Route)
        .map(|f| format!("{} | {}", f.name, f.detail.unwrap_or_default()))
        .collect();
    out.sort();
    out
}

#[test]
fn flask_blueprint_prefixes_are_composed() {
    let source = "\
from flask import Flask, Blueprint
app = Flask(__name__)
bp = Blueprint('api', __name__, url_prefix='/api')
admin = Blueprint('admin', __name__, url_prefix='/ignored')

@bp.route('/users', methods=['GET', 'POST'])
def users(): pass

@admin.route('/panel')
def panel(): pass

app.register_blueprint(bp)
app.register_blueprint(admin, url_prefix='/admin')
";
    assert_eq!(
        found(source, Family::Route),
        ["GET /admin/panel", "GET /api/users", "POST /api/users"]
    );
    assert_eq!(unresolved(source, Family::Route), none());
    assert_eq!(
        detail(source, Family::Route, "GET /api/users").as_deref(),
        Some("handler users")
    );
}

#[test]
fn flask_join_rule_slashes_empty_rules_and_nesting() {
    // `BlueprintSetupState`: a single slash between prefix and rule, an empty rule gives the
    // prefix, and a nested blueprint joins the prefixes of its parents.
    let source = "\
from flask import Flask, Blueprint
app = Flask(__name__)
parent = Blueprint('p', __name__, url_prefix='/parent/')
child = Blueprint('c', __name__, url_prefix='child')
root = Blueprint('r', __name__, None, None, None, '/pos')
parent.register_blueprint(child)
app.register_blueprint(parent)
app.register_blueprint(root)

@child.route('/leaf')
def leaf(): pass

@parent.route('')
def index(): pass

@root.route('x')
def x(): pass
";
    assert_eq!(
        found(source, Family::Route),
        ["GET /parent/", "GET /parent/child/leaf", "GET /pos/x"]
    );
    assert_eq!(unresolved(source, Family::Route), none());
}

#[test]
fn a_blueprint_mounted_twice_gives_one_route_per_prefix() {
    let source = "\
from flask import Flask, Blueprint
app = Flask(__name__)
bp = Blueprint('b', __name__)
app.register_blueprint(bp, url_prefix='/one')
app.register_blueprint(bp, url_prefix='/two', name='b2')

@bp.get('/x')
def x(): pass
";
    assert_eq!(found(source, Family::Route), ["GET /one/x", "GET /two/x"]);
    assert_eq!(unresolved(source, Family::Route), none());
}

#[test]
fn unread_flask_prefixes_leave_relative_paths_and_sites() {
    let source = "\
from flask import Flask, Blueprint
from .config import PREFIX
from .app import app
loose = Blueprint('l', __name__, url_prefix='/loose')
dynamic = Blueprint('d', __name__, url_prefix=PREFIX)
elsewhere = Blueprint('e', __name__)
app.register_blueprint(elsewhere, url_prefix='/e')

@loose.route('/a')
def a(): pass

@dynamic.route('/b')
def b(): pass

@elsewhere.route('/c')
def c(): pass
";
    assert_eq!(
        routes_with_detail(source),
        [
            "GET /b | handler b; relative to a mount prefix that was not read",
            "GET /e/c | handler c; relative to a mount prefix that was not read",
            "GET /loose/a | handler a; relative to a mount prefix that was not read",
        ]
    );
    assert_eq!(
        unresolved(source, Family::Route),
        [
            "app is not built in this file and may be mounted under a prefix; listed paths under it are relative",
            "dynamic has a prefix that is not a literal (url_prefix=PREFIX); listed paths under it are relative",
            "loose (prefix \"/loose\") is not mounted in this file; listed paths under it are relative",
        ]
    );
}

#[test]
fn fastapi_router_prefixes_are_composed_in_any_order() {
    let source = "\
from fastapi import FastAPI, APIRouter
app = FastAPI()
app.include_router(api, prefix='/api')
api = APIRouter()
api.include_router(items)
items = APIRouter(prefix='/items')
sub = APIRouter()
app.include_router(sub, prefix='/v1')

@items.get('/{id}')
def item(id): ...

@sub.post('/x')
def x(): ...
";
    assert_eq!(
        found(source, Family::Route),
        ["GET /api/items/{id}", "POST /v1/x"]
    );
    assert_eq!(unresolved(source, Family::Route), none());
}

#[test]
fn fastapi_plain_router_and_include() {
    let source = "\
from fastapi import FastAPI, APIRouter
app = FastAPI()
router = APIRouter(prefix='/items')
app.include_router(router)

@router.get('/{id}')
def get_item(id): ...
";
    assert_eq!(found(source, Family::Route), ["GET /items/{id}"]);
    assert_eq!(unresolved(source, Family::Route), none());
}

#[test]
fn fastapi_refused_and_computed_prefixes_are_sites() {
    let source = "\
from fastapi import FastAPI, APIRouter
import settings
app = FastAPI()
bad = APIRouter(prefix='/bad/')
computed = APIRouter(prefix='/c')
app.include_router(bad)
app.include_router(computed, prefix=settings.PREFIX)

@bad.get('/x')
def x(): ...

@computed.get('/y')
def y(): ...
";
    assert_eq!(
        routes_with_detail(source),
        ["GET /c/y | handler y; relative to a mount prefix that was not read"]
    );
    assert_eq!(
        unresolved(source, Family::Route),
        [
            "bad is mounted under prefix \"/bad/\", which fastapi refuses; listed paths under it are relative",
            "computed is mounted under a prefix that is not a literal (prefix=settings.PREFIX); listed paths under it are relative",
        ]
    );
}

#[test]
fn starlette_nested_mounts_are_composed() {
    let source = "\
from starlette.applications import Starlette
from starlette.routing import Route, Mount, Router

inner = Mount('/inner/', routes=[Route('/leaf', leaf)])
users = Router(routes=[Route('/list', listing)])
app = Starlette(routes=[
    Mount('/m', routes=[Route('/inner', h), inner]),
    Mount('/users', app=users),
    Route('/', home),
])
";
    assert_eq!(
        found(source, Family::Route),
        [
            "GET /",
            "GET /m/inner",
            "GET /m/inner/leaf",
            "GET /users/list"
        ]
    );
    assert_eq!(unresolved(source, Family::Route), none());
}

#[test]
fn a_mount_outside_any_app_is_relative() {
    let source = "\
from starlette.routing import Route, Mount
api = Mount('/api', routes=[Route('/x', x)])
";
    assert_eq!(
        routes_with_detail(source),
        ["GET /x | handler x; relative to a mount prefix that was not read"]
    );
    assert_eq!(
        unresolved(source, Family::Route),
        ["Mount('/api') is not mounted in this file; listed paths under it are relative"]
    );
}

#[test]
fn starlette_and_fastapi_mount_methods_are_composed() {
    let source = "\
from fastapi import FastAPI
app = FastAPI()
sub = FastAPI()
app.mount('/sub', sub)

@sub.get('/ping')
def ping(): ...
";
    // A mounted application is served only under its prefix.
    assert_eq!(found(source, Family::Route), ["GET /sub/ping"]);
    assert_eq!(unresolved(source, Family::Route), none());
}

#[test]
fn aiohttp_subapps_and_route_tables_are_composed() {
    let source = "\
from aiohttp import web
routes = web.RouteTableDef()
app = web.Application()
admin = web.Application()
admin.add_routes([web.get('/users', users)])
admin.router.add_post('/ban', ban)
app.add_subapp('/admin/', admin)
app.add_routes(routes)

@routes.get('/home')
async def home(request): ...
";
    assert_eq!(
        found(source, Family::Route),
        ["GET /admin/users", "GET /home", "POST /admin/ban"]
    );
    assert_eq!(unresolved(source, Family::Route), none());
}

#[test]
fn mount_cycles_and_deep_nesting_stop() {
    let mut source = String::from(
        "from flask import Flask, Blueprint\na = Blueprint('a', __name__)\nb = Blueprint('b', __name__)\na.register_blueprint(b, url_prefix='/b')\nb.register_blueprint(a, url_prefix='/a')\n@a.route('/x')\ndef x(): pass\n",
    );
    let surface = run(&source);
    assert!(
        surface
            .unresolved
            .iter()
            .any(|u| u.reason.contains("form a cycle or nest too deeply"))
    );
    // A chain of 40 nested blueprints stops without a panic.
    for i in 0..40 {
        source.push_str(&format!(
            "n{i} = Blueprint('n{i}', __name__)\nn{i}.register_blueprint(n{}, url_prefix='/p')\n",
            i + 1
        ));
    }
    source.push_str("n40 = Blueprint('n40', __name__)\n@n40.route('/deep')\ndef deep(): pass\n");
    let surface = run(&source);
    assert!(
        surface
            .found
            .iter()
            .filter(|f| f.name.ends_with("/deep"))
            .all(|f| f.detail.as_deref().is_some_and(|d| d.contains("relative")))
    );
}

#[test]
fn starlette_routes_and_mounts() {
    let source = "\
from starlette.applications import Starlette
from starlette.routing import Route, Mount, WebSocketRoute

routes = [
    Route('/', home),
    Route('/items', items, methods=['GET', 'POST']),
    WebSocketRoute('/ws', sock),
    Mount('/static', app=files),
]
app = Starlette(routes=routes)
app.add_route('/late', late, methods=['PATCH'])
";
    assert_eq!(
        found(source, Family::Route),
        [
            "GET /",
            "GET /items",
            "PATCH /late",
            "POST /items",
            "WEBSOCKET /ws"
        ]
    );
    assert_eq!(unresolved(source, Family::Route).len(), 1);
}

#[test]
fn django_routes_includes_and_regexes() {
    let source = "\
from django.urls import path, re_path, include
from django.urls import path as p

urlpatterns = [
    path('articles/', views.index, name='index'),
    p('', views.home),
    path('api/', include('api.urls')),
    re_path(r'^old/(?P<y>[0-9]+)/$', views.old),
    path(PREFIX + 'x/', views.x),
]
";
    assert_eq!(found(source, Family::Route), ["ANY /", "ANY /articles/"]);
    assert_eq!(
        detail(source, Family::Route, "ANY /articles/").as_deref(),
        Some("path literal \"articles/\"; view views.index")
    );
    let reasons = unresolved(source, Family::Route);
    assert_eq!(reasons.len(), 3, "{reasons:?}");
    assert!(reasons.iter().any(|r| r == "route is a regular expression"));
    assert!(reasons.iter().any(|r| r.contains("mounted under a prefix")));
    assert!(
        reasons
            .iter()
            .any(|r| r == "route path is not a string literal")
    );
}

#[test]
fn a_path_function_that_is_not_django_is_not_a_route() {
    assert_eq!(
        found("import os\nx = os.path('a/')\n", Family::Route),
        none()
    );
    assert_eq!(
        found("def path(a, b): pass\npath('a/', 1)\n", Family::Route),
        none()
    );
}

#[test]
fn aiohttp_routes() {
    let source = "\
from aiohttp import web

routes = web.RouteTableDef()

@routes.get('/hello')
async def hello(request): ...

@routes.route('PUT', '/put')
async def put(request): ...

app = web.Application()
app.add_routes([web.post('/submit', submit), web.view('/v', View)])
app.router.add_get('/ping', ping)
app.router.add_route('DELETE', '/gone', gone)
app.router.add_static('/files', 'dir')
app.router.add_resource('/res')
";
    assert_eq!(
        found(source, Family::Route),
        [
            "ANY /v",
            "DELETE /gone",
            "GET /hello",
            "GET /ping",
            "POST /submit",
            "PUT /put"
        ]
    );
    assert_eq!(unresolved(source, Family::Route).len(), 2);
}

#[test]
fn route_like_calls_that_are_not_routes_are_ignored() {
    let source = "\
import requests
d = {}
a = d.get('/x')
b = requests.get('/users')
c = requests.post('/users', json={})
client.get('/other')
";
    assert_eq!(found(source, Family::Route), none());
    assert_eq!(unresolved(source, Family::Route), none());
}

#[test]
fn route_text_in_strings_and_comments_is_not_a_route() {
    let source = "\
from flask import Flask
app = Flask(__name__)
# @app.route('/commented')
DOC = \"@app.route('/quoted')\"
";
    assert_eq!(found(source, Family::Route), none());
}

#[test]
fn a_decorated_function_on_an_app_from_another_module_is_still_a_route() {
    let source = "from .core import router\n\n@router.get('/things')\ndef things(): ...\n";
    assert_eq!(found(source, Family::Route), ["GET /things"]);
    let flask_like = "from .core import app\n\n@app.route('/a', methods=['POST'])\ndef a(): ...\n";
    assert_eq!(found(flask_like, Family::Route), ["POST /a"]);
}

#[test]
fn raw_servers_are_unresolved() {
    let handler = "\
from http.server import BaseHTTPRequestHandler, HTTPServer

class H(BaseHTTPRequestHandler):
    def do_GET(self): pass

HTTPServer(('', 80), H).serve_forever()
";
    assert_eq!(found(handler, Family::Route), none());
    assert_eq!(unresolved(handler, Family::Route).len(), 2);
    let socket = "import socketserver\nclass H(socketserver.BaseRequestHandler): pass\n";
    assert_eq!(unresolved(socket, Family::Route).len(), 1);
    let wsgi = "def application(environ, start_response):\n    return []\n";
    assert_eq!(unresolved(wsgi, Family::Route).len(), 1);
    let asgi = "async def app(scope, receive, send):\n    pass\n";
    assert_eq!(unresolved(asgi, Family::Route).len(), 1);
}

#[test]
fn a_wsgi_callable_in_a_flask_file_is_not_reported() {
    let source = "from flask import Flask\napp = Flask(__name__)\ndef middleware(environ, start_response): pass\n";
    assert_eq!(unresolved(source, Family::Route), none());
}

// ---- robustness --------------------------------------------------------------------------------

#[test]
fn a_file_with_syntax_errors_still_gives_what_can_be_read() {
    let source = "import os\nx = os.environ[\"A\"]\ndef broken(:\n    y = os.getenv(\"B\")\n";
    let names = found(source, Family::Env);
    assert!(names.contains(&"A".to_string()), "{names:?}");
    assert_eq!(found("", Family::Env), none());
    assert!(run("\u{0}\u{1}((((").found.is_empty());
}

#[test]
fn deeply_nested_code_does_not_overflow_the_stack() {
    let source = format!("x = {}1{}\n", "(".repeat(300), ")".repeat(300));
    let _ = run(&source);
    let long = format!("x = {}\n", vec!["a"; 20000].join(" + "));
    let _ = run(&long);
}

// ---- origin of a route receiver -----------------------------------------------------------------

#[test]
fn a_receiver_built_by_a_framework_gives_routes_and_unresolved_paths() {
    let source = "\
from flask import Flask
app = Flask(__name__)
P = '/p'

@app.get('/ok')
def a(): ...

@app.get(P)
def b(): ...
";
    assert_eq!(found(source, Family::Route), ["GET /ok"]);
    assert_eq!(
        unresolved(source, Family::Route),
        ["route path is not a string literal"]
    );
}

#[test]
fn a_receiver_of_proven_other_origin_is_never_a_route() {
    let source = "\
import requests
import httpx
from flask import Flask
from requests import Session

app = Flask(__name__)
session = requests.Session()
other = Session()
cache = {}
stuff = dict()
client = httpx.Client()

requests.get('/x')
cache.get('/k')
session.get('/s')
client.post('/c')
@session.get('/deco')
def a(): ...
@other.route('/r')
def b(): ...
@cache.get('/k')
def c(): ...
@stuff.get(PATH)
def d(): ...
@requests.get('/direct')
def e(): ...
@'text'.route('/lit')
def f(): ...
";
    assert_eq!(found(source, Family::Route), none());
    assert_eq!(unresolved(source, Family::Route), none());
}

#[test]
fn a_receiver_of_unknown_origin_in_a_framework_file_gives_routes_and_unresolved_paths() {
    let source = "\
from flask import Flask
from .core import app, router

@app.get('/lit')
def a(): ...

@app.route(PATH)
def b(): ...

def register(bp):
    @bp.post('/in-param')
    def c(): ...
    bp.add_url_rule('/rule', 'r', view)
    bp.add_url_rule(RULE, 'r2', view)

router.add_route('/late', late, methods=['PUT'])
router.add_route(LATE, late)
";
    assert_eq!(
        found(source, Family::Route),
        ["GET /lit", "GET /rule", "POST /in-param", "PUT /late"]
    );
    assert_eq!(
        unresolved(source, Family::Route),
        [
            "route path is not a string literal",
            "route path is not a string literal",
            "route path is not a string literal"
        ]
    );
}

#[test]
fn a_django_urlpatterns_that_is_not_a_literal_list_of_calls_is_unresolved() {
    let literal = "\
from django.urls import path, re_path, include
urlpatterns = [path('a/', v), re_path(r'^b/$', v), path('c/', include('c.urls'))]
urlpatterns += [path('d/', v)]
";
    assert_eq!(found(literal, Family::Route), ["ANY /a/", "ANY /d/"]);
    for body in [
        "urlpatterns = base + [path('a/', v)]",
        "urlpatterns = [path(p, v) for p in paths]",
        "urlpatterns = [path('a/', v), *router.urls]",
        "urlpatterns += static('/m', document_root=R)",
        "urlpatterns = build_patterns()",
        "urlpatterns.extend(more)",
        "urlpatterns.append(make())",
    ] {
        let source = format!("from django.urls import path, include\n{body}\n");
        assert!(
            unresolved(&source, Family::Route)
                .iter()
                .any(|r| r.contains("urlpatterns is not built from a literal list")),
            "{body}: {:?}",
            run(&source).unresolved
        );
    }
    let looped = "\
from django.urls import path
urlpatterns = []
for name in names:
    urlpatterns.append(path(name + '/', v))
";
    assert_eq!(
        unresolved(looped, Family::Route),
        ["route path is not a string literal"]
    );
    // Without Django imported, the name means nothing.
    assert_eq!(unresolved("urlpatterns = build()\n", Family::Route), none());
}

// ---- the whole environment or unknown names -----------------------------------------------------

#[test]
fn every_way_to_read_environment_names_not_known_gives_an_unresolved_site() {
    for expression in [
        "os.environ[name]",
        "os.getenv(name)",
        "os.environ.items()",
        "os.environ.keys()",
        "os.environ.values()",
        "[k for k in os.environ]",
        "dict(os.environ)",
        "dict(**os.environ)",
        "f(**os.environ)",
        "{**os.environ}",
        "f(os.environ)",
        "os.environ.copy()",
        "map(os.getenv, names)",
    ] {
        let source = format!("import os\nx = {expression}\n");
        assert_eq!(
            unresolved(&source, Family::Env).len(),
            1,
            "{expression}: {:?}",
            run(&source).unresolved
        );
        assert_eq!(found(&source, Family::Env), none(), "{expression}");
    }
}

#[test]
fn the_same_environment_reads_count_through_names_imported_from_os() {
    for expression in [
        "environ[name]",
        "getenv(name)",
        "environ.items()",
        "environ.keys()",
        "[k for k in environ]",
        "dict(environ)",
        "dict(**environ)",
        "{**environ}",
        "f(environ)",
        "environ.copy()",
        "map(getenv, names)",
    ] {
        let source = format!("from os import environ, getenv\nx = {expression}\n");
        assert_eq!(
            unresolved(&source, Family::Env).len(),
            1,
            "{expression}: {:?}",
            run(&source).unresolved
        );
    }
    let aliased =
        "from os import environ as e, getenv as g\nx = e[k]\ny = g(k)\nfor n in e:\n    pass\n";
    assert_eq!(unresolved(aliased, Family::Env).len(), 3);
}

// ---- third pass --------------------------------------------------------------------------------

const ARGV_SITE: &str = "sys.argv is read directly";

fn argv_sites(source: &str) -> usize {
    let flags = unresolved(source, Family::Flag)
        .iter()
        .filter(|r| *r == ARGV_SITE)
        .count();
    let commands = unresolved(source, Family::Command)
        .iter()
        .filter(|r| *r == ARGV_SITE)
        .count();
    assert_eq!(flags, commands, "{source}");
    flags
}

#[test]
fn argv_given_to_a_parser_is_not_a_site() {
    for call in [
        "parser.parse_args(sys.argv[1:])",
        "parser.parse_args(sys.argv)",
        "parser.parse_known_args(args=sys.argv[1:])",
        "parser.parse_args(argv or sys.argv[1:])",
        "parser.parse_args((sys.argv[1:]))",
        "parser.parse_args(argv if argv else sys.argv[1:])",
    ] {
        let source = format!(
            "import argparse, sys\nparser = argparse.ArgumentParser()\nargv = None\n{call}\n"
        );
        assert_eq!(argv_sites(&source), 0, "{call}");
    }
    // A parser built elsewhere receives the arguments the same way.
    let built = "import sys\nbuild_parser().parse_args(sys.argv[1:])\n";
    assert_eq!(argv_sites(built), 0);
}

#[test]
fn the_program_name_is_not_an_argument() {
    assert_eq!(argv_sites("import sys\nname = sys.argv[0]\n"), 0);
    assert_eq!(
        argv_sites("import sys\nprint(sys.argv[0], file=sys.stderr)\n"),
        0
    );
}

#[test]
fn argv_read_by_hand_next_to_a_parser_is_a_site() {
    let source = "\
import argparse
import sys

parser = argparse.ArgumentParser()
parser.add_argument('--verbose')
if len(sys.argv) > 3:
    pass
args = parser.parse_args()
";
    assert_eq!(argv_sites(source), 1);
    // The parser's flags stay enumerated.
    assert_eq!(found(source, Family::Flag), ["--verbose"]);
    let click = "\
import click, sys

@click.command()
@click.option('--a')
def run(a):
    pass

if sys.argv[1] == 'x':
    run()
";
    assert_eq!(argv_sites(click), 1);
    let typer = "import typer, sys\napp = typer.Typer()\nfirst = sys.argv[1]\n";
    assert_eq!(argv_sites(typer), 1);
}

#[test]
fn argv_kept_in_a_name_is_a_site_unless_a_parser_reads_the_name() {
    let consumed = "\
import argparse, sys
parser = argparse.ArgumentParser()
argv = sys.argv[1:]
args = parser.parse_args(argv)
";
    assert_eq!(argv_sites(consumed), 0);
    let parameter = "\
import argparse, sys
parser = argparse.ArgumentParser()

def main(argv=sys.argv[1:]):
    return parser.parse_args(argv)
";
    assert_eq!(argv_sites(parameter), 0);
    let forwarded = "\
import argparse, sys
parser = argparse.ArgumentParser()

def main(args):
    return parser.parse_args(args[1:])

if __name__ == '__main__':
    main(sys.argv)
";
    assert_eq!(argv_sites(forwarded), 0);
    let unused = "\
import argparse, sys
parser = argparse.ArgumentParser()
argv = sys.argv[1:]
args = parser.parse_args()
";
    assert_eq!(argv_sites(unused), 1);
    let by_hand = "\
import sys

def main(args):
    return args[1]

main(sys.argv)
";
    assert_eq!(argv_sites(by_hand), 1);
    let other = "import sys\napp = QApplication(sys.argv)\n";
    assert_eq!(argv_sites(other), 1);
    let looped = "import sys\nfor a in sys.argv[1:]:\n    print(a)\n";
    assert_eq!(argv_sites(looped), 1);
}

#[test]
fn a_parameter_called_argv_is_not_sys_argv() {
    let source = "from sys import argv\n\ndef main(argv):\n    return argv[1]\n";
    assert_eq!(argv_sites(source), 0);
}

#[test]
fn argv_site_is_reported_once_at_its_first_line() {
    let source = "import sys\n\na = sys.argv[1]\nb = sys.argv[2]\n";
    let site = run(source)
        .unresolved
        .into_iter()
        .find(|u| u.family == Family::Flag)
        .map(|u| u.line);
    assert_eq!(site, Some(3));
}

#[test]
fn click_arguments_are_positional_flags() {
    let source = "\
import click

@click.group()
def cli():
    pass

@cli.command()
@click.argument('src')
@click.argument('dst', nargs=-1)
@click.option('--force')
def copy(src, dst, force):
    pass

@cli.command()
@click.argument(name_of_it)
def other(x):
    pass

if __name__ == '__main__':
    cli()
";
    assert_eq!(
        found(source, Family::Flag),
        ["copy/--force", "copy/<dst...>", "copy/<src>"]
    );
    assert_eq!(
        detail(source, Family::Flag, "<src>").as_deref(),
        Some("positional")
    );
    assert_eq!(
        unresolved(source, Family::Flag),
        ["argument name is not a string literal"]
    );
}

#[test]
fn typer_one_command_without_callback_is_the_program_and_otherwise_commands_are_listed() {
    let one =
        "import typer\napp = typer.Typer()\n@app.command()\ndef make(path: str): pass\napp()\n";
    assert_eq!(found(one, Family::Command), none());
    assert_eq!(found(one, Family::Flag), ["<path>"]);
    assert_eq!(unresolved(one, Family::Flag), none());
    // Without `app()` in the file, the application is mounted or run elsewhere: its options
    // carry the command name, and a site says so.
    let mounted = "import typer\napp = typer.Typer()\n@app.command()\ndef make(path: str): pass\n";
    assert_eq!(found(mounted, Family::Command), none());
    assert_eq!(found(mounted, Family::Flag), ["make/<path>"]);
    for family in [Family::Command, Family::Flag] {
        assert_eq!(
            unresolved(mounted, family),
            ["typer app app is declared here but run or mounted elsewhere"]
        );
    }
    let callback = "\
import typer
app = typer.Typer()

@app.callback()
def main(verbose: bool = False): pass

@app.command()
def make(path: str): pass
";
    assert_eq!(found(callback, Family::Command), ["make"]);
    assert_eq!(found(callback, Family::Flag), ["--verbose", "make/<path>"]);
    let two = "\
import typer
app = typer.Typer()

@app.command()
def a(x: str): pass

@app.command()
def b(): pass
";
    assert_eq!(found(two, Family::Command), ["a", "b"]);
    assert_eq!(found(two, Family::Flag), ["a/<x>"]);
}

#[test]
fn typer_positionals_follow_typer_rules() {
    let source = "\
import typer
from typing import Annotated, List

app = typer.Typer()

@app.command()
def run(
    ctx: typer.Context,
    src,
    dst: Annotated[str, typer.Argument(envvar='DST')],
    mode: str = typer.Argument('x'),
    files: List[str],
    rest: List[str] = typer.Argument(None),
    force: bool = False,
    self_like: int = 3,
):
    pass

app()
";
    assert_eq!(
        found(source, Family::Flag),
        [
            "--force",
            "--self-like",
            "<dst>",
            "<files...>",
            "<src>",
            "[mode]",
            "[rest...]"
        ]
    );
    assert_eq!(found(source, Family::Env), ["DST"]);
}

#[test]
fn argparse_positionals_need_a_parser() {
    let known = "\
import argparse
p = argparse.ArgumentParser()
p.add_argument('path')
p.add_argument('files', nargs='*')
sub = p.add_subparsers()
s = sub.add_parser('go')
s.add_argument('target')
";
    assert_eq!(
        found(known, Family::Flag),
        ["<path>", "[files...]", "go/<target>"]
    );
    assert_eq!(
        found("options.add_argument('headless')\n", Family::Flag),
        none()
    );
    assert_eq!(
        found("x.add_argument('--headless')\n", Family::Flag),
        ["--headless"]
    );
}

#[test]
fn a_server_package_counts_when_it_is_used_not_when_it_is_imported() {
    for package in [
        "tornado", "bottle", "falcon", "sanic", "pyramid", "cherrypy",
    ] {
        let imported = format!("import {package}\n");
        assert_eq!(unresolved(&imported, Family::Route), none(), "{package}");
        let from = format!("from {package} import thing\n");
        assert_eq!(unresolved(&from, Family::Route), none(), "{package}");
        let used = format!("import {package}\n\napp = {package}.App()\nother = {package}.More()\n");
        assert_eq!(
            unresolved(&used, Family::Route),
            [format!(
                "requests are handled by {package}, which has no detector"
            )],
            "{package}"
        );
    }
    let class = "\
import tornado.web

class Hello(tornado.web.RequestHandler):
    def get(self):
        pass
";
    let sites = run(class).unresolved;
    assert_eq!(sites.len(), 1);
    assert_eq!(sites[0].line, 3);
    let named = "from bottle import route\n\n@route('/x')\ndef x(): pass\n";
    assert_eq!(unresolved(named, Family::Route).len(), 1);
}

#[test]
fn a_path_matched_by_hand_is_an_unresolved_route() {
    let handler = "\
from http.server import BaseHTTPRequestHandler

class H(BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path == '/health':
            self.send_response(200)
";
    let reasons = unresolved(handler, Family::Route);
    assert_eq!(reasons.len(), 2, "{reasons:?}");
    assert!(reasons.iter().any(|r| r.contains("matched by hand")));
    let tainted = "\
from http.server import BaseHTTPRequestHandler
from urllib.parse import urlparse

class H(BaseHTTPRequestHandler):
    def do_POST(self):
        path = urlparse(self.path).path
        if path.startswith('/api'):
            pass
        elif path in ('/a', '/b'):
            pass
";
    let sites: Vec<_> = run(tainted)
        .unresolved
        .into_iter()
        .filter(|u| u.reason.contains("matched by hand"))
        .collect();
    assert_eq!(sites.len(), 1, "one site for each function");
    let wsgi = "\
def app(environ, start_response):
    path = environ['PATH_INFO']
    if path == '/ping':
        pass
    if environ.get('PATH_INFO', '').endswith('.json'):
        pass
";
    assert!(
        unresolved(wsgi, Family::Route)
            .iter()
            .any(|r| r.contains("matched by hand"))
    );
    let asgi = "\
async def app(scope, receive, send):
    if scope['path'] == '/ws':
        pass
";
    assert!(
        unresolved(asgi, Family::Route)
            .iter()
            .any(|r| r.contains("matched by hand"))
    );
    let matched = "\
from http.server import BaseHTTPRequestHandler

class H(BaseHTTPRequestHandler):
    def do_GET(self):
        match self.path:
            case '/x':
                pass
";
    assert!(
        unresolved(matched, Family::Route)
            .iter()
            .any(|r| r.contains("matched by hand"))
    );
}

#[test]
fn comparisons_that_are_not_the_request_path_are_not_sites() {
    let files = "\
import os

class Store:
    def check(self):
        if self.path == '/tmp/x':
            return True
        return os.path.join('/a', self.path).startswith('/a')
";
    assert_eq!(unresolved(files, Family::Route), none());
    let method = "\
def app(environ, start_response):
    if environ['REQUEST_METHOD'] == 'GET':
        pass
";
    assert!(
        !unresolved(method, Family::Route)
            .iter()
            .any(|r| r.contains("matched by hand"))
    );
}

#[test]
fn wsgi_keys_are_not_environment_variables() {
    let source = "\
from os import environ

def app(environ, start_response):
    return environ['PATH_INFO'], environ.get('HTTP_HOST')
";
    assert_eq!(found(source, Family::Env), none());
    assert_eq!(unresolved(source, Family::Env), none());
}

#[test]
fn environment_libraries_count_when_used() {
    for package in ["dotenv", "envparse", "dynaconf", "environ"] {
        let imported = format!("import {package}\n");
        assert_eq!(unresolved(&imported, Family::Env), none(), "{package}");
        let used = format!("import {package}\n\n{package}.thing()\n{package}.other()\n");
        let reasons = unresolved(&used, Family::Env);
        assert_eq!(reasons.len(), 1, "{package}: {reasons:?}");
        assert!(reasons[0].contains(package), "{reasons:?}");
    }
    let load = "from dotenv import load_dotenv\n\nload_dotenv()\n";
    assert_eq!(unresolved(load, Family::Env).len(), 1);
}

#[test]
fn decouple_and_environs_name_their_variables() {
    let decouple = "\
from decouple import config, Csv

PORT = config('PORT', default=80, cast=int)
HOSTS = config('HOSTS', cast=Csv())
OTHER = config(name_of_it)
";
    assert_eq!(found(decouple, Family::Env), ["HOSTS", "PORT"]);
    assert_eq!(unresolved(decouple, Family::Env).len(), 1);
    assert_eq!(
        detail(decouple, Family::Env, "PORT").as_deref(),
        Some("default 80")
    );
    let environs = "\
from environs import Env

env = Env()
env.read_env()
PORT = env.int('PORT')
DEBUG = env.bool('DEBUG', False)
with env.prefixed('APP_'):
    NAME = env.str('NAME')
";
    // `env.str('NAME')` under `with env.prefixed('APP_')` reads `APP_NAME`, not `NAME`.
    assert_eq!(found(environs, Family::Env), ["APP_NAME", "DEBUG", "PORT"]);
    assert_eq!(unresolved(environs, Family::Env), none());
    let nested = "\
from environs import Env
env = Env()
with env.prefixed('A_'):
    with env.prefixed('B_') as inner:
        X = env.int('X')
    with env.prefixed(PREFIX):
        Y = env.str('Y')
holder = env.prefixed('C_')
";
    assert_eq!(found(nested, Family::Env), ["A_B_X"]);
    assert_eq!(
        unresolved(nested, Family::Env),
        [
            "environs reads its variables under a prefix; they are not enumerated",
            "environs reads its variables under a prefix; they are not enumerated",
            "environs reads this variable under a prefix that is not a string literal; it is not enumerated",
        ]
    );
    let direct = "import environs\nPORT = environs.Env().int('PORT')\n";
    assert_eq!(found(direct, Family::Env), ["PORT"]);
    assert_eq!(unresolved(direct, Family::Env), none());
}

#[test]
fn pydantic_settings_fields_are_environment_variables() {
    let source = "\
from pydantic import Field
from pydantic_settings import BaseSettings, SettingsConfigDict

class Settings(BaseSettings):
    model_config = SettingsConfigDict(env_prefix='APP_')
    database_url: str
    port: int = 8080
    token: str = Field('x', alias='API_TOKEN')
    either: str = Field(validation_alias=AliasChoices('E1', 'E2'))
    _private: int = 1
    kind: ClassVar[str] = 'x'

class Child(Settings):
    extra: int = 1
";
    assert_eq!(
        found(source, Family::Env),
        [
            "API_TOKEN",
            "APP_DATABASE_URL",
            "APP_EXTRA",
            "APP_PORT",
            "E1",
            "E2"
        ]
    );
    assert_eq!(unresolved(source, Family::Env), none());
    assert_eq!(
        detail(source, Family::Env, "APP_PORT").as_deref(),
        Some("default 8080")
    );
}

#[test]
fn pydantic_settings_prefix_forms_and_unresolved_cases() {
    let legacy = "\
import pydantic

class Settings(pydantic.BaseSettings):
    host: str = 'x'

    class Config:
        env_prefix = 'SVC_'
";
    assert_eq!(found(legacy, Family::Env), ["SVC_HOST"]);
    let dict = "\
from pydantic_settings import BaseSettings

class Settings(BaseSettings):
    model_config = {'env_prefix': 'D_'}
    host: str
";
    assert_eq!(found(dict, Family::Env), ["D_HOST"]);
    let dynamic = "\
from pydantic_settings import BaseSettings, SettingsConfigDict

class Settings(BaseSettings):
    model_config = SettingsConfigDict(env_prefix=PREFIX)
    host: str
";
    assert_eq!(found(dynamic, Family::Env), none());
    assert_eq!(
        unresolved(dynamic, Family::Env),
        [
            "settings env_prefix is not a string literal",
            "settings fields are read under a prefix that is not known"
        ]
    );
    let alias = "\
from pydantic import Field
from pydantic_settings import BaseSettings

class Settings(BaseSettings):
    host: str = Field(alias=NAME)
    port: int = 1
";
    assert_eq!(found(alias, Family::Env), ["PORT"]);
    assert_eq!(unresolved(alias, Family::Env).len(), 1);
    let plain = "class Plain(object):\n    port: int = 1\n";
    assert_eq!(found(plain, Family::Env), none());
}

/// The depth of the chains in the robustness tests: well beyond the stack of a test thread.
const DEEP: usize = 20_000;

#[test]
fn a_chain_of_attributes_does_not_overflow_the_stack() {
    let source = format!(
        "import os
x = os{}
",
        ".a".repeat(DEEP)
    );
    assert!(run(&source).found.is_empty());
}

#[test]
fn a_chain_of_calls_does_not_overflow_the_stack() {
    let source = format!(
        "import argparse
p = argparse.ArgumentParser()
x = p{}
",
        ".add_subparsers()".repeat(DEEP)
    );
    let _ = run(&source);
}

#[test]
fn a_chain_of_parentheses_does_not_overflow_the_stack() {
    let source = format!(
        "x = {}1{}
",
        "(".repeat(DEEP),
        ")".repeat(DEEP)
    );
    let _ = run(&source);
}

#[test]
fn nested_lists_in_urlpatterns_do_not_overflow_the_stack() {
    let source = format!(
        "import django
urlpatterns = {}1{}
",
        "[".repeat(DEEP),
        "]".repeat(DEEP)
    );
    let _ = run(&source);
}

#[test]
fn nested_annotations_do_not_overflow_the_stack() {
    let source = format!(
        "import typer
app = typer.Typer()
@app.command()
def f(a: {}int{}): pass
",
        "list[".repeat(DEEP),
        "]".repeat(DEEP)
    );
    let _ = run(&source);
}

#[test]
fn a_parenthesized_request_path_does_not_overflow_the_stack() {
    let source = format!(
        "def app(environ, start_response):
    x = environ['PATH_INFO']
    y = {}x{}
",
        "(".repeat(DEEP),
        ")".repeat(DEEP)
    );
    let _ = run(&source);
    assert_eq!(
        found(
            "import os
x = os.environ['A']
",
            Family::Env
        ),
        ["A"]
    );
}

#[test]
fn positional_names_show_whether_they_are_required_or_repeated() {
    let argparse = "\
import argparse
p = argparse.ArgumentParser()
p.add_argument('a')
p.add_argument('b', nargs='?')
p.add_argument('c', nargs='*')
p.add_argument('d', nargs='+')
p.add_argument('e', nargs=2)
";
    assert_eq!(
        found(argparse, Family::Flag),
        ["<a>", "<d...>", "<e...>", "[b]", "[c...]"]
    );
    let click = "\
import click

@click.group()
def cli(): pass

@cli.command()
@click.argument('a')
@click.argument('b', required=False)
@click.argument('c', default='x')
@click.argument('d', nargs=-1)
@click.argument('e', nargs=-1, required=False)
def run(a, b, c, d, e): pass
";
    assert_eq!(
        found(click, Family::Flag),
        ["run/<a>", "run/<d...>", "run/[b]", "run/[c]", "run/[e...]"]
    );
}

#[test]
fn a_drf_router_register_is_an_unresolved_route() {
    for receiver in [
        "from rest_framework.routers import DefaultRouter\nrouter = DefaultRouter()\n",
        "from rest_framework import routers\nr = routers.SimpleRouter()\nrouter = r\n",
    ] {
        let source = format!("{receiver}router.register('users', UserViewSet)\n");
        assert_eq!(
            unresolved(&source, Family::Route),
            ["routes are generated by a DRF router"],
            "{receiver}"
        );
    }
    let other = "from rest_framework.routers import DefaultRouter\nregistry = Thing()\nregistry.register('x', y)\n";
    assert_eq!(unresolved(other, Family::Route), none());
}

#[test]
fn hand_matching_uses_the_shared_reason() {
    let source = "\
def app(environ, start_response):
    if environ['PATH_INFO'] == '/ping':
        pass
";
    assert!(
        unresolved(source, Family::Route)
            .iter()
            .any(|r| r == "the path is matched by hand")
    );
}

// ---- leaks of tracked objects ------------------------------------------------------------------

#[test]
fn the_environment_given_to_something_other_than_a_process_is_read_whole() {
    let forwarded = "import os, subprocess\nsubprocess.run(['ls'], env=os.environ)\n";
    assert_eq!(unresolved(forwarded, Family::Env), none());
    for source in [
        "import os\nimport lib\nlib.configure(env=os.environ)\n",
        "import os\nimport lib\nlib.configure(os.environ)\n",
        "import os\nsnapshot = dict(os.environ)\n",
        "import os\nsnapshot = os.environ.copy()\n",
        "import os\nimport lib\nlib.start(**os.environ)\n",
    ] {
        assert_eq!(
            unresolved(source, Family::Env),
            ["the whole environment is read, not named variables"],
            "{source}"
        );
    }
}

#[test]
fn an_environment_exported_through_all_is_a_site() {
    let source = "from os import environ\n__all__ = ['environ']\n";
    assert_eq!(
        unresolved(source, Family::Env),
        ["os.environ is exported as environ; what importers read is not enumerated"]
    );
}

#[test]
fn a_parser_handed_to_code_elsewhere_is_a_site() {
    let source = "\
import argparse
import plugins
p = argparse.ArgumentParser()
p.add_argument('--known')
plugins.extend(p)
p.parse_args()
";
    assert_eq!(found(source, Family::Flag), ["--known"]);
    let reason = "argparse parser p is passed to plugins.extend; what is added to it there is not enumerated";
    assert_eq!(unresolved(source, Family::Flag), [reason]);
    assert_eq!(unresolved(source, Family::Command), [reason]);
}

#[test]
fn a_local_helper_is_followed_until_it_hands_the_parser_on() {
    let kept = "\
import argparse
def add(parser):
    parser.add_argument('--x')
p = argparse.ArgumentParser()
add(p)
p.parse_args()
";
    // Help keeps the parser: only the usual site of a parser received as a parameter remains.
    assert_eq!(
        unresolved(kept, Family::Flag),
        ["flag is added to a parser passed as a parameter; its command is not known"]
    );
    let handed = "\
import argparse
import plugins
def add(parser):
    plugins.extend(parser)
p = argparse.ArgumentParser()
add(p)
p.parse_args()
";
    assert_eq!(
        unresolved(handed, Family::Flag),
        [
            "argparse parser p is passed to add, which hands it on to code outside this file; what is added to it there is not enumerated"
        ]
    );
}

#[test]
fn a_parser_built_by_a_factory_and_handed_on_is_a_site() {
    let source = "\
import argparse
import plugins
def build():
    p = argparse.ArgumentParser()
    p.add_argument('--x')
    return p
plugins.register(build())
";
    let reasons = unresolved(source, Family::Flag);
    assert!(
        reasons
            .iter()
            .any(|r| r.starts_with("argparse parser build() is passed to plugins.register")),
        "{reasons:?}"
    );
}

#[test]
fn a_parser_stored_on_another_object_is_a_site() {
    let source = "\
import argparse
import registry
p = argparse.ArgumentParser()
registry.parser = p
p.parse_args()
";
    assert_eq!(
        unresolved(source, Family::Flag),
        [
            "argparse parser p is stored in registry.parser; what is added to it there is not enumerated"
        ]
    );
}

#[test]
fn argument_files_and_unpacked_options_are_named_or_reported() {
    let files = "\
import argparse
p = argparse.ArgumentParser(fromfile_prefix_chars='@')
p.add_argument('--x')
p.parse_args()
";
    assert_eq!(found(files, Family::Flag), ["--x", "@<file>"]);
    let unpacked = "\
import argparse
kw = {}
p = argparse.ArgumentParser()
p.add_argument('--a', **kw)
p.parse_args()
";
    assert_eq!(found(unpacked, Family::Flag), ["--a"]);
    assert_eq!(
        unresolved(unpacked, Family::Flag),
        ["option arguments are unpacked from a value; their names or actions are not known"]
    );
}

#[test]
fn a_parser_received_from_another_module_names_its_flags_and_says_so() {
    let source = "\
from base import parser
parser.add_argument('--extra')
";
    assert_eq!(found(source, Family::Flag), ["--extra"]);
    assert_eq!(
        unresolved(source, Family::Flag),
        ["flag is added to a parser that is not created in this file; its command is not known"]
    );
}

#[test]
fn click_context_settings_and_command_classes_are_sites() {
    let settings = "\
import click
@click.command(context_settings={'ignore_unknown_options': True})
@click.option('--x')
def cli(x): pass
cli()
";
    assert_eq!(found(settings, Family::Flag), ["--x"]);
    assert_eq!(
        unresolved(settings, Family::Flag),
        ["context_settings may accept arguments the command does not declare"]
    );
    let plain = "\
import click
@click.command(context_settings={'help_option_names': ['-h']})
def cli(): pass
cli()
";
    assert_eq!(unresolved(plain, Family::Flag), none());
    let class = "\
import click
from mine import Special
@click.group(cls=Special)
def cli(): pass
cli()
";
    let reason = "command class Special may add or rename commands and options";
    assert_eq!(unresolved(class, Family::Command), [reason]);
    assert_eq!(unresolved(class, Family::Flag), [reason]);
}

#[test]
fn typer_context_settings_are_a_site() {
    let source = "\
import typer
app = typer.Typer()
@app.command(context_settings={'allow_extra_args': True})
def go(): pass
@app.command()
def stop(): pass
app()
";
    assert_eq!(found(source, Family::Command), ["go", "stop"]);
    assert_eq!(
        unresolved(source, Family::Flag),
        ["context_settings may accept arguments the command does not declare"]
    );
}

#[test]
fn a_click_command_run_from_main_is_the_program() {
    let source = "\
import click
@click.command()
@click.option('--x')
def cli(x): pass
def main():
    cli()
main()
";
    assert_eq!(found(source, Family::Flag), ["--x"]);
    assert_eq!(unresolved(source, Family::Command), none());
    assert_eq!(unresolved(source, Family::Flag), none());
}

#[test]
fn settings_fields_follow_annotated_aliases_lists_and_ancestors() {
    let source = "\
from typing import Annotated
from pydantic import Field
from pydantic_settings import BaseSettings, SettingsConfigDict
class Base(BaseSettings):
    port: int = 1
    key: Annotated[str, Field(alias='API_TOKEN')] = ''
    host: str = Field('', env=['HOST', 'HOSTNAME'])
class Prod(Base):
    model_config = SettingsConfigDict(env_prefix='PROD_')
";
    assert_eq!(
        found(source, Family::Env),
        ["API_TOKEN", "HOST", "HOSTNAME", "PORT", "PROD_PORT"]
    );
    assert_eq!(unresolved(source, Family::Env), none());
}

#[test]
fn an_opaque_settings_config_is_a_site() {
    let source = "\
from pydantic_settings import BaseSettings
CONF = make()
class S(BaseSettings):
    model_config = CONF
    port: int = 1
";
    assert_eq!(
        unresolved(source, Family::Env),
        [
            "settings config is not a literal; how its fields are named is not known",
            "settings fields are read under a prefix that is not known"
        ]
    );
}

#[test]
fn a_class_inheriting_an_imported_settings_class_is_a_site() {
    let source = "\
from config import AppSettings
class Prod(AppSettings):
    debug: bool = False
";
    assert_eq!(
        unresolved(source, Family::Env),
        ["settings class inherits from imported AppSettings; its fields are not followed"]
    );
    let unrelated = "from shapes import Point\nclass P(Point):\n    x: int = 0\n";
    assert_eq!(unresolved(unrelated, Family::Env), none());
}

#[test]
fn many_references_to_a_tracked_parser_stay_linear() {
    let source = format!(
        "import argparse\np = argparse.ArgumentParser()\n{}p.parse_args()\n",
        "p.add_argument('--x')\n".repeat(DEEP)
    );
    assert_eq!(found(&source, Family::Flag), ["--x"]);
    let nested = format!(
        "import argparse\np = argparse.ArgumentParser()\nx = {}p{}\n",
        "(".repeat(DEEP),
        ")".repeat(DEEP)
    );
    let _ = run(&nested);
}

// ---- scopes, environment aliases, order of `parents=` -----------------------------------------

#[test]
fn a_name_reused_in_another_function_is_not_the_parser() {
    let source = "\
import argparse
import csv
def f():
    parser = argparse.ArgumentParser()
    parser.add_argument('--a')
    parser.parse_args()
def g(path):
    parser = csv.reader(open(path))
    parser.add_argument('--x')
class SomethingElse:
    pass
def h():
    parser = SomethingElse()
    parser.add_argument('--y')
";
    assert_eq!(found(source, Family::Flag), ["--a"]);
    assert_eq!(unresolved(source, Family::Flag), none());
}

#[test]
fn a_function_that_reuses_the_name_does_not_hide_the_parser() {
    let source = "\
import argparse
import csv
parser = argparse.ArgumentParser()
def g(path):
    parser = csv.reader(open(path))
    return list(parser)
parser.add_argument('--a')
def setup():
    global parser
    parser.add_argument('--b')
parser.parse_args()
";
    assert_eq!(found(source, Family::Flag), ["--a", "--b"]);
    assert_eq!(unresolved(source, Family::Flag), none());
}

#[test]
fn environment_aliases_are_read_in_their_own_scope() {
    let source = "\
import os
_env = os.environ
def g():
    _env = {}
    return _env['X']
def f():
    env = os.environ
    return env['A']
B = _env['B']
";
    assert_eq!(found(source, Family::Env), ["A", "B"]);
    assert_eq!(unresolved(source, Family::Env), none());
    let handed = "import os\ndef f():\n    env = os.environ\n    return env\n";
    assert_eq!(
        unresolved(handed, Family::Env),
        ["the whole environment is read, not named variables"]
    );
}

#[test]
fn a_parameter_or_local_named_like_a_module_hides_it() {
    let source = "\
import os
def f(os):
    return os.environ['X']
def g():
    os = Fake()
    return os.environ['Y']
Z = os.environ['Z']
";
    assert_eq!(found(source, Family::Env), ["Z"]);
    assert_eq!(unresolved(source, Family::Env), none());
}

#[test]
fn names_bound_at_run_time_are_a_site() {
    let source = "\
import argparse
p = argparse.ArgumentParser()
globals()['p'] = make()
p.add_argument('--a')
p.parse_args()
";
    let reason =
        "names are bound at run time (exec, globals()); which object a name holds is not known";
    assert_eq!(unresolved(source, Family::Flag), [reason]);
    assert_eq!(unresolved(source, Family::Command), [reason]);
}

#[test]
fn a_public_module_alias_of_the_environment_is_a_site() {
    for (name, source) in [
        ("env", "import os\nenv = os.environ\nA = env['A']\n"),
        (
            "environ",
            "import os\nenviron = os.environ\nA = environ.get('A')\n",
        ),
    ] {
        assert_eq!(found(source, Family::Env), ["A"], "{source}");
        assert_eq!(
            unresolved(source, Family::Env),
            [format!(
                "module-level alias {name} of the whole environment can be read from other modules"
            )]
        );
    }
    let listed = "import os\n__all__ = ['main']\nenv = os.environ\nA = env['A']\n";
    assert_eq!(found(listed, Family::Env), ["A"]);
    assert_eq!(unresolved(listed, Family::Env), none());
    for source in [
        "import os\nget = os.getenv\n",
        "import os\nget = os.environ.get\n",
    ] {
        assert_eq!(unresolved(source, Family::Env).len(), 1, "{source}");
    }
    let package = surface("pkg/__init__.py", "from os import environ\n");
    let reasons: Vec<String> = package.unresolved.into_iter().map(|u| u.reason).collect();
    assert_eq!(
        reasons,
        ["os.environ is exported as environ; what importers read is not enumerated"]
    );
}

#[test]
fn a_child_parser_inherits_only_the_flags_its_parent_had_when_it_was_created() {
    let ordered = "\
import argparse
common = argparse.ArgumentParser(add_help=False)
common.add_argument('--before')
p = argparse.ArgumentParser(parents=[common])
common.add_argument('--after')
p.parse_args()
";
    assert_eq!(found(ordered, Family::Flag), ["--before"]);
    assert_eq!(unresolved(ordered, Family::Flag), none());
    // The module's code comes before the functions it does not call yet.
    let module_first = "import argparse
common = argparse.ArgumentParser(add_help=False)
common.add_argument('--shared')
def main():
    p = argparse.ArgumentParser(parents=[common])
    p.parse_args()
main()
";
    assert_eq!(found(module_first, Family::Flag), ["--shared"]);
    assert_eq!(unresolved(module_first, Family::Flag), none());
    let reason = "parent parser flags may be added after this parser is created; which ones it inherits is not proven";
    for (flag, source) in [
        (
            "--after-main",
            "import argparse
common = argparse.ArgumentParser(add_help=False)
def main():
    p = argparse.ArgumentParser(parents=[common])
    p.parse_args()
main()
common.add_argument('--after-main')
",
        ),
        (
            "--late",
            "\
import argparse
common = argparse.ArgumentParser(add_help=False)
def extend():
    common.add_argument('--late')
p = argparse.ArgumentParser(parents=[common])
p.parse_args()
",
        ),
        (
            "--loop",
            "\
import argparse
common = argparse.ArgumentParser(add_help=False)
for _ in range(2):
    common.add_argument('--loop')
p = argparse.ArgumentParser(parents=[common])
p.parse_args()
",
        ),
        (
            "--maybe",
            "\
import argparse
import sys
common = argparse.ArgumentParser(add_help=False)
if sys.platform == 'linux':
    common.add_argument('--maybe')
p = argparse.ArgumentParser(parents=[common])
p.parse_args()
",
        ),
    ] {
        assert_eq!(found(source, Family::Flag), [flag], "{source}");
        assert_eq!(unresolved(source, Family::Flag), [reason], "{source}");
    }
}

// ---- unknown packages, call forms, dynamic loads ---------------------------------------------

fn unknown(source: &str) -> Vec<(String, u32)> {
    run(source).unknown_packages
}

#[test]
fn imported_packages_nothing_classifies_are_listed_once() {
    let source = "\
import os, sys, json
import argparse
import requests
import numpy as np
from . import local
from .sibling import thing
from mystery.sub import x
import mystery
def f():
    import otherpkg.inner
    import importlib
    importlib.import_module('plugin_pkg.cmds')
    __import__('legacy')
    importlib.import_module('.relative', __package__)
import click
import flask
import dotenv
import fire
";
    assert_eq!(
        unknown(source),
        [
            ("legacy".to_string(), 13),
            ("mystery".to_string(), 7),
            ("otherpkg".to_string(), 10),
            ("plugin_pkg".to_string(), 12),
        ]
    );
    let size = super::packages::inert_count();
    assert!((150..=250).contains(&size), "{size}");
}

#[test]
fn a_module_imported_by_a_computed_name_or_from_entry_points_is_a_site() {
    let source = "\
import importlib
for name in ['a', 'b']:
    importlib.import_module('cmds.' + name)
";
    let reason = "a module is imported by a computed name; what it declares is not enumerated";
    for family in [Family::Command, Family::Flag, Family::Route, Family::Env] {
        assert_eq!(unresolved(source, family), [reason]);
    }
    let plugins = "\
from importlib.metadata import entry_points
for ep in entry_points(group='app.commands'):
    ep.load()
";
    assert_eq!(unresolved(plugins, Family::Command).len(), 1);
    assert_eq!(unresolved(plugins, Family::Flag).len(), 1);
}

#[test]
fn a_click_class_that_supplies_commands_is_a_site() {
    let source = "\
import click
class Plugins(click.MultiCommand):
    def list_commands(self, ctx):
        return []
    def get_command(self, ctx, name):
        return None
cli = Plugins()
";
    let reason = "class Plugins extends click.MultiCommand; the commands and options it supplies are not enumerated";
    assert!(unresolved(source, Family::Command).contains(&reason.to_string()));
    assert!(unresolved(source, Family::Flag).contains(&reason.to_string()));
}

#[test]
fn click_auto_envvar_prefix_is_an_environment_site() {
    let reason = "options are read from environment variables under auto_envvar_prefix; their names are not enumerated";
    for source in [
        "import click\n@click.command()\n@click.option('--name')\ndef cli(name): pass\ncli(auto_envvar_prefix='GREETER')\n",
        "import click\n@click.command()\n@click.option('--name')\ndef cli(name): pass\ncli.main(auto_envvar_prefix='GREETER')\n",
        "import click\n@click.command(context_settings={'auto_envvar_prefix': 'GREETER'})\n@click.option('--name')\ndef cli(name): pass\ncli()\n",
    ] {
        assert_eq!(unresolved(source, Family::Env), [reason], "{source}");
    }
}

#[test]
fn flask_decorators_called_by_hand_are_routes() {
    let source = "\
from flask import Flask
app = Flask(__name__)
def secret(): pass
def form(): pass
app.get('/g')(secret)
app.route('/x', methods=['POST', 'PUT'])(form)
";
    assert_eq!(
        found(source, Family::Route),
        ["GET /g", "POST /x", "PUT /x"]
    );
    assert_eq!(
        detail(source, Family::Route, "GET /g").as_deref(),
        Some("handler secret")
    );
}

#[test]
fn routes_on_objects_from_elsewhere_are_never_dropped() {
    let factory = "\
import views
def register(app):
    app.add_url_rule('/login', view_func=views.login)
    @app.route('/home')
    def home(): pass
";
    assert_eq!(found(factory, Family::Route), ["GET /home", "GET /login"]);
    let relative = "\
from .web import bp
from . import views
@bp.get('items')
def items(): pass
bp.add_api_route('stats', views.stats)
bp.add_route('x', views.x)
";
    assert_eq!(found(relative, Family::Route), none());
    assert_eq!(
        unresolved(relative, Family::Route),
        [
            "a route may be declared on an object whose origin is not known in this file",
            "a route may be declared on an object whose origin is not known in this file",
            "a route may be declared on an object whose origin is not known in this file"
        ]
    );
}

#[test]
fn a_computed_route_method_is_a_site() {
    let reason = "route method is computed (getattr); the routes it declares are not enumerated";
    let computed = "\
from fastapi import APIRouter
router = APIRouter()
def h(): pass
for m in ('get', 'post'):
    getattr(router, m)('/x')(h)
";
    assert_eq!(unresolved(computed, Family::Route), [reason]);
    let param = "def setup(app, method, view):\n    getattr(app, method)('/y')(view)\n";
    assert_eq!(unresolved(param, Family::Route), [reason]);
}

#[test]
fn the_environment_given_to_a_loader_or_an_attribute_is_a_site() {
    for source in [
        "import os\nfrom conf import load\nload(env=os.environ)\n",
        "import os\nclass C:\n    def __init__(self):\n        self.env = os.environ\n    def port(self):\n        return self.env['PORT']\n",
        "import os\nfrom conf import Config\ncfg = Config(os.environ)\n",
    ] {
        assert_eq!(
            unresolved(source, Family::Env),
            ["the whole environment is read, not named variables"],
            "{source}"
        );
    }
}

// ---- included views, aliases, servers, expansions, star imports, dynamic code ----------------

/// All the surface families of a snippet: the reasons of the sites, sorted, by family.
fn sites(source: &str) -> Vec<(Family, String)> {
    let mut out: Vec<(Family, String)> = run(source)
        .unresolved
        .into_iter()
        .filter(|u| u.family != Family::Export)
        .map(|u| (u.family, u.reason))
        .collect();
    out.sort_by(|a, b| (format!("{:?}", a.0), &a.1).cmp(&(format!("{:?}", b.0), &b.1)));
    out
}

#[test]
fn a_django_view_that_is_an_include_without_include_is_mounted_under_a_prefix() {
    let admin = "\
from django.contrib import admin
from django.urls import path
urlpatterns = [path('admin/', admin.site.urls), path('x/', views.x)]
";
    assert_eq!(found(admin, Family::Route), ["ANY /x/"]);
    assert_eq!(
        unresolved(admin, Family::Route),
        [
            "routes are mounted under a prefix (path() view admin.site.urls); listed paths under it are relative"
        ]
    );
    let tuple = "\
from django.urls import path
api_patterns = [path('items/', views.items)]
urlpatterns = [path('api/', (api_patterns, 'api', 'api'))]
";
    assert_eq!(found(tuple, Family::Route), ["ANY /api/items/"]);
    assert_eq!(unresolved(tuple, Family::Route), none());
    let list = "\
from django.urls import path
urlpatterns = [path('api/', [path('a/', v), path('b/', w)])]
";
    // A list in the file made of path(): tracked, no site, and nothing at the root.
    assert_eq!(found(list, Family::Route), ["ANY /api/a/", "ANY /api/b/"]);
    assert_eq!(unresolved(list, Family::Route), none());
    let unknown_call = "\
from django.urls import path, re_path
urlpatterns = [path('p/', make_urls()), re_path(r'^r/', other.urls)]
";
    assert_eq!(found(unknown_call, Family::Route), none());
    let reasons = unresolved(unknown_call, Family::Route);
    assert!(
        reasons
            .iter()
            .any(|r| r.contains("path() view make_urls()")),
        "{reasons:?}"
    );
    assert!(
        reasons.iter().any(|r| r == "route is a regular expression"),
        "{reasons:?}"
    );
    // Control: an ordinary view stays a route, with no site.
    let plain = "\
from django.urls import path
urlpatterns = [path('x/', views.x)]
";
    assert_eq!(found(plain, Family::Route), ["ANY /x/"]);
    assert_eq!(unresolved(plain, Family::Route), none());
}

#[test]
fn a_route_decorator_alias_declares_routes() {
    let flask = "\
from flask import Flask
app = Flask(__name__)
route = app.route
@route('/a')
def a(): pass
@app.route('/b')
def b(): pass
";
    assert_eq!(found(flask, Family::Route), ["GET /a", "GET /b"]);
    let fastapi = "\
from fastapi import FastAPI
app = FastAPI()
get = app.get
post = app.post
@get('/g')
def g(): pass
@post('/p')
def p(): pass
";
    assert_eq!(found(fastapi, Family::Route), ["GET /g", "POST /p"]);
    assert_eq!(unresolved(fastapi, Family::Route), none());
    // A route method passed as a value: a site.
    let passed = "\
from flask import Flask
app = Flask(__name__)
register(app.route)
";
    assert_eq!(
        unresolved(passed, Family::Route),
        ["route method app.route is used as a value; the routes it declares are not enumerated"]
    );
}

#[test]
fn stdlib_servers_outside_http_server_are_sites() {
    let xmlrpc = "\
from xmlrpc.server import SimpleXMLRPCServer
server = SimpleXMLRPCServer(('localhost', 8000))
server.register_function(pow)
server.serve_forever()
";
    assert_eq!(
        unresolved(xmlrpc, Family::Route),
        [
            "a server is started with xmlrpc.server.SimpleXMLRPCServer; what it serves is not enumerated"
        ]
    );
    for source in [
        "import socketserver\ns = socketserver.ThreadingTCPServer(('', 1), H)\n",
        "from wsgiref.simple_server import make_server\nmake_server('', 8000, app).serve_forever()\n",
        "import asyncio\nasync def main():\n    await asyncio.start_server(handle, '0.0.0.0', 8888)\n",
        "import socket\ns = socket.socket()\ns.bind(('', 1))\ns.listen()\nc, a = s.accept()\n",
        "import socket\ns = socket.create_server(('', 1))\n",
        "import asyncio\nasync def m(loop):\n    await loop.create_server(P, port=1)\n",
    ] {
        assert!(!unresolved(source, Family::Route).is_empty(), "{source}");
        assert_eq!(found(source, Family::Route), none(), "{source}");
    }
    // Control: an xmlrpc client does not open a server.
    let client = "import xmlrpc.client\np = xmlrpc.client.ServerProxy('http://x')\n";
    assert_eq!(unresolved(client, Family::Route), none());
}

#[test]
fn variables_expanded_by_a_shell_or_expandvars_are_read() {
    let source = "\
import os, subprocess
a = os.path.expandvars('$HOME/${CACHE_DIR}/x')
os.system('echo $GREETING')
os.popen('ls $LS_DIR')
subprocess.run('make $TARGET', shell=True)
subprocess.run(['echo', '$NOT_EXPANDED'])
subprocess.run('echo $1 $? $$ $(date) && X=1 && echo $X', shell=True)
";
    assert_eq!(
        found(source, Family::Env),
        ["CACHE_DIR", "GREETING", "HOME", "LS_DIR", "TARGET"]
    );
    assert_eq!(unresolved(source, Family::Env), none());
    let computed = "import os\nos.system(cmd)\nos.path.expandvars(p)\n";
    assert_eq!(unresolved(computed, Family::Env).len(), 2);
    assert_eq!(found(computed, Family::Env), none());
}

#[test]
fn a_star_import_from_os_binds_getenv_and_environ() {
    let source = "\
from os import *
a = getenv('A')
b = environ['B']
";
    assert_eq!(found(source, Family::Env), ["A", "B"]);
    assert_eq!(sites(source), []);
    let local = "from mymodule import *\n";
    let families: Vec<Family> = sites(local).into_iter().map(|(f, _)| f).collect();
    for family in [Family::Command, Family::Flag, Family::Route, Family::Env] {
        assert!(families.contains(&family), "{family:?} {families:?}");
    }
    // Control: a star import of an inert stdlib module leaves nothing.
    assert_eq!(sites("from math import *\n"), []);
}

#[test]
fn ready_made_click_options_are_named() {
    let source = "\
import click
@click.command()
@click.password_option()
@click.confirmation_option(prompt='Sure?')
@click.version_option('1.0')
@click.help_option('--aide')
@click.option('--x')
def cli(password, x): pass
cli()
";
    assert_eq!(
        found(source, Family::Flag),
        ["--aide", "--password", "--version", "--x", "--yes"]
    );
    assert_eq!(unresolved(source, Family::Flag), none());
    let unknown = "\
import click
@click.command()
@click.some_future_option()
def cli(): pass
cli()
";
    assert_eq!(
        unresolved(unknown, Family::Flag),
        ["decorator click.some_future_option may add options that are not enumerated"]
    );
    // Control: pass_context adds nothing.
    let neutral = "\
import click
@click.command()
@click.pass_context
def cli(ctx): pass
cli()
";
    assert_eq!(unresolved(neutral, Family::Flag), none());
}

#[test]
fn settings_that_parse_the_command_line_are_flag_and_command_sites() {
    let source = "\
from pydantic_settings import BaseSettings, SettingsConfigDict
class S(BaseSettings):
    model_config = SettingsConfigDict(cli_parse_args=True)
    name: str = 'x'
";
    let reason = "settings parse the command line (cli_parse_args); their flags and subcommands are not enumerated";
    assert_eq!(unresolved(source, Family::Flag), [reason]);
    assert_eq!(unresolved(source, Family::Command), [reason]);
    assert_eq!(found(source, Family::Env), ["NAME"]);
    let at_call = "\
from pydantic_settings import BaseSettings
class S(BaseSettings):
    name: str = 'x'
s = S(_cli_parse_args=True)
";
    assert_eq!(unresolved(at_call, Family::Flag), [reason]);
    // Control: cli_parse_args=False says nothing.
    let off = source.replace("cli_parse_args=True", "cli_parse_args=False");
    assert_eq!(unresolved(&off, Family::Flag), none());
    assert_eq!(unresolved(&off, Family::Env), none());
}

#[test]
fn settings_that_rename_fields_or_choose_sources_are_env_sites() {
    let renamed = "\
from pydantic_settings import BaseSettings, SettingsConfigDict
from pydantic.alias_generators import to_camel
class S(BaseSettings):
    model_config = SettingsConfigDict(alias_generator=to_camel)
    api_key: str
class T(S):
    model_config = SettingsConfigDict(case_sensitive=True)
    other: str
";
    assert_eq!(found(renamed, Family::Env), none());
    let reason = "settings config alias_generator renames the fields; the variables they are read from are not enumerated";
    assert_eq!(unresolved(renamed, Family::Env), [reason, reason]);
    let sources = "\
from pydantic_settings import BaseSettings
class S(BaseSettings):
    name: str
    @classmethod
    def settings_customise_sources(cls, settings_cls, init, env, dotenv, secrets):
        return (init,)
";
    let why =
        "settings sources are chosen by code; the variables and flags they read are not enumerated";
    assert_eq!(unresolved(sources, Family::Env), [why]);
    assert_eq!(unresolved(sources, Family::Flag), [why]);
    let unknown_key = "\
from pydantic_settings import BaseSettings, SettingsConfigDict
class S(BaseSettings):
    model_config = SettingsConfigDict(env_prefix_target='all', env_file='.env')
    name: str
";
    assert_eq!(
        unresolved(unknown_key, Family::Env),
        [
            "settings config env_prefix_target is not followed; it may change which variables are read"
        ]
    );
}

#[test]
fn a_package_that_reads_the_environment_is_no_longer_inert() {
    let source = "import psycopg2\nimport math\nimport numpy\n";
    assert_eq!(unknown(source), [("psycopg2".to_string(), 1)]);
}

#[test]
fn code_run_from_a_string_is_a_site_on_every_surface_family() {
    let source = "\
import runpy
ns = {}
exec(open('plugin.py').read(), ns)
runpy.run_path('tool.py')
";
    let all = sites(source);
    for family in [Family::Command, Family::Flag, Family::Route, Family::Env] {
        for what in ["exec", "runpy.run_path"] {
            let reason = format!(
                "code is run from a string or another file ({what}); what it declares or reads is not enumerated"
            );
            assert!(all.contains(&(family, reason)), "{family:?} {what} {all:?}");
        }
    }
    // Control: an exec method of another object (SQL cursor) is not Python code.
    assert_eq!(sites("cursor.execute('x')\nq.exec('y')\n"), []);
    // A local function named eval is not eval.
    assert_eq!(sites("def eval(x): return x\neval('1')\n"), []);
}

#[test]
fn a_partial_route_constructor_is_a_site() {
    let source = "\
from functools import partial
from starlette.applications import Starlette
from starlette.routing import Route
R = partial(Route, methods=['GET'])
app = Starlette(routes=[R('/b', h), Route('/a', h)])
";
    assert_eq!(found(source, Family::Route), ["GET /a"]);
    assert_eq!(
        unresolved(source, Family::Route),
        ["route constructor Route is used as a value; the routes it builds are not enumerated"]
    );
}

// ---- extended pattern lists, context_settings, argparse methods, PATH ------------------------

#[test]
fn a_mounted_pattern_list_extended_by_a_value_is_a_site() {
    let reason = |name: &str| format!("{name} is not built from a literal list of path() calls");
    let base = "\
from django.urls import path
api = [path('a/', v)]
EXTRA
urlpatterns = [path('api/', (api, 'api', 'api'))]
";
    // Control: the list alone is tracked, with no site.
    let plain = base.replace("EXTRA\n", "");
    assert_eq!(found(&plain, Family::Route), ["ANY /api/a/"]);
    assert_eq!(unresolved(&plain, Family::Route), none());
    for extra in [
        "api += more",
        "api.extend(more)",
        "api.append(make())",
        "api = api + more",
    ] {
        let source = base.replace("EXTRA", extra);
        assert_eq!(found(&source, Family::Route), ["ANY /api/a/"], "{extra}");
        assert_eq!(
            unresolved(&source, Family::Route),
            [reason("api")],
            "{extra}"
        );
    }
    // A literal pattern added stays a route, under the prefix.
    let literal = base.replace("EXTRA", "api.append(path('b/', w))");
    assert_eq!(
        found(&literal, Family::Route),
        ["ANY /api/a/", "ANY /api/b/"]
    );
    assert_eq!(unresolved(&literal, Family::Route), none());
    // The other uses that can change the list.
    for (extra, why) in [
        (
            "api.remove(x)",
            "api.remove() changes the patterns; the routes it serves are not enumerated",
        ),
        (
            "api[0] = x",
            "api is used where its patterns may change; the routes added or removed there are not enumerated",
        ),
        (
            "register(api)",
            "api is used where its patterns may change; the routes added or removed there are not enumerated",
        ),
    ] {
        let source = base.replace("EXTRA", extra);
        assert_eq!(unresolved(&source, Family::Route), [why], "{extra}");
    }
    // `urlpatterns` too.
    let root = "\
from django.urls import path
urlpatterns = [path('x/', v)]
urlpatterns.extend(more)
";
    assert_eq!(unresolved(root, Family::Route), [reason("urlpatterns")]);
    let read = "\
from django.urls import path
urlpatterns = [path('x/', v)]
n = len(urlpatterns)
for p in urlpatterns: print(p)
";
    assert_eq!(unresolved(read, Family::Route), none());
}

#[test]
fn click_context_settings_keys_are_read_one_by_one() {
    let help = "\
import click
@click.command(context_settings={'help_option_names': ['-h', '--help'], 'show_default': True})
@click.option('--x')
def cli(x): pass
cli()
";
    assert_eq!(found(help, Family::Flag), ["--help", "--x"]);
    assert_eq!(detail(help, Family::Flag, "--help").as_deref(), Some("-h"));
    assert_eq!(unresolved(help, Family::Flag), none());
    let named = "\
import click
CONTEXT_SETTINGS = dict(help_option_names=['-h', '--aide'])
@click.command(context_settings=CONTEXT_SETTINGS)
def cli(): pass
cli()
";
    assert_eq!(found(named, Family::Flag), ["--aide"]);
    assert_eq!(unresolved(named, Family::Flag), none());
    for (settings, why) in [
        (
            "{'token_normalize_func': lambda x: x.lower()}",
            "token_normalize_func changes how options are matched; the spellings accepted are not enumerated",
        ),
        (
            "{'some_future_key': 1}",
            "context_settings key some_future_key is not followed; it may change the options the command accepts",
        ),
        (
            "make_settings()",
            "context_settings may accept arguments the command does not declare",
        ),
        (
            "{'help_option_names': NAMES}",
            "help_option_names is not a list of string literals",
        ),
    ] {
        let source = format!(
            "import click\n@click.command(context_settings={settings})\ndef cli(): pass\ncli()\n"
        );
        assert_eq!(unresolved(&source, Family::Flag), [why], "{settings}");
    }
    let group = "\
import click
@click.group(context_settings={'help_option_names': ['-h']})
def cli(): pass
@cli.command()
def sub(): pass
cli()
";
    assert_eq!(found(group, Family::Flag), ["-h"]);
    assert_eq!(
        unresolved(group, Family::Flag),
        [
            "help_option_names of a group also name the help options of its subcommands; they are not listed there"
        ]
    );
}

#[test]
fn an_argparse_method_the_detector_does_not_read_is_a_site() {
    let source = "\
import argparse
p = argparse.ArgumentParser()
p.add_argument('--x')
p.set_defaults(x=1)
p.print_help()
p.custom_options()
sub = p.add_subparsers()
sub.add_parser('go')
sub.custom_command()
g = p.add_argument_group('g')
g.add_argument('--y')
g.mystery()
p.parse_args()
";
    let mut want = vec![
        "argparse method custom_command() is not followed; it may add options that are not enumerated",
        "argparse method custom_options() is not followed; it may add options that are not enumerated",
        "argparse method mystery() is not followed; it may add options that are not enumerated",
    ];
    want.sort_unstable();
    assert_eq!(unresolved(source, Family::Flag), want);
    assert_eq!(
        unresolved(source, Family::Command),
        [
            "argparse method custom_command() is not followed; it may add options that are not enumerated"
        ]
    );
    // Control: the methods with no effect stay silent.
    let inert = "\
import argparse
p = argparse.ArgumentParser()
p.add_argument('--x')
p.set_defaults(x=1)
p.print_usage()
p.format_help()
p.register('type', 'n', int)
p.parse_args()
";
    assert_eq!(unresolved(inert, Family::Flag), none());
    assert_eq!(found(inert, Family::Flag), ["--x"]);
}

#[test]
fn which_and_get_exec_path_read_path() {
    let source = "\
import os, shutil, subprocess
a = shutil.which('git')
b = os.get_exec_path()
subprocess.run(['git', 'status'])
";
    assert_eq!(found(source, Family::Env), ["PATH", "PATH", "PATHEXT"]);
    assert_eq!(
        detail(source, Family::Env, "PATHEXT").as_deref(),
        Some("read by shutil.which on Windows")
    );
    // Controls: a given path, a program named by its path, a process started.
    let silent = "\
import os, shutil, subprocess
a = shutil.which('git', path='/opt/bin')
b = shutil.which('/usr/bin/git')
c = os.get_exec_path({'PATH': '/x'})
subprocess.run(['git', 'status'])
os.execvp('git', ['git'])
";
    assert_eq!(found(silent, Family::Env), none());
    assert_eq!(unresolved(silent, Family::Env), none());
}

#[test]
fn a_prefix_chars_other_than_the_default_is_a_flag_site_on_a_parser_and_on_a_subparser() {
    let sites = |text: &str| {
        let source = format!(
            "import argparse\np = argparse.ArgumentParser(prog='t')\nsub = p.add_subparsers()\n{text}\n"
        );
        unresolved(&source, Family::Flag)
    };
    let other = "options may be written with other prefix characters than `-`; \
                 what an argument means on the command line is not known";
    // The default written explicitly, or a parser without `prefix_chars`: no site.
    assert_eq!(sites("sub.add_parser('a', prefix_chars='-')"), none());
    assert_eq!(sites("sub.add_parser('a')"), none());
    // Another set, on a subparser or on the parser: a flag site.
    assert_eq!(sites("sub.add_parser('a', prefix_chars='-+')"), [other]);
    assert_eq!(
        sites("q = argparse.ArgumentParser(prefix_chars='+')"),
        [other]
    );
    // Unreadable: a site too.
    assert_eq!(
        sites("sub.add_parser('a', prefix_chars=CHARS)"),
        ["prefix_chars is not a string literal; options are not told from positionals"]
    );
}

#[test]
fn keyword_arguments_unpacked_into_a_parser_are_a_flag_site() {
    // A `prefix_chars` can hide in `**kwargs`, on `ArgumentParser(...)` as on
    // `add_parser(...)`.
    let reason = "parser options are unpacked from a value; its parents and prefixes are not known";
    let one = |text: &str| {
        let source = format!(
            "import argparse\nKW = {{}}\np = argparse.ArgumentParser(prog='t')\nsub = p.add_subparsers()\n{text}\n"
        );
        unresolved(&source, Family::Flag)
    };
    assert_eq!(one("sub.add_parser('a', **KW)"), [reason]);
    assert_eq!(one("q = argparse.ArgumentParser(**KW)"), [reason]);
    assert_eq!(one("sub.add_parser('a', help='x')"), none());
}
