//! `sys.argv` read by hand: a site that is not enumerated, unless a parser consumes it.
//!
//! `parser.parse_args(sys.argv[1:])` gives the arguments to the parser, which the detector
//! already reads; `sys.argv[0]` is the program name. Everything else (`sys.argv[1]`,
//! `len(sys.argv)`, a loop over `sys.argv`) reads arguments that cannot be enumerated.

use std::collections::HashSet;

use tree_sitter::Node;

use super::argparse::is_parse_method;
use super::ast::{Args, MAX_DEPTH, method_call};
use super::{Ctx, Value, Var};
use crate::lang::syntax::{line, text};
use crate::obligations::Family;

/// What the detector has seen of `sys.argv`.
#[derive(Default)]
pub(super) struct State {
    /// The lines of the reads by hand.
    sites: Vec<u32>,
    /// The variables that receive `sys.argv`, with the line: a site, unless a parser reads them.
    pending: Vec<(String, u32)>,
    /// The names passed to a parser.
    consumed: HashSet<String>,
}

/// What a read of `sys.argv` becomes.
enum Use {
    /// The program name, or the arguments given to a parser.
    Ignored,
    /// A read by hand.
    Site,
    /// The arguments are stored under this name: a site if no parser reads that name.
    Named(String),
}

impl<'t> Ctx<'t> {
    /// A reference to `sys.argv` (or to `argv` after `from sys import argv`).
    pub(super) fn argv_reference(&mut self, node: Node<'t>) {
        let at = line(node);
        match self.argv_use(node) {
            Use::Ignored => {}
            Use::Site => self.argv.sites.push(at),
            Use::Named(name) => self.argv.pending.push((name, at)),
        }
    }

    fn argv_use(&self, node: Node<'t>) -> Use {
        let mut current = node;
        for _ in 0..MAX_DEPTH {
            let Some(parent) = current.parent() else {
                return Use::Site;
            };
            let is = |field: &str| {
                parent
                    .child_by_field_name(field)
                    .is_some_and(|n| n.id() == current.id())
            };
            match parent.kind() {
                "subscript" if is("value") => {
                    if is_program_name(parent, self.source) {
                        return Use::Ignored;
                    }
                    current = parent;
                }
                "parenthesized_expression" | "boolean_operator" | "conditional_expression" => {
                    current = parent;
                }
                "argument_list" | "keyword_argument" => return self.argv_argument(parent, current),
                "assignment" if is("right") => {
                    return named(parent.child_by_field_name("left"), self);
                }
                "default_parameter" | "typed_default_parameter" if is("value") => {
                    return named(parent.child_by_field_name("name"), self);
                }
                _ => return Use::Site,
            }
        }
        Use::Site
    }

    /// The arguments passed to a call: a parser consumes them, a function of the file stores
    /// them under the name of its parameter, any other call reads them its own way.
    fn argv_argument(&self, parent: Node<'t>, current: Node<'t>) -> Use {
        let (list, keyword) = if parent.kind() == "keyword_argument" {
            let Some(list) = parent.parent() else {
                return Use::Site;
            };
            (list, parent.child_by_field_name("name"))
        } else {
            (parent, None)
        };
        let Some(call) = list.parent().filter(|c| c.kind() == "call") else {
            return Use::Site;
        };
        if self.parser_call(call) {
            return Use::Ignored;
        }
        let Some(function) = call.child_by_field_name("function") else {
            return Use::Site;
        };
        let Some(definition) = self.functions.get(text(function, self.source)) else {
            return Use::Site;
        };
        let names = super::ast::parameter_names(*definition, self.source);
        let name = match keyword {
            Some(k) => Some(text(k, self.source).to_string()),
            None => Args::read(call, self.source)
                .positional
                .iter()
                .position(|n| n.id() == current.id())
                .and_then(|i| names.get(i).cloned()),
        };
        name.map_or(Use::Site, Use::Named)
    }

    /// The call gives its arguments to a parser: `x.parse_args(...)`, `cli.main(args=...)` or the
    /// call of a click command or a typer app.
    fn parser_call(&self, call: Node<'t>) -> bool {
        if let Some((_, method)) = method_call(call, self.source)
            && is_parse_method(&method)
        {
            return true;
        }
        call.child_by_field_name("function").is_some_and(|f| {
            matches!(
                self.value_of(f),
                Value::Known(Var::Click(_) | Var::Typer(_))
            ) || method_call(call, self.source).is_some_and(|(r, m)| {
                m == "main" && matches!(self.value_of(r), Value::Known(Var::Click(_)))
            })
        })
    }

    /// A parser call: the names it receives are no longer reads by hand.
    pub(super) fn argv_parse_call(&mut self, call: Node<'t>) {
        if !self.parser_call(call) {
            return;
        }
        let args = Args::read(call, self.source);
        let given = args
            .positional
            .iter()
            .copied()
            .chain(args.keywords.iter().map(|(_, v)| *v));
        let mut names = Vec::new();
        for node in given {
            let mut node = node;
            while matches!(node.kind(), "subscript" | "parenthesized_expression") {
                let Some(inner) = node
                    .child_by_field_name("value")
                    .or_else(|| node.named_child(0))
                else {
                    break;
                };
                node = inner;
            }
            if node.kind() == "identifier" {
                names.push(text(node, self.source).to_string());
            }
        }
        self.argv.consumed.extend(names);
    }

    /// The first line where `sys.argv` is read by hand, once the consumed names are removed.
    pub(super) fn argv_finish(&mut self) {
        let state = std::mem::take(&mut self.argv);
        let pending = state
            .pending
            .iter()
            .filter(|(name, _)| !state.consumed.contains(name))
            .map(|(_, at)| *at);
        let first = state.sites.iter().copied().chain(pending).min();
        if let Some(at) = first {
            self.unresolved(Family::Flag, at, "sys.argv is read directly");
            self.unresolved(Family::Command, at, "sys.argv is read directly");
        }
    }
}

fn named<'t>(target: Option<Node<'t>>, ctx: &Ctx<'t>) -> Use {
    match target {
        Some(t) if t.kind() == "identifier" => Use::Named(ctx.text(t).to_string()),
        _ => Use::Site,
    }
}

/// `sys.argv[0]`: the program name, not an argument.
fn is_program_name(subscript: Node, source: &str) -> bool {
    subscript
        .child_by_field_name("subscript")
        .is_some_and(|i| i.kind() == "integer" && text(i, source) == "0")
}
