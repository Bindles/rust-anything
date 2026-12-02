//! The TypeScript/JavaScript surface detector of the obligation registry, end to end: commands,
//! flags, routes and environment variables read in example repositories.

use std::path::{Path, PathBuf};

use rust_anything::obligations::{self, Completeness, Family, Ledger, Obligation};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn ledger(name: &str) -> Ledger {
    obligations::ledger(&fixture(name), None).unwrap()
}

/// The ids of a family, sorted.
fn ids(ledger: &Ledger, family: Family) -> Vec<&str> {
    ledger
        .obligations
        .iter()
        .filter(|o| o.family == family)
        .map(|o| o.id.as_str())
        .collect()
}

fn of(ledger: &Ledger, id: &str) -> Obligation {
    ledger
        .obligations
        .iter()
        .find(|o| o.id == id)
        .unwrap_or_else(|| panic!("no obligation {id} in {:#?}", ledger.obligations))
        .clone()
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
fn a_commander_app_lists_every_command_flag_and_variable() {
    let ledger = ledger("obligations-ts-cli");
    assert_eq!(ledger.shape, "cli");
    assert_eq!(
        ids(&ledger, Family::Command),
        ["command:src/cli.ts#build", "command:src/cli.ts#serve"]
    );
    assert_eq!(
        ids(&ledger, Family::Flag),
        [
            "flag:src/cli.ts#--no-color",
            "flag:src/cli.ts#--verbose",
            "flag:src/cli.ts#build/--out",
            "flag:src/cli.ts#build/--watch",
            "flag:src/cli.ts#serve/--host",
            "flag:src/cli.ts#serve/--port",
            // A positional is a flag named with its angle brackets.
            "flag:src/cli.ts#serve/<dir>",
        ]
    );
    assert_eq!(
        of(&ledger, "flag:src/cli.ts#serve/<dir>").detail.as_deref(),
        Some("positional")
    );
    assert_eq!(
        ids(&ledger, Family::Env),
        ["env:NODE_ENV", "env:PORT", "env:TOOL_HOST"]
    );
    for family in [Family::Command, Family::Flag, Family::Env] {
        assert_eq!(completeness(&ledger, family), Completeness::Enumerated);
    }
    assert!(ledger.unresolved.is_empty(), "{:?}", ledger.unresolved);
}

#[test]
fn commander_obligations_carry_their_site_and_detail() {
    let ledger = ledger("obligations-ts-cli");
    let serve = of(&ledger, "command:src/cli.ts#serve");
    assert_eq!(serve.site, "src/cli.ts:11");
    assert_eq!(serve.detail.as_deref(), Some("<dir>; alias s"));
    let port = of(&ledger, "flag:src/cli.ts#serve/--port");
    assert_eq!(port.name, "--port");
    assert_eq!(port.site, "src/cli.ts:14");
    assert_eq!(port.detail.as_deref(), Some("-p <number>"));
    assert_eq!(
        of(&ledger, "flag:src/cli.ts#--verbose").site,
        "src/cli.ts:7"
    );
    assert_eq!(
        of(&ledger, "flag:src/cli.ts#build/--watch").site,
        "src/cli.ts:21"
    );
    assert_eq!(of(&ledger, "env:TOOL_HOST").site, "src/cli.ts:15");
}

#[test]
fn a_cli_has_no_routes_to_list() {
    let ledger = ledger("obligations-ts-cli");
    assert!(ids(&ledger, Family::Route).is_empty());
    assert_eq!(
        completeness(&ledger, Family::Route),
        Completeness::NoneFound
    );
}

#[test]
fn an_express_app_with_a_dynamic_path_is_partial_and_names_the_site() {
    let ledger = ledger("obligations-ts-server");
    assert_eq!(ledger.shape, "server");
    assert_eq!(
        ids(&ledger, Family::Route),
        [
            "route:src/server.ts#DELETE /users/:id",
            "route:src/server.ts#GET /health",
            "route:src/server.ts#GET /users/:id",
            "route:src/server.ts#POST /users",
        ]
    );
    assert_eq!(completeness(&ledger, Family::Route), Completeness::Partial);
    assert_eq!(
        unresolved(&ledger, Family::Route),
        [("src/server.ts:10", "route path is not a string literal")]
    );
    let param = of(&ledger, "route:src/server.ts#GET /users/:id");
    assert_eq!(param.site, "src/server.ts:7");
    assert_eq!(param.detail.as_deref(), Some("getUser"));
}

#[test]
fn a_server_reads_its_environment_and_has_no_cli_surface() {
    let ledger = ledger("obligations-ts-server");
    assert_eq!(
        ids(&ledger, Family::Env),
        ["env:API_PREFIX", "env:PORT", "env:STATUS_TEXT"]
    );
    assert_eq!(completeness(&ledger, Family::Env), Completeness::Enumerated);
    assert_eq!(
        completeness(&ledger, Family::Command),
        Completeness::NoneFound
    );
}

#[test]
fn raw_argv_and_a_raw_http_server_leave_the_families_unknown() {
    let ledger = ledger("obligations-ts-raw");
    for family in [Family::Command, Family::Flag, Family::Route] {
        assert_eq!(
            completeness(&ledger, family),
            Completeness::Unknown,
            "{family:?}"
        );
    }
    assert_eq!(
        unresolved(&ledger, Family::Flag),
        [("src/main.js:3", "process.argv is read directly")]
    );
    assert_eq!(
        unresolved(&ledger, Family::Command),
        [("src/main.js:3", "process.argv is read directly")]
    );
    assert_eq!(
        unresolved(&ledger, Family::Route),
        [
            (
                "src/main.js:7",
                "requests are handled by a raw http server; routes cannot be enumerated"
            ),
            // `req.url === "/ping"` in the handler.
            ("src/main.js:8", "the path is matched by hand"),
        ]
    );
    assert!(ids(&ledger, Family::Route).is_empty());
}

#[test]
fn the_cli_fixture_reads_argv_by_hand_so_its_surface_is_unknown() {
    let ledger = ledger("cli/ts");
    assert_eq!(ledger.shape, "cli");
    assert_eq!(completeness(&ledger, Family::Flag), Completeness::Unknown);
    assert_eq!(
        completeness(&ledger, Family::Command),
        Completeness::Unknown
    );
    assert_eq!(
        unresolved(&ledger, Family::Flag),
        [("tcli.js:51", "process.argv is read directly")]
    );
    assert!(ids(&ledger, Family::Command).is_empty());
}

#[test]
fn the_http_fixture_is_a_raw_server_that_reads_port() {
    let ledger = ledger("http/ts");
    assert_eq!(ledger.shape, "server");
    assert_eq!(completeness(&ledger, Family::Route), Completeness::Unknown);
    assert_eq!(
        unresolved(&ledger, Family::Route),
        [(
            "server.js:43",
            "requests are handled by a raw http server; routes cannot be enumerated"
        )]
    );
    assert_eq!(ids(&ledger, Family::Env), ["env:PORT"]);
    assert_eq!(of(&ledger, "env:PORT").site, "server.js:4");
    assert_eq!(completeness(&ledger, Family::Env), Completeness::Enumerated);
}

#[test]
fn routes_mounted_under_a_constant_or_an_array_prefix_leave_sites() {
    // The finding: `GET /users` alone, no site, while the route is served under `/api/v1`,
    // `/admin` and `/staff`. The variables read by the shell and by a dynamically imported
    // `process` are obligations.
    let ledger = ledger("obligations-ts-mount");
    assert_eq!(
        ids(&ledger, Family::Route),
        ["route:src/users.js#GET /users"]
    );
    // The router is mounted in another file: its path stays relative, and says so.
    assert_eq!(
        of(&ledger, "route:src/users.js#GET /users")
            .detail
            .as_deref(),
        Some("relative to a mount prefix that was not read")
    );
    assert!(completeness(&ledger, Family::Route).is_open());
    assert_eq!(
        unresolved(&ledger, Family::Route),
        [
            (
                "src/app.js:7",
                "routes are mounted under a prefix \"/api/v1\"; listed paths under it are relative"
            ),
            (
                "src/app.js:8",
                "routes are mounted under the prefixes \"/admin\", \"/staff\"; listed paths under them are relative"
            ),
        ]
    );
    assert_eq!(ids(&ledger, Family::Env), ["env:DATABASE_URL", "env:PORT"]);
    assert_eq!(
        of(&ledger, "env:DATABASE_URL").detail.as_deref(),
        Some("expanded by a shell command")
    );
    assert!(unresolved(&ledger, Family::Env).is_empty());
}

fn written(tag: &str, files: &[(&str, &str)]) -> Ledger {
    let root = std::env::temp_dir().join(format!(
        "rust-anything-obligations-ts-{}-{tag}",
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
fn a_local_class_exported_as_default_lists_its_methods() {
    let ledger = written(
        "default-class",
        &[
            ("package.json", "{\"name\":\"d\",\"main\":\"src/index.js\"}"),
            (
                "src/index.js",
                "class Client { get() {} put() {} }\nexport default Client;\n",
            ),
        ],
    );
    let exports = ids(&ledger, Family::Export);
    for id in [
        "export:src/index.js#default",
        "export:src/index.js#default.get",
        "export:src/index.js#default.put",
    ] {
        assert!(exports.contains(&id), "{id}: {exports:?}");
    }
    assert_eq!(
        completeness(&ledger, Family::Export),
        Completeness::Complete
    );
}

#[test]
fn a_class_assigned_to_module_exports_and_eval_leave_the_exports_partial() {
    let ledger = written(
        "cjs-class",
        &[
            ("package.json", "{\"name\":\"c\",\"main\":\"src/cjs.js\"}"),
            (
                "src/cjs.js",
                "class Svc { run() {} }\nmodule.exports = Svc;\neval(\"exports.ev = 1\");\n",
            ),
        ],
    );
    assert_eq!(completeness(&ledger, Family::Export), Completeness::Partial);
    let reasons = unresolved(&ledger, Family::Export);
    assert!(
        reasons
            .iter()
            .any(|(_, r)| r.contains("`Svc` is exported by assignment")),
        "{reasons:?}"
    );
    assert!(
        reasons
            .iter()
            .any(|(_, r)| r.contains("evaluated from a string")),
        "{reasons:?}"
    );
}
