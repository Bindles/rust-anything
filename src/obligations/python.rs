//! Surface detector for Python: commands, flags, routes and environment variables.
//!
//! The file is read with tree-sitter, never with regular expressions, so neither a string nor a
//! comment can pass for code. Names go through the file's `import`s (`import os as o` then
//! `o.getenv("X")`), and variables that hold an argument parser or a web application are followed
//! within the file. Every site that is seen but cannot be enumerated is put in `unresolved`: the
//! registry fails on the safe side.

mod argparse;
mod argv;
mod ast;
mod click;
mod config;
mod env;
mod expand;
mod hand;
mod leak;
mod libs;
pub(super) mod manifest;
mod mounts;
mod packages;
mod routes;
mod scope;
mod typer;

#[cfg(test)]
mod tests;

use std::cell::Cell;
use std::collections::{BTreeMap, HashMap, HashSet};

use tree_sitter::Node;

use self::ast::{
    Args, Imports, enclosing_functions, head, is_reference, key, last, parameter_names,
};
use super::Family;
use super::surface::{Found, Surface, UnresolvedInFile};
use crate::lang::syntax::{self, named_children, text};

/// Argument parsers without a detector: their import alone is an unenumerated site.
const OTHER_PARSERS: &[&str] = &[
    "docopt",
    "fire",
    "optparse",
    "getopt",
    "cleo",
    "cement",
    "plac",
    "cyclopts",
    "tap",
    "configargparse",
    "jsonargparse",
    "clize",
    "arguably",
    "cappa",
    "simple_parsing",
    "hydra",
];

/// Libraries that read the environment without a way to enumerate its variables.
const ENV_HELPERS: &[&str] = &[
    "environs", "decouple", "dotenv", "envparse", "environ", "dynaconf",
];

/// Standard library modules none of whose objects is an argument parser: a variable that receives
/// one is not a parser.
const NON_PARSER_MODULES: &[&str] = &[
    "csv",
    "json",
    "io",
    "re",
    "os",
    "sys",
    "pathlib",
    "collections",
    "configparser",
    "xml",
    "html",
    "sqlite3",
    "logging",
    "subprocess",
    "socket",
    "http",
    "urllib",
    "email",
    "datetime",
    "time",
    "random",
    "itertools",
    "functools",
    "string",
    "struct",
    "zipfile",
    "tarfile",
    "shutil",
    "tempfile",
    "threading",
    "queue",
];

/// Standard library modules whose `from m import *` binds nothing that declares a command, a flag
/// or a route, or reads the environment for the application.
const STAR_INERT_STDLIB: &[&str] = &[
    "math",
    "cmath",
    "typing",
    "tkinter",
    "turtle",
    "ctypes",
    "decimal",
    "fractions",
    "itertools",
    "functools",
    "collections",
    "enum",
    "dataclasses",
    "string",
    "re",
    "random",
    "statistics",
    "struct",
    "operator",
    "types",
    "abc",
    "copy",
    "pprint",
    "textwrap",
    "json",
    "csv",
    "array",
    "bisect",
    "heapq",
    "numbers",
    "contextlib",
];

/// Built-in functions that build an ordinary value.
const PLAIN_BUILDERS: &[&str] = &[
    "dict",
    "list",
    "set",
    "tuple",
    "str",
    "int",
    "float",
    "bool",
    "bytes",
    "open",
    "frozenset",
];

/// Web frameworks without a detector.
const OTHER_SERVERS: &[&str] = &[
    "tornado",
    "bottle",
    "falcon",
    "pyramid",
    "cherrypy",
    "litestar",
    "hug",
    "responder",
    "connexion",
    "sanic",
    "pecan",
];

/// Modules that define routes a detector can read.
const ROUTE_MODULES: &[&str] = &[
    "flask",
    "fastapi",
    "starlette",
    "aiohttp",
    "django",
    "quart",
];

/// The surface declared by a Python file (`path` relative to the repository, `/` separators).
pub(super) fn surface(path: &str, source: &str) -> Surface {
    let language = tree_sitter_python::LANGUAGE.into();
    let Some(tree) = syntax::parse(&language, source) else {
        return Surface::default();
    };
    let root = tree.root_node();
    let mut ctx = Ctx::new(root, source);
    ctx.package = path == "__init__.py" || path.ends_with("/__init__.py");
    ctx.read_imports();
    ctx.read_django_mounts();
    ctx.read_mounts();
    ctx.read_configs();
    syntax::walk(root, |node| ctx.visit(node));
    ctx.finish();
    ctx.unknown_packages();
    ctx.out
}

/// The command that owns an argument parser, as written in this file.
#[derive(Clone, Debug, PartialEq)]
struct Cmd {
    /// The command path, subcommands separated by a space; `None` for the root.
    path: Option<String>,
    /// `false` when the attachment is not determined in this file: a parser received from
    /// elsewhere or a command name that is not a literal. The path is then relative, and a site
    /// says so.
    certain: bool,
}

impl Cmd {
    fn root() -> Self {
        Self {
            path: None,
            certain: true,
        }
    }

    /// A parser that comes from elsewhere (parameter, import): its place is not known here.
    fn elsewhere() -> Self {
        Self {
            path: None,
            certain: false,
        }
    }

    fn scope(&self) -> Option<String> {
        self.path.clone()
    }

    fn child(&self, name: &str) -> String {
        match &self.path {
            Some(parent) => format!("{parent} {name}"),
            None => name.to_string(),
        }
    }

    fn named(&self, name: &str) -> Self {
        Self {
            path: Some(self.child(name)),
            certain: self.certain,
        }
    }

    /// A subcommand whose name is not a literal.
    fn unnamed(&self) -> Self {
        Self {
            path: self.path.clone(),
            certain: false,
        }
    }
}

/// What a variable of the file holds.
#[derive(Clone, Debug)]
enum Var {
    /// An argparse parser, with the identity of the call that built it (`parsers` table).
    Parser(Cmd, usize),
    Subparsers(Cmd),
    /// A click command or group: the index in the `click` table.
    Click(usize),
    /// A Typer application, with the key under which it is declared (empty as long as the
    /// constructor call is not stored in a variable).
    Typer(String),
    /// A web application or router, with its library.
    Web(&'static str),
}

/// What is known about an expression that should hold a followed object.
enum Value {
    Known(Var),
    /// A parameter of the enclosing function: what the caller passes is not known.
    Param,
    Unknown,
}

/// A flag that was found, before knowing which command it belongs to.
#[derive(Clone, Debug)]
struct FlagDecl {
    name: String,
    detail: Option<String>,
    line: u32,
}

struct Ctx<'t> {
    root: Node<'t>,
    source: &'t str,
    imports: Imports,
    out: Surface,
    /// The followed variables, by scope key (`var_key`): `parser` at module level,
    /// `parser@<scope>` inside a function.
    vars: HashMap<String, Var>,
    /// The names (without scope) of all keys of `vars`, `env_aliases` and `non_parsers`: a name
    /// that is absent needs no resolving.
    var_names: HashSet<String>,
    /// The variables that stand for the whole environment (`env = os.environ`), by scope key.
    env_aliases: HashSet<String>,
    /// The variables whose value is proven to be no parser (literal, `csv.reader()`, a class of
    /// the file without a base), by scope key.
    non_parsers: HashSet<String>,
    scopes: scope::Scopes,
    /// The names in `__all__`, if the module defines one.
    all: Option<Vec<String>>,
    /// The file is the `__init__.py` of a package: its imports are what it re-exports.
    package: bool,
    /// The modules imported by a literal name (`importlib.import_module("x")`), with the line.
    loaded: Vec<(String, u32)>,
    /// The functions defined in the file, by name.
    functions: HashMap<String, Node<'t>>,
    /// The parameter names of all functions of the file: a name that is not here is never a
    /// parameter, with no need to climb the tree.
    parameters: HashSet<String>,
    /// The expressions each function of the file returns, by function name.
    returns: HashMap<String, Vec<Node<'t>>>,
    /// The functions for which an unenumerated site is already reported (once per function).
    reported: HashSet<usize>,
    /// The classes that inherit from `BaseSettings`, with their configuration.
    settings: HashMap<String, env::Settings<'t>>,
    /// The classes that inherit from an imported settings class: so do their subclasses.
    foreign_settings: HashSet<String>,
    /// The classes defined in the file, by name (nested models of the settings).
    classes: HashMap<String, Node<'t>>,
    /// For each call, the function that contains it (`None` outside any function).
    call_owner: HashMap<usize, Option<String>>,
    /// The functions of the file called outside any function (run at load).
    module_calls: HashSet<String>,
    /// The variables that hold an object from another module (imported name, call of an imported
    /// function): what is declared on them is named, with a site.
    received: HashSet<String>,
    parsers: argparse::Table,
    leaks: leak::State,
    /// The variables whose origin is proven foreign to a web framework (literal, `dict()`,
    /// `requests.Session()`...): their `get` or `route` methods do not declare a route.
    others: HashSet<String>,
    /// The variables built by a `rest_framework` class (routers).
    drf: HashSet<String>,
    argv: argv::State,
    hand: hand::State,
    libs: libs::State,
    /// The current depth of `value_of`: a chain of calls thousands of levels deep stops.
    depth: Cell<usize>,
    click: click::State,
    typer: typer::State,
    /// The names that hold a route method (`route = app.route`), by scope key.
    route_aliases: HashMap<String, routes::RouteAlias>,
    /// For each Django `path()` included by another `path()` of the file, the ones that include it.
    django_mounts: HashMap<usize, Vec<Node<'t>>>,
    /// The pattern lists the file mounts by name.
    django_lists: HashSet<String>,
    /// The mount prefixes of Flask, FastAPI, Starlette and aiohttp routes.
    mounts: mounts::State,
    /// The framework configurations that read the environment (Flask, Starlette).
    config: config::State,
}

impl<'t> Ctx<'t> {
    fn new(root: Node<'t>, source: &'t str) -> Self {
        Self {
            root,
            source,
            imports: Imports::read(root, source),
            out: Surface::default(),
            vars: HashMap::new(),
            var_names: HashSet::new(),
            env_aliases: HashSet::new(),
            non_parsers: HashSet::new(),
            scopes: scope::Scopes::read(root, source),
            all: None,
            package: false,
            loaded: Vec::new(),
            functions: HashMap::new(),
            parameters: HashSet::new(),
            returns: HashMap::new(),
            reported: HashSet::new(),
            settings: HashMap::new(),
            foreign_settings: HashSet::new(),
            classes: HashMap::new(),
            call_owner: HashMap::new(),
            module_calls: HashSet::new(),
            received: HashSet::new(),
            parsers: argparse::Table::default(),
            leaks: leak::State::default(),
            others: HashSet::new(),
            drf: HashSet::new(),
            argv: argv::State::default(),
            hand: hand::State::default(),
            libs: libs::State::default(),
            depth: Cell::new(0),
            click: click::State::default(),
            typer: typer::State::default(),
            route_aliases: HashMap::new(),
            django_mounts: HashMap::new(),
            django_lists: HashSet::new(),
            mounts: mounts::State::default(),
            config: config::State::default(),
        }
    }

    fn text(&self, node: Node) -> &'t str {
        text(node, self.source)
    }

    /// The qualified name an expression stands for through an import, unless a local name of the
    /// same spelling hides it (`def f(os): os.environ`).
    fn qualify(&self, node: Node) -> Option<String> {
        let qualified = self.imports.qualify(node, self.source)?;
        if scope::base_identifier(node).is_some_and(|b| self.scopes.shadows_import(b, self.source))
        {
            return None;
        }
        Some(qualified)
    }

    /// The key under which a variable is followed: its name, followed by `@scope` when a
    /// function or a class binds it. `self.x` and `cls.x` stay at file level.
    fn var_key(&self, node: Node) -> Option<String> {
        let plain = key(node, self.source)?;
        let Some(base) = scope::base_identifier(node) else {
            return Some(plain);
        };
        if matches!(self.text(base), "self" | "cls") {
            return Some(plain);
        }
        Some(match self.scopes.binding(base, self.source) {
            Some(scope) => format!("{plain}@{scope}"),
            None => plain,
        })
    }

    /// The scope key of `node` if its name holds something followed; looking up the name first
    /// avoids resolving the scope of every identifier of the file.
    fn tracked_key(&self, node: Node) -> Option<String> {
        let plain = key(node, self.source)?;
        if !self.var_names.contains(&plain) {
            return None;
        }
        self.var_key(node)
    }

    /// The followed variable that `node` stands for at this place.
    fn var(&self, node: Node) -> Option<&Var> {
        self.tracked_key(node).and_then(|k| self.vars.get(&k))
    }

    fn set_var(&mut self, key: String, var: Var) {
        self.var_names.insert(shown(&key).to_string());
        self.vars.insert(key, var);
    }

    fn found(
        &mut self,
        family: Family,
        name: String,
        line: u32,
        scope: Option<String>,
        detail: Option<String>,
    ) {
        self.out.found.push(Found {
            family,
            name,
            line,
            scope,
            detail,
        });
    }

    fn unresolved(&mut self, family: Family, line: u32, reason: impl Into<String>) {
        self.out.unresolved.push(UnresolvedInFile {
            family,
            line,
            reason: reason.into(),
        });
    }

    fn recognise(&mut self, family: Family, library: &str) {
        self.out.recognised.insert((family, library.to_string()));
    }

    /// The sites that a plain `import` is enough to report, and the table of functions.
    fn read_imports(&mut self) {
        for module in OTHER_PARSERS {
            if let Some(line) = self.imports.line_of(module) {
                let reason = format!("arguments are parsed by {module}, which has no detector");
                self.unresolved(Family::Flag, line, reason.clone());
                self.unresolved(Family::Command, line, reason);
            }
        }
        self.star_imports();
        self.read_definitions();
        self.exported_environment();
    }

    /// `from m import *`: the bound names are not visible. For a standard library module whose
    /// useful exports are known (`ast::STAR_NAMES`), they are bound and read as by a named import;
    /// for a standard module without a surface, nothing; for any other module (of the repository,
    /// of a package, or a standard one with a surface the detector reads by name: `argparse`,
    /// `http.server`...), a site on each surface family.
    fn star_imports(&mut self) {
        for (module, at) in self.imports.stars.clone() {
            let bound = ast::STAR_NAMES.iter().any(|(m, _)| *m == module);
            let head = head(&module);
            let inert = !module.starts_with('.')
                && packages::is_stdlib(head)
                && STAR_INERT_STDLIB.contains(&head);
            if bound || inert {
                continue;
            }
            let reason = format!(
                "names are imported with * from {module}; what they declare or read is not followed"
            );
            for family in [Family::Command, Family::Flag, Family::Route, Family::Env] {
                self.unresolved(family, at, reason.clone());
            }
        }
    }

    /// A single walk, without recursion: the functions and their parameters, the classes, what
    /// each function returns, and for each call the function that contains it.
    fn read_definitions(&mut self) {
        let mut functions = HashMap::new();
        let mut parameters = HashSet::new();
        let mut classes = HashMap::new();
        let mut returns: HashMap<String, Vec<Node<'t>>> = HashMap::new();
        let mut call_owner = HashMap::new();
        let mut module_calls = HashSet::new();
        let mut names: Vec<String> = Vec::new();
        let mut cursor = self.root.walk();
        let mut stack: Vec<(Node<'t>, Option<usize>)> = vec![(self.root, None)];
        while let Some((node, owner)) = stack.pop() {
            let mut inner = owner;
            match node.kind() {
                "function_definition" => {
                    if let Some(name) = node.child_by_field_name("name") {
                        let name = text(name, self.source).to_string();
                        functions.insert(name.clone(), node);
                        parameters.extend(parameter_names(node, self.source));
                        names.push(name);
                        inner = Some(names.len() - 1);
                    }
                }
                // The body of a lambda runs later, when it is called.
                "lambda" => {
                    names.push("<lambda>".to_string());
                    inner = Some(names.len() - 1);
                }
                "class_definition" => {
                    if let Some(name) = node.child_by_field_name("name") {
                        classes.insert(text(name, self.source).to_string(), node);
                    }
                }
                "return_statement" => {
                    if let (Some(owner), Some(value)) = (owner, named_children(node).first()) {
                        returns
                            .entry(names[owner].clone())
                            .or_default()
                            .push(*value);
                    }
                }
                "call" => {
                    let function = node.child_by_field_name("function");
                    if owner.is_none()
                        && let Some(f) = function.filter(|f| f.kind() == "identifier")
                    {
                        module_calls.insert(text(f, self.source).to_string());
                    }
                    call_owner.insert(node.id(), owner.map(|i| names[i].clone()));
                }
                _ => {}
            }
            let children: Vec<Node<'t>> = node.children(&mut cursor).collect();
            stack.extend(children.into_iter().rev().map(|c| (c, inner)));
        }
        self.functions = functions;
        self.parameters = parameters;
        self.classes = classes;
        self.returns = returns;
        self.call_owner = call_owner;
        self.module_calls = module_calls;
    }

    /// The call runs when the module loads: outside any function, or inside a function that the
    /// module itself calls (`def main(): cli()` then `main()`).
    fn runs_at_load(&self, call: Node) -> bool {
        match self.call_owner.get(&call.id()) {
            Some(None) => true,
            Some(Some(function)) => self.module_calls.contains(function),
            None => false,
        }
    }

    /// `__all__` re-exports `environ`, `getenv` or `argv`: whoever imports them reads without it
    /// being visible.
    fn exported_environment(&mut self) {
        let mut exported = Vec::new();
        for statement in named_children(self.root) {
            let Some(assignment) = named_children(statement)
                .into_iter()
                .find(|n| matches!(n.kind(), "assignment" | "augmented_assignment"))
            else {
                continue;
            };
            let (Some(left), Some(right)) = (
                assignment.child_by_field_name("left"),
                assignment.child_by_field_name("right"),
            ) else {
                continue;
            };
            if self.text(left) != "__all__" {
                continue;
            }
            let names = ast::literal_strings(right, self.source).unwrap_or_default();
            self.all
                .get_or_insert_with(Vec::new)
                .extend(names.iter().cloned());
            for name in names {
                if let Some(qualified) = self.imports.resolve(&name) {
                    exported.push((name, qualified.to_string(), syntax::line(assignment)));
                }
            }
        }
        // Without `__all__`, an `__init__.py` re-exports everything it imports.
        if self.package && self.all.is_none() {
            for statement in named_children(self.root) {
                if statement.kind() != "import_from_statement" {
                    continue;
                }
                let mut cursor = statement.walk();
                for item in statement.children_by_field_name("name", &mut cursor) {
                    let local = item.child_by_field_name("alias").unwrap_or(item);
                    let local = self.text(local).to_string();
                    if !local.starts_with('_')
                        && let Some(qualified) = self.imports.resolve(&local)
                    {
                        exported.push((local, qualified.to_string(), syntax::line(statement)));
                    }
                }
            }
        }
        for (name, qualified, at) in exported {
            if env::is_environment(&qualified) || env::is_getenv(&qualified) {
                let reason = format!(
                    "{qualified} is exported as {name}; what importers read is not enumerated"
                );
                self.unresolved(Family::Env, at, reason);
            } else if qualified == "sys.argv" {
                let reason = format!("sys.argv is exported as {name}; it is read elsewhere");
                self.unresolved(Family::Flag, at, reason.clone());
                self.unresolved(Family::Command, at, reason);
            }
        }
    }

    fn visit(&mut self, node: Node<'t>) {
        match node.kind() {
            "call" => self.call(node),
            "assignment" => {
                self.hand_assign(node);
                self.library_assign(node);
                self.assignment(node);
            }
            "comparison_operator" => self.hand_compare(node),
            "match_statement" => self.hand_match(node),
            "augmented_assignment" => self.urlpatterns(node),
            "decorated_definition" => self.decorated(node),
            "function_definition" => self.raw_callable(node),
            "class_definition" => self.class(node),
            "identifier" | "attribute" => self.reference(node),
            _ => {}
        }
    }

    fn call(&mut self, call: Node<'t>) {
        self.dynamic_import(call);
        self.auto_envvar(call);
        self.factory_call(call);
        self.env_call(call);
        self.expansion_call(call);
        self.settings_call(call);
        self.dynamic_code(call);
        self.argparse_call(call);
        self.click_call(call);
        self.typer_call(call);
        self.routes_call(call);
        self.argv_parse_call(call);
        self.hand_call(call);
        self.library_call(call);
        self.config_call(call);
    }

    fn class(&mut self, class: Node<'t>) {
        self.click_class(class);
        self.settings_class(class);
        self.raw_server_class(class);
    }

    /// A read of `os.environ` or `sys.argv`, or a reference to a followed object.
    fn reference(&mut self, node: Node<'t>) {
        self.tracked_reference(node);
        self.route_method_reference(node);
        self.django_list_reference(node);
        if node.kind() == "identifier"
            && self
                .tracked_key(node)
                .is_some_and(|k| self.env_aliases.contains(&k))
            && is_reference(node)
            && !self.is_parameter(node)
        {
            self.environ_use(node);
            return;
        }
        // Resolving through imports is a simple lookup; climbing the tree (`is_reference`,
        // `is_parameter`) costs the depth of the node, so it is done only for an imported name.
        let Some(qualified) = self.qualify(node) else {
            return;
        };
        if node.kind() == "identifier" && (!is_reference(node) || self.is_parameter(node)) {
            return;
        }
        match qualified.as_str() {
            q if env::is_environment(q) => self.environ_use(node),
            "sys.argv" => self.argv_reference(node),
            q if env::is_getenv(q) => self.getenv_value(node),
            q => {
                self.route_constructor_reference(node, q);
                self.library_reference(node, q);
            }
        }
    }

    /// `exec`, `eval`, `compile` (built-in functions) and `runpy.run_path`/`run_module`: code read
    /// from a string or another file runs; what it declares or reads is not visible.
    fn dynamic_code(&mut self, call: Node<'t>) {
        let Some(function) = call.child_by_field_name("function") else {
            return;
        };
        let what = match self.qualify(function) {
            Some(q) => match q.as_str() {
                "runpy.run_path" | "runpy.run_module" | "builtins.exec" | "builtins.eval"
                | "builtins.compile" => q,
                _ => return,
            },
            None if function.kind() == "identifier" => {
                let name = self.text(function);
                let builtin = matches!(name, "exec" | "eval" | "compile")
                    && !self.functions.contains_key(name)
                    && !self.classes.contains_key(name)
                    && !self.scopes.shadows_import(function, self.source)
                    && self.scopes.binding(function, self.source).is_none()
                    && self.imports.resolve(name).is_none();
                if !builtin {
                    return;
                }
                name.to_string()
            }
            None => return,
        };
        let reason = format!(
            "code is run from a string or another file ({what}); what it declares or reads is not enumerated"
        );
        let at = syntax::line(call);
        for family in [Family::Command, Family::Flag, Family::Route, Family::Env] {
            self.unresolved(family, at, reason.clone());
        }
    }

    fn decorated(&mut self, node: Node<'t>) {
        let Some(definition) = node.child_by_field_name("definition") else {
            return;
        };
        let decorators: Vec<Node> = named_children(node)
            .into_iter()
            .filter(|n| n.kind() == "decorator")
            .collect();
        self.click_decorated(definition, &decorators);
        self.typer_decorated(definition, &decorators);
        self.route_decorated(definition, &decorators);
    }

    /// Follows the variables that hold a parser, an application or a command.
    fn assignment(&mut self, node: Node<'t>) {
        let Some(left) = node.child_by_field_name("left") else {
            return;
        };
        let (Some(plain), Some(target)) = (key(left, self.source), self.var_key(left)) else {
            return;
        };
        let Some(right) = node.child_by_field_name("right") else {
            return;
        };
        self.environment_alias(left, right, &plain, &target);
        self.route_alias_assign(left, right, &plain, &target);
        self.urlpatterns(node);
        if right.kind() == "call"
            && right
                .child_by_field_name("function")
                .and_then(|f| self.qualify(f))
                .is_some_and(|q| head(&q) == "rest_framework")
        {
            self.drf.insert(plain.clone());
        }
        if self.proven_other(right) {
            self.others.insert(plain.clone());
        } else {
            self.others.remove(&plain);
        }
        let value = self.value_of(right);
        if matches!(value, Value::Unknown) && self.is_received(right) {
            self.received.insert(target.clone());
        } else {
            self.received.remove(&target);
        }
        if matches!(value, Value::Unknown) && self.proven_non_parser(right) {
            self.var_names.insert(plain);
            self.non_parsers.insert(target.clone());
        } else {
            self.non_parsers.remove(&target);
        }
        match value {
            Value::Known(Var::Typer(key)) if key.is_empty() => {
                self.typer_app(&target, right);
                self.set_var(target.clone(), Var::Typer(target));
            }
            Value::Known(var) => {
                self.set_var(target, var);
            }
            Value::Param | Value::Unknown => {
                self.vars.remove(&target);
            }
        }
    }

    /// `env = os.environ`: reads of `env` are reads of the environment. At module level, under a
    /// public name, the alias can be imported elsewhere (`from .config import env`): what is read
    /// through it is not visible here.
    fn environment_alias(&mut self, left: Node<'t>, right: Node<'t>, plain: &str, target: &str) {
        let whole = left.kind() == "identifier"
            && (self.qualify(right).is_some_and(|q| env::is_environment(&q))
                || (right.kind() == "identifier"
                    && self
                        .tracked_key(right)
                        .is_some_and(|k| self.env_aliases.contains(&k))));
        if !whole {
            self.env_aliases.remove(target);
            return;
        }
        self.recognise(Family::Env, "os");
        self.var_names.insert(plain.to_string());
        self.env_aliases.insert(target.to_string());
        let public = !plain.starts_with('_')
            && self
                .all
                .as_ref()
                .is_none_or(|all| all.iter().any(|n| n == plain));
        if target == plain && public {
            let reason = format!(
                "module-level alias {plain} of the whole environment can be read from other modules"
            );
            self.unresolved(Family::Env, syntax::line(left), reason);
        }
    }

    /// The value is proven to be no parser: a literal, a value built by a built-in function or by
    /// a standard library module without a parser, an instance of a class of the file without a
    /// base.
    fn proven_non_parser(&self, node: Node<'t>) -> bool {
        match node.kind() {
            "string"
            | "concatenated_string"
            | "integer"
            | "float"
            | "true"
            | "false"
            | "none"
            | "list"
            | "dictionary"
            | "set"
            | "tuple"
            | "list_comprehension"
            | "dictionary_comprehension"
            | "set_comprehension" => true,
            "call" => {
                let Some(function) = node.child_by_field_name("function") else {
                    return false;
                };
                if let Some(q) = self.qualify(function) {
                    return NON_PARSER_MODULES.contains(&head(&q));
                }
                if function.kind() != "identifier" {
                    return false;
                }
                let name = self.text(function);
                if PLAIN_BUILDERS.contains(&name) {
                    return true;
                }
                self.classes.get(name).is_some_and(|class| {
                    class
                        .child_by_field_name("superclasses")
                        .is_none_or(|bases| {
                            named_children(bases)
                                .iter()
                                .all(|b| self.text(*b) == "object")
                        })
                })
            }
            _ => false,
        }
    }

    /// The expression holds an object from another module: an imported name (not from a library
    /// the detector already reads), the result of an imported function, or a variable that
    /// received one.
    fn is_received(&self, node: Node<'t>) -> bool {
        match node.kind() {
            "identifier" | "attribute" => {
                self.qualify(node).is_some_and(|q| head(&q) != "argparse")
                    || self
                        .var_key(node)
                        .is_some_and(|k| self.received.contains(&k))
            }
            "call" => node
                .child_by_field_name("function")
                .and_then(|f| self.qualify(f))
                .is_some_and(|q| {
                    !matches!(head(&q), "argparse") && !NON_PARSER_MODULES.contains(&head(&q))
                }),
            _ => false,
        }
    }

    fn value_of(&self, node: Node<'t>) -> Value {
        if self.depth.get() >= ast::MAX_DEPTH {
            return Value::Unknown;
        }
        self.depth.set(self.depth.get() + 1);
        let value = self.value_of_inner(node);
        self.depth.set(self.depth.get() - 1);
        value
    }

    fn value_of_inner(&self, node: Node<'t>) -> Value {
        match node.kind() {
            "identifier" if self.is_parameter(node) => Value::Param,
            "identifier" | "attribute" => {
                self.var(node).cloned().map_or(Value::Unknown, Value::Known)
            }
            "call" => self.call_value(node),
            "parenthesized_expression" => named_children(node)
                .first()
                .map_or(Value::Unknown, |inner| self.value_of(*inner)),
            _ => Value::Unknown,
        }
    }

    /// The name is a parameter of a function that contains `node`.
    fn is_parameter(&self, node: Node) -> bool {
        let name = self.text(node);
        name != "self"
            && name != "cls"
            && self.parameters.contains(name)
            && enclosing_functions(node)
                .any(|f| parameter_names(f, self.source).iter().any(|p| p == name))
    }

    /// The object a call builds or returns, without emitting anything.
    fn call_value(&self, call: Node<'t>) -> Value {
        let Some(function) = call.child_by_field_name("function") else {
            return Value::Unknown;
        };
        if let Some(var) = self
            .qualify(function)
            .and_then(|q| constructed(&q, call.id()))
        {
            return Value::Known(var);
        }
        if let Some(var) = self.method_value(call) {
            return var;
        }
        self.factory_value(function)
    }

    /// `build_parser()`: a function of the file that returns a followed object gives it back.
    fn factory_value(&self, function: Node<'t>) -> Value {
        if function.kind() != "identifier" {
            return Value::Unknown;
        }
        let Some(returned) = self.returns.get(self.text(function)) else {
            return Value::Unknown;
        };
        for value in returned {
            if matches!(value.kind(), "identifier" | "attribute")
                && let Some(var) = self.var(*value)
                && !matches!(var, Var::Web(_))
            {
                return Value::Known(var.clone());
            }
        }
        Value::Unknown
    }

    /// `importlib.import_module("x")` and `__import__("x")` import `x` like `import x`; a computed
    /// name loads a module that is not known (plugins, commands loaded in a loop). The entry
    /// points of installed packages load plugins the same way.
    fn dynamic_import(&mut self, call: Node<'t>) {
        let Some(function) = call.child_by_field_name("function") else {
            return;
        };
        let qualified = self.qualify(function);
        let builtin = qualified.is_none()
            && function.kind() == "identifier"
            && self.text(function) == "__import__";
        let at = syntax::line(call);
        let q = qualified.as_deref().unwrap_or_default();
        if builtin || matches!(q, "importlib.import_module" | "importlib.__import__") {
            let args = Args::read(call, self.source);
            match args
                .get(0, "name")
                .and_then(|n| ast::literal_string(n, self.source))
            {
                // A relative import loads a module of the repository, read separately.
                Some(name) if name.starts_with('.') => {}
                Some(name) => {
                    let top = name.split('.').next().unwrap_or_default().to_string();
                    self.loaded.push((top, at));
                }
                None => {
                    let reason = "a module is imported by a computed name; what it declares is not enumerated";
                    for family in [Family::Command, Family::Flag, Family::Route, Family::Env] {
                        self.unresolved(family, at, reason);
                    }
                }
            }
        } else if matches!(
            q,
            "importlib.metadata.entry_points"
                | "importlib_metadata.entry_points"
                | "pkg_resources.iter_entry_points"
        ) {
            let reason = "commands may be loaded from installed plugins (entry points); they are not enumerated";
            self.unresolved(Family::Command, at, reason);
            self.unresolved(Family::Flag, at, reason);
        }
    }

    /// `cli(auto_envvar_prefix="APP")`: click then reads each option from a variable
    /// `APP_<OPTION>` (and `APP_<COMMAND>_<OPTION>` under a group). The exact rule depends on the
    /// internal name of each option and on the context: a site, not guessed names.
    fn auto_envvar(&mut self, call: Node<'t>) {
        if !self.click_imported() && !self.imports.has("typer") {
            return;
        }
        let args = Args::read(call, self.source);
        if let Some(prefix) = args.keyword("auto_envvar_prefix")
            && self.text(prefix) != "None"
        {
            self.unresolved(Family::Env, syntax::line(call), AUTO_ENVVAR);
        }
    }

    /// The imported packages that nothing classifies: neither standard, nor read or reported by
    /// the detector, nor known to be inert. One entry per package, at the first line.
    fn unknown_packages(&mut self) {
        let mut first: BTreeMap<String, u32> = BTreeMap::new();
        let imported = self.imports.modules().map(|(m, l)| (m.to_string(), l));
        for (module, at) in imported.chain(self.loaded.drain(..)) {
            let entry = first.entry(module).or_insert(at);
            *entry = (*entry).min(at);
        }
        let others: [&[&str]; 4] = [OTHER_PARSERS, ENV_HELPERS, OTHER_SERVERS, ROUTE_MODULES];
        self.out.unknown_packages = first
            .into_iter()
            .filter(|(m, _)| packages::is_unknown(m, &others))
            .collect();
    }

    fn finish(&mut self) {
        if let Some(at) = self.scopes.dynamic {
            let reason = "names are bound at run time (exec, globals()); which object a name holds is not known";
            if !self.vars.is_empty() || !self.non_parsers.is_empty() {
                self.unresolved(Family::Flag, at, reason);
                self.unresolved(Family::Command, at, reason);
            }
            if !self.env_aliases.is_empty() {
                self.unresolved(Family::Env, at, reason);
            }
        }
        self.argparse_finish();
        self.click_finish();
        self.typer_finish();
        self.argv_finish();
        self.mounts_finish();
        self.config_finish();
    }

    /// One unenumerated site per function: the later calls of the same function repeat it.
    fn once_per_function(&mut self, node: Node) -> bool {
        let id = enclosing_functions(node).next().map_or(0, |f| f.id() + 1);
        self.reported.insert(id)
    }

    /// A module of one of the web frameworks whose routes can be read is imported.
    fn route_framework_imported(&self) -> bool {
        ROUTE_MODULES.iter().any(|m| self.imports.has(m))
    }
}

/// The class that contains `node`, the nearest first.
fn enclosing_class(node: Node) -> Option<Node> {
    std::iter::successors(node.parent(), |n| n.parent()).find(|n| n.kind() == "class_definition")
}

/// The name of a positional parameter, in the same form as the TS/JS detector: `<path>` when it
/// is required, `[path]` when it is optional, `...` when it takes several values.
fn positional_name(name: &str, optional: bool, variadic: bool) -> String {
    let dots = if variadic { "..." } else { "" };
    if optional {
        format!("[{name}{dots}]")
    } else {
        format!("<{name}{dots}>")
    }
}

/// What a qualified name builds when it is called, for the objects the detector follows.
fn constructed(qualified: &str, call: usize) -> Option<Var> {
    match (head(qualified), last(qualified)) {
        ("argparse", "ArgumentParser") => Some(Var::Parser(Cmd::root(), call)),
        ("typer", "Typer") => Some(Var::Typer(String::new())),
        ("flask" | "quart", "Flask" | "Quart" | "Blueprint") => Some(Var::Web("flask")),
        ("fastapi", "FastAPI" | "APIRouter") => Some(Var::Web("fastapi")),
        ("starlette", "Starlette" | "Router") => Some(Var::Web("starlette")),
        ("aiohttp", "Application" | "RouteTableDef") => Some(Var::Web("aiohttp")),
        _ => None,
    }
}

/// The name of a flag among its spellings: the first long option, the others go in the detail.
/// `None` without a spelling.
fn flag_names(spellings: &[String]) -> Option<(String, Option<String>)> {
    let primary = spellings
        .iter()
        .find(|s| s.starts_with("--"))
        .or_else(|| spellings.first())?;
    let rest: Vec<&str> = spellings
        .iter()
        .filter(|s| *s != primary)
        .map(String::as_str)
        .collect();
    let detail = (!rest.is_empty()).then(|| rest.join(", "));
    Some((primary.clone(), detail))
}

const AUTO_ENVVAR: &str = "options are read from environment variables under auto_envvar_prefix; their names are not enumerated";

/// The name of a variable key, without its scope.
fn shown(key: &str) -> &str {
    key.split('@').next().unwrap_or(key)
}

/// A short code excerpt on a single line, for a detail.
fn clip(text: &str) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() > 40 {
        format!("{}...", flat.chars().take(40).collect::<String>())
    } else {
        flat
    }
}
