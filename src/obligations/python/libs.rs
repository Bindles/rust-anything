//! The libraries for which an `import` alone is not enough to give a site: a web framework
//! without a detector and an environment library count only when they are used.
//!
//! `decouple.config("PORT")` and `env.int("PORT")` (environs) name their variable: these are
//! reads. Any other use of an environment library, or of a framework without a detector, is a
//! site that is not enumerated, once per library, at the first line that uses it.

use std::collections::HashSet;

use tree_sitter::Node;

use super::ast::{Args, head, key, last, literal_string, method_call};
use super::{Ctx, ENV_HELPERS, OTHER_SERVERS};
use crate::lang::syntax::{line, named_children};
use crate::obligations::Family;

const NOT_LITERAL: &str = "environment variable name is not a string literal";

/// The typed readers of `environs`: `env.int("PORT")`.
const ENVIRONS_READERS: &[&str] = &[
    "str",
    "int",
    "bool",
    "float",
    "decimal",
    "list",
    "dict",
    "json",
    "datetime",
    "date",
    "time",
    "timedelta",
    "url",
    "uuid",
    "path",
    "log_level",
    "enum",
];

#[derive(Default)]
pub(super) struct State {
    /// The libraries already reported.
    reported: HashSet<String>,
    /// The variables that hold an `environs.Env()`.
    environs: HashSet<String>,
}

impl<'t> Ctx<'t> {
    /// A reference whose qualified name starts at a library of the list.
    pub(super) fn library_reference(&mut self, node: Node<'t>, qualified: &str) {
        // The bare module name (`decouple` in `decouple.config`): the attribute is what counts.
        if !qualified.contains('.') {
            return;
        }
        let package = head(qualified);
        if OTHER_SERVERS.contains(&package) {
            let reason = format!("requests are handled by {package}, which has no detector");
            self.library_site(package, Family::Route, line(node), reason);
        } else if ENV_HELPERS.contains(&package) && !self.named_reader(node, qualified) {
            let reason = format!(
                "environment variables are read through {package}; they are not enumerated"
            );
            self.library_site(package, Family::Env, line(node), reason);
        }
    }

    fn library_site(&mut self, package: &str, family: Family, at: u32, reason: String) {
        if self.libs.reported.insert(package.to_string()) {
            self.unresolved(family, at, reason);
        }
    }

    /// The reference is a read that names its variable, or the `environs` constructor stored in
    /// a variable: `library_call` and `library_assign` handle them.
    fn named_reader(&self, node: Node<'t>, qualified: &str) -> bool {
        match (head(qualified), last(qualified)) {
            ("decouple", "config" | "Csv" | "Choices" | "undefined") => {
                last(qualified) != "config" || is_called(node)
            }
            ("environs", "Env") => self.environs_target(node).is_some() || is_called(node),
            ("environs", "EnvError" | "ValidationError") => true,
            _ => false,
        }
    }

    /// `x = Env()` or `self.env = Env()`: the key of the variable.
    fn environs_target(&self, node: Node<'t>) -> Option<String> {
        let call = node.parent().filter(|c| c.kind() == "call")?;
        let assignment = call.parent().filter(|a| a.kind() == "assignment")?;
        key(assignment.child_by_field_name("left")?, self.source)
    }

    /// `x = environs.Env()`: the variable holds the reader.
    pub(super) fn library_assign(&mut self, assignment: Node<'t>) {
        let Some(call) = assignment
            .child_by_field_name("right")
            .filter(|c| c.kind() == "call")
        else {
            return;
        };
        let Some(function) = call.child_by_field_name("function") else {
            return;
        };
        if self.qualify(function).as_deref() == Some("environs.Env")
            && let Some(target) = assignment
                .child_by_field_name("left")
                .and_then(|l| key(l, self.source))
        {
            self.libs.environs.insert(target);
        }
    }

    /// `config("NAME")` of decouple and `env.int("NAME")` of environs.
    pub(super) fn library_call(&mut self, call: Node<'t>) {
        let Some(function) = call.child_by_field_name("function") else {
            return;
        };
        if self.qualify(function).as_deref() == Some("decouple.config") {
            let args = Args::read(call, self.source);
            self.library_read(&args, "option", "decouple", line(call), "");
            return;
        }
        let Some((receiver, method)) = method_call(call, self.source) else {
            return;
        };
        if !self.is_environs(receiver) {
            return;
        }
        if ENVIRONS_READERS.contains(&method.as_str()) {
            let args = Args::read(call, self.source);
            match self.environs_prefix(call) {
                Some(prefix) => {
                    self.library_read(&args, "name", "environs", line(call), &prefix);
                }
                None => {
                    self.recognise(Family::Env, "environs");
                    self.unresolved(
                        Family::Env,
                        line(call),
                        "environs reads this variable under a prefix that is not a string literal; it is not enumerated",
                    );
                }
            }
        } else if method == "prefixed" {
            // A literal prefix opened by `with` is added to the names read below it; any other
            // use hides the names it produces.
            let literal = Args::read(call, self.source)
                .get(0, "prefix")
                .and_then(|p| literal_string(p, self.source))
                .is_some();
            if !(literal && with_item(call)) {
                self.unresolved(
                    Family::Env,
                    line(call),
                    "environs reads its variables under a prefix; they are not enumerated",
                );
            }
        }
    }

    /// The receiver is a tracked `environs.Env()`, or the constructor call itself.
    fn is_environs(&self, receiver: Node<'t>) -> bool {
        key(receiver, self.source).is_some_and(|k| self.libs.environs.contains(&k))
            || receiver.kind() == "call"
                && receiver
                    .child_by_field_name("function")
                    .and_then(|f| self.qualify(f))
                    .is_some_and(|q| q == "environs.Env")
    }

    /// The prefix that the enclosing `with env.prefixed("P_"):` blocks add to the name read, from
    /// the outermost to the innermost; `None` when one of them is not a literal.
    fn environs_prefix(&self, call: Node<'t>) -> Option<String> {
        let mut parts = Vec::new();
        let mut node = call;
        while let Some(parent) = node.parent() {
            node = parent;
            if parent.kind() != "with_statement" {
                continue;
            }
            // The body is the `body` child: a call in the `with_item`s themselves is not below
            // it.
            if !parent.child_by_field_name("body").is_some_and(|b| {
                b.start_byte() <= call.start_byte() && call.end_byte() <= b.end_byte()
            }) {
                continue;
            }
            let items: Vec<Node<'t>> = named_children(parent)
                .into_iter()
                .filter(|c| c.kind() == "with_clause")
                .flat_map(named_children)
                .filter(|i| i.kind() == "with_item")
                .collect();
            for item in items.into_iter().rev() {
                let Some(mut value) = item.child_by_field_name("value") else {
                    continue;
                };
                if value.kind() == "as_pattern" {
                    let Some(first) = named_children(value).into_iter().next() else {
                        continue;
                    };
                    value = first;
                }
                let Some((receiver, method)) = method_call(value, self.source) else {
                    continue;
                };
                if method != "prefixed" || !self.is_environs(receiver) {
                    continue;
                }
                let prefix = Args::read(value, self.source)
                    .get(0, "prefix")
                    .and_then(|p| literal_string(p, self.source))?;
                parts.push(prefix);
            }
        }
        parts.reverse();
        Some(parts.concat())
    }

    fn library_read(
        &mut self,
        args: &Args<'t>,
        keyword: &str,
        library: &str,
        at: u32,
        prefix: &str,
    ) {
        self.recognise(Family::Env, library);
        match args
            .get(0, keyword)
            .and_then(|k| literal_string(k, self.source))
        {
            Some(name) => {
                let detail = args
                    .keyword("default")
                    .or_else(|| args.get(1, "default"))
                    .map(|d| format!("default {}", super::clip(self.text(d))));
                self.found(Family::Env, format!("{prefix}{name}"), at, None, detail);
            }
            None => self.unresolved(Family::Env, at, NOT_LITERAL),
        }
    }
}

/// The call is the value of a `with` (`with env.prefixed("P_"):` or `... as p:`).
fn with_item(call: Node) -> bool {
    let parent = call.parent();
    let parent = match parent {
        Some(p) if p.kind() == "as_pattern" => p.parent(),
        other => other,
    };
    parent.is_some_and(|p| p.kind() == "with_item")
}

/// The reference is the `function` of a call.
fn is_called(node: Node) -> bool {
    node.parent().is_some_and(|p| {
        p.kind() == "call"
            && p.child_by_field_name("function")
                .is_some_and(|f| f.id() == node.id())
    })
}
