//! Per-file facts from the oxc AST: imports, platform use, migration risks.

use std::collections::{BTreeMap, BTreeSet};

use oxc_allocator::Allocator;
use oxc_ast::ast::{
    Argument, ArrowFunctionExpression, AssignmentExpression, AssignmentTarget, AwaitExpression,
    BinaryExpression, CallExpression, Class, Declaration, DoWhileStatement, ExportAllDeclaration,
    ExportFromDeclaration, Expression, ForInStatement, ForOfStatement, ForStatement, Function,
    IdentifierReference, ImportDeclaration, ImportExpression, NewExpression, Program,
    RegExpLiteral, SimpleAssignmentTarget, Statement, StaticMemberExpression, TSAnyKeyword,
    TSFunctionType, TSMethodSignature, ThrowStatement, TryStatement, UnaryExpression,
    UpdateExpression, VariableDeclarationKind, WhileStatement, YieldExpression,
};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_span::{SourceType, Span};
use oxc_syntax::{
    operator::{BinaryOperator, UnaryOperator},
    scope::ScopeFlags,
};
use serde::Serialize;

use crate::risks::{Risk, regex_classes_differ, regex_folds_differently, regex_needs_fancy};

/// A runtime a file depends on directly.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Platform {
    Node,
    Browser,
    Editor,
    Ui,
}

#[derive(Clone, Debug, Serialize)]
pub struct Import {
    pub specifier: String,
    pub type_only: bool,
    pub dynamic: bool,
}

#[derive(Debug, Default, Serialize)]
pub struct FileFacts {
    pub loc: usize,
    pub imports: Vec<Import>,
    /// Lines (1-based) where each risk shows up.
    pub risks: BTreeMap<Risk, Vec<u32>>,
    pub platforms: BTreeSet<Platform>,
    pub loops: usize,
    pub parse_errors: usize,
    /// Parameters of exported functions that reach a decoder.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub decoded: Vec<Decoded>,
}

/// A parameter of an exported function passed, directly or through one local, to `JSON.parse`,
/// `atob`, `Buffer.from(x, "base64" | "base64url" | "hex")`, `decodeURIComponent` or
/// `new URLSearchParams` (#679).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Decoded {
    pub function: String,
    pub param: String,
    /// The outermost decoding call as written, on one line.
    pub call: String,
    pub line: u32,
}

pub const DECODED_INPUT_ADVICE: &str = "generated strings may miss cases that depend on the \
    decoded content. Record real payloads with `--inputs`.";

const STRING_OFFSET_METHODS: &[&str] = &[
    "slice",
    "substring",
    "substr",
    "charAt",
    "charCodeAt",
    "codePointAt",
    "indexOf",
    "lastIndexOf",
    "padStart",
    "padEnd",
];
/// `Math` functions whose last digit differs between V8 and the platform's libm.
const MATH_TRANSCENDENTAL: &[&str] = &[
    "sin", "cos", "tan", "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh", "asinh", "acosh",
    "atanh", "exp", "expm1", "log", "log2", "log10", "log1p", "pow", "cbrt", "hypot",
];
/// `Date` methods that read or write in the machine's time zone.
const LOCAL_TIME_METHODS: &[&str] = &[
    "getHours",
    "getMinutes",
    "getSeconds",
    "getMilliseconds",
    "getDay",
    "getDate",
    "getMonth",
    "getFullYear",
    "getYear",
    "getTimezoneOffset",
    "setHours",
    "setMinutes",
    "setSeconds",
    "setMilliseconds",
    "setDate",
    "setMonth",
    "setFullYear",
    "toDateString",
    "toTimeString",
];
const BROWSER_GLOBALS: &[&str] = &[
    "window",
    "document",
    "navigator",
    "localStorage",
    "sessionStorage",
    "location",
    "HTMLElement",
];
const NODE_GLOBALS: &[&str] = &["process", "Buffer", "__dirname", "__filename"];
const NODE_BUILTINS: &[&str] = &[
    "assert",
    "async_hooks",
    "buffer",
    "child_process",
    "cluster",
    "console",
    "constants",
    "crypto",
    "dgram",
    "diagnostics_channel",
    "dns",
    "domain",
    "events",
    "fs",
    "http",
    "http2",
    "https",
    "inspector",
    "module",
    "net",
    "os",
    "path",
    "perf_hooks",
    "process",
    "punycode",
    "querystring",
    "readline",
    "repl",
    "stream",
    "string_decoder",
    "sys",
    "timers",
    "tls",
    "trace_events",
    "tty",
    "url",
    "util",
    "v8",
    "vm",
    "wasi",
    "worker_threads",
    "zlib",
];
const UI_PACKAGES: &[&str] = &[
    "vue",
    "react",
    "react-dom",
    "preact",
    "solid-js",
    "svelte",
    "nuxt",
    "#app",
    "#imports",
    "vue-router",
];

/// The platform an import specifier pins a file to, if any. A Node subpath is the same builtin
/// (`stream/web`, `util/types`, `fs/promises`), so the builtin list is matched on the package root;
/// a subpath of anything else stays what its root says it is.
pub fn platform_of(specifier: &str) -> Option<Platform> {
    let root = specifier.split('/').next().unwrap_or(specifier);
    if specifier.starts_with("node:") || NODE_BUILTINS.contains(&root) {
        Some(Platform::Node)
    } else if specifier == "vscode" {
        Some(Platform::Editor)
    } else if UI_PACKAGES.contains(&specifier) {
        Some(Platform::Ui)
    } else {
        None
    }
}

/// Parses one file and collects its facts. Never fails: syntax errors are counted.
pub fn scan(path: &str, source: &str) -> FileFacts {
    let source_type = SourceType::from_path(path).unwrap_or_else(|_| SourceType::ts());
    let allocator = Allocator::default();
    let ret = Parser::new(&allocator, source, source_type).parse();
    // Module-level `let` and `var`: a function that assigns to one has state of its own.
    let mut module_state = BTreeSet::new();
    for statement in &ret.program.body {
        let vars = match statement {
            Statement::VariableDeclaration(vars) => Some(vars),
            Statement::ExportDeclaration(export) => match &export.declaration {
                Declaration::VariableDeclaration(vars) => Some(vars),
                _ => None,
            },
            _ => None,
        };
        for vars in vars.into_iter().filter(|v| {
            matches!(
                v.kind,
                VariableDeclarationKind::Let | VariableDeclarationKind::Var
            )
        }) {
            for declarator in &vars.declarations {
                if let oxc_ast::ast::BindingPattern::BindingIdentifier(id) = &declarator.id {
                    module_state.insert(id.name.as_str().to_string());
                }
            }
        }
    }
    let mut collector = Collector {
        module_state,
        line_starts: std::iter::once(0)
            .chain(
                source
                    .match_indices('\n')
                    .map(|(i, _)| u32::try_from(i + 1).unwrap_or(u32::MAX)),
            )
            .collect(),
        facts: FileFacts {
            loc: crate::lang::syntax::loc(source, crate::lang::Lang::Ts),
            parse_errors: ret.diagnostics.len(),
            ..FileFacts::default()
        },
    };
    collector.visit_program(&ret.program);
    collector.facts.decoded = decoded_params(&ret.program, source, &collector.line_starts);
    for import in &collector.facts.imports {
        if let Some(platform) = platform_of(&import.specifier) {
            collector.facts.platforms.insert(platform);
        }
    }
    collector.facts
}

struct Collector {
    module_state: BTreeSet<String>,
    line_starts: Vec<u32>,
    facts: FileFacts,
}

impl Collector {
    fn line(&self, span: Span) -> u32 {
        line_at(&self.line_starts, span)
    }

    fn add(&mut self, risk: Risk, span: Span) {
        let line = self.line(span);
        self.facts.risks.entry(risk).or_default().push(line);
    }

    fn import(&mut self, specifier: String, type_only: bool, dynamic: bool) {
        self.facts.imports.push(Import {
            specifier,
            type_only,
            dynamic,
        });
    }

    fn check_regex(&mut self, pattern: &str, flags: &str, span: Span) {
        // `\d`, `\w` and `\b` are ASCII in JS and Unicode in the `regex` crate.
        if regex_needs_fancy(pattern, flags)
            || regex_folds_differently(pattern, flags)
            || regex_classes_differ(pattern)
        {
            self.add(Risk::RegexSyntax, span);
        }
        if flags.contains('d') {
            self.add(Risk::StringOffsets, span);
        }
    }
}

fn line_at(line_starts: &[u32], span: Span) -> u32 {
    u32::try_from(line_starts.partition_point(|&s| s <= span.start)).unwrap_or(u32::MAX)
}

/// A top-level function, declared or assigned to a variable.
#[derive(Clone, Copy)]
enum Callable<'p, 'a> {
    Function(&'p Function<'a>),
    Arrow(&'p ArrowFunctionExpression<'a>),
}

impl<'p, 'a> Callable<'p, 'a> {
    fn of(expr: &'p Expression<'a>) -> Option<Self> {
        match expr {
            Expression::FunctionExpression(f) => Some(Callable::Function(f)),
            Expression::ArrowFunctionExpression(f) => Some(Callable::Arrow(f)),
            _ => None,
        }
    }

    fn params(self) -> &'p [oxc_ast::ast::FormalParameter<'a>] {
        match self {
            Callable::Function(f) => &f.params.items,
            Callable::Arrow(f) => &f.params.items,
        }
    }
}

/// The `const name = (...) => ...` declarations of a `const`, `let` or `var` statement.
fn callables<'p, 'a>(
    vars: &'p oxc_ast::ast::VariableDeclaration<'a>,
) -> impl Iterator<Item = (&'a str, Callable<'p, 'a>)> {
    vars.declarations.iter().filter_map(|d| {
        let oxc_ast::ast::BindingPattern::BindingIdentifier(id) = &d.id else {
            return None;
        };
        Some((id.name.as_str(), Callable::of(d.init.as_ref()?)?))
    })
}

/// [`Decoded`] for every exported function of a module: `export function`, `export const f =`,
/// and a local function named in `export { f as g }`.
fn decoded_params(program: &Program<'_>, source: &str, line_starts: &[u32]) -> Vec<Decoded> {
    let mut local = BTreeMap::new();
    let mut exported = Vec::new();
    for statement in &program.body {
        match statement {
            Statement::FunctionDeclaration(f) => {
                if let Some(id) = &f.id {
                    local.insert(id.name.as_str(), Callable::Function(f));
                }
            }
            Statement::VariableDeclaration(vars) => local.extend(callables(vars)),
            Statement::ExportDeclaration(export) => match &export.declaration {
                Declaration::FunctionDeclaration(f) => {
                    if let Some(id) = &f.id {
                        exported.push((id.name.to_string(), Callable::Function(f)));
                    }
                }
                Declaration::VariableDeclaration(vars) => {
                    exported.extend(callables(vars).map(|(n, c)| (n.to_string(), c)));
                }
                _ => {}
            },
            _ => {}
        }
    }
    for statement in &program.body {
        if let Statement::ExportNamedDeclaration(export) = statement
            && !export.export_kind.is_type()
        {
            for spec in &export.specifiers {
                if let Some(f) = local.get(spec.local.name().as_str()) {
                    exported.push((spec.exported.name().to_string(), *f));
                }
            }
        }
    }
    let mut found = Vec::new();
    for (function, callable) in exported {
        let params: Vec<String> = callable
            .params()
            .iter()
            .filter_map(|p| match &p.pattern {
                oxc_ast::ast::BindingPattern::BindingIdentifier(id) => Some(id.name.to_string()),
                _ => None,
            })
            .collect();
        if params.is_empty() {
            continue;
        }
        let mut finder = DecodeFinder {
            params,
            locals: BTreeMap::new(),
            hits: Vec::new(),
        };
        match callable {
            Callable::Function(f) => finder.visit_function(f, ScopeFlags::Function),
            Callable::Arrow(f) => finder.visit_arrow_function_expression(f),
        }
        for (param, span) in finder.hits {
            found.push(Decoded {
                function: function.clone(),
                param,
                call: one_line(&source[span.start as usize..span.end as usize]),
                line: line_at(line_starts, span),
            });
        }
    }
    found
}

/// A call's source on one line, cut to a length that fits a note.
fn one_line(code: &str) -> String {
    const MAX: usize = 80;
    let line = code.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() <= MAX {
        return line;
    }
    line.chars().take(MAX - 3).chain("...".chars()).collect()
}

/// Finds the decoding calls that one function's parameters reach.
struct DecodeFinder {
    params: Vec<String>,
    /// Locals assigned from an expression that names a parameter, and that parameter.
    locals: BTreeMap<String, String>,
    /// The first decoding call each parameter reaches.
    hits: Vec<(String, Span)>,
}

impl DecodeFinder {
    /// The parameters an expression names, directly or through a local.
    fn reached(&self, arg: &Argument<'_>) -> Vec<String> {
        let mut names = Names(Vec::new());
        names.visit_argument(arg);
        let mut params = Vec::new();
        for name in names.0 {
            let param = if self.params.contains(&name) {
                Some(name)
            } else {
                self.locals.get(&name).cloned()
            };
            if let Some(param) = param.filter(|p| !params.contains(p)) {
                params.push(param);
            }
        }
        params
    }

    /// Notes each parameter `arg` reaches; false when it reaches none.
    fn decodes(&mut self, arg: Option<&Argument<'_>>, span: Span) -> bool {
        let Some(arg) = arg else { return false };
        let reached = self.reached(arg);
        for param in &reached {
            if !self.hits.iter().any(|(p, _)| p == param) {
                self.hits.push((param.clone(), span));
            }
        }
        !reached.is_empty()
    }
}

impl<'a> Visit<'a> for DecodeFinder {
    fn visit_variable_declarator(&mut self, it: &oxc_ast::ast::VariableDeclarator<'a>) {
        if let (oxc_ast::ast::BindingPattern::BindingIdentifier(id), Some(init)) =
            (&it.id, &it.init)
        {
            let mut names = Names(Vec::new());
            names.visit_expression(init);
            if let Some(param) = names.0.into_iter().find(|n| self.params.contains(n)) {
                self.locals.insert(id.name.to_string(), param);
            }
        }
        walk::walk_variable_declarator(self, it);
    }

    fn visit_call_expression(&mut self, it: &CallExpression<'a>) {
        let decoder = match &it.callee {
            Expression::Identifier(id) => {
                matches!(id.name.as_str(), "atob" | "decodeURIComponent")
            }
            Expression::StaticMemberExpression(m) => {
                match (identifier(&m.object), m.property.name.as_str()) {
                    (Some("JSON"), "parse") => true,
                    (Some("Buffer"), "from") => string_arg(it.arguments.get(1))
                        .is_some_and(|e| matches!(e.as_str(), "base64" | "base64url" | "hex")),
                    _ => false,
                }
            }
            _ => false,
        };
        // The outermost decode is the one named: `atob(raw)` inside `JSON.parse(atob(raw))` is
        // not a second hit.
        if !(decoder && self.decodes(it.arguments.first(), it.span)) {
            walk::walk_call_expression(self, it);
        }
    }

    fn visit_new_expression(&mut self, it: &NewExpression<'a>) {
        let decoder = identifier(&it.callee) == Some("URLSearchParams");
        if !(decoder && self.decodes(it.arguments.first(), it.span)) {
            walk::walk_new_expression(self, it);
        }
    }
}

/// The names an expression reads, outside functions nested in it.
struct Names(Vec<String>);

impl<'a> Visit<'a> for Names {
    fn visit_identifier_reference(&mut self, it: &IdentifierReference<'a>) {
        self.0.push(it.name.to_string());
    }

    fn visit_function(&mut self, _: &Function<'a>, _: ScopeFlags) {}

    fn visit_arrow_function_expression(&mut self, _: &ArrowFunctionExpression<'a>) {}
}

/// `Intl.Segmenter` and its kin, as the callee of a `new` or a call.
fn is_intl_member(expr: &Expression<'_>) -> bool {
    matches!(expr, Expression::StaticMemberExpression(m) if identifier(&m.object) == Some("Intl"))
}

fn identifier<'a>(expr: &Expression<'a>) -> Option<&'a str> {
    match expr {
        Expression::Identifier(id) => Some(id.name.as_str()),
        _ => None,
    }
}

/// Whether `expr` is `process.hrtime`, the object of `process.hrtime.bigint()`.
fn is_process_hrtime(expr: &Expression) -> bool {
    matches!(
        expr,
        Expression::StaticMemberExpression(m)
            if identifier(&m.object) == Some("process") && m.property.name == "hrtime"
    )
}

fn string_arg(arg: Option<&Argument>) -> Option<String> {
    match arg {
        Some(Argument::StringLiteral(s)) => Some(s.value.display().to_string()),
        _ => None,
    }
}

fn is_number_literal(arg: Option<&Argument>) -> bool {
    match arg {
        Some(Argument::NumericLiteral(_)) => true,
        Some(Argument::UnaryExpression(u)) => {
            u.operator == UnaryOperator::UnaryNegation
                && matches!(u.argument, Expression::NumericLiteral(_))
        }
        _ => false,
    }
}

impl<'a> Visit<'a> for Collector {
    fn visit_import_declaration(&mut self, it: &ImportDeclaration<'a>) {
        self.import(
            it.source.value.display().to_string(),
            it.import_kind.is_type(),
            false,
        );
        walk::walk_import_declaration(self, it);
    }

    fn visit_export_from_declaration(&mut self, it: &ExportFromDeclaration<'a>) {
        self.import(
            it.source.value.display().to_string(),
            it.export_kind.is_type(),
            false,
        );
        walk::walk_export_from_declaration(self, it);
    }

    fn visit_export_all_declaration(&mut self, it: &ExportAllDeclaration<'a>) {
        self.import(
            it.source.value.display().to_string(),
            it.export_kind.is_type(),
            false,
        );
        walk::walk_export_all_declaration(self, it);
    }

    fn visit_import_expression(&mut self, it: &ImportExpression<'a>) {
        match &it.source {
            Expression::StringLiteral(s) => self.import(s.value.display().to_string(), false, true),
            _ => self.add(Risk::DynamicCode, it.span),
        }
        walk::walk_import_expression(self, it);
    }

    fn visit_call_expression(&mut self, it: &CallExpression<'a>) {
        match &it.callee {
            Expression::StaticMemberExpression(member) => {
                let property = member.property.name.as_str();
                match (identifier(&member.object), property) {
                    (Some("JSON"), _) => self.add(Risk::Json, it.span),
                    (Some("Object"), "keys" | "values" | "entries" | "fromEntries") => {
                        self.add(Risk::OrderedCollections, it.span);
                    }
                    (
                        Some("Object"),
                        "defineProperty" | "getPrototypeOf" | "setPrototypeOf" | "freeze",
                    )
                    | (Some("Reflect"), _) => self.add(Risk::Reflection, it.span),
                    (Some("Promise"), _) => self.add(Risk::Async, it.span),
                    (Some("Math"), "random")
                    | (Some("Date" | "performance"), "now")
                    | (Some("process"), "hrtime" | "uptime")
                    | (
                        Some("crypto"),
                        "randomUUID" | "getRandomValues" | "randomInt" | "randomBytes",
                    ) => {
                        self.add(Risk::ClockAndRandom, it.span);
                    }
                    // `process.hrtime.bigint()`
                    (None, "bigint") if is_process_hrtime(&member.object) => {
                        self.add(Risk::ClockAndRandom, it.span);
                    }
                    // What `bridge` keeps for reading the environment (`lang::effects`), so
                    // `analyze` does not call the unit ready over the same calls.
                    (Some("process"), "cwd" | "pid" | "ppid")
                    | (
                        Some("os"),
                        "homedir"
                        | "hostname"
                        | "tmpdir"
                        | "userInfo"
                        | "cpus"
                        | "availableParallelism",
                    ) => {
                        self.add(Risk::SharedState, it.span);
                    }
                    (Some("Math"), "round")
                    | (Some("Number"), "parseInt" | "parseFloat")
                    | (_, "toFixed") => {
                        self.add(Risk::NumberSemantics, it.span);
                    }
                    (Some("Intl"), _)
                    | (
                        _,
                        "localeCompare" | "toLocaleLowerCase" | "toLocaleUpperCase"
                        | "toLocaleString" | "toLocaleDateString" | "toLocaleTimeString",
                    ) => {
                        self.add(Risk::Intl, it.span);
                    }
                    // `s.normalize("NFC")` or `s.normalize()`, not `path.normalize(p)`.
                    (_, "normalize")
                        if it.arguments.is_empty()
                            || string_arg(it.arguments.first())
                                .is_some_and(|f| f.starts_with("NF")) =>
                    {
                        self.add(Risk::Intl, it.span);
                    }
                    (Some("Date"), "parse") => self.add(Risk::DateParsing, it.span),
                    (Some("Math"), f) if MATH_TRANSCENDENTAL.contains(&f) => {
                        self.add(Risk::NumberSemantics, it.span);
                    }
                    (_, "toString") if is_number_literal(it.arguments.first()) => {
                        self.add(Risk::NumberSemantics, it.span);
                    }
                    (_, "toPrecision" | "toExponential") => {
                        self.add(Risk::NumberSemantics, it.span);
                    }
                    // `a.sort()` compares as strings (UTF-16 code units); Rust's `sort` does not.
                    (_, "sort" | "toSorted") if it.arguments.is_empty() => {
                        self.add(Risk::OrderedCollections, it.span);
                    }
                    (_, "split")
                        if string_arg(it.arguments.first()).is_some_and(|s| s.is_empty()) =>
                    {
                        self.add(Risk::StringOffsets, it.span);
                    }
                    (_, f) if LOCAL_TIME_METHODS.contains(&f) => {
                        self.add(Risk::DateParsing, it.span);
                    }
                    (_, "matchAll" | "exec") => self.add(Risk::StringOffsets, it.span),
                    (_, method) if STRING_OFFSET_METHODS.contains(&method) => {
                        self.add(Risk::StringOffsets, it.span);
                    }
                    _ => {}
                }
            }
            Expression::Identifier(id) => match id.name.as_str() {
                "eval" => self.add(Risk::DynamicCode, it.span),
                "Date" => self.add(Risk::ClockAndRandom, it.span),
                "parseInt" | "parseFloat" => self.add(Risk::NumberSemantics, it.span),
                "atob" | "btoa" => self.add(Risk::WebApis, it.span),
                "require" => match string_arg(it.arguments.first()) {
                    Some(specifier) => self.import(specifier, false, true),
                    None => self.add(Risk::DynamicCode, it.span),
                },
                "RegExp" => {
                    self.regexp_constructor(it.arguments.first(), it.arguments.get(1), it.span)
                }
                _ => {}
            },
            _ => {}
        }
        walk::walk_call_expression(self, it);
    }

    fn visit_new_expression(&mut self, it: &NewExpression<'a>) {
        match identifier(&it.callee) {
            Some("RegExp") => {
                self.regexp_constructor(it.arguments.first(), it.arguments.get(1), it.span);
            }
            Some("Map" | "Set") => self.add(Risk::OrderedCollections, it.span),
            Some("Date") if it.arguments.is_empty() => self.add(Risk::ClockAndRandom, it.span),
            // `new Date(y, m, d)` is in the machine's time zone.
            Some("Date") if it.arguments.len() >= 2 => self.add(Risk::DateParsing, it.span),
            // One argument that is not a number literal: a string the engine parses.
            Some("Date") if it.arguments.len() == 1 && !is_number_literal(it.arguments.first()) => {
                self.add(Risk::DateParsing, it.span);
            }
            Some("URL" | "URLSearchParams" | "TextEncoder" | "TextDecoder") => {
                self.add(Risk::WebApis, it.span);
            }
            Some("Function") => self.add(Risk::DynamicCode, it.span),
            Some("Proxy" | "WeakRef" | "FinalizationRegistry") => {
                self.add(Risk::Reflection, it.span);
            }
            Some("Promise") => self.add(Risk::Async, it.span),
            _ if is_intl_member(&it.callee) => self.add(Risk::Intl, it.span),
            _ => {}
        }
        walk::walk_new_expression(self, it);
    }

    fn visit_static_member_expression(&mut self, it: &StaticMemberExpression<'a>) {
        if identifier(&it.object) == Some("process")
            && matches!(it.property.name.as_str(), "env" | "pid" | "ppid")
        {
            self.add(Risk::SharedState, it.span);
        }
        if matches!(it.property.name.as_str(), "indices" | "lastIndex") {
            self.add(Risk::StringOffsets, it.span);
        }
        walk::walk_static_member_expression(self, it);
    }

    fn visit_reg_exp_literal(&mut self, it: &RegExpLiteral<'a>) {
        let flags = it.regex.flags.to_string();
        self.check_regex(it.regex.pattern.text.as_str(), &flags, it.span);
    }

    fn visit_throw_statement(&mut self, it: &ThrowStatement<'a>) {
        self.add(Risk::Exceptions, it.span);
        walk::walk_throw_statement(self, it);
    }

    fn visit_try_statement(&mut self, it: &TryStatement<'a>) {
        self.add(Risk::Exceptions, it.span);
        walk::walk_try_statement(self, it);
    }

    fn visit_await_expression(&mut self, it: &AwaitExpression<'a>) {
        self.add(Risk::Async, it.span);
        walk::walk_await_expression(self, it);
    }

    fn visit_function(&mut self, it: &Function<'a>, flags: ScopeFlags) {
        if it.generator {
            self.add(Risk::Generators, it.span);
        }
        if it.r#async {
            self.add(Risk::Async, it.span);
        }
        walk::walk_function(self, it, flags);
    }

    fn visit_arrow_function_expression(&mut self, it: &ArrowFunctionExpression<'a>) {
        if it.r#async {
            self.add(Risk::Async, it.span);
        }
        walk::walk_arrow_function_expression(self, it);
    }

    fn visit_yield_expression(&mut self, it: &YieldExpression<'a>) {
        self.add(Risk::Generators, it.span);
        walk::walk_yield_expression(self, it);
    }

    fn visit_class(&mut self, it: &Class<'a>) {
        if it.heritage.is_some() {
            self.add(Risk::ClassInheritance, it.span);
        }
        walk::walk_class(self, it);
    }

    fn visit_for_in_statement(&mut self, it: &ForInStatement<'a>) {
        self.facts.loops += 1;
        self.add(Risk::OrderedCollections, it.span);
        walk::walk_for_in_statement(self, it);
    }

    fn visit_for_of_statement(&mut self, it: &ForOfStatement<'a>) {
        self.facts.loops += 1;
        walk::walk_for_of_statement(self, it);
    }

    fn visit_for_statement(&mut self, it: &ForStatement<'a>) {
        self.facts.loops += 1;
        walk::walk_for_statement(self, it);
    }

    fn visit_while_statement(&mut self, it: &WhileStatement<'a>) {
        self.facts.loops += 1;
        walk::walk_while_statement(self, it);
    }

    fn visit_do_while_statement(&mut self, it: &DoWhileStatement<'a>) {
        self.facts.loops += 1;
        walk::walk_do_while_statement(self, it);
    }

    fn visit_binary_expression(&mut self, it: &BinaryExpression<'a>) {
        if it.operator.is_bitwise() {
            self.add(Risk::NumberSemantics, it.span);
        } else if it.operator.is_in()
            || matches!(
                it.operator,
                BinaryOperator::Equality | BinaryOperator::Inequality
            )
        {
            // `==` converts its operands: `0 == ''` and `null == undefined` are true.
            self.add(Risk::DynamicTyping, it.span);
        }
        walk::walk_binary_expression(self, it);
    }

    fn visit_unary_expression(&mut self, it: &UnaryExpression<'a>) {
        if it.operator.is_bitwise() {
            self.add(Risk::NumberSemantics, it.span);
        }
        walk::walk_unary_expression(self, it);
    }

    fn visit_update_expression(&mut self, it: &UpdateExpression<'a>) {
        if let SimpleAssignmentTarget::AssignmentTargetIdentifier(id) = &it.argument
            && self.module_state.contains(id.name.as_str())
        {
            self.add(Risk::SharedState, it.span);
        }
        walk::walk_update_expression(self, it);
    }

    fn visit_assignment_expression(&mut self, it: &AssignmentExpression<'a>) {
        if let AssignmentTarget::AssignmentTargetIdentifier(id) = &it.left
            && self.module_state.contains(id.name.as_str())
        {
            self.add(Risk::SharedState, it.span);
        }
        if it.operator.is_bitwise() {
            self.add(Risk::NumberSemantics, it.span);
        }
        walk::walk_assignment_expression(self, it);
    }

    fn visit_ts_any_keyword(&mut self, it: &TSAnyKeyword) {
        self.add(Risk::DynamicTyping, it.span);
    }

    fn visit_ts_function_type(&mut self, it: &TSFunctionType<'a>) {
        self.add(Risk::Callbacks, it.span);
        walk::walk_ts_function_type(self, it);
    }

    fn visit_ts_method_signature(&mut self, it: &TSMethodSignature<'a>) {
        self.add(Risk::Callbacks, it.span);
        walk::walk_ts_method_signature(self, it);
    }

    fn visit_identifier_reference(&mut self, it: &IdentifierReference<'a>) {
        let name = it.name.as_str();
        if BROWSER_GLOBALS.contains(&name) {
            self.facts.platforms.insert(Platform::Browser);
        } else if NODE_GLOBALS.contains(&name) {
            self.facts.platforms.insert(Platform::Node);
        } else if name == "Symbol" {
            self.add(Risk::Reflection, it.span);
        }
    }
}

impl Collector {
    fn regexp_constructor(
        &mut self,
        pattern: Option<&Argument>,
        flags: Option<&Argument>,
        span: Span,
    ) {
        match string_arg(pattern) {
            Some(pattern) => {
                let flags = string_arg(flags).unwrap_or_default();
                self.check_regex(&pattern, &flags, span);
            }
            None => self.add(Risk::DynamicRegex, span),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `analyze` and `map` count a file's lines the way `gate`'s size check does: a licence
    /// header or JSDoc does not make a unit bigger.
    #[test]
    fn comment_lines_are_not_lines_of_code() {
        let source = "/**\n * Counts words.\n *\n * @param s the text\n */\n\
                      // a note\n// another\n\
                      export function f(s: string) {\n  return s.length\n}\n";
        assert_eq!(scan("src/f.ts", source).loc, 3);
        assert_eq!(crate::lang::syntax::loc(source, crate::lang::Lang::Ts), 3);
    }

    #[test]
    fn collects_imports_platforms_and_risks() {
        let facts = scan(
            "a.ts",
            "import { readFile } from 'node:fs'\n\
             import type { X } from './types'\n\
             export * from './util.js'\n\
             const re = /(?<=a)b/g\n\
             const dyn = new RegExp(input)\n\
             export function f(s: string) { return s.slice(1) }\n\
             const m = new Map()\n",
        );
        let specifiers: Vec<_> = facts.imports.iter().map(|i| i.specifier.as_str()).collect();
        assert_eq!(specifiers, ["node:fs", "./types", "./util.js"]);
        assert!(facts.imports[1].type_only);
        assert!(facts.platforms.contains(&Platform::Node));
        assert_eq!(facts.risks[&Risk::RegexSyntax], [4]);
        assert_eq!(facts.risks[&Risk::DynamicRegex], [5]);
        assert_eq!(facts.risks[&Risk::StringOffsets], [6]);
        assert_eq!(facts.risks[&Risk::OrderedCollections], [7]);
        assert_eq!(facts.parse_errors, 0);
    }

    #[test]
    fn flags_runtime_apis_a_port_must_reproduce() {
        let facts = scan(
            "t.ts",
            "const seg = new Intl.Segmenter('und', { granularity: 'word' })\n\
             export const same = (a: string, b: string) => a.localeCompare(b) === 0\n\
             export const nfc = (s: string) => s.normalize('NFC')\n\
             import * as path from 'node:path'\n\
             export const p = (s: string) => path.normalize(s)\n\
             export const ms = (s: string) => Date.parse(s)\n\
             export const d = (s: string) => new Date(s)\n\
             export const epoch = () => new Date(0)\n\
             export const before = () => new Date(-1)\n\
             export const host = (u: string) => new URL(u).host\n\
             export const b = (s: string) => atob(s)\n\
             export const t = (b: Uint8Array) => new TextDecoder().decode(b)\n\
             export const price = (n: number) => n.toLocaleString('de-DE')\n\
             export const day = (d: Date) => d.toLocaleDateString('en-US')\n\
             export const hour = (d: Date) => d.toLocaleTimeString()\n",
        );
        assert_eq!(facts.risks[&Risk::Intl], [1, 2, 3, 13, 14, 15]);
        assert_eq!(facts.risks[&Risk::DateParsing], [6, 7]);
        assert_eq!(facts.risks[&Risk::WebApis], [10, 11, 12]);
    }

    #[test]
    fn flags_rounding_and_ascii_case_folds() {
        let facts = scan(
            "ms.ts",
            "const re = /^(\\d+) *(secs?|ms)$/i\n\
             export const r = (x: number) => Math.round(x)\n\
             export const f = (x: number) => x.toFixed(2)\n\
             export const i = (s: string) => Number.parseInt(s, 10)\n\
             export const p = (s: string) => Number.parseFloat(s)\n\
             export const inv = (x: number) => ~x\n\
             export function mask(x: number) { x &= 0xff; x >>>= 1; return x }\n",
        );
        assert_eq!(facts.risks[&Risk::RegexSyntax], [1]);
        assert_eq!(facts.risks[&Risk::NumberSemantics], [2, 3, 4, 5, 6, 7, 7]);
    }

    /// One tiny file per trap: silence is a decision, so each trap must raise its risk.
    #[test]
    fn the_common_js_traps_each_raise_a_risk() {
        let traps: &[(&str, Risk)] = &[
            (
                "export const a = (s: string) => /^\\d+$/.test(s)",
                Risk::RegexSyntax,
            ),
            (
                "export const a = (s: string) => s.split(/\\s+/)",
                Risk::RegexSyntax,
            ),
            (
                "export const a = (s: string) => s.replace(/\\bfoo\\b/g, '')",
                Risk::RegexSyntax,
            ),
            (
                "export const a = (xs: number[]) => xs.sort()",
                Risk::OrderedCollections,
            ),
            (
                "export const a = (s: string) => s.split('')",
                Risk::StringOffsets,
            ),
            (
                "export const a = (x: any, y: any) => x == y",
                Risk::DynamicTyping,
            ),
            (
                "export const a = (d: Date) => d.getDay()",
                Risk::DateParsing,
            ),
            (
                "export const a = (y: number) => new Date(y, 1, 2)",
                Risk::DateParsing,
            ),
            (
                "export const a = (x: number) => Math.sin(x) + Math.pow(x, 0.3)",
                Risk::NumberSemantics,
            ),
            (
                "export const a = (n: number) => n.toString(2)",
                Risk::NumberSemantics,
            ),
            (
                "export const a = (n: number) => n.toPrecision(3)",
                Risk::NumberSemantics,
            ),
            ("export const a = () => process.env.HOME", Risk::SharedState),
            ("export const a = () => os.homedir()", Risk::SharedState),
            ("export const a = () => os.tmpdir()", Risk::SharedState),
            ("export const a = () => process.cwd()", Risk::SharedState),
            ("export const a = () => process.pid", Risk::SharedState),
            ("export const a = () => process.ppid", Risk::SharedState),
            (
                "export const a = (n: number) => os.cpus().length * n",
                Risk::SharedState,
            ),
            (
                "export const a = (n: number) => os.availableParallelism() + n",
                Risk::SharedState,
            ),
            (
                "export const a = () => process.hrtime()",
                Risk::ClockAndRandom,
            ),
            (
                "export const a = () => process.hrtime.bigint()",
                Risk::ClockAndRandom,
            ),
            (
                "export const a = () => process.uptime()",
                Risk::ClockAndRandom,
            ),
            (
                "export const a = () => crypto.randomInt(6)",
                Risk::ClockAndRandom,
            ),
            (
                "export const a = () => crypto.randomBytes(4)",
                Risk::ClockAndRandom,
            ),
            (
                "let counter = 0\nexport const a = () => ++counter",
                Risk::SharedState,
            ),
            (
                "let total = 0\nexport function add(n: number) { total += n; return total }",
                Risk::SharedState,
            ),
        ];
        for (code, risk) in traps {
            let facts = scan("t.ts", code);
            assert!(facts.risks.contains_key(risk), "{code}: {:?}", facts.risks);
        }
        // Not traps: a comparator, strict equality, a constant.
        for code in [
            "export const a = (xs: number[]) => xs.sort((p, q) => p - q)",
            "export const a = (x: number, y: number) => x === y",
            "const k = 1\nexport const a = () => k",
            "export const a = (n: number) => n.toString()",
        ] {
            assert!(scan("t.ts", code).risks.is_empty(), "{code}");
        }
    }

    fn decoded(source: &str) -> Vec<(String, String, String, u32)> {
        scan("t.ts", source)
            .decoded
            .into_iter()
            .map(|d| (d.function, d.param, d.call, d.line))
            .collect()
    }

    /// The #679 shape: a date inside JSON inside base64url.
    #[test]
    fn a_parameter_decoded_inside_is_named_with_the_call() {
        let source = "export function payloadDate(raw: string): string | null {\n  \
                      try {\n    \
                      const at = JSON.parse(Buffer.from(raw, \"base64url\").toString(\"utf8\")).at;\n    \
                      const ms = Date.parse(at);\n    \
                      return Number.isFinite(ms) ? new Date(ms).toISOString() : null;\n  \
                      } catch { return null; }\n}\n";
        assert_eq!(
            decoded(source),
            [(
                "payloadDate".into(),
                "raw".into(),
                "JSON.parse(Buffer.from(raw, \"base64url\").toString(\"utf8\"))".into(),
                3
            )]
        );
        assert_eq!(
            decoded("export const f = (raw: string) => JSON.parse(atob(raw))\n"),
            [("f".into(), "raw".into(), "JSON.parse(atob(raw))".into(), 1)]
        );
    }

    #[test]
    fn each_decoder_counts_directly_and_through_one_local() {
        for (code, call) in [
            ("JSON.parse(s)", "JSON.parse(s)"),
            ("atob(s)", "atob(s)"),
            ("Buffer.from(s, 'base64')", "Buffer.from(s, 'base64')"),
            ("Buffer.from(s, 'hex')", "Buffer.from(s, 'hex')"),
            ("decodeURIComponent(s)", "decodeURIComponent(s)"),
            ("new URLSearchParams(s)", "new URLSearchParams(s)"),
        ] {
            let direct = format!("export function f(s: string) {{ return {code} }}");
            assert_eq!(
                decoded(&direct),
                [("f".into(), "s".into(), call.into(), 1)],
                "{direct}"
            );
            let local = format!(
                "export function f(raw: string) {{\n  const s = raw.trim()\n  return {code}\n}}"
            );
            assert_eq!(
                decoded(&local),
                [("f".into(), "raw".into(), call.into(), 3)],
                "{local}"
            );
        }
        // Exported through a list, under another name.
        assert_eq!(
            decoded(
                "function g(q: string) { return new URLSearchParams(q).get('a') }\nexport { g as query }"
            ),
            [(
                "query".into(),
                "q".into(),
                "new URLSearchParams(q)".into(),
                1
            )]
        );
    }

    #[test]
    fn building_json_or_decoding_something_else_is_not_a_decoded_parameter() {
        for code in [
            // Only builds JSON.
            "export function f(o: object) { return JSON.stringify(o) }",
            "export const f = (s: string) => JSON.stringify({ s })",
            // Encodes the string as UTF-8 bytes.
            "export function f(s: string) { return Buffer.from(s, 'utf8') }",
            "export function f(s: string) { return Buffer.from(s) }",
            // Decodes a constant, not the parameter.
            "export function f(s: string) { return JSON.parse('{}') }",
            // Not exported.
            "function f(s: string) { return JSON.parse(s) }",
            // Two locals away.
            "export function f(raw: string) { const a = raw.trim(); const b = a + '}'; return JSON.parse(b) }",
        ] {
            assert!(decoded(code).is_empty(), "{code}: {:?}", decoded(code));
        }
    }

    #[test]
    fn a_subpath_names_the_same_builtin() {
        // A Node subpath is the same module, and every builtin counts, not the ones a fixture
        // happened to import.
        for spec in [
            "stream/web",
            "util/types",
            "dns/promises",
            "fs/promises",
            "node:fs/promises",
            "tls",
            "http2",
            "querystring",
            "string_decoder",
            "wasi",
        ] {
            assert_eq!(platform_of(spec), Some(Platform::Node), "{spec}");
        }
        // A subpath of a third-party or UI package stays what its root says it is.
        assert_eq!(platform_of("react/jsx-runtime"), None);
        assert_eq!(platform_of("@scope/pkg/sub"), None);
        assert_eq!(platform_of("path-to-regexp"), None);
        assert_eq!(platform_of("left-pad"), None);
        assert_eq!(platform_of("vscode"), Some(Platform::Editor));
        assert_eq!(platform_of("svelte/store"), None);
    }
}
