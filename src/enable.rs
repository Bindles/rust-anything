//! `enable` and `disable`: switch a ported unit in and out of the app with one command.
//!
//! `enable` puts one marked block in each original source file of the unit (TS/JS or Python).
//! The block loads the built Rust module and rebinds the ported functions, so every caller gets
//! Rust without an import changing. `disable` removes exactly the lines `enable` added. At run
//! time `RUST_ANYTHING_MODE=old` or the unit's `RUST_ANYTHING_UNIT_<NAME>=original` keeps the
//! original, and a module that fails to load falls back to it (`RUST_ANYTHING_MODE=new` makes
//! that an error instead).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use serde::Serialize;

use crate::bridge::{Kind, Manifest};
use crate::lang::Lang;
use crate::walk::Canonical;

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
    /// went past. Also in the audit log.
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
    let mut notes = pre.notes;
    if !pre.problems.is_empty() {
        if !force {
            bail!(
                "not switching {} on: `gate` fails these checks, and a unit that does not pass \
                 them says nothing about the original:\n{}\nFix them and run `rust-anything gate {}`; \
                 `{force_name}` switches it on anyway and records that it did",
                manifest.crate_name,
                pre.problems.join("\n"),
                crate::app::cli_path(crate_dir)
            );
        }
        notes.extend(pre.problems.iter().map(|p| {
            format!(
                "FORCED past a failing check: {}",
                p.lines().next().unwrap_or(p)
            )
        }));
    }
    let comparison = crate::recording::Loosening::read(crate_dir);
    if !comparison.is_exact() {
        notes.push(comparison.line());
    }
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

/// Whether `enable` left its block in any of the unit's files.
pub fn is_enabled(crate_dir: &Path) -> Result<bool> {
    let manifest = Manifest::load(crate_dir)?;
    Ok(files(&manifest).iter().any(|f| {
        std::fs::read_to_string(manifest.root.join(f))
            .is_ok_and(|text| find_block(&text, &manifest.crate_name).is_some())
    }))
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
    for (file, names) in by_file {
        let path = manifest.root.join(file);
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("reading {}", path.display()))?;
        let base = remove(&text, &manifest.crate_name).unwrap_or_else(|| text.clone());
        let wanted: Vec<&str> = match &selected {
            Some(chosen) => names.into_iter().filter(|n| chosen.contains(n)).collect(),
            None => names,
        };
        let (swap, skip): (Vec<&str>, Vec<&str>) = wanted
            .into_iter()
            .partition(|n| declared(&base, n, manifest.language));
        out.skipped.extend(skip.iter().map(|n| {
            format!("{n}: not a plain function declaration in {file}, so callers keep the original")
        }));
        if swap.is_empty() {
            if base != text {
                edits.push((path.clone(), text, base));
                out.files.push(path);
            }
            continue;
        }
        let dir = path
            .parent()
            .context("source file has no folder")?
            .canonical()?;
        let block = match manifest.language {
            Lang::Python => python_block(&manifest, &crate_dir, &dir, &swap, &switch),
            Lang::Powershell => powershell_block(&manifest, &crate_dir, &dir, &switch),
            _ => js_block(
                &manifest,
                &crate_dir,
                &dir,
                &swap,
                &switch,
                esm(file, &base),
            ),
        };
        let edited = insert(&base, &block, manifest.language);
        if edited != text {
            edits.push((path.clone(), text, edited));
            out.files.push(path);
        }
        out.functions.extend(swap.iter().map(|n| n.to_string()));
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
fn commit(
    crate_dir: &Path,
    command: &str,
    mut out: Switched,
    edits: &[(PathBuf, String, String)],
) -> Result<Switched> {
    match write_files(edits) {
        Ok(()) => Ok(out),
        Err((e, left)) => {
            if !left.is_empty() {
                out.files = left;
                let note = format!(
                    "`{command}` failed part way: only these files changed, and could not be put back"
                );
                crate::audit::switched(crate_dir, command, &out, None, false, &[note]);
            }
            Err(e)
        }
    }
}

/// Writes each `(path, text read, new text)`, all or none: a file that changed since it was read
/// (saved in an editor while the module was probed) is not overwritten, and a failed write puts
/// back the files already written. On failure, also returns the files that keep the new text.
fn write_files(edits: &[(PathBuf, String, String)]) -> Result<(), (anyhow::Error, Vec<PathBuf>)> {
    for (done, (path, read, text)) in edits.iter().enumerate() {
        let written = match std::fs::read_to_string(path) {
            Ok(now) if now == *read => crate::setup::write(path, text),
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
                    !(std::fs::read_to_string(path).is_ok_and(|now| now == *text)
                        && crate::setup::write(path, read).is_ok())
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
            let python = if Command::new("python3")
                .arg("--version")
                .output()
                .is_ok_and(|o| o.status.success())
            {
                "python3"
            } else {
                "python"
            };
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
const PYTHON_PROBE: &str = "import importlib, sys\nsys.path.insert(0, sys.argv[1])\ntry:\n    m = importlib.import_module(sys.argv[2])\nexcept Exception as e:\n    print('cannot import ' + sys.argv[2] + ': ' + str(e), file=sys.stderr)\n    sys.exit(4)\nmissing = [n for n in sys.argv[3:] if not hasattr(m, n)]\nif missing:\n    print('the module does not provide ' + ', '.join(missing), file=sys.stderr)\n    sys.exit(5)\n";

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

pub fn disable(crate_dir: &Path) -> Result<Switched> {
    let manifest = Manifest::load(crate_dir)?;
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
    for file in files(&manifest) {
        let path = manifest.root.join(file);
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        if let Some(restored) = remove(&text, &manifest.crate_name) {
            for name in switched_in(&text, &manifest, file) {
                if !out.functions.contains(&name) {
                    out.functions.push(name);
                }
            }
            edits.push((path.clone(), text, restored));
            out.files.push(path);
        }
    }
    commit(&crate_dir, "disable", out, &edits)
}

/// The functions the unit's block in `text` had switched on, in the order the manifest lists
/// the file's exports. A partially enabled unit (`--only`) switched on only some of them, and
/// the block is what was on: JS rebinds each one (`add = __rustAnything_math_rs.add`), Python
/// lists each one for `globals().update`, and a PowerShell block rebinds the whole file (a
/// partial enable is refused there, so every export of the file was on).
fn switched_in(text: &str, manifest: &Manifest, file: &str) -> Vec<String> {
    let Some((start, end, _)) = find_block(text, &manifest.crate_name) else {
        return Vec::new();
    };
    let block = &text[start..end];
    let var = format!(
        "__rustAnything_{}",
        crate::front_door::ident(&manifest.crate_name)
    );
    // Only the names in the generated `for name in [...]` list were switched on: the word
    // `old` also stands in the block (`mode == "old"`), so an export of that name must not
    // be read as switched on from anywhere else in the block.
    let python_names = python_name_list(block);
    manifest
        .exports
        .iter()
        .filter(|f| f.file == file)
        .filter(|f| match manifest.language {
            Lang::Powershell => true,
            Lang::Python => {
                python_names.is_some_and(|names| names.contains(&format!("{:?}", f.name)))
            }
            _ => assigned(block, &format!("{} = {var}.{}", f.name, f.name)),
        })
        .map(|f| f.name.clone())
        .collect()
}

/// Whether `block` holds the complete generated assignment `assign`: the characters on
/// either side must not be part of a longer name, so `sum_sum = …sum_sum` does not also
/// count as an assignment of `sum`.
fn assigned(block: &str, assign: &str) -> bool {
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '$';
    let mut from = 0;
    while let Some(at) = block[from..].find(assign) {
        let start = from + at;
        let end = start + assign.len();
        let before = block[..start].chars().next_back();
        let after = block[end..].chars().next();
        if before.is_none_or(|c| !word(c)) && after.is_none_or(|c| !word(c)) {
            return true;
        }
        // Advance by one whole character, not one byte: a rejected match can start
        // inside a multibyte name (`é_é`), and slicing into it would panic.
        from = start + block[start..].chars().next().map_or(1, char::len_utf8);
    }
    false
}

/// The names listed in a Python block's generated `globals().update(...)`, as written
/// there. The whole generated prefix is the marker, so nothing else in the block (the
/// package path it joins, say) can be mistaken for the list.
fn python_name_list(block: &str) -> Option<&str> {
    let after = block
        .split("globals().update({name: getattr(native, name) for name in [")
        .nth(1)?;
    after.split(']').next()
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
    names: &[&str],
    switch: &str,
    esm: bool,
) -> String {
    let (start, end) = marker("//", &manifest.crate_name, crate_dir, dir);
    // `index.cjs` for every kind, including wasm: the raw `pkg/<crate>.js` wasm-bindgen module
    // takes pre-serialized JSON strings, while the wrapper accepts the JS values a caller passes
    // and maps the `$num`/`$undefined` markers.
    let module = crate_dir.join("index.cjs");
    let rel = crate::shadow::relative(dir, &module);
    let here = if esm {
        "import.meta.dirname"
    } else {
        "__dirname"
    };
    let var = format!(
        "__rustAnything_{}",
        crate::front_door::ident(&manifest.crate_name)
    );
    let assign: Vec<String> = names.iter().map(|n| format!("{n} = {var}.{n}")).collect();
    format!(
        "{start}\n\
         // @ts-ignore\n\
         const {var} = ((p) => p && p.env.RUST_ANYTHING_MODE !== 'old' && p.env.{switch} !== 'original' && (() => {{ try {{ const m = p.getBuiltinModule('node:module'); const at = p.getBuiltinModule('node:path').join({here}, {rel:?}); return m.createRequire(at)(at) }} catch (e) {{ if (p.env.RUST_ANYTHING_MODE === 'new') throw e }} }})())(globalThis.process)\n\
         // @ts-ignore\n\
         if ({var}) {{ {} }}\n\
         {end}\n",
        assign.join("; ")
    )
}

fn python_block(
    manifest: &Manifest,
    crate_dir: &Path,
    dir: &Path,
    names: &[&str],
    switch: &str,
) -> String {
    let (start, end) = marker("#", &manifest.crate_name, crate_dir, dir);
    let (package_dir, lib) = crate::harness_py::package(crate_dir, manifest);
    let rel = crate::shadow::relative(dir, &package_dir);
    let fun = format!(
        "_rust_anything_{}",
        crate::front_door::ident(&manifest.crate_name)
    );
    let names: Vec<String> = names.iter().map(|n| format!("{n:?}")).collect();
    format!(
        "{start}\n\
         def {fun}():\n\
         \x20   import importlib, os, sys\n\
         \x20   mode = os.environ.get(\"RUST_ANYTHING_MODE\")\n\
         \x20   if mode == \"old\" or os.environ.get(\"{switch}\") == \"original\":\n\
         \x20       return\n\
         \x20   at = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), {rel:?}))\n\
         \x20   sys.path.insert(0, at)\n\
         \x20   try:\n\
         \x20       native = importlib.import_module({lib:?})\n\
         \x20   except ImportError:\n\
         \x20       if mode == \"new\":\n\
         \x20           raise\n\
         \x20       return\n\
         \x20   finally:\n\
         \x20       sys.path.remove(at)\n\
         \x20   globals().update({{name: getattr(native, name) for name in [{}]}})\n\
         \n\
         \n\
         {fun}()\n\
         del {fun}\n\
         {end}\n",
        names.join(", ")
    )
}

fn powershell_block(manifest: &Manifest, crate_dir: &Path, dir: &Path, switch: &str) -> String {
    let (start, end) = marker("#", &manifest.crate_name, crate_dir, dir);
    let wrapper = crate_dir.join(crate::codegen_powershell::wrapper_path(manifest));
    let rel = crate::shadow::relative(dir, &wrapper).replace('\'', "''");
    format!(
        "{start}\n\
         if ($env:RUST_ANYTHING_MODE -ne 'old' -and $env:{switch} -ne 'original') {{\n\
         \x20   try {{\n\
         \x20       . (Join-Path $PSScriptRoot '{rel}')\n\
         \x20   }} catch {{\n\
         \x20       if ($env:RUST_ANYTHING_MODE -eq 'new') {{ throw }}\n\
         \x20   }}\n\
         }}\n\
         {end}\n"
    )
}

/// Puts the block on its own lines: Python before a top-level `if __name__ == "__main__":`
/// (else at the end, after every `def`), JS after a shebang and `"use strict"`, where hoisted
/// function declarations can already be rebound.
fn insert(text: &str, block: &str, lang: Lang) -> String {
    let at = if lang == Lang::Powershell {
        crate::lang::powershell::after_functions(text).unwrap_or(text.len())
    } else if lang == Lang::Python {
        line_starts(text)
            .find(|&i| {
                let line = &text[i..];
                line.starts_with("if __name__ == \"__main__\"")
                    || line.starts_with("if __name__ == '__main__'")
            })
            .unwrap_or(text.len())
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

    #[test]
    fn the_accepted_cases_note_says_one_known_difference_for_one_case() {
        let dir = std::env::temp_dir().join(format!("ra-enable-accepted-{}", std::process::id()));
        std::fs::create_dir_all(dir.join(".rust-anything")).unwrap();
        let entry = r#"{"fn":"add","args":[1000,2000],"actual":{"ok":1},"reason":"demo"}"#;
        std::fs::write(dir.join("known-diffs.jsonl"), format!("{entry}\n{entry}\n")).unwrap();
        // A gate passed with both entries named, so neither is new.
        std::fs::write(
            dir.join(".rust-anything/tests.json"),
            r#"{"tests":1,"asserts":1,"known_diffs":2,"known_diffs_accepted":2}"#,
        )
        .unwrap();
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
        let dir = crate::app::temp_dir("enable-rollback").unwrap();
        let (a, b) = (dir.join("a.py"), dir.join("locked/b.py"));
        std::fs::create_dir(dir.join("locked")).unwrap();
        std::fs::write(&a, "a = 1\n").unwrap();
        std::fs::write(&b, "b = 1\n").unwrap();
        std::fs::set_permissions(dir.join("locked"), std::fs::Permissions::from_mode(0o555))
            .unwrap();
        let edits = vec![
            (a.clone(), "a = 1\n".to_string(), "a = 2\n".to_string()),
            (b.clone(), "b = 1\n".to_string(), "b = 2\n".to_string()),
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
            (a.clone(), "a = 1\n".to_string(), "a = 2\n".to_string()),
            (b.clone(), "b = 1\n".to_string(), "b = 2\n".to_string()),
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
            end_state: None,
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
}
