//! The obligation ledger of Python programs: commands, flags, routes and environment variables
//! read from the source of small fixtures, never from a run.

use std::path::{Path, PathBuf};

use rust_anything::lang::Lang;
use rust_anything::obligations::{self, Completeness, Family, Ledger, Obligation};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn ledger(name: &str) -> Ledger {
    let ledger = obligations::ledger(&fixture(name), None).unwrap();
    assert_eq!(ledger.language, Lang::Python, "{name}");
    ledger
}

/// The ids of one family, in ledger order.
fn ids(ledger: &Ledger, family: Family) -> Vec<&str> {
    ledger
        .obligations
        .iter()
        .filter(|o| o.family == family)
        .map(|o| o.id.as_str())
        .collect()
}

fn of<'l>(ledger: &'l Ledger, id: &str) -> &'l Obligation {
    ledger
        .obligations
        .iter()
        .find(|o| o.id == id)
        .unwrap_or_else(|| panic!("no obligation {id} in {:#?}", ledger.obligations))
}

fn completeness(ledger: &Ledger, family: Family) -> Completeness {
    ledger
        .families
        .iter()
        .find(|f| f.family == family)
        .unwrap()
        .completeness
}

fn unresolved(ledger: &Ledger, family: Family) -> Vec<(&str, &str)> {
    ledger
        .unresolved
        .iter()
        .filter(|u| u.family == family)
        .map(|u| (u.site.as_str(), u.reason.as_str()))
        .collect()
}

#[test]
fn an_argparse_cli_lists_commands_flags_and_environment_variables() {
    let ledger = ledger("obligations-py-cli");
    assert_eq!(ledger.shape, "cli");
    assert_eq!(
        ids(&ledger, Family::Command),
        ["command:tool/cli.py#build", "command:tool/cli.py#serve"]
    );
    assert_eq!(
        ids(&ledger, Family::Flag),
        [
            "flag:tool/cli.py#--verbose",
            "flag:tool/cli.py#build/--fast",
            "flag:tool/cli.py#build/--out",
            "flag:tool/cli.py#build/<source>",
            "flag:tool/cli.py#serve/--host",
            "flag:tool/cli.py#serve/--port",
        ]
    );
    // Only reads count: the write of TOOL_STARTED and the `env=os.environ` hand-down do not.
    assert_eq!(
        ids(&ledger, Family::Env),
        ["env:PORT", "env:TOOL_DEBUG", "env:TOOL_HOME"]
    );
    for family in [Family::Command, Family::Flag, Family::Env] {
        assert_eq!(
            completeness(&ledger, family),
            Completeness::Enumerated,
            "{family:?}"
        );
    }
    assert_eq!(
        completeness(&ledger, Family::Route),
        Completeness::NoneFound
    );
    assert!(ledger.unresolved.is_empty(), "{:?}", ledger.unresolved);
}

#[test]
fn a_flag_names_its_site_its_other_spellings_and_its_default() {
    let ledger = ledger("obligations-py-cli");
    let port = of(&ledger, "flag:tool/cli.py#serve/--port");
    assert_eq!(port.name, "--port");
    assert_eq!(port.site, "tool/cli.py:14");
    assert_eq!(port.detail.as_deref(), Some("-p"));
    assert_eq!(
        of(&ledger, "command:tool/cli.py#serve").detail.as_deref(),
        Some("aliases: s")
    );
    assert_eq!(
        of(&ledger, "env:PORT").detail.as_deref(),
        Some("default \"8080\"")
    );
    assert_eq!(of(&ledger, "env:PORT").site, "tool/settings.py:7");
}

#[test]
fn a_click_group_lists_nested_commands_and_scoped_options() {
    let ledger = ledger("obligations-py-click");
    assert_eq!(
        ids(&ledger, Family::Command),
        [
            "command:shop/cli.py#db",
            "command:shop/cli.py#db migrate",
            "command:shop/cli.py#import",
            "command:shop/cli.py#serve-now",
        ]
    );
    assert_eq!(
        ids(&ledger, Family::Flag),
        [
            "flag:shop/cli.py#--debug",
            "flag:shop/cli.py#db migrate/--steps",
            "flag:shop/cli.py#import/--dry-run",
            "flag:shop/cli.py#import/<path>",
            "flag:shop/cli.py#serve-now/--port",
        ]
    );
    assert_eq!(ids(&ledger, Family::Env), ["env:SHOP_PORT"]);
    assert_eq!(
        of(&ledger, "flag:shop/cli.py#--debug").detail.as_deref(),
        Some("--no-debug")
    );
    assert_eq!(
        of(&ledger, "flag:shop/cli.py#serve-now/--port")
            .detail
            .as_deref(),
        Some("-p")
    );
    for family in [Family::Command, Family::Flag, Family::Env] {
        assert_eq!(completeness(&ledger, family), Completeness::Enumerated);
    }
}

#[test]
fn a_typer_app_lists_its_sub_application_commands() {
    let ledger = ledger("obligations-py-typer");
    assert_eq!(
        ids(&ledger, Family::Command),
        [
            "command:app.py#hello",
            "command:app.py#users",
            "command:app.py#users add"
        ]
    );
    assert_eq!(
        ids(&ledger, Family::Flag),
        [
            "flag:app.py#--verbose",
            "flag:app.py#hello/--shout",
            "flag:app.py#hello/<name>",
            "flag:app.py#users add/--admin",
            "flag:app.py#users add/<name>",
        ]
    );
    assert_eq!(
        of(&ledger, "flag:app.py#hello/--shout").detail.as_deref(),
        Some("--quiet")
    );
    assert_eq!(
        of(&ledger, "flag:app.py#users add/--admin")
            .detail
            .as_deref(),
        Some("--no-admin")
    );
    assert_eq!(
        completeness(&ledger, Family::Command),
        Completeness::Enumerated
    );
    assert_eq!(
        completeness(&ledger, Family::Flag),
        Completeness::Enumerated
    );
}

#[test]
fn a_flask_server_lists_routes_and_reports_the_dynamic_one() {
    let ledger = ledger("obligations-py-server");
    assert_eq!(ledger.shape, "server");
    assert_eq!(
        ids(&ledger, Family::Route),
        [
            "route:shop/app.py#DELETE /items/<name>",
            "route:shop/app.py#GET /",
            "route:shop/app.py#GET /users",
            "route:shop/app.py#GET /users/<int:user_id>",
            "route:shop/app.py#POST /users",
        ]
    );
    assert_eq!(
        of(&ledger, "route:shop/app.py#POST /users")
            .detail
            .as_deref(),
        Some("handler users")
    );
    assert_eq!(completeness(&ledger, Family::Route), Completeness::Partial);
    assert_eq!(
        unresolved(&ledger, Family::Route),
        [("shop/app.py:30", "route path is not a string literal")]
    );
    assert_eq!(ids(&ledger, Family::Env), ["env:API_PREFIX", "env:PORT"]);
    assert_eq!(completeness(&ledger, Family::Env), Completeness::Enumerated);
    assert_eq!(
        completeness(&ledger, Family::Command),
        Completeness::NoneFound
    );
}

#[test]
fn raw_argv_and_a_raw_http_server_leave_commands_flags_and_routes_unknown() {
    let ledger = ledger("obligations-py-raw");
    for family in [Family::Command, Family::Flag, Family::Route] {
        assert_eq!(
            completeness(&ledger, family),
            Completeness::Unknown,
            "{family:?}"
        );
        assert!(ids(&ledger, family).is_empty());
    }
    assert_eq!(
        unresolved(&ledger, Family::Flag),
        [("rawtool/main.py:14", "sys.argv is read directly")]
    );
    assert_eq!(
        unresolved(&ledger, Family::Command),
        [("rawtool/main.py:14", "sys.argv is read directly")]
    );
    let routes = unresolved(&ledger, Family::Route);
    assert_eq!(routes.len(), 2, "{routes:?}");
    assert!(
        routes
            .iter()
            .all(|(_, reason)| reason.contains("raw http server"))
    );
    assert_eq!(completeness(&ledger, Family::Env), Completeness::NoneFound);
}

#[test]
fn the_hand_written_python_cli_is_not_silently_empty() {
    let ledger = ledger("cli/python");
    assert_eq!(ledger.shape, "cli");
    assert!(ids(&ledger, Family::Command).is_empty());
    assert!(ids(&ledger, Family::Flag).is_empty());
    assert_eq!(
        completeness(&ledger, Family::Command),
        Completeness::Unknown
    );
    assert_eq!(completeness(&ledger, Family::Flag), Completeness::Unknown);
    assert_eq!(
        unresolved(&ledger, Family::Flag),
        [("tcli.py:52", "sys.argv is read directly")]
    );
    assert_eq!(
        unresolved(&ledger, Family::Command),
        [("tcli.py:52", "sys.argv is read directly")]
    );
}

#[test]
fn the_hand_written_python_server_reports_its_raw_handler_and_reads_port() {
    let ledger = ledger("http/python");
    assert_eq!(ledger.shape, "server");
    assert!(ids(&ledger, Family::Route).is_empty());
    assert_eq!(completeness(&ledger, Family::Route), Completeness::Unknown);
    let routes = unresolved(&ledger, Family::Route);
    assert_eq!(
        routes.iter().map(|(site, _)| *site).collect::<Vec<_>>(),
        ["server.py:9", "server.py:24", "server.py:48"]
    );
    assert_eq!(ids(&ledger, Family::Env), ["env:PORT"]);
    assert_eq!(
        of(&ledger, "env:PORT").detail.as_deref(),
        Some("default \"8080\"")
    );
    assert_eq!(completeness(&ledger, Family::Env), Completeness::Enumerated);
}

fn written(tag: &str, files: &[(&str, &str)]) -> Ledger {
    let root = std::env::temp_dir().join(format!(
        "rust-anything-obligations-py-{}-{tag}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    for (rel, text) in files {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    let ledger = obligations::ledger(&root, None).unwrap();
    std::fs::remove_dir_all(&root).unwrap();
    ledger
}

#[test]
fn chained_assignments_match_blocks_and_type_aliases_are_exports() {
    let ledger = written(
        "forms",
        &[
            ("pyproject.toml", "[project]\nname = \"pkg\"\n"),
            ("pkg/__init__.py", ""),
            (
                "pkg/mod.py",
                "import sys\napplication = app = object()\nclass C:\n    X = Y = 1\nif sys.version_info > (3,):\n    P = Q = 1\nmatch sys.platform:\n    case \"linux\":\n        def md(): pass\ntype J = int\ntype K[T] = list[T]\ni: int\n",
            ),
        ],
    );
    let exports = ids(&ledger, Family::Export);
    for name in ["application", "app", "C.X", "C.Y", "P", "Q", "md", "J", "K"] {
        let id = format!("export:pkg/mod.py#{name}");
        assert!(exports.contains(&id.as_str()), "{id}: {exports:?}");
    }
    assert!(!exports.contains(&"export:pkg/mod.py#i"), "{exports:?}");
    assert_eq!(
        completeness(&ledger, Family::Export),
        Completeness::Complete
    );
}

#[test]
fn exec_at_the_module_level_leaves_the_exports_incomplete() {
    let ledger = written(
        "exec",
        &[
            ("pyproject.toml", "[project]\nname = \"pkg\"\n"),
            ("pkg/__init__.py", ""),
            ("pkg/mod.py", "exec(\"dyn = 1\")\n"),
        ],
    );
    assert_ne!(
        completeness(&ledger, Family::Export),
        Completeness::Complete
    );
    assert!(
        unresolved(&ledger, Family::Export)
            .iter()
            .any(|(_, reason)| reason.contains("`exec`")),
        "{:?}",
        ledger.unresolved
    );
}
