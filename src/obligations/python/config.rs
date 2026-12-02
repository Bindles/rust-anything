//! Framework configurations that read the environment: `app.config.from_envvar(...)` and
//! `from_prefixed_env(...)` of Flask, `starlette.config.Config`.
//!
//! `config = Config(".env", env_prefix="APP_")` then `config("DEBUG", cast=bool)` reads
//! `APP_DEBUG` from the environment (and from the file, under the same name). The tracked object
//! is spotted before the walk, without depending on the order of statements; an object that goes
//! elsewhere (argument, return value) leaves a site.

use std::collections::{BTreeMap, BTreeSet};

use tree_sitter::Node;

use super::ast::{Args, head, last, literal_string, method_call};
use super::{Ctx, clip};
use crate::lang::syntax::{self, line};
use crate::obligations::Family;

const NOT_LITERAL: &str = "environment variable name is not a string literal";

/// The prefix of a Starlette `Config`: a literal, or the text of a computed expression.
#[derive(Clone, Debug)]
enum Prefix {
    Literal(String),
    Computed(String),
}

#[derive(Default)]
pub(super) struct State {
    /// The variables that hold a `starlette.config.Config`, by scope key.
    starlette: BTreeMap<String, Prefix>,
    /// The variables whose leak is already reported.
    escaped: BTreeSet<String>,
}

impl<'t> Ctx<'t> {
    /// Starlette's `Config(...)`: the prefix that the object adds to the names.
    fn starlette_config(&self, call: Node<'t>) -> Option<Prefix> {
        if call.kind() != "call" {
            return None;
        }
        let qualified = self.qualify(call.child_by_field_name("function")?)?;
        if head(&qualified) != "starlette" || last(&qualified) != "Config" {
            return None;
        }
        // `Config(env_file=None, environ=os.environ, env_prefix="", encoding="utf-8")`.
        let args = Args::read(call, self.source);
        if let Some(environ) = args.get(1, "environ") {
            // A dictionary given in place of the environment: the environment is no longer what
            // is read.
            return Some(Prefix::Computed(format!(
                "environ={}",
                clip(self.text(environ))
            )));
        }
        if args.splat && args.get(2, "env_prefix").is_none() {
            return Some(Prefix::Computed(String::from("*args or **kwargs")));
        }
        Some(match args.get(2, "env_prefix") {
            None => Prefix::Literal(String::new()),
            Some(node) => match literal_string(node, self.source) {
                Some(p) => Prefix::Literal(p),
                None => Prefix::Computed(format!("env_prefix={}", clip(self.text(node)))),
            },
        })
    }

    /// Spots, before the walk, the variables that receive a Starlette `Config`.
    pub(super) fn read_configs(&mut self) {
        if !self.imports.has("starlette") {
            return;
        }
        let mut found = Vec::new();
        syntax::walk(self.root, |node| {
            if node.kind() == "assignment" {
                found.push(node);
            }
        });
        for assignment in found {
            let (Some(left), Some(right)) = (
                assignment.child_by_field_name("left"),
                assignment.child_by_field_name("right"),
            ) else {
                continue;
            };
            if let Some(prefix) = self.starlette_config(right)
                && let Some(k) = self.var_key(left)
            {
                self.config.starlette.insert(k, prefix);
            }
        }
    }

    /// The configuration reads of a call.
    pub(super) fn config_call(&mut self, call: Node<'t>) {
        self.flask_config_call(call);
        self.starlette_config_call(call);
    }

    /// `app.config.from_envvar("NAME")` and `app.config.from_prefixed_env(prefix="FLASK")`.
    fn flask_config_call(&mut self, call: Node<'t>) {
        let Some((receiver, method)) = method_call(call, self.source) else {
            return;
        };
        if !matches!(method.as_str(), "from_envvar" | "from_prefixed_env") {
            return;
        }
        // The receiver is a `.config`, or the file imports Flask or Quart (`cfg.from_envvar`).
        let config = receiver.kind() == "attribute"
            && receiver
                .child_by_field_name("attribute")
                .is_some_and(|a| self.text(a) == "config");
        if !(config || self.imports.has("flask") || self.imports.has("quart")) {
            return;
        }
        self.recognise(Family::Env, "flask");
        let args = Args::read(call, self.source);
        let at = line(call);
        if method == "from_envvar" {
            // `from_envvar(variable_name, silent=False)`: the variable names a configuration
            // file.
            match args
                .get(0, "variable_name")
                .and_then(|n| literal_string(n, self.source))
            {
                Some(name) => self.found(
                    Family::Env,
                    name,
                    at,
                    None,
                    Some(String::from("path of a Flask config file (from_envvar)")),
                ),
                None => self.unresolved(Family::Env, at, NOT_LITERAL),
            }
            return;
        }
        // `from_prefixed_env(prefix="FLASK")` reads every variable that starts with `<prefix>_`.
        let reason = match args.get(0, "prefix") {
            None => String::from("FLASK_"),
            Some(node) => match literal_string(node, self.source) {
                Some(p) => format!("{p}_"),
                None => format!("a prefix that is not a literal ({})", clip(self.text(node))),
            },
        };
        let reason = if reason.ends_with('_') {
            format!(
                "Flask reads every environment variable that starts with {reason} (from_prefixed_env); they are not enumerated"
            )
        } else {
            format!(
                "Flask reads every environment variable under {reason} (from_prefixed_env); they are not enumerated"
            )
        };
        self.unresolved(Family::Env, at, reason);
    }

    /// `config("NAME", cast=..., default=...)` and `config.get("NAME")` of a tracked `Config`.
    fn starlette_config_call(&mut self, call: Node<'t>) {
        let Some(function) = call.child_by_field_name("function") else {
            return;
        };
        let prefix = match method_call(call, self.source) {
            Some((receiver, method)) if method == "get" => self.config_of(receiver),
            Some(_) => None,
            None => self.config_of(function),
        };
        let Some(prefix) = prefix else {
            return;
        };
        self.recognise(Family::Env, "starlette");
        let at = line(call);
        let prefix = match prefix {
            Prefix::Literal(p) => p,
            Prefix::Computed(text) => {
                let reason = format!(
                    "starlette Config reads its variables under a prefix that is not known ({text}); they are not enumerated"
                );
                self.unresolved(Family::Env, at, reason);
                return;
            }
        };
        // `__call__(key, cast=None, default=undefined)`, `get(key, cast=None, default=undefined)`.
        let args = Args::read(call, self.source);
        match args
            .get(0, "key")
            .and_then(|n| literal_string(n, self.source))
        {
            Some(name) => {
                let detail = args
                    .get(2, "default")
                    .map(|d| format!("default {}", clip(self.text(d))));
                self.found(Family::Env, format!("{prefix}{name}"), at, None, detail);
            }
            None => self.unresolved(Family::Env, at, NOT_LITERAL),
        }
    }

    /// The prefix of the `Config` that an expression stands for: a tracked variable or a direct
    /// call.
    fn config_of(&self, node: Node<'t>) -> Option<Prefix> {
        if node.kind() == "call" {
            return self.starlette_config(node);
        }
        if self.config.starlette.is_empty() {
            return None;
        }
        let k = self.var_key(node)?;
        self.config.starlette.get(&k).cloned()
    }

    /// A tracked `Config` used other than by calling it or through `.get`: what is read from it
    /// elsewhere cannot be seen. One site per variable.
    pub(super) fn config_finish(&mut self) {
        if self.config.starlette.is_empty() {
            return;
        }
        let mut identifiers = Vec::new();
        syntax::walk(self.root, |node| {
            if node.kind() == "identifier" {
                identifiers.push(node);
            }
        });
        for node in identifiers {
            let Some(k) = self.var_key(node) else {
                continue;
            };
            if !self.config.starlette.contains_key(&k) || self.config_read_here(node) {
                continue;
            }
            if self.config.escaped.insert(k.clone()) {
                let reason = format!(
                    "starlette Config {} is passed on; the variables read through it are not enumerated",
                    super::shown(&k)
                );
                self.unresolved(Family::Env, line(node), reason);
            }
        }
    }

    /// The identifier is called, read through `.get`, or assigned.
    fn config_read_here(&self, node: Node<'t>) -> bool {
        let Some(parent) = node.parent() else {
            return true;
        };
        let is = |field: &str| {
            parent
                .child_by_field_name(field)
                .is_some_and(|n| n.id() == node.id())
        };
        match parent.kind() {
            "call" => is("function"),
            "attribute" if is("object") => {
                parent
                    .child_by_field_name("attribute")
                    .is_some_and(|a| self.text(a) == "get")
                    && parent.parent().is_some_and(|c| {
                        c.kind() == "call"
                            && c.child_by_field_name("function")
                                .is_some_and(|f| f.id() == parent.id())
                    })
            }
            // The name of an attribute (`x.config`), of a keyword or of a definition.
            "attribute" => true,
            "keyword_argument" | "function_definition" | "class_definition" => is("name"),
            "assignment" => is("left"),
            "import_from_statement" | "dotted_name" | "aliased_import" => true,
            _ => false,
        }
    }
}
