//! C#: .csproj projects and their NuGet packages, `using` directives, risks, the
//! package-to-crate table, and `public static` methods of public classes with C# types mapped
//! into the TS-like type dialect. A unit is a folder.

use std::collections::HashMap;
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
    tree_sitter_c_sharp::LANGUAGE.into()
}

pub(crate) const SKIP_DIRS: &[&str] = &[
    "bin",
    "obj",
    ".vs",
    "packages",
    "TestResults",
    "node_modules",
    "artifacts",
];

/// Packages a test project references.
const TEST_PACKAGES: &[&str] = &[
    "xunit",
    "NUnit",
    "MSTest.TestFramework",
    "Microsoft.NET.Test.Sdk",
];

/// NuGet packages that only run at build or analysis time (Source Link, reference assemblies,
/// analyzers, versioning, coverage): not runtime dependencies.
pub(crate) const BUILD_ONLY: &[&str] = &[
    "Microsoft.SourceLink.",
    "Microsoft.NETFramework.ReferenceAssemblies",
    "Microsoft.CodeAnalysis.NetAnalyzers",
    "Microsoft.CodeAnalysis.PublicApiAnalyzers",
    "Microsoft.CodeAnalysis.BannedApiAnalyzers",
    "StyleCop.Analyzers",
    "Nerdbank.GitVersioning",
    "MinVer",
    "coverlet.",
    "Roslynator.",
    "SonarAnalyzer.",
];

pub(crate) fn is_build_only(name: &str) -> bool {
    BUILD_ONLY.iter().any(|prefix| {
        name.get(..prefix.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
    })
}

// ---- discovery -------------------------------------------------------------------------------

fn attribute(tag: &str, name: &str) -> Option<String> {
    let mut rest = tag;
    while let Some(pos) = rest.find(name) {
        let before_ok = pos == 0
            || rest[..pos]
                .chars()
                .next_back()
                .is_some_and(char::is_whitespace);
        let after = &rest[pos + name.len()..];
        if before_ok {
            let after = after.trim_start();
            if let Some(after) = after.strip_prefix('=') {
                let after = after.trim_start();
                if let Some(quote) = after.chars().next().filter(|&c| c == '"' || c == '\'') {
                    let inner = &after[1..];
                    if let Some(end) = inner.find(quote) {
                        return Some(inner[..end].to_string());
                    }
                }
            }
        }
        rest = after;
    }
    None
}

/// Every `<PackageReference Include="...">` in `text` (outside `<!-- -->` comments), paired with
/// whether it is build-only (`BUILD_ONLY` or `PrivateAssets="all"`).
fn all_package_references(text: &str) -> Vec<(String, bool)> {
    let text = super::syntax::without_xml_comments(text);
    let mut out = Vec::new();
    for tag in text.split("<PackageReference").skip(1) {
        if !tag
            .chars()
            .next()
            .is_some_and(|c| c.is_whitespace() || c == '>' || c == '/')
        {
            continue;
        }
        let Some(open_end) = tag.find('>') else {
            continue;
        };
        let open = &tag[..open_end];
        let Some(name) = attribute(open, "Include") else {
            continue;
        };
        let mut build_only = is_build_only(&name)
            || attribute(open, "PrivateAssets")
                .is_some_and(|v| v.trim().eq_ignore_ascii_case("all"));
        if !build_only && !open.trim_end().ends_with('/') {
            let after_open = &tag[open_end + 1..];
            let body = after_open
                .split("</PackageReference>")
                .next()
                .unwrap_or(after_open);
            build_only = element(body, "PrivateAssets")
                .is_some_and(|v| v.trim().eq_ignore_ascii_case("all"));
        }
        out.push((name, build_only));
    }
    out
}

/// `Include` of each runtime `<PackageReference>` in a project file, outside `<!-- -->` comments.
/// Build-only tooling packages (`BUILD_ONLY`) and references with `PrivateAssets="all"` (as an
/// attribute or child element) are excluded.
pub fn package_references(text: &str) -> Vec<String> {
    all_package_references(text)
        .into_iter()
        .filter_map(|(name, build_only)| (!build_only).then_some(name))
        .collect()
}

fn element(text: &str, tag: &str) -> Option<String> {
    let value = text
        .split(&format!("<{tag}>"))
        .nth(1)?
        .split(&format!("</{tag}>"))
        .next()?
        .trim();
    (!value.is_empty()).then(|| value.to_string())
}

/// A project of tests: it references a test framework or says `IsTestProject`.
pub fn is_test_project(text: &str) -> bool {
    let text = super::syntax::without_xml_comments(text);
    all_package_references(&text)
        .iter()
        .any(|(d, _)| TEST_PACKAGES.iter().any(|t| d.starts_with(t)))
        || element(&text, "IsTestProject").as_deref() == Some("true")
}

pub fn discover(root: &Path) -> Result<Workspace> {
    let mut packages: Vec<Package> = Vec::new();
    let mut tests: Vec<String> = Vec::new();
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
        let name = rel.rsplit('/').next().unwrap_or(&rel).to_string();
        let dir = rel
            .rsplit_once('/')
            .map_or(String::new(), |(d, _)| d.to_string());
        if let Some(stem) = name.strip_suffix(".csproj") {
            let text = std::fs::read_to_string(entry.path()).unwrap_or_default();
            let deps = package_references(&text);
            let is_test = is_test_project(&text);
            if is_test {
                tests.push(dir.clone());
            }
            let (deps, dev_deps) = if is_test {
                (Vec::new(), deps)
            } else {
                (deps, Vec::new())
            };
            packages.push(Package {
                name: element(&text, "AssemblyName").unwrap_or_else(|| stem.to_string()),
                src_root: dir.clone(),
                dir,
                deps,
                dev_deps,
                namespaces: Vec::new(),
            });
        } else if name.ends_with(".cs") {
            files.push(rel);
        }
    }
    if packages.is_empty() {
        packages.push(Package {
            name: root
                .file_name()
                .map_or_else(|| "root".into(), |n| n.to_string_lossy().into_owned()),
            dir: String::new(),
            src_root: String::new(),
            deps: Vec::new(),
            dev_deps: Vec::new(),
            namespaces: Vec::new(),
        });
    }
    packages.sort_by(|a, b| a.dir.cmp(&b.dir));
    packages.dedup_by(|a, b| a.dir == b.dir);
    files.sort();
    let under = |path: &str, dir: &str| dir.is_empty() || path.starts_with(&format!("{dir}/"));
    let files = files
        .into_iter()
        .map(|path| {
            let package = packages
                .iter()
                .enumerate()
                .filter(|(_, p)| under(&path, &p.dir))
                .max_by_key(|(_, p)| p.dir.len())
                .map_or(0, |(i, _)| i);
            let file_name = path.rsplit('/').next().unwrap_or(&path);
            let is_test = tests.contains(&packages[package].dir)
                || file_name.ends_with("Tests.cs")
                || file_name.ends_with("Test.cs");
            SourceFile {
                path,
                package,
                kind: if is_test {
                    FileKind::Test
                } else {
                    FileKind::Source
                },
            }
        })
        .collect();
    Ok(Workspace { packages, files })
}

// ---- risks and imports -----------------------------------------------------------------------

fn regex_call(node: Node, source: &str) -> bool {
    let callee = node
        .child_by_field_name("function")
        .map_or("", |f| text(f, source));
    callee.starts_with("Regex.")
        && ["IsMatch", "Match", "Matches", "Replace", "Split"]
            .iter()
            .any(|m| callee.ends_with(&format!(".{m}")))
}

fn pattern_risk(pattern: Option<Node>, source: &str) -> Option<Risk> {
    let literal = match pattern.map(|p| (p.kind(), text(p, source))) {
        Some(("string_literal", p)) => p.trim_matches('"').replace("\\\\", "\\"),
        Some(("verbatim_string_literal", p)) => p.trim_start_matches('@').trim_matches('"').into(),
        _ => return Some(Risk::DynamicRegex),
    };
    regex_needs_fancy(&literal, "").then_some(Risk::RegexSyntax)
}

fn unordered_collection_type(ty: &str) -> bool {
    matches!(ty, "HashSet" | "Dictionary")
        || ty.starts_with("HashSet<")
        || ty.starts_with("Dictionary<")
}

fn contains_node(outer: Node, inner: Node) -> bool {
    inner.start_byte() >= outer.start_byte() && inner.end_byte() <= outer.end_byte()
}

fn type_arguments(ty: Node) -> Vec<Node> {
    named_children(ty)
        .into_iter()
        .find(|child| child.kind() == "type_argument_list")
        .map(named_children)
        .unwrap_or_default()
}

fn collection_type_argument<'t>(ty: Node<'t>, index: usize, source: &str) -> Option<Node<'t>> {
    let args = type_arguments(ty);
    let name = text(ty, source);
    if name.starts_with("Dictionary<") {
        args.get(index).copied()
    } else if name.starts_with("HashSet<") {
        args.first().copied()
    } else {
        None
    }
}

fn creation_type_node<'t>(node: Node<'t>, source: &str) -> Option<Node<'t>> {
    match node.kind() {
        "object_creation_expression" => node.child_by_field_name("type"),
        "implicit_object_creation_expression" => target_typed_creation_type_node(node, source),
        _ => None,
    }
}

fn initializer_target_type<'t>(
    original: Node<'t>,
    child: Node<'t>,
    initializer: Node<'t>,
    source: &str,
) -> Option<Node<'t>> {
    let index = if child.kind() == "assignment_expression" {
        if child
            .child_by_field_name("right")
            .is_some_and(|right| contains_node(right, original))
        {
            Some(1)
        } else if child
            .child_by_field_name("left")
            .is_some_and(|left| contains_node(left, original))
        {
            Some(0)
        } else {
            None
        }
    } else {
        named_children(initializer)
            .iter()
            .position(|candidate| *candidate == child)
    }?;

    let mut initializer = initializer;
    loop {
        let parent = initializer.parent()?;
        match parent.kind() {
            "initializer_expression" => initializer = parent,
            "object_creation_expression" | "implicit_object_creation_expression" => {
                let outer = creation_type_node(parent, source)?;
                return collection_type_argument(outer, index, source);
            }
            _ => return None,
        }
    }
}

fn target_typed_creation_type_node<'t>(node: Node<'t>, source: &str) -> Option<Node<'t>> {
    let mut child = node;
    let mut parent = node.parent();
    while let Some(ancestor) = parent {
        match ancestor.kind() {
            "argument" | "argument_list" => return None,
            "initializer_expression" => {
                return initializer_target_type(node, child, ancestor, source);
            }
            "variable_declaration" => return ancestor.child_by_field_name("type"),
            _ => {}
        }
        child = ancestor;
        parent = ancestor.parent();
    }
    None
}

fn target_typed_creation_type<'a>(node: Node<'a>, source: &'a str) -> Option<&'a str> {
    target_typed_creation_type_node(node, source).map(|ty| text(ty, source))
}

pub fn scan(source: &str) -> FileFacts {
    let mut facts = FileFacts {
        loc: syntax::loc(source, crate::lang::Lang::Csharp),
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
        "using_directive" => {
            let Some(name) = named_children(node)
                .into_iter()
                .rfind(|c| matches!(c.kind(), "qualified_name" | "identifier"))
            else {
                return;
            };
            let spec = text(name, source).to_string();
            let is_static = text(node, source).contains("using static");
            match spec.as_str() {
                s if s.starts_with("System.Reflection") => add(&mut facts, Risk::Reflection, node),
                s if s.starts_with("System.Threading") => add(&mut facts, Risk::Concurrency, node),
                s if s.starts_with("System.Text.RegularExpressions") => {
                    add(&mut facts, Risk::RegexSyntax, node)
                }
                _ => {}
            }
            if !is_static || spec.contains('.') {
                facts.imports.push(Import {
                    specifier: spec,
                    type_only: false,
                    dynamic: false,
                });
            }
        }
        "lock_statement" => add(&mut facts, Risk::Concurrency, node),
        "modifier" if text(node, source) == "volatile" => add(&mut facts, Risk::Concurrency, node),
        "modifier" if text(node, source) == "async" => add(&mut facts, Risk::Async, node),
        "modifier" if text(node, source) == "unsafe" => add(&mut facts, Risk::Pointers, node),
        "unsafe_statement" | "pointer_type" | "fixed_statement" => {
            add(&mut facts, Risk::Pointers, node)
        }
        "await_expression" => add(&mut facts, Risk::Async, node),
        "yield_statement" => add(&mut facts, Risk::Generators, node),
        "query_expression" => add(&mut facts, Risk::Generators, node),
        "null_literal" => add(&mut facts, Risk::NullReferences, node),
        "is_pattern_expression" | "is_expression" | "as_expression" | "cast_expression" => {
            add(&mut facts, Risk::DynamicTyping, node)
        }
        "identifier" if text(node, source) == "dynamic" => {
            add(&mut facts, Risk::DynamicTyping, node)
        }
        "predefined_type" if text(node, source) == "decimal" => {
            add(&mut facts, Risk::NumberSemantics, node)
        }
        "lambda_expression" | "anonymous_method_expression" => {
            add(&mut facts, Risk::Callbacks, node)
        }
        "throw_statement" | "throw_expression" | "try_statement" | "catch_clause" => {
            add(&mut facts, Risk::Exceptions, node)
        }
        "base_list" => add(&mut facts, Risk::ClassInheritance, node),
        "binary_expression" => {
            let op = node
                .child_by_field_name("operator")
                .map_or("", |o| text(o, source));
            match op {
                "/" | "%" => add(&mut facts, Risk::DivisionSemantics, node),
                "<<" | ">>" | ">>>" | "*" => add(&mut facts, Risk::IntegerSemantics, node),
                _ => {}
            }
        }
        "object_creation_expression" => {
            let ty = node
                .child_by_field_name("type")
                .map_or("", |t| text(t, source));
            match ty {
                "Regex" => {
                    let pattern = node
                        .child_by_field_name("arguments")
                        .and_then(|a| named_children(a).into_iter().next())
                        .and_then(|a| named_children(a).into_iter().next());
                    if let Some(risk) = pattern_risk(pattern, source) {
                        add(&mut facts, risk, node);
                    }
                }
                t if unordered_collection_type(t) => {
                    add(&mut facts, Risk::UnorderedIteration, node)
                }
                _ => {}
            }
        }
        "implicit_object_creation_expression" => {
            if target_typed_creation_type(node, source).is_some_and(unordered_collection_type) {
                add(&mut facts, Risk::UnorderedIteration, node);
            }
        }
        "invocation_expression" => {
            if regex_call(node, source) {
                let pattern = node
                    .child_by_field_name("arguments")
                    .and_then(|a| named_children(a).into_iter().nth(1))
                    .and_then(|a| named_children(a).into_iter().next());
                if let Some(risk) = pattern_risk(pattern, source) {
                    add(&mut facts, risk, node);
                }
                return;
            }
            let callee = node
                .child_by_field_name("function")
                .map_or("", |f| text(f, source));
            let method = callee.rsplit('.').next().unwrap_or(callee);
            match method {
                "Substring" | "IndexOf" | "LastIndexOf" | "Remove" | "Insert" | "PadLeft"
                | "PadRight" => add(&mut facts, Risk::StringOffsets, node),
                "GetType" | "GetMethod" | "GetProperty" | "Invoke" | "CreateInstance" => {
                    add(&mut facts, Risk::Reflection, node)
                }
                "GetHashCode" => add(&mut facts, Risk::IntegerSemantics, node),
                _ => {}
            }
        }
        "for_statement" | "foreach_statement" | "while_statement" | "do_statement" => {
            facts.loops += 1
        }
        _ => {}
    });
    facts
}

/// The file's `using` directives as written (`using static`, aliases and `global using` too).
pub fn using_directives(source: &str) -> Vec<String> {
    let Some(tree) = syntax::parse(&language(), source) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    syntax::walk(tree.root_node(), |node| {
        if node.kind() == "using_directive" {
            out.push(text(node, source).trim().to_string());
        }
    });
    out
}

/// The folder a namespace names, relative to a project: `Acme.Textkit.Text` in the project
/// `Acme.Textkit` is its `Text/` folder.
fn namespace_dir(namespace: &str, project: &str) -> String {
    let rest = namespace
        .strip_prefix(project)
        .map_or(namespace, |r| r.trim_start_matches('.'));
    rest.replace('.', "/")
}

pub fn resolve(spec: &str, index: &HashMap<&str, usize>, ws: &Workspace) -> super::Resolution {
    let first = spec.split('.').next().unwrap_or("");
    if first == "System"
        || (first == "Microsoft"
            && !spec.starts_with("Microsoft.Extensions")
            && !spec.starts_with("Microsoft.AspNetCore")
            && !spec.starts_with("Microsoft.EntityFrameworkCore"))
    {
        return super::Resolution::Stdlib;
    }
    for p in &ws.packages {
        for dir in [namespace_dir(spec, &p.name), spec.replace('.', "/")] {
            if dir.is_empty() {
                continue;
            }
            let found = index
                .iter()
                .filter(|(f, _)| {
                    let folder = f.rsplit_once('/').map_or("", |(d, _)| d);
                    (p.dir.is_empty() || folder.starts_with(&format!("{}/", p.dir)))
                        && (folder == dir || folder.ends_with(&format!("/{dir}")))
                })
                .min_by_key(|(f, _)| **f);
            if let Some((_, i)) = found {
                return super::Resolution::File(*i);
            }
        }
    }
    if ws.packages.iter().any(|p| spec == p.name) {
        return super::Resolution::Stdlib;
    }
    super::Resolution::External(spec.split('.').take(2).collect::<Vec<_>>().join("."))
}

/// Rust counterparts of common NuGet packages, by package id or namespace.
pub fn lookup(name: &str) -> Option<CrateMatch> {
    crate::crates::find("csharp", name)
}

// ---- exports ---------------------------------------------------------------------------------

fn split_top(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut current = String::new();
    for c in text.chars() {
        match c {
            '<' | '(' => depth += 1,
            '>' | ')' => depth -= 1,
            ',' if depth == 0 => {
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

/// A record's or plain class's `(property, C# type)` pairs; `None` when it cannot cross.
type Members = Option<Vec<(String, String)>>;

thread_local! {
    static SHAPES: std::cell::RefCell<HashMap<String, Members>> =
        std::cell::RefCell::new(HashMap::new());
}

fn shape_members(node: Node, source: &str) -> Members {
    let mods = modifiers(node, source);
    if !mods.iter().any(|m| m == "public")
        || mods
            .iter()
            .any(|m| matches!(m.as_str(), "static" | "abstract"))
    {
        return None;
    }
    let children = named_children(node);
    if children
        .iter()
        .any(|c| matches!(c.kind(), "type_parameter_list" | "base_list"))
    {
        return None;
    }
    let mut members = Vec::new();
    let positional = children.iter().find(|c| c.kind() == "parameter_list");
    if let Some(list) = positional {
        if node.kind() != "record_declaration" {
            return None;
        }
        for p in named_children(*list) {
            let ty = p.child_by_field_name("type")?;
            let name = p.child_by_field_name("name")?;
            members.push((text(name, source).to_string(), text(ty, source).to_string()));
        }
    }
    if let Some(body) = node.child_by_field_name("body") {
        for m in named_children(body) {
            let mods = modifiers(m, source);
            let public = mods.iter().any(|m| m == "public") && !mods.iter().any(|m| m == "static");
            match m.kind() {
                "constructor_declaration" => {
                    let takes = m
                        .child_by_field_name("parameters")
                        .is_some_and(|l| !named_children(l).is_empty());
                    if takes {
                        return None;
                    }
                }
                "property_declaration" if public => {
                    let Some(accessors) = m.child_by_field_name("accessors") else {
                        continue;
                    };
                    let names: Vec<&str> = named_children(accessors)
                        .into_iter()
                        .filter_map(|a| a.child_by_field_name("name").map(|n| text(n, source)))
                        .collect();
                    let auto = named_children(accessors)
                        .into_iter()
                        .all(|a| a.child_by_field_name("body").is_none());
                    if !(auto
                        && names.contains(&"get")
                        && names.iter().any(|n| matches!(*n, "set" | "init")))
                    {
                        continue;
                    }
                    let ty = m.child_by_field_name("type")?;
                    let name = m.child_by_field_name("name")?;
                    members.push((text(name, source).to_string(), text(ty, source).to_string()));
                }
                "field_declaration" if public => return None,
                _ => {}
            }
        }
    }
    (!members.is_empty()).then_some(members)
}

fn collect_shapes(
    node: Node,
    source: &str,
    out: &mut HashMap<String, Option<Vec<(String, String)>>>,
) {
    for child in named_children(node) {
        match child.kind() {
            "record_declaration" | "class_declaration" | "struct_declaration" => {
                if let Some(name) = child.child_by_field_name("name") {
                    let name = text(name, source).to_string();
                    let members = shape_members(child, source);
                    out.entry(name).and_modify(|e| *e = None).or_insert(members);
                }
                if let Some(body) = child.child_by_field_name("body") {
                    collect_shapes(body, source, out);
                }
            }
            "namespace_declaration" | "file_scoped_namespace_declaration" | "declaration_list" => {
                collect_shapes(child, source, out);
            }
            _ => {}
        }
    }
}

/// Makes `exports` read the project's records and plain classes (public auto-properties, no
/// constructor arguments) on this thread, so methods taking or returning them can cross as JSON
/// objects.
pub fn use_shapes(root: &Path) {
    let mut shapes = HashMap::new();
    if let Ok(ws) = discover(root) {
        for file in ws.files.iter().filter(|f| f.kind == FileKind::Source) {
            let Ok(source) = std::fs::read_to_string(root.join(&file.path)) else {
                continue;
            };
            if let Some(tree) = syntax::parse(&language(), &source) {
                collect_shapes(tree.root_node(), &source, &mut shapes);
            }
        }
    }
    SHAPES.with(|s| *s.borrow_mut() = shapes);
}

fn shape_ts(name: &str, depth: usize) -> Option<Result<String, String>> {
    let members = SHAPES.with(|s| s.borrow().get(name).cloned())?;
    let Some(members) = members else {
        return Some(Err(format!(
            "uses the type `{name}`, which is not a plain record or class (generic, inherited, \
             with constructor arguments, public fields, or declared twice)"
        )));
    };
    if depth > 8 {
        return Some(Err(format!("uses the recursive type `{name}`")));
    }
    let mut fields = Vec::new();
    for (field, ty) in members {
        match to_ts(&ty, depth + 1) {
            Ok(t) => fields.push(format!("{field}: {t}")),
            Err(reason) => return Some(Err(format!("`{name}.{field}` {reason}"))),
        }
    }
    Some(Ok(format!("{{ {} }}", fields.join("; "))))
}

/// A C# type in the TS-like dialect, or why the bridge cannot carry it.
pub fn csharp_to_ts(t: &str) -> Result<String, String> {
    to_ts(t, 0)
}

fn to_ts(t: &str, depth: usize) -> Result<String, String> {
    let csharp_to_ts = |t: &str| to_ts(t, depth);
    let t = t.trim();
    if let Some(inner) = t.strip_suffix('?') {
        return csharp_to_ts(inner).map(|i| format!("{i} | undefined"));
    }
    if let Some(inner) = t.strip_suffix("[]") {
        return csharp_to_ts(inner).map(|i| {
            if i.contains(' ') {
                format!("({i})[]")
            } else {
                format!("{i}[]")
            }
        });
    }
    if t.starts_with('(') && t.ends_with(')') {
        // A value tuple crosses as a JSON array (`[3, 10]`): the element names are compile-time only, so
        // an object would promise names the recording cannot check, and Python's `tuple[int, int]` already
        // crosses the same way (issue #1048).
        let inner = &t[1..t.len() - 1];
        let elements = split_top(inner);
        // `ValueTuple<T1..T7, TRest>` reports the last slot as one nested `ValueTuple`, so the generated
        // converter cannot read a tuple longer than seven back (issue #1048).
        if elements.len() > 7 {
            return Err(format!(
                "uses a tuple of {} elements, whose tail `ValueTuple` the converter cannot read back",
                elements.len()
            ));
        }
        for element in elements {
            let element = element.trim();
            // A named element writes its type first: `(int Count, int Width)`. A nested tuple keeps its
            // spaces (`((int, int), string)`), so the name is only taken when what precedes it is a word
            // and the word after it is a plain identifier.
            let ty = match element.rsplit_once(char::is_whitespace) {
                Some((head, name))
                    if !head.trim().is_empty()
                        && !name.is_empty()
                        && name
                            .chars()
                            .all(|c| c.is_alphanumeric() || c == '_' || c == '@') =>
                {
                    head.trim()
                }
                _ => element,
            };
            to_ts(ty, depth + 1).map_err(|reason| format!("`{element}` {reason}"))?;
        }
        return Ok("unknown".into());
    }
    if t.starts_with('(') {
        return Err("uses a tuple".into());
    }
    let (head, args) = match t.find('<') {
        Some(i) if t.ends_with('>') => (&t[..i], split_top(&t[i + 1..t.len() - 1])),
        _ => (t, Vec::new()),
    };
    let head = head.trim().rsplit('.').next().unwrap_or(head);
    let arg = |i: usize| -> Result<String, String> {
        args.get(i)
            .map_or_else(|| Err(format!("raw `{head}`")), |a| csharp_to_ts(a))
    };
    Ok(match head {
        "string" | "String" => "string".into(),
        "int" | "long" | "short" | "byte" | "sbyte" | "uint" | "ushort" | "Int32" | "Int64"
        | "Int16" | "Byte" | "SByte" | "UInt32" | "UInt16" => "int".into(),
        "ulong" | "UInt64" | "nint" | "nuint" => {
            return Err(format!("uses `{head}`, wider than a JSON-safe integer"));
        }
        "double" | "float" | "Double" | "Single" => "number".into(),
        "decimal" | "Decimal" => {
            return Err("uses `decimal`, a 128-bit decimal no JSON number keeps exactly".into());
        }
        "bool" | "Boolean" => "boolean".into(),
        "void" => "void".into(),
        "List"
        | "IList"
        | "IReadOnlyList"
        | "ICollection"
        | "IReadOnlyCollection"
        | "IEnumerable"
        | "HashSet"
        | "ISet" => {
            let inner = arg(0)?;
            if inner.contains(' ') {
                format!("({inner})[]")
            } else {
                format!("{inner}[]")
            }
        }
        "Dictionary" | "IDictionary" | "IReadOnlyDictionary" | "SortedDictionary" => {
            if arg(0)? != "string" {
                return Err(format!("`{t}`: JSON object keys are strings"));
            }
            format!("Record<string, {}>", arg(1)?)
        }
        "Nullable" => format!("{} | undefined", arg(0)?),
        "char" | "Char" => return Err("uses `char`, a UTF-16 code unit".into()),
        "object" | "Object" | "dynamic" => {
            return Err("takes or returns `object`: values of any type".into());
        }
        "Func" | "Action" | "Predicate" | "Comparison" | "Delegate" => {
            return Err("takes or returns a delegate".into());
        }
        "Task" | "ValueTask" => return Err("is async (`Task`)".into()),
        "IAsyncEnumerable" | "IEnumerator" | "Span" | "ReadOnlySpan" | "Memory" => {
            return Err(format!("uses `{head}`"));
        }
        other => {
            if args.is_empty()
                && let Some(shape) = shape_ts(other, depth)
            {
                return shape;
            }
            return Err(format!("uses the type `{other}`"));
        }
    })
}

fn modifiers(node: Node, source: &str) -> Vec<String> {
    named_children(node)
        .into_iter()
        .filter(|c| c.kind() == "modifier")
        .map(|c| text(c, source).to_string())
        .collect()
}

fn method_export(
    method: Node,
    qualified: &str,
    path: &str,
    source: &str,
    out: &mut Vec<ExportedFn>,
) {
    let mods = modifiers(method, source);
    if !(mods.iter().any(|m| m == "public") && mods.iter().any(|m| m == "static")) {
        return;
    }
    let Some(name) = method
        .child_by_field_name("name")
        .map(|n| text(n, source).to_string())
    else {
        return;
    };
    let mut blocker = None;
    if method.child_by_field_name("type_parameters").is_some() {
        blocker = Some("generic".to_string());
    }
    let mut params = Vec::new();
    let mut signature = Vec::new();
    if let Some(list) = method.child_by_field_name("parameters") {
        for p in named_children(list) {
            if p.kind() != "parameter" {
                blocker.get_or_insert_with(|| "is variadic (`params`)".into());
                continue;
            }
            let all = text(p, source);
            let words: Vec<&str> = all.split_whitespace().collect();
            if words
                .first()
                .is_some_and(|w| matches!(*w, "ref" | "out" | "in"))
            {
                blocker.get_or_insert_with(|| "takes a parameter by reference".into());
            }
            if words.first() == Some(&"params") {
                blocker.get_or_insert_with(|| "is variadic (`params`)".into());
            }
            let ty = p
                .child_by_field_name("type")
                .map_or("", |t| text(t, source))
                .to_string();
            let pname = p
                .child_by_field_name("name")
                .map_or("", |n| text(n, source))
                .to_string();
            let ts_type = csharp_to_ts(&ty).unwrap_or_else(|reason| {
                blocker.get_or_insert(reason);
                "unknown".into()
            });
            let after = p
                .child_by_field_name("name")
                .map_or(usize::MAX, |n| n.end_byte());
            let default_node = named_children(p)
                .into_iter()
                .find(|c| c.start_byte() >= after);
            if let Some(d) = default_node.filter(|d| !literal_default(*d)) {
                // The wrapper is another class, so a name the default reads is not in scope there.
                let d = text(d, source).trim();
                blocker.get_or_insert_with(|| {
                    if matches!(
                        default_node.map(|n| n.kind()),
                        Some("identifier" | "member_access_expression")
                    ) {
                        format!("has a default that names `{d}`, which the wrapper cannot see")
                    } else {
                        format!("has a default (`{d}`) that is not a literal, which the wrapper cannot copy")
                    }
                });
            }
            let default = default_node.map(|d| text(d, source).to_string());
            signature.push(format!("{ty} {pname}"));
            params.push(Param {
                name: pname,
                ts_type,
                optional: default.is_some(),
                default,
                native_type: Some(ty),
                ..Default::default()
            });
        }
    }
    let ret = method
        .child_by_field_name("returns")
        .map_or("void", |t| text(t, source))
        .to_string();
    let returns = csharp_to_ts(&ret).unwrap_or_else(|reason| {
        blocker.get_or_insert(reason);
        "unknown".into()
    });
    if blocker.is_none() {
        let names: Vec<&str> = params.iter().map(|p| p.name.as_str()).collect();
        blocker =
            super::effects::function_reason(super::Lang::Csharp, &names, text(method, source));
    }
    let (mutates, prints) =
        crate::ts::exports::observed_effects(super::Lang::Csharp, &params, text(method, source));
    out.push(ExportedFn {
        mutates,
        prints,
        prototype: Some(format!("{qualified}.{name}({})", signature.join(", "))),
        name,
        file: path.to_string(),
        line: syntax::line(method),
        params,
        returns,
        native_return: Some(ret),
        blocker,
        ..Default::default()
    });
}

fn collect(node: Node, namespace: &str, path: &str, source: &str, out: &mut Vec<ExportedFn>) {
    let mut namespace = namespace.to_string();
    for child in named_children(node) {
        match child.kind() {
            "file_scoped_namespace_declaration" => {
                namespace = child
                    .child_by_field_name("name")
                    .map_or(String::new(), |n| text(n, source).to_string());
            }
            "namespace_declaration" => {
                let name = child
                    .child_by_field_name("name")
                    .map_or("", |n| text(n, source));
                let inner = if namespace.is_empty() {
                    name.to_string()
                } else {
                    format!("{namespace}.{name}")
                };
                if let Some(body) = child.child_by_field_name("body") {
                    collect(body, &inner, path, source, out);
                }
            }
            "class_declaration" => {
                if !modifiers(child, source).iter().any(|m| m == "public") {
                    continue;
                }
                let Some(class) = child
                    .child_by_field_name("name")
                    .map(|n| text(n, source).to_string())
                else {
                    continue;
                };
                let qualified = if namespace.is_empty() {
                    class
                } else {
                    format!("{namespace}.{class}")
                };
                if let Some(body) = child.child_by_field_name("body") {
                    for member in named_children(body) {
                        if member.kind() == "method_declaration" {
                            method_export(member, &qualified, path, source, out);
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

/// Whether a parameter's default can be copied into the wrapper as it is written: a number (a
/// negative one too), a string, a char, `true`, `false`, `null` or `default`.
fn literal_default(node: Node) -> bool {
    match node.kind() {
        "integer_literal"
        | "real_literal"
        | "string_literal"
        | "verbatim_string_literal"
        | "raw_string_literal"
        | "character_literal"
        | "boolean_literal"
        | "null_literal" => true,
        "default_expression" => named_children(node)
            .iter()
            .all(|t| t.kind() == "predefined_type"),
        "prefix_unary_expression" => {
            let operand = named_children(node);
            operand.len() == 1
                && matches!(operand[0].kind(), "integer_literal" | "real_literal")
                && node
                    .child(0)
                    .is_some_and(|op| matches!(op.kind(), "-" | "+"))
        }
        _ => false,
    }
}

/// `public static` methods of the file's public classes. `prototype` holds the declaring class's
/// fully qualified name and the signature: `Acme.Text.Slug.Slugify(string text)`.
pub fn exports(path: &str, source: &str) -> Vec<ExportedFn> {
    if !path.ends_with(".cs") {
        return Vec::new();
    }
    let Some(tree) = syntax::parse(&language(), source) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    collect(tree.root_node(), "", path, source, &mut out);
    // The Rust side names each export by its name alone: an overload would pick one signature.
    // Block every overload of a method, not just the later declaration, as Java and Kotlin do.
    // Methods are told apart by class (the prototype up to `(`), so `Json.Parse` and
    // `Xml.Parse` are not overloads; `bridge` reports such a clash itself.
    let method = |f: &ExportedFn| -> String {
        let prototype = f.prototype.as_deref().unwrap_or(&f.name);
        prototype.split('(').next().unwrap_or(prototype).to_string()
    };
    let mut counts: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for f in &out {
        *counts.entry(method(f)).or_default() += 1;
    }
    for f in &mut out {
        if counts.get(&method(f)).copied().unwrap_or(0) > 1 {
            f.blocker = Some(super::OVERLOADED.into());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_nested_or_named_tuple_element_keeps_its_type() {
        // `((int, int), string)` keeps the spaces inside its first element; `(int Count, int Width)`
        // names its elements. Both cross as a JSON array.
        assert_eq!(
            csharp_to_ts("((int, int), string)").as_deref(),
            Ok("unknown")
        );
        assert_eq!(
            csharp_to_ts("(int Count, int Width)").as_deref(),
            Ok("unknown")
        );
        // An element the bridge cannot carry keeps its own refusal, with the element named.
        let keys = csharp_to_ts("(Dictionary<int, string>, int)").unwrap_err();
        assert!(keys.contains("keys are strings"), "{keys}");
        // A collection of tuples follows: the element becomes a JSON value like the tuple itself.
        assert_eq!(
            csharp_to_ts("List<(int, string)>").as_deref(),
            Ok("unknown[]")
        );
        assert_eq!(
            csharp_to_ts("Dictionary<string, (int, int)>").as_deref(),
            Ok("Record<string, unknown>")
        );
        // An element that cannot cross is still refused, and the element is named.
        let refusal = csharp_to_ts("(decimal, int)").unwrap_err();
        assert!(refusal.contains("decimal"), "{refusal}");
        // Eight elements: `ValueTuple<T1..T7, TRest>` reports its tail as one nested tuple, so the
        // generated converter threw at run time. Refused instead.
        let long = csharp_to_ts("(int, int, int, int, int, int, int, int)").unwrap_err();
        assert!(
            long.contains("more than seven") || long.contains("8 elements"),
            "{long}"
        );
        assert_eq!(
            csharp_to_ts("(int, int, int, int, int, int, int)").as_deref(),
            Ok("unknown"),
            "seven is still carried"
        );
    }

    #[test]
    fn every_overload_of_a_name_is_blocked() {
        let src = "namespace Acme;\npublic static class Nums\n{\n\
                   public static int Add(int a, int b) { return a + b; }\n\
                   public static double Add(double a, double b) { return a + b; }\n\
                   public static int One() { return 1; }\n}\n";
        let fns = exports("src/Nums.cs", src);
        let blocked: Vec<(&str, bool)> = fns
            .iter()
            .map(|f| (f.name.as_str(), f.blocker.is_some()))
            .collect();
        assert_eq!(blocked, [("Add", true), ("Add", true), ("One", false)]);
    }

    #[test]
    fn methods_of_two_classes_are_not_overloads() {
        let src = "namespace Acme;\npublic static class Json { public static int Parse(string s) { return 1; } }\n\
                   public static class Xml { public static int Parse(string s) { return 2; } }\n";
        let fns = exports("src/Parsers.cs", src);
        assert_eq!(fns.len(), 2);
        assert!(fns.iter().all(|f| f.blocker.is_none()), "{fns:?}");
    }

    #[test]
    fn maps_types() {
        assert_eq!(csharp_to_ts("List<string>").unwrap(), "string[]");
        assert_eq!(
            csharp_to_ts("Dictionary<string, List<int>>").unwrap(),
            "Record<string, int[]>"
        );
        assert_eq!(csharp_to_ts("double[]").unwrap(), "number[]");
        assert_eq!(csharp_to_ts("int?").unwrap(), "int | undefined");
        assert!(csharp_to_ts("decimal").is_err());
        assert!(csharp_to_ts("Task<int>").is_err());
        assert!(csharp_to_ts("Point").is_err());
    }

    #[test]
    fn finds_public_static_methods_in_namespaces() {
        let src = "using System.Collections.Generic;\nnamespace Acme.Text;\n\
                   public static class Slug {\n\
                   public static string Slugify(string text, int max) => text;\n\
                   public static List<string> Words(string text) { return new(); }\n\
                   public static T Id<T>(T x) => x;\n\
                   public static void Swap(ref int a, ref int b) {}\n\
                   static int Hidden() => 1;\n\
                   public int Instance() => 1;\n}\n\
                   internal static class Private { public static int No() => 1; }\n";
        let fns = exports("src/Text/Slug.cs", src);
        let names: Vec<&str> = fns.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["Slugify", "Words", "Id", "Swap"]);
        assert_eq!(fns[0].params[1].ts_type, "int");
        assert_eq!(
            fns[0].prototype.as_deref(),
            Some("Acme.Text.Slug.Slugify(string text, int max)")
        );
        assert_eq!(fns[1].returns, "string[]");
        assert!(fns[2].blocker.is_some());
        assert!(
            fns[3]
                .blocker
                .as_deref()
                .is_some_and(|b| b.contains("reference"))
        );

        let block = "namespace Acme { namespace Text { public class A { public static bool B() => true; } } }";
        let fns = exports("A.cs", block);
        assert_eq!(fns[0].prototype.as_deref(), Some("Acme.Text.A.B()"));
    }

    #[test]
    fn a_default_that_names_a_constant_stays_in_csharp() {
        let src = "namespace Acme.Textkit.Text;\n\
                   public static class Pad {\n\
                   public const int Width = 8;\n\
                   public static string Left(string @class, int width = Width, string sep = \"\\\"\\\\\") => @class;\n\
                   public static string Right(string s, int width = Pad.Width) => s;\n\
                   public static int Twice(int n = Width * 2) => n;\n\
                   public static string Name(string @event, int @params = 0) => @event;\n\
                   public static string Lit(int n = 0, string s = \"a\", bool b = false, double d = -1.5, int m = -3, string? t = null, int z = default, long l = 10L, string v = @\"x\\y\") => s;\n\
                   public static int Typed(int n = default(int)) => n;\n\
                   public static int Hidden(System.Collections.Generic.List<int> xs = default(Inner)) => 1;\n\
                   }\n";
        let fns = exports("src/Text/Pad.cs", src);
        let blocker = |name: &str| {
            fns.iter()
                .find(|f| f.name == name)
                .unwrap_or_else(|| panic!("{name} not in {fns:?}"))
                .blocker
                .clone()
        };
        assert_eq!(
            blocker("Left").as_deref(),
            Some("has a default that names `Width`, which the wrapper cannot see")
        );
        assert_eq!(
            blocker("Right").as_deref(),
            Some("has a default that names `Pad.Width`, which the wrapper cannot see")
        );
        assert!(
            blocker("Twice")
                .as_deref()
                .is_some_and(|b| b.contains("`Width * 2`")),
            "{:?}",
            blocker("Twice")
        );
        assert_eq!(blocker("Name"), None);
        assert_eq!(blocker("Lit"), None);
        assert_eq!(blocker("Typed"), None);
        assert!(
            blocker("Hidden")
                .as_deref()
                .is_some_and(|b| b.contains("`default(Inner)`")),
            "{:?}",
            blocker("Hidden")
        );
        let lit = fns.iter().find(|f| f.name == "Lit").unwrap();
        assert_eq!(lit.params[0].default.as_deref(), Some("0"));
        assert_eq!(lit.params[3].default.as_deref(), Some("-1.5"));
    }

    #[test]
    fn flags_risks_and_usings() {
        let src = "using System.Text.RegularExpressions;\nusing Newtonsoft.Json;\n\
                   class C { async Task<int> F(string s) { lock (this) {} \
                   var r = Regex.IsMatch(s, @\"(?<=a)b\"); decimal d = 1m; \
                   return s.Substring(1).Length / 2; } }";
        let facts = scan(src);
        let specs: Vec<&str> = facts.imports.iter().map(|i| i.specifier.as_str()).collect();
        assert_eq!(specs, ["System.Text.RegularExpressions", "Newtonsoft.Json"]);
        for risk in [
            Risk::Async,
            Risk::Concurrency,
            Risk::RegexSyntax,
            Risk::NumberSemantics,
            Risk::StringOffsets,
            Risk::DivisionSemantics,
        ] {
            assert!(
                facts.risks.contains_key(&risk),
                "{risk:?}: {:?}",
                facts.risks
            );
        }
    }

    #[test]
    fn flags_target_typed_hash_collections() {
        let src = "using System.Collections.Generic;\n\
                   class C {\n\
                   private readonly Dictionary<string, int> counts = new();\n\
                   private readonly HashSet<string> names = new();\n\
                   void F() {\n\
                   HashSet<string> seen = new();\n\
                   Dictionary<string, int> lengths = new();\n\
                   List<int> xs = new();\n\
                   var explicitSet = new HashSet<string>();\n\
                   var explicitMap = new Dictionary<string, int>();\n\
                   }\n\
                   }";
        let facts = scan(src);
        assert_eq!(
            facts.risks.get(&Risk::UnorderedIteration),
            Some(&vec![3, 4, 6, 7, 9, 10]),
            "{:?}",
            facts.risks
        );
    }

    #[test]
    fn target_typed_type_resolves_nested_initializer_types() {
        let src = "using System.Collections.Generic;\n\
                   class C {\n\
                   void F() {\n\
                   Dictionary<string, List<int>> listValues = new() { [\"x\"] = new() };\n\
                   Dictionary<string, HashSet<int>> hashValues = new() { [\"x\"] = new() };\n\
                   Dictionary<string, List<int>> listPairs = new() { { \"x\", new() } };\n\
                   Dictionary<string, HashSet<int>> hashPairs = new() { { \"x\", new() } };\n\
                   HashSet<HashSet<int>> nestedSets = new() { new() };\n\
                   Dictionary<string, int> plain = new();\n\
                   }\n\
                   }";
        let facts = scan(src);
        assert_eq!(
            facts.risks.get(&Risk::UnorderedIteration),
            Some(&vec![4, 5, 5, 6, 7, 7, 8, 8, 9]),
            "{:?}",
            facts.risks
        );
    }

    #[test]
    fn classifies_test_sources_in_a_root_project_without_test_suffixes() {
        let dir = std::env::temp_dir().join(format!(
            "rust-anything-csharp-test-root-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(
            dir.join("Tests.csproj"),
            "<Project><IsTestProject>true</IsTestProject></Project>",
        )
        .unwrap();
        std::fs::write(dir.join("ValidatorCases.cs"), "class ValidatorCases {}").unwrap();
        std::fs::write(dir.join("src/Library.csproj"), "<Project />").unwrap();
        std::fs::write(dir.join("src/Library.cs"), "public class Library {}").unwrap();
        let ws = discover(&dir).unwrap();
        std::fs::remove_dir_all(dir).unwrap();
        assert_eq!(ws.files[0].kind, FileKind::Test);
        assert_eq!(ws.files[1].kind, FileKind::Source);
    }

    #[test]
    fn resolves_records_and_plain_classes() {
        let src = "namespace A;\n\
                   public record Point(double X, double Y);\n\
                   public class Box { public string Label { get; set; } = \"\"; public int[] Sizes { get; init; } }\n\
                   public class Made { public Made(int n) {} public int N { get; set; } }\n\
                   public class Kid : Box { public int Age { get; set; } }\n\
                   public class Holder { public decimal Amount { get; set; } }\n";
        let tree = syntax::parse(&language(), src).unwrap();
        let mut shapes = HashMap::new();
        collect_shapes(tree.root_node(), src, &mut shapes);
        SHAPES.with(|s| *s.borrow_mut() = shapes);
        assert_eq!(csharp_to_ts("Point").unwrap(), "{ X: number; Y: number }");
        assert_eq!(
            csharp_to_ts("List<Box>").unwrap(),
            "({ Label: string; Sizes: int[] })[]"
        );
        assert!(
            csharp_to_ts("Made")
                .unwrap_err()
                .contains("not a plain record")
        );
        assert!(
            csharp_to_ts("Kid")
                .unwrap_err()
                .contains("not a plain record")
        );
        assert!(
            csharp_to_ts("Holder")
                .unwrap_err()
                .contains("`Holder.Amount` uses `decimal`")
        );
        SHAPES.with(|s| s.borrow_mut().clear());
    }

    #[test]
    fn reads_package_references() {
        let proj = r#"<Project Sdk="Microsoft.NET.Sdk"><ItemGroup>
            <PackageReference Include="Newtonsoft.Json" Version="13.0.3" />
            <PackageReference Include="Serilog" Version="4.0.0"></PackageReference>
            </ItemGroup></Project>"#;
        assert_eq!(package_references(proj), ["Newtonsoft.Json", "Serilog"]);
    }

    #[test]
    fn excludes_build_only_and_private_assets_all_packages() {
        let proj = r#"<Project Sdk="Microsoft.NET.Sdk"><ItemGroup>
            <PackageReference Include="Newtonsoft.Json" Version="13.0.3" />
            <PackageReference Include="Microsoft.SourceLink.GitHub" Version="8.0.0" />
            <PackageReference Include="StyleCop.Analyzers" Version="1.2.0" />
            <PackageReference Include="coverlet.collector" Version="6.0.0" />
            <PackageReference Include="SomeGenerator" Version="1.0.0" PrivateAssets="all" />
            <PackageReference Include="AnotherGen" Version="1.0.0" PrivateAssets='ALL' />
            <PackageReference Include="Serilog" Version="4.0.0" />
            <PackageReference Include="PolySharp" Version="1.14.1">
              <PrivateAssets> All </PrivateAssets>
              <IncludeAssets>runtime; build; native; contentfiles; analyzers</IncludeAssets>
            </PackageReference>
            <PackageReference Include="PartialPrivate" Version="1.0.0" PrivateAssets="analyzers" />
            </ItemGroup></Project>"#;
        assert_eq!(
            package_references(proj),
            ["Newtonsoft.Json", "Serilog", "PartialPrivate"]
        );
        // Test-project detection still inspects unfiltered references (e.g. a runner with
        // PrivateAssets="all" when xunit itself comes from Directory.Build.props).
        let test_proj = r#"<Project Sdk="Microsoft.NET.Sdk"><ItemGroup>
            <PackageReference Include="xunit.runner.visualstudio" Version="2.8.0" PrivateAssets="all" />
            </ItemGroup></Project>"#;
        assert!(is_test_project(test_proj));
        assert!(package_references(test_proj).is_empty());
    }
}
