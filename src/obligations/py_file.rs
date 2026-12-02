//! Reading of a Python file for the registry: what it exports (functions, classes, values,
//! names in `__all__`, re-exports of an `__init__.py`) and every explicit stop (`raise`,
//! `sys.exit(...)`, `parser.error(...)`) with the function that contains it.

use std::collections::{HashMap, HashSet};

use tree_sitter::Node;

use super::facts::{FileFacts, MAX_DEPTH, Named, Raise, collapse, dedupe_last};
use crate::lang::python::{dunder_all, mentions_all_checked};
use crate::lang::syntax::{self, line, named_children, text};

/// What a name at file level binds.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Bound {
    Value,
    /// Imported. `own`: relative or from the package itself; `submodule`: `from . import x`.
    Import {
        own: bool,
        submodule: bool,
    },
}

/// The nodes that contain file-level statements without opening a scope.
const BLOCKS: [&str; 13] = [
    "if_statement",
    "elif_clause",
    "else_clause",
    "try_statement",
    "except_clause",
    "except_group_clause",
    "finally_clause",
    "with_statement",
    "for_statement",
    "while_statement",
    "match_statement",
    "case_clause",
    "block",
];

/// `own`: the package names of the repository (a folder that contains an `__init__.py`).
pub(super) fn read(path: &str, source: &str, own: &HashSet<String>) -> FileFacts {
    let mut facts = FileFacts::default();
    let Some(tree) = syntax::parse(&tree_sitter_python::LANGUAGE.into(), source) else {
        facts.parse_errors = 1;
        return facts;
    };
    let root = tree.root_node();
    let mut errors = 0;
    syntax::walk(root, |n| {
        if n.is_error() || n.is_missing() {
            errors += 1;
        }
    });
    facts.parse_errors = errors;

    let (functions, classes) = crate::lang::python::exports(path, source);
    let mut covered: Vec<String> = Vec::new();
    for f in functions {
        covered.push(f.name.clone());
        facts.named.push(Named::new(f.name, f.line, None));
    }
    let mut class_names: Vec<String> = Vec::new();
    for class in classes {
        class_names.push(class.name.clone());
        covered.push(class.name.clone());
        if class.methods.is_empty() {
            facts
                .named
                .push(Named::new(class.name.clone(), class.line, Some("class")));
        }
        for m in class.methods {
            facts.named.push(Named::new(
                format!("{}.{}", class.name, m.name),
                m.line,
                None,
            ));
        }
    }

    module_level(path, source, root, &covered, own, &mut facts);
    class_attributes(root, source, &class_names, &mut facts);
    failures(root, source, &mut facts);
    dynamic_imports(root, source, &mut facts);
    facts.named = dedupe_last(facts.named);
    facts
}

fn is_init(path: &str) -> bool {
    path.rsplit('/').next() == Some("__init__.py")
}

/// The names an assignment target written out in full receives. `false` when the target is
/// deeper than the bound: the names below it are not read.
fn targets(node: Node, source: &str, out: &mut Vec<String>, depth: usize) -> bool {
    if depth >= MAX_DEPTH {
        return false;
    }
    match node.kind() {
        "identifier" => {
            out.push(text(node, source).to_string());
            true
        }
        // `a, *rest = ...`: `rest` is bound too.
        "pattern_list" | "tuple_pattern" | "list_pattern" | "list_splat_pattern" => {
            let mut complete = true;
            for child in named_children(node) {
                complete &= targets(child, source, out, depth + 1);
            }
            complete
        }
        // `x.y = ...` and `x[k] = ...` change an object, they bind no name of the module.
        _ => true,
    }
}

/// The reason for an assignment target too deep to read.
const DEEP_TARGET: &str = "an assignment target nested too deeply to read";

/// What a `from m import ...` binds: the module, the names under which they arrive, and whether
/// there is a star.
fn from_import(stmt: Node, source: &str) -> (String, Vec<String>, bool) {
    let module = stmt
        .child_by_field_name("module_name")
        .map(|m| text(m, source).to_string())
        .unwrap_or_default();
    let mut names = Vec::new();
    let mut cursor = stmt.walk();
    for child in stmt.children_by_field_name("name", &mut cursor) {
        match child.kind() {
            "aliased_import" => {
                if let Some(alias) = child.child_by_field_name("alias") {
                    names.push(text(alias, source).to_string());
                }
            }
            _ => names.push(text(child, source).to_string()),
        }
    }
    let star = named_children(stmt)
        .iter()
        .any(|c| c.kind() == "wildcard_import");
    (module, names, star)
}

/// `if __name__ == "__main__":` (in both orders): what this block binds is the program, not an
/// API.
fn is_main_guard(node: Node, source: &str) -> bool {
    node.kind() == "if_statement"
        && node.child_by_field_name("condition").is_some_and(|c| {
            let c = text(c, source).replace(' ', "").replace('\'', "\"");
            c == "__name__==\"__main__\"" || c == "\"__main__\"==__name__"
        })
}

fn definition_of(node: Node) -> Node {
    if node.kind() == "decorated_definition" {
        node.child_by_field_name("definition").unwrap_or(node)
    } else {
        node
    }
}

/// What the reading of the file level gathers.
struct Module<'a> {
    source: &'a str,
    own: &'a HashSet<String>,
    all: Option<Vec<String>>,
    covered: &'a [String],
    bound: HashMap<String, (u32, Bound)>,
    /// The names imported in two branches of a `try` (`except ImportError`), one of them relative.
    fallback: HashSet<String>,
    /// (line, module, star) of each `from m import ...`.
    from_imports: Vec<(u32, String, bool)>,
    conditional: Vec<Named>,
    unresolved: Vec<(u32, String)>,
    unreadable: Vec<(u32, String)>,
}

impl Module<'_> {
    fn public(&self, name: &str) -> bool {
        match &self.all {
            Some(names) => names.iter().any(|n| n == name),
            None => !name.starts_with('_'),
        }
    }

    fn too_deep(&mut self, at: u32) {
        if self.unreadable.is_empty() {
            self.unreadable.push((
                at,
                format!(
                    "the file nests deeper than {MAX_DEPTH} levels: the part below is not read"
                ),
            ));
        }
    }

    fn record_import(&mut self, statement: Node) {
        let at = line(statement);
        let (module, names, star) = from_import(statement, self.source);
        let top = module
            .trim_start_matches('.')
            .split('.')
            .next()
            .unwrap_or("");
        let own = module.starts_with('.') || self.own.contains(top);
        let submodule = !module.is_empty() && module.chars().all(|c| c == '.');
        for name in names {
            self.bound
                .insert(name, (at, Bound::Import { own, submodule }));
        }
        self.from_imports.push((at, module, star));
    }

    /// `import a.b` binds `a`, `import a.b as c` binds `c`.
    fn record_plain_import(&mut self, statement: Node) {
        let at = line(statement);
        for child in named_children(statement) {
            let whole = text(child, self.source);
            let name = match child.kind() {
                "aliased_import" => child
                    .child_by_field_name("alias")
                    .map(|a| text(a, self.source).to_string()),
                _ => whole.split('.').next().map(str::to_string),
            };
            // The grammar always gives `aliased_import` an alias; without one, the tree has an
            // error and `parse_errors` already makes a site.
            if let Some(name) = name {
                let top = whole.split('.').next().unwrap_or("");
                let own = self.own.contains(top);
                self.bound.insert(
                    name,
                    (
                        at,
                        Bound::Import {
                            own,
                            submodule: false,
                        },
                    ),
                );
            }
        }
    }

    /// What makes module names without a way to list them.
    fn dynamic(&mut self, statement: Node) {
        let source = self.source;
        let namespace = |n: Node| {
            n.kind() == "call"
                && n.child_by_field_name("function")
                    .is_some_and(|f| matches!(text(f, source), "globals" | "vars" | "locals"))
        };
        for node in named_children(statement) {
            if node.kind() == "call"
                && node
                    .child_by_field_name("function")
                    .is_some_and(|f| text(f, source) == "exec")
            {
                self.unresolved.push((
                    line(node),
                    "`exec` runs code from a string at the module's level: the names it binds are not listed"
                        .to_string(),
                ));
                continue;
            }
            let hit = match node.kind() {
                "assignment" => node
                    .child_by_field_name("left")
                    .filter(|l| l.kind() == "subscript")
                    .and_then(|l| l.child_by_field_name("value"))
                    .is_some_and(namespace),
                "call" => {
                    let function = node.child_by_field_name("function");
                    let setattr = function.is_some_and(|f| text(f, source) == "setattr")
                        && node
                            .child_by_field_name("arguments")
                            .and_then(|a| named_children(a).first().copied())
                            .is_some_and(|a| text(a, source).contains("sys.modules"));
                    let update = function.is_some_and(|f| {
                        f.kind() == "attribute"
                            && f.child_by_field_name("object").is_some_and(namespace)
                    });
                    setattr || update
                }
                _ => false,
            };
            if hit {
                self.unresolved.push((
                    line(node),
                    "the module's names are assigned dynamically (`globals()[...]`, \
                     `setattr(sys.modules[...])`): they are not listed"
                        .to_string(),
                ));
            }
        }
    }

    fn assignments(&mut self, statement: Node, top: bool) {
        for node in named_children(statement) {
            if node.kind() != "assignment" {
                continue;
            }
            if node.child_by_field_name("right").is_none() {
                continue;
            }
            let mut names = Vec::new();
            let mut link = Some(node);
            while let Some(assignment) = link.filter(|n| n.kind() == "assignment") {
                if let Some(left) = assignment.child_by_field_name("left")
                    && !targets(left, self.source, &mut names, 0)
                {
                    self.unresolved.push((line(node), DEEP_TARGET.to_string()));
                }
                link = assignment.child_by_field_name("right");
            }
            for name in names {
                if top {
                    self.bound.insert(name, (line(statement), Bound::Value));
                } else if self.public(&name) && !self.covered.contains(&name) {
                    self.conditional
                        .push(Named::new(name, line(node), Some("conditional value")));
                }
            }
        }
    }

    /// The names the `from` statements of a branch import, with a mark telling whether an import
    /// is the package's own.
    fn branch_imports(&self, node: Node, depth: usize, out: &mut Vec<(String, bool)>) {
        // Never reached: the descent only goes from an `except` to its `block`, and a `block`
        // does not directly contain a `block`; the depth stays under 3. The bound protects the
        // stack should the grammar change, and what it would cut only adds fallback names.
        if depth >= MAX_DEPTH {
            return;
        }
        for child in named_children(node) {
            match child.kind() {
                "import_from_statement" => {
                    let (module, names, _) = from_import(child, self.source);
                    let top = module
                        .trim_start_matches('.')
                        .split('.')
                        .next()
                        .unwrap_or("");
                    let own = module.starts_with('.') || self.own.contains(top);
                    out.extend(names.into_iter().map(|n| (n, own)));
                }
                "block" | "except_clause" | "except_group_clause" => {
                    self.branch_imports(child, depth + 1, out);
                }
                _ => {}
            }
        }
    }

    /// `try: from ._speedups import parse` / `except ImportError: from ._pure import parse`.
    fn fallbacks(&mut self, statement: Node) {
        let mut branches: Vec<Vec<(String, bool)>> = Vec::new();
        for child in named_children(statement) {
            if matches!(
                child.kind(),
                "block" | "except_clause" | "except_group_clause"
            ) {
                let mut names = Vec::new();
                self.branch_imports(child, 0, &mut names);
                branches.push(names);
            }
        }
        let mut seen: HashMap<&str, (usize, bool)> = HashMap::new();
        for branch in &branches {
            let mut in_branch: HashSet<&str> = HashSet::new();
            for (name, own) in branch {
                let entry = seen.entry(name.as_str()).or_insert((0, false));
                if in_branch.insert(name.as_str()) {
                    entry.0 += 1;
                }
                entry.1 |= *own;
            }
        }
        let found: Vec<String> = seen
            .into_iter()
            .filter(|(_, (n, own))| *n >= 2 && *own)
            .map(|(name, _)| name.to_string())
            .collect();
        self.fallback.extend(found);
    }

    /// The definitions, assignments and imports under an `if`, a `try`...: they exist under a
    /// condition, and are named all the same.
    fn block(&mut self, node: Node, depth: usize) {
        if depth >= MAX_DEPTH {
            self.too_deep(line(node));
            return;
        }
        if node.kind() == "try_statement" {
            self.fallbacks(node);
        }
        for child in named_children(node) {
            let definition = definition_of(child);
            match definition.kind() {
                "function_definition" | "class_definition" => {
                    // Without a name, the tree has an error: `parse_errors` already makes a site.
                    let Some(name) = definition
                        .child_by_field_name("name")
                        .map(|n| text(n, self.source).to_string())
                    else {
                        continue;
                    };
                    if name == "__getattr__" {
                        self.getattr(definition);
                    } else if self.public(&name) && !self.covered.contains(&name) {
                        self.conditional.push(Named::new(
                            name,
                            line(definition),
                            Some("conditional definition"),
                        ));
                    }
                }
                "expression_statement" => {
                    self.assignments(definition, false);
                    self.dynamic(definition);
                }
                "import_from_statement" => self.record_import(definition),
                "import_statement" => self.record_plain_import(definition),
                "type_alias_statement" => self.type_alias(definition, false),
                kind if BLOCKS.contains(&kind) && !is_main_guard(definition, self.source) => {
                    self.block(definition, depth + 1);
                }
                // The other statements bind no name of the module.
                _ => {}
            }
        }
    }

    fn type_alias(&mut self, statement: Node, top: bool) {
        let Some(name) = statement
            .child_by_field_name("left")
            .and_then(first_identifier)
            .map(|n| text(n, self.source).to_string())
        else {
            return;
        };
        if top {
            self.bound.insert(name, (line(statement), Bound::Value));
        } else if self.public(&name) && !self.covered.contains(&name) {
            self.conditional
                .push(Named::new(name, line(statement), Some("conditional value")));
        }
    }

    fn getattr(&mut self, definition: Node) {
        self.unresolved.push((
            line(definition),
            "a module-level `__getattr__` provides names that are not listed".to_string(),
        ));
    }
}

fn first_identifier(node: Node) -> Option<Node> {
    if node.kind() == "identifier" {
        return Some(node);
    }
    named_children(node).into_iter().find_map(first_identifier)
}

fn module_level(
    path: &str,
    source: &str,
    root: Node,
    covered: &[String],
    own: &HashSet<String>,
    facts: &mut FileFacts,
) {
    let all = dunder_all(root, source);
    let init = is_init(path);
    let mut m = Module {
        source,
        own,
        all,
        covered,
        bound: HashMap::new(),
        fallback: HashSet::new(),
        from_imports: Vec::new(),
        conditional: Vec::new(),
        unresolved: Vec::new(),
        unreadable: Vec::new(),
    };
    let mut all_line = 1;
    let mut dynamic_all: Option<u32> = None;

    for statement in named_children(root) {
        let at = line(statement);
        let definition = definition_of(statement);
        match definition.kind() {
            "function_definition" if text_of_name(definition, source) == Some("__getattr__") => {
                m.getattr(definition);
                continue;
            }
            "function_definition" | "class_definition" => continue,
            _ => {}
        }
        if is_main_guard(statement, source) {
            continue;
        }
        match mentions_all_checked(statement, source) {
            Some(true) => {
                all_line = at;
                if m.all.is_none() && dynamic_all.is_none() {
                    dynamic_all = Some(at);
                }
            }
            Some(false) => {}
            // Too deep to know: the reason is the nesting, not a built `__all__`.
            None => m.too_deep(at),
        }
        match statement.kind() {
            "expression_statement" => {
                m.assignments(statement, true);
                m.dynamic(statement);
            }
            "import_from_statement" => m.record_import(statement),
            "import_statement" => m.record_plain_import(statement),
            "type_alias_statement" => m.type_alias(statement, true),
            kind if BLOCKS.contains(&kind) => m.block(statement, 0),
            // The other statements (`del`, `assert`, `global`, `pass`, an expression) bind no name
            // of the module; the definitions are read by `exports` above.
            _ => {}
        }
    }

    if let Some(at) = dynamic_all {
        facts.unresolved.push((
            at,
            "`__all__` is built or changed in a way the scan cannot follow, so the public names \
             are taken from the names without a leading underscore"
                .to_string(),
        ));
    }

    // The stars: the names come from elsewhere. They are read in the target file if it is in the
    // inventory, otherwise they cannot be named.
    if m.all.is_none() {
        for (at, module, star) in &m.from_imports {
            if !*star {
                continue;
            }
            if module.starts_with('.') {
                facts.relative_reexports.push((*at, module.clone()));
            } else {
                facts.unresolved.push((
                    *at,
                    format!("`from {module} import *` re-exports names this scan does not list"),
                ));
            }
        }
    }

    let mut listed: Vec<Named> = Vec::new();
    match &m.all {
        Some(names) => {
            for name in names {
                if covered.contains(name) {
                    continue;
                }
                let (at, detail) = match m.bound.get(name) {
                    Some((at, Bound::Import { .. })) => (*at, "re-export"),
                    Some((at, Bound::Value)) => (*at, "value"),
                    None => (all_line, "listed in __all__"),
                };
                listed.push(Named::new(name.clone(), at, Some(detail)));
            }
        }
        None => {
            for (name, (at, kind)) in &m.bound {
                if name.starts_with('_') || covered.contains(name) {
                    continue;
                }
                match kind {
                    Bound::Value => listed.push(Named::new(name.clone(), *at, Some("value"))),
                    // Only an `__init__.py` re-exports through its imports, and only those of the
                    // package itself; the fallback import of a `try` counts everywhere.
                    Bound::Import { own, submodule } => {
                        if (init && *own && !*submodule) || m.fallback.contains(name) {
                            listed.push(Named::new(name.clone(), *at, Some("re-export")));
                        }
                    }
                }
            }
        }
    }
    listed.retain(|n| m.public(&n.name));
    listed.sort_by(|a, b| (a.line, &a.name).cmp(&(b.line, &b.name)));
    facts.named.extend(listed);
    facts.named.extend(m.conditional);
    facts.unresolved.extend(m.unresolved);
    facts.unreadable.extend(m.unreadable);
}

fn text_of_name<'s>(definition: Node, source: &'s str) -> Option<&'s str> {
    definition
        .child_by_field_name("name")
        .map(|n| text(n, source))
}

/// The public class attributes and nested classes of the exported classes: they are named
/// `Class.name` like the methods.
fn class_attributes(root: Node, source: &str, exported: &[String], facts: &mut FileFacts) {
    for item in named_children(root) {
        let definition = definition_of(item);
        if definition.kind() != "class_definition" {
            continue;
        }
        // The grammar requires a name and a body: without them, the tree has an error and
        // `parse_errors` already makes a site on every family.
        let Some(name) = text_of_name(definition, source).map(str::to_string) else {
            continue;
        };
        // A private class (which `exports` does not list) does not offer its attributes.
        if !exported.contains(&name) {
            continue;
        }
        let Some(body) = definition.child_by_field_name("body") else {
            continue;
        };
        for statement in named_children(body) {
            // `@dataclass class Inner:` is a nested class like any other.
            let inner_class = definition_of(statement);
            match inner_class.kind() {
                "class_definition" => {
                    if let Some(inner) = text_of_name(inner_class, source)
                        && !inner.starts_with('_')
                    {
                        facts.named.push(Named::new(
                            format!("{name}.{inner}"),
                            line(inner_class),
                            Some("nested class"),
                        ));
                    }
                }
                "expression_statement" => {
                    for node in named_children(statement) {
                        if node.kind() != "assignment" {
                            continue;
                        }
                        let mut names = Vec::new();
                        let mut link = Some(node);
                        while let Some(assignment) = link.filter(|n| n.kind() == "assignment") {
                            if let Some(left) = assignment.child_by_field_name("left")
                                && !targets(left, source, &mut names, 0)
                            {
                                facts.unresolved.push((line(node), DEEP_TARGET.to_string()));
                            }
                            link = assignment.child_by_field_name("right");
                        }
                        for attribute in names.into_iter().filter(|n| !n.starts_with('_')) {
                            facts.named.push(Named::new(
                                format!("{name}.{attribute}"),
                                line(node),
                                Some("class attribute"),
                            ));
                        }
                    }
                }
                // The methods come from `exports`; the rest (`pass`, docstring, `if` in the body)
                // binds no attribute named here.
                _ => {}
            }
        }
    }
}

/// The functions that load a module by its name at run time.
const IMPORTERS: [&str; 4] = [
    "__import__",
    "importlib.import_module",
    "import_module",
    "importlib.__import__",
];

/// A module loaded by `importlib.import_module(...)` or `__import__(...)`: the import scanner
/// does not list it, so the closure does not follow it, literal name or not. The loaded module
/// can declare any family.
fn dynamic_imports(root: Node, source: &str, facts: &mut FileFacts) {
    let mut found: Vec<(u32, String)> = Vec::new();
    syntax::walk(root, |n| {
        if n.kind() != "call" {
            return;
        }
        let Some(function) = n.child_by_field_name("function") else {
            return;
        };
        let callee = text(function, source);
        if !IMPORTERS.contains(&callee) {
            return;
        }
        let first = n
            .child_by_field_name("arguments")
            .and_then(|a| named_children(a).first().copied());
        let reason = match first {
            Some(a) if a.kind() == "string" => format!(
                "`{}` loads a module by name: it is not followed",
                collapse(text(n, source))
            ),
            _ => format!(
                "`{callee}(...)` loads a module whose name is not a literal: it is not read"
            ),
        };
        found.push((line(n), reason));
    });
    facts.unreadable.extend(found);
}

/// The names (`parser`, `self.parser`, `sub`) that receive an argparse parser built in the file.
fn argparse_parsers(root: Node, source: &str) -> HashSet<String> {
    let mut out = HashSet::new();
    syntax::walk(root, |n| {
        if n.kind() != "assignment" {
            return;
        }
        let (Some(left), Some(right)) = (
            n.child_by_field_name("left"),
            n.child_by_field_name("right"),
        ) else {
            return;
        };
        if right.kind() != "call" {
            return;
        }
        let function = right
            .child_by_field_name("function")
            .map_or("", |f| text(f, source));
        if function.ends_with("ArgumentParser") || function.ends_with(".add_parser") {
            out.insert(text(left, source).to_string());
        }
    });
    out
}

/// A call that stops the program on an error: `sys.exit(x)`, `exit(x)`, `quit(x)`,
/// `os._exit(x)` (except `0`, `None` or nothing) and `parser.error(...)` of an argparse parser.
fn is_failure(call: Node, source: &str, parsers: &HashSet<String>) -> bool {
    let Some(function) = call.child_by_field_name("function") else {
        return false;
    };
    let exiting = match function.kind() {
        "identifier" => matches!(text(function, source), "exit" | "quit"),
        "attribute" => matches!(text(function, source), "sys.exit" | "os._exit"),
        _ => false,
    };
    if exiting {
        let first = call
            .child_by_field_name("arguments")
            .and_then(|a| named_children(a).first().copied());
        return match first {
            None => false,
            Some(a) => !(a.kind() == "none" || (a.kind() == "integer" && text(a, source) == "0")),
        };
    }
    function.kind() == "attribute"
        && function
            .child_by_field_name("attribute")
            .is_some_and(|a| text(a, source) == "error")
        && function
            .child_by_field_name("object")
            .is_some_and(|o| parsers.contains(text(o, source)))
}

/// A `raise` or a stop call with the named function that contains it.
fn failures(root: Node, source: &str, facts: &mut FileFacts) {
    struct Scan<'a> {
        source: &'a str,
        parsers: HashSet<String>,
        /// The scope stack: (is a class, name).
        scopes: Vec<(bool, String)>,
        out: Vec<Raise>,
        deep: Option<u32>,
    }

    /// The nearest function, prefixed with its class when it is a method.
    fn owner(scopes: &[(bool, String)]) -> String {
        let Some(i) = scopes.iter().rposition(|(class, _)| !class) else {
            return "(module)".to_string();
        };
        match i.checked_sub(1).and_then(|j| scopes.get(j)) {
            Some((true, class)) => format!("{class}.{}", scopes[i].1),
            _ => scopes[i].1.clone(),
        }
    }

    fn go(node: Node, scan: &mut Scan, depth: usize) {
        if depth >= MAX_DEPTH {
            scan.deep.get_or_insert(line(node));
            return;
        }
        let kind = node.kind();
        let scope = match kind {
            "function_definition" | "class_definition" => node
                .child_by_field_name("name")
                .map(|n| (kind == "class_definition", text(n, scan.source).to_string())),
            _ => None,
        };
        if kind == "raise_statement"
            || (kind == "call" && is_failure(node, scan.source, &scan.parsers))
        {
            scan.out.push(Raise {
                owner: owner(&scan.scopes),
                line: line(node),
                statement: collapse(text(node, scan.source)),
            });
        }
        let pushed = scope.is_some();
        scan.scopes.extend(scope);
        for child in named_children(node) {
            go(child, scan, depth + 1);
        }
        if pushed {
            scan.scopes.pop();
        }
    }

    let mut scan = Scan {
        source,
        parsers: argparse_parsers(root, source),
        scopes: Vec::new(),
        out: Vec::new(),
        deep: None,
    };
    go(root, &mut scan, 0);
    facts.raises.extend(scan.out);
    if let Some(at) = scan.deep
        && !facts
            .unreadable
            .iter()
            .any(|(_, r)| r.starts_with("the file nests"))
    {
        facts.unreadable.push((
            at,
            format!("the file nests deeper than {MAX_DEPTH} levels: the part below is not read"),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(path: &str, source: &str) -> FileFacts {
        let own: HashSet<String> = ["pkg".to_string()].into();
        super::read(path, source, &own)
    }

    fn names(facts: &FileFacts) -> Vec<(&str, Option<&str>)> {
        facts
            .named
            .iter()
            .map(|n| (n.name.as_str(), n.detail.as_deref()))
            .collect()
    }

    #[test]
    fn raises_know_their_function_and_class() {
        let facts = read(
            "m.py",
            "def a():\n    raise ValueError('x')\n\nclass C:\n    def m(self):\n        def inner():\n            raise KeyError\n        raise\n\nraise SystemExit(1)\n",
        );
        let seen: Vec<(&str, u32)> = facts
            .raises
            .iter()
            .map(|r| (r.owner.as_str(), r.line))
            .collect();
        assert_eq!(seen, [("a", 2), ("inner", 7), ("C.m", 8), ("(module)", 10)]);
        assert_eq!(facts.raises[0].statement, "raise ValueError('x')");
    }

    #[test]
    fn exit_calls_and_argparse_errors_are_failures_but_a_clean_exit_is_not() {
        let facts = read(
            "m.py",
            "import sys, os, argparse\nparser = argparse.ArgumentParser()\ndef main():\n    sys.exit('usage')\n    exit(2)\n    quit(1)\n    os._exit(3)\n    sys.exit(0)\n    sys.exit()\n    sys.exit(None)\n    parser.error('bad')\n    other.error('x')\n",
        );
        let seen: Vec<&str> = facts.raises.iter().map(|r| r.statement.as_str()).collect();
        assert_eq!(
            seen,
            [
                "sys.exit('usage')",
                "exit(2)",
                "quit(1)",
                "os._exit(3)",
                "parser.error('bad')"
            ]
        );
    }

    #[test]
    fn dunder_all_names_values_and_reexports_are_exports() {
        let facts = read(
            "pkg/__init__.py",
            "from .a import f, g as h\nVERSION = '1'\n__all__ = ['f', 'h', 'VERSION', 'sub']\n",
        );
        assert_eq!(
            names(&facts),
            [
                ("f", Some("re-export")),
                ("h", Some("re-export")),
                ("VERSION", Some("value")),
                ("sub", Some("listed in __all__")),
            ]
        );
        assert!(facts.unresolved.is_empty());
    }

    #[test]
    fn an_init_reexports_only_its_own_imports_and_star_is_followed() {
        let facts = read(
            "pkg/__init__.py",
            "import os\nfrom os.path import join\nfrom pkg.core import g\nfrom . import views\nfrom .a import f\nfrom .b import *\nfrom other import *\n_x = 1\n",
        );
        assert_eq!(
            names(&facts),
            [("g", Some("re-export")), ("f", Some("re-export"))]
        );
        assert_eq!(facts.relative_reexports, [(6, ".b".to_string())]);
        assert_eq!(facts.unresolved.len(), 1);
        assert!(facts.unresolved[0].1.contains("from other import *"));
    }

    #[test]
    fn a_built_all_is_unresolved_and_a_plain_module_does_not_reexport_imports() {
        let facts = read(
            "m.py",
            "import os\nfrom x import y\n__all__ = sorted(['a'])\nA = 1\n",
        );
        assert_eq!(names(&facts), [("A", Some("value"))]);
        assert_eq!(facts.unresolved.len(), 1);
        assert_eq!(facts.unresolved[0].0, 3);
    }

    #[test]
    fn a_conditional_definition_is_named_but_the_main_guard_is_not_an_api() {
        let facts = read(
            "m.py",
            "import sys\nif sys.platform == 'x':\n    def win():\n        pass\n    LIMIT = 3\nif __name__ == '__main__':\n    args = 1\n    result = 2\nif '__main__' == __name__:\n    other = 3\n",
        );
        assert_eq!(
            names(&facts),
            [
                ("win", Some("conditional definition")),
                ("LIMIT", Some("conditional value"))
            ]
        );
    }

    #[test]
    fn an_import_with_a_fallback_in_a_try_is_one_reexport() {
        let facts = read(
            "m.py",
            "try:\n    from ._speedups import parse\nexcept ImportError:\n    from ._pure import parse\n",
        );
        assert_eq!(names(&facts), [("parse", Some("re-export"))]);
    }

    #[test]
    fn dynamic_module_names_are_reported() {
        let facts = read(
            "m.py",
            "import sys\ndef __getattr__(name):\n    return 1\nglobals()['x'] = 1\nvars()['y'] = 2\nsetattr(sys.modules[__name__], 'z', 3)\nlocals()['w'] = 4\n",
        );
        let lines: Vec<u32> = facts.unresolved.iter().map(|u| u.0).collect();
        assert_eq!(lines, [2, 4, 5, 6, 7]);
    }

    #[test]
    fn a_syntax_error_is_counted() {
        assert!(read("m.py", "def (:\n").parse_errors > 0);
        assert_eq!(read("m.py", "x = 1\n").parse_errors, 0);
    }

    fn survives(source: &str) {
        let facts = read("deep.py", source);
        let _ = facts.unresolved.len() + facts.raises.len();
    }

    fn nested_blocks(tail: &str) -> String {
        let head: String = (0..300)
            .map(|i| {
                format!(
                    "{}if x:
",
                    " ".repeat(i)
                )
            })
            .collect();
        head + &" ".repeat(300) + tail
    }

    #[test]
    fn deep_parentheses_do_not_overflow_the_stack() {
        survives(&format!(
            "deep = {}1{}
",
            "(".repeat(3000),
            ")".repeat(3000)
        ));
    }

    #[test]
    fn a_long_attribute_chain_does_not_overflow_the_stack() {
        survives(&format!(
            "x = a{}
",
            ".b".repeat(13_000)
        ));
    }

    #[test]
    fn deep_blocks_around_a_definition_do_not_overflow_the_stack() {
        survives(&nested_blocks(
            "def deep():
    pass
",
        ));
    }

    #[test]
    fn deep_blocks_around_an_exit_do_not_overflow_the_stack() {
        survives(&nested_blocks(
            "sys.exit(2)
",
        ));
    }
}
