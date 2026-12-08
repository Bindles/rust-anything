//! The recorded cases, read once: the CLI cases, the HTTP cases and the cases of each unit
//! crate.
//!
//! Each format has a single reader: `app::recorded_case` and `http::recorded_request` (the head
//! of the `.toml`, which `replay` also reads), and here `cases.jsonl`. Only what a rule uses is
//! opened: not the `fs.base` folder of a case, nor its `.stdin`, `.body`, `.out`, `.effects`.
//! Everything that is opened goes through `open`: the file must stay under the root once its
//! links are resolved and be a regular file (never a named pipe, which would block). What is
//! refused is not read and is found in `refused`, with the reason.
//!
//! A missing cases folder gives zero cases, not an error; a case `.toml` that cannot be read as
//! a case is an error, so that it is not read as "no case".

use std::collections::BTreeSet;
use std::path::Path;

use anyhow::{Context, Result};
use serde_json::Value;

use crate::app::{self, CASES_DIR, RecordedCase, RecordedStatus};
use crate::bridge::{MANIFEST, Manifest, SCHEMA};
use crate::http::{self, RecordedRequest};
use crate::walk::Canonical;

use super::super::stays_inside;

/// The name of the cases file of a unit crate.
const CASES: &str = "cases.jsonl";

/// What opening a file of the repository gives.
pub(crate) enum Opened {
    /// It does not exist (neither it nor a link): this is not a refusal.
    Absent,
    Text(String),
    /// It exists but was not opened, with the reason.
    Refused(String),
}

/// Like `Opened`, for bytes: a file that is not text is still read.
pub(crate) enum OpenedBytes {
    Absent,
    Bytes(Vec<u8>),
    Refused(String),
}

/// Opens `rel` under `root` (canonical), only if it stays there once its links are resolved and
/// if it is a regular file. The only place where this guard is written: `open` is its text form.
pub(crate) fn open_bytes(root: &Path, rel: &str) -> OpenedBytes {
    let path = root.join(rel);
    match std::fs::symlink_metadata(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return OpenedBytes::Absent,
        Err(e) => return OpenedBytes::Refused(format!("could not be examined: {e}")),
        Ok(_) => {}
    }
    if !stays_inside(root, rel) {
        return OpenedBytes::Refused("a link that leaves the repository".to_string());
    }
    match std::fs::metadata(&path) {
        Err(_) => return OpenedBytes::Refused("a link to nothing".to_string()),
        Ok(m) if !m.is_file() => return OpenedBytes::Refused("not a regular file".to_string()),
        Ok(_) => {}
    }
    match std::fs::read(&path) {
        Ok(bytes) => OpenedBytes::Bytes(bytes),
        Err(_) => OpenedBytes::Refused("could not be read".to_string()),
    }
}

/// The text of `rel`, under the same guard as `open_bytes`.
pub(crate) fn open(root: &Path, rel: &str) -> Opened {
    match open_bytes(root, rel) {
        OpenedBytes::Absent => Opened::Absent,
        OpenedBytes::Refused(why) => Opened::Refused(why),
        OpenedBytes::Bytes(bytes) => match String::from_utf8(bytes) {
            Ok(text) => Opened::Text(text),
            Err(_) => Opened::Refused("could not be read as text".to_string()),
        },
    }
}

/// The names of the entries of `rel` under `root`, sorted. The folder must resolve under the
/// root before it is listed; a missing folder has no entries.
pub(crate) fn list(root: &Path, rel: &str) -> Result<Vec<String>, String> {
    let path = root.join(rel);
    match std::fs::symlink_metadata(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("could not be examined: {e}")),
        Ok(_) => {}
    }
    if !stays_inside(root, rel) {
        return Err("a link that leaves the repository".to_string());
    }
    if !path.is_dir() {
        return Err("not a folder".to_string());
    }
    let entries = std::fs::read_dir(&path).map_err(|e| format!("could not be listed: {e}"))?;
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("could not be listed: {e}"))?;
        match entry.file_name().into_string() {
            Ok(name) => names.push(name),
            // A name that is not UTF-8 cannot be written in a relative path: the entry would not
            // be reopened, while `replay` reads it. The whole folder is refused, never listed
            // without it.
            Err(name) => {
                return Err(format!(
                    "holds an entry whose name is not UTF-8 (`{}`)",
                    name.to_string_lossy()
                ));
            }
        }
    }
    names.sort();
    Ok(names)
}

/// A case of a unit crate: its line (from 1) in `cases.jsonl` and its content.
pub(crate) struct UnitCase {
    pub line: usize,
    pub value: Value,
}

/// A `bridge` crate of the repository, with its cases.
pub(crate) struct UnitCrate {
    /// `rust/<name>`, relative to the repository.
    pub folder: String,
    pub manifest: Manifest,
    pub cases: Vec<UnitCase>,
}

impl UnitCrate {
    pub fn reference(&self, line: usize) -> String {
        format!("unit:{}:{line}", self.folder)
    }
}

pub(crate) struct Sources {
    pub cli: Vec<RecordedCase>,
    pub http: Vec<RecordedRequest>,
    /// The recording configuration of the application, when it can be read.
    pub config: Option<app::Config>,
    pub units: Vec<UnitCrate>,
    /// What was not opened: `path: reason`.
    pub refused: Vec<String>,
}

impl Sources {
    /// Reads the cases of the repository `root` (already canonical).
    pub(crate) fn read(root: &Path) -> Result<Self> {
        // An application started with `rust-anything new` keeps its cases in `spec/cases`, which
        // `replay` reads instead of `rust/app-cases` (`app::cases_dir`). The registry reads only
        // `rust/app-cases`: rather than say "no case" of a repository where `replay` replays
        // some, the read stops, and whatever depends on it blocks.
        anyhow::ensure!(
            !crate::spec::is_new_app(root),
            "the recorded cases of this repository are in {} (an app started with `rust-anything new`), which the obligation registry does not read: it reads {CASES_DIR} only",
            crate::spec::CASES
        );
        let mut refused = Vec::new();
        let cli = toml_cases(root, CASES_DIR, &mut refused, |name, text| {
            app::recorded_case(name, text)
        })?;
        let http_dir = format!("{CASES_DIR}/{}", http::HTTP_DIR);
        let http = toml_cases(root, &http_dir, &mut refused, |name, text| {
            http::recorded_request(name, text)
        })?;
        let config_path = format!("{CASES_DIR}/{}", app::CONFIG_FILE);
        let config = match open(root, &config_path) {
            Opened::Text(text) => serde_json::from_str(&text).ok(),
            Opened::Refused(why) => {
                refused.push(format!("{config_path}: {why}"));
                None
            }
            Opened::Absent => None,
        };
        let units = unit_crates(root, &mut refused);
        Ok(Self {
            cli,
            http,
            config,
            units,
            refused: sorted_unique(refused),
        })
    }

    /// Every case reference that exists, to validate the bindings.
    pub fn references(&self) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        out.extend(self.cli.iter().map(|c| format!("cli:{}", c.name)));
        out.extend(self.http.iter().map(|c| format!("http:{}", c.name)));
        for unit in &self.units {
            out.extend(unit.cases.iter().map(|c| unit.reference(c.line)));
        }
        out
    }

    /// The cases that exist but exercise nothing: a case marked `skipped`.
    pub fn skipped(&self) -> BTreeSet<String> {
        self.cli
            .iter()
            .filter(|c| c.status == RecordedStatus::Skipped)
            .map(|c| format!("cli:{}", c.name))
            .collect()
    }
}

/// The refusals in a fixed order, one line per refusal: the same refusal can come from two
/// reads, and the order of `read_dir` depends on the file system.
fn sorted_unique(mut refused: Vec<String>) -> Vec<String> {
    refused.sort();
    refused.dedup();
    refused
}

/// The `.toml` files of the folder `dir` (without descending into subfolders), read by `parse`.
fn toml_cases<T>(
    root: &Path,
    dir: &str,
    refused: &mut Vec<String>,
    parse: impl Fn(&str, &str) -> Result<T>,
) -> Result<Vec<T>> {
    let names = match list(root, dir) {
        Ok(names) => names,
        Err(why) => {
            refused.push(format!("{dir}: {why}"));
            return Ok(Vec::new());
        }
    };
    let mut out = Vec::new();
    for file in names.iter().filter(|n| n.ends_with(".toml")) {
        let rel = format!("{dir}/{file}");
        match open(root, &rel) {
            // A subfolder or a named pipe called `x.toml` is not a case, but it is reported: it
            // is refused without being opened, like everything that is not read.
            Opened::Absent => {}
            Opened::Refused(why) => refused.push(format!("{rel}: {why}")),
            Opened::Text(text) => {
                let name = file.strip_suffix(".toml").unwrap_or(file);
                out.push(parse(name, &text).with_context(|| format!("reading {rel}"))?);
            }
        }
    }
    Ok(out)
}

/// The unit crates: `rust/*/rust-anything.json` of schema `bridge@1` whose root names this
/// repository. A manifest of another schema (`app-cases`, `app`) or one that names another
/// repository is ignored, and a manifest that is there but does not parse is ignored and listed
/// in `refused` with the reason: fewer cases read means more obligations without a case, the safe
/// side, and a unit left out for a broken manifest is not a unit that does not exist.
fn unit_crates(root: &Path, refused: &mut Vec<String>) -> Vec<UnitCrate> {
    let names = match list(root, "rust") {
        Ok(names) => names,
        Err(why) => {
            refused.push(format!("rust: {why}"));
            return Vec::new();
        }
    };
    names
        .into_iter()
        .filter_map(|name| unit_crate(root, &name, refused))
        .collect()
}

fn unit_crate(root: &Path, name: &str, refused: &mut Vec<String>) -> Option<UnitCrate> {
    let folder = format!("rust/{name}");
    if !root.join(&folder).is_dir() {
        return None;
    }
    if !stays_inside(root, &folder) {
        refused.push(format!("{folder}: a link that leaves the repository"));
        return None;
    }
    let manifest_path = format!("{folder}/{MANIFEST}");
    let text = match open(root, &manifest_path) {
        Opened::Text(text) => text,
        Opened::Absent => return None,
        Opened::Refused(why) => {
            refused.push(format!("{manifest_path}: {why}"));
            return None;
        }
    };
    let schema = match serde_json::from_str::<Value>(&text) {
        Ok(schema) => schema,
        // Not JSON at all: no schema to compare, so this is a manifest that could not be read
        // rather than one of another project.
        Err(e) => {
            refused.push(format!("{manifest_path}: {e}"));
            return None;
        }
    };
    if schema.get("schema").and_then(Value::as_str) != Some(SCHEMA) {
        return None;
    }
    let manifest = match Manifest::parse(&text, &root.join(&folder)) {
        Ok(manifest) => manifest,
        // The unit is left out (fewer cases read, the safe side), but a unit that is there and
        // rejected must not look like a unit that does not exist: the reason is kept. `#1832`
        // makes a manifest whose crate name is illegal fail here.
        Err(e) => {
            // The cause alone: `parse` puts the manifest's path in its context, and the line
            // already names it.
            refused.push(format!("{manifest_path}: {}", e.root_cause()));
            return None;
        }
    };
    // Compared canonical, not as spelled: Windows' `\\?\` prefix (which `canonicalize` adds)
    // would otherwise make a unit of this repository look like another one's.
    let here = root.canonical().ok()?;
    if manifest.root.canonical().ok()?.as_path() != here.as_path() {
        return None;
    }
    let cases_path = format!("{folder}/{CASES}");
    let cases = match open(root, &cases_path) {
        Opened::Text(text) => parse_cases(&text),
        Opened::Absent => Vec::new(),
        Opened::Refused(why) => {
            refused.push(format!("{cases_path}: {why}"));
            Vec::new()
        }
    };
    Some(UnitCrate {
        folder,
        manifest,
        cases,
    })
}

/// The lines of `cases.jsonl` that are JSON objects; the line number counts blank lines.
pub(crate) fn parse_cases(text: &str) -> Vec<UnitCase> {
    text.lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .filter_map(|(i, l)| {
            let value = crate::harness::parse_deep(l).ok()?;
            value.is_object().then_some(UnitCase { line: i + 1, value })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_count_blank_ones_and_skip_what_is_not_an_object() {
        let cases = parse_cases("{\"fn\":\"a\"}\n\nnot json\n[1]\n{\"fn\":\"b\"}\n");
        let lines: Vec<usize> = cases.iter().map(|c| c.line).collect();
        assert_eq!(lines, vec![1, 5]);
    }

    #[test]
    fn refusals_are_sorted_and_listed_once() {
        let out = sorted_unique(vec![
            "rust/b: x".to_string(),
            "rust/a: y".to_string(),
            "rust/b: x".to_string(),
            "rust/a: x".to_string(),
        ]);
        assert_eq!(out, ["rust/a: x", "rust/a: y", "rust/b: x"]);
    }

    fn scratch(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "rust-anything-sources-{}-{tag}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir.canonicalize().unwrap()
    }

    #[test]
    fn a_missing_file_is_absent_and_a_folder_is_not_a_regular_file() {
        let root = scratch("open");
        std::fs::create_dir_all(root.join("d")).unwrap();
        std::fs::write(root.join("f"), "x").unwrap();
        assert!(matches!(open(&root, "nope"), Opened::Absent));
        assert!(matches!(open(&root, "f"), Opened::Text(t) if t == "x"));
        assert!(matches!(open(&root, "d"), Opened::Refused(w) if w == "not a regular file"));
    }

    #[test]
    fn listing_a_missing_folder_gives_nothing_and_a_file_is_refused() {
        let root = scratch("list");
        std::fs::write(root.join("f"), "x").unwrap();
        assert_eq!(list(&root, "nope"), Ok(Vec::new()));
        assert_eq!(list(&root, "f"), Err("not a folder".to_string()));
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_with_an_entry_whose_name_is_not_utf8_is_refused_whole() {
        // Such an entry cannot be reopened by a relative path written as text, and `replay`
        // reads it: skipping it in silence would leave an expected file outside any examination.
        use std::os::unix::ffi::OsStrExt;
        let root = scratch("not-utf8");
        std::fs::create_dir_all(root.join("d")).unwrap();
        std::fs::write(root.join("d/ok.txt"), "x").unwrap();
        assert_eq!(list(&root, "d"), Ok(vec!["ok.txt".to_string()]));
        let odd = std::ffi::OsStr::from_bytes(b"\xff.txt");
        // A file system that refuses this name (APFS) cannot hold the case.
        if std::fs::write(root.join("d").join(odd), "x").is_err() {
            return;
        }
        let why = list(&root, "d").unwrap_err();
        assert!(why.contains("not UTF-8"), "{why}");
    }

    #[test]
    fn a_manifest_that_does_not_parse_is_left_out_with_its_reason() {
        // The unit is left out of the cases (fewer cases read, the safe side), but a unit that is
        // there and rejected must not read like a unit that does not exist.
        let root = scratch("bad-manifest");
        let manifest = r#"{"schema":"rust-anything/bridge@1","root":"../..","unit":"src/a.ts",
                           "kind":"napi","crate_name":"a","exports":[]}"#;
        std::fs::create_dir_all(root.join("rust/a")).unwrap();
        std::fs::write(root.join("rust/a/rust-anything.json"), manifest).unwrap();
        std::fs::create_dir_all(root.join("rust/bad")).unwrap();
        // A `crate_name` that is not a string: `Manifest::parse` refuses it, as it refuses a name
        // that is not legal (`#1832`).
        let broken = manifest.replace(r#""crate_name":"a""#, r#""crate_name":42"#);
        assert_ne!(broken, manifest);
        std::fs::write(root.join("rust/bad/rust-anything.json"), broken).unwrap();
        // Not JSON at all: no schema to tell another project's manifest by, so it is bad too.
        std::fs::create_dir_all(root.join("rust/garbage")).unwrap();
        std::fs::write(root.join("rust/garbage/rust-anything.json"), "= 1\n").unwrap();

        let sources = Sources::read(&root).unwrap();
        let folders: Vec<&str> = sources.units.iter().map(|u| u.folder.as_str()).collect();
        assert_eq!(folders, ["rust/a"], "{:#?}", sources.refused);
        let reasons: Vec<(&str, &str)> = sources
            .refused
            .iter()
            .map(|r| r.split_once(": ").unwrap())
            .collect();
        assert_eq!(reasons.len(), 2, "{:#?}", sources.refused);
        assert_eq!(reasons[0].0, "rust/bad/rust-anything.json");
        assert!(
            reasons[0].1.contains("expected a string"),
            "{}",
            reasons[0].1
        );
        assert_eq!(reasons[1].0, "rust/garbage/rust-anything.json");
        assert!(reasons[1].1.contains("expected value"), "{}", reasons[1].1);
    }

    #[test]
    fn cases_kept_where_the_registry_does_not_read_them_are_an_error() {
        // `replay` reads `spec/cases` when the repository is an application started with `new`
        // (`app::cases_dir`); the registry reads only `rust/app-cases`.
        let root = scratch("new-app");
        let cases = root.join(crate::spec::CASES);
        std::fs::create_dir_all(&cases).unwrap();
        std::fs::write(cases.join(app::CONFIG_FILE), "{}").unwrap();
        assert_ne!(app::cases_dir(&root), root.join(CASES_DIR));
        let err = match Sources::read(&root) {
            Ok(_) => panic!("cases the registry does not read were taken for no cases"),
            Err(e) => e.to_string(),
        };
        assert!(err.contains(crate::spec::CASES), "{err}");

        // As soon as `rust/app-cases` exists, `replay` reads that folder, and so does the registry.
        std::fs::create_dir_all(root.join(CASES_DIR)).unwrap();
        assert_eq!(app::cases_dir(&root), root.join(CASES_DIR));
        assert!(Sources::read(&root).is_ok());
    }
}
