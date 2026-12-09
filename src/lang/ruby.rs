//! Ruby: gems, requires, risks, the gem-to-crate table, and module functions (`def self.x`,
//! `module_function`, `extend self`) with YARD types mapped into the TS-like type dialect.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use anyhow::Result;
use tree_sitter::Node;

use super::syntax::{self, named_children, text};
use crate::risks::{Risk, regex_needs_fancy};
use crate::ts::deps::CrateMatch;
use crate::ts::discover::{FileKind, Package, SourceFile, Workspace};
use crate::ts::exports::{ExportedFn, Param};
use crate::ts::scan::{FileFacts, Import};

fn language() -> tree_sitter::Language {
    tree_sitter_ruby::LANGUAGE.into()
}

pub(crate) const SKIP_DIRS: &[&str] = &[
    "vendor",
    "node_modules",
    "tmp",
    "log",
    "coverage",
    "pkg",
    "target",
    ".bundle",
];

// ---- discovery -------------------------------------------------------------------------------

/// Whether a Ruby line opens a block that its own `end` closes.
fn opens_a_block(line: &str) -> bool {
    let keyword = line == "begin"
        || ["if ", "unless ", "while ", "until ", "case ", "begin "]
            .iter()
            .any(|kw| line.starts_with(kw));
    if keyword {
        return block_balance(line) > 0;
    }
    line.ends_with(" do") || line.contains(" do |")
}

/// How many more blocks a line opens than its `end`s close: `if`, `unless`, `while`, `until`,
/// `case` and `begin` where a statement starts, and `do` outside a loop's own condition.
fn block_balance(line: &str) -> i32 {
    let mut code = String::with_capacity(line.len());
    let mut quote: Option<char> = None;
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        match quote {
            Some(_) if c == '\\' => {
                let _ = chars.next();
            }
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if c == '\'' || c == '"' => {
                quote = Some(c);
                code.push(' ');
            }
            None if c == '#' => break,
            None if c == ';' || c == '(' => code.push_str(" ; "),
            None => code.push(c),
        }
    }
    let mut balance = 0;
    let mut statement_start = true;
    let mut in_loop = false;
    for word in code.split(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | '?' | '!' | ';'))) {
        if word.is_empty() {
            continue;
        }
        match word {
            "if" | "unless" | "case" | "begin" if statement_start => balance += 1,
            "while" | "until" if statement_start => {
                balance += 1;
                in_loop = true;
            }
            "do" if in_loop => in_loop = false,
            "do" => balance += 1,
            "end" => balance -= 1,
            _ => {}
        }
        if word == ";" {
            in_loop = false;
        }
        statement_start = matches!(word, ";" | "then" | "else" | "do" | "begin");
    }
    balance
}

/// Whether the trailing options on a `gem` line assign it to a Bundler group (`group:`,
/// `groups:`, `:group =>`, `:groups =>`) outside string literals and `#` comments.
fn has_inline_group(rest: &str) -> bool {
    static INLINE_GROUP: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let pattern = INLINE_GROUP.get_or_init(|| {
        regex::Regex::new(r#"(?:^|[,\s(])(?:groups?:(?:[^:]|$)|:groups?\s*=>)"#)
            .expect("valid regex")
    });
    let mut code = String::with_capacity(rest.len());
    let mut chars = rest.chars().peekable();
    let mut quote: Option<char> = None;
    while let Some(ch) = chars.next() {
        match quote {
            Some(q) => {
                if ch == '\\' {
                    let _ = chars.next();
                } else if ch == q {
                    quote = None;
                    code.push(' ');
                }
            }
            None => match ch {
                '\'' | '"' => {
                    quote = Some(ch);
                    code.push(' ');
                }
                '#' => break,
                _ => code.push(ch),
            },
        }
    }
    pattern.is_match(&code)
}

/// The structural braces of a Ruby line in source order: `(byte offset, brace)` pairs,
/// ignoring braces inside quoted strings or after a `#` comment, so a path like
/// `"vendor/{x}"` or a trailing `# }` opens and closes nothing. A `group` written with
/// braces ends at its matching `}`; reading the delimiters in source order lets a `}`
/// that precedes a later `{` on one line close its group before the new frame opens.
fn brace_events(line: &str) -> Vec<(usize, char)> {
    let mut events = Vec::new();
    let mut quote = None;
    let mut chars = line.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if let Some(q) = quote {
            if c == '\\' {
                chars.next();
            } else if c == q {
                quote = None;
            }
            continue;
        }
        match c {
            '#' => break,
            '\'' | '"' => quote = Some(c),
            '{' | '}' => events.push((i, c)),
            _ => {}
        }
    }
    events
}

/// The gem names called with `gem` in a fragment of a line (inside a one-line block):
/// only calls in executable tokens count, so the contents of comments and of unrelated
/// strings are skipped, while a real call's own string argument is read.
fn inline_gems(body: &str) -> Vec<String> {
    let chars: Vec<(usize, char)> = body.char_indices().collect();
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let (pos, c) = chars[i];
        if c == '#' {
            break;
        }
        if c == '\'' || c == '"' {
            let q = c;
            i += 1;
            while i < chars.len() {
                let ch = chars[i].1;
                i += 1;
                if ch == '\\' {
                    i += 1;
                } else if ch == q {
                    break;
                }
            }
            continue;
        }
        if body[pos..].starts_with("gem")
            && (pos == 0 || !word(body[..pos].chars().next_back().unwrap_or_default()))
            && chars.get(i + 3).is_none_or(|(_, next)| !word(*next))
        {
            let mut j = i + 3;
            while j < chars.len() && chars[j].1.is_whitespace() {
                j += 1;
            }
            if j < chars.len() && chars[j].1 == '(' {
                j += 1;
                while j < chars.len() && chars[j].1.is_whitespace() {
                    j += 1;
                }
            }
            if j < chars.len() && (chars[j].1 == '\'' || chars[j].1 == '"') {
                let q = chars[j].1;
                j += 1;
                let mut name = String::new();
                while j < chars.len() {
                    let ch = chars[j].1;
                    j += 1;
                    if ch == '\\' && j < chars.len() {
                        name.push(chars[j].1);
                        j += 1;
                    } else if ch == q {
                        break;
                    } else {
                        name.push(ch);
                    }
                }
                if !name.is_empty() {
                    out.push(name);
                }
                i = j;
                continue;
            }
            i += 3;
            continue;
        }
        i += 1;
    }
    out
}

/// The part of a Ruby line before its comment, with quoted strings kept whole, so an
/// opener is judged on the code alone (`group(:test) do # test tools` opens its block).
fn code_before_comment(line: &str) -> &str {
    let mut quote = None;
    let mut chars = line.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if let Some(q) = quote {
            if c == '\\' {
                chars.next();
            } else if c == q {
                quote = None;
            }
            continue;
        }
        match c {
            '#' => return &line[..i],
            '\'' | '"' => quote = Some(c),
            _ => {}
        }
    }
    line
}

/// Whether the `{` that follows `before` opens a `group` body: a `group` call
/// (`group :test`, `group(:test)`) since the last delimiter marks it. A `do` group's
/// braces are ordinary hash frames, and a `group` inside a quoted string or after a
/// `#` is not a call.
fn is_group_opener(before: &str, do_block: bool) -> bool {
    if do_block {
        return false;
    }
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let mut quote = None;
    let mut chars = before.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if let Some(q) = quote {
            if c == '\\' {
                chars.next();
            } else if c == q {
                quote = None;
            }
            continue;
        }
        match c {
            '#' => break,
            '\'' | '"' => quote = Some(c),
            'g' if before[i..].starts_with("group") => {
                let before_ok = i == 0 || !word(before[..i].chars().next_back().unwrap_or(' '));
                let after = before[i + 5..].chars().next();
                if before_ok && after.is_none_or(|n| !word(n)) {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

/// The `gem` calls in one stretch of a line (between two structural braces), read with
/// the group context of that stretch. `inline_gems` skips comments and unrelated strings,
/// so a decoy `gem` in a quoted string does not count.
fn add_segment_gems(segment: &str, in_group: bool, deps: &mut Vec<String>, dev: &mut Vec<String>) {
    let grouped = in_group || has_inline_group(segment);
    for name in inline_gems(segment) {
        if grouped {
            dev.push(name);
        } else {
            deps.push(name);
        }
    }
}

fn any_group(do_frames: &[bool], brace_frames: &[bool]) -> bool {
    do_frames.iter().any(|f| *f) || brace_frames.iter().any(|f| *f)
}

/// `spec.add_dependency "name"` and `gem "name"` lines. A gem inside a `group` block is a
/// development one. Blocks nest (`platform :mri do ... end`), so the group ends at its own
/// `end`, not at the first one: otherwise every gem after a nested block is read as a runtime
/// dependency. A group written with braces ends at its matching `}` instead.
fn gem_names(text: &str) -> (Vec<String>, Vec<String>) {
    static SPEC: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let spec = SPEC.get_or_init(|| {
        regex::Regex::new(r#"\badd_(runtime_|development_)?dependency\s*\(?\s*['"]([^'"]+)['"]"#)
            .expect("valid regex")
    });
    let (mut deps, mut dev) = (Vec::new(), Vec::new());
    // One frame per open block, `true` for a `group` frame: `do`/`end` frames and brace
    // frames are separate stacks, since each closer ends only its own kind. A stack, not a
    // single marker, so a nested `group` never replaces the enclosing one, and closing
    // the inner group leaves the outer one active.
    let mut do_frames: Vec<bool> = Vec::new();
    let mut brace_frames: Vec<bool> = Vec::new();
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('#') {
            continue;
        }
        let events = brace_events(t);
        let group_line = t.starts_with("group ") || t.starts_with("group(");
        // The actual delimiter decides the frame: a group whose line carries a trailing
        // options hash and a `do` is a `do` group, and its balanced hash braces are
        // ordinary frames that open and close on the same line.
        let do_block = opens_a_block(code_before_comment(t).trim_end());
        if t == "end" || t.starts_with("end ") {
            do_frames.pop();
        }
        if do_block {
            do_frames.push(group_line);
        }
        // Walk the delimiters in source order: a `}` closes the active group before a
        // later `{` on the same line opens a new frame. The gems in each stretch of code
        // are read with the group context of that stretch, so a one-line group's body is
        // development-only while a statement after its `}` (`gem "rack"`) is a runtime
        // dependency, and a second group on the line keeps its own body in its frame.
        let mut cursor = 0usize;
        for (pos, brace) in &events {
            let segment = &t[cursor..*pos];
            add_segment_gems(
                segment,
                any_group(&do_frames, &brace_frames),
                &mut deps,
                &mut dev,
            );
            if *brace == '{' {
                brace_frames.push(is_group_opener(segment, do_block));
            } else {
                brace_frames.pop();
            }
            cursor = *pos + 1;
        }
        add_segment_gems(
            &t[cursor..],
            any_group(&do_frames, &brace_frames),
            &mut deps,
            &mut dev,
        );
        if let Some(c) = spec.captures(t) {
            if c.get(1).is_some_and(|m| m.as_str() == "development_") {
                dev.push(c[2].to_string());
            } else {
                deps.push(c[2].to_string());
            }
        }
    }
    (deps, dev)
}

pub fn discover(root: &Path) -> Result<Workspace> {
    let mut packages: Vec<Package> = Vec::new();
    let mut files = Vec::new();
    let walker = crate::walk::filtered(root, |e| {
        !(e.file_type().is_some_and(|t| t.is_dir())
            && SKIP_DIRS.contains(&e.file_name().to_string_lossy().as_ref()))
    })
    .hidden(true)
    .require_git(false)
    .build();
    for entry in walker.flatten() {
        if !entry.file_type().is_some_and(|t| t.is_file()) {
            continue;
        }
        let Ok(rel) = entry.path().strip_prefix(root) else {
            continue;
        };
        let rel = rel.to_string_lossy().replace('\\', "/");
        let name = rel.rsplit('/').next().unwrap_or(&rel);
        let dir = rel
            .rsplit_once('/')
            .map_or(String::new(), |(d, _)| d.to_string());
        if name.ends_with(".gemspec") || name == "Gemfile" {
            let text = std::fs::read_to_string(entry.path()).unwrap_or_default();
            let (deps, dev) = gem_names(&text);
            if let Some(p) = packages.iter_mut().find(|p| p.dir == dir) {
                p.deps.extend(deps);
                p.dev_deps.extend(dev);
                if name.ends_with(".gemspec") {
                    p.name = name.trim_end_matches(".gemspec").to_string();
                }
            } else {
                packages.push(Package {
                    name: if name.ends_with(".gemspec") {
                        name.trim_end_matches(".gemspec").to_string()
                    } else if dir.is_empty() {
                        root.file_name()
                            .map_or_else(|| "root".into(), |n| n.to_string_lossy().into_owned())
                    } else {
                        dir.clone()
                    },
                    src_root: if root.join(&dir).join("lib").is_dir() {
                        join(&dir, "lib")
                    } else {
                        dir.clone()
                    },
                    dir,
                    deps,
                    dev_deps: dev,
                    namespaces: Vec::new(),
                });
            }
        } else if name.ends_with(".rb") {
            let is_test = name.ends_with("_test.rb")
                || name.ends_with("_spec.rb")
                || name.starts_with("test_")
                || rel
                    .split('/')
                    .any(|p| matches!(p, "test" | "spec" | "features"));
            files.push((
                rel,
                if is_test {
                    FileKind::Test
                } else {
                    FileKind::Source
                },
            ));
        }
    }
    if !packages.iter().any(|p| p.dir.is_empty()) {
        packages.push(Package {
            name: root
                .file_name()
                .map_or_else(|| "root".into(), |n| n.to_string_lossy().into_owned()),
            dir: String::new(),
            src_root: if root.join("lib").is_dir() {
                "lib".into()
            } else {
                String::new()
            },
            deps: Vec::new(),
            dev_deps: Vec::new(),
            namespaces: Vec::new(),
        });
    }
    packages.sort_by(|a, b| a.dir.cmp(&b.dir));
    files.sort_by(|a, b| a.0.cmp(&b.0));
    let files = files
        .into_iter()
        .map(|(path, kind)| {
            let package = packages
                .iter()
                .enumerate()
                .filter(|(_, p)| p.dir.is_empty() || path.starts_with(&format!("{}/", p.dir)))
                .max_by_key(|(_, p)| p.dir.len())
                .map_or(0, |(i, _)| i);
            SourceFile {
                path,
                package,
                kind,
            }
        })
        .collect();
    Ok(Workspace { packages, files })
}

fn join(dir: &str, rest: &str) -> String {
    if dir.is_empty() {
        rest.to_string()
    } else {
        format!("{dir}/{rest}")
    }
}

// ---- risks and imports -----------------------------------------------------------------------

const CORE_CLASSES: &[&str] = &[
    "String",
    "Array",
    "Hash",
    "Integer",
    "Float",
    "Numeric",
    "Object",
    "Kernel",
    "Symbol",
    "NilClass",
    "Comparable",
    "Enumerable",
    "Module",
    "Class",
    "Time",
    "Range",
    "Proc",
];

const METAPROGRAMMING: &[&str] = &[
    "define_method",
    "method_missing",
    "respond_to_missing?",
    "instance_variable_set",
    "instance_variable_get",
    "class_eval",
    "module_eval",
    "instance_eval",
    "const_set",
    "remove_method",
    "alias_method",
    "prepend",
    "refine",
];

pub fn scan(source: &str) -> FileFacts {
    let mut facts = FileFacts {
        loc: syntax::loc(source, crate::lang::Lang::Ruby),
        ..FileFacts::default()
    };
    let Some(tree) = syntax::parse(&language(), source) else {
        return facts;
    };
    let root = tree.root_node();
    facts.parse_errors = usize::from(root.has_error());
    let add = |facts: &mut FileFacts, risk: Risk, node: Node| {
        facts
            .risks
            .entry(risk)
            .or_default()
            .push(syntax::line(node))
    };
    syntax::walk(root, |node| match node.kind() {
        "call" => {
            let method = node
                .child_by_field_name("method")
                .map_or("", |m| text(m, source));
            let has_receiver = node.child_by_field_name("receiver").is_some();
            match method {
                "require" | "require_relative" | "load" if !has_receiver => {
                    let arg = node
                        .child_by_field_name("arguments")
                        .and_then(|a| named_children(a).into_iter().next());
                    match arg {
                        Some(a) if a.kind() == "string" && !text(a, source).contains("#{") => {
                            let spec = text(a, source).trim_matches(|c| c == '"' || c == '\'');
                            facts.imports.push(Import {
                                specifier: if method == "require_relative" {
                                    format!("./{spec}")
                                } else {
                                    spec.to_string()
                                },
                                type_only: false,
                                dynamic: false,
                            });
                        }
                        _ => add(&mut facts, Risk::DynamicCode, node),
                    }
                }
                "eval" | "instance_exec" | "class_exec" => add(&mut facts, Risk::DynamicCode, node),
                "send" | "public_send" | "__send__" | "method" | "const_get" | "respond_to?"
                | "is_a?" | "kind_of?" | "instance_of?" => add(&mut facts, Risk::Reflection, node),
                m if METAPROGRAMMING.contains(&m) => add(&mut facts, Risk::Monkeypatching, node),
                "each" | "map" | "each_with_index" | "times" | "each_char" | "select"
                | "reduce" | "inject" | "each_with_object" | "flat_map" => facts.loops += 1,
                "sort_by" | "sort" | "uniq" | "group_by" | "tally" => {
                    add(&mut facts, Risk::OrderedCollections, node)
                }
                "new"
                    if node.child_by_field_name("receiver").is_some_and(|r| {
                        matches!(text(r, source), "Thread" | "Mutex" | "Queue" | "Ractor")
                    }) =>
                {
                    add(&mut facts, Risk::Concurrency, node)
                }
                "new"
                    if node
                        .child_by_field_name("receiver")
                        .is_some_and(|r| text(r, source) == "Regexp") =>
                {
                    add(&mut facts, Risk::DynamicRegex, node)
                }
                "to_json" | "parse" | "generate" if text(node, source).contains("JSON") => {
                    add(&mut facts, Risk::Json, node)
                }
                "raise" | "fail" => add(&mut facts, Risk::Exceptions, node),
                _ => {}
            }
        }
        "class" | "module" => {
            if node.child_by_field_name("superclass").is_some() {
                add(&mut facts, Risk::ClassInheritance, node);
            }
            // Reopening a core class changes it for every caller.
            let name = node
                .child_by_field_name("name")
                .map_or("", |n| text(n, source));
            if CORE_CLASSES.contains(&name) && node.parent().is_some_and(|p| p.kind() == "program")
            {
                add(&mut facts, Risk::Monkeypatching, node);
            }
        }
        "singleton_class" => add(&mut facts, Risk::Monkeypatching, node),
        "regex" => {
            let pattern = text(node, source);
            let body = pattern
                .strip_prefix('/')
                .and_then(|p| p.rsplit_once('/'))
                .map_or(pattern, |(b, _)| b);
            // Onigmo's \h is hex, not horizontal space; other features need fancy-regex.
            if regex_needs_fancy(body, "") || body.contains("\\h") {
                add(&mut facts, Risk::RegexSyntax, node);
            }
        }
        "element_reference" => add(&mut facts, Risk::StringOffsets, node),
        "binary" | "operator_assignment" => {
            let op = node
                .child_by_field_name("operator")
                .map_or("", |o| text(o, source));
            match op {
                "/" | "%" | "/=" | "%=" => add(&mut facts, Risk::DivisionSemantics, node),
                "**" | "<<" | "**=" | "<<=" => add(&mut facts, Risk::IntegerSemantics, node),
                _ => {}
            }
        }
        "rescue" | "ensure" => add(&mut facts, Risk::Exceptions, node),
        "block" | "do_block" | "lambda" | "block_parameter" => {
            add(&mut facts, Risk::Callbacks, node)
        }
        "yield" => add(&mut facts, Risk::Generators, node),
        "nil" => add(&mut facts, Risk::NullReferences, node),
        "hash" => add(&mut facts, Risk::OrderedCollections, node),
        "while" | "until" | "for" => facts.loops += 1,
        "method" | "singleton_method" => add(&mut facts, Risk::DynamicTyping, node),
        _ => {}
    });
    facts
}

/// Whether the file holds a regex literal, wherever it sits: a `case` pattern (`when /…/`), a
/// `%r` with any delimiter, an argument or an operand. A literal is its own syntax, so this asks
/// the grammar instead of reading the text for the shapes a file might use; `risks::uses_regex`
/// adds the calls that take a pattern from somewhere else (`s.match?(pattern)`, `Regexp.new`).
pub fn uses_regex(source: &str) -> bool {
    let Some(tree) = syntax::parse(&language(), source) else {
        return false;
    };
    let mut found = false;
    syntax::walk(tree.root_node(), |node| {
        found = found || node.kind() == "regex";
    });
    found
}

/// Ruby's standard library and default gems: no crate needed to replace a `require` of them.
const STDLIB: &[&str] = &[
    "json",
    "set",
    "time",
    "date",
    "securerandom",
    "digest",
    "base64",
    "erb",
    "fileutils",
    "pathname",
    "tempfile",
    "stringio",
    "strscan",
    "uri",
    "net/http",
    "open3",
    "optparse",
    "logger",
    "yaml",
    "psych",
    "csv",
    "bigdecimal",
    "forwardable",
    "singleton",
    "observer",
    "English",
    "shellwords",
    "zlib",
    "socket",
    "timeout",
    "benchmark",
    "pp",
    "prettyprint",
    "ostruct",
    "open-uri",
    "tmpdir",
    "etc",
    "io/console",
    "monitor",
    "weakref",
    "objspace",
    "ripper",
    "coverage",
    "digest/sha2",
    "digest/md5",
    "openssl",
    "cgi",
    "rbconfig",
];

pub fn resolve(
    from: &str,
    spec: &str,
    index: &HashMap<&str, usize>,
    ws: &Workspace,
) -> super::Resolution {
    let with_ext = |p: &str| {
        if p.ends_with(".rb") {
            p.to_string()
        } else {
            format!("{p}.rb")
        }
    };
    if let Some(rel) = spec.strip_prefix("./") {
        let dir = from.rsplit_once('/').map_or("", |(d, _)| d);
        if let Some(path) = normalize(&join(dir, &with_ext(rel)))
            && let Some(i) = index.get(path.as_str())
        {
            return super::Resolution::File(*i);
        }
        return super::Resolution::Unresolved;
    }
    for p in &ws.packages {
        let candidate = join(&p.src_root, &with_ext(spec));
        if let Some(i) = index.get(candidate.as_str()) {
            return super::Resolution::File(*i);
        }
    }
    if STDLIB.contains(&spec) || STDLIB.contains(&spec.split('/').next().unwrap_or(spec)) {
        return super::Resolution::Stdlib;
    }
    super::Resolution::External(spec.split('/').next().unwrap_or(spec).to_string())
}

fn normalize(path: &str) -> Option<String> {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            _ => parts.push(part),
        }
    }
    Some(parts.join("/"))
}

/// Rust counterparts of common gems.
pub fn lookup(gem: &str) -> Option<CrateMatch> {
    crate::crates::find("ruby", gem)
}

// ---- exports ---------------------------------------------------------------------------------

/// A YARD type list (`String, nil`, `Array<Integer>`, `Hash{String => Integer}`) in the dialect.
pub fn yard_to_ts(types: &str) -> String {
    let parts = split_top(types, ',');
    if parts.len() > 1 {
        let mut mapped = Vec::new();
        for p in &parts {
            let t = yard_to_ts(p);
            if !mapped.contains(&t) {
                mapped.push(t);
            }
        }
        return mapped.join(" | ");
    }
    let t = types.trim();
    if let Some(inner) = t.strip_prefix("Array<").and_then(|r| r.strip_suffix('>')) {
        let inner = yard_to_ts(inner);
        return if inner.contains(' ') {
            format!("({inner})[]")
        } else {
            format!("{inner}[]")
        };
    }
    if let Some(inner) = t.strip_prefix("Hash{").and_then(|r| r.strip_suffix('}'))
        && let Some((k, v)) = inner.split_once("=>")
    {
        let key = yard_to_ts(k);
        return if key == "string" {
            format!("Record<string, {}>", yard_to_ts(v))
        } else {
            "unknown".into()
        };
    }
    match t {
        "String" => "string".into(),
        "Integer" | "Fixnum" | "Bignum" => "int".into(),
        "Float" | "Numeric" => "number".into(),
        "Boolean" | "TrueClass" | "FalseClass" | "true" | "false" | "Bool" => "boolean".into(),
        "nil" | "NilClass" | "void" => "undefined".into(),
        "Array" => "unknown[]".into(),
        "Symbol" => "string".into(),
        _ => "unknown".into(),
    }
}

fn split_top(text: &str, sep: char) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut current = String::new();
    for c in text.chars() {
        match c {
            '<' | '{' | '(' | '[' => depth += 1,
            '>' | '}' | ')' | ']' => depth -= 1,
            _ if c == sep && depth == 0 => {
                out.push(current.trim().to_string());
                current.clear();
                continue;
            }
            _ => {}
        }
        current.push(c);
    }
    if !current.trim().is_empty() {
        out.push(current.trim().to_string());
    }
    out
}

/// The comment lines right above line `row` (0-based), top to bottom.
fn doc_above(lines: &[&str], row: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = row;
    while i > 0 {
        i -= 1;
        let l = lines[i].trim();
        if let Some(c) = l.strip_prefix('#') {
            out.push(c.trim().to_string());
        } else {
            break;
        }
    }
    out.reverse();
    out
}

/// The first constant a default reads (`SEP`, `Core::SEP`, the `DEFAULTS` of `DEFAULTS[:sep]`),
/// written as in the source.
fn first_constant<'a>(node: Node, source: &'a str) -> Option<&'a str> {
    if matches!(node.kind(), "constant" | "scope_resolution") {
        return Some(text(node, source));
    }
    let mut cursor = node.walk();
    let children: Vec<Node> = node.named_children(&mut cursor).collect();
    children.into_iter().find_map(|c| first_constant(c, source))
}

/// The dialect type of a literal default (`"-"`, `0`, `1.5`, `true`, `[]`).
fn literal_type(value: &str) -> Option<&'static str> {
    let v = value.trim();
    if v.starts_with('"') || v.starts_with('\'') {
        Some("string")
    } else if v == "true" || v == "false" {
        Some("boolean")
    } else if syntax::integer_literal(v, true) {
        Some("int")
    } else if syntax::float_literal(v) {
        Some("number")
    } else {
        None
    }
}

fn method_fn(
    path: &str,
    module: &str,
    node: Node,
    source: &str,
    lines: &[&str],
) -> Option<ExportedFn> {
    let name = text(node.child_by_field_name("name")?, source).to_string();
    let doc = doc_above(lines, node.start_position().row);
    let yard_param = |p: &str| {
        doc.iter().find_map(|l| {
            let rest = l.strip_prefix("@param ")?;
            // YARD takes the name and the type in either order: `@param name [Type]` and
            // `@param [Type] name`.
            let (pname, types) = if rest.trim_start().starts_with('[') {
                let close = rest.trim_start().find(']')?;
                let types = &rest.trim_start()[1..close];
                let after = rest.trim_start()[close + 1..].trim_start();
                let pname = after.split_whitespace().next()?;
                (pname, types)
            } else {
                let (pname, rest) = rest.split_once(' ')?;
                let types = rest.trim().strip_prefix('[')?.split(']').next()?;
                (pname, types)
            };
            if pname.trim_start_matches(':').trim_end_matches(':') != p {
                return None;
            }
            Some(yard_to_ts(types))
        })
    };
    let returns = doc
        .iter()
        .find_map(|l| {
            let rest = l.strip_prefix("@return ")?.trim().strip_prefix('[')?;
            Some(yard_to_ts(rest.split(']').next()?))
        })
        .unwrap_or_else(|| "unknown".into());
    let mut blocker = None;
    // `?` and `!` are valid Ruby method suffixes: `exports()` gives them a Rust name that
    // drops or suffixes the punctuation. `=` still names a setter, not a module function.
    if name.ends_with('=')
        || !name
            .chars()
            .next()
            .is_some_and(|c| c.is_lowercase() || c == '_')
    {
        blocker = Some(format!("`{name}` is not a plain method name"));
    }
    let mut params = Vec::new();
    let mut signature = String::new();
    if let Some(list) = node.child_by_field_name("parameters") {
        let list_text = text(list, source);
        signature = list_text
            .strip_prefix('(')
            .and_then(|t| t.strip_suffix(')'))
            .unwrap_or(list_text)
            .to_string();
        for p in named_children(list) {
            let pname = p.child_by_field_name("name").map_or_else(
                || text(p, source).to_string(),
                |n| text(n, source).to_string(),
            );
            let value_node = p.child_by_field_name("value");
            // The wrapper and the shadow define the method outside the original's module, so a
            // constant the default reads is not found there.
            if let Some(constant) = value_node.and_then(|v| first_constant(v, source)) {
                blocker.get_or_insert_with(|| {
                    format!("has a default that names a constant (`{constant}`)")
                });
            }
            let value = value_node.map(|v| text(v, source).to_string());
            let (keyword_only, optional) = match p.kind() {
                "identifier" => (false, false),
                "optional_parameter" => (false, true),
                "keyword_parameter" => (true, value.is_some()),
                "splat_parameter" => {
                    blocker.get_or_insert_with(|| "takes `*args`".into());
                    (false, true)
                }
                "hash_splat_parameter" => {
                    blocker.get_or_insert_with(|| "takes `**options`".into());
                    (false, true)
                }
                "block_parameter" => {
                    blocker.get_or_insert_with(|| "takes a block".into());
                    continue;
                }
                _ => {
                    blocker.get_or_insert_with(|| format!("parameter `{}`", text(p, source)));
                    continue;
                }
            };
            let mut ts_type = yard_param(&pname)
                .or_else(|| value.as_deref().and_then(literal_type).map(str::to_string))
                .unwrap_or_else(|| "unknown".into());
            if value.as_deref() == Some("nil") && !ts_type.contains("undefined") {
                ts_type = format!("{ts_type} | undefined");
            }
            params.push(Param {
                name: pname,
                ts_type,
                optional,
                default: value,
                keyword_only,
                ..Default::default()
            });
        }
    }
    infer_numbers(&mut params, node, source);
    // A method that yields takes a block, even without `&block`.
    if let Some(body) = node.child_by_field_name("body") {
        let mut yields = false;
        syntax::walk(body, |n| yields |= n.kind() == "yield");
        if yields {
            blocker.get_or_insert_with(|| "yields to a block".into());
        }
    }
    // The type table maps `Symbol` to `string`, so the original would only ever be called with
    // Strings, and a Symbol result would be compared as a String.
    if blocker.is_none()
        && doc
            .iter()
            .any(|l| (l.starts_with("@param") || l.starts_with("@return")) && l.contains("Symbol"))
    {
        blocker = Some("takes or returns a Symbol: the recording would use Strings".into());
    }
    if blocker.is_none() {
        let names: Vec<&str> = params.iter().map(|p| p.name.as_str()).collect();
        blocker = super::effects::function_reason(super::Lang::Ruby, &names, text(node, source));
    }
    let (mutates, prints) =
        crate::ts::exports::observed_effects(super::Lang::Ruby, &params, text(node, source));
    Some(ExportedFn {
        mutates,
        prints,
        name,
        file: path.to_string(),
        line: syntax::line(node),
        params,
        returns,
        prototype: Some(format!(
            "{module}.{}({signature})",
            text(node.child_by_field_name("name")?, source)
        )),
        blocker,
        ..Default::default()
    })
}

/// Parameters without a YARD type that the body uses in arithmetic become `number`.
fn infer_numbers(params: &mut [Param], node: Node, source: &str) {
    let Some(body) = node.child_by_field_name("body") else {
        return;
    };
    let mut numeric: Vec<String> = Vec::new();
    syntax::walk(body, |n| {
        if n.kind() != "binary" {
            return;
        }
        let op = n
            .child_by_field_name("operator")
            .map_or("", |o| text(o, source));
        let (Some(l), Some(r)) = (
            n.child_by_field_name("left"),
            n.child_by_field_name("right"),
        ) else {
            return;
        };
        let literal = |x: Node| matches!(x.kind(), "integer" | "float");
        if matches!(op, "-" | "*" | "/" | "**")
            || (matches!(op, "+" | "<" | ">" | "<=" | ">=") && (literal(l) || literal(r)))
            || (op == "%" && literal(l))
        {
            for side in [l, r] {
                if side.kind() == "identifier" {
                    numeric.push(text(side, source).to_string());
                }
            }
        }
    });
    for p in params
        .iter_mut()
        .filter(|p| p.ts_type == "unknown" && numeric.contains(&p.name))
    {
        p.ts_type = "number".into();
    }
}

/// Module functions: `def self.name` in a module or class, and methods after `module_function`,
/// in a module that calls `extend self`, or inside `class << self`. The receiver goes into
/// `prototype` as `Module::Path.name(...)`.
pub fn exports(path: &str, source: &str) -> Vec<ExportedFn> {
    if !path.ends_with(".rb") {
        return Vec::new();
    }
    let Some(tree) = syntax::parse(&language(), source) else {
        return Vec::new();
    };
    let lines: Vec<&str> = source.lines().collect();
    let mut out = Vec::new();
    for child in named_children(tree.root_node()) {
        if matches!(child.kind(), "module" | "class") {
            namespace(path, child, source, &lines, &mut Vec::new(), &mut out);
        }
    }
    out.sort_by_key(|f| f.line);
    assign_rust_names(&mut out);
    out
}

/// `save!` and `empty?` keep their Ruby names in `name`; their Rust functions cannot contain the
/// punctuation. Strip the suffix, and add `_bang` or `_predicate` only when the plain name is
/// also exported (or when another generated name would otherwise collide).
fn assign_rust_names(fns: &mut [ExportedFn]) {
    let base = |name: &str| crate::bridge::snake_case(name.trim_end_matches(['?', '!']));
    let bases: Vec<String> = fns.iter().map(|f| base(&f.name)).collect();
    let mut counts: HashMap<String, usize> = HashMap::new();
    for b in &bases {
        *counts.entry(b.clone()).or_default() += 1;
    }
    let mut used: HashSet<String> = fns
        .iter()
        .filter(|f| !f.name.ends_with('?') && !f.name.ends_with('!'))
        .map(|f| crate::bridge::snake_case(&f.name))
        .collect();
    for (f, base) in fns.iter_mut().zip(bases) {
        let suffix = if f.name.ends_with('?') {
            "_predicate"
        } else if f.name.ends_with('!') {
            "_bang"
        } else {
            continue;
        };
        let mut candidate = if counts.get(&base).copied().unwrap_or(0) == 1 {
            base.clone()
        } else {
            format!("{base}{suffix}")
        };
        let mut n = 2;
        while !used.insert(candidate.clone()) {
            candidate = format!("{base}{suffix}_{n}");
            n += 1;
        }
        f.rust_name = Some(candidate);
    }
}

/// The module functions of one `module` or `class`, and of the namespaces nested in it.
fn namespace(
    path: &str,
    node: Node,
    source: &str,
    lines: &[&str],
    scope: &mut Vec<String>,
    out: &mut Vec<ExportedFn>,
) {
    let Some(name) = node.child_by_field_name("name") else {
        return;
    };
    scope.push(text(name, source).to_string());
    let receiver = scope.join("::");
    let is_module = node.kind() == "module";
    let body = node
        .child_by_field_name("body")
        .map(named_children)
        .unwrap_or_default();
    // Unlike `module_function`, `extend self` covers the methods defined before it too.
    let extend_self = is_module
        && body
            .iter()
            .any(|i| i.kind() == "call" && is_extend_self(text(*i, source)));
    let mut module_function = false;
    let mut private = false;
    let mut hidden: Vec<String> = Vec::new();
    // Constants of this module holding a symbol list, for `private_class_method(*NAMES)`.
    let mut constants: HashMap<String, Vec<String>> = HashMap::new();
    let mut private_names: Vec<String> = Vec::new();
    let mut extended: Vec<String> = Vec::new();
    let mut found = Vec::new();
    // Instance methods so far, for `module_function :name` after them.
    let mut instance: Vec<Node> = Vec::new();
    for item in body {
        match item.kind() {
            "identifier" if text(item, source) == "module_function" && is_module => {
                module_function = true;
            }
            "identifier" if matches!(text(item, source), "private" | "protected") => {
                private = true;
                module_function = false;
            }
            "identifier" if text(item, source) == "public" => {
                private = false;
                module_function = false;
            }
            "call" if text(item, source).starts_with("private_class_method") => {
                hidden.extend(visibility_symbols(item, source, &constants));
                // `private_class_method def self.save!` declares the method where it hides it, so a
                // later `public_class_method :save!` can publish it again.
                for m in inline_self_defs(item, source) {
                    if let Some(name) = m.child_by_field_name("name") {
                        hidden.push(text(name, source).to_string());
                    }
                    found.extend(method_fn(path, &receiver, m, source, lines));
                }
            }
            "call" if text(item, source).starts_with("public_class_method") => {
                let public = visibility_symbols(item, source, &constants);
                hidden.retain(|n| !public.contains(n));
                for m in inline_self_defs(item, source) {
                    found.extend(method_fn(path, &receiver, m, source, lines));
                }
            }
            "assignment" => {
                // A constant holding the names a later `private_class_method(*NAMES)` splats.
                if let (Some(left), Some(right)) = (
                    item.child_by_field_name("left"),
                    item.child_by_field_name("right"),
                ) && left.kind() == "constant"
                {
                    let mut names = Vec::new();
                    listed_names(right, source, &constants, &mut names);
                    if !names.is_empty() {
                        constants.insert(text(left, source).to_string(), names);
                    }
                }
            }
            "call"
                if matches!(
                    text(item, source)
                        .split(|c: char| c.is_whitespace() || c == '(')
                        .next(),
                    Some("private" | "protected")
                ) =>
            {
                private_names.extend(symbols(text(item, source)));
            }
            "call"
                if text(item, source)
                    .split(|c: char| c.is_whitespace() || c == '(')
                    .next()
                    == Some("public") =>
            {
                let public = symbols(text(item, source));
                private_names.retain(|n| !public.contains(n));
            }
            "call" if is_module && text(item, source).starts_with("module_function") => {
                // Exact symbols: `:soundex_str` must not also name `soundex`.
                let named = symbols(text(item, source));
                for m in &instance {
                    let name = m
                        .child_by_field_name("name")
                        .map_or("", |n| text(n, source));
                    if named.iter().any(|s| s == name) {
                        found.extend(method_fn(path, &receiver, *m, source, lines));
                    }
                }
            }
            "singleton_method"
                if item
                    .child_by_field_name("object")
                    .is_some_and(|o| text(o, source) == "self") =>
            {
                found.extend(method_fn(path, &receiver, item, source, lines));
            }
            "method" if (module_function || extend_self) && !private => {
                let before = found.len();
                found.extend(method_fn(path, &receiver, item, source, lines));
                if !module_function {
                    extended.extend(found[before..].iter().map(|f| f.name.clone()));
                }
            }
            "method" if !private => instance.push(item),
            "singleton_class" => {
                let mut private_here = false;
                for m in item
                    .child_by_field_name("body")
                    .map(named_children)
                    .unwrap_or_default()
                {
                    if m.kind() == "identifier" && text(m, source) == "private" {
                        private_here = true;
                    }
                    if m.kind() == "method" && !private_here {
                        found.extend(method_fn(path, &receiver, m, source, lines));
                    }
                }
            }
            "module" | "class" => namespace(path, item, source, lines, scope, out),
            _ => {}
        }
    }
    found.retain(|f| !hidden.contains(&f.name));
    found.retain(|f| !(extended.contains(&f.name) && private_names.contains(&f.name)));
    found.sort_by_key(|f| f.line);
    out.extend(found);
    scope.pop();
}

/// Ruby's operator method names, longest first so `:[]=` is not read as `[]`.
const OPERATORS: [&str; 28] = [
    "[]=", "===", "<=>", "[]", "==", "=~", "!=", "!~", "<=", ">=", "<<", ">>", "**", "+@", "-@",
    "+", "-", "*", "/", "%", "<", ">", "!", "~", "&", "|", "^", "`",
];

/// The symbol literals a call names (`private :a, :b`), with a method name's `?`, `!` or `=`
/// suffix kept (`:save!` is `save!`) and operator names whole (`:+`, `:[]=`). Skips `Foo::Bar`
/// and `key:`, and a hash rocket (`:a=>1`) ends at `a`.
fn symbols(call: &str) -> Vec<String> {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let chars: Vec<char> = call.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let colon = chars[i] == ':' && (i == 0 || !(chars[i - 1] == ':' || word(chars[i - 1])));
        if !colon {
            i += 1;
            continue;
        }
        if !chars
            .get(i + 1)
            .is_some_and(|&c| c.is_alphabetic() || c == '_')
        {
            let rest: String = chars[i + 1..].iter().take(3).collect();
            match OPERATORS.iter().find(|op| rest.starts_with(**op)) {
                Some(op) => {
                    out.push((*op).to_string());
                    i += 1 + op.chars().count();
                }
                None => i += 1,
            }
            continue;
        }
        let mut end = i + 1;
        while chars.get(end).is_some_and(|&c| word(c)) {
            end += 1;
        }
        let suffix = match chars.get(end) {
            Some('?' | '!') => true,
            Some('=') => !matches!(chars.get(end + 1), Some('>' | '=' | '~')),
            _ => false,
        };
        if suffix {
            end += 1;
        }
        out.push(chars[i + 1..end].iter().collect());
        i = end;
    }
    out
}

/// The method names a `private_class_method` or `public_class_method` call names, read from its
/// arguments: `:a`, `:"a!"`, `:'a'`, `"a!"`, `%i[a b]`, `%w[a b]`, `[:a, :b]`, and a splat of one
/// of those or of a constant of one (`*NAMES`).
fn visibility_symbols(
    call: Node,
    source: &str,
    constants: &HashMap<String, Vec<String>>,
) -> Vec<String> {
    let mut out = Vec::new();
    for arg in call
        .child_by_field_name("arguments")
        .map(named_children)
        .unwrap_or_default()
    {
        listed_names(arg, source, constants, &mut out);
    }
    out
}

/// The names `node` amounts to, as a symbol or a list of them. A name it cannot read from the
/// source (an interpolated `%I`, a splat of something that is not a constant of this module) is
/// left out rather than guessed.
fn listed_names(
    node: Node,
    source: &str,
    constants: &HashMap<String, Vec<String>>,
    out: &mut Vec<String>,
) {
    match node.kind() {
        "simple_symbol" => {
            if let Some(name) = text(node, source).strip_prefix(':') {
                out.push(name.to_string());
            }
        }
        // `:"save!"`, `:'save!'`, `"save!"` and a `%w[]` word: the name is not a word.
        "delimited_symbol" | "string" | "bare_string" => {
            let raw = text(node, source);
            let raw = raw.strip_prefix(':').unwrap_or(raw);
            if let Some(name) = literal_name(raw.trim()) {
                out.push(name.to_string());
            }
        }
        "bare_symbol" => {
            if let Some(name) = literal_name(text(node, source)) {
                out.push(name.to_string());
            }
        }
        // `%i[...]`, `%I[...]`, `%w[...]` and `%W[...]`.
        "symbol_array" | "string_array" | "array" => {
            for child in named_children(node) {
                listed_names(child, source, constants, out);
            }
        }
        "splat_argument" => {
            for child in named_children(node) {
                if child.kind() == "constant" {
                    if let Some(names) = constants.get(text(child, source)) {
                        out.extend(names.iter().cloned());
                    }
                } else {
                    listed_names(child, source, constants, out);
                }
            }
        }
        _ => {}
    }
}

/// The name a quoted symbol or string, or a `%w[]`/`%W[]` word, holds, without its quotes. `None`
/// for one that interpolates or is empty: its name is not known here.
fn literal_name(literal: &str) -> Option<&str> {
    let inner = literal
        .strip_prefix('"')
        .and_then(|r| r.strip_suffix('"'))
        .or_else(|| {
            literal
                .strip_prefix('\'')
                .and_then(|r| r.strip_suffix('\''))
        })
        .unwrap_or(literal);
    (!inner.is_empty() && !inner.contains("#{")).then_some(inner)
}

/// The `def self.x` a visibility call takes as its argument (`private_class_method def self.save!`):
/// declared where it is hidden, not a statement of the body.
fn inline_self_defs<'a>(call: Node<'a>, source: &str) -> Vec<Node<'a>> {
    call.child_by_field_name("arguments")
        .map(named_children)
        .unwrap_or_default()
        .into_iter()
        .filter(|arg| {
            arg.kind() == "singleton_method"
                && arg
                    .child_by_field_name("object")
                    .is_some_and(|o| text(o, source) == "self")
        })
        .collect()
}

/// `extend self` or `extend(self)`, not `extend OtherModule`.
fn is_extend_self(call: &str) -> bool {
    let call: String = call.split_whitespace().collect::<Vec<_>>().join(" ");
    matches!(call.as_str(), "extend self" | "extend(self)")
}

/// The receiver and method name of an export: `("Textkit::Words", "slugify")`.
pub fn receiver(f: &ExportedFn) -> (String, String) {
    let proto = f.prototype.as_deref().unwrap_or(&f.name);
    let head = proto.split('(').next().unwrap_or(proto);
    match head.rsplit_once('.') {
        Some((recv, name)) => (recv.to_string(), name.to_string()),
        None => ("Object".into(), f.name.clone()),
    }
}

/// The parameter list as written: `text, sep = "-", max: nil`.
pub fn signature(f: &ExportedFn) -> String {
    let proto = f.prototype.as_deref().unwrap_or("");
    proto
        .split_once('(')
        .map(|(_, rest)| rest.strip_suffix(')').unwrap_or(rest).to_string())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_literal_default_names_its_dialect_type() {
        // Quotes come first, so a numeric-looking string stays a string.
        assert_eq!(literal_type("'0'"), Some("string"));
        assert_eq!(literal_type("nil"), None);
        // Ruby allows underscores and a radix prefix in a literal (#1927).
        assert_eq!(literal_type("1_000"), Some("int"));
        assert_eq!(literal_type("0xff"), Some("int"));
        assert_eq!(literal_type("-0b11"), Some("int"));
        assert_eq!(literal_type("0o17"), Some("int"));
        assert_eq!(literal_type("0d12"), Some("int"));
        assert_eq!(literal_type("1_000.5"), Some("number"));
        assert_eq!(literal_type("1__0"), None);
        assert_eq!(literal_type("0x"), None);
        assert_eq!(literal_type("1_000_"), None);
    }

    #[test]
    fn a_numeric_default_with_separators_types_the_parameter() {
        let src = "module Pager\n  def self.cap(total, limit = 1_000)\n    total > limit ? limit : total\n  end\nend\n";
        let fns = exports("pager.rb", src);
        let types: Vec<&str> = fns[0].params.iter().map(|p| p.ts_type.as_str()).collect();
        assert_eq!(types, ["unknown", "int"], "{:?}", fns[0].params);
    }

    #[test]
    fn grouped_gems_in_parenthesized_group_go_to_dev_deps() {
        let gemfile = r#"source "https://rubygems.org"
gem "rake"
group(:test) do
  gem "rspec"
end
group(:development, :test) do
  gem "factory_bot"
end
group :test do
  gem "minitest"
end
gem "rack"
"#;
        let (deps, dev) = gem_names(gemfile);
        assert_eq!(deps, ["rake", "rack"]);
        assert_eq!(dev, ["rspec", "factory_bot", "minitest"]);
    }

    #[test]
    fn inline_group_options_go_to_dev_deps() {
        let gemfile = r#"source "https://rubygems.org"
gem "rack"
gem "rspec", group: :test
gem "debug", "~> 1.9", groups: [:development, :test]
gem "rubocop", :group => :development
gem "minitest", :groups => [:test]
gem("pry", :group=>:development)
gem "my_group"
gem "sinatra", require: "group: :test"
gem "puma" # group: :test
gem "faraday", my_group: :test
"#;
        let (deps, dev) = gem_names(gemfile);
        assert_eq!(deps, ["rack", "my_group", "sinatra", "puma", "faraday"]);
        assert_eq!(dev, ["rspec", "debug", "rubocop", "minitest", "pry"]);
    }

    #[test]
    fn grouped_gems_in_brace_group_go_to_dev_deps() {
        let gemfile = r#"source "https://rubygems.org"
group :test {
  gem "rspec"
}
gem "rake"
group(:test) {
  gem "minitest" # }
  gem "strung", path: "vendor/{strung}"
}
group(:test) { gem "inline" }
group(:test) { puts "gem \"decoy\""; gem "real" }
group(:test) { gem "noted" } # gem "fake"
group :test, { require: false } do
  gem "hashdo"
end
group(:test) do # test tools
  gem "commented"
end
group :test {
  group(:development) {
    gem "nested"
  }
  gem "outer"
}
gem "rack"
"#;
        let (deps, dev) = gem_names(gemfile);
        assert_eq!(deps, ["rake", "rack"]);
        assert_eq!(
            dev,
            [
                "rspec",
                "minitest",
                "strung",
                "inline",
                "real",
                "noted",
                "hashdo",
                "commented",
                "nested",
                "outer"
            ]
        );
    }

    #[test]
    fn inline_group_body_stops_at_its_brace_and_later_statements_are_runtime() {
        let gemfile = r#"source "https://rubygems.org"
group(:test) { gem "inline" } gem "rack"
group(:a) { gem "a" } group(:b) { gem "b" } gem "rack2"
group :test {
  gem "first"
} group :dev { gem "second" } gem "rack3"
"#;
        let (deps, dev) = gem_names(gemfile);
        assert_eq!(deps, ["rack", "rack2", "rack3"]);
        assert_eq!(dev, ["inline", "a", "b", "first", "second"]);
    }

    #[test]
    fn yard_takes_the_name_and_the_type_in_either_order() {
        let src = "module Pad\n  # @param text [String] the text\n  # @param width [Integer] the width\n  # @return [String]\n  def self.left(text, width) = text.rjust(width)\n\n  # @param [String] text the text\n  # @param [Integer] width the width\n  # @return [String]\n  def self.right(text, width) = text.ljust(width)\nend\n";
        let fns = exports("pad.rb", src);
        assert_eq!(fns.len(), 2, "{fns:?}");
        for f in &fns {
            let types: Vec<&str> = f.params.iter().map(|p| p.ts_type.as_str()).collect();
            assert_eq!(types, ["string", "int"], "{}: {:?}", f.name, f.params);
            assert_eq!(f.returns, "string", "{}", f.name);
        }
    }

    #[test]
    fn maps_yard_types() {
        assert_eq!(yard_to_ts("String, nil"), "string | undefined");
        assert_eq!(yard_to_ts("Array<Integer>"), "int[]");
        assert_eq!(yard_to_ts("Hash{String => Integer}"), "Record<string, int>");
        assert_eq!(yard_to_ts("true, false"), "boolean");
        assert_eq!(yard_to_ts("TrueClass, FalseClass"), "boolean");
        assert_eq!(yard_to_ts("Boolean, nil"), "boolean | undefined");
        assert_eq!(yard_to_ts("true, false, nil"), "boolean | undefined");
    }

    #[test]
    fn finds_module_functions() {
        let src = "module Textkit\n  # Slug.\n  # @param text [String]\n  # @return [String]\n  \
                   def self.slugify(text, sep = \"-\", max: nil)\n    text\n  end\n\n  \
                   def self.each_word(text)\n    yield text\n  end\n\n  \
                   module Nums\n    module_function\n\n    def clamp(v, lo = 0, hi = 10) = v\n\n    private\n\n    def helper = 1\n  end\n\n  \
                   class Stack\n    def push(x) = x\n  end\nend\n";
        let fns = exports("lib/textkit.rb", src);
        let names: Vec<(String, String)> = fns.iter().map(receiver).collect();
        assert_eq!(
            names,
            [
                ("Textkit".to_string(), "slugify".to_string()),
                ("Textkit".to_string(), "each_word".to_string()),
                ("Textkit::Nums".to_string(), "clamp".to_string()),
            ]
        );
        let slug = &fns[0];
        assert_eq!(slug.params[0].ts_type, "string");
        assert_eq!(slug.params[1].ts_type, "string");
        assert!(slug.params[2].keyword_only);
        assert_eq!(slug.params[2].ts_type, "unknown | undefined");
        assert_eq!(slug.returns, "string");
        assert_eq!(signature(slug), "text, sep = \"-\", max: nil");
        assert!(fns[1].blocker.is_some());
        assert_eq!(fns[2].params[1].ts_type, "int");
    }

    #[test]
    fn module_function_with_names_and_inferred_numbers() {
        let src = "module Shellwords\n  def shellsplit(line)\n    line\n  end\n  module_function :shellsplit\n\n  \
                   def helper(x) = x\n\n  def scale(x, factor)\n    x * factor\n  end\n  module_function :scale\nend\n";
        let fns = exports("lib/shellwords.rb", src);
        let names: Vec<&str> = fns.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["shellsplit", "scale"]);
        assert_eq!(fns[0].params[0].ts_type, "unknown");
        assert_eq!(fns[1].params[0].ts_type, "number");
    }

    #[test]
    fn module_function_symbol_that_extends_another_name_is_not_a_second_export() {
        // text gem's soundex.rb: `:soundex_str` used to match `soundex` as a substring.
        let src = "module Soundex\n  def soundex(s)\n    s\n  end\n  module_function :soundex\n\n  \
                   private\n\n  def soundex_str(s)\n    s\n  end\n  module_function :soundex_str\nend\n";
        let fns = exports("lib/soundex.rb", src);
        let names: Vec<&str> = fns.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["soundex"]);
    }

    #[test]
    fn module_function_symbols_keep_their_bang_and_setter_suffixes() {
        // `:save!` names `save!`, not `save`: exporting `save` again would stop `bridge`.
        let src = "module Store\n  def save(x)\n    x\n  end\n  module_function :save\n\n  \
                   def save!(x)\n    x\n  end\n  module_function :save!\nend\n";
        let fns = exports("lib/store.rb", src);
        let names: Vec<&str> = fns.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["save", "save!"]);
        assert_eq!(
            symbols("module_function :a, :b?, :c!, :d=, :e"),
            ["a", "b?", "c!", "d=", "e"]
        );
        assert_eq!(symbols("private :x=>1, Foo::Bar, key: :y"), ["x", "y"]);
    }

    #[test]
    fn predicate_and_bang_module_functions_get_a_valid_rust_name() {
        let src = "module Store\n  def self.save(x) = x\n  def self.save!(x) = x\n  \
                   def self.empty?(x) = x.empty?\nend\n";
        let fns = exports("lib/store.rb", src);
        let names: Vec<&str> = fns.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["save", "save!", "empty?"]);
        assert!(fns.iter().all(|f| f.blocker.is_none()), "{fns:?}");
        let rust: Vec<Option<&str>> = fns.iter().map(|f| f.rust_name.as_deref()).collect();
        assert_eq!(rust, [None, Some("save_bang"), Some("empty")]);
    }

    #[test]
    fn a_bang_method_alone_takes_the_plain_rust_name() {
        let src = "module Store\n  def self.save!(x) = x\nend\n";
        let fns = exports("lib/store.rb", src);
        assert_eq!(fns[0].name, "save!");
        assert_eq!(fns[0].rust_name.as_deref(), Some("save"));
        assert!(fns[0].blocker.is_none());
    }

    #[test]
    fn a_predicate_method_colliding_with_its_plain_name_gets_a_suffix() {
        let src = "module Store\n  def self.empty(x) = x\n  def self.empty?(x) = x.empty?\nend\n";
        let fns = exports("lib/store.rb", src);
        let rust: Vec<Option<&str>> = fns.iter().map(|f| f.rust_name.as_deref()).collect();
        assert_eq!(rust, [None, Some("empty_predicate")]);
    }

    #[test]
    fn private_class_method_hides_only_the_exact_symbol() {
        let src = "module Store\n  def self.save(x) = x\n  def self.save!(x) = x\n  \
                   def self.save_extra(x) = x\n  private_class_method :save!\nend\n";
        let fns = exports("lib/store.rb", src);
        let names: Vec<&str> = fns.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["save", "save_extra"]);
    }

    #[test]
    fn private_class_method_takes_every_named_symbol() {
        let src = "module Store\n  def self.save(x) = x\n  def self.save!(x) = x\n  \
                   def self.save_extra(x) = x\n  private_class_method :save, :save_extra\nend\n";
        let fns = exports("lib/store.rb", src);
        let names: Vec<&str> = fns.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["save!"]);
    }

    /// The names `exports` lists for a module of `save`, `save!` and `save_extra` with `call` in
    /// its body.
    fn exported_with(call: &str) -> Vec<String> {
        let src = format!(
            "module Store\n  def self.save(x) = x\n  def self.save!(x) = x\n  \
             def self.save_extra(x) = x\n  {call}\nend\n"
        );
        exports("lib/store.rb", &src)
            .iter()
            .map(|f| f.name.clone())
            .collect()
    }

    #[test]
    fn private_class_method_takes_an_inline_def() {
        // The def is an argument of the call, not a statement of the body: it is still declared
        // here, so it can be hidden (and published again below).
        let src = "module Store\n  def self.save(x) = x\n  \
                   private_class_method def self.save!(x) = x\nend\n";
        let fns = exports("lib/store.rb", src);
        let names: Vec<&str> = fns.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["save"]);
    }

    #[test]
    fn public_class_method_publishes_an_inline_def_again() {
        let src = "module Store\n  private_class_method def self.save!(x) = x\n  \
                   public_class_method :save!\nend\n";
        let fns = exports("lib/store.rb", src);
        let names: Vec<&str> = fns.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["save!"]);
        assert_eq!(fns[0].rust_name.as_deref(), Some("save"));
    }

    #[test]
    fn private_class_method_reads_quoted_symbols() {
        assert_eq!(
            exported_with("private_class_method :\"save!\""),
            ["save", "save_extra"]
        );
        assert_eq!(
            exported_with("private_class_method :'save!'"),
            ["save", "save_extra"]
        );
        // Ruby takes a string too.
        assert_eq!(
            exported_with("private_class_method \"save!\""),
            ["save", "save_extra"]
        );
    }

    #[test]
    fn private_class_method_reads_a_symbol_array() {
        assert_eq!(
            exported_with("private_class_method %i[save!]"),
            ["save", "save_extra"]
        );
        assert_eq!(
            exported_with("private_class_method %I[save!]"),
            ["save", "save_extra"]
        );
        assert_eq!(
            exported_with("private_class_method %i[save! save_extra]"),
            ["save"]
        );
        // An interpolated name is not read, and hides nothing.
        assert_eq!(
            exported_with("NAME = \"x\"\n  private_class_method %I[save#{NAME}]"),
            ["save", "save!", "save_extra"]
        );
    }

    #[test]
    fn private_class_method_reads_a_splatted_list() {
        for call in [
            "private_class_method(*[:save!])",
            "private_class_method(*%i[save!])",
            "private_class_method *%i[save!]",
            "private_class_method(*%w[save!])",
        ] {
            assert_eq!(exported_with(call), ["save", "save_extra"], "{call}");
        }
        // A constant of the module holding the list.
        assert_eq!(
            exported_with("NAMES = %i[save! save_extra]\n  private_class_method(*NAMES)"),
            ["save"]
        );
        // A splat the source does not show is not guessed at.
        assert_eq!(
            exported_with("private_class_method(*names_of(:save!))"),
            ["save", "save!", "save_extra"]
        );
    }

    #[test]
    fn public_class_method_publishes_exactly_the_named_method() {
        assert_eq!(
            exported_with("private_class_method :save!, :save_extra\n  public_class_method :save!"),
            ["save", "save!"]
        );
        // The last call wins, in either direction.
        assert_eq!(
            exported_with(
                "private_class_method :save!\n  public_class_method :save!\n  \
                 private_class_method :save!"
            ),
            ["save", "save_extra"]
        );
    }

    #[test]
    fn module_function_operator_symbols_stay_listed() {
        // `def +(x)` exported with `module_function :+` is listed (and kept in Ruby by
        // `method_fn`'s name check), not dropped because `:+` is not a word.
        let src = "module Ops\n  def +(x)\n    x\n  end\n  module_function :+\n\n  \
                   def [](i)\n    i\n  end\n  module_function :[]\nend\n";
        let fns = exports("lib/ops.rb", src);
        let names: Vec<&str> = fns.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["+", "[]"]);
        assert_eq!(
            symbols("module_function :+, :[]=, :<=>, :-@, :==, :!, :a"),
            ["+", "[]=", "<=>", "-@", "==", "!", "a"]
        );
    }

    #[test]
    fn extend_self_exports_the_public_methods() {
        let src = "module Slug\n  def size(text) = text.length\n\n  extend self\n\n  \
                   # @param text [String]\n  # @return [String]\n  \
                   def make(text) = text.downcase.gsub(/\\s+/, \"-\")\n\n  \
                   def tidy(text) = text\n  private_class_method :tidy\n\n  \
                   private\n\n  def helper(text) = text\nend\n";
        let fns = exports("lib/slug.rb", src);
        let names: Vec<(String, String)> = fns.iter().map(receiver).collect();
        assert_eq!(
            names,
            [
                ("Slug".to_string(), "size".to_string()),
                ("Slug".to_string(), "make".to_string()),
            ]
        );
        assert_eq!(fns[1].params[0].ts_type, "string");
        assert_eq!(fns[1].returns, "string");
    }

    #[test]
    fn extend_of_another_module_exports_nothing() {
        let src = "module Slug\n  extend Helpers\n\n  def make(text) = text\nend\n\n\
                   class Box\n  extend self\n\n  def make(text) = text\nend\n";
        assert!(exports("lib/slug.rb", src).is_empty());
    }

    #[test]
    fn a_default_in_parentheses_keeps_its_parentheses() {
        let src = "module Pad\n  def self.left(text, width = (4 * 2))\n    text.rjust(width)\n  end\n  \
                   def self.right text, width = (4 * 2)\n    text.ljust(width)\n  end\nend\n";
        let fns = exports("lib/pad.rb", src);
        assert_eq!(signature(&fns[0]), "text, width = (4 * 2)");
        assert_eq!(signature(&fns[1]), "text, width = (4 * 2)");
    }

    #[test]
    fn a_default_that_names_a_constant_stays_in_ruby() {
        let src = "module Dd\n  module Core\n    SEP = \"-\"\n    DEFAULTS = { sep: \"-\" }\n\
                   def self.slug(text, sep = SEP)\n      text.split(\" \").join(sep)\n    end\n\
                   def self.scoped(text, sep = Core::SEP)\n      text.split(\" \").join(sep)\n    end\n\
                   def self.table(text, sep = DEFAULTS[:sep])\n      text.split(\" \").join(sep)\n    end\n\
                   def self.keyword(text, sep: SEP)\n      text.split(\" \").join(sep)\n    end\n\
                   def self.plain(text, sep = \"-\")\n      text.split(\" \").join(sep)\n    end\n\
                   def self.many(text, n = 0, w = (4 * 2), xs = [], on = true, x = nil)\n      text * n\n    end\n\
                   end\nend\n";
        let fns = exports("lib/dd/core.rb", src);
        let blocker = |name: &str| {
            fns.iter()
                .find(|f| f.name == name)
                .unwrap_or_else(|| panic!("{name} not in {fns:?}"))
                .blocker
                .clone()
        };
        assert_eq!(
            blocker("slug").as_deref(),
            Some("has a default that names a constant (`SEP`)")
        );
        assert_eq!(
            blocker("scoped").as_deref(),
            Some("has a default that names a constant (`Core::SEP`)")
        );
        assert_eq!(
            blocker("table").as_deref(),
            Some("has a default that names a constant (`DEFAULTS`)")
        );
        assert_eq!(
            blocker("keyword").as_deref(),
            Some("has a default that names a constant (`SEP`)")
        );
        assert_eq!(blocker("plain"), None);
        assert_eq!(blocker("many"), None);
    }

    #[test]
    fn gemfile_blocks_that_open_and_close_on_one_line_or_with_begin_keep_the_group() {
        let one_line = "source \"https://rubygems.org\"\ngroup :test do\n  if ENV[\"CI\"] then gem \"ci_reporter\" end\n  gem \"rspec\"\nend\ngem \"rack\"\n";
        let (deps, dev) = gem_names(one_line);
        assert_eq!(deps, ["rack"]);
        assert_eq!(dev, ["ci_reporter", "rspec"]);
        let begin = "source \"https://rubygems.org\"\ngroup :development do\n  begin\n    gem \"pry\"\n  rescue LoadError\n  end\n  gem \"rubocop\"\nend\ngem \"rack\"\n";
        let (deps, dev) = gem_names(begin);
        assert_eq!(deps, ["rack"]);
        assert_eq!(dev, ["pry", "rubocop"]);
        let nested = "group :test do\n  if true then if false then gem \"optional\" end\n  end\n  gem \"rspec\"\nend\ngem \"rack\"\n";
        let (deps, dev) = gem_names(nested);
        assert_eq!(deps, ["rack"]);
        assert_eq!(dev, ["optional", "rspec"]);
        let same_line = "group :test do\n  begin gem \"pry\"; end\nend\ngem \"rack\"\n";
        let (deps, dev) = gem_names(same_line);
        assert_eq!(deps, ["rack"]);
        assert_eq!(dev, ["pry"]);
    }

    #[test]
    fn private_with_a_name_hides_it_and_public_ends_a_private_section() {
        let src = "module Slug\n  extend self\n\n  def make(text) = text\n\n  def helper(text) = text\n  private :helper\n\n  \
                   private\n\n  def hidden(text) = text\n\n  public\n\n  def shown(text) = text\nend\n";
        let fns = exports("lib/slug.rb", src);
        let names: Vec<&str> = fns.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["make", "shown"]);
        let src = "module Slug\n  extend self\n\n  def helper(text) = text\n  private :helper\n  public :helper\nend\n";
        let fns = exports("lib/slug.rb", src);
        assert_eq!(fns.len(), 1, "public :helper makes it public again");
        let src =
            "module Slug\n  module_function\n  private\n  public\n\n  def make(text) = text\nend\n";
        assert!(
            exports("lib/slug.rb", src).is_empty(),
            "an instance method after `public` is no module function"
        );
    }

    #[test]
    fn a_format_string_is_not_typed_as_a_number() {
        let src = "module Fmt\n  def self.show(fmt)\n    fmt % 3\n  end\n\n  def self.half(n)\n    10 % n\n  end\nend\n";
        let fns = exports("lib/fmt.rb", src);
        assert_eq!(fns[0].params[0].ts_type, "unknown");
        assert_eq!(fns[1].params[0].ts_type, "number");
    }

    #[test]
    fn scans_division_and_integer_operator_assignments() {
        let facts = scan("x = a / b\nx /= 2\nx %= 3\ny = a ** b\ny **= 2\ny <<= 1\n");
        assert_eq!(
            facts.risks.get(&Risk::DivisionSemantics).map(Vec::as_slice),
            Some(&[1, 2, 3][..])
        );
        assert_eq!(
            facts.risks.get(&Risk::IntegerSemantics).map(Vec::as_slice),
            Some(&[4, 5, 6][..])
        );
    }
}
