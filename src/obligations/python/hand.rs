//! Routes written by hand: a handler that compares the request path to literals
//! (`if self.path == "/health"`, `environ["PATH_INFO"].startswith("/api")`).
//!
//! No route can be safely deduced from it (the method, the prefixes, the order of the tests), but
//! the site exists: it is filed in `unresolved`, once per function.

use std::collections::HashSet;

use tree_sitter::Node;

use super::Ctx;
use super::ast::{literal_string, method_call};
use crate::lang::syntax::{line, named_children, text};
use crate::obligations::Family;

const BY_HAND: &str = "the path is matched by hand";

/// The keys of the WSGI environment or the ASGI scope that hold the path.
const PATH_KEYS: &[&str] = &[
    "PATH_INFO",
    "REQUEST_URI",
    "RAW_URI",
    "REQUEST_PATH",
    "path",
    "raw_path",
];

/// The parameters that hold the WSGI environment or the ASGI scope.
const REQUEST_PARAMS: &[&str] = &["environ", "env", "scope"];

/// The string and regular expression methods that compare a path to a pattern.
const MATCHERS: &[&str] = &[
    "startswith",
    "endswith",
    "match",
    "fullmatch",
    "search",
    "removeprefix",
];

/// How many nodes are looked at in an expression: a path comparison is short, and a chain of
/// thousands of levels must not cost quadratic time.
const LOOK: usize = 400;

#[derive(Default)]
pub(super) struct State {
    /// The variables that receive the request path.
    paths: HashSet<String>,
}

impl<'t> Ctx<'t> {
    /// `path = self.path` or `path = urlparse(self.path).path`: the variable holds the path.
    pub(super) fn hand_assign(&mut self, node: Node<'t>) {
        let (Some(left), Some(right)) = (
            node.child_by_field_name("left"),
            node.child_by_field_name("right"),
        ) else {
            return;
        };
        if left.kind() == "identifier" && self.carries_path(right) {
            self.hand.paths.insert(self.text(left).to_string());
        }
    }

    /// A comparison of the path to a literal (`==`, `in`, `!=`), or a `match` on the path.
    pub(super) fn hand_compare(&mut self, node: Node<'t>) {
        let operands = named_children(node);
        let path = operands.iter().any(|n| self.carries_path(*n));
        let literal = operands.iter().any(|n| literal_in(*n, self.source));
        if path && literal {
            self.hand_site(node);
        }
    }

    /// `path.startswith("/api")`, `re.match("/x/(\\d+)", path)`.
    pub(super) fn hand_call(&mut self, call: Node<'t>) {
        let Some(function) = call.child_by_field_name("function") else {
            return;
        };
        let Some(name) = method_name(function, self.source) else {
            return;
        };
        if !MATCHERS.contains(&name) {
            return;
        }
        let receiver = method_call(call, self.source).map(|(r, _)| r);
        let arguments = call.child_by_field_name("arguments");
        let path = receiver.is_some_and(|r| self.carries_path(r))
            || arguments
                .is_some_and(|a| named_children(a).into_iter().any(|n| self.carries_path(n)));
        if path {
            self.hand_site(call);
        }
    }

    /// `match self.path:` with literal patterns.
    pub(super) fn hand_match(&mut self, node: Node<'t>) {
        if node
            .child_by_field_name("subject")
            .is_some_and(|s| self.carries_path(s))
        {
            self.hand_site(node);
        }
    }

    fn hand_site(&mut self, node: Node<'t>) {
        if self.once_per_function(node) {
            self.unresolved(Family::Route, line(node), BY_HAND);
        }
    }

    /// The expression contains the request path, or a variable that holds it.
    fn carries_path(&self, node: Node<'t>) -> bool {
        let mut stack = vec![node];
        let mut seen = 0;
        while let Some(current) = stack.pop() {
            seen += 1;
            if seen > LOOK {
                return false;
            }
            if self.is_path_source(current) {
                return true;
            }
            stack.extend(named_children(current));
        }
        false
    }

    fn is_path_source(&self, node: Node<'t>) -> bool {
        match node.kind() {
            "identifier" => self.hand.paths.contains(self.text(node)),
            // `self.path` of a hand-written HTTP handler.
            "attribute" => {
                self.text(node) == "self.path"
                    && super::enclosing_class(node).is_some_and(|class| self.is_raw_handler(class))
            }
            // `environ["PATH_INFO"]`, `scope["path"]`.
            "subscript" => {
                let receiver = node.child_by_field_name("value");
                let index = node.child_by_field_name("subscript");
                receiver.is_some_and(|r| self.is_request_param(r))
                    && index
                        .and_then(|i| literal_string(i, self.source))
                        .is_some_and(|k| PATH_KEYS.contains(&k.as_str()))
            }
            // `environ.get("PATH_INFO", "")`.
            "call" => method_call(node, self.source).is_some_and(|(receiver, method)| {
                method == "get"
                    && self.is_request_param(receiver)
                    && node
                        .child_by_field_name("arguments")
                        .and_then(|a| named_children(a).first().copied())
                        .and_then(|k| literal_string(k, self.source))
                        .is_some_and(|k| PATH_KEYS.contains(&k.as_str()))
            }),
            _ => false,
        }
    }

    fn is_request_param(&self, node: Node<'t>) -> bool {
        node.kind() == "identifier" && REQUEST_PARAMS.contains(&self.text(node))
    }
}

/// A string literal, or a list or tuple that contains one (`path in ("/a", "/b")`).
fn literal_in(node: Node, source: &str) -> bool {
    match node.kind() {
        "list" | "tuple" | "set" => named_children(node)
            .into_iter()
            .any(|n| literal_in(n, source)),
        _ => literal_string(node, source).is_some_and(|s| s.starts_with('/')),
    }
}

fn method_name<'a>(function: Node, source: &'a str) -> Option<&'a str> {
    match function.kind() {
        "attribute" => Some(text(function.child_by_field_name("attribute")?, source)),
        _ => None,
    }
}
