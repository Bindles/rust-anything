//! The two acts of a person: waiving obligations (`waive`) and attesting families (`attest`).
//! Each writes the decision to `rust/DECISIONS.md` first, then the entry of
//! `rust/obligations-decisions.toml` that cites it: an entry without an ADR would be refused on
//! reading. A refusal writes nothing; what is written is written under the repository's file
//! guard, one command at a time (`rust/.rust-anything/obligations.lock`).

use std::collections::BTreeSet;
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Result, bail};
use toml_edit::{Array, ArrayOfTables, DocumentMut, Item, Table, value};

use super::super::evidence::{Opened, open};
use super::super::{Completeness, Family, stays_inside};
use super::decisions::{self, DECISIONS_FILE};
use super::fallbacks::Class;
use super::{World, adr};

const LOCK_FILE: &str = "rust/.rust-anything/obligations.lock";

/// The refusal of `listed`, made before `lock` creates its folder: in a folder with no source
/// that would create `rust/`. Once the folder is there, `waive` and `attest` read the repository
/// under the lock alone, where the source and the decisions are as they are after the wait.
fn refuse_before_lock(repo: &Path, verb: &str) -> Result<()> {
    let root = crate::walk::resolve_root(repo)?;
    if !root.join(LOCK_FILE).parent().is_some_and(Path::is_dir) {
        super::listed(repo, verb)?;
    }
    Ok(())
}

pub(super) fn lock(repo: &Path) -> Result<fs::File> {
    let root = crate::walk::resolve_root(repo)?;
    check_target(&root, LOCK_FILE)?;
    let path = root.join(LOCK_FILE);
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)
            .map_err(|e| anyhow::anyhow!("could not create {}: {e}", dir.display()))?;
    }
    let file = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&path)
        .map_err(|e| anyhow::anyhow!("could not open {LOCK_FILE}: {e}"))?;
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(file),
            Err(fs::TryLockError::WouldBlock) if crate::mcp::cancelled() => {
                bail!("the wait for {LOCK_FILE} was stopped: the call was cancelled")
            }
            Err(fs::TryLockError::WouldBlock) => std::thread::sleep(Duration::from_millis(50)),
            Err(fs::TryLockError::Error(e)) => bail!("could not lock {LOCK_FILE}: {e}"),
        }
    }
}

/// How many ids the context of an ADR cites before pointing to the decisions file.
const CITED: usize = 10;

/// What a `waive` wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waived {
    pub adr: String,
    /// The concrete ids waived, patterns expanded.
    pub items: Vec<String>,
    /// What was typed, when it was a pattern.
    pub pattern: Option<String>,
}

/// What an `attest` wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attested {
    pub adr: String,
    pub families: Vec<Family>,
}

/// Waives obligations. An argument equal to an id the repository knows (an obligation, a wildcard
/// that was read, an id already waived) is that id, never a pattern, even with a `*` in it (a
/// route `/files/*`). Only an unknown argument that contains `*` is a pattern, expanded now into
/// concrete ids (so an obligation added later blocks). Only what blocks is waived; any other
/// argument is refused and nothing is written.
pub fn waive(repo: &Path, items: &[String], reason: &str) -> Result<Waived> {
    if let Some(fault) = decisions::reason_fault(reason) {
        bail!("{fault}");
    }
    if items.is_empty() {
        bail!("nothing to waive: name at least one obligation");
    }
    refuse_before_lock(repo, "waive")?;
    let _turn = lock(repo)?;
    let world = World::from_listed(super::listed(repo, "waive")?)?;
    let decided = world.decisions.waived();
    let blocking: BTreeSet<&str> = world
        .waivable()
        .into_iter()
        .filter(|id| !decided.contains_key(id))
        .collect();
    let mut chosen: BTreeSet<String> = BTreeSet::new();
    let mut patterns: Vec<&str> = Vec::new();
    let mut refusals: Vec<String> = Vec::new();
    for arg in items {
        let arg = world.ledger.canonical_id(arg);
        if blocking.contains(arg) {
            // An id that blocks is itself, even with a `*` in it (a route `/files/*`): never a
            // pattern.
            chosen.insert(arg.to_string());
        } else if !is_known(&world, arg) && arg.contains('*') {
            let aliases = world
                .ledger
                .class_aliases
                .iter()
                .filter(|(alias, _)| glob(arg, alias))
                .map(|(_, canonical)| canonical.as_str())
                .filter(|id| blocking.contains(*id));
            let hits: Vec<&str> = blocking
                .iter()
                .copied()
                .filter(|id| glob(arg, id))
                .chain(aliases)
                .collect();
            if hits.is_empty() {
                refusals.push(format!(
                    "nothing to waive: the pattern `{arg}` matches no obligation that blocks"
                ));
            } else {
                patterns.push(arg);
                chosen.extend(hits.into_iter().map(str::to_string));
            }
        } else {
            refusals.push(refusal(&world, arg));
        }
    }
    if !refusals.is_empty() {
        bail!("{}", refusals.join("\n"));
    }
    let ids: Vec<String> = chosen.into_iter().collect();
    let pattern = (!patterns.is_empty()).then(|| patterns.join(", "));

    let existing = adr::read(&world.root)?;
    let id = adr::next_id(existing.as_deref());
    let date = adr::today();
    let cited = ids
        .iter()
        .take(CITED)
        .map(|i| format!("`{i}`"))
        .collect::<Vec<_>>()
        .join(", ");
    let more = if ids.len() > CITED {
        format!(
            " and {} more, listed in {DECISIONS_FILE}",
            ids.len() - CITED
        )
    } else {
        String::new()
    };
    let record = adr::Record {
        title: &format!("Waive {}", count(ids.len(), "obligation")),
        context: &if ids.iter().all(|i| i.starts_with("fallback:")) {
            format!(
                "the front door handed {} back to the original, and no recorded case or registry entry explains {}: {cited}{more}",
                count(ids.len(), "fallback"),
                if ids.len() == 1 { "it" } else { "them" }
            )
        } else {
            format!(
                "no recorded case exercises {}: {cited}{more}",
                count(ids.len(), "obligation")
            )
        },
        decision: &format!("waived, because {}", reason.trim()),
        consequences: if ids.len() == 1 {
            "`app lift` no longer stops on it, and nothing proves the lifted program reproduces it; delete the entry from the decisions file to make it block again"
        } else {
            "`app lift` no longer stops on them, and nothing proves the lifted program reproduces them; delete the entry from the decisions file to make them block again"
        },
    };
    let section = adr::with_section(existing.as_deref(), &id, &date, &record);
    adr::verify(existing.as_deref(), &section, &id, &[ids[0].as_str()])?;

    let mut doc = open_doc(&world.root)?;
    let mut table = Table::new();
    table["adr"] = value(id.as_str());
    table["date"] = value(date.as_str());
    table["reason"] = value(reason.trim());
    if let Some(p) = &pattern {
        table["pattern"] = value(p.as_str());
    }
    table["items"] = value(strings(&ids));
    push(&mut doc, "waive", table);

    commit(&world.root, &id, &section, &doc)?;
    Ok(Waived {
        adr: id,
        items: ids,
        pattern,
    })
}

/// Attests families: the person signs for what the registry cannot see. The attestation keeps
/// the family's fingerprint; it goes stale when the registry changes. A complete family, a
/// family already attested identically and an empty reason are refused without writing anything.
pub fn attest(repo: &Path, families: &[Family], reason: &str) -> Result<Attested> {
    if let Some(fault) = decisions::reason_fault(reason) {
        bail!("{fault}");
    }
    if families.is_empty() {
        bail!("nothing to attest: name at least one family");
    }
    refuse_before_lock(repo, "attest")?;
    let _turn = lock(repo)?;
    let world = World::from_listed(super::listed(repo, "attest")?)?;
    let mut seen: BTreeSet<Family> = BTreeSet::new();
    let mut snapshots = Vec::new();
    let mut refusals: Vec<String> = Vec::new();
    for &family in families {
        if !seen.insert(family) {
            continue;
        }
        let Some(snap) = world.snapshot(family) else {
            refusals.push(format!(
                "nothing to attest: the ledger has no {} family",
                family.label()
            ));
            continue;
        };
        if snap.state == Completeness::Complete {
            refusals.push(format!("nothing to attest: {} is complete", family.label()));
        } else if let Some(a) = world
            .decisions
            .attestation(family)
            .filter(|a| a.fingerprint == snap.fingerprint)
        {
            refusals.push(format!(
                "nothing to attest: {} is already attested ({}) and the ledger has not changed since",
                family.label(),
                a.adr
            ));
        } else {
            snapshots.push(snap);
        }
    }
    if !refusals.is_empty() {
        bail!("{}", refusals.join("\n"));
    }

    let existing = adr::read(&world.root)?;
    let id = adr::next_id(existing.as_deref());
    let date = adr::today();
    let names: Vec<&str> = snapshots.iter().map(|s| s.family.label()).collect();
    let context = snapshots
        .iter()
        .map(|s| {
            format!(
                "`{}`: {}, {} listed, {} not listed",
                s.family.label(),
                s.state.label(),
                s.obligations,
                s.unlisted
            )
        })
        .collect::<Vec<_>>()
        .join("; ");
    let record = adr::Record {
        title: &format!(
            "Attest {}: {}",
            count(names.len(), "family"),
            names.join(", ")
        ),
        context: &format!(
            "the ledger cannot prove {} complete ({context})",
            if names.len() == 1 {
                "this family"
            } else {
                "these families"
            }
        ),
        decision: &format!("attested by a person, because {}", reason.trim()),
        consequences: if names.len() == 1 {
            "`app lift` accepts the family as it is listed today; the attestation stops holding as soon as the ledger of the family changes, and a new one is then needed"
        } else {
            "`app lift` accepts the families as they are listed today; the attestation stops holding as soon as the ledger of any of them changes, and a new one is then needed"
        },
    };
    let section = adr::with_section(existing.as_deref(), &id, &date, &record);
    adr::verify(existing.as_deref(), &section, &id, &names)?;

    let mut doc = open_doc(&world.root)?;
    for s in &snapshots {
        let mut table = Table::new();
        table["adr"] = value(id.as_str());
        table["date"] = value(date.as_str());
        table["family"] = value(s.family.label());
        table["reason"] = value(reason.trim());
        table["state"] = value(s.state.label());
        table["obligations"] = value(i64::try_from(s.obligations).unwrap_or(i64::MAX));
        table["unlisted"] = value(i64::try_from(s.unlisted).unwrap_or(i64::MAX));
        table["fingerprint"] = value(s.fingerprint.as_str());
        push(&mut doc, "attest", table);
    }

    commit(&world.root, &id, &section, &doc)?;
    Ok(Attested {
        adr: id,
        families: snapshots.iter().map(|s| s.family).collect(),
    })
}

/// Is `arg` the exact id of something the repository knows: an obligation of the registry, a
/// wildcard that was read, or an id already waived? Then it is never a pattern, whether it
/// blocks or not: a `*` in an id (a route `/files/*`) is part of it.
fn is_known(world: &World, arg: &str) -> bool {
    world.decisions.waived().contains_key(arg)
        || world.wildcards.iter().any(|w| w.id == arg)
        || world.ledger.obligations.iter().any(|o| o.id == arg)
        || world.evidence.uncovered().any(|e| e.id == arg)
        || world.fallbacks.iter().any(|j| j.id == arg)
}

/// Why `arg` cannot be waived, in the sense the person understands it.
fn refusal(world: &World, arg: &str) -> String {
    if world.decisions.waived().contains_key(arg) {
        return format!("nothing to waive: `{arg}` is already waived");
    }
    if let Some(w) = world.wildcards.iter().find(|w| w.id == arg) {
        return match &w.unread {
            Some(why) => format!(
                "nothing to waive: `{arg}` could not be opened ({why}); fix the file instead"
            ),
            None => format!("nothing to waive: `{arg}` is not blocking"),
        };
    }
    if let Some(j) = world.fallbacks.iter().find(|j| j.id == arg) {
        return match &j.class {
            Class::Recorded => {
                format!("nothing to waive: `{arg}` has a recorded case, so it does not block")
            }
            Class::Explained { by, .. } => format!(
                "nothing to waive: `{arg}` is explained by the registry ({by}), so it does not block"
            ),
            Class::Refused => format!("nothing to waive: `{arg}` was refused by the original"),
            Class::Outside { .. } => format!("nothing to waive: `{arg}` is not blocking"),
        };
    }
    if world.ledger.obligations.iter().any(|o| o.id == arg) {
        format!("nothing to waive: `{arg}` has a recorded case")
    } else {
        format!("nothing to waive: `{arg}` is not in the ledger")
    }
}

/// A pattern with `*` (any run of characters) against a whole id.
fn glob(pattern: &str, text: &str) -> bool {
    let parts: Vec<&str> = pattern.split('*').collect();
    let (first, rest) = parts.split_first().expect("split gives one part at least");
    let Some(mut tail) = text.strip_prefix(first) else {
        return false;
    };
    let Some((last, middle)) = rest.split_last() else {
        // No `*`: equality.
        return tail.is_empty();
    };
    for part in middle {
        match tail.find(part) {
            Some(at) => tail = &tail[at + part.len()..],
            None => return false,
        }
    }
    tail.ends_with(last)
}

fn count(n: usize, noun: &str) -> String {
    match (n, noun) {
        (1, _) => format!("1 {noun}"),
        (_, "family") => format!("{n} families"),
        _ => format!("{n} {noun}s"),
    }
}

fn strings(items: &[String]) -> Array {
    items.iter().map(String::as_str).collect()
}

/// The decisions file as a document to complete: missing gives an empty document. It has
/// already been read and validated by `World::load`.
fn open_doc(root: &Path) -> Result<DocumentMut> {
    match open(root, DECISIONS_FILE) {
        Opened::Absent => Ok(DocumentMut::new()),
        Opened::Refused(why) => bail!("{DECISIONS_FILE} is not opened: {why}"),
        Opened::Text(text) => text
            .parse::<DocumentMut>()
            .map_err(|e| anyhow::anyhow!("invalid {DECISIONS_FILE}: {e}")),
    }
}

/// Adds a table to the array of tables `key`, creating it if needed.
fn push(doc: &mut DocumentMut, key: &str, table: Table) {
    let entry = doc
        .entry(key)
        .or_insert(Item::ArrayOfTables(ArrayOfTables::new()));
    if let Some(array) = entry.as_array_of_tables_mut() {
        array.push(table);
    }
}

/// Writes the journal then the decisions, after checking that both targets can be written.
fn commit(root: &Path, id: &str, adr_text: &str, doc: &DocumentMut) -> Result<()> {
    commit_with(root, id, adr_text, doc, default_names)
}

/// The temporary file names to try when writing `name`.
type TempNames = fn(&str) -> Vec<String>;

pub(super) fn default_names(name: &str) -> Vec<String> {
    temp_names(name).collect()
}

/// `commit` with the given temporary names (a test imposes some to make a write fail).
fn commit_with(
    root: &Path,
    id: &str,
    adr_text: &str,
    doc: &DocumentMut,
    names: TempNames,
) -> Result<()> {
    let toml = doc.to_string();
    check_target(root, adr::ADR_FILE)?;
    check_target(root, DECISIONS_FILE)?;
    write(root, adr::ADR_FILE, adr_text, names)?;
    write(root, DECISIONS_FILE, &toml, names).map_err(|e| {
        anyhow::anyhow!(
            "{e}\n{id} was written to {} without its decision: remove that section, or run the command again (it takes the next number)",
            adr::ADR_FILE
        )
    })?;
    Ok(())
}

/// The target is a plain file of the repository, or does not exist yet under a folder of the
/// repository: a link that leaves (the file, or its `rust` folder) is not written. A broken link
/// does not pass either: nothing says where the write would go.
pub(super) fn check_target(root: &Path, rel: &str) -> Result<()> {
    let dir = root.join("rust");
    if fs::symlink_metadata(&dir).is_ok() && (!dir.is_dir() || !stays_inside(root, "rust")) {
        bail!("rust is a link that leaves the repository or not a folder: nothing is written");
    }
    let file = root.join(rel);
    if fs::symlink_metadata(&file).is_ok() && (!file.is_file() || !stays_inside(root, rel)) {
        bail!(
            "{rel} is a link that leaves the repository or not a regular file: nothing is written"
        );
    }
    Ok(())
}

/// How many temporary file names are tried before giving up.
const TEMP_TRIES: usize = 16;

/// Temporary file names that nobody can guess in advance: the process, the time in nanoseconds
/// and a counter.
fn temp_names(name: &str) -> impl Iterator<Item = String> + '_ {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    (0..TEMP_TRIES).map(move |_| {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        format!(".{name}.{}.{nanos:x}.{n}.tmp", std::process::id())
    })
}

/// Creates the first of these files that does not exist yet. `create_new` does not follow a link
/// and fails if anything already has the name (a link, even a broken one, a folder): a link
/// planted in advance is never written through. A failure other than "already exists" stops
/// there.
fn create_temp(
    dir: &Path,
    candidates: impl IntoIterator<Item = String>,
) -> std::io::Result<(PathBuf, fs::File)> {
    for candidate in candidates {
        let path = dir.join(candidate);
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(file) => return Ok((path, file)),
            Err(e) if super::already_taken(&path, &e) => {}
            Err(e) => return Err(e),
        }
    }
    Err(std::io::Error::new(
        ErrorKind::AlreadyExists,
        "every temporary name was taken",
    ))
}

/// Writes `text` to `rel` entirely or not at all: a fresh temporary file in the same folder,
/// then `rename` over the target. A link in place is replaced by a plain file, never followed:
/// the write does not go where the link points, and a reader never sees a half-written file.
/// The temporary is removed if the write or the `rename` fails.
pub(super) fn write(root: &Path, rel: &str, text: &str, names: TempNames) -> Result<()> {
    let target = root.join(rel);
    let dir = target
        .parent()
        .ok_or_else(|| anyhow::anyhow!("{rel} has no folder"))?;
    fs::create_dir_all(dir)
        .map_err(|e| anyhow::anyhow!("could not create {}: {e}", dir.display()))?;
    let name = target
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let (temp, mut file) = create_temp(dir, names(&name))
        .map_err(|e| anyhow::anyhow!("could not write {rel}: {e}"))?;
    let written = file
        .write_all(text.as_bytes())
        .and_then(|()| file.sync_all());
    drop(file);
    if let Err(e) = written {
        let _ = fs::remove_file(&temp);
        bail!("could not write {rel}: {e}");
    }
    // The permissions of a plain file already there pass to the new one; a link gives none.
    if let Ok(meta) = fs::symlink_metadata(&target)
        && meta.is_file()
    {
        let _ = fs::set_permissions(&temp, meta.permissions());
    }
    fs::rename(&temp, &target).map_err(|e| {
        let _ = fs::remove_file(&temp);
        anyhow::anyhow!("could not write {rel}: {e}")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_star_matches_any_run_of_characters_and_nothing_else_does() {
        assert!(glob("export:*", "export:a.ts#f"));
        assert!(glob("*", "anything"));
        assert!(glob("export:a.ts#f", "export:a.ts#f"));
        assert!(!glob("export:a.ts#f", "export:a.ts#fg"));
        assert!(glob("*#f", "export:a.ts#f"));
        assert!(!glob("*#f", "export:a.ts#fg"));
        assert!(glob("flag:*/--x*", "flag:a.ts#run/--xy"));
        assert!(!glob("flag:*/--x*", "flag:a.ts#run/--y"));
        assert!(glob("a*b*c", "aXbYc"));
        assert!(!glob("a*b*c", "aXcYb"));
        // The pieces do not overlap: `ab*ba` needs four characters.
        assert!(!glob("ab*ba", "aba"));
        assert!(glob("ab*ba", "abba"));
    }

    /// For `.toml` a single name, already taken by a folder; the ADR keeps its usual names.
    fn blocked_names(name: &str) -> Vec<String> {
        if name.ends_with(".toml") {
            vec![".blocked.tmp".to_string()]
        } else {
            default_names(name)
        }
    }

    fn scratch(tag: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("rust-anything-act-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        root
    }

    #[test]
    fn a_failed_write_of_the_decisions_says_which_adr_was_left_without_its_decision() {
        let root = scratch("half");
        // A folder at the only name allowed for the decisions temporary: the ADR is written, not
        // the `.toml`.
        fs::create_dir_all(root.join("rust/.blocked.tmp")).unwrap();

        let err = commit_with(
            &root,
            "ADR-005",
            "# Decisions\n",
            &DocumentMut::new(),
            blocked_names,
        )
        .expect_err("the decisions cannot be written");
        let message = format!("{err:#}");
        assert!(
            message.contains("ADR-005 was written to rust/DECISIONS.md without its decision"),
            "{message}"
        );
        assert_eq!(
            fs::read_to_string(root.join(adr::ADR_FILE)).unwrap(),
            "# Decisions\n"
        );
        assert!(!root.join(DECISIONS_FILE).exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_temporary_names_differ_and_cannot_be_told_from_the_process_alone() {
        let names: Vec<String> = temp_names("a.toml").collect();
        assert_eq!(names.len(), TEMP_TRIES);
        let distinct: BTreeSet<&String> = names.iter().collect();
        assert_eq!(distinct.len(), names.len(), "{names:?}");
        let by_pid = format!(".a.toml.{}.tmp", std::process::id());
        assert!(!names.contains(&by_pid), "{names:?}");
    }

    #[test]
    fn a_temporary_that_already_exists_is_skipped_and_never_written_through() {
        let root = scratch("taken");
        let dir = root.join("rust");
        fs::create_dir_all(&dir).unwrap();
        // A plain file and a folder at the drawn name: the next one is used, nothing is written
        // there.
        fs::write(dir.join(".a.tmp"), "mine").unwrap();
        fs::create_dir_all(dir.join(".b.tmp")).unwrap();
        let names = [".a.tmp", ".b.tmp", ".c.tmp"].map(String::from);
        let (path, mut file) = create_temp(&dir, names).unwrap();
        file.write_all(b"new").unwrap();
        assert_eq!(path, dir.join(".c.tmp"));
        assert_eq!(fs::read_to_string(dir.join(".a.tmp")).unwrap(), "mine");
        // All taken: an error, not an overwrite.
        let all = [".a.tmp", ".b.tmp"].map(String::from);
        let err = create_temp(&dir, all).expect_err("every name is taken");
        assert_eq!(err.kind(), ErrorKind::AlreadyExists);
        assert_eq!(fs::read_to_string(dir.join(".a.tmp")).unwrap(), "mine");
        let _ = fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn a_link_planted_at_the_drawn_name_is_not_written_through() {
        let root = scratch("link");
        let outside = scratch("link-outside");
        let dir = root.join("rust");
        fs::create_dir_all(&dir).unwrap();
        let victim = outside.join("victim.txt");
        fs::write(&victim, "keep").unwrap();
        // A link to a file outside, a broken link: neither receives the text.
        std::os::unix::fs::symlink(&victim, dir.join(".a.tmp")).unwrap();
        std::os::unix::fs::symlink(outside.join("missing.txt"), dir.join(".b.tmp")).unwrap();
        let names = [".a.tmp", ".b.tmp", ".c.tmp"].map(String::from);
        let (path, mut file) = create_temp(&dir, names).unwrap();
        file.write_all(b"new").unwrap();
        drop(file);
        assert_eq!(path, dir.join(".c.tmp"));
        assert_eq!(fs::read_to_string(&victim).unwrap(), "keep");
        assert!(!outside.join("missing.txt").exists());
        assert!(
            fs::symlink_metadata(dir.join(".a.tmp"))
                .unwrap()
                .file_type()
                .is_symlink()
        );

        // And the whole `write`, with a single name allowed: it fails rather than follow the link.
        fn only_a(_: &str) -> Vec<String> {
            vec![".a.tmp".to_string()]
        }
        let err = write(&root, "rust/t.toml", "x = 1\n", only_a).expect_err("the name is taken");
        assert!(format!("{err:#}").contains("could not write"), "{err:#}");
        assert_eq!(fs::read_to_string(&victim).unwrap(), "keep");
        assert!(!root.join("rust/t.toml").exists());
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&outside);
    }

    #[test]
    fn a_rename_that_fails_removes_the_temporary() {
        let root = scratch("rename");
        // The target is a non-empty folder: the `rename` fails, the temporary does not stay.
        let target = root.join("rust/t.toml");
        fs::create_dir_all(target.join("inside")).unwrap();
        let err = write(&root, "rust/t.toml", "x = 1\n", default_names)
            .expect_err("a folder cannot be replaced by a file");
        assert!(format!("{err:#}").contains("could not write"), "{err:#}");
        let left: Vec<String> = fs::read_dir(root.join("rust"))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(left, ["t.toml"], "{left:?}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn counts_have_the_right_plural() {
        assert_eq!(count(1, "obligation"), "1 obligation");
        assert_eq!(count(3, "obligation"), "3 obligations");
        assert_eq!(count(1, "family"), "1 family");
        assert_eq!(count(2, "family"), "2 families");
    }
}
