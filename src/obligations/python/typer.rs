//! `typer`: applications, commands, callbacks and sub-applications, resolved at the end of the
//! file.

use std::collections::{BTreeMap, HashSet};

use tree_sitter::Node;

use super::ast::{Args, head, last, literal_string, method_call};
use super::{Ctx, FlagDecl, Value, Var, flag_names, positional_name, shown};
use crate::lang::syntax::{line, named_children, text, walk};
use crate::obligations::Family;

/// A Typer command: its name and its options.
struct Command {
    name: String,
    line: u32,
    flags: Vec<FlagDecl>,
}

#[derive(Default)]
struct App {
    /// The name given to `typer.Typer(name=...)`.
    name: Option<String>,
    /// The application comes from another file: not all of its commands are visible.
    external: bool,
    commands: Vec<Command>,
    /// The options of the callbacks (`@app.callback()`).
    callbacks: Vec<FlagDecl>,
    has_callback: bool,
    /// The line where the application is created, or its first command when it comes from
    /// elsewhere.
    line: u32,
}

/// `parent.add_typer(sub, name=...)`.
struct Link {
    parent: String,
    sub: Option<String>,
    name: Option<String>,
    line: u32,
}

#[derive(Default)]
pub(super) struct State {
    apps: BTreeMap<String, App>,
    links: Vec<Link>,
    /// The applications run when the module loads (`app()`).
    run: HashSet<String>,
}

/// What a function parameter is for Typer.
enum Spec<'t> {
    Option(Option<Node<'t>>),
    Argument(Option<Node<'t>>),
}

impl<'t> Ctx<'t> {
    /// `key = typer.Typer(...)`.
    pub(super) fn typer_app(&mut self, key: &str, call: Node<'t>) {
        let args = Args::read(call, self.source);
        let name = args
            .keyword("name")
            .and_then(|n| literal_string(n, self.source));
        self.recognise(Family::Command, "typer");
        self.recognise(Family::Flag, "typer");
        if !self.click_settings(&args, line(call)).is_empty() {
            self.unresolved(
                Family::Flag,
                line(call),
                "help_option_names of a Typer app name the help options of every command; they are not listed there",
            );
        }
        let app = self.typer.apps.entry(key.to_string()).or_default();
        app.name = name;
        app.line = line(call);
    }

    /// A function decorated by `@app.command(...)` or `@app.callback(...)`.
    pub(super) fn typer_decorated(&mut self, definition: Node<'t>, decorators: &[Node<'t>]) {
        if definition.kind() != "function_definition" {
            return;
        }
        for decorator in decorators {
            let Some(call) = named_children(*decorator)
                .into_iter()
                .find(|n| n.kind() == "call")
            else {
                continue;
            };
            self.typer_register(call, definition);
        }
    }

    /// Registers `function` as a command or callback if `call` is `app.command(...)` or
    /// `app.callback(...)` on a Typer application.
    fn typer_register(&mut self, call: Node<'t>, function: Node<'t>) {
        let Some((receiver, method)) = method_call(call, self.source) else {
            return;
        };
        let Some(app) = self.typer_receiver(receiver) else {
            return;
        };
        let at = line(call);
        let name = match method.as_str() {
            "callback" => None,
            "command" => match self.command_name(call, function) {
                Some(name) => Some(name),
                None => return,
            },
            _ => return,
        };
        let help = self.click_settings(&Args::read(call, self.source), at);
        let mut flags = self.typer_flags(function);
        flags.extend(help);
        let app = self.typer.apps.entry(app).or_insert_with(|| App {
            external: true,
            line: at,
            ..App::default()
        });
        match name {
            None => {
                app.has_callback = true;
                app.callbacks.extend(flags);
            }
            Some(name) => app.commands.push(Command {
                name,
                line: line(call),
                flags,
            }),
        }
    }

    /// The name of a command: the literal argument, otherwise the function's; `None` (and an
    /// unenumerated site) when the argument is not a literal.
    fn command_name(&mut self, call: Node<'t>, function: Node<'t>) -> Option<String> {
        let args = Args::read(call, self.source);
        match args.get(0, "name") {
            Some(node) => {
                let name = literal_string(node, self.source);
                if name.is_none() {
                    self.unresolved(
                        Family::Command,
                        line(call),
                        "command name is not a string literal",
                    );
                }
                name
            }
            None => function_name(function, self.source).map(|n| derived(&n)),
        }
    }

    /// The key of the application that `receiver` names, if it is a Typer application.
    fn typer_receiver(&self, receiver: Node<'t>) -> Option<String> {
        match self.value_of(receiver) {
            Value::Known(Var::Typer(app)) if !app.is_empty() => Some(app),
            Value::Known(Var::Typer(_)) => self.var_key(receiver),
            Value::Unknown | Value::Param
                if self.imports.has("typer") && !self.click_imported() =>
            {
                self.var_key(receiver)
            }
            _ => None,
        }
    }

    pub(super) fn typer_call(&mut self, call: Node<'t>) {
        let Some(function) = call.child_by_field_name("function") else {
            return;
        };
        if let Value::Known(Var::Typer(app)) = self.value_of(function)
            && self.runs_at_load(call)
        {
            let app = if app.is_empty() {
                self.var_key(function).unwrap_or_default()
            } else {
                app
            };
            self.typer.run.insert(app);
        }
        if self.qualify(function).as_deref() == Some("typer.run") {
            self.typer_run(call);
        } else if function.kind() == "call" {
            self.typer_applied(call, function);
        } else if let Some((receiver, method)) = method_call(call, self.source)
            && method == "add_typer"
            && let Some(parent) = self.typer_receiver(receiver)
        {
            self.typer_link(call, parent);
        }
    }

    /// `typer.run(main)`: the program is the function.
    fn typer_run(&mut self, call: Node<'t>) {
        let args = Args::read(call, self.source);
        let function = args
            .get(0, "function")
            .and_then(|n| self.functions.get(self.text(n)).copied());
        self.recognise(Family::Flag, "typer");
        match function {
            Some(function) => {
                for flag in self.typer_flags(function) {
                    self.found(Family::Flag, flag.name, flag.line, None, flag.detail);
                }
            }
            None => self.unresolved(
                Family::Command,
                line(call),
                "typer.run is given a function that is not defined in this file",
            ),
        }
    }

    /// `app.command("name")(function)`: the decorator applied by hand.
    fn typer_applied(&mut self, call: Node<'t>, decorator: Node<'t>) {
        if method_call(decorator, self.source)
            .is_none_or(|(_, m)| !matches!(m.as_str(), "command" | "callback"))
        {
            return;
        }
        let args = Args::read(call, self.source);
        let function = args
            .positional
            .first()
            .and_then(|n| self.functions.get(self.text(*n)).copied());
        match function {
            Some(function) => self.typer_register(decorator, function),
            None if self.typer_receiver_of(decorator) => self.unresolved(
                Family::Command,
                line(call),
                "command is registered with a function that is not defined in this file",
            ),
            None => {}
        }
    }

    fn typer_receiver_of(&self, call: Node<'t>) -> bool {
        method_call(call, self.source).is_some_and(|(r, _)| self.typer_receiver(r).is_some())
    }

    fn typer_link(&mut self, call: Node<'t>, parent: String) {
        let args = Args::read(call, self.source);
        let sub = args.get(0, "typer_instance");
        self.typer.links.push(Link {
            parent,
            sub: sub.and_then(|n| self.var_key(n)),
            name: args
                .keyword("name")
                .and_then(|n| literal_string(n, self.source)),
            line: line(call),
        });
    }

    /// The options of a Typer function, in order; the `envvar`s are noted on the way.
    fn typer_flags(&mut self, function: Node<'t>) -> Vec<FlagDecl> {
        let Some(parameters) = function.child_by_field_name("parameters") else {
            return Vec::new();
        };
        let mut flags = Vec::new();
        for parameter in named_children(parameters) {
            let (name, annotation, default) = match parameter.kind() {
                "typed_parameter" => (
                    named_children(parameter)
                        .into_iter()
                        .find(|c| c.kind() == "identifier"),
                    parameter.child_by_field_name("type"),
                    None,
                ),
                "default_parameter" => (
                    parameter.child_by_field_name("name"),
                    None,
                    parameter.child_by_field_name("value"),
                ),
                "typed_default_parameter" => (
                    parameter.child_by_field_name("name"),
                    parameter.child_by_field_name("type"),
                    parameter.child_by_field_name("value"),
                ),
                "identifier" => (Some(parameter), None, None),
                _ => continue,
            };
            let Some(name) = name.map(|n| self.text(n)) else {
                continue;
            };
            if matches!(name, "self" | "cls") {
                continue;
            }
            match self.parameter_spec(annotation, default) {
                Spec::Option(call) => flags.extend(self.parameter_flag(
                    name,
                    annotation,
                    default,
                    call,
                    line(parameter),
                )),
                Spec::Argument(call) if !self.is_context(annotation) => {
                    if let Some(call) = call {
                        let args = Args::read(call, self.source);
                        self.click_envvars(&args, line(parameter));
                    }
                    let optional = self.argument_is_optional(default, call);
                    let variadic = annotation.is_some_and(|a| self.is_collection(a));
                    flags.push(FlagDecl {
                        name: positional_name(name, optional, variadic),
                        detail: Some("positional".to_string()),
                        line: line(parameter),
                    });
                }
                Spec::Argument(_) => {}
            }
        }
        flags
    }

    /// The parameter has a default value: the parameter's own, or the one `typer.Argument(...)`
    /// gives (`...` means required).
    fn argument_is_optional(&self, default: Option<Node<'t>>, call: Option<Node<'t>>) -> bool {
        let has_default = |c: Node<'t>| {
            let args = Args::read(c, self.source);
            let given = args.get(0, "default");
            given.is_some_and(|n| n.kind() != "ellipsis")
                || args.keyword("default_factory").is_some()
        };
        match (default, call) {
            (Some(d), Some(c)) if d.id() == c.id() => has_default(c),
            (Some(d), _) => d.kind() != "ellipsis",
            (None, Some(c)) => has_default(c),
            (None, None) => false,
        }
    }

    /// The annotation is a list, a set or a tuple: the argument takes several values.
    fn is_collection(&self, annotation: Node<'t>) -> bool {
        let mut found = false;
        walk(annotation, |n| {
            if n.kind() == "identifier"
                && matches!(
                    self.text(n),
                    "List" | "list" | "Sequence" | "Set" | "set" | "Tuple" | "tuple" | "Iterable"
                )
            {
                found = true;
            }
        });
        found
    }

    /// The annotation is the context Typer injects (`typer.Context`), not an argument.
    fn is_context(&self, annotation: Option<Node<'t>>) -> bool {
        let mut found = false;
        if let Some(annotation) = annotation {
            walk(annotation, |n| {
                if matches!(n.kind(), "identifier" | "attribute")
                    && self.qualify(n).is_some_and(|q| {
                        matches!(head(&q), "typer" | "click") && last(&q) == "Context"
                    })
                {
                    found = true;
                }
            });
        }
        found
    }

    /// `typer.Option(...)` or `typer.Argument(...)` in the default value or in `Annotated[...]`.
    /// Without them, a default value makes an option and its absence an argument.
    fn parameter_spec(&self, annotation: Option<Node<'t>>, default: Option<Node<'t>>) -> Spec<'t> {
        let mut candidates: Vec<Node<'t>> = default.into_iter().collect();
        if let Some(annotation) = annotation {
            walk(annotation, |n| {
                if n.kind() == "call" {
                    candidates.push(n);
                }
            });
        }
        for node in candidates {
            let q = node
                .child_by_field_name("function")
                .and_then(|f| self.qualify(f));
            match q.as_deref().map(|q| (head(q), last(q))) {
                Some(("typer", "Option")) => return Spec::Option(Some(node)),
                Some(("typer", "Argument")) => return Spec::Argument(Some(node)),
                _ => {}
            }
        }
        if default.is_some() {
            Spec::Option(None)
        } else {
            Spec::Argument(None)
        }
    }

    fn parameter_flag(
        &mut self,
        name: &str,
        annotation: Option<Node<'t>>,
        default: Option<Node<'t>>,
        call: Option<Node<'t>>,
        at: u32,
    ) -> Option<FlagDecl> {
        let args = call.map(|c| Args::read(c, self.source)).unwrap_or_default();
        self.click_envvars(&args, at);
        let spellings: Vec<String> = args
            .positional
            .iter()
            .filter_map(|n| literal_string(*n, self.source))
            .flat_map(|s| {
                s.split('/')
                    .map(|p| p.trim().to_string())
                    .collect::<Vec<_>>()
            })
            .filter(|s| s.starts_with('-'))
            .collect();
        if let Some((name, detail)) = flag_names(&spellings) {
            return Some(FlagDecl {
                name,
                detail,
                line: at,
            });
        }
        let long = format!("--{}", name.replace('_', "-"));
        let detail = self
            .is_boolean(annotation, default, &args)
            .then(|| format!("--no-{}", name.replace('_', "-")));
        Some(FlagDecl {
            name: long,
            detail,
            line: at,
        })
    }

    /// The parameter is a boolean: annotation `bool`, `True`/`False` as default.
    fn is_boolean(
        &self,
        annotation: Option<Node<'t>>,
        default: Option<Node<'t>>,
        args: &Args<'t>,
    ) -> bool {
        let literal = |n: Node| matches!(n.kind(), "true" | "false");
        default.is_some_and(literal)
            || args.positional.first().is_some_and(|n| literal(*n))
            || annotation.is_some_and(|a| self.mentions_bool(a))
    }

    /// `bool` appears in the type, outside calls (`Annotated[str, typer.Option(help="bool")]`).
    fn mentions_bool(&self, node: Node) -> bool {
        self.mentions_bool_at(node, 0)
    }

    fn mentions_bool_at(&self, node: Node, depth: usize) -> bool {
        match node.kind() {
            "identifier" => self.text(node) == "bool",
            "call" | "string" => false,
            _ if depth >= super::ast::MAX_DEPTH => false,
            _ => named_children(node)
                .into_iter()
                .any(|c| self.mentions_bool_at(c, depth + 1)),
        }
    }

    /// Files the commands and the options. A root application (that nothing in this file
    /// mounts) is the program only if the module runs it; otherwise it is mounted or started
    /// elsewhere, its names are relative and a site says so. An application with a single
    /// command and no callback runs that command as the program: no Command, options without
    /// a scope; when not run here, its options carry the command's name.
    pub(super) fn typer_finish(&mut self) {
        let state = std::mem::take(&mut self.typer);
        for link in &state.links {
            self.typer_link_found(&state, link);
        }
        for (key, app) in &state.apps {
            let path = path_of(&state, key);
            let mounted = state
                .links
                .iter()
                .any(|l| l.sub.as_deref() == Some(key.as_str()));
            let run = state.run.contains(key);
            if !mounted && !run {
                let reason = if app.external {
                    format!(
                        "typer app {} is not created in this file; the place of its commands is not known here",
                        shown(key)
                    )
                } else {
                    format!(
                        "typer app {} is declared here but run or mounted elsewhere",
                        shown(key)
                    )
                };
                self.unresolved(Family::Command, app.line, reason.clone());
                self.unresolved(Family::Flag, app.line, reason);
            }
            let linked = state.links.iter().any(|l| l.parent == *key);
            let single = path.is_empty()
                && !app.external
                && !linked
                && app.commands.len() == 1
                && !app.has_callback;
            let scope = (!path.is_empty()).then(|| path.join(" "));
            for flag in &app.callbacks {
                self.found(
                    Family::Flag,
                    flag.name.clone(),
                    flag.line,
                    scope.clone(),
                    flag.detail.clone(),
                );
            }
            for command in &app.commands {
                let mut full = path.clone();
                full.push(command.name.clone());
                let full = full.join(" ");
                let scope = if single && run {
                    None
                } else if single {
                    Some(full)
                } else {
                    self.found(Family::Command, full.clone(), command.line, None, None);
                    Some(full)
                };
                for flag in &command.flags {
                    self.found(
                        Family::Flag,
                        flag.name.clone(),
                        flag.line,
                        scope.clone(),
                        flag.detail.clone(),
                    );
                }
            }
        }
    }

    /// The name of a sub-application, its command and the note when its content is elsewhere.
    fn typer_link_found(&mut self, state: &State, link: &Link) {
        let sub = link.sub.as_deref().and_then(|k| state.apps.get(k));
        let Some(name) = link
            .name
            .clone()
            .or_else(|| sub.and_then(|a| a.name.clone()))
        else {
            self.unresolved(
                Family::Command,
                link.line,
                "sub-application is added without a name that is a string literal",
            );
            return;
        };
        let mut full = path_of(state, &link.parent);
        full.push(name.clone());
        self.found(Family::Command, full.join(" "), link.line, None, None);
        if sub.is_none_or(|a| a.external) {
            let reason = format!(
                "sub-application \"{name}\" commands are nested; listed commands under it are relative"
            );
            self.unresolved(Family::Command, link.line, reason);
        }
    }
}

/// The names of the commands that lead to the application `key`, from the root down to it.
fn path_of(state: &State, key: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut current = key;
    while let Some(link) = state
        .links
        .iter()
        .find(|l| l.sub.as_deref() == Some(current))
    {
        if names.len() >= 32 {
            break;
        }
        let name = link
            .name
            .clone()
            .or_else(|| state.apps.get(current).and_then(|a| a.name.clone()))
            .unwrap_or_else(|| current.to_string());
        names.push(name);
        current = &link.parent;
    }
    names.reverse();
    names
}

fn function_name(function: Node, source: &str) -> Option<String> {
    function
        .child_by_field_name("name")
        .map(|n| text(n, source).to_string())
}

/// The name Typer derives from a function name: lowercase, `_` becomes `-`.
fn derived(function: &str) -> String {
    function.to_lowercase().replace('_', "-")
}
