//! `argparse`: the parsers followed from variable to variable, their subcommands and options.
//!
//! The flags of a parser created in the file are kept in a table and emitted at the end:
//! `parents=[...]` copies the flags of one parser into another, and a parser that only serves as
//! a parent gives nothing to the root.

use std::collections::{BTreeMap, HashSet};

use tree_sitter::Node;

use super::ast::{Args, last, literal_string, literal_strings, method_call};
use super::scope::{Order, Pos};
use super::{Cmd, Ctx, FlagDecl, Value, Var, flag_names, positional_name};
use crate::lang::syntax::{line, named_children};
use crate::obligations::{Family, OPTION_REMAINDER, POSITIONAL, POSITIONAL_REMAINDER};

const BY_PARAMETER: &str =
    "flag is added to a parser passed as a parameter; its command is not known";
const BY_OTHER: &str =
    "flag is added to a parser that is not created in this file; its command is not known";
const NOT_LITERAL: &str = "option names are not string literals";

/// The methods of a parser or group with no effect on the accepted options:
/// `set_defaults` and `get_default` (values, not names), `print_help`, `print_usage`,
/// `format_help`, `format_usage` (the help), `error` and `exit` (the exit), `register` (an
/// action or a type named for `add_argument`, which is read), `convert_arg_line_to_args`
/// (splits a line of an arguments file) and `parse_*` (read elsewhere).
const INERT_METHODS: &[&str] = &[
    "set_defaults",
    "get_default",
    "print_help",
    "print_usage",
    "format_help",
    "format_usage",
    "error",
    "exit",
    "register",
    "convert_arg_line_to_args",
];

/// The parsers created in the file, by identity of the call that builds them.
#[derive(Default)]
pub(super) struct Table {
    parsers: BTreeMap<usize, Parser>,
}

struct Parser {
    cmd: Cmd,
    /// The flags declared on this parser (and its groups), which its children inherit, with
    /// the place where each is added.
    flags: Vec<(FlagDecl, Pos)>,
    /// What only this parser accepts (`@file`): `parents=` does not copy it.
    own: Vec<FlagDecl>,
    /// The parsers whose flags this one copies, with the place where it is created: `parents=`
    /// copies what the parent holds at that moment.
    parents: Vec<(usize, Pos)>,
    used_as_parent: bool,
    parsed: bool,
    /// The characters that open an option (`prefix_chars`).
    prefixes: String,
    /// The "command not known" site has already been reported.
    uncertain_reported: bool,
}

impl Parser {
    fn new(cmd: Cmd) -> Self {
        Self {
            cmd,
            flags: Vec::new(),
            own: Vec::new(),
            parents: Vec::new(),
            used_as_parent: false,
            parsed: false,
            prefixes: "-".to_string(),
            uncertain_reported: false,
        }
    }
}

impl<'t> Ctx<'t> {
    pub(super) fn argparse_call(&mut self, call: Node<'t>) {
        if let Value::Known(Var::Parser(cmd, id)) = self.call_value(call)
            && id == call.id()
        {
            self.recognise(Family::Command, "argparse");
            self.recognise(Family::Flag, "argparse");
            self.parser_created(call, cmd, id);
        }
        let Some((receiver, method)) = method_call(call, self.source) else {
            return;
        };
        match method.as_str() {
            "add_argument" => self.add_argument(call, receiver),
            "add_parser" => self.add_parser(call, receiver),
            m if is_parse_method(m) => self.parse_call(call, receiver, m),
            m => self.other_parser_method(call, receiver, m),
        }
    }

    /// A method the detector does not read, called on a parser, a group or subparsers created
    /// in the file: it may add options (or subcommands) that are not seen. The methods of
    /// `INERT_METHODS` change nothing about the accepted names.
    fn other_parser_method(&mut self, call: Node<'t>, receiver: Node<'t>, method: &str) {
        let subparsers = match self.value_of(receiver) {
            Value::Known(Var::Parser(..)) => false,
            Value::Known(Var::Subparsers(_)) => true,
            _ => return,
        };
        if INERT_METHODS.contains(&method)
            || (!subparsers
                && matches!(
                    method,
                    "add_subparsers" | "add_argument_group" | "add_mutually_exclusive_group"
                ))
        {
            return;
        }
        let at = line(call);
        let reason = format!(
            "argparse method {method}() is not followed; it may add options that are not enumerated"
        );
        self.unresolved(Family::Flag, at, reason.clone());
        if subparsers || method.starts_with("_add") {
            self.unresolved(Family::Command, at, reason);
        }
    }

    fn parser_entry(&mut self, id: usize, cmd: &Cmd) -> &mut Parser {
        self.parsers
            .parsers
            .entry(id)
            .or_insert_with(|| Parser::new(cmd.clone()))
    }

    /// `ArgumentParser(...)` or `sub.add_parser(...)`: its parents, its prefixes, `@file`.
    fn parser_created(&mut self, call: Node<'t>, cmd: Cmd, id: usize) {
        let args = Args::read(call, self.source);
        let at = line(call);
        self.parser_entry(id, &cmd);
        if args.splat {
            let reason =
                "parser options are unpacked from a value; its parents and prefixes are not known";
            self.unresolved(Family::Flag, at, reason);
        }
        if let Some(node) = args.keyword("parents") {
            let mut parents = Vec::new();
            let mut complete = matches!(node.kind(), "list" | "tuple");
            if complete {
                for element in named_children(node) {
                    match element.kind() {
                        "comment" => {}
                        _ => match self.value_of(element) {
                            Value::Known(Var::Parser(_, parent)) => parents.push(parent),
                            _ => complete = false,
                        },
                    }
                }
            }
            if !complete {
                self.unresolved(
                    Family::Flag,
                    at,
                    "parent parsers are not all created in this file; the flags they give are not enumerated",
                );
            }
            for parent in &parents {
                if let Some(p) = self.parsers.parsers.get_mut(parent) {
                    p.used_as_parent = true;
                } else {
                    let mut p = Parser::new(Cmd::root());
                    p.used_as_parent = true;
                    self.parsers.parsers.insert(*parent, p);
                }
            }
            let created = self.scopes.position(call);
            self.parser_entry(id, &cmd)
                .parents
                .extend(parents.into_iter().map(|p| (p, created)));
        }
        if let Some(node) = args.keyword("prefix_chars") {
            match literal_string(node, self.source) {
                Some(prefixes) if !prefixes.is_empty() => {
                    // The prefixes are read to enumerate, but the evidence can only read `-`:
                    // any other set is a site, so no flag is bound on its own.
                    if prefixes != "-" {
                        self.unresolved(
                            Family::Flag,
                            at,
                            "options may be written with other prefix characters than `-`; \
                             what an argument means on the command line is not known",
                        );
                    }
                    self.parser_entry(id, &cmd).prefixes = prefixes;
                }
                _ => self.unresolved(
                    Family::Flag,
                    at,
                    "prefix_chars is not a string literal; options are not told from positionals",
                ),
            }
        }
        if let Some(node) = args.keyword("fromfile_prefix_chars") {
            match literal_string(node, self.source) {
                Some(chars) => {
                    let mut chars = chars.chars();
                    if let Some(first) = chars.next() {
                        let others: String = chars.collect();
                        let detail = if others.is_empty() {
                            "arguments read from a file".to_string()
                        } else {
                            format!("arguments read from a file; also {others}")
                        };
                        self.parser_entry(id, &cmd).own.push(FlagDecl {
                            name: format!("{first}<file>"),
                            detail: Some(detail),
                            line: at,
                        });
                    }
                }
                None if self.text(node) == "None" => {}
                None => self.unresolved(
                    Family::Flag,
                    at,
                    "fromfile_prefix_chars is not a string literal",
                ),
            }
        }
    }

    /// The value of the calls `p.add_subparsers()`, `sub.add_parser(...)` and of option groups,
    /// which return an object of the same parser.
    pub(super) fn method_value(&self, call: Node<'t>) -> Option<Value> {
        let (receiver, method) = method_call(call, self.source)?;
        match method.as_str() {
            "add_subparsers" => Some(Value::Known(Var::Subparsers(self.owner(receiver)))),
            "add_parser" => {
                let parent = self.owner(receiver);
                let args = Args::read(call, self.source);
                let name = args
                    .get(0, "name")
                    .and_then(|n| literal_string(n, self.source));
                let cmd = name.map_or_else(|| parent.unnamed(), |n| parent.named(&n));
                Some(Value::Known(Var::Parser(cmd, call.id())))
            }
            "add_argument_group" | "add_mutually_exclusive_group" => Some(self.value_of(receiver)),
            _ => None,
        }
    }

    /// The command that the parser or subparsers `receiver` serve; an object that comes from
    /// elsewhere has no known place here.
    fn owner(&self, receiver: Node<'t>) -> Cmd {
        match self.value_of(receiver) {
            Value::Known(Var::Parser(cmd, _) | Var::Subparsers(cmd)) => cmd,
            _ => Cmd::elsewhere(),
        }
    }

    /// The receiver is an argparse object: created here, received as a parameter or from an
    /// import, or unknown in a file that imports argparse.
    fn argparse_relevant(&self, receiver: Node<'t>, value: &Value) -> bool {
        if self.not_a_parser(receiver, value) {
            return false;
        }
        matches!(
            value,
            Value::Known(Var::Parser(..) | Var::Subparsers(_)) | Value::Param
        ) || self.imports.has("argparse")
            || self.is_received(receiver)
    }

    /// The receiver is bound, in its scope, to a value proven not to be any parser.
    fn not_a_parser(&self, receiver: Node<'t>, value: &Value) -> bool {
        matches!(value, Value::Unknown)
            && self
                .tracked_key(receiver)
                .is_some_and(|k| self.non_parsers.contains(&k))
    }

    fn add_argument(&mut self, call: Node<'t>, receiver: Node<'t>) {
        let value = self.value_of(receiver);
        if self.not_a_parser(receiver, &value) {
            return;
        }
        let relevant = self.argparse_relevant(receiver, &value);
        let parser = match &value {
            Value::Known(Var::Parser(cmd, id)) => Some((cmd.clone(), *id)),
            _ => None,
        };
        let prefixes = parser
            .as_ref()
            .and_then(|(_, id)| self.parsers.parsers.get(id))
            .map_or_else(|| "-".to_string(), |p| p.prefixes.clone());
        let args = Args::read(call, self.source);
        let at = line(call);
        let first = args
            .positional
            .first()
            .and_then(|n| literal_string(*n, self.source));
        let Some(first) = first else {
            if relevant {
                self.unresolved(Family::Flag, at, NOT_LITERAL);
            }
            return;
        };
        let is_option = first.chars().next().is_some_and(|c| prefixes.contains(c));
        // An option written `--x` is declared that way even on an unknown object; a positional,
        // only on an argparse object.
        if !relevant && !is_option {
            return;
        }
        if args.splat {
            self.unresolved(
                Family::Flag,
                at,
                "option arguments are unpacked from a value; their names or actions are not known",
            );
        }
        let (name, detail) = if is_option {
            let literals: Vec<Option<String>> = args
                .positional
                .iter()
                .map(|n| literal_string(*n, self.source))
                .collect();
            if literals.iter().any(Option::is_none) {
                self.unresolved(Family::Flag, at, NOT_LITERAL);
            }
            let spellings: Vec<String> = literals.into_iter().flatten().collect();
            let Some((name, mut detail)) = flag_names(&spellings) else {
                return;
            };
            if self.boolean_optional(&args) {
                let negated = format!("--no-{}", name.trim_start_matches('-'));
                detail = Some(detail.map_or(negated.clone(), |d| format!("{d}, {negated}")));
            }
            // An option that takes the rest of the line (`nargs=argparse.REMAINDER`, `"..."`,
            // `PARSER`, or an unreadable `nargs`) swallows the options that follow it: the detail
            // says so, and `read_case` does not read a case where an option comes after it.
            if self.positional_arity(&args).2 {
                detail = Some(detail.map_or(OPTION_REMAINDER.to_string(), |d| {
                    format!("{d}; {OPTION_REMAINDER}")
                }));
            }
            (name, detail)
        } else if !first.is_empty() {
            // A positional parameter: it is named as in the code, without a dash.
            let (optional, variadic, remainder) = self.positional_arity(&args);
            let kind = if remainder {
                POSITIONAL_REMAINDER
            } else {
                POSITIONAL
            };
            (
                positional_name(&first, optional, variadic),
                Some(kind.to_string()),
            )
        } else {
            return;
        };
        self.recognise(Family::Flag, "argparse");
        let decl = FlagDecl {
            name,
            detail,
            line: at,
        };
        if let Some((cmd, id)) = parser {
            let added = self.scopes.position(call);
            let entry = self.parser_entry(id, &cmd);
            entry.flags.push((decl, added));
            let report = !cmd.certain && !entry.uncertain_reported;
            entry.uncertain_reported = true;
            if report {
                self.unresolved(
                    Family::Flag,
                    at,
                    "flag is added to a parser whose command is not known in this file",
                );
            }
            return;
        }
        self.found(Family::Flag, decl.name, at, None, decl.detail);
        if self.once_per_function(call) {
            let reason = if matches!(value, Value::Param) {
                BY_PARAMETER
            } else {
                BY_OTHER
            };
            self.unresolved(Family::Flag, at, reason);
        }
    }

    /// `parse_args()` and its variants: the parser is a program. `parse_known_args` also leaves
    /// the program the arguments it does not declare: they cannot be enumerated.
    fn parse_call(&mut self, call: Node<'t>, receiver: Node<'t>, method: &str) {
        let value = self.value_of(receiver);
        if let Value::Known(Var::Parser(cmd, id)) = &value {
            self.parser_entry(*id, cmd).parsed = true;
        }
        if method.starts_with("parse_known") && self.argparse_relevant(receiver, &value) {
            let reason = format!("{method} leaves arguments it does not declare to the program");
            self.unresolved(Family::Flag, line(call), reason);
        }
    }

    /// `nargs` of a positional or an option (only the third field serves for options):
    /// (optional, takes multiple values, may swallow the options that follow). Optional: `?`,
    /// `*`; multiple: `*`, `+`, N > 1. `REMAINDER` (`"..."`) and `PARSER` (`"A..."`) swallow the
    /// rest of the line, options included; a `nargs` that the detector cannot read (a variable,
    /// an unknown constant) may be one of them: when in doubt it swallows.
    fn positional_arity(&self, args: &Args<'t>) -> (bool, bool, bool) {
        let Some(nargs) = args.keyword("nargs") else {
            return (false, false, false);
        };
        if let Some(q) = self.qualify(nargs) {
            return match last(&q) {
                "REMAINDER" => (true, true, true),
                "PARSER" => (false, true, true),
                "OPTIONAL" => (true, false, false),
                "ZERO_OR_MORE" => (true, true, false),
                "ONE_OR_MORE" => (false, true, false),
                _ => (false, false, true),
            };
        }
        match literal_string(nargs, self.source).as_deref() {
            Some("?") => (true, false, false),
            Some("*") => (true, true, false),
            Some("+") => (false, true, false),
            Some("...") => (true, true, true),
            Some("A...") => (false, true, true),
            Some(_) => (false, false, false),
            None => match self.text(nargs).trim() {
                "None" => (false, false, false),
                text => match text.parse::<i64>() {
                    Ok(n) => (false, n > 1, false),
                    Err(_) => (false, false, true),
                },
            },
        }
    }

    /// `action=argparse.BooleanOptionalAction` adds the `--no-...` spelling.
    fn boolean_optional(&self, args: &Args<'t>) -> bool {
        args.keyword("action")
            .and_then(|a| self.qualify(a))
            .is_some_and(|q| q == "argparse.BooleanOptionalAction")
    }

    fn add_parser(&mut self, call: Node<'t>, receiver: Node<'t>) {
        let value = self.value_of(receiver);
        if !self.argparse_relevant(receiver, &value) {
            return;
        }
        let parent = self.owner(receiver);
        let args = Args::read(call, self.source);
        let at = line(call);
        self.recognise(Family::Command, "argparse");
        let Some(name) = args
            .get(0, "name")
            .and_then(|n| literal_string(n, self.source))
        else {
            self.unresolved(Family::Command, at, "command name is not a string literal");
            return;
        };
        let detail = self.aliases(&args, at);
        self.found(Family::Command, parent.child(&name), at, None, detail);
        if !parent.certain {
            self.unresolved(
                Family::Command,
                at,
                "command is added to subparsers that are not created in this file; its parent command is not known",
            );
        }
    }

    /// `aliases=["a", "b"]`, as the detail; an alias that is not a literal is reported.
    fn aliases(&mut self, args: &Args<'t>, at: u32) -> Option<String> {
        let node = args.keyword("aliases")?;
        match literal_strings(node, self.source) {
            Some(aliases) if !aliases.is_empty() => {
                Some(format!("aliases: {}", aliases.join(", ")))
            }
            Some(_) => None,
            None => {
                self.unresolved(
                    Family::Command,
                    at,
                    "command aliases are not string literals",
                );
                None
            }
        }
    }

    /// Emits the flags of each parser under its scope, with those of its parents. A root parser
    /// that serves as a parent without being read (`parse_args`) in the file is not the
    /// program: its flags go only to those that inherit it.
    pub(super) fn argparse_finish(&mut self) {
        let table = std::mem::take(&mut self.parsers);
        let mut emitted = HashSet::new();
        for parser in table.parsers.values() {
            let scope = parser.cmd.scope();
            let parent_only = parser.cmd.path.is_none() && parser.used_as_parent && !parser.parsed;
            let mut decls: Vec<&FlagDecl> = Vec::new();
            if !parent_only {
                decls.extend(parser.flags.iter().map(|(d, _)| d));
                decls.extend(&parser.own);
            }
            // A parent gives the flags it holds when the child is created. When the order is
            // not proven (other scope, loop, branch), it gives all of them, with a site.
            let mut stack = parser.parents.clone();
            let mut visited = HashSet::new();
            let mut unproven: Option<u32> = None;
            while let Some((id, created)) = stack.pop() {
                if visited.len() >= 64 || !visited.insert(id) {
                    continue;
                }
                if let Some(inherited) = table.parsers.get(&id) {
                    for (decl, added) in &inherited.flags {
                        match self.scopes.order(added, &created) {
                            Order::Before => decls.push(decl),
                            Order::After => {}
                            Order::Unknown => {
                                decls.push(decl);
                                unproven.get_or_insert(created.line);
                            }
                        }
                    }
                    stack.extend(&inherited.parents);
                }
            }
            if let Some(at) = unproven {
                self.unresolved(
                    Family::Flag,
                    at,
                    "parent parser flags may be added after this parser is created; which ones it inherits is not proven",
                );
            }
            for decl in decls {
                if emitted.insert((scope.clone(), decl.name.clone())) {
                    self.found(
                        Family::Flag,
                        decl.name.clone(),
                        decl.line,
                        scope.clone(),
                        decl.detail.clone(),
                    );
                }
            }
        }
    }
}

/// The `argparse` methods that read a list of arguments.
pub(super) fn is_parse_method(method: &str) -> bool {
    matches!(
        method,
        "parse_args" | "parse_known_args" | "parse_intermixed_args" | "parse_known_intermixed_args"
    )
}
