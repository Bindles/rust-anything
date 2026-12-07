//! Error paths: where the original fails (`throw`, `raise`, an `error` result), whether a
//! recorded case reaches each of them, and whether the port panics where the original failed
//! politely.

use std::collections::BTreeSet;
use std::ops::Range;
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

use crate::bridge::{Manifest, export_rust_name};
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
    t.starts_with("//")
        || t.starts_with("/*")
        || t.starts_with('*')
        || (matches!(
            lang,
            Lang::Python | Lang::Ruby | Lang::Php | Lang::Powershell
        ) && t.starts_with('#'))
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
            let mut scan = Scanner::default();
            for (i, line) in lines.iter().enumerate().skip(start) {
                if !scan.inside() && is_comment(lang, line) && !line.trim_start().starts_with("/*")
                {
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

#[derive(Default)]
struct Scanner {
    in_comment: bool,
    in_string: Option<char>,
}

impl Scanner {
    fn inside(&self) -> bool {
        self.in_comment || self.in_string.is_some()
    }

    fn line(&mut self, line: &str, blank_strings: bool) -> String {
        let chars: Vec<char> = line.chars().collect();
        let mut out = String::new();
        let mut escaped = false;
        let mut k = 0;
        while k < chars.len() {
            let (c, next) = (chars[k], chars.get(k + 1).copied());
            k += 1;
            if self.in_comment {
                if c == '*' && next == Some('/') {
                    self.in_comment = false;
                    k += 1;
                    out.push(' ');
                }
                continue;
            }
            let was_in_string = self.in_string.is_some();
            match self.in_string {
                Some(_) if escaped => escaped = false,
                Some(_) if c == '\\' => escaped = true,
                Some(q) if c == q => self.in_string = None,
                Some(_) => {}
                None if c == '/' && next == Some('/') => break,
                None if c == '/' && next == Some('*') => {
                    self.in_comment = true;
                    k += 1;
                    continue;
                }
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

/// `lines` without their comments (strings kept), for the languages that have `/* */`.
fn outside_block_comments(lang: Lang, lines: &[&str]) -> Vec<String> {
    if matches!(lang, Lang::Python | Lang::Ruby) {
        return lines.iter().map(|l| (*l).to_string()).collect();
    }
    let mut scan = Scanner::default();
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
fn raise_lines(lang: Lang, lines: &[&str], code: &[String], range: Range<usize>) -> Vec<usize> {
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
                .find(|&i| lines[i].contains('{'))
                .unwrap_or(range.start);
            let signature: String = lines[range.start..=open.min(lines.len() - 1)].join(" ");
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
fn raise_line(lang: Lang, lines: &[&str], code: &[String], range: Range<usize>) -> Option<usize> {
    raise_lines(lang, lines, code, range).into_iter().next()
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
            for at in raise_lines(lang, &lines, &code, body(lang, &lines, start)) {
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
            if let Some(at) = raise_line(lang, &lines, &code, body(lang, &lines, start)) {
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
    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("#[cfg(test)]") {
            in_test_attr = true;
        }
        let code = line.split("//").next().unwrap_or_default();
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
        if let Some(c) = fn_name.captures(line) {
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
    let error_cases = Check {
        fix: None,
        name: "error cases",
        passed: unreached.is_empty(),
        detail: if raised.is_empty() {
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
    };

    let port = std::fs::read_to_string(crate_dir.join("src/port.rs")).unwrap_or_default();
    let fails: BTreeSet<String> = manifest
        .exports
        .iter()
        .filter(|f| failed.contains(&f.name) || raised.iter().any(|r| r.export == f.name))
        .map(export_rust_name)
        .collect();
    let bad: Vec<String> = panics(&port)
        .into_iter()
        .filter(|p| fails.contains(&p.function))
        .map(|p| format!("src/port.rs:{} `{}` in {}", p.line, p.what, p.function))
        .collect();
    let panics_check = Check {
        fix: None,
        name: "panics",
        passed: bad.is_empty(),
        detail: if bad.is_empty() {
            "no unwrap, expect or panic where the original returns an error".into()
        } else {
            format!(
                "the original returns an error here, so the port must too (return Err), or mark a state the original also treats as impossible with `// {INFALLIBLE} <why>`\n{}",
                bad.join("\n")
            )
        },
    };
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
            end_state: None,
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
}
