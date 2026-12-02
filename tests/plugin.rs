use std::path::Path;

fn read(path: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

#[test]
fn the_plugin_ships_the_same_skill_and_mcp_server() {
    let mut files = vec![
        "SKILL.md".to_string(),
        "whole-app.md".to_string(),
        "new-app.md".to_string(),
    ];
    for entry in std::fs::read_dir(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("skills/rust-anything/languages"),
    )
    .unwrap()
    {
        let name = entry.unwrap().file_name().to_string_lossy().into_owned();
        files.push(format!("languages/{name}"));
    }
    for dir in ["plugin", "directory"] {
        for file in &files {
            assert_eq!(
                read(&format!("{dir}/skills/rust-anything/{file}")),
                read(&format!("skills/rust-anything/{file}")),
                "{dir}/skills/rust-anything/{file} differs from skills/rust-anything/{file}"
            );
        }
    }
    assert_eq!(read("plugin/.mcp.json"), read(".mcp.json"));
}

/// The help of a command of the binary, as a person reads it; `None` if it does not exist.
fn help(args: &[&str]) -> Option<String> {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_rust-anything"))
        .args(args)
        .arg("--help")
        .output()
        .unwrap();
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// `--option` written as a whole word in the help: `--repo` is not found in `--repository`.
fn has_option(help: &str, option: &str) -> bool {
    let pattern = format!(
        r"(^|[^A-Za-z0-9-]){}([^A-Za-z0-9-]|$)",
        regex::escape(option)
    );
    regex::Regex::new(&pattern).unwrap().is_match(help)
}

/// Each `rust-anything ...` command written between backticks in a text of the skill (even when
/// split by a line break; code blocks, which carry comments and commands of the ported project,
/// are left out).
fn cited_commands(text: &str) -> Vec<Vec<String>> {
    let spans = regex::Regex::new(r"`([^`]+)`").unwrap();
    text.split("```")
        .step_by(2)
        .flat_map(|prose| {
            spans
                .captures_iter(prose)
                .map(|c| c[1].split_whitespace().map(str::to_string).collect())
                .collect::<Vec<Vec<String>>>()
        })
        .filter(|words| words.first().map(String::as_str) == Some("rust-anything"))
        .collect()
}

#[test]
fn every_command_and_option_the_skill_cites_exists_as_a_whole_word_in_the_binarys_help() {
    let mut checked = 0;
    let name = regex::Regex::new(r"^[a-z][a-z-]*$").unwrap();
    for file in ["SKILL.md", "whole-app.md"] {
        for words in cited_commands(&read(&format!("skills/rust-anything/{file}"))) {
            let shown = words.join(" ");
            // The subcommand, and the sub-subcommand when there is one (`app lift`).
            let mut path: Vec<&str> = Vec::new();
            let mut rest = words[1..].iter().map(String::as_str).peekable();
            while let Some(word) = rest.peek().copied() {
                if !name.is_match(word) {
                    break;
                }
                let mut tried = path.clone();
                tried.push(word);
                if help(&tried).is_some() {
                    path = tried;
                    rest.next();
                } else {
                    break;
                }
            }
            if words.len() > 1 {
                assert!(
                    !path.is_empty(),
                    "{file}: `{shown}` does not start with a subcommand of the binary"
                );
            }
            let Some(text) = help(&path) else { continue };
            for word in rest.take_while(|w| *w != "--") {
                if word.starts_with("--") {
                    let option = word.trim_end_matches([',', '.', ';', ')']);
                    assert!(
                        has_option(&text, option),
                        "{file}: `{shown}` cites {option}, which `rust-anything {} --help` does not list",
                        path.join(" ")
                    );
                    checked += 1;
                }
            }
        }
    }
    assert!(
        checked >= 8,
        "only {checked} options checked: the extraction found too little"
    );
}

#[test]
fn an_option_renamed_to_a_longer_one_is_not_found_by_the_whole_word_check() {
    assert!(has_option("  --repo <REPO>  where", "--repo"));
    assert!(!has_option("  --repository <REPO>  where", "--repo"));
    assert!(!has_option("  --no-repo  where", "--repo"));
}

#[test]
fn the_skill_names_the_registry_commands_files_variable_and_tools_of_the_binary() {
    let guide = read("skills/rust-anything/whole-app.md");
    let one_line = guide.split_whitespace().collect::<Vec<_>>().join(" ");
    for sub in ["waive", "attest", "fallbacks"] {
        assert!(
            one_line.contains(&format!("obligations {sub}")),
            "the guide does not cite `obligations {sub}`"
        );
    }
    // The journal variable and the files are those of the code, not copies.
    assert!(guide.contains(rust_anything::app::JOURNAL_ENV));
    assert!(guide.contains(rust_anything::obligations::evidence::BINDINGS_FILE));
    for file in [
        "rust/obligations-decisions.toml",
        "rust/obligations-fallbacks.jsonl",
    ] {
        assert!(guide.contains(file), "the guide no longer cites {file}");
    }
    // The three MCP tools of the registry, as `tools/list` names them.
    let skill = read("skills/rust-anything/SKILL.md");
    for tool in ["obligations", "obligations_check", "obligations_fallbacks"] {
        assert!(
            skill.contains(&format!("`{tool}`")),
            "SKILL.md omits {tool}"
        );
    }
    // What a binding is: the three keys that the file's reader requires.
    for key in ["`obligation`", "`cases`", "`reason`", "[[bind]]"] {
        assert!(guide.contains(key), "the guide does not describe {key}");
    }
}

#[test]
fn each_of_the_four_rules_is_pinned_on_the_sentence_that_forbids() {
    let guide = read("skills/rust-anything/whole-app.md");
    let rules = guide
        .split("\n## Rules\n")
        .nth(1)
        .expect("the guide has a Rules section");
    let numbered = regex::Regex::new(r"(?m)^\d\. ").unwrap();
    let items: Vec<String> = numbered
        .split(rules)
        .skip(1)
        .map(|r| r.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect();
    assert_eq!(items.len(), 4, "{items:#?}");
    let pins: [&[&str]; 4] = [
        &[
            "Never declare the port finished",
            "lists a blocker or fails",
            "the items waived, the families attested and the obligations bound by hand",
        ],
        &[
            "Never run `rust-anything obligations waive` or `obligations attest` on your own initiative",
            "never write a binding on your own either",
        ],
        &[
            "Never delete or hand-edit `rust/obligations-decisions.toml`, `rust/obligations-fallbacks.jsonl`",
            "never to a case that fails or does not reach the obligation",
        ],
        &["Never change a recorded case to make a port match"],
    ];
    for (n, (item, phrases)) in items.iter().zip(pins).enumerate() {
        for phrase in phrases {
            assert!(item.contains(phrase), "rule {}: `{phrase}` is gone", n + 1);
        }
    }
}

#[test]
fn the_skill_description_names_every_language_the_crate_does() {
    let skill = read("skills/rust-anything/SKILL.md");
    let languages = env!("CARGO_PKG_DESCRIPTION").rsplit_once(". ").unwrap().1;
    assert!(
        skill.contains(languages),
        "the skill description is missing {languages}"
    );
}

#[test]
fn the_plugin_version_is_the_crate_version() {
    for dir in ["plugin", "directory"] {
        let plugin: serde_json::Value =
            serde_json::from_str(&read(&format!("{dir}/.claude-plugin/plugin.json"))).unwrap();
        assert_eq!(plugin["version"], env!("CARGO_PKG_VERSION"), "{dir}");
    }
}
