//! Error paths: where the original fails (`throw`, `raise`, an `error` result), whether a
//! recorded case reaches each of them, and whether the port panics where the original failed
//! politely.

use std::collections::BTreeSet;
use std::ops::Range;
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

use crate::bridge::{Manifest, snake_case};
use crate::gate::Check;
use crate::lang::Lang;

/// The marker that allows a panic in `port.rs`: the original treats that state as impossible too.
pub const INFALLIBLE: &str = "INFALLIBLE:";
const PANICS: [&str; 5] = [
    ".unwrap()",
    ".expect(",
    "panic!(",
    "unreachable!(",
    "todo!(",
];
/// How many functions the `error cases` detail names before "and N more".
const ERROR_CASES_LISTED: usize = 3;

/// An export whose original fails on some input, and where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Raise {
    pub export: String,
    pub site: String,
}

/// A panic in `port.rs`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Panic {
    pub function: String,
    pub line: usize,
    pub what: &'static str,
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

fn is_comment(lang: Lang, line: &str) -> bool {
    let t = line.trim_start();
    let comments = comments(lang);
    comments.line.iter().any(|prefix| t.starts_with(prefix))
        || comments.block.is_some_and(|(open, _)| t.starts_with(open))
        // The middle line of a block comment, which starts with `*` in every language that has one.
        || t.starts_with('*')
}

/// Whether the block comment of `lang` opens at the start of `line`: such a line is a comment of
/// its own, but it also decides what the lines below it are, so [`body`] reads it rather than
/// skipping it.
fn opens_block(lang: Lang, line: &str) -> bool {
    let t = line.trim_start();
    comments(lang)
        .block
        .is_some_and(|(open, _)| t.starts_with(open))
}

/// How many more brackets a Python line opens than it closes, outside strings and comments.
/// `open` is the triple-quoted string the line starts in, and the one it leaves open.
fn brackets(line: &str, open: &mut Option<&'static str>) -> i32 {
    let chars: Vec<char> = line.chars().collect();
    let at = |k: usize, quote: &str| {
        quote
            .chars()
            .enumerate()
            .all(|(j, q)| chars.get(k + j) == Some(&q))
    };
    let mut depth = 0;
    let mut escaped = false;
    let mut k = 0;
    while k < chars.len() {
        let c = chars[k];
        match *open {
            Some(_) if escaped => escaped = false,
            Some(_) if c == '\\' => escaped = true,
            Some(q) if at(k, q) => {
                *open = None;
                k += q.len();
                continue;
            }
            Some(_) => {}
            None if at(k, "\"\"\"") || at(k, "'''") => {
                *open = Some(if c == '"' { "\"\"\"" } else { "'''" });
                k += 3;
                continue;
            }
            None if c == '"' => *open = Some("\""),
            None if c == '\'' => *open = Some("'"),
            None if c == '#' => break,
            None if matches!(c, '(' | '[' | '{') => depth += 1,
            None if matches!(c, ')' | ']' | '}') => depth -= 1,
            None => {}
        }
        k += 1;
    }
    if matches!(*open, Some("\"" | "'")) {
        *open = None;
    }
    depth
}

/// The lines of the definition that starts at `start`.
fn body(lang: Lang, lines: &[&str], start: usize) -> Range<usize> {
    let Some(first) = lines.get(start) else {
        return start..start;
    };
    match lang {
        Lang::Python => {
            let base = indent(first);
            let mut end = start + 1;
            let mut open = None;
            let mut depth = brackets(first, &mut open);
            while end < lines.len() && (depth > 0 || open.is_some()) {
                depth += brackets(lines[end], &mut open);
                end += 1;
            }
            while end < lines.len() && (lines[end].trim().is_empty() || indent(lines[end]) > base) {
                end += 1;
            }
            start..end
        }
        Lang::Ruby => {
            let base = indent(first);
            let end = (start + 1..lines.len())
                .find(|&i| lines[i].trim() == "end" && indent(lines[i]) == base)
                .map_or(lines.len(), |i| i + 1);
            start..end
        }
        _ => {
            let mut depth = 0i32;
            let mut opened = false;
            let mut scan = Scanner::new(lang);
            for (i, line) in lines.iter().enumerate().skip(start) {
                // A comment line hides its braces, and `Scanner` blanks them anyway: skip it so a
                // body that starts inside a block comment does not read a `*` line as code. The
                // line that *opens* the block is read, because it is what tells the scanner the
                // lines below it are comment too.
                if !scan.inside() && is_comment(lang, line) && !opens_block(lang, line) {
                    continue;
                }
                for c in scan.line(line, true).chars() {
                    if c == '{' {
                        depth += 1;
                        opened = true;
                    } else if c == '}' {
                        depth -= 1;
                    }
                }
                if opened && depth <= 0 {
                    return start..i + 1;
                }
                if !opened && i > start + 10 {
                    break;
                }
            }
            start..(start + 1).min(lines.len())
        }
    }
}

/// How a language comments code out: the prefixes that comment out the rest of their line, and the
/// opener and closer of a block comment, when it has one. One closed set, so a language added to
/// [`Lang`] has to say which it is, and [`is_comment`] and [`Scanner`] read the same answer.
struct Comments {
    /// Prefixes that comment out the rest of their line; PHP takes both `#` and `//`.
    line: &'static [&'static str],
    /// Whether one of `line` comments its line out from wherever it sits. Ruby's `%w[...]` and
    /// `/.../` hold a `#` that [`Scanner`] cannot see, so Ruby reads `#` at the start of a line
    /// only, which is where the language writes it and where `is_comment` already read it.
    line_anywhere: bool,
    block: Option<(&'static str, &'static str)>,
}

fn comments(lang: Lang) -> Comments {
    match lang {
        // Python has no block comment: a docstring is a string.
        Lang::Python => Comments {
            line: &["#"],
            line_anywhere: true,
            block: None,
        },
        // `=begin` ... `=end`, which Ruby writes alone on their line.
        Lang::Ruby => Comments {
            line: &["#"],
            line_anywhere: false,
            block: Some(("=begin", "=end")),
        },
        // `<#` ... `#>`, which can sit anywhere on the line.
        Lang::Powershell => Comments {
            line: &["#"],
            line_anywhere: true,
            block: Some(("<#", "#>")),
        },
        Lang::Php => Comments {
            line: &["#", "//"],
            line_anywhere: true,
            block: Some(("/*", "*/")),
        },
        Lang::Ts | Lang::Go | Lang::C | Lang::Java | Lang::Kotlin | Lang::Csharp | Lang::Swift => {
            Comments {
                line: &["//"],
                line_anywhere: true,
                block: Some(("/*", "*/")),
            }
        }
    }
}

struct Scanner {
    in_comment: bool,
    in_string: Option<char>,
    /// How the file being read comments its code, so a marker inside a line comment opens nothing.
    comments: Comments,
}

impl Scanner {
    fn new(lang: Lang) -> Scanner {
        Scanner {
            in_comment: false,
            in_string: None,
            comments: comments(lang),
        }
    }

    fn inside(&self) -> bool {
        self.in_comment || self.in_string.is_some()
    }

    fn line(&mut self, line: &str, blank_strings: bool) -> String {
        let chars: Vec<char> = line.chars().collect();
        let at = |k: usize, token: &str| {
            token
                .chars()
                .enumerate()
                .all(|(i, t)| chars.get(k + i) == Some(&t))
        };
        // Where the code starts: the only place a language whose quoting this scanner cannot see
        // (Ruby) is trusted to have a line comment.
        let start = chars
            .iter()
            .position(|c| !c.is_whitespace())
            .unwrap_or(chars.len());
        let mut out = String::new();
        let mut escaped = false;
        let mut k = 0;
        while k < chars.len() {
            if self.in_comment {
                match self.comments.block {
                    Some((_, close)) if at(k, close) => {
                        self.in_comment = false;
                        k += close.chars().count();
                        // A comment reads as a space, so the code around it does not join up.
                        out.push(' ');
                    }
                    _ => k += 1,
                }
                continue;
            }
            if self.in_string.is_none() {
                if let Some((open, _)) = self.comments.block
                    && at(k, open)
                {
                    self.in_comment = true;
                    k += open.chars().count();
                    continue;
                }
                // A line comment takes the rest of its line, so a `/*` after the `#` PHP comments
                // with opens no block comment that would swallow the rest of the file.
                let trusted = self.comments.line_anywhere || k == start;
                if trusted && self.comments.line.iter().any(|prefix| at(k, prefix)) {
                    break;
                }
            }
            let c = chars[k];
            k += 1;
            let was_in_string = self.in_string.is_some();
            match self.in_string {
                Some(_) if escaped => escaped = false,
                Some(_) if c == '\\' => escaped = true,
                Some(q) if c == q => self.in_string = None,
                Some(_) => {}
                None if matches!(c, '"' | '\'' | '`') => self.in_string = Some(c),
                None => {}
            }
            let hidden = blank_strings && was_in_string && self.in_string.is_some();
            out.push(if hidden { ' ' } else { c });
        }
        if self.in_string != Some('`') {
            self.in_string = None;
        }
        out
    }
}

/// `lines` without their comments (strings kept), for the languages that have a block comment of
/// their own: a `throw` or `raise` inside one is not a line where the function fails. A language
/// with none keeps its lines as they are: [`Scanner`] reads the C family's quoting, which a
/// language it does not scan would lose (Python's triple quotes) for no block comment to find.
fn outside_block_comments(lang: Lang, lines: &[&str]) -> Vec<String> {
    if comments(lang).block.is_none() {
        return lines.iter().map(|l| (*l).to_string()).collect();
    }
    let mut scan = Scanner::new(lang);
    lines.iter().map(|line| scan.line(line, false)).collect()
}

/// Keyword that raises an error (`throw`, `raise`), compiled once.
static THROW: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bthrow\b").expect("valid regex"));
static RAISE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\braise\b").expect("valid regex"));
/// A Go signature that ends with an `error` result.
static GO_RETURNS_ERROR: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\)\s*(?:\([^)]*\berror\s*\)|error)\s*$").expect("valid regex"));
static GO_ERROR_SITE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"errors\.New|fmt\.Errorf|return [^\n]*\berr\b").expect("valid regex")
});

/// Whether `lang` has a notion of raising an error that `raises` can read (C has none).
pub fn reads_raises(lang: Lang) -> bool {
    lang != Lang::C
}

/// Every line, inside `range`, where the function fails on purpose, in source order. `code` is
/// `outside_block_comments(lang, lines)`: it depends on the file alone, so a caller that asks about
/// many functions of one file computes it once.
fn raise_lines(lang: Lang, code: &[String], range: Range<usize>) -> Vec<usize> {
    if range.is_empty() {
        return Vec::new();
    }
    let find_all = |re: &Regex| -> Vec<usize> {
        range
            .clone()
            .filter(|&i| !is_comment(lang, &code[i]) && re.is_match(&code[i]))
            .collect()
    };
    match lang {
        Lang::Ts
        | Lang::Java
        | Lang::Kotlin
        | Lang::Php
        | Lang::Csharp
        | Lang::Powershell
        | Lang::Swift => find_all(&THROW),
        Lang::Python | Lang::Ruby => find_all(&RAISE),
        Lang::Go => {
            let open = range
                .clone()
                .find(|&i| code[i].contains('{'))
                .unwrap_or(range.start);
            let signature: String = code[range.start..=open.min(code.len() - 1)].join(" ");
            let head = signature.split('{').next().unwrap_or_default();
            if !GO_RETURNS_ERROR.is_match(head.trim_end()) {
                return Vec::new();
            }
            let sites = find_all(&GO_ERROR_SITE);
            if sites.is_empty() {
                vec![range.start]
            } else {
                sites
            }
        }
        Lang::C => Vec::new(),
    }
}

/// The first line, inside `range`, where the function fails on purpose.
fn raise_line(lang: Lang, code: &[String], range: Range<usize>) -> Option<usize> {
    raise_lines(lang, code, range).into_iter().next()
}

/// A place where an export fails on purpose.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RaiseSite {
    pub export: String,
    pub file: String,
    pub line: u32,
    /// The source line, without its indentation.
    pub text: String,
}

/// Resolve an export's 0-based start line in `lines` (stripped of `enable` blocks).
/// Uses the real AST export declarations (`parsed`) so both original-coordinate manifests
/// and legacy manifests created from an enabled file (`line == orig_line + shift`) resolve
/// accurately without string-matching comments, recursive calls, or re-exports.
fn resolve_export_start(parsed: &[(String, u32)], name: &str, line: u32, shift: usize) -> usize {
    let start = (line as usize).saturating_sub(1);
    let shift_u32 = u32::try_from(shift).unwrap_or(u32::MAX);
    if shift_u32 > 0
        && let Some(shifted) = line.checked_sub(shift_u32)
        && !parsed.iter().any(|(n, l)| n == name && *l == line)
        && parsed.iter().any(|(n, l)| n == name && *l == shifted)
    {
        return (shifted as usize).saturating_sub(1);
    }
    start
}

/// Every place where each export fails on purpose (`raises` keeps only the first of each). The
/// exports of one file come together, so the file is read and cleaned of its block comments once
/// for all of them.
pub fn raise_sites(lang: Lang, root: &Path, exports: &[(String, String, u32)]) -> Vec<RaiseSite> {
    // A language with no error paths to read has nothing to find: do not open its files.
    if !reads_raises(lang) {
        return Vec::new();
    }
    let mut out = Vec::new();
    for same_file in exports.chunk_by(|a, b| a.1 == b.1) {
        let file = &same_file[0].1;
        let Some((text, shift)) = crate::recording::original_text_with_shift(&root.join(file))
        else {
            continue;
        };
        let parsed = if shift > 0 {
            crate::bridge::export_lines(lang, file, &text)
        } else {
            Vec::new()
        };
        let lines: Vec<&str> = text.lines().collect();
        let code = outside_block_comments(lang, &lines);
        for (name, _, line) in same_file {
            let start = resolve_export_start(&parsed, name, *line, shift);
            if start >= lines.len() {
                continue;
            }
            for at in raise_lines(lang, &code, body(lang, &lines, start)) {
                out.push(RaiseSite {
                    export: name.clone(),
                    file: file.clone(),
                    line: u32::try_from(at + 1).unwrap_or(u32::MAX),
                    text: lines[at].trim().to_string(),
                });
            }
        }
    }
    out
}

/// Exports whose original fails on purpose somewhere, with the place.
pub fn raises(lang: Lang, root: &Path, exports: &[(String, String, u32)]) -> Vec<Raise> {
    // A language with no error paths to read has nothing to find: do not open its files.
    if !reads_raises(lang) {
        return Vec::new();
    }
    let mut out = Vec::new();
    for same_file in exports.chunk_by(|a, b| a.1 == b.1) {
        let file = &same_file[0].1;
        let Some((text, shift)) = crate::recording::original_text_with_shift(&root.join(file))
        else {
            continue;
        };
        let parsed = if shift > 0 {
            crate::bridge::export_lines(lang, file, &text)
        } else {
            Vec::new()
        };
        let lines: Vec<&str> = text.lines().collect();
        let code = outside_block_comments(lang, &lines);
        for (name, _, line) in same_file {
            let start = resolve_export_start(&parsed, name, *line, shift);
            if start >= lines.len() {
                continue;
            }
            if let Some(at) = raise_line(lang, &code, body(lang, &lines, start)) {
                out.push(Raise {
                    export: name.clone(),
                    site: format!("{file}:{}", at + 1),
                });
            }
        }
    }
    out
}

/// Names of the functions with at least one recorded case that failed.
pub fn recorded_errors(cases: &str) -> BTreeSet<String> {
    cases
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|c| c.get("error").is_some() || c.get("panic").is_some())
        .filter_map(|c| c["fn"].as_str().map(str::to_string))
        .collect()
}

#[derive(Clone, Copy)]
enum RustString {
    Normal,
    Raw(usize),
}

#[derive(Default)]
struct RustScanner {
    block_comment_depth: usize,
    in_string: Option<RustString>,
}

fn is_rust_ident_continue(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}

fn raw_string_start(chars: &[char], k: usize) -> Option<(usize, usize)> {
    if k > 0 && is_rust_ident_continue(chars[k - 1]) {
        return None;
    }
    let after_prefix = if chars[k] == 'r' {
        k + 1
    } else if matches!(chars[k], 'b' | 'c') && chars.get(k + 1) == Some(&'r') {
        k + 2
    } else {
        return None;
    };
    let mut hashes = 0;
    while chars.get(after_prefix + hashes) == Some(&'#') {
        hashes += 1;
    }
    (chars.get(after_prefix + hashes) == Some(&'"')).then_some((after_prefix + hashes, hashes))
}

fn char_literal_end(chars: &[char], k: usize) -> Option<usize> {
    let tick = if chars[k] == '\'' {
        k
    } else if chars[k] == 'b'
        && chars.get(k + 1) == Some(&'\'')
        && (k == 0 || !is_rust_ident_continue(chars[k - 1]))
    {
        k + 1
    } else {
        return None;
    };
    if chars.get(tick + 1) == Some(&'\\') {
        let mut q = tick + 3;
        let limit = chars.len().min(tick + 13);
        while q < limit {
            if chars[q] == '\'' {
                return Some(q);
            }
            q += 1;
        }
        None
    } else if chars.get(tick + 1).is_some_and(|&c| c != '\\' && c != '\'')
        && chars.get(tick + 2) == Some(&'\'')
    {
        Some(tick + 2)
    } else {
        None
    }
}

impl RustScanner {
    /// Returns the line with Rust comments omitted and string/char literal bodies blanked out,
    /// preserving multiline raw/normal strings and nested `/* ... */` block comments across lines.
    fn line(&mut self, line: &str) -> String {
        let chars: Vec<char> = line.chars().collect();
        let mut out = String::with_capacity(line.len());
        let mut k = 0;
        while k < chars.len() {
            if self.block_comment_depth > 0 {
                if chars[k] == '/' && chars.get(k + 1) == Some(&'*') {
                    self.block_comment_depth += 1;
                    k += 2;
                } else if chars[k] == '*' && chars.get(k + 1) == Some(&'/') {
                    self.block_comment_depth -= 1;
                    k += 2;
                    if self.block_comment_depth == 0 {
                        out.push(' ');
                    }
                } else {
                    k += 1;
                }
                continue;
            }
            if let Some(kind) = self.in_string {
                match kind {
                    RustString::Normal => {
                        if chars[k] == '\\' {
                            k += 2.min(chars.len() - k);
                        } else if chars[k] == '"' {
                            self.in_string = None;
                            out.push('"');
                            k += 1;
                        } else {
                            out.push(' ');
                            k += 1;
                        }
                    }
                    RustString::Raw(hashes) => {
                        if chars[k] == '"'
                            && k + 1 + hashes <= chars.len()
                            && chars[k + 1..k + 1 + hashes].iter().all(|&c| c == '#')
                        {
                            self.in_string = None;
                            out.push('"');
                            k += 1 + hashes;
                        } else {
                            out.push(' ');
                            k += 1;
                        }
                    }
                }
                continue;
            }
            if chars[k] == '/' && chars.get(k + 1) == Some(&'/') {
                break;
            }
            if chars[k] == '/' && chars.get(k + 1) == Some(&'*') {
                self.block_comment_depth = 1;
                k += 2;
                continue;
            }
            if let Some((quote_idx, hashes)) = raw_string_start(&chars, k) {
                self.in_string = Some(RustString::Raw(hashes));
                out.push('"');
                k = quote_idx + 1;
                continue;
            }
            if chars[k] == '"' {
                self.in_string = Some(RustString::Normal);
                out.push('"');
                k += 1;
                continue;
            }
            if let Some(end) = char_literal_end(&chars, k) {
                out.push(' ');
                k = end + 1;
                continue;
            }
            out.push(chars[k]);
            k += 1;
        }
        out
    }
}

/// `unwrap`, `expect` and panicking macros in `port.rs`, by function, outside tests and not
/// marked `// INFALLIBLE:` on the line or in the comment just above.
pub fn panics(port: &str) -> Vec<Panic> {
    let lines: Vec<&str> = port.lines().collect();
    let fn_name =
        Regex::new(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?fn\s+([A-Za-z_][A-Za-z0-9_]*)")
            .expect("valid regex");
    let mut out = Vec::new();
    let mut current = String::new();
    let mut in_test_attr = false;
    let mut test_depth: usize = 0;
    let mut scanner = RustScanner::default();
    for (i, line) in lines.iter().enumerate() {
        let code = scanner.line(line);
        if code.trim_start().starts_with("#[cfg(test)]") {
            in_test_attr = true;
        }
        if in_test_attr || test_depth > 0 {
            let opens = code.chars().filter(|&c| c == '{').count();
            let closes = code.chars().filter(|&c| c == '}').count();
            if opens > 0 {
                test_depth = test_depth.saturating_add(opens).saturating_sub(closes);
                in_test_attr = false;
            } else if test_depth > 0 {
                test_depth = test_depth.saturating_sub(closes);
            } else if code.contains(';') {
                in_test_attr = false;
            }
            continue;
        }
        if let Some(c) = fn_name.captures(&code) {
            current = c[1].to_string();
        }
        let Some(what) = PANICS.iter().find(|p| code.contains(*p)) else {
            continue;
        };
        let marked = line.contains(INFALLIBLE)
            || lines[..i]
                .iter()
                .rev()
                .take_while(|l| l.trim_start().starts_with("//"))
                .any(|l| l.contains(INFALLIBLE));
        if !marked {
            out.push(Panic {
                function: current.clone(),
                line: i + 1,
                what,
            });
        }
    }
    out
}

/// The `error cases` and `panics` checks of `gate`.
pub fn checks(crate_dir: &Path, manifest: &Manifest) -> Vec<Check> {
    let exports: Vec<(String, String, u32)> = manifest
        .exports
        .iter()
        .map(|f| (f.name.clone(), f.file.clone(), f.line))
        .collect();
    let raised = raises(manifest.language, &manifest.root, &exports);
    let cases = std::fs::read_to_string(crate_dir.join(crate::harness::CASES)).unwrap_or_default();
    let failed = recorded_errors(&cases);
    let unreached: Vec<String> = raised
        .iter()
        .filter(|r| !failed.contains(&r.export))
        .map(|r| format!("{} fails at {}", r.export, r.site))
        .collect();
    let shown: Vec<String> = raised
        .iter()
        .take(ERROR_CASES_LISTED)
        .map(|r| format!("`{}`", r.export))
        .collect();
    let named = match (shown.split_last(), raised.len() - shown.len()) {
        (_, more) if more > 0 => format!("{} and {more} more", shown.join(", ")),
        (Some((last, rest)), _) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => shown.join(", "),
    };
    let error_cases = Check::new(
        "error cases",
        unreached.is_empty(),
        if raised.is_empty() {
            "the original fails on purpose nowhere".into()
        } else if unreached.is_empty() {
            if raised.len() == 1 {
                format!(
                    "the 1 function that raises an error on purpose ({named}) has a recorded failing case"
                )
            } else {
                format!(
                    "each of the {} functions that raise an error on purpose ({named}) has a recorded failing case",
                    raised.len()
                )
            }
        } else {
            format!(
                "no recorded case reaches these error paths: add inputs that fail (record --inputs)\n{}",
                unreached.join("\n")
            )
        },
    );

    let port = std::fs::read_to_string(crate_dir.join("src/port.rs")).unwrap_or_default();
    let fails: BTreeSet<String> = manifest
        .exports
        .iter()
        .filter(|f| failed.contains(&f.name) || raised.iter().any(|r| r.export == f.name))
        .map(|f| snake_case(&f.name))
        .collect();
    let bad: Vec<String> = panics(&port)
        .into_iter()
        .filter(|p| fails.contains(&p.function))
        .map(|p| format!("src/port.rs:{} `{}` in {}", p.line, p.what, p.function))
        .collect();
    let panics_check = Check::new(
        "panics",
        bad.is_empty(),
        if bad.is_empty() {
            "no unwrap, expect or panic where the original returns an error".into()
        } else {
            format!(
                "the original returns an error here, so the port must too (return Err), or mark a state the original also treats as impossible with `// {INFALLIBLE} <why>`\n{}",
                bad.join("\n")
            )
        },
    );
    vec![error_cases, panics_check]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(lang: Lang, file: &str, source: &str, exports: &[(&str, u32)]) -> Vec<String> {
        let dir = std::env::temp_dir().join(format!(
            "rust-anything-raises-{}-{file}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(file), source).unwrap();
        let exports: Vec<(String, String, u32)> = exports
            .iter()
            .map(|(n, l)| (n.to_string(), file.to_string(), *l))
            .collect();
        let found = raises(lang, &dir, &exports)
            .into_iter()
            .map(|r| format!("{} {}", r.export, r.site))
            .collect();
        std::fs::remove_dir_all(&dir).unwrap();
        found
    }

    #[test]
    fn a_line_past_the_end_of_an_edited_file_is_skipped() {
        let source = "package textkit\n\nfunc Abbrev(s string) string {\n\treturn s\n}\n";
        for lang in [Lang::Go, Lang::Ts, Lang::Python] {
            assert!(check(lang, "short.go", source, &[("Humanize", 12)]).is_empty());
        }
    }

    #[test]
    fn finds_where_the_original_fails_in_each_language() {
        assert_eq!(
            check(
                Lang::Ts,
                "a.ts",
                "export function ok(x: number) {\n  return x\n}\nexport function parse(s: string) {\n  // throw in a comment\n  if (!s) { throw new Error('empty') }\n  return s\n}\n",
                &[("ok", 1), ("parse", 4)]
            ),
            ["parse a.ts:6"]
        );
        assert_eq!(
            check(
                Lang::Python,
                "a.py",
                "def ok(x):\n    return x\n\ndef parse(s):\n    if not s:\n        raise ValueError('empty')\n    return s\n",
                &[("ok", 1), ("parse", 4)]
            ),
            ["parse a.py:6"]
        );
        assert_eq!(
            check(
                Lang::Ruby,
                "a.rb",
                "module M\n  def self.ok(x)\n    x\n  end\n\n  def self.parse(s)\n    raise ArgumentError, 'empty' if s.empty?\n    s\n  end\nend\n",
                &[("ok", 2), ("parse", 6)]
            ),
            ["parse a.rb:7"]
        );
        assert_eq!(
            check(
                Lang::Go,
                "a.go",
                "package a\n\nfunc Ok(x int) int {\n\treturn x\n}\n\nfunc Parse(s string) (int, error) {\n\tif s == \"\" {\n\t\treturn 0, errors.New(\"empty\")\n\t}\n\treturn 1, nil\n}\n",
                &[("Ok", 3), ("Parse", 7)]
            ),
            ["Parse a.go:9"]
        );
        assert_eq!(
            check(
                Lang::Java,
                "A.java",
                "class A {\n  public static int ok(int x) { return x; }\n  public static int parse(String s) {\n    if (s.isEmpty()) throw new IllegalArgumentException(\"{\");\n    return 1;\n  }\n}\n",
                &[("ok", 2), ("parse", 3)]
            ),
            ["parse A.java:4"]
        );
        assert!(
            check(
                Lang::C,
                "a.c",
                "int parse(const char *s) { return s ? 1 : -1; }\n",
                &[("parse", 1)]
            )
            .is_empty()
        );
    }

    #[test]
    fn a_brace_in_a_single_quoted_string_or_char_does_not_end_the_body() {
        assert_eq!(
            check(
                Lang::Ts,
                "quote.ts",
                "export function f(s: string): number {\n  if (s === '}') return 0\n  if (!s) throw new Error('empty')\n  return 1\n}\n",
                &[("f", 1)]
            ),
            ["f quote.ts:3"]
        );
        assert_eq!(
            check(
                Lang::Java,
                "Quote.java",
                "class A {\n  static int f(char c) {\n    if (c == '}' || c == '\\\\') return 0;\n    if (c == 'x') throw new IllegalArgumentException(\"x\");\n    return 1;\n  }\n}\n",
                &[("f", 2)]
            ),
            ["f Quote.java:4"]
        );
    }

    #[test]
    fn a_quote_in_an_inline_comment_does_not_hide_a_brace() {
        assert_eq!(
            check(
                Lang::Ts,
                "comment.ts",
                "export function f(s: string): number {\n  if (s) { /* don't retry */ return 1 }\n  if (s === '') { return 2 } // isn't it\n  throw new Error('empty')\n}\n",
                &[("f", 1)]
            ),
            ["f comment.ts:4"]
        );
    }

    #[test]
    fn a_block_comment_on_its_own_line_hides_its_brace() {
        assert!(
            check(
                Lang::Ts,
                "block.ts",
                "class A {\n  f(s: string) {\n    /*\n    { not code\n    */\n    return s\n  }\n  g() {\n    throw new Error('g')\n  }\n}\n",
                &[("f", 2)]
            )
            .is_empty()
        );
    }

    #[test]
    fn a_throw_inside_a_block_comment_is_not_a_failure() {
        assert!(
            check(
                Lang::Ts,
                "doc.ts",
                "export function f(s: string) {\n  /*\n  }\n  throw new Error(\"documentation only\")\n  */\n  return s\n}\n",
                &[("f", 1)]
            )
            .is_empty()
        );
        assert_eq!(
            check(
                Lang::Ts,
                "after.ts",
                "export function f(s: string) {\n  /* note */ throw new Error(\"real\")\n}\n",
                &[("f", 1)]
            ),
            ["f after.ts:2"]
        );
    }

    #[test]
    fn a_raise_inside_the_block_comment_of_its_language_is_not_a_failure() {
        // `<# ... #>` and `=begin ... =end` were read as code, so a commented-out `throw` or
        // `raise` counted as a place the function fails: `gate` then said "no recorded case
        // reaches these error paths" for a function that never fails, and no case can.
        assert!(
            check(
                Lang::Powershell,
                "commented.ps1",
                "function Get-Thing {\n<#\n  throw \"not implemented\"\n#>\n  1\n}\n",
                &[("Get-Thing", 1)]
            )
            .is_empty()
        );
        assert!(
            check(
                Lang::Ruby,
                "commented.rb",
                "def get_thing\n=begin\n  raise 'not implemented'\n=end\n  1\nend\n",
                &[("get_thing", 1)]
            )
            .is_empty()
        );
        // Code on the same line as the closer is code, as it is for `/* note */`.
        assert_eq!(
            check(
                Lang::Powershell,
                "after.ps1",
                "function Get-Thing {\n  <# note #> throw \"real\"\n}\n",
                &[("Get-Thing", 1)]
            ),
            ["Get-Thing after.ps1:2"]
        );
        assert_eq!(
            check(
                Lang::Ruby,
                "after.rb",
                "def get_thing\n=begin\n=end\n  raise 'real'\nend\n",
                &[("get_thing", 1)]
            ),
            ["get_thing after.rb:4"]
        );
    }

    #[test]
    fn a_block_comment_opener_inside_a_line_comment_hides_nothing() {
        assert_eq!(
            check(
                Lang::Ts,
                "line.ts",
                "// /* example\nexport function f(s: string) {\n  throw new Error(\"real\")\n}\n",
                &[("f", 2)]
            ),
            ["f line.ts:3"]
        );
    }

    #[test]
    fn a_block_comment_opener_inside_the_hash_comment_hides_nothing() {
        // PHP comments a line out with `#` as well as `//`, and `Scanner` broke only on `//`: the
        // `/*` after the `#` opened a block comment that never closes, so the rest of the file
        // read as comment, the `throw` below it was no error path, and `gate` passed a port that
        // unwraps. PowerShell has the same pair, `#` and `<#`.
        assert_eq!(
            check(
                Lang::Php,
                "hash.php",
                "<?php\nfunction get_thing(array $xs): int\n{\n    # once /* is not a block start\n    if (count($xs) === 0) {\n        throw new InvalidArgumentException('empty');\n    }\n\n    return count($xs);\n}\n",
                &[("get_thing", 2)]
            ),
            ["get_thing hash.php:6"]
        );
        assert_eq!(
            check(
                Lang::Powershell,
                "hash.ps1",
                "function Get-Thing {\n  # once <# is not a block start\n  if ($xs.Count -eq 0) {\n    throw \"empty\"\n  }\n}\n",
                &[("Get-Thing", 1)]
            ),
            ["Get-Thing hash.ps1:4"]
        );
        // Ruby's block comment is `=begin`, so the same line was a `#` comment that opened one.
        assert_eq!(
            check(
                Lang::Ruby,
                "hash.rb",
                "def get_thing(xs)\n  # =begin is not a doc here\n  raise ArgumentError, 'empty' if xs.empty?\n  xs.size\nend\n",
                &[("get_thing", 1)]
            ),
            ["get_thing hash.rb:3"]
        );
        // A `#` in Ruby's `%w[...]`, which this scanner cannot see, is not a comment: the `raise`
        // after it on the same line stays an error path.
        assert_eq!(
            check(
                Lang::Ruby,
                "percent.rb",
                "def get_thing(xs)\n  names = %w[a#b]; raise ArgumentError, 'empty' if xs.empty?\n  xs.size\nend\n",
                &[("get_thing", 1)]
            ),
            ["get_thing percent.rb:2"]
        );
        // A PHP attribute line starts with `#`, so the scanner now drops what follows it. Braces
        // and `throw` in one sit inside its string, which `body` blanks and `raise_lines` never
        // read (the line starts with `#`, so `is_comment` skips it): the real `throw` below is
        // still found.
        assert_eq!(
            check(
                Lang::Php,
                "attribute.php",
                "<?php\nfunction get_thing(array $xs): int\n{\n    #[Route('/{id}', methods: ['GET'])]\n    if (count($xs) === 0) {\n        throw new InvalidArgumentException('empty');\n    }\n\n    return count($xs);\n}\n",
                &[("get_thing", 2)]
            ),
            ["get_thing attribute.php:6"]
        );
    }

    #[test]
    fn comment_markers_inside_a_multiline_template_string_hide_nothing() {
        assert_eq!(
            check(
                Lang::Ts,
                "template.ts",
                "const example = `\n/*\n`;\nexport function f() {\n  throw new Error(\"real\")\n}\n",
                &[("f", 4)]
            ),
            ["f template.ts:5"]
        );
        assert!(
            check(
                Lang::Ts,
                "brace.ts",
                "export function f(s: string) {\n  const t = `\n  }\n  `\n  return s\n}\nexport function g() {\n  throw new Error(\"g\")\n}\n",
                &[("f", 1)]
            )
            .is_empty()
        );
    }

    #[test]
    fn a_bracket_in_a_triple_quoted_default_stays_in_the_string() {
        assert!(
            check(
                Lang::Python,
                "triple.py",
                "def f(s=\"\"\"\n(\n\"\"\"):\n    return 1\ndef g():\n    raise ValueError(\"bad\")\n",
                &[("f", 1)]
            )
            .is_empty()
        );
    }

    #[test]
    fn a_signature_over_several_lines_does_not_end_the_python_body() {
        assert_eq!(
            check(
                Lang::Python,
                "sig.py",
                "def f(\n    s: str,\n    sep: str = \")\",\n) -> int:\n    if not s:\n        raise ValueError(\"empty\")\n    return 1\n\n\ndef g(s):\n    raise ValueError(s)\n",
                &[("f", 1)]
            ),
            ["f sig.py:6"]
        );
        assert!(
            check(
                Lang::Python,
                "sig2.py",
                "def f(\n    s: str,\n) -> int:\n    return 1\n\n\ndef g(s):\n    raise ValueError(s)\n",
                &[("f", 1)]
            )
            .is_empty()
        );
    }

    #[test]
    fn every_raise_site_is_listed_and_the_first_one_is_what_raises_keeps() {
        let dir =
            std::env::temp_dir().join(format!("rust-anything-raise-sites-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let source = "def parse(s):\n    if not s:\n        raise ValueError('empty')\n    # raise in a comment\n    if s == 'x':\n        raise KeyError(s)\n    return s\n";
        std::fs::write(dir.join("a.py"), source).unwrap();
        let exports = [("parse".to_string(), "a.py".to_string(), 1)];
        let sites = raise_sites(Lang::Python, &dir, &exports);
        let first = raises(Lang::Python, &dir, &exports);
        std::fs::remove_dir_all(&dir).unwrap();
        let lines: Vec<(u32, &str)> = sites.iter().map(|s| (s.line, s.text.as_str())).collect();
        assert_eq!(
            lines,
            [(3, "raise ValueError('empty')"), (6, "raise KeyError(s)")]
        );
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].site, "a.py:3");
        assert!(!reads_raises(Lang::C) && reads_raises(Lang::Go));
    }

    #[test]
    fn exports_of_one_file_share_its_reading_and_keep_their_order() {
        let dir =
            std::env::temp_dir().join(format!("rust-anything-raise-shared-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let a = "function f() {\n  /* throw 1;\n  throw 2; */\n  throw new Error('f');\n}\nfunction g() {\n  return 1;\n}\nfunction h() {\n  throw new Error('h');\n}\n";
        let b = "function k() {\n  throw new Error('k');\n}\n";
        std::fs::write(dir.join("a.ts"), a).unwrap();
        std::fs::write(dir.join("b.ts"), b).unwrap();
        // `a.ts` twice, apart: a file is read again when its exports are not together, and the
        // order of the exports is the order of the result either way.
        let exports = [
            ("f".to_string(), "a.ts".to_string(), 1),
            ("g".to_string(), "a.ts".to_string(), 6),
            ("k".to_string(), "b.ts".to_string(), 1),
            ("h".to_string(), "a.ts".to_string(), 9),
            ("gone".to_string(), "missing.ts".to_string(), 1),
        ];
        let sites = raise_sites(Lang::Ts, &dir, &exports);
        let first = raises(Lang::Ts, &dir, &exports);
        std::fs::remove_dir_all(&dir).unwrap();
        let sites: Vec<(&str, &str, u32)> = sites
            .iter()
            .map(|s| (s.export.as_str(), s.file.as_str(), s.line))
            .collect();
        assert_eq!(
            sites,
            [("f", "a.ts", 4), ("k", "b.ts", 2), ("h", "a.ts", 10)]
        );
        let first: Vec<(&str, &str)> = first
            .iter()
            .map(|r| (r.export.as_str(), r.site.as_str()))
            .collect();
        assert_eq!(first, [("f", "a.ts:4"), ("k", "b.ts:2"), ("h", "a.ts:10")]);
    }

    #[test]
    fn panics_outside_tests_and_markers_are_found() {
        let port = "pub fn parse_port(s: String) -> Result<i64, String> {\n    let n: i64 = s.parse().unwrap();\n    // INFALLIBLE: checked above\n    let m = Some(1).expect(\"one\");\n    Ok(n + m)\n}\n\nfn helper() -> i64 {\n    \"1\".parse().unwrap_or(0) + Some(2).unwrap() // INFALLIBLE: literal\n}\n\npub async fn later() {\n    todo!(\"x\")\n}\n\n#[cfg(test)]\nmod tests {\n    fn t() { None::<i32>.unwrap(); }\n}\n";
        let found: Vec<(String, usize, &str)> = panics(port)
            .into_iter()
            .map(|p| (p.function, p.line, p.what))
            .collect();
        assert_eq!(
            found,
            [
                ("parse_port".to_string(), 2, ".unwrap()"),
                ("later".to_string(), 13, "todo!(")
            ]
        );
        assert_eq!(
            recorded_errors(
                "{\"fn\":\"a\",\"args\":[],\"result\":1}\n{\"fn\":\"b\",\"args\":[],\"error\":{\"name\":\"E\"}}\n"
            ),
            BTreeSet::from(["b".to_string()])
        );
    }

    #[test]
    fn panics_handles_strings_raw_strings_comments_and_test_braces() {
        let port = r##"
pub fn after_url(x: Option<i64>) -> i64 {
    let _url = "https://example.com"; x.unwrap()
}

pub fn mentions_only(x: Result<i64, String>) -> Result<i64, String> {
    let _msg = "avoid .unwrap() and todo!()";
    let _raw = r#"skip panic!("x") and // {"#;
    let _quote = '"';
    /* nested /* x.expect("nested") */ .unwrap() */
    x
}

pub fn lifetimes<'a>(s: &'a str) -> i64 {
    s.parse().unwrap()
}

#[cfg(test)]
mod tests {
    fn inside() {
        let _brace_in_str = "} // {";
        let _brace_in_char = '}';
        let _extra_open = "{";
        None::<i32>.unwrap();
    }
}

pub fn real_after_tests(v: Option<i64>) -> i64 {
    v.expect("still outside tests")
}
"##;
        let found: Vec<(String, usize, &str)> = panics(port)
            .into_iter()
            .map(|p| (p.function, p.line, p.what))
            .collect();
        assert_eq!(
            found,
            [
                ("after_url".to_string(), 3, ".unwrap()"),
                ("lifetimes".to_string(), 15, ".unwrap()"),
                ("real_after_tests".to_string(), 29, ".expect("),
            ]
        );
    }

    #[test]
    fn error_cases_detail_singular_and_plural() {
        let dir =
            std::env::temp_dir().join(format!("rust-anything-error-detail-{}", std::process::id()));
        let root = dir.join("root");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(
            root.join("test.ts"),
            "export function parse(s: string) {\n  if (!s) throw new Error('err');\n  return s;\n}\nexport function second(s: string) {\n  if (!s) throw new Error('err2');\n  return s;\n}\n",
        )
        .unwrap();

        let mut manifest = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: root.clone(),
            root_written: None,
            unit: "test.ts".into(),
            language: Lang::Ts,
            kind: crate::bridge::Kind::Napi,
            crate_name: "test-rs".into(),
            exports: vec![crate::ts::exports::ExportedFn {
                name: "parse".into(),
                file: "test.ts".into(),
                line: 1,
                ..Default::default()
            }],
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

        // 1 function that fails: recorded
        std::fs::write(
            dir.join("cases.jsonl"),
            "{\"fn\":\"parse\",\"args\":[\"\"],\"error\":{\"name\":\"Error\"}}\n",
        )
        .unwrap();

        let checks_one = checks(&dir, &manifest);
        assert_eq!(checks_one[0].name, "error cases");
        assert!(checks_one[0].passed);
        assert_eq!(
            checks_one[0].detail,
            "the 1 function that raises an error on purpose (`parse`) has a recorded failing case"
        );

        // 2 functions that fail: recorded
        manifest.exports.push(crate::ts::exports::ExportedFn {
            name: "second".into(),
            file: "test.ts".into(),
            line: 5,
            ..Default::default()
        });
        std::fs::write(
            dir.join("cases.jsonl"),
            "{\"fn\":\"parse\",\"args\":[\"\"],\"error\":{\"name\":\"Error\"}}\n{\"fn\":\"second\",\"args\":[\"\"],\"error\":{\"name\":\"Error\"}}\n",
        )
        .unwrap();

        let checks_two = checks(&dir, &manifest);
        assert_eq!(checks_two[0].name, "error cases");
        assert!(checks_two[0].passed);
        assert_eq!(
            checks_two[0].detail,
            "each of the 2 functions that raise an error on purpose (`parse` and `second`) has a recorded failing case"
        );

        // 4 functions that fail: the first 3 are named
        std::fs::write(
            root.join("test.ts"),
            "export function parse(s: string) {\n  if (!s) throw new Error('err');\n  return s;\n}\nexport function second(s: string) {\n  if (!s) throw new Error('err2');\n  return s;\n}\nexport function third(s: string) {\n  if (!s) throw new Error('err3');\n  return s;\n}\nexport function fourth(s: string) {\n  if (!s) throw new Error('err4');\n  return s;\n}\n",
        )
        .unwrap();
        for (name, line) in [("third", 9), ("fourth", 13)] {
            manifest.exports.push(crate::ts::exports::ExportedFn {
                name: name.into(),
                file: "test.ts".into(),
                line,
                ..Default::default()
            });
        }
        std::fs::write(
            dir.join("cases.jsonl"),
            ["parse", "second", "third", "fourth"]
                .iter()
                .map(|f| {
                    format!("{{\"fn\":\"{f}\",\"args\":[\"\"],\"error\":{{\"name\":\"Error\"}}}}\n")
                })
                .collect::<String>(),
        )
        .unwrap();

        let checks_four = checks(&dir, &manifest);
        assert!(checks_four[0].passed);
        assert_eq!(
            checks_four[0].detail,
            "each of the 4 functions that raise an error on purpose (`parse`, `second`, `third` and 1 more) has a recorded failing case"
        );

        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn raises_and_raise_sites_ignore_enable_blocks() {
        let dir = crate::app::temp_dir("error-paths-enable-block").unwrap();
        let original = "export function add(a: number, b: number): number {\n  return a + b;\n}\nexport function div(a: number, b: number): number {\n  if (b === 0) throw new Error('zero');\n  return a / b;\n}\n";
        let block = "// >>> rust-anything: calc-rs is on. `rust-anything disable rust/calc-rs` removes this block.\nconst __rustAnything_calc_rs = (() => {\n  try { return null; } catch (e) { if (process.env.RUST_ANYTHING_MODE === 'new') throw e; return null; }\n})();\n// <<< rust-anything: calc-rs\n";
        let enabled = format!("{block}{original}");
        std::fs::write(dir.join("calc.ts"), enabled).unwrap();

        let exports = vec![
            ("add".to_string(), "calc.ts".to_string(), 1),
            ("div".to_string(), "calc.ts".to_string(), 4),
        ];

        let found = raises(Lang::Ts, &dir, &exports);
        assert_eq!(
            found,
            vec![Raise {
                export: "div".to_string(),
                site: "calc.ts:5".to_string(),
            }]
        );

        let sites = raise_sites(Lang::Ts, &dir, &exports);
        assert_eq!(
            sites,
            vec![RaiseSite {
                export: "div".to_string(),
                file: "calc.ts".to_string(),
                line: 5,
                text: "if (b === 0) throw new Error('zero');".to_string(),
            }]
        );

        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn raises_and_raise_sites_handle_legacy_enabled_manifest_lines() {
        let dir = crate::app::temp_dir("error-paths-legacy-enabled").unwrap();
        let block = "// >>> rust-anything: calc-rs is on. `rust-anything disable rust/calc-rs` removes this block.\nconst __a = 1;\nconst __b = 2;\nconst __c = 3;\nconst __d = 4;\n// <<< rust-anything: calc-rs\n";
        assert_eq!(block.lines().count(), 6);
        let original = "export function div(a: number, b: number): number {\n  if (b === 0) throw new Error('zero');\n  return a / b;\n}\n";
        std::fs::write(dir.join("short.ts"), format!("{block}{original}")).unwrap();

        // Legacy manifest created from the enabled file saved `div` at line 7 (past EOF once stripped).
        let legacy_exports = vec![("div".to_string(), "short.ts".to_string(), 7)];
        assert_eq!(
            raises(Lang::Ts, &dir, &legacy_exports),
            vec![Raise {
                export: "div".to_string(),
                site: "short.ts:2".to_string(),
            }]
        );
        assert_eq!(
            raise_sites(Lang::Ts, &dir, &legacy_exports),
            vec![RaiseSite {
                export: "div".to_string(),
                file: "short.ts".to_string(),
                line: 2,
                text: "if (b === 0) throw new Error('zero');".to_string(),
            }]
        );

        // Non-ASCII identifier and re-export preceded by a comment mentioning the alias:
        // must not panic on UTF-8 boundaries or mis-shift original coordinates onto the comment.
        let alias_src = "// exposed\nconst pad1 = 1;\nconst pad2 = 2;\nconst pad3 = 3;\nconst pad4 = 4;\nconst pad5 = 5;\nfunction inner(n: number): number {\n  if (n < 0) throw new Error('neg');\n  return n;\n}\nexport { inner as exposed };\nfunction xé(): number { return 1; }\nexport function é(n: number): number {\n  if (n === 0) throw new Error('zero');\n  return xé() + n;\n}\n";
        std::fs::write(dir.join("alias.ts"), format!("{block}{alias_src}")).unwrap();
        let orig_exports = vec![
            ("exposed".to_string(), "alias.ts".to_string(), 7),
            ("é".to_string(), "alias.ts".to_string(), 13),
        ];
        assert_eq!(
            raises(Lang::Ts, &dir, &orig_exports),
            vec![
                Raise {
                    export: "exposed".to_string(),
                    site: "alias.ts:8".to_string(),
                },
                Raise {
                    export: "é".to_string(),
                    site: "alias.ts:14".to_string(),
                },
            ]
        );

        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn go_signatures_ignore_comments_and_raise_sites_skips_past_eof() {
        let dir = crate::app::temp_dir("error-paths-go-comments-bounds").unwrap();
        let go_src = "package p\n\nfunc Parse(\n\ts string, // e.g. \"{k}\"\n) (int, /* err */ error) {\n\treturn 0, errors.New(\"bad\")\n}\n";
        std::fs::write(dir.join("parse.go"), go_src).unwrap();
        std::fs::write(dir.join("empty.go"), "").unwrap();

        let exports = vec![("Parse".to_string(), "parse.go".to_string(), 3)];
        assert_eq!(
            raises(Lang::Go, &dir, &exports),
            vec![Raise {
                export: "Parse".to_string(),
                site: "parse.go:6".to_string(),
            }]
        );
        assert_eq!(
            raise_sites(Lang::Go, &dir, &exports),
            vec![RaiseSite {
                export: "Parse".to_string(),
                file: "parse.go".to_string(),
                line: 6,
                text: "return 0, errors.New(\"bad\")".to_string(),
            }]
        );

        assert!(raise_sites(Lang::Go, &dir, &[("Gone".into(), "parse.go".into(), 99)]).is_empty());
        assert!(raise_sites(Lang::Go, &dir, &[("Empty".into(), "empty.go".into(), 1)]).is_empty());

        std::fs::remove_dir_all(&dir).unwrap();
    }
}
