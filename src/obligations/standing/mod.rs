//! What stops `app lift`: the standing of the repository's obligations, once the human decisions
//! are counted. The registry says what the original offers, the evidence says what the recorded
//! cases exercise, and this module says what is left for a person to decide.
//!
//! Three things block, with no exception for language or app shape:
//! 1. an obligation with no recorded case that nobody has waived (`waive`);
//! 2. a family whose state is not `complete` and that no up-to-date attestation covers
//!    (`attest`): what the registry cannot see, a person signs for;
//! 3. an expected file of a recorded case that holds a `...` line wildcard, or that could not be
//!    opened to find out.
//!
//! Each decision is an ADR in `rust/DECISIONS.md` and an entry in
//! `rust/obligations-decisions.toml`. The dangerous direction is a false "nothing blocks": an
//! attestation goes stale as soon as the family's fingerprint changes, a waived wildcard is
//! recognised by its content, and what cannot be read stays blocking.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use anyhow::Result;
use serde::Serialize;

use super::evidence::{self, Evidence, Lens, Sources};
use super::{Completeness, Family, Ledger};
use crate::lang::Lang;

/// Whether a name that could not be created is already there: Windows answers a folder at the
/// name with "access is denied" where a file gives "already exists", and either way the name is
/// taken, so the next one is used and nothing is written through it.
fn already_taken(path: &Path, e: &std::io::Error) -> bool {
    e.kind() == std::io::ErrorKind::AlreadyExists
        || (e.kind() == std::io::ErrorKind::PermissionDenied
            && std::fs::symlink_metadata(path).is_ok())
}

mod act;
mod adr;
mod decisions;
mod fallbacks;
mod wildcard;

pub use act::{Attested as AttestOutcome, Waived as WaiveOutcome, attest, waive};
pub use adr::ADR_FILE;
pub use decisions::{Attest, DECISIONS_FILE, Decisions, Size, Waive};
use fallbacks::{Class, Judged};
pub use fallbacks::{
    FALLBACKS_SCHEMA, Options as FallbacksOptions, Report as FallbacksReport,
    STORED_FILE as FALLBACKS_FILE, run as run_fallbacks, text as fallbacks_text,
};

/// Version of the standing format.
pub const STANDING_SCHEMA: &str = "rust-anything/standing@1";
/// Number of items shown per group in the text; the JSON lists them all.
const SHOWN: usize = 50;
/// The ending `lift_blockers` puts on each of its lines (after `obligations <repo> `). A reader
/// that must recognise such a line (the MCP server) looks for this text instead of copying
/// another: a sentence changed here changes what it recognises.
pub const LISTS_THEM_ALL: &str = "--check` lists them all";
/// Number of ids cited per blocker line of `lift`.
const CITED: usize = 10;

/// The standing of a repository's obligations.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Standing {
    pub schema: String,
    pub language: Lang,
    /// What stops `app lift`.
    pub blocking: Blocking,
    /// The items a decision waives, with its ADR.
    pub waived: Vec<WaivedItem>,
    /// The families whose attestation is up to date.
    pub attested: Vec<AttestedFamily>,
    /// What a decision names that no longer exists, or that no longer needs a waiver.
    pub notes: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Blocking {
    pub uncovered: Vec<Uncovered>,
    pub families: Vec<UnattestedFamily>,
    pub wildcards: Vec<WildcardItem>,
    /// What the front door handed back to the original and nothing explains.
    pub fallbacks: Vec<FallbackItem>,
}

/// An obligation with no recorded case.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Uncovered {
    pub id: String,
    pub family: Family,
    /// Why the rules bound nothing, when a rule looked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// An `--inputs` line that would record a case.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub candidate: Option<String>,
}

/// A family that is not `complete` and that no up-to-date attestation covers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct UnattestedFamily {
    pub family: Family,
    pub state: Completeness,
    pub obligations: usize,
    /// The sites the registry could not enumerate.
    pub unlisted: usize,
    /// Why the family is not complete, according to the registry.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The attestation that no longer matches the registry, when there is one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stale: Option<StaleAttestation>,
}

/// What a stale attestation said about the family.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct StaleAttestation {
    pub adr: String,
    pub state: Completeness,
    pub obligations: usize,
    pub unlisted: usize,
}

/// An expected file with a line wildcard, or that could not be opened.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct WildcardItem {
    pub id: String,
    pub case: String,
    pub field: String,
    /// Why the file is not opened: such an item cannot be waived.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unread: Option<String>,
}

/// An entry of the fallback journal that neither a recorded case nor the registry explains.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FallbackItem {
    pub id: String,
    /// `cli`, `http`, `skipped` or `truncated` (for the last two, only the size is known).
    pub kind: String,
    /// The command line or the request.
    pub entry: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<u16>,
    /// Why the registry does not explain it.
    pub why: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct WaivedItem {
    pub id: String,
    pub adr: String,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AttestedFamily {
    pub family: Family,
    pub adr: String,
    pub state: Completeness,
    pub obligations: usize,
    pub unlisted: usize,
}

impl Standing {
    /// How many items block.
    pub fn blocking_count(&self) -> usize {
        self.blocking.uncovered.len()
            + self.blocking.families.len()
            + self.blocking.wildcards.len()
            + self.blocking.fallbacks.len()
    }

    /// Does anything stop `app lift`?
    pub fn blocks(&self) -> bool {
        self.blocking_count() > 0
    }
}

/// Everything that must be read to judge a repository, read once.
pub(super) struct World {
    root: PathBuf,
    ledger: Ledger,
    evidence: Evidence,
    wildcards: Vec<wildcard::Found>,
    decisions: Decisions,
    /// The rules that bind a case, to judge an entry of the fallback journal.
    lens: Lens,
    /// The entries stored in `rust/obligations-fallbacks.jsonl`, judged today.
    fallbacks: Vec<Judged>,
}

impl World {
    /// Reads the repository `repo`: the decisions first (a bad file is an error before any
    /// computation), then the registry with the detected language, the evidence and the cases.
    /// The language is never forced: `lift` does not force it either.
    pub(super) fn load(repo: &Path) -> Result<Self> {
        let root = crate::walk::resolve_root(repo)?;
        let decisions = decisions::read(&root)?;
        let ledger = super::ledger(&root, None)?;
        let sources = Sources::read(&root)?;
        Self::assemble(root, decisions, ledger, sources)
    }

    /// What `listed` read.
    pub(super) fn from_listed(listed: Listed) -> Result<Self> {
        Self::assemble(listed.root, listed.decisions, listed.ledger, listed.sources)
    }

    fn assemble(
        root: PathBuf,
        mut decisions: Decisions,
        ledger: Ledger,
        sources: Sources,
    ) -> Result<Self> {
        decisions.resolve_class_aliases(&ledger);
        let evidence = evidence::evidence(&root, &ledger)?;
        let wildcards = wildcard::scan(&root, &sources);
        // The stored file is read strictly: a fault is an error, never "nothing blocks".
        let stored = fallbacks::stored(&root)?;
        let lens = Lens::load(&root, &ledger)?;
        let fallbacks = fallbacks::judge(&lens, &ledger, &BTreeSet::new(), stored, false);
        Ok(Self {
            root,
            ledger,
            evidence,
            wildcards,
            decisions,
            lens,
            fallbacks,
        })
    }

    /// What the family is today, to attest it or to judge the attestation.
    pub(super) fn snapshot(&self, family: Family) -> Option<Snapshot> {
        let report = self.ledger.families.iter().find(|f| f.family == family)?;
        // The id and its `detail` (alias of a flag, handler of a route...): changing an alias
        // changes what the person read, so the fingerprint. No detector puts a line number
        // there, and the family's `reason` cites the first site (`first at f:12`), which would
        // move with the lines: it stays out of the fingerprint.
        let mut ids: Vec<(&str, String)> = self
            .ledger
            .obligations
            .iter()
            .filter(|o| o.family == family)
            .map(|o| {
                let detail = o.detail.as_deref().unwrap_or_default();
                (o.id.as_str(), detail.replace(['\n', '\r', '\t'], " "))
            })
            .collect();
        ids.sort_unstable();
        // A site without its line number: the file and the reason, with their multiplicity.
        let mut sites: Vec<String> = self
            .ledger
            .unresolved
            .iter()
            .filter(|u| u.family == family)
            .map(|u| {
                let file = u.site.rsplit_once(':').map_or(u.site.as_str(), |(f, _)| f);
                format!("{file}\t{}", u.reason)
            })
            .collect();
        sites.sort_unstable();
        let mut text = format!("state={}\n", report.completeness.label());
        for (id, detail) in &ids {
            let _ = writeln!(text, "id={id}\tdetail={detail}");
        }
        for site in &sites {
            let _ = writeln!(text, "site={site}");
        }
        Some(Snapshot {
            family,
            state: report.completeness,
            obligations: ids.len(),
            unlisted: sites.len(),
            reason: report.reason.clone(),
            fingerprint: fnv16(text.as_bytes()),
        })
    }

    /// What would block with no waiver at all, by kind: the obligations with no case and the
    /// wildcards that were read. A file that was not opened is not part of it: it cannot be
    /// waived.
    pub(super) fn waivable(&self) -> BTreeSet<&str> {
        let mut out: BTreeSet<&str> = self.evidence.uncovered().map(|e| e.id.as_str()).collect();
        out.extend(
            self.wildcards
                .iter()
                .filter(|w| w.unread.is_none())
                .map(|w| w.id.as_str()),
        );
        out.extend(
            self.fallbacks
                .iter()
                .filter(|j| j.blocks())
                .map(|j| j.id.as_str()),
        );
        out
    }

    fn standing(&self) -> Standing {
        let waived = self.decisions.waived();
        let mut blocking = Blocking::default();
        let mut held = Vec::new();
        for e in self.evidence.uncovered() {
            match waived.get(e.id.as_str()) {
                Some(w) => held.push(waived_item(&e.id, w)),
                None => blocking.uncovered.push(Uncovered {
                    id: e.id.clone(),
                    family: e.family,
                    note: e.note.clone(),
                    candidate: e.candidate.clone(),
                }),
            }
        }
        for w in &self.wildcards {
            let item = WildcardItem {
                id: w.id.clone(),
                case: w.case.clone(),
                field: w.field.clone(),
                unread: w.unread.clone(),
            };
            match waived.get(w.id.as_str()) {
                Some(d) if w.unread.is_none() => held.push(waived_item(&w.id, d)),
                _ => blocking.wildcards.push(item),
            }
        }
        let mut notes = self.waiver_notes(&waived);
        for j in &self.fallbacks {
            match &j.class {
                Class::Outside { why } => match waived.get(j.id.as_str()) {
                    Some(w) => held.push(waived_item(&j.id, w)),
                    None => blocking.fallbacks.push(FallbackItem {
                        id: j.id.clone(),
                        kind: j.entry.kind_name().to_string(),
                        entry: j.entry.summary(),
                        status: j.entry.status,
                        why: why.clone(),
                    }),
                },
                Class::Explained { by, .. } => notes.push(format!(
                    "`{}` ({}) is explained by the registry now ({by}): it no longer blocks",
                    j.id,
                    j.entry.summary()
                )),
                Class::Recorded => notes.push(format!(
                    "`{}` ({}) has a recorded case now: it no longer blocks",
                    j.id,
                    j.entry.summary()
                )),
                Class::Refused => {}
            }
        }
        let mut attested = Vec::new();
        for report in &self.ledger.families {
            let family = report.family;
            let latest = self.decisions.attestation(family);
            if report.completeness == Completeness::Complete {
                if let Some(a) = latest {
                    notes.push(format!(
                        "{} is complete now: its attestation ({}) is no longer needed",
                        family.label(),
                        a.adr
                    ));
                }
                continue;
            }
            let Some(now) = self.snapshot(family) else {
                continue;
            };
            match latest {
                Some(a) if a.fingerprint == now.fingerprint => attested.push(AttestedFamily {
                    family,
                    adr: a.adr.clone(),
                    state: a.state,
                    obligations: a.obligations,
                    unlisted: a.unlisted,
                }),
                other => blocking.families.push(UnattestedFamily {
                    family,
                    state: now.state,
                    obligations: now.obligations,
                    unlisted: now.unlisted,
                    reason: now.reason,
                    stale: other.map(|a| StaleAttestation {
                        adr: a.adr.clone(),
                        state: a.state,
                        obligations: a.obligations,
                        unlisted: a.unlisted,
                    }),
                }),
            }
        }
        Standing {
            schema: STANDING_SCHEMA.to_string(),
            language: self.ledger.language,
            blocking,
            waived: held,
            attested,
            notes,
        }
    }

    /// The waived ids that no longer waive anything: the obligation has a case, or no longer
    /// exists.
    fn waiver_notes(&self, waived: &BTreeMap<&str, &Waive>) -> Vec<String> {
        let blocking = self.waivable();
        let known: BTreeSet<&str> = self
            .ledger
            .obligations
            .iter()
            .map(|o| o.id.as_str())
            .collect();
        let stored: BTreeSet<&str> = self.fallbacks.iter().map(|j| j.id.as_str()).collect();
        let mut notes = Vec::new();
        for (id, w) in waived {
            if blocking.contains(id) {
                continue;
            }
            notes.push(if stored.contains(id) {
                format!(
                    "`{id}` is waived ({}) but a recorded case or the registry explains it now: the waiver holds nothing",
                    w.adr
                )
            } else if id.starts_with("fallback:") {
                format!(
                    "`{id}` is waived ({}) but is no longer in {}: the waiver holds nothing",
                    w.adr,
                    fallbacks::STORED_FILE
                )
            } else if known.contains(id) {
                format!(
                    "`{id}` is waived ({}) but has a recorded case now: the waiver holds nothing",
                    w.adr
                )
            } else {
                format!(
                    "`{id}` is waived ({}) but is no longer in the ledger or the recorded cases: the waiver holds nothing",
                    w.adr
                )
            });
        }
        notes
    }
}

fn waived_item(id: &str, w: &Waive) -> WaivedItem {
    WaivedItem {
        id: id.to_string(),
        adr: w.adr.clone(),
        reason: w.reason.clone(),
    }
}

/// The state of a family at the moment it is looked at.
pub(super) struct Snapshot {
    pub family: Family,
    pub state: Completeness,
    pub obligations: usize,
    pub unlisted: usize,
    pub reason: Option<String>,
    /// Hash of the state, the sorted obligation ids and the unenumerated sites without their
    /// line number: shifting the lines of the source does not change it.
    pub fingerprint: String,
}

/// The 64-bit FNV-1a hash of `bytes`, in 16 hexadecimal digits: the same on every platform and
/// Rust version, unlike `DefaultHasher`.
pub(super) fn fnv16(bytes: &[u8]) -> String {
    fallbacks::entry::writer::fnv(bytes)
}

/// What `World::load` reads before the evidence, for `listed`.
pub(super) struct Listed {
    root: PathBuf,
    decisions: Decisions,
    ledger: Ledger,
    sources: Sources,
}

/// What the repository `repo` holds for `verb` (attest, waive, check), refused when there is
/// nothing to decide: no source to list and no recorded case, as in an empty folder or a mistyped
/// path. Every family but `export` would then ask a person to sign for code that does not exist.
/// An original with no source but with recorded cases (a binary) is not refused: its families can
/// only be attested. Nor is a folder with a case that could not be read, stored fallbacks or
/// bindings: the reads that follow report them. The decisions are read first, as `World::load`
/// does, and nothing is written.
pub(super) fn listed(repo: &Path, verb: &str) -> Result<Listed> {
    let root = crate::walk::resolve_root(repo)?;
    let decisions = decisions::read(&root)?;
    let ledger = super::ledger(&root, None)?;
    let sources = Sources::read(&root)?;
    let decided_here = !sources.cli.is_empty()
        || !sources.http.is_empty()
        || !sources.refused.is_empty()
        || [fallbacks::STORED_FILE, evidence::BINDINGS_FILE]
            .iter()
            .any(|file| root.join(file).symlink_metadata().is_ok());
    if let Some(refusal) = ledger.nothing_to(verb, repo)
        && !decided_here
    {
        anyhow::bail!(
            "{refusal}, and nothing recorded: no case, no stored fallback and no bindings file"
        );
    }
    Ok(Listed {
        root,
        decisions,
        ledger,
        sources,
    })
}

pub(crate) fn standing_and_bound(repo: &Path) -> Result<(Standing, Vec<String>)> {
    Ok(World::load(repo)?.standing_and_bound())
}

/// `obligations --check` and the MCP `obligations_check`: the standing and the obligations bound
/// by hand, refused in a folder with nothing to decide (see `listed`).
pub(crate) fn check_and_bound(repo: &Path) -> Result<(Standing, Vec<String>)> {
    Ok(World::from_listed(listed(repo, "check")?)?.standing_and_bound())
}

/// `obligations --check`: the standing, refused in a folder with nothing to decide.
pub fn check(repo: &Path) -> Result<Standing> {
    Ok(check_and_bound(repo)?.0)
}

impl World {
    fn standing_and_bound(&self) -> (Standing, Vec<String>) {
        let bound = self
            .evidence
            .entries
            .iter()
            .filter(|e| e.state == crate::obligations::evidence::Link::Declared)
            .map(|e| e.id.clone())
            .collect();
        (self.standing(), bound)
    }
}

pub(crate) fn write_in_repo(root: &Path, rel: &str, text: &str) -> Result<()> {
    act::check_target(root, rel)?;
    act::write(root, rel, text, act::default_names)
}

/// What stops `app lift` in the repository `repo`. A bad decisions or bindings file is an error:
/// no decision is applied on a file that cannot be read.
pub fn standing(repo: &Path) -> Result<Standing> {
    Ok(World::load(repo)?.standing())
}

/// The ids waived by `rust/obligations-decisions.toml` of the repository `repo`, for `gate`. A
/// missing file waives nothing; a bad file is an error.
pub(crate) fn waived_ids(repo: &Path, language: Lang) -> Result<BTreeSet<String>> {
    let root = crate::walk::resolve_root(repo)?;
    let mut decisions = decisions::read(&root)?;
    if language == Lang::Python
        && decisions.waives.iter().flat_map(|w| &w.items).any(|id| {
            id.strip_prefix("export:")
                .and_then(|rest| rest.rsplit_once('#'))
                .is_some_and(|(file, _)| file.rsplit('/').next() == Some("__init__.py"))
        })
    {
        decisions.resolve_class_aliases(&super::ledger(&root, Some(language))?);
    }
    Ok(decisions
        .waived()
        .keys()
        .map(|id| (*id).to_string())
        .collect())
}

pub(crate) fn size_allowance(repo: &Path, unit: &str) -> Result<Option<Size>> {
    let root = crate::walk::resolve_root(repo)?;
    Ok(decisions::read(&root)?.size(unit).cloned())
}

/// The sentences `app lift` adds to its blockers: one per group, with the command that unblocks.
/// `repo` is the repository as the person names it, to copy the commands.
pub fn lift_blockers(standing: &Standing, repo: &str) -> Vec<String> {
    let mut out = Vec::new();
    let b = &standing.blocking;
    let more = |total: usize, shown: usize| match total.saturating_sub(shown) {
        0 => String::new(),
        n => format!(" and {n} more"),
    };
    let look = format!("`rust-anything obligations {repo} {LISTS_THEM_ALL}");
    if !b.uncovered.is_empty() {
        let cited: Vec<&str> = b
            .uncovered
            .iter()
            .take(CITED)
            .map(|u| u.id.as_str())
            .collect();
        out.push(format!(
            "{} no recorded case exercises: {} ({}{}): record a case for each, name the case that does in rust/obligations-bindings.toml, or `rust-anything obligations waive <id>... --reason \"<why>\" --repo {repo}` (an id or a pattern such as 'flag:*'); {look}",
            plural(b.uncovered.len(), "obligation"),
            by_family(b.uncovered.iter().map(|u| u.family)),
            cited.join(", "),
            more(b.uncovered.len(), CITED)
        ));
    }
    if !b.families.is_empty() {
        let names: Vec<&str> = b.families.iter().map(|f| f.family.label()).collect();
        out.push(format!(
            "{} the ledger cannot prove complete{}: `rust-anything obligations attest {} --reason \"<why>\" --repo {repo}`; {look}",
            plural(b.families.len(), "family"),
            why_unproven(&b.families),
            names.join(" ")
        ));
    }
    if !b.wildcards.is_empty() {
        let cited: Vec<&str> = b
            .wildcards
            .iter()
            .take(CITED)
            .map(|w| w.id.as_str())
            .collect();
        let unread = b.wildcards.iter().filter(|w| w.unread.is_some()).count();
        let tail = if unread > 0 {
            format!(" ({unread} of them could not be opened: fix the file, they cannot be waived)")
        } else {
            String::new()
        };
        out.push(format!(
            "{} in the recorded expected output hold a `...` line that matches any number of lines, or could not be read: {}{}{tail}; `rust-anything obligations waive <id> --reason \"<why>\" --repo {repo}`; {look}",
            plural(b.wildcards.len(), "file"),
            cited.join(", "),
            more(b.wildcards.len(), CITED)
        ));
    }
    if !b.fallbacks.is_empty() {
        let cited: Vec<&str> = b
            .fallbacks
            .iter()
            .take(CITED)
            .map(|f| f.id.as_str())
            .collect();
        let unreadable = if b.fallbacks.iter().any(|f| is_unreadable_kind(&f.kind)) {
            "; a `skipped` or `truncated` one cannot be recorded, only its size is known: run again with a fresh journal, or waive it"
        } else {
            ""
        };
        out.push(format!(
            "{} the front door handed back to the original that no recorded case or registry entry explains: {}{}; `rust-anything obligations fallbacks <journal> --repo {repo} --inputs <file>` then `rust-anything app record --inputs <file>`, or `rust-anything obligations waive <id> --reason \"<why>\" --repo {repo}`; {look}{unreadable}",
            plural(b.fallbacks.len(), "fallback"),
            cited.join(", "),
            more(b.fallbacks.len(), CITED)
        ));
    }
    out
}

fn is_unreadable_kind(kind: &str) -> bool {
    matches!(kind, "skipped" | "truncated")
}

/// The two ways a family of `blocking.families` blocks, said apart: `DECISIONS.md` O25 has them
/// as two, so the sentence of `lift_blockers` never says "nobody attested" over a family whose
/// attestation is there and merely no longer matches the ledger. `families` is never empty.
fn why_unproven(families: &[UnattestedFamily]) -> String {
    let stale = families.iter().filter(|f| f.stale.is_some()).count();
    match (families.len() - stale, stale) {
        (_, 0) => " and nobody attested".to_string(),
        (0, _) => ", with an attestation that no longer matches".to_string(),
        (nobody, stale) => format!(
            ", {nobody} with no attestation and {stale} with an attestation that no longer matches"
        ),
    }
}

fn plural(n: usize, noun: &str) -> String {
    if n == 1 {
        format!("1 {noun}")
    } else if noun == "family" {
        format!("{n} families")
    } else {
        format!("{n} {noun}s")
    }
}

/// `export 3, flag 1`: the count per family, in the registry's order.
fn by_family(families: impl Iterator<Item = Family>) -> String {
    let mut counts: BTreeMap<Family, usize> = BTreeMap::new();
    for f in families {
        *counts.entry(f).or_default() += 1;
    }
    counts
        .iter()
        .map(|(f, n)| format!("{} {n}", f.label()))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The standing for a human: per group the count per family and the first items, the command
/// that unblocks, then what is waived and attested. Use the repository path as the caller
/// supplied it, or `"."` for the current directory.
pub fn standing_text(s: &Standing, repo: impl AsRef<Path>) -> String {
    let mut out = String::new();
    let _ = render(&mut out, s, &crate::app::cli_path(repo));
    out
}

fn render(out: &mut String, s: &Standing, repo: &str) -> std::fmt::Result {
    let b = &s.blocking;
    if s.blocks() {
        writeln!(
            out,
            "Standing of the original's obligations ({}): {} block `app lift`.\n",
            s.language.name(),
            s.blocking_count()
        )?;
    } else {
        writeln!(
            out,
            "Standing of the original's obligations ({}): nothing blocks `app lift`.\n",
            s.language.name()
        )?;
    }
    if !b.uncovered.is_empty() {
        writeln!(
            out,
            "Obligations with no recorded case: {} ({})",
            b.uncovered.len(),
            by_family(b.uncovered.iter().map(|u| u.family))
        )?;
        for u in b.uncovered.iter().take(SHOWN) {
            match &u.note {
                Some(note) => writeln!(out, "  {}  {note}", u.id)?,
                None => writeln!(out, "  {}", u.id)?,
            }
            if let Some(candidate) = &u.candidate {
                writeln!(out, "      to record it: {candidate}")?;
            }
        }
        more_line(out, b.uncovered.len())?;
        writeln!(
            out,
            "  Record a case for each, name the case that exercises it in rust/obligations-bindings.toml\n  (`[[bind]]` with `obligation`, `cases` and `reason`), or decide it is not worth one\n  (an id or a pattern such as 'flag:*'):\n    rust-anything obligations waive <id>... --reason \"<why>\" --repo {repo}\n"
        )?;
    }
    if !b.families.is_empty() {
        // The same words as the sentence of `lift_blockers`: the group holds the families nobody
        // attested and those whose attestation no longer matches, and each line below says which.
        writeln!(
            out,
            "Families the ledger cannot prove complete: {}",
            b.families.len()
        )?;
        for f in &b.families {
            let mut line = format!(
                "  {:<10}  {:<10}  {} listed, {} not listed",
                f.family.label(),
                f.state.label(),
                f.obligations,
                f.unlisted
            );
            if let Some(stale) = &f.stale {
                line.push_str(&format!(
                    "; attested under {} when it had {} listed and {} not listed ({}), so the attestation no longer holds",
                    stale.adr,
                    stale.obligations,
                    stale.unlisted,
                    stale.state.label()
                ));
            }
            writeln!(out, "{line}")?;
            if let Some(reason) = &f.reason {
                writeln!(out, "  {:<10}  {reason}", "")?;
            }
        }
        let names: Vec<&str> = b.families.iter().map(|f| f.family.label()).collect();
        writeln!(
            out,
            "  A person signs what the ledger cannot see:\n    rust-anything obligations attest {} --reason \"<why>\" --repo {repo}\n",
            names.join(" ")
        )?;
    }
    if !b.wildcards.is_empty() {
        writeln!(
            out,
            "Expected files with a `...` line (any number of lines) or that could not be opened: {}",
            b.wildcards.len()
        )?;
        for w in b.wildcards.iter().take(SHOWN) {
            match &w.unread {
                Some(why) => writeln!(out, "  {}  not read: {why}", w.id)?,
                None => writeln!(out, "  {}  ({}, {})", w.id, w.case, w.field)?,
            }
        }
        more_line(out, b.wildcards.len())?;
        writeln!(
            out,
            "  A `...` line makes the file accept any output between its neighbours:\n    rust-anything obligations waive <id>... --reason \"<why>\" --repo {repo}\n  A file that could not be opened is fixed, not waived.\n"
        )?;
    }
    if !b.fallbacks.is_empty() {
        writeln!(
            out,
            "Fallbacks to the original that nothing explains: {}",
            b.fallbacks.len()
        )?;
        for f in b.fallbacks.iter().take(SHOWN) {
            let status = f.status.map_or(String::new(), |s| format!(" -> {s}"));
            writeln!(out, "  {}  {}{status}", f.id, f.entry)?;
            writeln!(out, "      {}", f.why)?;
        }
        more_line(out, b.fallbacks.len())?;
        writeln!(
            out,
            "  Record each as a case, then record it:
    rust-anything obligations fallbacks <journal>... --repo {repo} --inputs <file>
    rust-anything app record {repo} --inputs <file>
  or decide it is not worth one:
    rust-anything obligations waive <id>... --reason \"<why>\" --repo {repo}
"
        )?;
        if b.fallbacks.iter().any(|f| is_unreadable_kind(&f.kind)) {
            writeln!(
                out,
                "  A `skipped` or `truncated` one has only a size to go by, so it cannot be recorded:
    run again with a fresh journal, or waive it
"
            )?;
        }
    }
    if !s.waived.is_empty() {
        writeln!(out, "Waived: {}", s.waived.len())?;
        for w in s.waived.iter().take(SHOWN) {
            writeln!(out, "  {}  {}  {}", w.id, w.adr, w.reason)?;
        }
        more_line(out, s.waived.len())?;
    }
    if !s.attested.is_empty() {
        writeln!(out, "Attested: {}", s.attested.len())?;
        for a in &s.attested {
            writeln!(
                out,
                "  {:<10}  {}  {} listed, {} not listed ({})",
                a.family.label(),
                a.adr,
                a.obligations,
                a.unlisted,
                a.state.label()
            )?;
        }
    }
    if !s.notes.is_empty() {
        writeln!(out, "\nNotes:")?;
        for note in s.notes.iter().take(SHOWN) {
            writeln!(out, "  {note}")?;
        }
        more_line(out, s.notes.len())?;
    }
    Ok(())
}

fn more_line(out: &mut String, total: usize) -> std::fmt::Result {
    if total > SHOWN {
        writeln!(out, "  ... and {} more (see --json)", total - SHOWN)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hash_is_fnv_1a_of_the_bytes() {
        // The published test vectors of 64-bit FNV-1a.
        assert_eq!(fnv16(b""), "cbf29ce484222325");
        assert_eq!(fnv16(b"a"), "af63dc4c8601ec8c");
        assert_eq!(fnv16(b"foobar"), "85944171f73967e8");
    }

    fn sample() -> Standing {
        Standing {
            schema: STANDING_SCHEMA.to_string(),
            language: Lang::Ts,
            blocking: Blocking {
                uncovered: vec![
                    Uncovered {
                        id: "export:a.ts#f".into(),
                        family: Family::Export,
                        note: Some("no case calls it".into()),
                        candidate: Some("{\"fn\":\"f\"}".into()),
                    },
                    Uncovered {
                        id: "flag:a.ts#run/--x".into(),
                        family: Family::Flag,
                        note: None,
                        candidate: None,
                    },
                ],
                families: vec![UnattestedFamily {
                    family: Family::Command,
                    state: Completeness::Enumerated,
                    obligations: 6,
                    unlisted: 0,
                    reason: None,
                    stale: Some(StaleAttestation {
                        adr: "ADR-004".into(),
                        state: Completeness::Enumerated,
                        obligations: 5,
                        unlisted: 0,
                    }),
                }],
                wildcards: vec![WildcardItem {
                    id: "wildcard:unread:rust/app-cases/a.stdout".into(),
                    case: "cli:a".into(),
                    field: "stdout".into(),
                    unread: Some("a link that leaves the repository".into()),
                }],
                fallbacks: vec![FallbackItem {
                    id: "fallback:cli#af63dc4c8601ec8c".into(),
                    kind: "cli".into(),
                    entry: "build --out d".into(),
                    status: Some(0),
                    why: "no command `build` is declared".into(),
                }],
            },
            waived: Vec::new(),
            attested: Vec::new(),
            notes: Vec::new(),
        }
    }

    #[test]
    fn the_text_names_each_group_and_the_command_that_unblocks_it() {
        let text = standing_text(&sample(), "../my app");
        assert!(text.contains("5 block `app lift`"), "{text}");
        assert!(
            text.contains("Obligations with no recorded case: 2 (export 1, flag 1)"),
            "{text}"
        );
        assert!(text.contains("to record it: {\"fn\":\"f\"}"), "{text}");
        let repo = crate::app::cli_path("../my app");
        let waive =
            format!(r#"rust-anything obligations waive <id>... --reason "<why>" --repo {repo}"#);
        let commands: Vec<_> = text
            .lines()
            .map(str::trim)
            .filter(|line| line.starts_with("rust-anything "))
            .collect();
        assert_eq!(
            commands,
            [
                waive.clone(),
                format!(
                    r#"rust-anything obligations attest command --reason "<why>" --repo {repo}"#
                ),
                waive.clone(),
                format!(
                    "rust-anything obligations fallbacks <journal>... --repo {repo} --inputs <file>"
                ),
                format!("rust-anything app record {repo} --inputs <file>"),
                waive,
            ]
        );
        assert!(
            text.contains("attested under ADR-004 when it had 5 listed"),
            "{text}"
        );
        assert!(
            text.contains("not read: a link that leaves the repository"),
            "{text}"
        );
        assert!(
            text.contains("A file that could not be opened is fixed, not waived."),
            "{text}"
        );
    }

    #[test]
    fn the_lift_blockers_are_one_line_per_group_with_the_unblocking_command() {
        let lines = lift_blockers(&sample(), "app");
        assert_eq!(lines.len(), 4, "{lines:?}");
        assert!(lines[0].starts_with("2 obligations no recorded case exercises: export 1, flag 1 (export:a.ts#f, flag:a.ts#run/--x)"), "{}", lines[0]);
        assert!(
            lines[0]
                .contains("rust-anything obligations waive <id>... --reason \"<why>\" --repo app")
        );
        assert!(lines[0].contains("rust/obligations-bindings.toml"));
        assert!(
            lines[1]
                .contains("rust-anything obligations attest command --reason \"<why>\" --repo app")
        );
        assert!(
            lines[1].starts_with(
                "1 family the ledger cannot prove complete, with an attestation that no longer matches:"
            ),
            "{}",
            lines[1]
        );
        assert!(
            lines[2].contains("1 of them could not be opened: fix the file, they cannot be waived")
        );
        assert!(
            lines[3].starts_with("1 fallback the front door handed back to the original that no recorded case or registry entry explains: fallback:cli#af63dc4c8601ec8c"),
            "{}",
            lines[3]
        );
        assert!(
            lines[3].contains(
                "rust-anything obligations fallbacks <journal> --repo app --inputs <file>"
            )
        );
        assert!(lines[3].contains("rust-anything app record --inputs <file>"));
        assert!(
            lines[3].contains("rust-anything obligations waive <id> --reason \"<why>\" --repo app")
        );
        for line in &lines {
            assert!(
                line.ends_with("`rust-anything obligations app --check` lists them all"),
                "{line}"
            );
        }
    }

    #[test]
    fn a_long_list_is_cut_and_says_how_many_are_left() {
        let mut s = sample();
        s.blocking.uncovered = (0..60)
            .map(|i| Uncovered {
                id: format!("export:a.ts#f{i:02}"),
                family: Family::Export,
                note: None,
                candidate: None,
            })
            .collect();
        let text = standing_text(&s, ".");
        assert!(text.contains("... and 10 more (see --json)"), "{text}");
        assert!(text.contains("export:a.ts#f49"));
        assert!(!text.contains("export:a.ts#f50"));
        let lines = lift_blockers(&s, ".");
        assert!(lines[0].contains("and 50 more"), "{}", lines[0]);
    }

    #[test]
    fn nothing_blocking_says_so() {
        let mut s = sample();
        s.blocking = Blocking::default();
        assert!(!s.blocks());
        assert!(standing_text(&s, ".").contains("nothing blocks `app lift`"));
        assert!(lift_blockers(&s, ".").is_empty());
    }

    #[test]
    fn a_family_whose_attestation_went_stale_is_not_said_to_have_none() {
        // `sample()` carries one family, attested under ADR-004 when it had one obligation less:
        // it blocks because the attestation no longer matches, not because nobody signed.
        let stale = sample();
        let text = standing_text(&stale, ".");
        assert!(
            text.contains("Families the ledger cannot prove complete: 1"),
            "{text}"
        );
        assert!(!text.contains("nobody has attested"), "{text}");
        let line = &lift_blockers(&stale, "app")[1];
        assert!(
            line.starts_with(
                "1 family the ledger cannot prove complete, with an attestation that no longer matches:"
            ),
            "{line}"
        );
        assert!(!line.contains("nobody attested"), "{line}");

        // The two reasons are told apart, not merged: one family nobody attested, one stale.
        let mut mixed = sample();
        mixed.blocking.families.push(UnattestedFamily {
            family: Family::Route,
            state: Completeness::Partial,
            obligations: 0,
            unlisted: 2,
            reason: None,
            stale: None,
        });
        let line = &lift_blockers(&mixed, "app")[1];
        assert!(
            line.starts_with(
                "2 families the ledger cannot prove complete, 1 with no attestation and 1 with an attestation that no longer matches:"
            ),
            "{line}"
        );

        // A family nobody attested at all still says so.
        let mut fresh = sample();
        fresh.blocking.families[0].stale = None;
        let line = &lift_blockers(&fresh, "app")[1];
        assert!(
            line.starts_with("1 family the ledger cannot prove complete and nobody attested:"),
            "{line}"
        );
    }
}
