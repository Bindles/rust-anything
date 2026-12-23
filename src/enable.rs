//! `enable` and `disable`: switch a ported unit in and out of the app with one command.
//!
//! `enable` puts one marked block in each original source file of the unit (TS/JS, Python or PowerShell).
//! The block loads the built Rust module and rebinds the ported functions, so every caller gets
//! Rust without an import changing. `disable` removes exactly the lines `enable` added. At run
//! time `RUST_ANYTHING_MODE=old` or the unit's `RUST_ANYTHING_UNIT_<NAME>=original` keeps the
//! original, and a module that fails to load, or lacks one of the unit's functions, leaves all of
//! them in the original (`RUST_ANYTHING_MODE=new` makes that an error instead). A block that was
//! edited or lost a marker line is never removed or replaced: both commands stop and say where.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use serde::Serialize;

use crate::bridge::{Kind, Manifest};
use crate::lang::Lang;
use crate::walk::Canonical;

mod block;

use block::State;
pub(crate) use block::blank as without_blocks;

const START: &str = ">>> rust-anything:";
const END: &str = "<<< rust-anything:";
const EOF_NOTE: &str = " (newline added)";

#[derive(Debug, Serialize)]
pub struct Switched {
    /// Version of this JSON ([`crate::state::schema`]).
    pub schema: String,
    /// When the switch happened, UTC.
    pub at: String,
    pub crate_name: String,
    pub on: bool,
    /// Source files that changed.
    pub files: Vec<PathBuf>,
    /// Functions that run in Rust while the unit is on.
    pub functions: Vec<String>,
    /// Exports left to the original, with why.
    pub skipped: Vec<String>,
    /// The variable that sends this unit back to the original for one run.
    pub switch: String,
    /// What the switch leaned on besides a clean diff: a loosened comparison, cases accepted as
    /// known differences, a recording without a fingerprint, and with `--force` every check it
    /// went past. On disable, warns about missing sources that may have moved.
    /// Also in the audit log.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

/// The checks of `gate` that read no build, before `enable` edits a source file: the recording is
/// still the one `record` wrote from this original, every export has recorded cases, and the port
/// does not start the original or read the recording (`whole`: all exports go on, so each needs a
/// recorded case; false for `--partial` and `--only`). They fail the switch-on; `--force` goes
/// past them, and the notes it returns say so, so the verdict and the audit log do too.
pub fn guard(
    crate_dir: &Path,
    manifest: &Manifest,
    force: bool,
    whole: bool,
) -> Result<Vec<String>> {
    guard_as(crate_dir, manifest, force, whole, "--force")
}

/// `guard`, naming the way past a failing check as the caller spells it: `--force` on the command
/// line, `force` for the MCP tool.
pub fn guard_as(
    crate_dir: &Path,
    manifest: &Manifest,
    force: bool,
    whole: bool,
    force_name: &str,
) -> Result<Vec<String>> {
    let pre = crate::gate::enable_preflight(crate_dir, manifest, whole);
    let mut notes = Vec::new();
    if !pre.problems.is_empty() {
        if !force {
            bail!(
                "not switching {} on: `gate` fails these checks, and a unit that does not pass \
                 them says nothing about the original:\n{}\nFix them and run `rust-anything gate {}`; \
                 `{force_name}` switches it on anyway and records that it did, \
                 which only the user decides",
                manifest.crate_name,
                pre.problems.join("\n"),
                crate::app::cli_path(crate_dir)
            );
        }
        let shown = crate::app::cli_path(crate_dir);
        let logged = crate::shadow::relative(&manifest.root, crate_dir);
        notes.extend(pre.problems.iter().map(|p| {
            format!(
                "FORCED past a failing check: {}",
                p.lines().next().unwrap_or(p).replace(&shown, &logged)
            )
        }));
    }
    notes.extend(pre.notes);
    let comparison = crate::recording::Loosening::read(crate_dir);
    if !comparison.is_exact() {
        notes.push(comparison.line());
    }
    notes.extend(comparison.messages_line());
    Ok(notes)
}

/// After the diff: cases accepted through `known-diffs.jsonl` that nobody named at a gate, or
/// more than a tenth of the recording, stop the switch-on (`--force` notes them instead).
pub fn guard_cases(
    crate_dir: &Path,
    accepted: usize,
    total: usize,
    force: bool,
    notes: &mut Vec<String>,
) -> Result<()> {
    if let Some(problem) = crate::gate::known_diffs_problem(crate_dir, accepted, total) {
        if !force {
            bail!("not switching on: {problem}");
        }
        notes.push(format!(
            "FORCED past a failing check: {}",
            problem.lines().next().unwrap_or(&problem)
        ));
    } else if accepted > 0 {
        notes.push(format!(
            "{accepted} of {total} cases accepted as {} ({})",
            if accepted == 1 {
                "a known difference"
            } else {
                "known differences"
            },
            crate::recording::KNOWN_DIFFS
        ));
    }
    Ok(())
}

/// Compare bytes, not decoded strings. An editor can change just the encoding
/// between reading the source and committing or rolling back the switch.
type Edit = (PathBuf, Vec<u8>, Vec<u8>);

fn source_text(bytes: &[u8], lang: Lang) -> Result<std::borrow::Cow<'_, str>> {
    if lang == Lang::Powershell {
        crate::lang::powershell::decode_source(bytes)
    } else {
        Ok(std::str::from_utf8(bytes)?.into())
    }
}

fn edit(path: &Path, read: Vec<u8>, replacement: String, lang: Lang) -> Edit {
    let next = if lang == Lang::Powershell {
        crate::lang::powershell::encode_source(&read, &replacement)
    } else {
        replacement.into_bytes()
    };
    (path.to_path_buf(), read, next)
}

/// Whether `enable` left its block, whole or damaged, in any of the unit's files.
pub fn is_enabled(crate_dir: &Path) -> Result<bool> {
    let manifest = Manifest::load(crate_dir)?;
    Ok(files(&manifest).iter().any(|f| {
        std::fs::read(manifest.root.join(f)).is_ok_and(|bytes| {
            source_text(&bytes, manifest.language).is_ok_and(|text| {
                block::read(&text, &manifest.crate_name, manifest.language) != State::Off
            })
        })
    }))
}

pub(crate) fn is_damaged(crate_dir: &Path, manifest: &Manifest) -> bool {
    files(manifest).iter().any(|f| {
        std::fs::read(manifest.root.join(f)).is_ok_and(|bytes| {
            source_text(&bytes, manifest.language)
                .is_ok_and(|text| matches!(block_state(manifest, f, &text), State::Broken(_)))
        })
    }) && is_enabled(crate_dir).unwrap_or(false)
}

/// Sets the unit's kill switch on a command that runs the original, so a recording, diff or
/// bench of an enabled unit measures the original, not the port.
pub fn original_only(cmd: &mut Command, manifest: &Manifest) {
    cmd.env(
        crate::front_door::kill_switch(&manifest.crate_name),
        "original",
    );
}

pub fn enable(crate_dir: &Path) -> Result<Switched> {
    enable_only(crate_dir, None, &[])
}

/// Switches on either all exports (`only = None`) or a specific subset (`only = Some(names)`).
/// `extra_skipped` holds human-readable skip reasons already decided by the caller (e.g.
/// per-function diff counts under `--partial`).
pub fn enable_only(
    crate_dir: &Path,
    only: Option<&[String]>,
    extra_skipped: &[String],
) -> Result<Switched> {
    let manifest = Manifest::load(crate_dir)?;
    let crate_dir = crate_dir
        .canonical()
        .with_context(|| format!("resolving {}", crate_dir.display()))?;
    supported_in(&crate_dir, &manifest)?;
    let selected: Option<Vec<&str>> = match only {
        Some(names) => {
            let mut unknown = Vec::new();
            let mut chosen = Vec::new();
            for name in names {
                if manifest.exports.iter().any(|e| e.name == *name) {
                    if !chosen.contains(&name.as_str()) {
                        chosen.push(name.as_str());
                    }
                } else {
                    unknown.push(name.as_str());
                }
            }
            if !unknown.is_empty() {
                let available: Vec<&str> =
                    manifest.exports.iter().map(|f| f.name.as_str()).collect();
                let noun = if unknown.len() == 1 {
                    "export"
                } else {
                    "exports"
                };
                bail!(
                    "unknown {noun} in {}: {} (exports: {})",
                    manifest.crate_name,
                    unknown.join(", "),
                    available.join(", ")
                );
            }
            if manifest.language == Lang::Powershell && chosen.len() < manifest.exports.len() {
                bail!(
                    "partial enable (--only / --partial) is not supported for PowerShell units: \
                     dot-sourcing the wrapper rebinds every function in the file"
                );
            }
            Some(chosen)
        }
        None => None,
    };
    let switch = crate::front_door::kill_switch(&manifest.crate_name);
    let mut by_file: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for f in &manifest.exports {
        by_file.entry(&f.file).or_default().push(&f.name);
    }
    let mut skipped: Vec<String> = manifest
        .js_only
        .iter()
        .map(|j| format!("{}: kept in the original", j.name))
        .collect();
    skipped.extend(extra_skipped.iter().cloned());
    if let Some(chosen) = &selected {
        for f in &manifest.exports {
            if !chosen.contains(&f.name.as_str())
                && !extra_skipped
                    .iter()
                    .any(|s| s.starts_with(&format!("{}:", f.name)))
            {
                skipped.push(format!(
                    "{}: not selected (--only), kept in the original",
                    f.name
                ));
            }
        }
    }
    let mut out = Switched {
        schema: crate::state::schema("enable"),
        at: crate::state::now(),
        crate_name: manifest.crate_name.clone(),
        on: true,
        files: Vec::new(),
        functions: Vec::new(),
        skipped,
        switch: switch.clone(),
        notes: Vec::new(),
    };
    let mut edits = Vec::new();
    let mut switching = Vec::new();
    let mut damaged = Vec::new();
    for (file, names) in by_file {
        let path = manifest.root.join(file);
        let bytes = std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
        let text = source_text(&bytes, manifest.language)
            .with_context(|| format!("reading {}", path.display()))?
            .into_owned();
        if let State::Broken(why) = block_state(&manifest, file, &text) {
            damaged.push((path, why));
            continue;
        }
        let base = remove(&text, &manifest.crate_name).unwrap_or_else(|| text.clone());
        let all = names;
        let wanted: Vec<&str> = match &selected {
            Some(chosen) => all.iter().copied().filter(|n| chosen.contains(n)).collect(),
            None => all.clone(),
        };
        let bindings = bindings(&manifest, file, &base, &all);
        let locals = if manifest.language == Lang::Ts {
            crate::ts::exports::export_locals(file, &base)
        } else {
            Vec::new()
        };
        let mut swap: Vec<&str> = Vec::new();
        let mut same = Vec::new();
        for n in &wanted {
            let n = *n;
            let found = bindings.get(n);
            let local = found.and_then(|b| b.as_deref().ok()).unwrap_or(n);
            let mut twins = locals
                .iter()
                .filter(|(name, from)| from == local && name != n)
                .map(|(name, _)| name.as_str());
            if let Some(twin) = twins.clone().find(|twin| !wanted.contains(twin)) {
                out.skipped.push(format!(
                    "{n}: `{twin}`, which stays in the original, is the same function in {file}, so both would change{}",
                    if all.contains(&twin) { "; select both" } else { "" }
                ));
                continue;
            }
            if let Some(twin) = twins.find(|twin| swap.contains(twin)) {
                out.notes.push(format!(
                    "`{n}` and `{twin}` are the same function in {file}, so both names run the port of `{twin}`"
                ));
                same.push(n);
                continue;
            }
            match found {
                Some(Err(reason)) => out.skipped.push(format!("{n}: {reason}")),
                _ => {
                    if declared(&base, local, manifest.language) {
                        swap.push(n);
                    } else {
                        out.skipped.push(format!(
                            "{n}: not a plain function declaration in {file}, so callers keep the original"
                        ));
                    }
                }
            }
        }
        if swap.is_empty() {
            if base != text {
                edits.push(edit(&path, bytes, base, manifest.language));
                out.files.push(path);
            }
            continue;
        }
        out.functions
            .extend(swap.iter().chain(&same).map(|n| n.to_string()));
        switching.push((file, path, bytes, text, base, swap, bindings));
    }
    refuse_damaged(&manifest, &crate_dir, "enable", &damaged)?;
    for (file, path, bytes, text, base, swap, bindings) in switching {
        let dir = path
            .parent()
            .context("source file has no folder")?
            .canonical()?;
        let names = Names {
            unit: &out.functions,
            file: &swap,
        };
        let block = match manifest.language {
            Lang::Python => python_block(&manifest, &crate_dir, &dir, &names, &switch),
            Lang::Powershell => powershell_block(&manifest, &crate_dir, &dir, &switch),
            _ => js_block(
                &manifest,
                &crate_dir,
                &dir,
                &names,
                &switch,
                esm(file, &base),
                &bindings,
            ),
        };
        let edited = insert(&base, &block, manifest.language);
        if edited != text {
            edits.push(edit(&path, bytes, edited, manifest.language));
            out.files.push(path);
        }
    }
    if out.functions.is_empty() {
        bail!(
            "nothing to switch on in {}: {}",
            manifest.crate_name,
            out.skipped.join("; ")
        );
    }
    // The block falls back to the original on any load error, by design, so a module that does
    // not load would leave every caller on the original while this command said "On". Load it
    // the way the block will, before a file is edited.
    probe(&manifest, &crate_dir, &out.functions)?;
    commit(&crate_dir, "enable", out, &edits)
}

/// Writes the switch's files; when some of them could not be put back after a failure, the audit
/// log gets what did change.
fn commit(crate_dir: &Path, command: &str, mut out: Switched, edits: &[Edit]) -> Result<Switched> {
    match write_files(edits) {
        Ok(()) => Ok(out),
        Err((e, left)) => {
            if !left.is_empty() {
                out.files = left;
                out.notes.push(format!(
                    "`{command}` failed part way: only these files changed, and could not be put back"
                ));
                crate::audit::switched(crate_dir, command, &out, None, false, &out.notes);
            }
            Err(e)
        }
    }
}

/// Writes each `(path, bytes read, new bytes)`, all or none: a file that changed since it was read
/// (saved in an editor while the module was probed) is not overwritten, and a failed write puts
/// back the files already written. On failure, also returns the files that keep the new text.
fn write_files(edits: &[Edit]) -> Result<(), (anyhow::Error, Vec<PathBuf>)> {
    for (done, (path, read, text)) in edits.iter().enumerate() {
        let written = match std::fs::read(path) {
            Ok(now) if now == *read => crate::setup::write_bytes(path, text),
            Ok(_) => Err(anyhow::anyhow!(
                "{} changed while this ran, so it was not overwritten: run it again",
                path.display()
            )),
            Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
        };
        if let Err(e) = written {
            let left: Vec<PathBuf> = edits[..done]
                .iter()
                .filter(|(path, read, text)| {
                    !(std::fs::read(path).is_ok_and(|now| now == *text)
                        && crate::setup::write_bytes(path, read).is_ok())
                })
                .map(|(path, _, _)| path.clone())
                .collect();
            let e = if left.is_empty() {
                e.context("no file was changed")
            } else {
                e.context(format!(
                    "these files keep the change: {}",
                    left.iter()
                        .map(|p| p.display().to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                ))
            };
            return Err((e, left));
        }
    }
    Ok(())
}

/// Loads the built Rust module as the switched-on block does and checks it provides each of
/// `names`; PowerShell units are not probed (their wrapper is dot-sourced).
fn probe(manifest: &Manifest, crate_dir: &Path, names: &[String]) -> Result<()> {
    let (mut cmd, what) = match manifest.language {
        Lang::Ts => {
            let module = crate_dir.join("index.cjs");
            let mut cmd = Command::new("node");
            cmd.args(["-e", NODE_PROBE]).arg(&module).args(names);
            (cmd, format!("{}", module.display()))
        }
        Lang::Python => {
            let (package_dir, lib) = crate::harness_py::package(crate_dir, manifest);
            let python = crate::harness_py::python()?;
            let mut cmd = Command::new(python);
            cmd.args(["-c", PYTHON_PROBE])
                .arg(&package_dir)
                .arg(&lib)
                .args(names)
                .env("PYTHONDONTWRITEBYTECODE", "1");
            (cmd, format!("{lib} in {}", package_dir.display()))
        }
        _ => return Ok(()),
    };
    cmd.env_remove("RUST_ANYTHING_MODE");
    let out = crate::process::output(&mut cmd, crate::process::QUICK).with_context(|| {
        format!("loading the Rust module {what} to check it before switching on")
    })?;
    if !out.success() {
        bail!(
            "the Rust module does not load, so every caller would keep running the original while \
             this said it was on: {}. Build it first: `rust-anything build {}`",
            out.stderr_text().trim(),
            crate::app::cli_path(crate_dir)
        );
    }
    Ok(())
}

/// Run by `node -e`: `argv[1]` is the module, the rest the functions it must provide. The block
/// loads it through `process.getBuiltinModule`, which older Nodes lack; there the block's own
/// `catch` would hide the failure.
const NODE_PROBE: &str = "if (typeof process.getBuiltinModule !== 'function') { console.error('this Node has no process.getBuiltinModule (Node 20.16 or 22.3 and later), which the switched-on block loads the module with'); process.exit(3) } let m; try { m = require(process.argv[1]) } catch (e) { console.error('cannot load ' + process.argv[1] + ': ' + (e && e.message)); process.exit(4) } const missing = process.argv.slice(2).filter((n) => typeof m[n] !== 'function'); if (missing.length) { console.error('the module does not provide ' + missing.join(', ')); process.exit(5) }";

/// Run by `python -c`: `argv[1]` is the folder with the package, `argv[2]` its name, the rest the
/// functions it must provide.
const PYTHON_PROBE: &str = "import importlib, sys\nsys.path.insert(0, sys.argv[1])\ntry:\n    m = importlib.import_module(sys.argv[2])\nexcept Exception as e:\n    print('cannot import ' + sys.argv[2] + ': ' + str(e), file=sys.stderr)\n    sys.exit(4)\nmissing = [n for n in sys.argv[3:] if not callable(getattr(m, n, None))]\nif missing:\n    print('the module does not provide ' + ', '.join(missing), file=sys.stderr)\n    sys.exit(5)\n";

/// Picks which exports to switch on from per-function diff counts.
///
/// - When `only` is non-empty (`--only`), validates each requested export exists and that all of
///   its recorded cases match, returning `(selected, skipped_reasons)`.
/// - When `only` is empty (`--partial`), selects every export whose recorded cases all match and
///   lists the rest as `"<name>: <passed>/<total> match, kept in the original"`.
pub fn select_matching(
    manifest: &Manifest,
    outcome: &crate::harness::DiffOutcome,
    counts: &BTreeMap<String, (usize, usize)>,
    only: &[String],
) -> Result<(Vec<String>, Vec<String>)> {
    let status = |name: &str| -> (bool, String) {
        let is_batched = manifest.batches.iter().any(|b| b.function == name);
        if let Some(batch) = outcome
            .batches
            .iter()
            .find(|b| !b.ok() && (b.function == name || (b.function == "*" && is_batched)))
        {
            return (
                false,
                format!(
                    "{name}: {}, kept in the original",
                    crate::batch_check::diff_line(batch)
                ),
            );
        }
        if outcome.missing.iter().any(|m| m == name) {
            return (
                false,
                format!("{name}: missing from the Rust module, kept in the original"),
            );
        }
        match counts.get(name).copied() {
            Some((passed, total)) if total > 0 && passed == total => (true, String::new()),
            Some((passed, total)) if total > 0 => (
                false,
                format!("{name}: {passed}/{total} match, kept in the original"),
            ),
            _ => (
                false,
                format!("{name}: no recorded cases, kept in the original"),
            ),
        }
    };

    if !only.is_empty() {
        let mut unknown = Vec::new();
        let mut selected = Vec::new();
        let mut failures = Vec::new();
        for name in only {
            if !manifest.exports.iter().any(|e| e.name == *name) {
                unknown.push(name.as_str());
                continue;
            }
            if selected.contains(name) {
                continue;
            }
            let (ok, reason) = status(name);
            if ok {
                selected.push(name.clone());
            } else {
                failures.push(reason);
            }
        }
        if !unknown.is_empty() {
            let available: Vec<&str> = manifest.exports.iter().map(|f| f.name.as_str()).collect();
            let noun = if unknown.len() == 1 {
                "export"
            } else {
                "exports"
            };
            bail!(
                "unknown {noun} in {}: {} (exports: {})",
                manifest.crate_name,
                unknown.join(", "),
                available.join(", ")
            );
        }
        if !failures.is_empty() {
            let (noun, verb) = if failures.len() == 1 {
                ("function", "does")
            } else {
                ("functions", "do")
            };
            bail!(
                "requested {noun} {verb} not match all recorded cases ({}); pass --force to switch them on anyway",
                failures.join("; ")
            );
        }
        let skipped = manifest
            .exports
            .iter()
            .filter(|e| !selected.contains(&e.name))
            .map(|e| format!("{}: not selected (--only), kept in the original", e.name))
            .collect();
        return Ok((selected, skipped));
    }

    let mut selected = Vec::new();
    let mut skipped = Vec::new();
    for e in &manifest.exports {
        let (ok, reason) = status(&e.name);
        if ok {
            selected.push(e.name.clone());
        } else {
            skipped.push(reason);
        }
    }
    if selected.is_empty() {
        bail!(
            "no functions in {} have all recorded cases matching ({})",
            manifest.crate_name,
            skipped.join("; ")
        );
    }
    Ok((selected, skipped))
}

// A read can report NotFound for a dangling symlink anywhere along the path.
// Only skip a missing entry beneath a directory we can still resolve.
fn missing_export(root: &Path, path: &Path) -> bool {
    if !path.starts_with(root) {
        return false;
    }
    for entry in path.ancestors() {
        if entry == root {
            return root.is_dir();
        }
        match std::fs::symlink_metadata(entry) {
            Ok(_) => return entry != path && entry.is_dir(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => return false,
        }
    }
    false
}

pub fn disable(crate_dir: &Path) -> Result<Switched> {
    let manifest = Manifest::load(crate_dir)?;
    if !manifest.root.is_dir() {
        bail!(
            "cannot disable {} because the source root {} is missing or inaccessible",
            manifest.crate_name,
            manifest.root.display()
        );
    }
    let crate_dir = crate_dir
        .canonical()
        .with_context(|| format!("resolving {}", crate_dir.display()))?;
    let mut out = Switched {
        schema: crate::state::schema("disable"),
        at: crate::state::now(),
        crate_name: manifest.crate_name.clone(),
        on: false,
        files: Vec::new(),
        functions: Vec::new(),
        skipped: Vec::new(),
        switch: crate::front_door::kill_switch(&manifest.crate_name),
        notes: Vec::new(),
    };
    let mut edits = Vec::new();
    let mut damaged = Vec::new();
    for file in files(&manifest) {
        let path = manifest.root.join(file);
        // A deleted export must not prevent restoring the remaining files.
        // All existing sources must still pass preflight before any write.
        let bytes = match std::fs::read(&path) {
            Err(e)
                if e.kind() == std::io::ErrorKind::NotFound
                    && missing_export(&manifest.root, &path) =>
            {
                out.notes.push(format!(
                    "{file} is missing. If it moved, its Rust switch may still be active. Check the new file for `{START} {}`.",
                    manifest.crate_name
                ));
                continue;
            }
            result => {
                result.with_context(|| format!("reading {} before disable", path.display()))?
            }
        };
        let text = source_text(&bytes, manifest.language)
            .with_context(|| format!("decoding {} before disable", path.display()))?;
        match block_state(&manifest, file, &text) {
            State::Off => {}
            State::Broken(why) => damaged.push((path, why)),
            State::On { names } => {
                let Some(restored) = remove(&text, &manifest.crate_name) else {
                    continue;
                };
                for name in switched_in(names, &manifest, file) {
                    if !out.functions.contains(&name) {
                        out.functions.push(name);
                    }
                }
                edits.push(edit(&path, bytes, restored, manifest.language));
                out.files.push(path);
            }
        }
    }
    refuse_damaged(&manifest, &crate_dir, "disable", &damaged)?;
    commit(&crate_dir, "disable", out, &edits)
}

fn block_state(manifest: &Manifest, file: &str, text: &str) -> State {
    let state = block::read(text, &manifest.crate_name, manifest.language);
    if manifest.language != Lang::Ts || !matches!(state, State::On { .. }) {
        return state;
    }
    let base = remove(text, &manifest.crate_name).unwrap_or_default();
    let mut seen = Vec::new();
    for found in block::assigned(text, &manifest.crate_name) {
        let bound = bindings(manifest, file, &base, &[&found.export]);
        let local = bound.get(&found.export).and_then(|b| b.as_deref().ok());
        if seen.contains(&found.export)
            || (found.to != found.export && local != Some(found.to.as_str()))
        {
            return State::Broken(format!(
                "the block was edited: {} gives a Rust function to a name `enable` did not switch, \
                 and removing the block would delete that line. Move your own lines out of the \
                 block, or delete the block by hand",
                found.at
            ));
        }
        seen.push(found.export);
    }
    state
}

fn refuse_damaged(
    manifest: &Manifest,
    crate_dir: &Path,
    command: &str,
    damaged: &[(PathBuf, String)],
) -> Result<()> {
    if damaged.is_empty() {
        return Ok(());
    }
    let places: Vec<String> = damaged
        .iter()
        .map(|(path, why)| format!("{}: {why}.", path.display()))
        .collect();
    bail!(
        "nothing was changed, because the `enable` block of {} is not as it was written:\n{}\n\
         Then run `rust-anything {command} {}` again. Until then `{}=original` runs the original.",
        manifest.crate_name,
        places.join("\n"),
        crate::app::cli_path(crate_dir),
        crate::front_door::kill_switch(&manifest.crate_name)
    )
}

fn switched_in(names: Vec<String>, manifest: &Manifest, file: &str) -> Vec<String> {
    let mut out: Vec<String> = manifest
        .exports
        .iter()
        .filter(|f| f.file == file)
        .filter(|f| manifest.language == Lang::Powershell || names.contains(&f.name))
        .map(|f| f.name.clone())
        .collect();
    for name in names {
        if !out.contains(&name) {
            out.push(name);
        }
    }
    out
}

struct Names<'a> {
    unit: &'a [String],
    file: &'a [&'a str],
}

fn listed(names: impl IntoIterator<Item = impl AsRef<str>>) -> String {
    names
        .into_iter()
        .map(|n| format!("{:?}", n.as_ref()))
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn is_supported(manifest: &Manifest) -> bool {
    matches!(
        (manifest.language, manifest.kind),
        (Lang::Python, Kind::Pyo3)
            | (Lang::Ts, Kind::Napi | Kind::Wasm)
            | (Lang::Powershell, Kind::Ffi)
    )
}

/// Ok when `enable` can switch this crate in place; the shadow-module error otherwise.
/// Callers that build or diff before switching on check this first.
pub fn supported(manifest: &Manifest) -> Result<()> {
    if is_supported(manifest) {
        return Ok(());
    }
    let lang = manifest.language;
    // The Java and Kotlin shadow reads the JVM property, never `RUST_ANYTHING_MODE`, and a Ruby
    // shadow is required after the original files rather than imported in their place. Everything
    // else keeps Go's sentence; C, PHP, C# and Swift are answered earlier, by `supported_in`.
    let how = match lang {
        Lang::Java | Lang::Kotlin => {
            "run `rust-anything shadow` and call the generated `<Class>Shadow` classes in place \
             of the originals, and switch with `-Drust-anything.mode=old|shadow|new`"
        }
        Lang::Ruby => {
            "run `rust-anything shadow` and require the shadow file after the original files, and \
             switch with `RUST_ANYTHING_MODE=old|shadow|new`"
        }
        _ => {
            "use the shadow module (`rust-anything shadow`), imported where the app imported the \
             original, and RUST_ANYTHING_MODE=old|shadow|new"
        }
    };
    bail!(
        "`enable` switches TS/JS, Python and PowerShell ports in place; for {} {how}",
        lang.name()
    )
}

/// Checks whether `enable` supports the crate and points to its wrapper when a manual switch is needed.
pub fn supported_in(crate_dir: &Path, manifest: &Manifest) -> Result<()> {
    let crate_dir = crate_dir
        .canonical()
        .unwrap_or_else(|_| crate_dir.to_path_buf());
    if let Some(advice) = crate::shadow::manual_switch_advice(&crate_dir, manifest)
        .or_else(|| crate::shadow::link_switch_advice(&crate_dir, manifest))
    {
        bail!("{advice}");
    }
    supported(manifest)
}

fn files(manifest: &Manifest) -> Vec<&str> {
    let mut files: Vec<&str> = manifest.exports.iter().map(|f| f.file.as_str()).collect();
    files.sort_unstable();
    files.dedup();
    files
}

type Bindings = BTreeMap<String, Result<String, String>>;

fn bindings(manifest: &Manifest, file: &str, text: &str, names: &[&str]) -> Bindings {
    if manifest.language != Lang::Ts {
        return Bindings::new();
    }
    names
        .iter()
        .filter_map(|n| {
            let found = crate::ts::exports::commonjs_binding(file, text, n)?;
            Some((n.to_string(), found))
        })
        .collect()
}

/// A function the block can rebind: a top-level `def` (Python) or a `function` declaration.
fn declared(text: &str, name: &str, lang: Lang) -> bool {
    let name = regex::escape(name);
    let pattern = if lang == Lang::Python {
        format!(r"(?m)^(async\s+)?def\s+{name}\s*\(")
    } else if lang == Lang::Powershell {
        format!(r"(?mi)^\s*function\s+{name}\s*[{{(\s]")
    } else {
        format!(r"(?m)^\s*(export\s+)?(default\s+)?(async\s+)?function\s*\*?\s*{name}\s*[<(]")
    };
    regex::Regex::new(&pattern).is_ok_and(|re| re.is_match(text))
}

fn esm(file: &str, text: &str) -> bool {
    if file.ends_with(".cjs") || file.ends_with(".cts") {
        return false;
    }
    file.ends_with(".mjs")
        || file.ends_with(".mts")
        || text
            .lines()
            .any(|l| l.starts_with("import ") || l.starts_with("export "))
}

fn marker(comment: &str, crate_name: &str, crate_dir: &Path, dir: &Path) -> (String, String) {
    let at = crate::shadow::relative(dir, crate_dir);
    (
        format!(
            "{comment} {START} {crate_name} is on. `rust-anything disable {at}` removes this block."
        ),
        format!("{comment} {END} {crate_name}"),
    )
}

fn js_block(
    manifest: &Manifest,
    crate_dir: &Path,
    dir: &Path,
    names: &Names,
    switch: &str,
    esm: bool,
    bindings: &Bindings,
) -> String {
    let (start, end) = marker("//", &manifest.crate_name, crate_dir, dir);
    // `index.cjs` for every kind, including wasm: the raw `pkg/<crate>.js` wasm-bindgen module
    // takes pre-serialized JSON strings, while the wrapper accepts the JS values a caller passes
    // and maps the `$num`/`$undefined` markers.
    let module = crate_dir.join("index.cjs");
    let rel = format!("{:?}", crate::shadow::relative(dir, &module));
    let here = if esm {
        "import.meta.dirname"
    } else {
        "__dirname"
    };
    let var = block::js_variable(&manifest.crate_name);
    let assign: Vec<String> = names
        .file
        .iter()
        .map(|n| {
            let local = bindings.get(*n).and_then(|b| b.as_deref().ok());
            format!("{} = {var}.{n}", local.unwrap_or(n))
        })
        .collect();
    let body = block::js(
        &var,
        switch,
        here,
        &rel,
        &listed(names.unit),
        &assign.join("; "),
    );
    format!("{start}\n{body}{end}\n")
}

fn python_block(
    manifest: &Manifest,
    crate_dir: &Path,
    dir: &Path,
    names: &Names,
    switch: &str,
) -> String {
    let (start, end) = marker("#", &manifest.crate_name, crate_dir, dir);
    let (package_dir, lib) = crate::harness_py::package(crate_dir, manifest);
    let body = block::python(
        &block::python_function(&manifest.crate_name),
        switch,
        &format!("{:?}", crate::shadow::relative(dir, &package_dir)),
        &format!("{lib:?}"),
        &listed(names.unit),
        &listed(names.file),
    );
    format!("{start}\n{body}{end}\n")
}

fn powershell_block(manifest: &Manifest, crate_dir: &Path, dir: &Path, switch: &str) -> String {
    let (start, end) = marker("#", &manifest.crate_name, crate_dir, dir);
    let wrapper = crate_dir.join(crate::codegen_powershell::wrapper_path(manifest));
    let rel = crate::shadow::relative(dir, &wrapper).replace('\'', "''");
    format!("{start}\n{}{end}\n", block::powershell(switch, &rel))
}

/// Where a Python file's module guard is: the byte offset of the line that holds the first
/// top-level `if __name__ == "__main__":`, read from the syntax tree.
///
/// The guard is a statement, not a line of text. `analyze` reads it from this same tree
/// ([`crate::lang::python::exports`]), so a docstring that spells the guard out is not a script
/// there. Read as two spelled-out line prefixes instead, `enable` disagreed with `analyze`: the
/// block went inside the docstring, and after the guard when it was written without spaces
/// around `==` or the other way round — so the script ran its body first, every caller kept
/// running the original, and `enable` still said the unit was on.
fn python_main_guard(text: &str) -> Option<usize> {
    let Some(tree) = crate::lang::python::parse(text) else {
        // The grammar did not load, so there is no tree to read the guard from: the lines spelled
        // out below are the degraded answer, and the one that matched a docstring.
        return line_starts(text).find(|&i| {
            let line = &text[i..];
            line.starts_with("if __name__ == \"__main__\"")
                || line.starts_with("if __name__ == '__main__'")
        });
    };
    let guard = crate::lang::syntax::named_children(tree.root_node())
        .into_iter()
        .find(|statement| crate::lang::python::is_main_guard(*statement, text))?;
    Some(text[..guard.start_byte()].rfind('\n').map_or(0, |i| i + 1))
}

/// Puts the block on its own lines: Python before a top-level `if __name__ == "__main__":`
/// (else at the end, after every `def`), JS after a shebang and `"use strict"`, where hoisted
/// function declarations can already be rebound.
fn insert(text: &str, block: &str, lang: Lang) -> String {
    let at = if lang == Lang::Powershell {
        crate::lang::powershell::after_functions(text).unwrap_or(text.len())
    } else if lang == Lang::Python {
        python_main_guard(text).unwrap_or(text.len())
    } else {
        line_starts(text)
            .find(|&i| {
                let line = text[i..].lines().next().unwrap_or_default().trim();
                !(line.starts_with("#!")
                    || line == "'use strict'"
                    || line == "\"use strict\""
                    || line == "'use strict';"
                    || line == "\"use strict\";")
            })
            .unwrap_or(text.len())
    };
    let mut out = String::with_capacity(text.len() + block.len() + 1);
    out.push_str(&text[..at]);
    if at == text.len() && !text.is_empty() && !text.ends_with('\n') {
        out.push('\n');
        let (first, rest) = block.split_once('\n').unwrap_or((block, ""));
        out.push_str(first);
        out.push_str(EOF_NOTE);
        out.push('\n');
        out.push_str(rest);
    } else {
        out.push_str(block);
    }
    out.push_str(&text[at..]);
    out
}

fn line_starts(text: &str) -> impl Iterator<Item = usize> + '_ {
    std::iter::once(0)
        .chain(text.match_indices('\n').map(|(i, _)| i + 1))
        .filter(move |&i| i < text.len())
}

/// The byte range of the unit's block, from its first line to the end of its last.
fn find_block(text: &str, crate_name: &str) -> Option<(usize, usize, bool)> {
    let start_tag = format!("{START} {crate_name} is on.");
    let end_tag = format!("{END} {crate_name}");
    let mut start = None;
    for i in std::iter::once(0).chain(text.match_indices('\n').map(|(i, _)| i + 1)) {
        let line = text[i..].split('\n').next().unwrap_or_default();
        match start {
            None if line.contains(&start_tag) => start = Some((i, line.ends_with(EOF_NOTE))),
            Some((s, added)) if line.trim_end().ends_with(&end_tag) => {
                let end = (i + line.len() + 1).min(text.len());
                return Some((s, end, added));
            }
            _ => {}
        }
    }
    None
}

pub(crate) fn remove(text: &str, crate_name: &str) -> Option<String> {
    let (start, end, added) = find_block(text, crate_name)?;
    if added && end == text.len() && start > 0 {
        return Some(text[..start - 1].to_string());
    }
    let rest = &text[end..];
    let next = rest.split('\n').next().unwrap_or_default();
    if added && next.contains(START) && !next.ends_with(EOF_NOTE) {
        return Some(format!(
            "{}{next}{EOF_NOTE}{}",
            &text[..start],
            &rest[next.len()..]
        ));
    }
    Some(format!("{}{rest}", &text[..start]))
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLOCK: &str = "# >>> rust-anything: fuzzy-rs is on. `rust-anything disable x` removes this block.\nx = 1\n# <<< rust-anything: fuzzy-rs\n";

    fn real_block() -> String {
        format!(
            "# {START} fuzzy-rs is on. `rust-anything disable x` removes this block.\n{}# {END} fuzzy-rs\n",
            block::powershell("RUST_ANYTHING_UNIT_FUZZY", "../ps/fuzzy_rs.ps1")
        )
    }

    fn disable_fixture() -> (crate::harness::Scratch, PathBuf, PathBuf) {
        let scratch = crate::harness::Scratch(crate::app::temp_dir("disable-broken").unwrap());
        let dir = scratch.path().canonical().unwrap();
        let export = |file: &str, name: &str| crate::ts::exports::ExportedFn {
            file: file.into(),
            name: name.into(),
            line: 1,
            ..Default::default()
        };
        let manifest = serde_json::json!({
            "schema": crate::bridge::SCHEMA, "root": "source", "unit": ".",
            "language": Lang::Powershell, "kind": Kind::Ffi, "crate_name": "fuzzy-rs",
            "exports": [export("a.ps1", "A"), export("nested/b.ps1", "B")]
        });
        std::fs::write(dir.join(crate::bridge::MANIFEST), manifest.to_string()).unwrap();
        let first = dir.join("source/a.ps1");
        let second = dir.join("source/nested/b.ps1");
        std::fs::create_dir_all(second.parent().unwrap()).unwrap();
        std::fs::write(&first, format!("function A {{}}\n{}", real_block())).unwrap();
        (scratch, first, second)
    }

    #[test]
    fn disable_restores_existing_files_and_warns_about_moved_exports() {
        let (dir, first, second) = disable_fixture();
        let moved = first.with_file_name("moved.ps1");
        std::fs::write(&second, real_block()).unwrap();
        std::fs::rename(&second, &moved).unwrap();
        let off = disable(dir.path()).unwrap();
        assert_eq!(off.files, std::slice::from_ref(&first));
        assert_eq!(off.functions, ["A"]);
        assert_eq!(off.notes.len(), 1);
        assert!(off.notes[0].contains("nested/b.ps1"));
        assert!(off.notes[0].contains("may still be active"));
        assert_eq!(std::fs::read_to_string(&first).unwrap(), "function A {}\n");
        assert_eq!(std::fs::read_to_string(moved).unwrap(), real_block());
        assert!(!second.exists());

        std::fs::remove_dir(second.parent().unwrap()).unwrap();
        let again = disable(dir.path()).unwrap();
        assert!(again.files.is_empty() && again.functions.is_empty());
        assert_eq!(again.notes, off.notes);
        std::fs::remove_file(first).unwrap();
        assert_eq!(disable(dir.path()).unwrap().notes.len(), 2);
    }

    #[test]
    fn disable_requires_the_manifest_source_root() {
        let (dir, _, _) = disable_fixture();
        let source = dir.path().join("source");
        std::fs::rename(&source, dir.path().join("moved")).unwrap();
        let err = disable(dir.path()).unwrap_err();
        assert!(err.to_string().contains("source root"), "{err:#}");
        assert!(!source.exists());
    }

    #[cfg(unix)]
    #[test]
    fn disable_does_not_skip_dangling_links_or_replace_valid_ones() {
        use std::os::unix::fs::symlink;
        let (dir, first, second) = disable_fixture();
        let target = first.with_file_name("other.ps1");
        symlink(&target, &second).unwrap();
        assert!(disable(dir.path()).is_err());
        assert!(
            std::fs::read_to_string(&first)
                .unwrap()
                .contains(&real_block())
        );
        std::fs::remove_file(&second).unwrap();
        let nested = second.parent().unwrap();
        std::fs::remove_dir(nested).unwrap();
        symlink(dir.path().join("absent"), nested).unwrap();
        assert!(disable(dir.path()).is_err());
        assert!(
            std::fs::read_to_string(&first)
                .unwrap()
                .contains(&real_block())
        );
        std::fs::remove_file(nested).unwrap();
        std::fs::create_dir(nested).unwrap();
        std::fs::write(&target, format!("function B {{}}\n{}", real_block())).unwrap();
        symlink(&target, &second).unwrap();
        let off = disable(dir.path()).unwrap();
        assert_eq!(off.functions, ["A", "B"]);
        assert!(off.notes.is_empty());
        assert!(second.is_symlink());
        assert_eq!(std::fs::read_to_string(target).unwrap(), "function B {}\n");
    }

    #[test]
    fn disable_restores_nothing_until_every_existing_file_can_be_read_and_decoded() {
        let (dir, first, second) = disable_fixture();
        let original = "function A {}\n";
        let enabled = format!("{original}{}", real_block());
        std::fs::create_dir(&second).unwrap();
        let err = disable(dir.path()).unwrap_err();
        assert!(err.to_string().contains("b.ps1"), "{err:#}");
        assert_eq!(std::fs::read_to_string(&first).unwrap(), enabled);
        std::fs::remove_dir(&second).unwrap();

        let truncated_utf16 = [0xff, 0xfe, 0x42];
        std::fs::write(&second, truncated_utf16).unwrap();
        let err = disable(dir.path()).unwrap_err();
        assert!(err.to_string().contains("b.ps1"), "{err:#}");
        assert_eq!(std::fs::read_to_string(&first).unwrap(), enabled);
        assert_eq!(std::fs::read(&second).unwrap(), truncated_utf16);

        std::fs::write(&second, "function B {}\n").unwrap();
        assert_eq!(disable(dir.path()).unwrap().functions, ["A"]);
        assert_eq!(std::fs::read_to_string(first).unwrap(), original);
    }

    fn js_fixture(source: &str, names: &[&str]) -> (crate::harness::Scratch, PathBuf) {
        let scratch = crate::harness::Scratch(crate::app::temp_dir("enable-js").unwrap());
        let dir = scratch.path().canonical().unwrap();
        let exports: Vec<_> = names
            .iter()
            .map(|name| crate::ts::exports::ExportedFn {
                file: "a.cjs".into(),
                name: name.to_string(),
                line: 1,
                ..Default::default()
            })
            .collect();
        let manifest = serde_json::json!({
            "schema": crate::bridge::SCHEMA, "root": "source", "unit": ".",
            "language": Lang::Ts, "kind": Kind::Napi, "crate_name": "a-rs",
            "exports": exports
        });
        std::fs::write(dir.join(crate::bridge::MANIFEST), manifest.to_string()).unwrap();
        std::fs::create_dir_all(dir.join("source")).unwrap();
        let file = dir.join("source/a.cjs");
        std::fs::write(&file, source).unwrap();
        (scratch, file)
    }

    #[test]
    fn a_name_exported_only_as_a_type_is_no_second_name() {
        let locals = crate::ts::exports::export_locals(
            "a.ts",
            "export function f(s: string) { return s }\nexport type { f as A }\nexport { type f as B, f as c }\n",
        );
        let names: Vec<&str> = locals.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["f", "c"]);
    }

    #[test]
    fn one_of_two_names_of_the_same_function_is_not_switched_alone() {
        let source = "function a(s) { return s }\nfunction c(s) { return s }\nexports.a = a\nexports.b = a\nexports.c = c\n";
        if Command::new("node").arg("--version").output().is_err() {
            return;
        }
        let (dir, file) = js_fixture(source, &["a", "b", "c"]);
        std::fs::write(
            dir.path().join("index.cjs"),
            "module.exports = { a: (s) => s + 'a', b: (s) => s + 'b', c: (s) => s }\n",
        )
        .unwrap();
        let only = |names: &[&str]| {
            let names: Vec<String> = names.iter().map(|n| n.to_string()).collect();
            enable_only(dir.path(), Some(&names), &[]).unwrap()
        };
        let one = only(&["a", "c"]);
        assert_eq!(one.functions, ["c"]);
        assert!(
            one.skipped.iter().any(|s| s.contains("select both")),
            "{one:?}"
        );
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(!text.contains("a = __rustAnything_a_rs.a"), "{text}");
        std::fs::write(&file, format!("{source}exports.kept = c\n")).unwrap();
        let one = only(&["a", "b", "c"]);
        assert_eq!(one.functions, ["a", "b"]);
        assert!(one.skipped[0].contains("`kept`"), "{one:?}");
        disable(dir.path()).unwrap();
        std::fs::write(&file, source).unwrap();
        let both = only(&["a", "b"]);
        assert_eq!(both.functions, ["a", "b"]);
        assert!(both.notes[0].contains("run the port of `a`"), "{both:?}");
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(!text.contains("__rustAnything_a_rs.b"), "{text}");
        disable(dir.path()).unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), source);
    }

    #[test]
    fn a_line_added_to_the_block_that_uses_a_rust_function_is_not_deleted() {
        let source = "function a(s) { return s }\nlet mine\nexports.a = a\nexports.b = a\n";
        let (dir, file) = js_fixture(source, &["a", "b"]);
        let manifest = Manifest::load(dir.path()).unwrap();
        let swap = ["a"];
        let unit = swap.map(String::from);
        let names = Names {
            unit: &unit,
            file: &swap,
        };
        let root = file.parent().unwrap();
        let bound = bindings(&manifest, "a.cjs", source, &swap);
        let block = js_block(&manifest, dir.path(), root, &names, "S", false, &bound);
        let block = block.replace(".S !==", ".RUST_ANYTHING_UNIT_A !==");
        let text = insert(source, &block, Lang::Ts);
        assert!(text.contains("a = __rustAnything_a_rs.a"), "{text}");
        assert!(matches!(
            block_state(&manifest, "a.cjs", &text),
            State::On { .. }
        ));
        for added in ["mine = __rustAnything_a_rs.a", "a = __rustAnything_a_rs.a"] {
            let edited = text.replace(
                "a = __rustAnything_a_rs.a",
                &format!("a = __rustAnything_a_rs.a; {added}"),
            );
            std::fs::write(&file, &edited).unwrap();
            let refused = disable(dir.path()).unwrap_err().to_string();
            assert!(refused.contains("nothing was changed"), "{refused}");
            assert_eq!(std::fs::read_to_string(&file).unwrap(), edited);
        }
        std::fs::write(&file, &text).unwrap();
        disable(dir.path()).unwrap();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), source);
    }

    #[test]
    fn the_accepted_cases_note_says_one_known_difference_for_one_case() {
        let dir = std::env::temp_dir().join(format!("ra-enable-accepted-{}", std::process::id()));
        std::fs::create_dir_all(dir.join(".rust-anything")).unwrap();
        let entry = r#"{"fn":"add","args":[1000,2000],"actual":{"ok":1},"reason":"demo"}"#;
        std::fs::write(dir.join("known-diffs.jsonl"), format!("{entry}\n{entry}\n")).unwrap();
        // A count without identities cannot establish which entries the gate accepted.
        std::fs::write(
            dir.join(".rust-anything/tests.json"),
            r#"{"known_diffs":2,"known_diffs_accepted":2}"#,
        )
        .unwrap();
        let err = guard_cases(&dir, 1, 215, false, &mut Vec::new()).unwrap_err();
        assert!(err.to_string().contains("--accept-known-diffs 2"), "{err}");
        crate::gate::save_tests_baseline(&dir).unwrap();
        let note = |accepted| {
            let mut notes = Vec::new();
            guard_cases(&dir, accepted, 215, false, &mut notes).unwrap();
            notes
        };
        assert_eq!(
            note(1),
            ["1 of 215 cases accepted as a known difference (known-diffs.jsonl)"]
        );
        assert_eq!(
            note(2),
            ["2 of 215 cases accepted as known differences (known-diffs.jsonl)"]
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn python_goes_before_the_main_guard_and_comes_out_byte_for_byte() {
        let text = "def f(a):\n    return a\n\nif __name__ == \"__main__\":\n    print(f(1))\n";
        let on = insert(text, BLOCK, Lang::Python);
        assert!(
            on.find("x = 1").unwrap() < on.find("if __name__").unwrap(),
            "{on}"
        );
        assert_eq!(remove(&on, "fuzzy-rs").unwrap(), text);
        assert!(remove(text, "fuzzy-rs").is_none());
    }

    #[test]
    fn a_file_without_a_final_newline_gets_it_back_the_same() {
        let text = "def f(a):\n    return a";
        let on = insert(text, BLOCK, Lang::Python);
        assert!(on.contains(EOF_NOTE), "{on}");
        assert_eq!(remove(&on, "fuzzy-rs").unwrap(), text);
    }

    #[test]
    fn blocks_switched_off_in_the_order_they_went_on_give_the_file_back() {
        let text = "def f(a):\n    return a\n\ndef g(a):\n    return a";
        let other = BLOCK.replace("fuzzy-rs", "other-rs");
        let both = insert(&insert(text, BLOCK, Lang::Python), &other, Lang::Python);
        let one = remove(&both, "fuzzy-rs").unwrap();
        assert_eq!(remove(&one, "other-rs").unwrap(), text);
        let one = remove(&both, "other-rs").unwrap();
        assert_eq!(remove(&one, "fuzzy-rs").unwrap(), text);
    }

    #[cfg(unix)]
    #[test]
    fn a_failed_write_puts_back_the_files_already_written() {
        use std::os::unix::fs::PermissionsExt as _;
        if !crate::app::read_only_folders_refuse_writes() {
            return;
        }
        let dir = crate::app::temp_dir("enable-rollback").unwrap();
        let (a, b) = (dir.join("a.py"), dir.join("locked/b.py"));
        std::fs::create_dir(dir.join("locked")).unwrap();
        std::fs::write(&a, "a = 1\n").unwrap();
        std::fs::write(&b, "b = 1\n").unwrap();
        std::fs::set_permissions(dir.join("locked"), std::fs::Permissions::from_mode(0o555))
            .unwrap();
        let edits = vec![
            (a.clone(), b"a = 1\n".to_vec(), b"a = 2\n".to_vec()),
            (b.clone(), b"b = 1\n".to_vec(), b"b = 2\n".to_vec()),
        ];
        let (err, left) = write_files(&edits).unwrap_err();
        let a_now = std::fs::read_to_string(&a).unwrap();
        let b_now = std::fs::read_to_string(&b).unwrap();
        std::fs::set_permissions(dir.join("locked"), std::fs::Permissions::from_mode(0o755))
            .unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(a_now, "a = 1\n", "the file already written is put back");
        assert_eq!(b_now, "b = 1\n", "the file that failed is left whole");
        assert!(left.is_empty(), "{left:?}");
        assert!(format!("{err:#}").contains("b.py"), "{err:#}");
    }

    #[test]
    fn a_file_saved_while_the_switch_ran_is_not_overwritten() {
        let dir = crate::app::temp_dir("enable-saved").unwrap();
        let (a, b) = (dir.join("a.py"), dir.join("b.py"));
        std::fs::write(&a, "a = 1\n").unwrap();
        std::fs::write(&b, "b = 1  # saved by the user\n").unwrap();
        let edits = vec![
            (a.clone(), b"a = 1\n".to_vec(), b"a = 2\n".to_vec()),
            (b.clone(), b"b = 1\n".to_vec(), b"b = 2\n".to_vec()),
        ];
        let (err, left) = write_files(&edits).unwrap_err();
        let (a_now, b_now) = (
            std::fs::read_to_string(&a).unwrap(),
            std::fs::read_to_string(&b).unwrap(),
        );
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(b_now, "b = 1  # saved by the user\n");
        assert_eq!(a_now, "a = 1\n");
        assert!(left.is_empty(), "{left:?}");
        assert!(format!("{err:#}").contains("changed while"), "{err:#}");
    }

    #[test]
    fn js_goes_after_the_shebang_and_use_strict() {
        let text = "#!/usr/bin/env node\n'use strict'\nfunction f(a) { return a }\nmodule.exports = { f }\n";
        let block = BLOCK.replace('#', "//");
        let on = insert(text, &block, Lang::Ts);
        assert!(
            on.starts_with("#!/usr/bin/env node\n'use strict'\n// >>>"),
            "{on}"
        );
        assert_eq!(remove(&on, "fuzzy-rs").unwrap(), text);
    }

    #[test]
    fn only_declarations_can_be_rebound() {
        let js = "export function score(a: string): number { return 1 }\nexport const other = () => 2\nexport async function* gen<T>(x: T) {}\n";
        assert!(declared(js, "score", Lang::Ts));
        assert!(!declared(js, "other", Lang::Ts));
        assert!(declared(js, "gen", Lang::Ts));
        let py = "def dedupe(names):\n    pass\n\nclass A:\n    def inner(self):\n        pass\n";
        assert!(declared(py, "dedupe", Lang::Python));
        assert!(!declared(py, "inner", Lang::Python));
    }

    #[test]
    fn module_kind_follows_the_syntax() {
        assert!(esm("a.ts", "import x from 'y'\n"));
        assert!(esm("a.mjs", ""));
        assert!(!esm(
            "a.js",
            "const x = require('y')\nmodule.exports = {}\n"
        ));
        assert!(!esm("a.cjs", "export function f() {}\n"));
    }

    #[test]
    fn select_matching_handles_partial_and_only_modes() {
        use crate::harness::DiffOutcome;
        use crate::ts::exports::ExportedFn;

        let export = |name: &str| ExportedFn {
            name: name.into(),
            file: "util.py".into(),
            line: 1,
            ..Default::default()
        };
        let manifest = Manifest {
            proved: Vec::new(),
            schema: "1".into(),
            root: PathBuf::from("/tmp"),
            root_written: None,
            unit: "util.py".into(),
            language: Lang::Python,
            kind: Kind::Pyo3,
            crate_name: "util-rs".into(),
            exports: vec![export("slug"), export("words"), export("missing_fn")],
            classes: Vec::new(),
            js_only: Vec::new(),
            batches: Vec::new(),
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        let outcome = DiffOutcome {
            total: 446,
            passed: 223,
            failed: 223,
            missing: vec!["missing_fn".into()],
            ..Default::default()
        };
        let counts = BTreeMap::from([
            ("slug".into(), (223, 223)),
            ("words".into(), (0, 223)),
            ("missing_fn".into(), (0, 10)),
        ]);

        // --partial picks only `slug` and reports per-function skip reasons for the rest.
        let (selected, skipped) = select_matching(&manifest, &outcome, &counts, &[]).unwrap();
        assert_eq!(selected, ["slug"]);
        assert_eq!(
            skipped,
            [
                "words: 0/223 match, kept in the original",
                "missing_fn: missing from the Rust module, kept in the original",
            ]
        );

        // --only accepts a matching function even while others fail.
        let (selected, skipped) =
            select_matching(&manifest, &outcome, &counts, &["slug".into()]).unwrap();
        assert_eq!(selected, ["slug"]);
        assert_eq!(skipped.len(), 2);

        // --only rejects a failing requested function (singular for 1, plural for 2+).
        let err = select_matching(&manifest, &outcome, &counts, &["words".into()]).unwrap_err();
        assert!(
            format!("{err:#}").contains("requested function does not match all recorded cases"),
            "{err:#}"
        );
        assert!(format!("{err:#}").contains("words: 0/223 match"), "{err:#}");

        let err_multi = select_matching(
            &manifest,
            &outcome,
            &counts,
            &["words".into(), "missing_fn".into()],
        )
        .unwrap_err();
        assert!(
            format!("{err_multi:#}")
                .contains("requested functions do not match all recorded cases"),
            "{err_multi:#}"
        );

        // --only rejects an unknown export name (singular for 1, plural for 2+).
        let err = select_matching(&manifest, &outcome, &counts, &["nope".into()]).unwrap_err();
        assert!(
            format!("{err:#}").contains("unknown export in util-rs: nope"),
            "{err:#}"
        );
        assert!(
            format!("{err:#}").contains("(exports: slug, words, missing_fn)"),
            "{err:#}"
        );

        let err_two = select_matching(
            &manifest,
            &outcome,
            &counts,
            &["nope".into(), "nada".into()],
        )
        .unwrap_err();
        assert!(
            format!("{err_two:#}").contains("unknown exports in util-rs: nope, nada"),
            "{err_two:#}"
        );

        // --partial fails clearly when nothing matches.
        let none_counts = BTreeMap::from([("slug".into(), (1, 2)), ("words".into(), (0, 223))]);
        let err = select_matching(&manifest, &outcome, &none_counts, &[]).unwrap_err();
        assert!(
            format!("{err:#}").contains("no functions in util-rs have all recorded cases matching"),
            "{err:#}"
        );
    }

    fn tags(crate_name: &str, eof: bool) -> (String, String) {
        let note = if eof { EOF_NOTE } else { "" };
        (
            format!(
                "# {START} {crate_name} is on. `rust-anything disable x` removes this block.{note}"
            ),
            format!("# {END} {crate_name}"),
        )
    }

    #[test]
    fn line_starts_leaves_out_the_end_of_a_final_newline() {
        assert_eq!(line_starts("").collect::<Vec<_>>(), Vec::<usize>::new());
        assert_eq!(line_starts("a").collect::<Vec<_>>(), [0]);
        assert_eq!(line_starts("a\nbc").collect::<Vec<_>>(), [0, 2]);
        assert_eq!(line_starts("a\nbc\n").collect::<Vec<_>>(), [0, 2]);
        assert_eq!(line_starts("\n\n").collect::<Vec<_>>(), [0, 1]);
    }

    #[test]
    fn find_block_spans_the_start_line_to_the_end_of_the_end_line() {
        let (start, end) = tags("fuzzy-rs", false);
        let block = format!("{start}\nx = 1\n{end}\n");
        let text = format!("a = 0\n{block}b = 2\n");
        let at = "a = 0\n".len();
        assert_eq!(
            find_block(&text, "fuzzy-rs"),
            Some((at, at + block.len(), false))
        );
        assert_eq!(&text[at..at + block.len()], block);
        assert_eq!(remove(&text, "fuzzy-rs").unwrap(), "a = 0\nb = 2\n");
    }

    #[test]
    fn find_block_at_the_end_without_a_final_newline_reports_the_note() {
        let (start, end) = tags("fuzzy-rs", true);
        let text = format!("a = 0\n{start}\nx = 1\n{end}");
        assert_eq!(
            find_block(&text, "fuzzy-rs"),
            Some(("a = 0\n".len(), text.len(), true))
        );
    }

    #[test]
    fn find_block_needs_this_crate_and_both_ends() {
        let (start, end) = tags("other-rs", false);
        let text = format!("{start}\nx = 1\n{end}\n");
        assert_eq!(find_block(&text, "fuzzy-rs"), None);
        assert!(find_block(&text, "other-rs").is_some());

        let (start, _) = tags("fuzzy-rs", false);
        assert_eq!(find_block(&format!("{start}\nx = 1\n"), "fuzzy-rs"), None);
        assert_eq!(find_block("x = 1\n", "fuzzy-rs"), None);
    }

    /// The guard is a statement in the syntax tree, not a line of text: written without spaces
    /// around `==` it is the same guard, and Python runs the body of that guard as the script.
    #[test]
    fn python_goes_before_a_main_guard_written_without_spaces() {
        let text = "def f(a):\n    return a\n\nif __name__==\"__main__\":\n    print(f(1))\n";
        let on = insert(text, BLOCK, Lang::Python);
        assert!(
            on.find("x = 1").unwrap() < on.find("if __name__").unwrap(),
            "the block lands after the guard, so the script runs the original:\n{on}"
        );
        assert_eq!(remove(&on, "fuzzy-rs").unwrap(), text);
    }

    /// A docstring that spells the guard out is a string, not the module's main guard: the block
    /// inserted there is text inside the string, never runs, and `enable` says the unit is on.
    #[test]
    fn python_does_not_put_the_block_inside_a_docstring_that_names_the_guard() {
        let text = "\"\"\"Runs as a script:\nif __name__ == \"__main__\":\n    print(f()) \"\"\"\n\n\ndef f(a):\n    return a\n";
        let on = insert(text, BLOCK, Lang::Python);
        assert!(
            on.starts_with(text),
            "the block is inside the docstring, so it never runs:\n{on}"
        );
        assert_eq!(remove(&on, "fuzzy-rs").unwrap(), text);
    }

    #[test]
    fn python_goes_at_the_end_when_the_only_guard_like_if_is_not_the_guard() {
        let text = "if not (__name__ == \"__main__\"):\n    pass\n\n\ndef f(a):\n    return a\n";
        let on = insert(text, BLOCK, Lang::Python);
        assert!(on.starts_with(text), "{on}");
        assert_eq!(remove(&on, "fuzzy-rs").unwrap(), text);
    }

    /// The guard the other way round is the same guard.
    #[test]
    fn python_goes_before_a_main_guard_that_compares_the_other_way() {
        let text = "def f(a):\n    return a\n\nif '__main__' == __name__:\n    print(f(1))\n";
        let on = insert(text, BLOCK, Lang::Python);
        assert!(
            on.find("x = 1").unwrap() < on.find("if '__main__'").unwrap(),
            "the block lands after the guard, so the script runs the original:\n{on}"
        );
        assert_eq!(remove(&on, "fuzzy-rs").unwrap(), text);
    }
}
