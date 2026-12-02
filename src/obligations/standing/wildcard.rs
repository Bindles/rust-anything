//! Line wildcards: an expected file of a recorded case that holds a `...` line, which `replay`
//! reads as "any number of lines". Such a file does not say what the original writes; a port that
//! writes nothing more passes. The person who put it there must know, and say so in an ADR.
//!
//! The expected files examined are exactly the ones `replay` compares with `text_matches`, and
//! this module does not redo `replay`'s logic to find them: the list of fields
//! (`app::CLI_TEXT_FIELDS`, `http::HTTP_TEXT_FIELDS`), the source of each
//! (`app::expected_source`: the `.toml` key first, otherwise the file `<name>.<field>`;
//! `http::expected_file`), the `<name>.out` folder (`app::out_dir_name`) and the `binary` flag
//! are defined next to `replay`, which reads them too. Adding a field to these lists adds it
//! here.
//! - a CLI case: `stdout`, `stderr` and `effects`, and every file of `<name>.out/`, except a
//!   float file; when the `.toml` key exists it is the one that counts and the neighbouring file
//!   is not read, as in `replay`;
//! - an HTTP case: `<name>.body` and `<name>.effects` (headers are compared line by line, with no
//!   wildcard).
//!
//! A file marked `binary`, or whose lines are compared in any order (`unordered` in the
//! configuration), or that is not UTF-8, is compared without a wildcard.
//! `app::reads_line_wildcards` answers the first two cases, and the `...` word is defined next to
//! the comparator (`app::has_line_wildcard`): here they are only called.
//!
//! A CLI case that `app record` wrote (an entry in `rust-anything.cases.json`) reads its
//! wildcards only in the fields the recording made wild (`wild`): elsewhere a `...` line is text
//! the original printed, compared as written, and it does not block. A case with no entry
//! (written by hand, or from an older recording) reads them everywhere. `app::wild_in` answers
//! this, for `replay` as here. An HTTP case always reads them.
//!
//! Whatever is opened goes through the repository's file guard (`evidence::open`), and nothing
//! other than what `replay` reads is opened. A file that is not opened (a link that leaves the
//! repository, a named pipe) may hold a wildcard: that is a blocker in its own right, never a
//! silence, and it cannot be waived, since nothing says what would be waived. What `replay`
//! ignores (a `<name>.out` that is a plain file, or a link to a file) does not block.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use toml_edit::DocumentMut;

use crate::app::{self, CASES_DIR};
use crate::http::{self, HTTP_DIR};

use super::super::evidence::{Opened, OpenedBytes, Sources, list, open, open_bytes};
use super::super::stays_inside;
use super::fnv16;

/// The maximum depth of a `<name>.out` folder; beyond it, the folder is refused.
const MAX_DEPTH: usize = 32;

/// A blocker: an expected file with a wildcard, or a file that could not be opened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Found {
    /// `wildcard:<case>#<field>@<content hash>`, or `wildcard:unread:<path>`.
    pub id: String,
    /// `cli:<name>` or `http:<name>`; the path of a file that could not be tied to a case.
    pub case: String,
    pub field: String,
    /// Why the file is not opened, when that is the case.
    pub unread: Option<String>,
}

impl Found {
    fn wildcard(case: &str, field: &str, bytes: &[u8]) -> Self {
        Self {
            id: format!("wildcard:{case}#{field}@{}", fnv16(bytes)),
            case: case.to_string(),
            field: field.to_string(),
            unread: None,
        }
    }

    fn unread(case: &str, field: &str, path: &str, why: String) -> Self {
        Self {
            id: format!("wildcard:unread:{path}"),
            case: case.to_string(),
            field: field.to_string(),
            unread: Some(why),
        }
    }
}

/// What a reading of the cases needs to know about the recording's configuration: the same
/// `Normalizers` that `replay` builds, so the same answers to "is this order free?" and "is this
/// file a float file?". A configuration that is missing or does not build exempts nothing: it
/// only removes files from the examination.
struct Rules {
    norm: Option<app::Normalizers>,
    /// What `app record` kept of each CLI case (`rust-anything.cases.json`): the fields where
    /// `replay` reads its wildcards. A case with no entry reads them everywhere.
    recorded: BTreeMap<String, app::CaseEntry>,
}

impl Rules {
    fn new(root: &Path, sources: &Sources) -> Self {
        Self {
            norm: sources
                .config
                .as_ref()
                .and_then(|c| app::Normalizers::new(c).ok()),
            recorded: recorded(root),
        }
    }

    /// Does `replay` read `...` as a wildcard in this field of this CLI case? The answer is that
    /// of `app::wild_in`, which `replay` calls too.
    fn wild_in(&self, name: &str, field: &str) -> bool {
        app::wild_in(self.recorded.get(name), field)
    }

    fn unordered(&self, name: &str, field: &str) -> bool {
        self.norm.as_ref().is_some_and(|n| n.unordered(name, field))
    }

    fn is_float_file(&self, rel: &str) -> bool {
        self.norm
            .as_ref()
            .is_some_and(|n| n.float_file(Path::new(rel)).is_some())
    }
}

/// The expected files of the cases of `sources` that have a line wildcard, or that were not
/// opened, sorted by id. Without a readable configuration nothing is exempted from the search:
/// the configuration only removes files from the examination.
pub(super) fn scan(root: &Path, sources: &Sources) -> Vec<Found> {
    let rules = Rules::new(root, sources);
    let mut found: Vec<Found> = Vec::new();
    for case in &sources.cli {
        scan_cli(root, &rules, &case.name, &mut found);
    }
    for request in &sources.http {
        scan_http(root, &rules, &request.name, &mut found);
    }
    // A case `.toml` or a case folder that was not opened: its expected files are the ones
    // `replay` would read.
    for refused in &sources.refused {
        let (path, why) = refused.split_once(": ").unwrap_or((refused, "not opened"));
        if path == CASES_DIR || path.starts_with(&format!("{CASES_DIR}/")) {
            found.push(Found::unread(path, "case", path, why.to_string()));
        }
    }
    found.sort_by(|a, b| a.id.cmp(&b.id));
    found.dedup();
    found
}

fn scan_cli(root: &Path, rules: &Rules, name: &str, found: &mut Vec<Found>) {
    let case = format!("cli:{name}");
    let base = format!("{CASES_DIR}/{name}");
    let toml = format!("{base}.toml");
    let text = match open(root, &toml) {
        Opened::Text(text) => text,
        Opened::Refused(why) => {
            found.push(Found::unread(&case, "case", &toml, why));
            return;
        }
        // The case vanished between two reads: it will not replay either.
        Opened::Absent => return,
    };
    let doc: DocumentMut = match text.parse() {
        Ok(doc) => doc,
        Err(e) => {
            found.push(Found::unread(
                &case,
                "case",
                &toml,
                format!("does not parse: {e}"),
            ));
            return;
        }
    };
    let binary = app::case_is_binary(&doc);
    for field in app::CLI_TEXT_FIELDS {
        if !applies(rules, binary, name, field) || !rules.wild_in(name, field) {
            continue;
        }
        match app::expected_source(&doc, name, field) {
            app::ExpectedSource::Inline(text) => examine(&case, field, text.as_bytes(), found),
            app::ExpectedSource::File(file) => {
                examine_file(root, &case, field, &format!("{CASES_DIR}/{file}"), found);
            }
        }
    }
    scan_out(root, rules, name, &case, found);
}

fn scan_http(root: &Path, rules: &Rules, name: &str, found: &mut Vec<Found>) {
    let case = format!("http:{name}");
    let dir = format!("{CASES_DIR}/{HTTP_DIR}");
    let toml = format!("{dir}/{name}.toml");
    let text = match open(root, &toml) {
        Opened::Text(text) => text,
        Opened::Refused(why) => {
            found.push(Found::unread(&case, "case", &toml, why));
            return;
        }
        Opened::Absent => return,
    };
    let doc: DocumentMut = match text.parse() {
        Ok(doc) => doc,
        Err(e) => {
            found.push(Found::unread(
                &case,
                "case",
                &toml,
                format!("does not parse: {e}"),
            ));
            return;
        }
    };
    for (field, binary_applies) in http::HTTP_TEXT_FIELDS {
        // The effects of an HTTP case are compared as text, even in a case marked binary.
        let binary = binary_applies && http::response_is_binary(&doc);
        if applies(rules, binary, name, field) {
            let file = format!("{dir}/{}", http::expected_file(name, field));
            examine_file(root, &case, field, &file, found);
        }
    }
}

/// The entries of `rust-anything.cases.json`, read under the repository's file guard and with
/// `replay`'s reader (`CaseMeta::parse`). A file that is missing, refused or unreadable gives no
/// entry: every case then reads its wildcards everywhere, which removes nothing from the
/// examination (and `replay` stops by itself on a file it cannot read).
fn recorded(root: &Path) -> BTreeMap<String, app::CaseEntry> {
    match open(root, &format!("{CASES_DIR}/{}", app::META_FILE)) {
        Opened::Text(text) => app::CaseMeta::parse(&text)
            .map(|meta| meta.cases)
            .unwrap_or_default(),
        Opened::Refused(_) | Opened::Absent => BTreeMap::new(),
    }
}

/// Will `compare` read the wildcard in this field of the case `name`, given `binary` and
/// `unordered`? For a CLI case, `Rules::wild_in` also says whether `app record` made wildcards
/// of this field.
fn applies(rules: &Rules, binary: bool, name: &str, field: &str) -> bool {
    app::reads_line_wildcards(binary, rules.unordered(name, field))
}

/// The files of `<name>.out/`: `replay` compares them as text (never `binary`), except those the
/// configuration declares as float files. It does not follow a link inside this folder, and it
/// reads `<name>.out` only if it is a folder (`is_dir`, a link to a folder counts): a plain file,
/// a link to a file or a broken link is not read by `replay`, so it does not block. A link that
/// leaves the repository stays refused, whatever its target: nothing says what would be waived.
fn scan_out(root: &Path, rules: &Rules, name: &str, case: &str, found: &mut Vec<Found>) {
    let dir = format!("{CASES_DIR}/{}", app::out_dir_name(name));
    match std::fs::symlink_metadata(root.join(&dir)) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return,
        Err(e) => {
            found.push(Found::unread(
                case,
                "out",
                &dir,
                format!("could not be examined: {e}"),
            ));
            return;
        }
        Ok(_) if !stays_inside(root, &dir) => {
            found.push(Found::unread(
                case,
                "out",
                &dir,
                "a link that leaves the repository".to_string(),
            ));
            return;
        }
        Ok(_) if !root.join(&dir).is_dir() => return,
        Ok(_) => {}
    }
    let mut files = Vec::new();
    walk(root, &dir, 0, &mut files, &mut |path, why| {
        found.push(Found::unread(case, "out", path, why));
    });
    for rel in files {
        let inside = rel.strip_prefix(&format!("{dir}/")).unwrap_or(&rel);
        // The field name is the one `replay` gives the file: its path in the folder, written
        // the way the machine writes paths.
        let field = app::file_field(&inside.split('/').collect::<PathBuf>());
        if rules.is_float_file(inside)
            || !applies(rules, false, name, &field)
            || !rules.wild_in(name, &field)
        {
            continue;
        }
        examine_file(root, case, &format!("out/{inside}"), &rel, found);
    }
}

/// The plain files under `dir`, in a fixed order. A folder that does not resolve under the root,
/// or that is too deep, is refused; a link in the folder is not followed, as in `replay`.
fn walk(
    root: &Path,
    dir: &str,
    depth: usize,
    files: &mut Vec<String>,
    refuse: &mut impl FnMut(&str, String),
) {
    if depth > MAX_DEPTH {
        refuse(dir, "too deep to be a folder of written files".to_string());
        return;
    }
    let names = match list(root, dir) {
        Ok(names) => names,
        Err(why) => return refuse(dir, why),
    };
    for entry in names {
        let rel = format!("{dir}/{entry}");
        match std::fs::symlink_metadata(root.join(&rel)).map(|m| m.file_type()) {
            Ok(kind) if kind.is_dir() => walk(root, &rel, depth + 1, files, refuse),
            Ok(kind) if kind.is_file() => files.push(rel),
            _ => {}
        }
    }
}

fn examine_file(root: &Path, case: &str, field: &str, rel: &str, found: &mut Vec<Found>) {
    match open_bytes(root, rel) {
        OpenedBytes::Absent => {}
        OpenedBytes::Refused(why) => found.push(Found::unread(case, field, rel, why)),
        OpenedBytes::Bytes(bytes) => examine(case, field, &bytes, found),
    }
}

/// The expected content of a field: a line wildcard in UTF-8 is an item; what is not UTF-8 is
/// compared by bytes.
fn examine(case: &str, field: &str, bytes: &[u8], found: &mut Vec<Found>) {
    if let Ok(text) = std::str::from_utf8(bytes)
        && app::has_line_wildcard(text)
    {
        found.push(Found::wildcard(case, field, bytes));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "rust-anything-wildcard-{}-{tag}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir.canonicalize().unwrap()
    }

    fn write(root: &Path, rel: &str, text: &str) {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    const CASE: &str = "args = [\"run\"]\n";

    #[test]
    fn a_wildcard_in_each_compared_file_is_found_and_nowhere_else() {
        let root = scratch("fields");
        write(&root, "rust/app-cases/a.toml", CASE);
        write(&root, "rust/app-cases/a.stdout", "x\n...\ny\n");
        write(&root, "rust/app-cases/a.stderr", "plain\n");
        write(&root, "rust/app-cases/a.effects", "...\n");
        write(&root, "rust/app-cases/a.out/sub/f.txt", "a\n...\n");
        write(
            &root,
            "rust/app-cases/a.out/ok.txt",
            "no wildcard here ...\n",
        );
        write(&root, "rust/app-cases/a.in/in.txt", "...\n");
        write(&root, "rust/app-cases/a.stdin", "...\n");
        let sources = Sources::read(&root).unwrap();
        let found = scan(&root, &sources);
        let fields: Vec<&str> = found.iter().map(|f| f.field.as_str()).collect();
        assert_eq!(fields, ["effects", "out/sub/f.txt", "stdout"], "{found:?}");
        assert!(
            found
                .iter()
                .all(|f| f.case == "cli:a" && f.unread.is_none())
        );
        assert!(found[2].id.starts_with("wildcard:cli:a#stdout@"));
        assert_eq!(found[2].id.len(), "wildcard:cli:a#stdout@".len() + 16);
    }

    #[test]
    fn an_inline_expected_output_counts_and_the_key_wins_over_the_file() {
        let root = scratch("inline");
        write(
            &root,
            "rust/app-cases/a.toml",
            "args = [\"run\"]\nstdout = \"a\\n...\\n\"\n",
        );
        write(&root, "rust/app-cases/a.stdout", "nothing special\n");
        let sources = Sources::read(&root).unwrap();
        let found = scan(&root, &sources);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].field, "stdout");
        // The id follows the content `replay` compares: the text of the key.
        assert_eq!(
            found[0].id,
            Found::wildcard("cli:a", "stdout", b"a\n...\n").id
        );
    }

    #[test]
    fn a_recorded_case_reads_the_wildcard_only_where_the_recording_made_it() {
        // In a case that `app record` wrote, `replay` reads `...` as a wildcard only in the
        // fields of its `wild` list; elsewhere it is the original's text, compared as written.
        let root = scratch("recorded");
        for name in ["hand", "rec"] {
            write(&root, &format!("rust/app-cases/{name}.toml"), CASE);
            write(&root, &format!("rust/app-cases/{name}.stdout"), "x\n...\n");
            write(&root, &format!("rust/app-cases/{name}.stderr"), "...\n");
            write(&root, &format!("rust/app-cases/{name}.out/a.txt"), "...\n");
            write(
                &root,
                &format!("rust/app-cases/{name}.out/sub/b.txt"),
                "...\n",
            );
        }
        let nested = app::file_field(&["sub", "b.txt"].iter().collect::<PathBuf>());
        let meta = serde_json::json!({
            "schema": "rust-anything-cases/1",
            "cases": {"rec": {"digest": "0", "wild": ["stderr", nested]}},
        });
        let meta_file = format!("rust/app-cases/{}", app::META_FILE);
        write(&root, &meta_file, &meta.to_string());
        let fields = |root: &Path| -> Vec<String> {
            let sources = Sources::read(root).unwrap();
            let mut fields: Vec<String> = scan(root, &sources)
                .iter()
                .map(|f| format!("{}#{}", f.case, f.field))
                .collect();
            fields.sort();
            fields
        };
        let everywhere = |name: &str| {
            ["out/a.txt", "out/sub/b.txt", "stderr", "stdout"].map(|f| format!("cli:{name}#{f}"))
        };
        let mut expected = everywhere("hand").to_vec();
        expected.extend(["cli:rec#out/sub/b.txt", "cli:rec#stderr"].map(String::from));
        assert_eq!(fields(&root), expected);

        // An entry with an empty `wild` list: the case reads no wildcard.
        write(
            &root,
            &meta_file,
            r#"{"cases":{"rec":{"digest":"0"},"hand":{"digest":"0","wild":[]}}}"#,
        );
        assert_eq!(fields(&root), Vec::<String>::new());

        // An entries file that cannot be read removes nothing from the examination.
        write(&root, &meta_file, "{ not json");
        let mut all = everywhere("hand").to_vec();
        all.extend(everywhere("rec"));
        assert_eq!(fields(&root), all);
    }

    #[cfg(unix)]
    #[test]
    fn entries_behind_a_link_that_leaves_the_repository_exempt_nothing() {
        // `rust-anything.cases.json` linked outside the repository is not opened: its entries
        // remove no field from the examination.
        let root = scratch("recorded-link");
        let outside = scratch("recorded-link-outside");
        write(&root, "rust/app-cases/a.toml", CASE);
        write(&root, "rust/app-cases/a.stdout", "...\n");
        write(
            &outside,
            "cases.json",
            r#"{"cases":{"a":{"digest":"0","wild":[]}}}"#,
        );
        std::os::unix::fs::symlink(
            outside.join("cases.json"),
            root.join("rust/app-cases").join(app::META_FILE),
        )
        .unwrap();
        let sources = Sources::read(&root).unwrap();
        let found = scan(&root, &sources);
        assert!(
            found
                .iter()
                .any(|f| f.case == "cli:a" && f.field == "stdout" && f.unread.is_none()),
            "{found:?}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_written_file_whose_name_is_not_utf8_blocks_instead_of_being_skipped() {
        // `replay` reads this file and would read the wildcard in it; its name cannot be written
        // in a text path, so the whole folder is an unopened item.
        use std::os::unix::ffi::OsStrExt;
        let root = scratch("not-utf8");
        write(&root, "rust/app-cases/a.toml", CASE);
        write(&root, "rust/app-cases/a.out/ok.txt", "plain\n");
        let odd = std::ffi::OsStr::from_bytes(b"\xff.txt");
        // A file system that refuses this name (APFS) cannot hold the case.
        if std::fs::write(root.join("rust/app-cases/a.out").join(odd), "...\n").is_err() {
            return;
        }
        let found = scan(&root, &Sources::read(&root).unwrap());
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].id, "wildcard:unread:rust/app-cases/a.out");
        assert!(found[0].unread.is_some());
    }

    #[test]
    fn binary_unordered_and_float_files_are_not_read_as_wildcards() {
        let root = scratch("exempt");
        write(
            &root,
            "rust/app-cases/rust-anything.json",
            r#"{"schema":"rust-anything/app@1","name":"app","run":["app"],"unordered":{"u":["stdout","file o.txt"]},"float_files":{"f.bin":"f64le"}}"#,
        );
        write(
            &root,
            "rust/app-cases/b.toml",
            "args = [\"x\"]\nbinary = true\n",
        );
        write(&root, "rust/app-cases/b.stdout", "...\n");
        write(&root, "rust/app-cases/b.stderr", "...\n");
        write(&root, "rust/app-cases/u.toml", CASE);
        write(&root, "rust/app-cases/u.stdout", "...\n");
        write(&root, "rust/app-cases/u.stderr", "...\n");
        write(&root, "rust/app-cases/u.out/o.txt", "...\n");
        write(&root, "rust/app-cases/u.out/f.bin", "...\n");
        let sources = Sources::read(&root).unwrap();
        assert!(sources.config.is_some(), "the configuration must read");
        let found = scan(&root, &sources);
        let got: Vec<(String, String)> = found
            .iter()
            .map(|f| (f.case.clone(), f.field.clone()))
            .collect();
        // `b` is binary: its streams are bytes, but its `.out` files would not be (it has none
        // here). `u` keeps its stderr; its stdout and `o.txt` are unordered and `f.bin` is a
        // float file.
        assert_eq!(
            got,
            [("cli:u".to_string(), "stderr".to_string())],
            "{found:?}"
        );
    }

    #[test]
    fn a_file_that_is_not_utf8_is_compared_as_bytes() {
        let root = scratch("bytes");
        write(&root, "rust/app-cases/a.toml", CASE);
        std::fs::write(root.join("rust/app-cases/a.stdout"), b"\xff\xfe\n...\n").unwrap();
        let sources = Sources::read(&root).unwrap();
        assert!(scan(&root, &sources).is_empty());
    }

    #[test]
    fn http_bodies_and_effects_are_read_and_a_binary_body_is_not() {
        let root = scratch("http");
        let req = "[request]\nmethod = \"GET\"\npath = \"/a\"\n[response]\nstatus = 200\n";
        write(&root, "rust/app-cases/http/a.toml", req);
        write(&root, "rust/app-cases/http/a.body", "x\n...\n");
        write(&root, "rust/app-cases/http/a.effects", "...\n");
        write(
            &root,
            "rust/app-cases/http/b.toml",
            &format!("{req}binary = true\n"),
        );
        write(&root, "rust/app-cases/http/b.body", "...\n");
        write(&root, "rust/app-cases/http/b.effects", "plain\n");
        let sources = Sources::read(&root).unwrap();
        let found = scan(&root, &sources);
        let got: Vec<(&str, &str)> = found
            .iter()
            .map(|f| (f.case.as_str(), f.field.as_str()))
            .collect();
        assert_eq!(
            got,
            [("http:a", "body"), ("http:a", "effects")],
            "{found:?}"
        );
    }

    #[test]
    fn effects_written_in_the_case_toml_are_swept_and_the_key_wins_over_the_file() {
        // Reproduction of the finding: `replay` reads `effects` in the case `.toml`, and does not
        // open the neighbouring file when the key exists.
        let root = scratch("effects-key");
        write(
            &root,
            "rust/app-cases/c1.toml",
            "args = [\"build\"]\neffects = \"a\\n...\\nb\\n\"\n",
        );
        let sources = Sources::read(&root).unwrap();
        let found = scan(&root, &sources);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].field, "effects");
        assert_eq!(
            found[0].id,
            Found::wildcard("cli:c1", "effects", b"a\n...\nb\n").id
        );
        // A key with a wildcard and a file without one: `replay` reads the key.
        write(&root, "rust/app-cases/c1.effects", "plain\n");
        let found = scan(&root, &Sources::read(&root).unwrap());
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].field, "effects");
        // A key without a wildcard and a file with one: `replay` does not read the file.
        write(
            &root,
            "rust/app-cases/c1.toml",
            "args = [\"build\"]\neffects = \"plain\\n\"\n",
        );
        write(&root, "rust/app-cases/c1.effects", "a\n...\nb\n");
        let found = scan(&root, &Sources::read(&root).unwrap());
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn every_field_replay_compares_with_the_wildcard_is_swept() {
        // The shared lists (`app::CLI_TEXT_FIELDS`, `http::HTTP_TEXT_FIELDS`) are what `replay`
        // compares: a field added to them that the sweep does not read fails here.
        for field in app::CLI_TEXT_FIELDS {
            let inline = scratch(&format!("every-cli-key-{field}"));
            write(
                &inline,
                "rust/app-cases/a.toml",
                &format!("args = [\"x\"]\n{field} = \"l\\n...\\n\"\n"),
            );
            let found = scan(&inline, &Sources::read(&inline).unwrap());
            let got: Vec<&str> = found.iter().map(|f| f.field.as_str()).collect();
            assert_eq!(got, [field], "the key `{field}` of a CLI case: {found:?}");

            let file = scratch(&format!("every-cli-file-{field}"));
            write(&file, "rust/app-cases/a.toml", CASE);
            write(&file, &format!("rust/app-cases/a.{field}"), "l\n...\n");
            let found = scan(&file, &Sources::read(&file).unwrap());
            let got: Vec<&str> = found.iter().map(|f| f.field.as_str()).collect();
            assert_eq!(got, [field], "the file `{field}` of a CLI case: {found:?}");
        }
        let req = "[request]\nmethod = \"GET\"\npath = \"/a\"\n[response]\nstatus = 200\n";
        for (field, _) in http::HTTP_TEXT_FIELDS {
            let root = scratch(&format!("every-http-{field}"));
            write(&root, "rust/app-cases/http/a.toml", req);
            write(
                &root,
                &format!("rust/app-cases/http/{}", http::expected_file("a", field)),
                "l\n...\n",
            );
            let found = scan(&root, &Sources::read(&root).unwrap());
            let got: Vec<&str> = found.iter().map(|f| f.field.as_str()).collect();
            assert_eq!(
                got,
                [field],
                "the file of `{field}` of an HTTP case: {found:?}"
            );
        }
    }

    #[test]
    fn an_out_that_replay_does_not_read_does_not_block_and_a_link_out_still_does() {
        let root = scratch("out-kinds");
        write(&root, "rust/app-cases/a.toml", CASE);
        // A plain file in place of the folder: `replay` ignores it.
        write(&root, "rust/app-cases/a.out", "...\n");
        let found = scan(&root, &Sources::read(&root).unwrap());
        assert!(found.is_empty(), "{found:?}");
    }

    #[cfg(unix)]
    #[test]
    fn an_out_link_to_a_file_inside_is_ignored_to_a_folder_inside_is_read_and_outside_is_refused() {
        let root = scratch("out-links");
        write(&root, "rust/app-cases/a.toml", CASE);
        write(&root, "rust/app-cases/target.txt", "...\n");
        std::os::unix::fs::symlink(
            root.join("rust/app-cases/target.txt"),
            root.join("rust/app-cases/a.out"),
        )
        .unwrap();
        let found = scan(&root, &Sources::read(&root).unwrap());
        assert!(found.is_empty(), "a link to a file: {found:?}");

        // A broken link: `replay` finds no folder.
        std::fs::remove_file(root.join("rust/app-cases/a.out")).unwrap();
        std::os::unix::fs::symlink(root.join("nowhere"), root.join("rust/app-cases/a.out"))
            .unwrap();
        let found = scan(&root, &Sources::read(&root).unwrap());
        assert!(found.is_empty(), "a broken link: {found:?}");

        // A link to a folder of the repository: `replay` reads it.
        std::fs::remove_file(root.join("rust/app-cases/a.out")).unwrap();
        write(&root, "rust/elsewhere/f.txt", "x\n...\n");
        std::os::unix::fs::symlink(
            root.join("rust/elsewhere"),
            root.join("rust/app-cases/a.out"),
        )
        .unwrap();
        let found = scan(&root, &Sources::read(&root).unwrap());
        let got: Vec<&str> = found.iter().map(|f| f.field.as_str()).collect();
        assert_eq!(got, ["out/f.txt"], "{found:?}");

        // A link to a folder or a file outside the repository: refused, never read.
        let outside = scratch("out-links-outside");
        write(&outside, "f.txt", "...\n");
        for target in [outside.clone(), outside.join("f.txt")] {
            std::fs::remove_file(root.join("rust/app-cases/a.out")).unwrap();
            std::os::unix::fs::symlink(&target, root.join("rust/app-cases/a.out")).unwrap();
            let found = scan(&root, &Sources::read(&root).unwrap());
            assert_eq!(found.len(), 1, "{target:?}: {found:?}");
            assert_eq!(found[0].id, "wildcard:unread:rust/app-cases/a.out");
            assert_eq!(
                found[0].unread.as_deref(),
                Some("a link that leaves the repository")
            );
        }
    }

    #[test]
    fn the_identifier_follows_the_content() {
        let a = Found::wildcard("cli:a", "stdout", b"x\n...\n");
        let b = Found::wildcard("cli:a", "stdout", b"x\n...\nmore\n");
        assert_ne!(a.id, b.id);
        assert_eq!(a.id, Found::wildcard("cli:a", "stdout", b"x\n...\n").id);
    }

    #[cfg(unix)]
    #[test]
    fn an_expected_file_that_is_a_link_out_of_the_repository_is_an_unread_item() {
        let root = scratch("link");
        let outside = scratch("link-outside");
        write(&outside, "secret.txt", "...\n");
        write(&root, "rust/app-cases/a.toml", CASE);
        std::os::unix::fs::symlink(
            outside.join("secret.txt"),
            root.join("rust/app-cases/a.stdout"),
        )
        .unwrap();
        let sources = Sources::read(&root).unwrap();
        let found = scan(&root, &sources);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].id, "wildcard:unread:rust/app-cases/a.stdout");
        assert_eq!(
            found[0].unread.as_deref(),
            Some("a link that leaves the repository")
        );
    }
}
