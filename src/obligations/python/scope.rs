//! Python scopes: a name is looked up in the function that binds it, then in the functions that
//! enclose it, then in the module (`global` and `nonlocal` included). Tracked variables are
//! filed under their scope, so two functions that reuse a name do not hide each other.
//!
//! Everything is read in a single walk, without recursion; a reference is then resolved by
//! table lookups, without climbing the tree.

use std::collections::{HashMap, HashSet};

use tree_sitter::Node;

use super::ast::parameter_names;
use crate::lang::syntax::{named_children, text};

/// How many enclosing scopes are crossed, at most, to resolve a name.
const NESTING: usize = 256;

/// What may run zero or several times: the order of a call relative to the others is not proven
/// there.
const BRANCHES: &[&str] = &[
    "if_statement",
    "for_statement",
    "while_statement",
    "try_statement",
    "match_statement",
    "conditional_expression",
    "boolean_operator",
    "list_comprehension",
    "dictionary_comprehension",
    "set_comprehension",
    "generator_expression",
];

#[derive(Default)]
struct Scope {
    parent: Option<usize>,
    class: bool,
    /// The names bound here by an assignment, a parameter, a definition or a loop.
    bound: HashSet<String>,
    /// The names bound here by an `import`.
    imported: HashSet<String>,
    globals: HashSet<String>,
    nonlocals: HashSet<String>,
}

/// Where a call runs: its scope, its position, and whether it is in a branch or a loop.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pos {
    pub(super) scope: usize,
    pub(super) byte: usize,
    pub(super) branch: bool,
    pub(super) line: u32,
}

/// The order of two calls, when the source proves it.
#[derive(PartialEq, Eq)]
pub(super) enum Order {
    Before,
    After,
    Unknown,
}

#[derive(Default)]
pub(super) struct Scopes {
    root: usize,
    scopes: HashMap<usize, Scope>,
    /// The scope of each identifier of the file.
    of: HashMap<usize, usize>,
    /// The scope of each call, and whether it is in a branch.
    calls: HashMap<usize, (usize, bool)>,
    /// The names bound (other than by import) in a function or a class: the only ones that can
    /// hide a module name.
    local_names: HashSet<String>,
    /// `exec`, `globals()[...] = `...: names bound at run time, line of the first.
    pub(super) dynamic: Option<u32>,
    /// The start of the first module call that can run a function of the file during loading
    /// (`main()`, `register(handler)`): before it, the module code runs alone.
    first_load_call: Option<usize>,
}

impl Scopes {
    pub(super) fn read(root: Node, source: &str) -> Self {
        let mut out = Self {
            root: root.id(),
            ..Self::default()
        };
        out.scopes.insert(root.id(), Scope::default());
        let mut cursor = root.walk();
        // (node, scope, in a branch)
        let mut stack: Vec<(Node, usize, bool)> = vec![(root, root.id(), false)];
        let mut load_calls = Vec::new();
        let mut defs = HashSet::new();
        while let Some((node, scope, branch)) = stack.pop() {
            let mut inner = scope;
            let mut inner_branch = branch || BRANCHES.contains(&node.kind());
            let mut outer_name = None;
            match node.kind() {
                "identifier" => {
                    out.of.insert(node.id(), scope);
                }
                "call" => {
                    out.calls.insert(node.id(), (scope, branch));
                    if scope == root.id() {
                        load_calls.push(node);
                    }
                    out.dynamic_call(node, source);
                }
                "function_definition" | "lambda" | "class_definition" => {
                    let class = node.kind() == "class_definition";
                    if let Some(name) = node.child_by_field_name("name") {
                        defs.insert(text(name, source).to_string());
                        out.bind(scope, text(name, source));
                        outer_name = Some(name.id());
                    }
                    let mut new = Scope {
                        parent: Some(scope),
                        class,
                        ..Scope::default()
                    };
                    if !class {
                        new.bound.extend(parameter_names(node, source));
                        out.local_names.extend(new.bound.iter().cloned());
                    }
                    out.scopes.insert(node.id(), new);
                    inner = node.id();
                    inner_branch = false;
                }
                "assignment" | "augmented_assignment" | "for_statement" | "for_in_clause" => {
                    if let Some(left) = node.child_by_field_name("left") {
                        out.bind_targets(scope, left, source);
                    }
                }
                "named_expression" => {
                    if let Some(name) = node.child_by_field_name("name") {
                        out.bind(scope, text(name, source));
                    }
                }
                "as_pattern_target" => out.bind_targets(scope, node, source),
                "global_statement" | "nonlocal_statement" => {
                    let global = node.kind() == "global_statement";
                    for name in named_children(node) {
                        let name = text(name, source).to_string();
                        if let Some(s) = out.scopes.get_mut(&scope) {
                            if global {
                                s.globals.insert(name);
                            } else {
                                s.nonlocals.insert(name);
                            }
                        }
                    }
                }
                "import_statement" | "import_from_statement" => {
                    let mut items = node.walk();
                    for item in node.children_by_field_name("name", &mut items) {
                        let local = match item.child_by_field_name("alias") {
                            Some(alias) => text(alias, source).to_string(),
                            None => {
                                let name = item.child_by_field_name("name").unwrap_or(item);
                                let name = text(name, source);
                                name.split('.').next().unwrap_or(name).trim().to_string()
                            }
                        };
                        if let Some(s) = out.scopes.get_mut(&scope) {
                            s.imported.insert(local);
                        }
                    }
                }
                _ => {}
            }
            let children: Vec<Node> = node.children(&mut cursor).collect();
            stack.extend(children.into_iter().rev().map(|c| {
                // The name of a definition is bound in the scope that encloses it.
                if Some(c.id()) == outer_name {
                    (c, scope, branch)
                } else {
                    (c, inner, inner_branch)
                }
            }));
        }
        out.first_load_call = load_calls
            .into_iter()
            .filter(|call| runs_file_code(*call, &defs, source))
            .map(|call| call.start_byte())
            .min();
        out
    }

    /// Does `added` run before `created`? Proven within one scope outside any branch or loop,
    /// and for module code outside a branch that precedes every call able to run a function of
    /// the file during loading: a function then runs only after it.
    pub(super) fn order(&self, added: &Pos, created: &Pos) -> Order {
        if added.branch || (created.branch && added.scope == created.scope) {
            return Order::Unknown;
        }
        if added.scope == created.scope {
            return if added.byte < created.byte {
                Order::Before
            } else {
                Order::After
            };
        }
        let early = self.first_load_call.is_none_or(|first| added.byte < first);
        // A class body runs at load time, in place: only a function waits.
        let deferred = self.scopes.get(&created.scope).is_some_and(|s| !s.class);
        if added.scope == self.root && early && deferred {
            Order::Before
        } else {
            Order::Unknown
        }
    }

    fn bind(&mut self, scope: usize, name: &str) {
        if scope != self.root {
            self.local_names.insert(name.to_string());
        }
        if let Some(s) = self.scopes.get_mut(&scope) {
            s.bound.insert(name.to_string());
        }
    }

    /// The names that an assignment target binds: `a`, `a, b`, `[a, *b]`; not `x.y` or `x[0]`.
    fn bind_targets(&mut self, scope: usize, target: Node, source: &str) {
        let mut stack = vec![target];
        while let Some(node) = stack.pop() {
            match node.kind() {
                "identifier" => self.bind(scope, text(node, source)),
                "pattern_list"
                | "tuple_pattern"
                | "list_pattern"
                | "tuple"
                | "list"
                | "parenthesized_expression"
                | "list_splat_pattern"
                | "as_pattern_target" => {
                    stack.extend(named_children(node));
                }
                _ => {}
            }
        }
    }

    /// `exec(...)`, `globals()[...] = ...`, `setattr(module, ...)`: a name can be bound there
    /// without the source showing it.
    fn dynamic_call(&mut self, call: Node, source: &str) {
        let Some(function) = call.child_by_field_name("function") else {
            return;
        };
        let name = text(function, source);
        let dynamic = match name {
            "exec" => true,
            "globals" | "locals" | "vars" => call.parent().is_some_and(|p| {
                p.kind() == "subscript"
                    && p.parent().is_some_and(|a| {
                        matches!(a.kind(), "assignment" | "augmented_assignment")
                            && a.child_by_field_name("left")
                                .is_some_and(|l| l.id() == p.id())
                    })
            }),
            _ => false,
        };
        if dynamic && self.dynamic.is_none() {
            self.dynamic = Some(crate::lang::syntax::line(call));
        }
    }

    /// The scope that binds `name` seen from `scope`: the scope itself, an enclosing function
    /// (not a class), or the module.
    fn resolve(&self, scope: usize, name: &str) -> usize {
        let mut current = scope;
        let mut first = true;
        for _ in 0..NESTING {
            if current == self.root {
                return self.root;
            }
            let Some(info) = self.scopes.get(&current) else {
                return self.root;
            };
            if info.globals.contains(name) {
                return self.root;
            }
            let visible = first || !info.class;
            if visible
                && !info.nonlocals.contains(name)
                && (info.bound.contains(name) || info.imported.contains(name))
            {
                return current;
            }
            first = false;
            match info.parent {
                Some(parent) => current = parent,
                None => return self.root,
            }
        }
        self.root
    }

    /// The scope where the identifier `node` is bound; `None` for the module.
    pub(super) fn binding(&self, node: Node, source: &str) -> Option<usize> {
        let scope = *self.of.get(&node.id())?;
        let resolved = self.resolve(scope, text(node, source));
        (resolved != self.root).then_some(resolved)
    }

    /// A module name (an import) hidden at this place by a local name of the same name.
    pub(super) fn shadows_import(&self, node: Node, source: &str) -> bool {
        let name = text(node, source);
        if !self.local_names.contains(name) {
            return false;
        }
        self.binding(node, source).is_some_and(|scope| {
            self.scopes
                .get(&scope)
                .is_some_and(|s| !s.imported.contains(name) || s.bound.contains(name))
        })
    }

    /// Where the call runs.
    pub(super) fn position(&self, call: Node) -> Pos {
        let (scope, branch) = self
            .calls
            .get(&call.id())
            .copied()
            .unwrap_or((self.root, true));
        Pos {
            scope,
            byte: call.start_byte(),
            branch,
            line: crate::lang::syntax::line(call),
        }
    }
}

/// A call that can run a function of the file: it calls a function or a class of the file, or
/// passes it one (or a lambda).
fn runs_file_code(call: Node, defs: &HashSet<String>, source: &str) -> bool {
    let local = |node: Node| {
        node.kind() == "lambda"
            || (node.kind() == "identifier" && defs.contains(text(node, source)))
    };
    if call.child_by_field_name("function").is_some_and(local) {
        return true;
    }
    call.child_by_field_name("arguments").is_some_and(|args| {
        named_children(args).into_iter().any(|a| {
            local(a)
                || (a.kind() == "keyword_argument"
                    && a.child_by_field_name("value").is_some_and(local))
        })
    })
}

/// The head identifier of a chain `a.b.c`.
pub(super) fn base_identifier(node: Node) -> Option<Node> {
    let mut current = node;
    for _ in 0..super::ast::MAX_DEPTH {
        match current.kind() {
            "identifier" => return Some(current),
            "attribute" => current = current.child_by_field_name("object")?,
            _ => return None,
        }
    }
    None
}
