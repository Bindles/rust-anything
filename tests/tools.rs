//! The MCP tools and the CLI are two doors to the same commands: every tool parameter has a CLI
//! flag or argument and every CLI option has a tool parameter, and `docs/tools.md` is generated
//! from the tool list (`UPDATE_TOOLS_DOC=1 cargo test --test tools` rewrites it).

mod common;

use std::collections::BTreeSet;
use std::io::Write as _;
use std::process::Stdio;

use serde_json::Value;

/// Options only the terminal needs: how output is printed, and `analyze`'s output file.
fn cli_only(tool: &str, option: &str) -> bool {
    matches!(option, "json" | "json_events")
        || (tool == "analyze" && option == "out")
        || (tool == "map" && matches!(option, "write" | "check"))
        // The MCP server only reads: writing the registry is the person's decision.
        || (tool == "obligations" && matches!(option, "write" | "check"))
        || (tool == "obligations_check"
            && matches!(option, "write" | "check" | "lang" | "evidence"))
}

fn tools() -> Vec<Value> {
    let mut child = common::cli()
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    stdin
        .write_all(
            br#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"test","version":"0"}}}
{"jsonrpc":"2.0","id":2,"method":"tools/list"}
"#,
        )
        .unwrap();
    drop(stdin);
    let out = child.wait_with_output().unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    let list = text
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .find(|m| m["id"] == 2)
        .expect("tools/list answered");
    list["result"]["tools"].as_array().unwrap().clone()
}

fn subcommand(tool: &str) -> Vec<String> {
    if let Some(rest) = tool.strip_prefix("spec_") {
        return vec!["spec".into(), rest.replace('_', "-")];
    }
    // `obligations_check` is `obligations --check`; `obligations_fallbacks` is a subcommand of it.
    match tool {
        "obligations_check" => return vec!["obligations".into()],
        "obligations_fallbacks" => return vec!["obligations".into(), "fallbacks".into()],
        _ => {}
    }
    match tool.strip_prefix("app_") {
        Some(rest) => vec!["app".into(), rest.replace('_', "-")],
        None => vec![tool.into()],
    }
}

fn canonical(name: &str) -> String {
    let name = name.to_lowercase().replace('-', "_");
    let name = name.strip_prefix("no_").unwrap_or(&name).to_string();
    match name.as_str() {
        "crate_dir" => "crate".into(),
        "node_arg" | "node_args" => "node_args".into(),
        "from_tests" => "test_command".into(),
        "command" | "commands" => "commands".into(),
        "route" | "routes" => "routes".into(),
        "arg" | "args" => "args".into(),
        _ => name,
    }
}

/// The CLI's flags and arguments for a subcommand, read from its `--help`.
fn cli_options(tool: &str, sub: &[String]) -> BTreeSet<String> {
    let out = common::cli().args(sub).arg("--help").output().unwrap();
    let help = String::from_utf8(out.stdout).unwrap();
    let flags = regex::Regex::new(r"(?m)^\s+(?:-[a-zA-Z], )?--([a-z][a-z-]*)").unwrap();
    let args = regex::Regex::new(r"[<\[]([A-Z][A-Z_]*)[>\].]").unwrap();
    let usage = help.lines().find(|l| l.starts_with("Usage:")).unwrap_or("");
    flags
        .captures_iter(&help)
        .map(|c| c[1].to_string())
        .filter(|f| f != "help" && (f != "version" || help.contains("--version <")))
        .chain(
            args.captures_iter(usage)
                .map(|c| c[1].to_string())
                .filter(|a| a != "OPTIONS"),
        )
        .map(|n| canonical(&n))
        .filter(|n| !cli_only(tool, n))
        .collect()
}

#[test]
fn every_tool_parameter_has_a_cli_option_and_back() {
    let mut problems = Vec::new();
    for tool in tools() {
        let name = tool["name"].as_str().unwrap();
        let sub = subcommand(name);
        let cli = cli_options(name, &sub);
        let mcp: BTreeSet<String> = tool["inputSchema"]["properties"]
            .as_object()
            .unwrap()
            .keys()
            .map(|k| canonical(k))
            .collect();
        for missing in mcp.difference(&cli) {
            problems.push(format!(
                "{name}: `{missing}` has no CLI option in `rust-anything {}`",
                sub.join(" ")
            ));
        }
        for missing in cli.difference(&mcp) {
            problems.push(format!(
                "{name}: CLI option `{missing}` is not a tool parameter"
            ));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

fn doc(tools: &[Value]) -> String {
    let mut out = String::from(
        "# Tools\n\nGenerated from the MCP server's tool list by `tests/tools.rs`; do not edit by hand \
         (`UPDATE_TOOLS_DOC=1 cargo test --test tools` rewrites it). Every tool is also a CLI \
         command with the same options.\n",
    );
    for tool in tools {
        let name = tool["name"].as_str().unwrap_or_default();
        let title = tool["title"].as_str().unwrap_or(name);
        out.push_str(&format!(
            "\n## {title}\n\nTool `{name}` · CLI `rust-anything {}`\n\n{}\n",
            subcommand(name).join(" "),
            tool["description"].as_str().unwrap_or_default()
        ));
        let hints = &tool["annotations"];
        let mut marks = Vec::new();
        if hints["readOnlyHint"] == true {
            marks.push("Read-only".to_string());
        }
        if hints["destructiveHint"] == true {
            marks.push(
                if marks.is_empty() {
                    "May overwrite files"
                } else {
                    "may overwrite files"
                }
                .to_string(),
            );
        }
        if hints["openWorldHint"] == true {
            let note = hints["openWorldNote"]
                .as_str()
                .expect("open-world execution note");
            let note = if marks.is_empty() {
                note.to_string()
            } else {
                let mut chars = note.chars();
                format!("{}{}", chars.next().unwrap().to_lowercase(), chars.as_str())
            };
            marks.push(note);
        }
        if !marks.is_empty() {
            out.push_str(&format!("\n{}.\n", marks.join(", ")));
        }
        let required: BTreeSet<&str> = tool["inputSchema"]["required"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        let props = tool["inputSchema"]["properties"].as_object();
        if props.is_some_and(|p| !p.is_empty()) {
            out.push_str(
                "\n| Parameter | Type | Required | Description |\n| --- | --- | --- | --- |\n",
            );
            for (key, p) in props.into_iter().flatten() {
                let ty = match &p["type"] {
                    Value::String(t) if t == "array" => {
                        format!("{}[]", p["items"]["type"].as_str().unwrap_or("value"))
                    }
                    Value::String(t) => t.clone(),
                    _ => "value".into(),
                };
                out.push_str(&format!(
                    "| `{key}` | {ty} | {} | {} |\n",
                    if required.contains(key.as_str()) {
                        "yes"
                    } else {
                        ""
                    },
                    p["description"]
                        .as_str()
                        .unwrap_or_default()
                        .replace('|', "\\|")
                ));
            }
        }
    }
    out
}

#[test]
fn bridge_help_names_the_bindings_and_accepts_a_source_file() {
    let bridge = tools()
        .into_iter()
        .find(|tool| tool["name"] == "bridge")
        .unwrap();
    let description = bridge["description"].as_str().unwrap();
    for binding in [
        "napi-rs",
        "wasm-bindgen",
        "PyO3",
        "C ABI",
        "cgo",
        "magnus",
        "JNI",
        "JSON dispatcher",
    ] {
        assert!(description.contains(binding), "{description}");
    }
    assert!(description.contains("UTF-16"), "{description}");
    let unit = bridge["inputSchema"]["properties"]["unit"]["description"]
        .as_str()
        .unwrap();
    assert!(unit.contains("source file"), "{unit}");

    let out = common::cli().args(["bridge", "--help"]).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let help = String::from_utf8(out.stdout).unwrap();
    assert!(help.contains("a source file inside a unit"), "{help}");
}

#[test]
fn docs_tools_md_matches_the_tool_list() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/tools.md");
    let want = doc(&tools());
    if std::env::var_os("UPDATE_TOOLS_DOC").is_some() {
        std::fs::write(&path, &want).unwrap();
        return;
    }
    let have = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        have == want,
        "docs/tools.md is out of date: run `UPDATE_TOOLS_DOC=1 cargo test --test tools`"
    );
}

/// The description has to name the switch each shadow really reads: `RUST_ANYTHING_MODE` is not
/// what Java and Kotlin read, and a C shadow has none (#1465).
#[test]
fn the_shadow_tool_names_the_switch_each_language_reads() {
    let shadow = tools()
        .into_iter()
        .find(|tool| tool["name"] == "shadow")
        .expect("a shadow tool");
    let description = shadow["description"].as_str().expect("a description");
    for named in [
        "TS, Python, Go and Ruby read RUST_ANYTHING_MODE=old|shadow|new",
        "Java and Kotlin read the JVM property -Drust-anything.mode=old|shadow|new",
        "a C shadow has no switch and always returns the original's result",
        "in every shadow but C",
    ] {
        assert!(
            description.contains(named),
            "`{named}` missing: {description}"
        );
    }
}

#[test]
fn app_record_and_front_door_help_name_servers_and_libraries_like_the_mcp_tools() {
    let help_of = |sub: &str| {
        let out = common::cli().args(["app", sub, "--help"]).output().unwrap();
        let help = String::from_utf8(out.stdout).unwrap();
        help.split_whitespace().collect::<Vec<_>>().join(" ")
    };
    let record = help_of("record");
    assert!(
        record.contains("CLI or server") && record.contains("HTTP cases in `http/`"),
        "{record}"
    );
    let door = help_of("front-door");
    for named in ["a CLI, server or library", "axum", "library gets a crate"] {
        assert!(door.contains(named), "`{named}` missing: {door}");
    }
}

#[test]
fn bridge_as_json_scope_agrees_in_help_and_for_a_c_source_file() {
    let help = common::cli().args(["bridge", "--help"]).output().unwrap();
    assert!(help.status.success(), "{help:?}");
    let help = String::from_utf8(help.stdout).unwrap();
    assert!(
        help.contains("TS/JS units: bridge a type parameter"),
        "{help}"
    );

    let bridge = tools()
        .into_iter()
        .find(|tool| tool["name"] == "bridge")
        .unwrap();
    let description = bridge["inputSchema"]["properties"]["as_json"]["description"]
        .as_str()
        .unwrap();
    assert!(description.starts_with("TS/JS units:"), "{description}");

    let dir = common::Scratch::new(std::env::temp_dir().join(format!(
        "rust-anything-bridge-as-json-c-{}",
        std::process::id()
    )));
    std::fs::write(
        dir.0.join("sum.c"),
        "int add(int a, int b) { return a + b; }\n",
    )
    .unwrap();
    let result = common::cli()
        .args(["bridge", ".", "sum.c", "--as-json", "T"])
        .current_dir(&dir.0)
        .output()
        .unwrap();
    assert!(!result.status.success(), "{result:?}");
    let error = String::from_utf8(result.stderr).unwrap();
    assert!(error.contains("--as-json is for TS/JS units"), "{error}");
    assert!(error.contains("C ABI"), "{error}");
    assert!(!dir.0.join("rust").exists());
}

#[test]
fn replay_timeout_says_its_default_is_the_one_record_saved() {
    // Replay falls back to the timeout `app record` saved, not to a fixed 30 seconds.
    let out = common::cli()
        .args(["app", "replay", "--help"])
        .output()
        .unwrap();
    let help = String::from_utf8(out.stdout).unwrap();
    let help = help.split_whitespace().collect::<Vec<_>>().join(" ");
    let flag = help
        .split("--timeout <TIMEOUT> ")
        .nth(1)
        .and_then(|rest| rest.split(" -").next())
        .expect(&help);
    assert!(flag.contains("saved by `app record`"), "{flag}");

    let tools = tools();
    let replay = tools.iter().find(|t| t["name"] == "app_replay").unwrap();
    let mcp = replay["inputSchema"]["properties"]["timeout"]["description"]
        .as_str()
        .unwrap();
    assert!(mcp.contains("saved by `app record`"), "{mcp}");
}
