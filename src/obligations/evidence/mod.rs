//! The evidence: for each obligation of the registry, the recorded cases that exercise it.
//!
//! Everything is read from files, nothing is run. The dangerous direction is a false "covered":
//! when in doubt, the obligation stays `uncovered`, with a note that says why and a candidate
//! case to record. Nothing blocks yet (`lift` and `gate` are another step).
//!
//! Three states. `matched`: an automatic rule read the link in the files (its name is in
//! `rule`). `declared`: a person bound cases in `rust/obligations-bindings.toml`. `uncovered`:
//! neither.
//!
//! The automatic rules, one line each (the detail is at the top of each module):
//! `cli-command` (the first words of `args`, starting at `args[0]`), `cli-flag` (written where it
//! cannot be the value of an option), `cli-env` (non-empty value), `http-route` (2xx answer,
//! only possible route), `http-port`, `unit-fn`, `unit-class`, `unit-method` and
//! `error-message` (message and type equal, not included). A case that prints help or the
//! version exercises nothing. Only the files a rule uses are opened, and only if they stay under
//! the root once their links are resolved; what is refused is listed.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::walk::Canonical;

use super::{Family, Ledger, Obligation, SHOWN_UNRESOLVED};

mod bindings;
mod cli;
mod lens;
mod routes;
pub(in crate::obligations) mod sources;
mod unit;

pub(crate) use lens::{CliProbe, Digest, HttpProbe, Lens};
pub(crate) use sources::{Opened, OpenedBytes, Sources, list, open, open_bytes, parse_cases};
pub(crate) use unit::exports_without_case;

/// Version of the evidence format.
pub const EVIDENCE_SCHEMA: &str = "rust-anything/evidence@1";
/// Where `--write` puts the evidence, from the repository root.
pub const EVIDENCE_FILE: &str = "rust/OBLIGATIONS.evidence.json";
/// The file of declared bindings, from the repository root.
pub const BINDINGS_FILE: &str = "rust/obligations-bindings.toml";

/// Maximum number of cases cited per obligation; `case_count` gives the total.
const SHOWN_CASES: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Link {
    /// An automatic rule bound cases.
    Matched,
    /// A person bound cases.
    Declared,
    /// No case bound.
    Uncovered,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    pub family: Family,
    pub state: Link,
    /// The rule that bound the cases, or `binding`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule: Option<String>,
    /// At most five references, sorted: `cli:<name>`, `http:<name>`, `unit:<crate>:<line>`.
    pub cases: Vec<String>,
    pub case_count: usize,
    /// Why the obligation has no case, when a rule looked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// An `--inputs` line that would record a case for the obligation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub candidate: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FamilyTotals {
    pub family: Family,
    pub total: usize,
    pub matched: usize,
    pub declared: usize,
    pub uncovered: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnitSource {
    pub folder: String,
    pub unit: String,
    pub cases: usize,
}

/// What was read to build the evidence.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidenceSources {
    pub cli_cases: usize,
    pub http_cases: usize,
    pub units: Vec<UnitSource>,
    /// What was not opened (`path: reason`): a link that leaves the repository, a file that is
    /// not a regular file.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub refused: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Evidence {
    pub schema: String,
    pub sources: EvidenceSources,
    pub families: Vec<FamilyTotals>,
    pub entries: Vec<Entry>,
}

/// What a rule concludes about an obligation.
pub(super) struct Verdict {
    pub rule: Option<&'static str>,
    pub cases: BTreeSet<String>,
    pub note: Option<String>,
    pub candidate: Option<String>,
}

impl Verdict {
    /// A rule bound these cases; there is at least one.
    pub fn matched(rule: &'static str, cases: BTreeSet<String>) -> Self {
        debug_assert!(!cases.is_empty());
        Self {
            rule: Some(rule),
            cases,
            note: None,
            candidate: None,
        }
    }

    pub fn uncovered(note: impl Into<String>, candidate: Option<String>) -> Self {
        Self {
            rule: None,
            cases: BTreeSet::new(),
            note: Some(note.into()),
            candidate,
        }
    }

    fn is_matched(&self) -> bool {
        self.rule.is_some() && !self.cases.is_empty()
    }
}

/// The file of an obligation: what comes before the last `:` of its site.
pub(super) fn file_of(o: &Obligation) -> String {
    o.site
        .rsplit_once(':')
        .map_or(o.site.as_str(), |(file, _)| file)
        .to_string()
}

/// The first three cases of a set, for a note.
pub(super) fn cite(cases: &BTreeSet<String>) -> String {
    let shown: Vec<&str> = cases.iter().take(3).map(String::as_str).collect();
    let more = cases.len().saturating_sub(shown.len());
    let list = shown.join(", ");
    if more > 0 {
        format!("{list} (and {more} more)")
    } else {
        list
    }
}

/// The evidence for the obligations of `ledger` in the repository `root`. A missing cases folder
/// gives zero cases, not an error; a faulty bindings file is an error.
pub fn evidence(root: &Path, ledger: &Ledger) -> Result<Evidence> {
    let root = root
        .canonical()
        .with_context(|| format!("finding the cases of {}", root.display()))?;
    let sources = Sources::read(&root)?;
    let ids: BTreeSet<&str> = ledger.obligations.iter().map(|o| o.id.as_str()).collect();
    let declared = bindings::read(&root, &ids, &sources.references(), &sources.skipped())?;

    let units = unit::Index::new(&sources.units, ledger);
    let cli = cli::Index::new(ledger, &sources.cli);
    let http = routes::Index::new(ledger, &sources.http, sources.config.as_ref());

    let mut entries = Vec::with_capacity(ledger.obligations.len());
    for o in &ledger.obligations {
        let verdict = match o.family {
            Family::Export => units.export(o),
            Family::ErrorPath => units.error(o),
            Family::Command => cli.command(o),
            Family::Flag => cli.flag(o),
            Family::Route => http.route(o),
            Family::Env => env(&cli, &http, o),
        };
        entries.push(entry(o, verdict, declared.get(&o.id)));
    }

    let families = Family::ALL
        .iter()
        .map(|&family| totals(family, &entries))
        .collect();
    Ok(Evidence {
        schema: EVIDENCE_SCHEMA.to_string(),
        sources: EvidenceSources {
            cli_cases: sources.cli.len(),
            http_cases: sources.http.len(),
            units: sources
                .units
                .iter()
                .map(|u| UnitSource {
                    folder: u.folder.clone(),
                    unit: u.manifest.unit.clone(),
                    cases: u.cases.len(),
                })
                .collect(),
            refused: sources.refused.clone(),
        },
        families,
        entries,
    })
}

/// An environment variable is read in the CLI cases; `PORT` also in the server's.
fn env(cli: &cli::Index, http: &routes::Index, o: &Obligation) -> Verdict {
    let from_cli = cli.env(o);
    if o.name != "PORT" {
        return from_cli;
    }
    let from_http = http.port(o);
    match (from_cli.is_matched(), from_http.is_matched()) {
        (true, true) => Verdict {
            rule: from_cli.rule,
            cases: from_cli.cases.into_iter().chain(from_http.cases).collect(),
            note: None,
            candidate: None,
        },
        (true, false) => from_cli,
        (false, true) => from_http,
        (false, false) => Verdict::uncovered(
            format!(
                "{}; {}",
                from_cli.note.unwrap_or_default(),
                from_http.note.unwrap_or_default()
            ),
            from_cli.candidate,
        ),
    }
}

fn entry(o: &Obligation, verdict: Verdict, declared: Option<&BTreeSet<String>>) -> Entry {
    let (state, rule, cases, note, candidate) = if verdict.is_matched() {
        let mut cases = verdict.cases;
        cases.extend(declared.into_iter().flatten().cloned());
        (
            Link::Matched,
            verdict.rule.map(str::to_string),
            cases,
            None,
            None,
        )
    } else if let Some(cases) = declared {
        (
            Link::Declared,
            Some("binding".to_string()),
            cases.clone(),
            None,
            None,
        )
    } else {
        (
            Link::Uncovered,
            None,
            BTreeSet::new(),
            verdict.note,
            verdict.candidate,
        )
    };
    let case_count = cases.len();
    Entry {
        id: o.id.clone(),
        family: o.family,
        state,
        rule,
        cases: cases.into_iter().take(SHOWN_CASES).collect(),
        case_count,
        note,
        candidate,
    }
}

fn totals(family: Family, entries: &[Entry]) -> FamilyTotals {
    let count = |state: Link| {
        entries
            .iter()
            .filter(|e| e.family == family && e.state == state)
            .count()
    };
    let (matched, declared, uncovered) = (
        count(Link::Matched),
        count(Link::Declared),
        count(Link::Uncovered),
    );
    FamilyTotals {
        family,
        total: matched + declared + uncovered,
        matched,
        declared,
        uncovered,
    }
}

/// Writes the evidence to `rust/OBLIGATIONS.evidence.json` of the repository `root` (indented
/// JSON, final newline) and returns the path written.
pub fn write_evidence(root: &Path, evidence: &Evidence) -> Result<PathBuf> {
    let root = root
        .canonical()
        .with_context(|| format!("finding {}", root.display()))?;
    let json = serde_json::to_string_pretty(evidence)?;
    crate::obligations::standing::write_in_repo(&root, EVIDENCE_FILE, &format!("{json}\n"))?;
    Ok(root.join(EVIDENCE_FILE))
}

impl Evidence {
    /// The obligations without a case, in the registry's order.
    pub fn uncovered(&self) -> impl Iterator<Item = &Entry> {
        self.entries.iter().filter(|e| e.state == Link::Uncovered)
    }
}

/// The report for a human: one line per family, then the obligations without a case with their
/// note and their candidate case.
pub fn evidence_text(evidence: &Evidence) -> String {
    let mut out = String::new();
    let _ = render(&mut out, evidence);
    out
}

fn render(out: &mut String, evidence: &Evidence) -> std::fmt::Result {
    let s = &evidence.sources;
    writeln!(
        out,
        "Recorded cases for the obligations ({} CLI, {} HTTP, {} unit crate{})\n",
        s.cli_cases,
        s.http_cases,
        s.units.len(),
        if s.units.len() == 1 { "" } else { "s" }
    )?;
    for f in evidence.families.iter().filter(|f| f.total > 0) {
        writeln!(
            out,
            "{:<10}  {} matched / {} declared / {} uncovered of {}",
            f.family.label(),
            f.matched,
            f.declared,
            f.uncovered,
            f.total
        )?;
    }
    if !s.refused.is_empty() {
        writeln!(out, "\nNot read (left out of the cases above):")?;
        for r in &s.refused {
            writeln!(out, "  {r}")?;
        }
    }
    let uncovered: Vec<&Entry> = evidence.uncovered().collect();
    if !uncovered.is_empty() {
        writeln!(out, "\nWithout a recorded case:")?;
        for e in uncovered.iter().take(SHOWN_UNRESOLVED) {
            writeln!(out, "  {}", e.id)?;
            if let Some(note) = &e.note {
                writeln!(out, "    {note}")?;
            }
            if let Some(candidate) = &e.candidate {
                writeln!(out, "    candidate: {candidate}")?;
            }
        }
        let more = uncovered.len().saturating_sub(SHOWN_UNRESOLVED);
        if more > 0 {
            writeln!(out, "  ... and {more} more (see --json)")?;
        }
    }
    // With no families listed, the header's blank line already separates this one.
    let gap = if out.ends_with("\n\n") { "" } else { "\n" };
    writeln!(
        out,
        "{gap}{}",
        summary(uncovered.len(), evidence.entries.len())
    )
}

/// The line that says how many obligations have no case. "0 of 0" would read like a pass, while
/// nothing was checked, so no obligations at all is said in words.
fn summary(uncovered: usize, total: usize) -> String {
    if total == 0 {
        return NONE_LISTED.to_string();
    }
    let verb = if uncovered == 1 { "has" } else { "have" };
    format!("{uncovered} of {total} obligations {verb} no recorded case")
}

const NONE_LISTED: &str = "No obligations were listed; run `rust-anything obligations` to see \
                           which families could not be enumerated";

/// The block `app record` prints after a recording: how many obligations have no case, the
/// first ones, and where to find the candidates. One note line when the registry or the
/// bindings cannot be read: the recording is still a success.
pub fn after_record(repo: &Path) -> String {
    const FIRST: usize = 10;
    let built = super::ledger(repo, None).and_then(|ledger| evidence(repo, &ledger));
    match built {
        Err(e) => {
            let why = format!("{e:#}");
            let first = why.lines().next().unwrap_or_default();
            format!("Obligations without a recorded case: not checked ({first})\n")
        }
        Ok(ev) => {
            if ev.entries.is_empty() {
                return format!("{NONE_LISTED}\n");
            }
            let uncovered: Vec<&Entry> = ev.uncovered().collect();
            let mut out = format!(
                "Obligations without a recorded case: {} of {}\n",
                uncovered.len(),
                ev.entries.len()
            );
            if uncovered.is_empty() {
                return out;
            }
            for e in uncovered.iter().take(FIRST) {
                let _ = writeln!(out, "  {}", e.id);
            }
            if uncovered.len() > FIRST {
                let _ = writeln!(out, "  ... and {} more", uncovered.len() - FIRST);
            }
            out.push_str("run `rust-anything obligations --evidence` for candidates\n");
            out
        }
    }
}

/// The families of a summary, for the tests.
#[cfg(test)]
fn by_family(
    evidence: &Evidence,
) -> std::collections::BTreeMap<&'static str, (usize, usize, usize)> {
    evidence
        .families
        .iter()
        .map(|f| (f.family.label(), (f.matched, f.declared, f.uncovered)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obligation(id: &str, family: Family) -> Obligation {
        Obligation {
            id: id.to_string(),
            family,
            name: id.to_string(),
            site: "a.ts:1".to_string(),
            unit: None,
            detail: None,
        }
    }

    #[test]
    fn a_declared_binding_adds_to_a_matched_obligation_and_stands_alone_otherwise() {
        let o = obligation("x", Family::Export);
        let declared: BTreeSet<String> = ["cli:b".to_string()].into_iter().collect();
        let matched = Verdict::matched(
            "unit-fn",
            ["unit:rust/c:1".to_string()].into_iter().collect(),
        );
        let e = entry(&o, matched, Some(&declared));
        assert_eq!(e.state, Link::Matched);
        assert_eq!(e.rule.as_deref(), Some("unit-fn"));
        assert_eq!(e.cases, vec!["cli:b", "unit:rust/c:1"]);

        let e = entry(&o, Verdict::uncovered("why", None), Some(&declared));
        assert_eq!(e.state, Link::Declared);
        assert_eq!(e.rule.as_deref(), Some("binding"));
        assert!(e.note.is_none() && e.candidate.is_none());

        let e = entry(&o, Verdict::uncovered("why", Some("{}".into())), None);
        assert_eq!(e.state, Link::Uncovered);
        assert_eq!(e.note.as_deref(), Some("why"));
        assert_eq!(e.candidate.as_deref(), Some("{}"));
    }

    #[test]
    fn cases_are_capped_at_five_sorted_with_the_total_kept() {
        let o = obligation("x", Family::Export);
        let all: BTreeSet<String> = (1..=8).map(|i| format!("cli:c{i}")).collect();
        let e = entry(&o, Verdict::matched("cli-env", all), None);
        assert_eq!(e.case_count, 8);
        assert_eq!(
            e.cases,
            vec!["cli:c1", "cli:c2", "cli:c3", "cli:c4", "cli:c5"]
        );
    }

    #[test]
    fn the_totals_count_each_state_per_family() {
        let o = |id: &str, family| obligation(id, family);
        let entries = vec![
            entry(
                &o("a", Family::Export),
                Verdict::matched("unit-fn", ["cli:x".to_string()].into()),
                None,
            ),
            entry(&o("b", Family::Export), Verdict::uncovered("n", None), None),
            entry(&o("c", Family::Env), Verdict::uncovered("n", None), None),
        ];
        let ev = Evidence {
            schema: EVIDENCE_SCHEMA.to_string(),
            sources: EvidenceSources {
                cli_cases: 0,
                http_cases: 0,
                units: Vec::new(),
                refused: vec!["rust/app-cases/x.toml: a link that leaves the repository".into()],
            },
            families: Family::ALL.iter().map(|&f| totals(f, &entries)).collect(),
            entries,
        };
        let by = by_family(&ev);
        assert_eq!(by["export"], (1, 0, 1));
        assert_eq!(by["env"], (0, 0, 1));
        assert_eq!(by["route"], (0, 0, 0));
        let text = evidence_text(&ev);
        assert!(
            text.contains("export      1 matched / 0 declared / 1 uncovered of 2"),
            "{text}"
        );
        assert!(!text.contains("route"), "{text}");
        assert!(
            text.contains(
                "Not read (left out of the cases above):\n  rust/app-cases/x.toml: a link"
            ),
            "{text}"
        );
        assert!(
            text.contains("2 of 3 obligations have no recorded case"),
            "{text}"
        );
    }

    #[test]
    fn the_text_caps_the_uncovered_list_and_points_to_json() {
        let entries: Vec<Entry> = (0..SHOWN_UNRESOLVED + 3)
            .map(|i| {
                entry(
                    &obligation(&format!("env:V{i}"), Family::Env),
                    Verdict::uncovered("n", None),
                    None,
                )
            })
            .collect();
        let ev = Evidence {
            schema: EVIDENCE_SCHEMA.to_string(),
            sources: EvidenceSources {
                cli_cases: 0,
                http_cases: 0,
                units: Vec::new(),
                refused: Vec::new(),
            },
            families: Family::ALL.iter().map(|&f| totals(f, &entries)).collect(),
            entries,
        };
        let text = evidence_text(&ev);
        assert!(!text.contains("Not read"), "{text}");
        assert!(text.contains("... and 3 more (see --json)"), "{text}");
        assert!(text.contains("env:V0") && !text.contains(&format!("env:V{}", SHOWN_UNRESOLVED)));
    }

    #[test]
    fn the_last_line_says_has_for_one_and_names_no_obligations_as_such() {
        let evidence_of = |entries: Vec<Entry>| Evidence {
            schema: EVIDENCE_SCHEMA.to_string(),
            sources: EvidenceSources {
                cli_cases: 1,
                http_cases: 0,
                units: Vec::new(),
                refused: Vec::new(),
            },
            families: Family::ALL.iter().map(|&f| totals(f, &entries)).collect(),
            entries,
        };
        let one = evidence_of(vec![entry(
            &obligation("export:a.py#slug", Family::Export),
            Verdict::uncovered("n", None),
            None,
        )]);
        let text = evidence_text(&one);
        assert!(
            text.ends_with("\n\n1 of 1 obligations has no recorded case\n"),
            "{text}"
        );

        let none = evidence_text(&evidence_of(Vec::new()));
        assert_eq!(
            none,
            "Recorded cases for the obligations (1 CLI, 0 HTTP, 0 unit crates)\n\n\
             No obligations were listed; run `rust-anything obligations` to see which \
             families could not be enumerated\n"
        );
    }

    #[test]
    fn a_citation_shows_three_cases_and_counts_the_rest() {
        let cases: BTreeSet<String> = (1..=5).map(|i| format!("cli:c{i}")).collect();
        assert_eq!(cite(&cases), "cli:c1, cli:c2, cli:c3 (and 2 more)");
        let one: BTreeSet<String> = ["cli:a".to_string()].into();
        assert_eq!(cite(&one), "cli:a");
    }

    #[test]
    fn the_file_of_an_obligation_is_its_site_without_the_line() {
        let mut o = obligation("x", Family::Export);
        o.site = "src/a b/c.ts:12".to_string();
        assert_eq!(file_of(&o), "src/a b/c.ts");
    }
}
