//! The declared bindings: `rust/obligations-bindings.toml`, where a person attaches to an
//! obligation the cases that exercise it when no automatic rule can read the link.
//!
//! ```toml
//! [[bind]]
//! obligation = "flag:src/cli.ts#serve/--port"
//! cases = ["cli:serve-port"]
//! reason = "the port is read from a config file the rules do not follow"
//! ```
//!
//! The file is read strictly, and every fault is reported at once: a wrong binding would make an
//! obligation look covered.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::{Result, bail};
use toml_edit::{DocumentMut, Item, Table};

use super::BINDINGS_FILE;
use super::sources::{Opened, open};

const KEYS: [&str; 3] = ["obligation", "cases", "reason"];

/// The cases declared per obligation. A missing file declares nothing; a faulty file is an
/// error that lists every fault.
pub(super) fn read(
    root: &Path,
    ids: &BTreeSet<&str>,
    references: &BTreeSet<String>,
    skipped: &BTreeSet<String>,
) -> Result<BTreeMap<String, BTreeSet<String>>> {
    match open(root, BINDINGS_FILE) {
        Opened::Absent => Ok(BTreeMap::new()),
        Opened::Refused(why) => bail!("{BINDINGS_FILE} is not opened: {why}"),
        Opened::Text(text) => parse(&text, ids, references, skipped),
    }
}

fn parse(
    text: &str,
    ids: &BTreeSet<&str>,
    references: &BTreeSet<String>,
    skipped: &BTreeSet<String>,
) -> Result<BTreeMap<String, BTreeSet<String>>> {
    let doc: DocumentMut = match text.parse() {
        Ok(doc) => doc,
        Err(e) => bail!("invalid {BINDINGS_FILE}: {e}"),
    };
    let mut faults: Vec<String> = Vec::new();
    for (key, _) in doc.iter() {
        if key != "bind" {
            faults.push(format!(
                "unknown key `{key}` (the only table is `[[bind]]`)"
            ));
        }
    }
    let mut bound: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    match doc.get("bind") {
        None => {}
        Some(item) => match item.as_array_of_tables() {
            Some(tables) => {
                for (i, table) in tables.iter().enumerate() {
                    bind(
                        i + 1,
                        table,
                        (ids, references, skipped),
                        &mut bound,
                        &mut faults,
                    );
                }
            }
            None => faults.push("`bind` must be written as `[[bind]]` tables".to_string()),
        },
    }
    if faults.is_empty() {
        return Ok(bound);
    }
    let list: String = faults.iter().map(|f| format!("\n  - {f}")).collect();
    bail!("invalid {BINDINGS_FILE}:{list}")
}

fn bind(
    n: usize,
    table: &Table,
    (ids, references, skipped): (&BTreeSet<&str>, &BTreeSet<String>, &BTreeSet<String>),
    bound: &mut BTreeMap<String, BTreeSet<String>>,
    faults: &mut Vec<String>,
) {
    let mut fault = |what: String| faults.push(format!("[[bind]] #{n}: {what}"));
    for (key, _) in table.iter() {
        if !KEYS.contains(&key) {
            fault(format!("unknown key `{key}`"));
        }
    }
    let obligation = table
        .get("obligation")
        .and_then(Item::as_str)
        .filter(|s| !s.trim().is_empty());
    match obligation {
        None => fault("`obligation` is missing or empty".to_string()),
        Some(id) if !ids.contains(id) => fault(format!("obligation `{id}` is not in the ledger")),
        Some(_) => {}
    }
    let reason = table.get("reason").and_then(Item::as_str);
    if reason.is_none_or(|r| r.trim().is_empty()) {
        fault(
            "`reason` is missing or empty: say why the cases exercise the obligation".to_string(),
        );
    }
    let mut cases = BTreeSet::new();
    match table.get("cases").and_then(Item::as_array) {
        None => fault("`cases` must be a non-empty array of case references".to_string()),
        Some(list) if list.is_empty() => fault("`cases` is empty".to_string()),
        Some(list) => {
            for value in list {
                match value.as_str() {
                    None => fault("`cases` holds something that is not a string".to_string()),
                    Some(case) if skipped.contains(case) => {
                        fault(format!(
                            "case `{case}` is skipped: it exercises nothing, so it cannot be bound"
                        ));
                    }
                    Some(case) if !references.contains(case) => {
                        fault(format!("case `{case}` does not exist"));
                    }
                    Some(case) => {
                        cases.insert(case.to_string());
                    }
                }
            }
        }
    }
    if let Some(id) = obligation
        && ids.contains(id)
    {
        if bound.contains_key(id) {
            fault(format!("obligation `{id}` is bound twice"));
        } else if !cases.is_empty() {
            bound.insert(id.to_string(), cases);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(text: &str) -> Result<BTreeMap<String, BTreeSet<String>>> {
        let ids: BTreeSet<&str> = ["a", "b"].into_iter().collect();
        let refs: BTreeSet<String> = ["cli:one", "cli:two"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let skipped: BTreeSet<String> = ["cli:skipped".to_string()].into();
        let mut refs = refs;
        refs.insert("cli:skipped".to_string());
        parse(text, &ids, &refs, &skipped)
    }

    fn faults(text: &str) -> String {
        run(text).unwrap_err().to_string()
    }

    #[test]
    fn a_valid_file_binds_cases_to_obligations() {
        let bound = run(
            "[[bind]]\nobligation = \"a\"\ncases = [\"cli:one\", \"cli:two\"]\nreason = \"why\"\n\
             [[bind]]\nobligation = \"b\"\ncases = [\"cli:one\"]\nreason = \"because\"\n",
        )
        .unwrap();
        assert_eq!(bound["a"].len(), 2);
        assert_eq!(bound["b"].len(), 1);
        assert!(run("").unwrap().is_empty());
    }

    #[test]
    fn every_fault_is_reported_at_once() {
        let text = "[[bind]]\nobligation = \"zzz\"\ncases = [\"cli:nope\"]\nreason = \"\"\nextra = 1\n\
                    [[bind]]\nobligation = \"a\"\ncases = []\n";
        let err = faults(text);
        for needle in [
            "#1: obligation `zzz` is not in the ledger",
            "#1: case `cli:nope` does not exist",
            "#1: `reason` is missing or empty",
            "#1: unknown key `extra`",
            "#2: `cases` is empty",
            "#2: `reason` is missing or empty",
        ] {
            assert!(err.contains(needle), "{needle} not in {err}");
        }
    }

    #[test]
    fn a_missing_key_an_unknown_table_and_a_double_binding_are_faults() {
        assert!(
            faults("[[bind]]\ncases = [\"cli:one\"]\nreason = \"r\"\n")
                .contains("`obligation` is missing")
        );
        assert!(
            faults("[[bind]]\nobligation = \"a\"\nreason = \"r\"\n").contains("`cases` must be")
        );
        assert!(faults("[other]\nx = 1\n").contains("unknown key `other`"));
        assert!(faults("bind = 3\n").contains("`[[bind]]` tables"));
        let twice = "[[bind]]\nobligation = \"a\"\ncases = [\"cli:one\"]\nreason = \"r\"\n\
                     [[bind]]\nobligation = \"a\"\ncases = [\"cli:two\"]\nreason = \"r\"\n";
        assert!(faults(twice).contains("#2: obligation `a` is bound twice"));
        assert!(faults("not toml [").contains("invalid"));
    }

    #[test]
    fn a_skipped_case_cannot_be_bound() {
        let err = faults(
            "[[bind]]
obligation = \"a\"
cases = [\"cli:skipped\"]
reason = \"r\"
",
        );
        assert!(err.contains("`cli:skipped` is skipped"), "{err}");
    }

    #[test]
    fn a_case_that_is_not_a_string_is_a_fault() {
        let err = faults("[[bind]]\nobligation = \"a\"\ncases = [1]\nreason = \"r\"\n");
        assert!(err.contains("not a string"), "{err}");
    }
}
