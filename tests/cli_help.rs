//! `website/content/cli-help.json` is a saved copy of every command's `--help`, and the site's CLI
//! reference is built from it. This checks the copy against the built binary and names each
//! command that differs (`UPDATE_CLI_HELP=1 cargo test --test cli_help` rewrites the file; so
//! does `npm run cli-help` in `website/`). Its `version` field is not compared.

mod common;

use serde_json::{Value, json};

fn help_of(path: &[&str]) -> String {
    let out = common::cli().args(path).arg("--help").output().unwrap();
    assert!(
        out.status.success(),
        "`rust-anything {} --help` failed",
        path.join(" ")
    );
    String::from_utf8(out.stdout).unwrap()
}

/// The subcommands a help text lists under `Commands:`, without `help`.
fn subcommands(help: &str) -> Vec<String> {
    let Some((_, rest)) = help.split_once("\nCommands:\n") else {
        return Vec::new();
    };
    rest.split("\n\n")
        .next()
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            let name: String = line
                .strip_prefix("  ")?
                .chars()
                .take_while(|c| c.is_ascii_lowercase() || *c == '-')
                .collect();
            let after = line[2 + name.len()..].chars().next();
            let named = name.chars().next().is_some_and(|c| c.is_ascii_lowercase())
                && after.is_some_and(char::is_whitespace);
            (named && name != "help").then_some(name)
        })
        .collect()
}

/// Every command's name (empty for the top level) and its `--help`, parents before children.
fn current() -> Vec<(String, String)> {
    fn walk(path: &mut Vec<String>, out: &mut Vec<(String, String)>) {
        let args: Vec<&str> = path.iter().map(String::as_str).collect();
        let help = help_of(&args);
        let subs = subcommands(&help);
        out.push((path.join(" "), help));
        for sub in subs {
            path.push(sub);
            walk(path, out);
            path.pop();
        }
    }
    let mut out = Vec::new();
    walk(&mut Vec::new(), &mut out);
    out
}

#[test]
fn website_cli_help_matches_the_binary() {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("website/content/cli-help.json");
    let now = current();
    if std::env::var_os("UPDATE_CLI_HELP").is_some() {
        let commands: Vec<Value> = now
            .iter()
            .map(|(command, help)| json!({ "command": command, "help": help }))
            .collect();
        let doc = json!({ "version": env!("CARGO_PKG_VERSION"), "commands": commands });
        std::fs::write(&path, serde_json::to_string_pretty(&doc).unwrap() + "\n").unwrap();
        return;
    }
    let saved: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let saved: Vec<(String, String)> = saved["commands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            (
                c["command"].as_str().unwrap().to_string(),
                c["help"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    let name = |command: &str| {
        if command.is_empty() {
            "rust-anything".to_string()
        } else {
            format!("rust-anything {command}")
        }
    };
    let mut stale = Vec::new();
    for (command, help) in &now {
        match saved.iter().find(|(c, _)| c == command) {
            None => stale.push(format!("`{}` is missing from the file", name(command))),
            Some((_, have)) if have != help => {
                stale.push(format!("`{}` --help differs", name(command)));
            }
            Some(_) => {}
        }
    }
    for (command, _) in &saved {
        if !now.iter().any(|(c, _)| c == command) {
            stale.push(format!("`{}` is no longer a command", name(command)));
        }
    }
    assert!(
        stale.is_empty(),
        "website/content/cli-help.json is out of date ({}): run `UPDATE_CLI_HELP=1 cargo test --test cli_help` or `npm run cli-help` in website/",
        stale.join("; ")
    );
}

#[test]
fn website_gate_page_names_all_checks() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("website/pages/en/docs/concepts/gate.md");
    let text = std::fs::read_to_string(&path).unwrap();
    for check in [
        "held-out",
        "literals",
        "spawns",
        "runtime",
        "tests",
        "lockfile",
        "advisories",
    ] {
        let needle = format!("`{check}`");
        assert!(
            text.contains(&needle),
            "{} is missing {needle}",
            path.display()
        );
    }
}
