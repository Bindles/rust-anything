//! `obligations fallbacks`: what the generated front door handed back to the original while it
//! was in use. The recorded cases say what the person thought to try; the journal says what the
//! application really received, and what the Rust could not do alone.
//!
//! The dangerous direction is a false "covered": an entry is declared recorded or explained
//! only if the rule that links the cases says so, with equal arguments, path and content, and
//! when in doubt it is outside. Outside, it blocks `app lift` until a person has either
//! recorded it (`app record --inputs`) or waived it (`waive`).
//!
//! The journal is read like the decisions: strictly, all faults at once with `file:line`, and
//! nothing is applied if there is one.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::io::Read as _;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use serde::Serialize;
use serde_json::json;

use super::{World, act};
use crate::front_door::{APP_DIR, AppKind, STATE_FILE, State};
use crate::obligations::evidence::{Opened, open};

mod classify;
pub(super) mod entry;

pub(super) use classify::{Class, Judged, judge};
pub(super) use entry::Entry;
use entry::merge;
use entry::writer::MAX_FILE;

/// Where `--write` stores the entries outside the registry, from the repository root.
pub const STORED_FILE: &str = "rust/obligations-fallbacks.jsonl";
/// Version of the report format.
pub const FALLBACKS_SCHEMA: &str = "rust-anything/fallbacks@1";
/// A journal bigger than this is not read: the front door never writes that much.
const MAX_JOURNAL: u64 = 16 * 1024 * 1024;
/// Number of items shown per group in the text; the JSON lists them all.
const SHOWN: usize = 50;

/// What the command reads and writes.
pub struct Options<'a> {
    pub repo: &'a Path,
    pub journals: &'a [PathBuf],
    /// Stores the entries outside the registry in `rust/obligations-fallbacks.jsonl`.
    pub write: bool,
    /// Writes the `app record --inputs` lines for the outside entries and the candidates.
    pub inputs: Option<&'a Path>,
}

/// An entry of the journal, as the report shows it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Item {
    pub id: String,
    /// The command line or the request.
    pub entry: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<u16>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub lossy: bool,
    /// Why the registry does not read it (outside), or what reads it (candidate).
    pub note: String,
    /// The obligations without a case that a case of this entry would move to `matched`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub covers: Vec<String>,
    /// The ADR that waives it, when it is waived.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waived: Option<String>,
}

/// A written line whose stdin or body is missing: the journal keeps only its length.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ByHand {
    pub id: String,
    pub todo: String,
}

/// An entry that could not be written to the `--inputs` file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct NotWritten {
    pub id: String,
    pub why: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct InputsOut {
    /// The file created; absent when there was nothing to put in it and no file was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    pub written: usize,
    pub by_hand: Vec<ByHand>,
    pub not_written: Vec<NotWritten>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct StoredOut {
    pub path: String,
    pub total: usize,
    pub added: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Report {
    pub schema: String,
    /// `cli` or `http`.
    pub kind: String,
    pub journals: usize,
    /// The entry lines read, duplicates included, and the distinct entries.
    pub lines: usize,
    pub distinct: usize,
    /// The lines too long to be written: only their size is known.
    pub skipped: usize,
    pub warnings: Vec<String>,
    /// Refused by the original: counted, they do not block.
    pub refused: usize,
    pub recorded: usize,
    /// Explained by the registry and moving no obligation to `matched`.
    pub explained: usize,
    pub candidates: Vec<Item>,
    pub outside: Vec<Item>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inputs: Option<InputsOut>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stored: Option<StoredOut>,
}

/// The faults, one per line.
fn bullets(faults: &[String]) -> String {
    faults
        .iter()
        .map(|f| format!("  - {f}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The kind of the application in the repository `root`, read from the front door's state under
/// the repository's file guard. Without a front door there is nothing to journal.
pub(super) fn app_kind(root: &Path) -> Result<AppKind> {
    let rel = format!("{APP_DIR}/{STATE_FILE}");
    match open(root, &rel) {
        Opened::Absent => {
            let dir = crate::app::cli_path(root.join(APP_DIR));
            let repo = crate::app::cli_path(root);
            bail!("no front door in {dir}: run `rust-anything app front-door {repo}` first")
        }
        Opened::Refused(why) => bail!("{rel} is not opened: {why}"),
        Opened::Text(text) => serde_json::from_str::<State>(&text)
            .map(|state| state.kind)
            .with_context(|| format!("parsing {rel}")),
    }
}

/// The entries stored by `--write`, one per identity. Absent gives no entry; a file that does
/// not open or that is wrong is an error that lists its faults: what cannot be read does not
/// count as "nothing to block".
pub(super) fn stored(root: &Path) -> Result<Vec<Entry>> {
    let text = match open(root, STORED_FILE) {
        Opened::Absent => return Ok(Vec::new()),
        Opened::Refused(why) => bail!("{STORED_FILE} is not opened: {why}"),
        Opened::Text(text) => text,
    };
    let kind = app_kind(root).with_context(|| {
        format!("{STORED_FILE} is there, and its lines are read as the kind of the application")
    })?;
    stored_from_text(&text, kind, &Entry::id)
}

/// The text of the stored file read as `stored` reads it; `id_of` gives each entry's id.
fn stored_from_text(
    text: &str,
    kind: AppKind,
    id_of: &dyn Fn(&Entry) -> String,
) -> Result<Vec<Entry>> {
    let mut read = entry::read_stored(text, STORED_FILE, kind);
    let merged = merge(read.entries.drain(..).map(|(_, e)| e));
    // Two identities stored under one id: it is no longer known which one a waiver covers.
    read.faults.extend(entry::collisions(&merged, id_of));
    if !read.faults.is_empty() {
        bail!("invalid {STORED_FILE}:\n{}", bullets(&read.faults));
    }
    Ok(merged)
}

/// The journal `path` as text, and whether it reached the size where the front door stops
/// writing. A path that is not a regular file (a pipe that would never answer) is not opened.
fn read_journal(path: &Path) -> Result<(String, bool), String> {
    let shown = path.display();
    let meta = std::fs::metadata(path).map_err(|e| format!("{shown}: {e}"))?;
    if !meta.is_file() {
        return Err(format!("{shown}: not a regular file"));
    }
    if meta.len() > MAX_JOURNAL {
        return Err(format!(
            "{shown}: {} bytes, more than the {} MiB that are read",
            meta.len(),
            MAX_JOURNAL >> 20
        ));
    }
    let file = std::fs::File::open(path).map_err(|e| format!("{shown}: {e}"))?;
    // The path may have changed in between: what was opened is what is judged.
    let meta = file.metadata().map_err(|e| format!("{shown}: {e}"))?;
    if !meta.is_file() {
        return Err(format!("{shown}: not a regular file"));
    }
    let mut bytes = Vec::new();
    file.take(MAX_JOURNAL + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("{shown}: {e}"))?;
    if bytes.len() as u64 > MAX_JOURNAL {
        return Err(format!(
            "{shown}: more than the {} MiB that are read",
            MAX_JOURNAL >> 20
        ));
    }
    let text = String::from_utf8(bytes).map_err(|_| format!("{shown}: not UTF-8 text"))?;
    Ok((text, meta.len() >= MAX_FILE))
}

fn item(j: &Judged, waived: Option<String>) -> Item {
    let (note, covers) = match &j.class {
        Class::Explained { by, gains } => (by.clone(), gains.clone()),
        Class::Outside { why } => (why.clone(), Vec::new()),
        Class::Recorded => ("a recorded case has it".to_string(), Vec::new()),
        Class::Refused => ("the original refused it".to_string(), Vec::new()),
    };
    Item {
        id: j.id.clone(),
        entry: j.entry.summary(),
        status: j.entry.status,
        lossy: matches!(j.entry.identity, entry::Identity::Cli { lossy: true, .. }),
        note,
        covers,
        waived,
    }
}

/// Reads the journals, classifies each distinct entry, and stores what is asked. Nothing is
/// written before everything has been read without a fault.
pub fn run(opts: &Options) -> Result<Report> {
    ensure!(
        !opts.journals.is_empty(),
        "nothing to read: name at least one journal"
    );
    let _turn = if opts.write {
        Some(act::lock(opts.repo)?)
    } else {
        None
    };
    let world = World::load(opts.repo)?;
    let kind = app_kind(&world.root)?;
    ensure!(
        kind != AppKind::Library,
        "a library has no front door to journal: there is nothing to read"
    );
    let mut faults: Vec<String> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();
    let mut found: Vec<Entry> = Vec::new();
    let (mut lines, mut skipped) = (0usize, 0usize);
    for path in opts.journals {
        let label = path.display().to_string();
        match read_journal(path) {
            Err(why) => faults.push(why),
            Ok((text, reached)) => {
                if reached {
                    warnings.push(format!(
                        "{label} reached {} MiB: later fallbacks were not written, so this is not all of them",
                        MAX_FILE >> 20
                    ));
                }
                let read = entry::read(&text, &label, kind);
                faults.extend(read.faults);
                skipped += read.skipped;
                lines += read
                    .entries
                    .iter()
                    .filter(|(_, e)| !e.is_unreadable())
                    .count();
                found.extend(read.entries.into_iter().map(|(_, e)| e));
                // A full journal does not say everything: what is missing does not count as
                // "nothing", it blocks like an entry, and only a waiver or a fresh journal covers
                // it.
                if reached {
                    found.push(Entry {
                        identity: entry::Identity::Truncated {
                            bytes: text.len() as u64,
                            fnv: entry::writer::fnv(text.as_bytes()),
                        },
                        status: None,
                    });
                }
            }
        }
    }
    let distinct = merge(found);
    if !faults.is_empty() {
        bail!(
            "invalid journal, nothing was applied:\n{}",
            bullets(&faults)
        );
    }
    if skipped > 0 {
        warnings.push(format!(
            "{skipped} fallback(s) were too long to be written: nothing is known about them but their size; each blocks until it is waived or the journal is made again"
        ));
    }
    let uncovered: BTreeSet<String> = world.evidence.uncovered().map(|e| e.id.clone()).collect();
    let judged = judge(&world.lens, &world.ledger, &uncovered, distinct, true);

    let decided = world.decisions.waived();
    let waived_of = |id: &str| decided.get(id).map(|w| w.adr.clone());
    let mut report = Report {
        schema: FALLBACKS_SCHEMA.to_string(),
        kind: if kind == AppKind::Cli { "cli" } else { "http" }.to_string(),
        journals: opts.journals.len(),
        lines,
        distinct: judged.len(),
        skipped,
        warnings,
        refused: 0,
        recorded: 0,
        explained: 0,
        candidates: Vec::new(),
        outside: Vec::new(),
        inputs: None,
        stored: None,
    };
    for j in &judged {
        match &j.class {
            Class::Refused => report.refused += 1,
            Class::Recorded => report.recorded += 1,
            Class::Explained { gains, .. } if gains.is_empty() => report.explained += 1,
            Class::Explained { .. } => report.candidates.push(item(j, None)),
            Class::Outside { .. } => report.outside.push(item(j, waived_of(&j.id))),
        }
    }
    report.candidates.sort_by(|a, b| a.id.cmp(&b.id));
    report.outside.sort_by(|a, b| a.id.cmp(&b.id));

    // The lines for `app record --inputs`: the outside entries and the candidates, not the others.
    let wanted: Vec<&Judged> = {
        let mut w: Vec<&Judged> = judged
            .iter()
            .filter(|j| {
                j.blocks()
                    || matches!(&j.class, Class::Explained { gains, .. } if !gains.is_empty())
            })
            .collect();
        w.sort_by(|a, b| a.id.cmp(&b.id));
        w
    };
    let inputs = opts.inputs.map(|_| inputs_for(&wanted));
    let stored_text = opts
        .write
        .then(|| store(&world, &judged, kind))
        .transpose()?;

    // Everything is ready and read back: write.
    // The `--inputs` file is created first: if it cannot be (the target exists, the folder is
    // missing), nothing is stored either.
    let mut wrote = false;
    if let (Some(path), Some((text, mut out))) = (opts.inputs, inputs) {
        if out.written > 0 {
            create_new_file(path, &text)?;
            out.path = Some(path.display().to_string());
            wrote = true;
        }
        report.inputs = Some(out);
    }
    if let Some(plan) = stored_text {
        if plan.added > 0 {
            act::check_target(&world.root, STORED_FILE)?;
            act::write(&world.root, STORED_FILE, &plan.text, act::default_names)?;
            wrote = true;
        }
        report.stored = Some(StoredOut {
            path: STORED_FILE.to_string(),
            total: plan.total,
            added: plan.added,
        });
    }
    if wrote {
        report.warnings.push(WRITTEN_WARNING.to_string());
    }
    Ok(report)
}

/// What the person must know about what the command just wrote.
pub const WRITTEN_WARNING: &str =
    "these files hold command lines and query strings as typed: review them before committing";

/// The `--inputs` lines for `wanted`, and what could not be written. Nothing that `app record`
/// does not read: a name, the arguments or the method and the path.
fn inputs_for(wanted: &[&Judged]) -> (String, InputsOut) {
    let mut text = String::new();
    let mut out = InputsOut {
        path: None,
        written: 0,
        by_hand: Vec::new(),
        not_written: Vec::new(),
    };
    for j in wanted {
        match &j.entry.identity {
            entry::Identity::Cli { lossy: true, .. } => out.not_written.push(NotWritten {
                id: j.id.clone(),
                why: "an argument is not UTF-8, and an inputs line holds text".to_string(),
            }),
            entry::Identity::Cli { args, stdin, .. } => {
                let line = json!({ "name": j.case_name(), "args": args });
                let _ = writeln!(text, "{line}");
                out.written += 1;
                if let Some(d) = stdin.as_ref().filter(|d| d.bytes > 0) {
                    out.by_hand.push(ByHand {
                        id: j.id.clone(),
                        todo: format!("add its stdin ({} bytes) by hand", d.bytes),
                    });
                }
            }
            entry::Identity::Http { method, path, body } => {
                let line = json!({ "name": j.case_name(), "method": method, "path": path });
                let _ = writeln!(text, "{line}");
                out.written += 1;
                if let Some(d) = body.as_ref().filter(|d| d.bytes > 0) {
                    out.by_hand.push(ByHand {
                        id: j.id.clone(),
                        todo: format!("add its body ({} bytes) by hand", d.bytes),
                    });
                }
            }
            entry::Identity::Skipped { .. } | entry::Identity::Truncated { .. } => {
                out.not_written.push(NotWritten {
                    id: j.id.clone(),
                    why: "nothing is known of it but its size, so no line can be written: run again with a fresh journal, or waive it".to_string(),
                });
            }
        }
    }
    (text, out)
}

/// The name and the folder of the `--inputs` file: a missing folder is not created for the
/// person. That the target does not exist is judged in one place only, `create_new` in
/// `create_new_file`, which never follows a link nor replaces a file. Nothing is written here.
fn check_new_target(path: &Path) -> Result<()> {
    ensure!(
        path.file_name().is_some(),
        "{} names no file",
        path.display()
    );
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        ensure!(
            dir.is_dir(),
            "the folder {} does not exist: create it first, nothing is created for you",
            dir.display()
        );
    }
    Ok(())
}

/// Creates `path` with `text`; it must not exist: `create_new` on the target itself, so never
/// through a link nor over a file.
fn create_new_file(path: &Path, text: &str) -> Result<()> {
    check_new_target(path)?;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::AlreadyExists {
                anyhow::anyhow!(
                    "{} already exists: remove it or name another file",
                    path.display()
                )
            } else {
                anyhow::Error::new(e).context(format!("creating {}", path.display()))
            }
        })?;
    if let Err(e) = std::io::Write::write_all(&mut file, text.as_bytes()) {
        // A half-written file is not left behind.
        drop(file);
        let _ = std::fs::remove_file(path);
        return Err(anyhow::Error::new(e).context(format!("writing {}", path.display())));
    }
    Ok(())
}

/// What `--write` would write.
struct Plan {
    text: String,
    total: usize,
    added: usize,
}

/// The entries already stored plus those of the journal that are outside, sorted, one per
/// identity. The composed text is read back by the reader that will judge it before it is written.
fn store(world: &World, judged: &[Judged], kind: AppKind) -> Result<Plan> {
    let existing: Vec<Entry> = world.fallbacks.iter().map(|j| j.entry.clone()).collect();
    let known: BTreeSet<&str> = world.fallbacks.iter().map(|j| j.id.as_str()).collect();
    let added = judged
        .iter()
        .filter(|j| j.blocks() && !known.contains(j.id.as_str()))
        .count();
    let merged = merge(
        existing.into_iter().chain(
            judged
                .iter()
                .filter(|j| j.blocks())
                .map(|j| j.entry.clone()),
        ),
    );
    let text = compose(&merged, kind, &Entry::id)?;
    Ok(Plan {
        text,
        total: merged.len(),
        added,
    })
}

/// The text of the stored file for `merged`, read back by the reader that will judge it. Two
/// entries stored under one id (`id_of`) are not written.
fn compose(merged: &[Entry], kind: AppKind, id_of: &dyn Fn(&Entry) -> String) -> Result<String> {
    let clashes = entry::collisions(merged, id_of);
    ensure!(
        clashes.is_empty(),
        "the composed {STORED_FILE} holds ids that two entries share: {}; nothing was written",
        clashes.join("; ")
    );
    let mut text = String::new();
    for e in merged {
        text.push_str(&e.stored_line());
        text.push('\n');
    }
    let back = entry::read_stored(&text, STORED_FILE, kind);
    ensure!(
        back.faults.is_empty() && back.entries.len() == merged.len(),
        "the composed {STORED_FILE} would not be read back as written: {}; nothing was written",
        back.faults.join("; ")
    );
    Ok(text)
}

/// The report for a human.
pub fn text(r: &Report) -> String {
    let mut out = String::new();
    let _ = render(&mut out, r);
    out
}

fn render(out: &mut String, r: &Report) -> std::fmt::Result {
    writeln!(
        out,
        "Fallbacks of the {} front door, from {} journal(s): {} line(s), {} distinct.",
        r.kind.to_uppercase(),
        r.journals,
        r.lines,
        r.distinct
    )?;
    writeln!(
        out,
        "  refused by the original (counted, they do not block): {}",
        r.refused
    )?;
    writeln!(out, "  already recorded: {}", r.recorded)?;
    writeln!(
        out,
        "  explained by the registry, covering no new obligation: {}",
        r.explained
    )?;
    writeln!(
        out,
        "  explained and covering an obligation: {}",
        r.candidates.len()
    )?;
    writeln!(out, "  outside the registry: {}", r.outside.len())?;
    for w in &r.warnings {
        writeln!(out, "  warning: {w}")?;
    }
    if !r.candidates.is_empty() {
        writeln!(
            out,
            "\nExplained, and a recorded case would cover an obligation: {}",
            r.candidates.len()
        )?;
        for c in r.candidates.iter().take(SHOWN) {
            writeln!(out, "  {}  {}", c.id, c.entry)?;
            writeln!(out, "      covers: {}", c.covers.join(", "))?;
        }
        more_line(out, r.candidates.len())?;
    }
    if !r.outside.is_empty() {
        writeln!(
            out,
            "\nOutside the registry (served by the original or unreadable, recorded nowhere, explained by nothing): {}",
            r.outside.len()
        )?;
        for o in r.outside.iter().take(SHOWN) {
            let status = o.status.map_or(String::new(), |s| format!(" -> {s}"));
            let waived = o
                .waived
                .as_ref()
                .map_or(String::new(), |adr| format!(" (waived, {adr})"));
            writeln!(out, "  {}  {}{status}{waived}", o.id, o.entry)?;
            writeln!(out, "      {}", o.note)?;
        }
        more_line(out, r.outside.len())?;
    }
    if let Some(i) = &r.inputs {
        match &i.path {
            Some(path) if i.written > 0 => writeln!(
                out,
                "\nWrote {} line(s) to {path}: record them with `rust-anything app record --inputs {path}`.",
                i.written
            )?,
            _ => writeln!(out, "\nNo inputs to write: no file was created.")?,
        }
        for b in &i.by_hand {
            writeln!(out, "  {}  {}", b.id, b.todo)?;
        }
        for n in &i.not_written {
            writeln!(out, "  {}  not written: {}", n.id, n.why)?;
        }
    }
    if let Some(s) = &r.stored {
        if s.added == 0 {
            writeln!(
                out,
                "\nNothing new to store: {} holds {} entries already.",
                s.path, s.total
            )?;
        } else {
            writeln!(
                out,
                "\nStored {} new entries in {} ({} in all): `app lift` stops on each until it is recorded or waived.",
                s.added, s.path, s.total
            )?;
        }
    } else if !r.outside.is_empty() {
        writeln!(
            out,
            "\n`--write` stores the entries outside the registry in {STORED_FILE}, where `app lift` stops on them."
        )?;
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
mod snippet_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::obligations::evidence::Digest;

    fn cli(args: &[&str], lossy: bool, stdin: Option<(u64, &str)>, status: u16) -> Judged {
        let entry = Entry {
            identity: entry::Identity::Cli {
                args: args.iter().map(|a| a.to_string()).collect(),
                lossy,
                stdin: stdin.map(|(bytes, fnv)| Digest {
                    bytes,
                    fnv: fnv.to_string(),
                }),
            },
            status: Some(status),
        };
        Judged {
            id: entry.id(),
            class: Class::Outside {
                why: "test".to_string(),
            },
            entry,
        }
    }

    fn http(method: &str, path: &str, body: Option<(u64, &str)>) -> Judged {
        let entry = Entry {
            identity: entry::Identity::Http {
                method: method.to_string(),
                path: path.to_string(),
                body: body.map(|(bytes, fnv)| Digest {
                    bytes,
                    fnv: fnv.to_string(),
                }),
            },
            status: Some(200),
        };
        Judged {
            id: entry.id(),
            class: Class::Outside {
                why: "test".to_string(),
            },
            entry,
        }
    }

    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "rust-anything-fallbacks-unit-{}-{tag}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_cli_lines_are_read_back_by_app_record_with_their_names_and_arguments() {
        let a = cli(&["build", "--out", "d"], false, None, 0);
        let b = cli(&["say \"hi\"", "é\\"], false, None, 0);
        let wanted = [&a, &b];
        let dir = scratch("cli-inputs");
        let path = dir.join("inputs.jsonl");
        let (text, out) = inputs_for(&wanted);
        assert_eq!(
            (out.written, out.by_hand.len(), out.not_written.len()),
            (2, 0, 0)
        );
        std::fs::write(&path, &text).unwrap();
        let back = crate::app::read_inputs_for_test(&path).unwrap();
        assert_eq!(back.len(), 2, "{text}");
        assert_eq!(back[0].0.as_deref(), Some(a.case_name().as_str()));
        assert_eq!(back[0].1, ["build", "--out", "d"]);
        assert_eq!(back[1].0.as_deref(), Some(b.case_name().as_str()));
        assert_eq!(back[1].1, ["say \"hi\"", "é\\"]);
        assert!(back.iter().all(|(_, _, stdin)| stdin.is_none()));
        assert!(
            a.case_name().starts_with("fallback-") && a.case_name().len() == "fallback-".len() + 16
        );
    }

    #[test]
    fn a_stdin_that_the_journal_only_measured_is_listed_to_be_added_by_hand() {
        let with = cli(&["fmt"], false, Some((12, "af63dc4c8601ec8c")), 0);
        let empty = cli(&["fmt", "-"], false, Some((0, "cbf29ce484222325")), 0);
        let wanted = [&with, &empty];
        let (text, out) = inputs_for(&wanted);
        assert_eq!(out.written, 2, "{text}");
        // An empty stdin has nothing to add; a 12-byte stdin does.
        assert_eq!(out.by_hand.len(), 1, "{:?}", out.by_hand);
        assert_eq!(out.by_hand[0].id, with.id);
        assert_eq!(out.by_hand[0].todo, "add its stdin (12 bytes) by hand");
    }

    #[test]
    fn a_lossy_entry_is_not_written_and_says_why() {
        let lossy = cli(&["b\u{fffd}c"], true, None, 0);
        let fine = cli(&["ok"], false, None, 0);
        let wanted = [&lossy, &fine];
        let (text, out) = inputs_for(&wanted);
        assert_eq!(out.written, 1);
        assert!(!text.contains('\u{fffd}'), "{text}");
        assert_eq!(out.not_written.len(), 1);
        assert_eq!(out.not_written[0].id, lossy.id);
        assert!(
            out.not_written[0].why.contains("not UTF-8"),
            "{:?}",
            out.not_written
        );
    }

    #[test]
    fn the_http_lines_are_read_back_with_a_method_and_a_path_and_a_body_is_by_hand() {
        let get = http("GET", "/users?id=1", None);
        let post = http("POST", "/users", Some((17, "0123456789abcdef")));
        let wanted = [&get, &post];
        let dir = scratch("http-inputs");
        let path = dir.join("inputs.jsonl");
        let (text, out) = inputs_for(&wanted);
        assert_eq!(out.written, 2, "{text}");
        assert_eq!(out.by_hand.len(), 1);
        assert_eq!(out.by_hand[0].id, post.id);
        assert_eq!(out.by_hand[0].todo, "add its body (17 bytes) by hand");
        std::fs::write(&path, &text).unwrap();
        let back = crate::http::read_inputs_for_test(&path).unwrap();
        assert_eq!(back.len(), 2, "{text}");
        assert_eq!(back[0].0.as_deref(), Some(get.case_name().as_str()));
        assert_eq!(
            (back[0].1.method.as_str(), back[0].1.path.as_str()),
            ("GET", "/users?id=1")
        );
        assert_eq!(
            (back[1].1.method.as_str(), back[1].1.path.as_str()),
            ("POST", "/users")
        );
        assert!(
            back.iter()
                .all(|(_, r)| r.body.is_none() && r.headers.is_empty())
        );
    }

    #[test]
    fn nothing_is_written_when_there_is_nothing_to_write() {
        let (text, out) = inputs_for(&[]);
        assert!(text.is_empty());
        assert_eq!(out.written, 0);
    }

    fn state_json(kind: &str) -> String {
        // The front door state that `State` reads: the kind is enough for this file's tests.
        format!("{{\"schema\":\"t\",\"name\":\"t\",\"commands\":[],\"kind\":\"{kind}\"}}")
    }

    fn app_root(tag: &str, kind: &str) -> PathBuf {
        let root = scratch(tag);
        let dir = root.join(APP_DIR);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(STATE_FILE), state_json(kind)).unwrap();
        root
    }

    #[test]
    fn no_stored_file_is_no_entry_and_a_stored_file_is_read_as_the_kind_of_the_app() {
        let root = app_root("stored-ok", "cli");
        assert!(stored(&root).unwrap().is_empty());
        let line = "{\"v\":1,\"kind\":\"cli\",\"args\":[\"x\"],\"status\":3}\n";
        std::fs::write(root.join(STORED_FILE), line).unwrap();
        let got = stored(&root).unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].status, Some(3));
    }

    #[test]
    fn a_stored_file_that_cannot_be_read_is_an_error_that_lists_its_faults() {
        let root = app_root("stored-bad", "cli");
        let text = "{\"v\":1,\"kind\":\"cli\",\"args\":[\"x\"],\"status\":3}\n\
                    {\"v\":2,\"kind\":\"cli\",\"args\":[],\"status\":0}\n\
                    not json\n\
                    {\"v\":1,\"kind\":\"http\",\"method\":\"GET\",\"path\":\"/a\",\"status\":200}\n\
                    {\"v\":1,\"kind\":\"nope\",\"bytes\":1}\n";
        std::fs::write(root.join(STORED_FILE), text).unwrap();
        let err = format!("{:#}", stored(&root).unwrap_err());
        assert!(
            err.contains("invalid rust/obligations-fallbacks.jsonl"),
            "{err}"
        );
        for line in [2, 3, 4, 5] {
            assert!(
                err.contains(&format!("{STORED_FILE}:{line}")),
                "line {line}: {err}"
            );
        }
        assert!(!err.contains(&format!("{STORED_FILE}:1:")), "{err}");
    }

    #[test]
    fn a_stored_file_holds_skipped_and_truncated_lines_for_a_cli_and_for_an_http_app() {
        let text = "{\"v\":1,\"kind\":\"skipped\",\"bytes\":70000,\"fnv\":\"af63dc4c8601ec8c\"}\n\
                    {\"v\":1,\"kind\":\"truncated\",\"bytes\":1048600,\"fnv\":\"af63dc4c8601ec8c\"}\n";
        for kind in ["cli", "http"] {
            let root = app_root(&format!("stored-unreadable-{kind}"), kind);
            std::fs::write(root.join(STORED_FILE), text).unwrap();
            let got = stored(&root).unwrap();
            assert_eq!(got.len(), 2, "{kind}");
            assert!(got.iter().all(|e| e.is_unreadable()), "{kind}: {got:?}");
        }
    }

    #[test]
    fn a_journal_does_not_accept_a_truncated_line_which_only_the_stored_file_holds() {
        let line = "{\"v\":1,\"kind\":\"truncated\",\"bytes\":9,\"fnv\":\"af63dc4c8601ec8c\"}\n";
        assert!(!entry::read(line, "j", AppKind::Cli).faults.is_empty());
        assert!(
            entry::read_stored(line, "s", AppKind::Cli)
                .faults
                .is_empty()
        );
    }

    #[test]
    fn two_identities_that_share_an_id_are_a_fault_and_the_same_one_twice_is_not() {
        let a = entry::Identity::Skipped {
            bytes: 1,
            fnv: "af63dc4c8601ec8c".into(),
        };
        let b = entry::Identity::Skipped {
            bytes: 2,
            fnv: "af63dc4c8601ec8c".into(),
        };
        let same = entry::id_collisions([("x".to_string(), &a), ("x".to_string(), &a)]);
        assert!(same.is_empty(), "{same:?}");
        let other = entry::id_collisions([("x".to_string(), &a), ("x".to_string(), &b)]);
        assert_eq!(other.len(), 1, "{other:?}");
        assert!(other[0].contains("two different entries have the id x"));
        let apart = entry::id_collisions([("x".to_string(), &a), ("y".to_string(), &b)]);
        assert!(apart.is_empty(), "{apart:?}");
    }

    #[test]
    fn two_entries_that_share_an_id_are_refused_when_the_stored_file_is_read_and_when_it_is_composed()
     {
        // A fingerprint collision cannot be built: the id comes from a function that puts
        // everything under the same one.
        let same = |_: &Entry| "fallback:cli#0000000000000000".to_string();
        let text = "{\"v\":1,\"kind\":\"cli\",\"args\":[\"a\"],\"status\":0}\n\
                    {\"v\":1,\"kind\":\"cli\",\"args\":[\"b\"],\"status\":0}\n";
        let err = format!(
            "{:#}",
            stored_from_text(text, AppKind::Cli, &same).unwrap_err()
        );
        assert!(
            err.contains("invalid rust/obligations-fallbacks.jsonl")
                && err.contains("two different entries have the id fallback:cli#0000000000000000"),
            "{err}"
        );
        assert_eq!(
            stored_from_text(text, AppKind::Cli, &Entry::id)
                .unwrap()
                .len(),
            2
        );
        let entries = stored_from_text(text, AppKind::Cli, &Entry::id).unwrap();
        let err = format!("{:#}", compose(&entries, AppKind::Cli, &same).unwrap_err());
        assert!(
            err.contains("ids that two entries share") && err.contains("nothing was written"),
            "{err}"
        );
        assert!(
            compose(&entries, AppKind::Cli, &Entry::id)
                .unwrap()
                .contains("\"a\"")
        );
    }

    #[test]
    fn the_inputs_file_is_created_never_replaced_and_its_folder_is_never_made() {
        let dir = scratch("new-target");
        let fresh = dir.join("inputs.jsonl");
        create_new_file(&fresh, "a\n").unwrap();
        assert_eq!(std::fs::read_to_string(&fresh).unwrap(), "a\n");
        let again = format!("{:#}", create_new_file(&fresh, "b\n").unwrap_err());
        assert!(
            again.contains("already exists: remove it or name another file"),
            "{again}"
        );
        assert_eq!(std::fs::read_to_string(&fresh).unwrap(), "a\n");
        let lost = dir.join("absent").join("inputs.jsonl");
        let why = format!("{:#}", create_new_file(&lost, "c\n").unwrap_err());
        assert!(why.contains("does not exist"), "{why}");
        assert!(!dir.join("absent").exists());
        let folder = format!("{:#}", create_new_file(&dir, "d\n").unwrap_err());
        assert!(folder.contains("already exists"), "{folder}");
    }

    #[test]
    fn a_skipped_or_truncated_entry_is_not_written_to_the_inputs_and_says_why() {
        let skipped = Entry {
            identity: entry::Identity::Skipped {
                bytes: 70000,
                fnv: "af63dc4c8601ec8c".into(),
            },
            status: None,
        };
        let j = Judged {
            id: skipped.id(),
            class: Class::Outside {
                why: "test".to_string(),
            },
            entry: skipped,
        };
        let (text, out) = inputs_for(&[&j]);
        assert!(text.is_empty(), "{text}");
        assert_eq!((out.written, out.not_written.len()), (0, 1));
        assert!(
            out.not_written[0].why.contains("size"),
            "{:?}",
            out.not_written
        );
    }

    #[test]
    fn a_stored_file_next_to_no_front_door_state_is_an_error_not_an_empty_list() {
        let root = scratch("stored-nostate");
        std::fs::create_dir_all(root.join("rust")).unwrap();
        std::fs::write(
            root.join(STORED_FILE),
            "{\"v\":1,\"kind\":\"cli\",\"args\":[\"x\"],\"status\":3}\n",
        )
        .unwrap();
        let err = format!("{:#}", stored(&root).unwrap_err());
        assert!(
            err.contains("front-door") && err.contains(&crate::app::cli_path(&root)),
            "{err}"
        );
    }

    #[test]
    fn a_journal_that_is_not_a_regular_file_or_is_too_big_is_refused() {
        let dir = scratch("journals");
        let why = read_journal(&dir).unwrap_err();
        assert!(why.contains("not a regular file"), "{why}");
        let missing = read_journal(&dir.join("absent.jsonl")).unwrap_err();
        assert!(missing.contains("absent.jsonl"), "{missing}");
        let bin = dir.join("bin.jsonl");
        std::fs::write(&bin, [0xff, 0xfe]).unwrap();
        assert!(read_journal(&bin).unwrap_err().contains("not UTF-8"));
        let ok = dir.join("ok.jsonl");
        std::fs::write(&ok, "x\n").unwrap();
        assert_eq!(read_journal(&ok).unwrap(), ("x\n".to_string(), false));
    }
}
