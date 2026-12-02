//! The object of the arguments parsed by yargs (`argv`) when yargs is not strict: it also holds
//! the flags nobody declared, so every read must match a declared option or positional.
//!
//! The object is followed like `process` in `leaks`: `yargs(...).argv`, `.parse()`,
//! `.parseSync()`, `.parseAsync()`, the variables that hold one, and the first parameter of the
//! handlers (`.command(..., handler)`, `.middleware(fn)`, `.check(fn)`). A read `argv.x`,
//! `argv["x"]`, `"x" in argv` or `const { x } = argv` of an undeclared name is a Flag site;
//! any other form (argument of a function, spread, computed access, rest, return...) is one
//! too, because what is read from it is not seen. `.strict()` or `.strictOptions()` set on
//! the parser the object comes from (same chain, same variable, or the command's builder)
//! makes yargs refuse undeclared flags: nothing is then to report for that object.

use std::collections::{HashMap, HashSet};

use oxc_ast::AstKind;
use oxc_ast::ast::{
    AssignmentExpression, AssignmentOperator, AssignmentTarget, BinaryOperator, BindingPattern,
    CallExpression, Expression, LogicalOperator, ObjectPattern, Program, TSTypeAnnotation,
    VariableDeclarator,
};
use oxc_ast_visit::{Visit, walk};
use oxc_span::{GetSpan, Span};

use super::cli::{literal_false, root_expr};
use super::syntax::{
    arg_object, arg_text, as_call, as_member, ident, is_function, key_name, method, object_of,
    prop, receiver, text, texts,
};
use super::{Collector, MAX_DEPTH};
use crate::obligations::Family;

const LEAK: &str = "the parsed arguments object is passed on or taken apart while the parser accepts undeclared flags, so the flags read from it cannot be checked";

/// The keys yargs always puts in the object (positionals, script name, after `--`) and the
/// options it adds by itself.
const YARGS_KEYS: &[&str] = &["_", "$0", "--", "help", "version"];

/// The methods that return the parsed object.
const RESULT_METHODS: &[&str] = &["parse", "parseSync", "parseAsync"];

/// The name as yargs stores it: without dashes or brackets, in camelCase (`dry-run` and
/// `dryRun` stand for the same option).
fn canonical(name: &str) -> String {
    let bare = name
        .trim_start_matches('-')
        .trim_start_matches(['<', '['])
        .trim_end_matches([']', '>'])
        .trim_end_matches('.');
    let mut out = String::with_capacity(bare.len());
    let mut upper = false;
    for ch in bare.chars() {
        if ch == '-' && !out.is_empty() {
            upper = true;
        } else if upper {
            out.extend(ch.to_uppercase());
            upper = false;
        } else {
            out.push(ch);
        }
    }
    out
}

/// The function a handler receives: `.command(cmd, desc, builder, handler)`,
/// `.command({ handler })`, `.middleware(fn)`, `.check(fn)`.
fn handler<'e, 'a>(call: &'e CallExpression<'a>) -> Option<&'e Expression<'a>> {
    let first = call.arguments.first()?.as_expression()?;
    let found = match method(call).as_deref()? {
        "command" => match object_of(first) {
            Some(object) => prop(object, "handler"),
            None => call.arguments.get(3).and_then(|a| a.as_expression()),
        },
        "middleware" | "check" => Some(first),
        _ => None,
    };
    found.filter(|e| is_function(e))
}

/// The first parameter of a function (its default value removed).
fn first_param<'e, 'a>(function: &'e Expression<'a>) -> Option<&'e BindingPattern<'a>> {
    let params = match function.get_inner_expression() {
        Expression::ArrowFunctionExpression(f) => &f.params,
        Expression::FunctionExpression(f) => &f.params,
        _ => return None,
    };
    let pattern = &params.items.first()?.pattern;
    Some(match pattern {
        BindingPattern::AssignmentPattern(a) => &a.left,
        other => other,
    })
}

/// The parser an object comes from: the call that created it (`yargs(...)`), the imported
/// module used as a singleton (`yargs.argv`), a variable of unknown origin (a parameter), or
/// a command (for a `.strict()` set in its options builder).
#[derive(Clone, PartialEq, Eq, Hash)]
enum Key {
    Factory(u32),
    Singleton,
    Var(String),
    /// The end of the `.command(...)` call: the calls of a chain all start at the same place.
    Command(u32),
    /// Unknown: never strict.
    Unknown,
}

/// The possible origins of a parsed object; each is a set of parsers of which one strict one
/// is enough (the command and its program). The object is strict only if every origin is.
type Origins = Vec<Vec<Key>>;

/// What is known about the file's parsers: the parser of each variable, and those that
/// `.strict()` is set on.
#[derive(Default)]
struct Parsers {
    var_keys: HashMap<String, Key>,
    strict: HashSet<Key>,
}

impl Parsers {
    /// The parser at the foot of the chain `expr`.
    fn key_of(&self, c: &Collector, expr: &Expression<'_>) -> Key {
        let mut current = expr.get_inner_expression();
        for _ in 0..MAX_DEPTH {
            if let Expression::AwaitExpression(a) = current {
                current = a.argument.get_inner_expression();
                continue;
            }
            if let Some(name) = ident(current) {
                if c.bindings.is_ambiguous(name) {
                    return Key::Unknown;
                }
                if let Some(key) = self.var_keys.get(name) {
                    return key.clone();
                }
                if c.imports.package_for(name) == Some("yargs") {
                    return Key::Singleton;
                }
                return Key::Var(name.to_string());
            }
            if let Some(call) = as_call(current) {
                match receiver(call) {
                    Some(next) if method(call).is_some() => current = next.get_inner_expression(),
                    _ => return Key::Factory(call.span.start),
                }
                continue;
            }
            match as_member(current) {
                Some(member) => current = member.object().get_inner_expression(),
                None => return Key::Unknown,
            }
        }
        Key::Unknown
    }

    /// Does the object refuse undeclared flags, whatever its origin?
    fn is_strict(&self, origins: &Origins) -> bool {
        !origins.is_empty()
            && origins.iter().all(|set| {
                set.iter()
                    .any(|k| *k != Key::Unknown && self.strict.contains(k))
            })
    }

    /// The origins of the object passed to a handler: the command and the program for
    /// `.command`, the program for `.middleware` and `.check`.
    fn handler_origins(&self, c: &Collector, call: &CallExpression<'_>) -> Origins {
        let program = receiver(call).map_or(Key::Unknown, |r| self.key_of(c, r));
        if method(call).as_deref() == Some("command") {
            vec![vec![Key::Command(call.span.end), program]]
        } else {
            vec![vec![program]]
        }
    }

    /// The origins of the parsed object that `expr` returns (`None` if it is not one): a
    /// variable that holds it, `<parser>.argv` or `<parser>.parse()` (through parentheses,
    /// type assertions and `await`).
    fn result(
        &self,
        c: &Collector,
        vars: &HashMap<String, Origins>,
        expr: &Expression<'_>,
    ) -> Option<Origins> {
        let mut inner = expr.get_inner_expression();
        for _ in 0..MAX_DEPTH {
            match inner {
                Expression::AwaitExpression(a) => inner = a.argument.get_inner_expression(),
                _ => break,
            }
        }
        if let Some(name) = ident(inner) {
            return vars.get(name).cloned();
        }
        match inner {
            Expression::StaticMemberExpression(m)
                if m.property.name.as_str() == "argv" && c.parser_root(&m.object, 0) =>
            {
                Some(vec![vec![self.key_of(c, &m.object)]])
            }
            Expression::CallExpression(call) if is_result_call(c, call) => {
                let r = receiver(call)?;
                Some(vec![vec![self.key_of(c, r)]])
            }
            _ => None,
        }
    }
}

/// Reads the sites of yargs' parsed object.
pub(super) fn find(collector: &mut Collector, program: &Program<'_>) {
    if !collector.yargs_active() {
        return;
    }
    let mut pre = Prepass {
        c: collector,
        parsers: Parsers::default(),
        vars: HashMap::new(),
        aliases: Vec::new(),
    };
    // An alias of an alias can be declared before it: read again until nothing changes.
    for _ in 0..4 {
        let before = pre.size();
        pre.aliases.clear();
        pre.visit_program(program);
        if pre.size() == before {
            break;
        }
    }
    let (vars, aliases, parsers) = (pre.vars, pre.aliases, pre.parsers);
    let declared = declared(collector, &aliases);
    let mut finder = Finder {
        c: collector,
        vars,
        parsers,
        declared,
        handlers: HashMap::new(),
        scopes: Vec::new(),
        parents: Vec::new(),
    };
    finder.visit_program(program);
}

/// The declared names (options, aliases, positionals), in their canonical form.
fn declared(c: &Collector, aliases: &[Vec<String>]) -> HashSet<String> {
    let mut names: HashSet<String> = YARGS_KEYS.iter().map(|k| (*k).to_string()).collect();
    for found in c.out.found.iter().filter(|f| f.family == Family::Flag) {
        names.insert(canonical(&found.name));
        let detail = found.detail.as_deref().unwrap_or_default();
        for token in detail.split(' ').filter(|t| t.starts_with('-')) {
            names.insert(canonical(token));
        }
    }
    // `.alias("p", "port")`: a group of which one name is declared is declared as a whole.
    for group in aliases {
        if group.iter().any(|n| names.contains(&canonical(n))) {
            names.extend(group.iter().map(|n| canonical(n)));
        }
    }
    names
}

/// Before the visit: the variables that hold the object, the aliases, the strict parsers.
struct Prepass<'c> {
    c: &'c Collector,
    parsers: Parsers,
    vars: HashMap<String, Origins>,
    aliases: Vec<Vec<String>>,
}

/// Looks for `.strict()` set on the parameter `param` of an options builder.
struct StrictScan<'p> {
    param: &'p str,
    found: bool,
}

impl<'a> Visit<'a> for StrictScan<'_> {
    fn visit_call_expression(&mut self, it: &CallExpression<'a>) {
        if is_strict_call(it)
            && receiver(it).is_some_and(|r| ident(root_expr(r)) == Some(self.param))
        {
            self.found = true;
        }
        walk::walk_call_expression(self, it);
    }
}

/// `.strict()` or `.strictOptions()`, without `false`.
fn is_strict_call(call: &CallExpression<'_>) -> bool {
    matches!(method(call).as_deref(), Some("strict" | "strictOptions")) && !literal_false(call)
}

impl Prepass<'_> {
    fn size(&self) -> usize {
        self.vars.values().map(Vec::len).sum::<usize>()
            + self.parsers.var_keys.len()
            + self.parsers.strict.len()
    }

    fn bind(&mut self, pattern: &BindingPattern<'_>, origins: Origins) {
        if let BindingPattern::BindingIdentifier(id) = pattern {
            self.bind_name(id.name.as_str(), origins);
        }
    }

    fn bind_name(&mut self, name: &str, origins: Origins) {
        let known = self.vars.entry(name.to_string()).or_default();
        for set in origins {
            if !known.contains(&set) {
                known.push(set);
            }
        }
    }

    /// `.command(name, desc, (y) => y.strict(), ...)`: the command is strict.
    fn strict_builder(&mut self, call: &CallExpression<'_>) {
        if method(call).as_deref() != Some("command") {
            return;
        }
        let first = call.arguments.first().and_then(|a| a.as_expression());
        let builder = match first.and_then(object_of) {
            Some(object) => prop(object, "builder"),
            None => call.arguments.get(2).and_then(|a| a.as_expression()),
        };
        let Some(builder) = builder.filter(|b| is_function(b)) else {
            return;
        };
        let Some(BindingPattern::BindingIdentifier(param)) = first_param(builder) else {
            return;
        };
        let mut scan = StrictScan {
            param: param.name.as_str(),
            found: false,
        };
        scan.visit_expression(builder);
        if scan.found {
            self.parsers.strict.insert(Key::Command(call.span.end));
        }
    }

    fn alias_call(&mut self, call: &CallExpression<'_>) {
        let Some(first) = call.arguments.first() else {
            return;
        };
        if let Some(object) = arg_object(first) {
            for property in &object.properties {
                if let oxc_ast::ast::ObjectPropertyKind::ObjectProperty(p) = property
                    && let (Some(key), Some(values)) = (key_name(&p.key), texts(&p.value))
                {
                    self.aliases
                        .push(std::iter::once(key).chain(values).collect());
                }
            }
            return;
        }
        let second = call.arguments.get(1).and_then(|a| a.as_expression());
        if let (Some(key), Some(values)) = (arg_text(first), second.and_then(texts)) {
            self.aliases
                .push(std::iter::once(key).chain(values).collect());
        }
    }
}

fn is_result_call(c: &Collector, call: &CallExpression<'_>) -> bool {
    method(call).is_some_and(|m| RESULT_METHODS.contains(&m.as_str()))
        && receiver(call).is_some_and(|r| c.parser_root(r, 0))
}

impl<'a> Visit<'a> for Prepass<'_> {
    fn visit_call_expression(&mut self, it: &CallExpression<'a>) {
        // On the parser only: zod's `.strict()` is not yargs'. A `.strict()` whose parser is
        // unknown makes nothing strict.
        if is_strict_call(it)
            && let Some(r) = receiver(it).filter(|r| self.c.parser_root(r, 0))
        {
            let key = self.parsers.key_of(self.c, r);
            if key != Key::Unknown {
                self.parsers.strict.insert(key);
            }
        }
        if method(it).as_deref() == Some("alias") {
            self.alias_call(it);
        }
        self.strict_builder(it);
        if let Some(param) = handler(it).and_then(first_param) {
            let origins = self.parsers.handler_origins(self.c, it);
            self.bind(param, origins);
        }
        walk::walk_call_expression(self, it);
    }

    fn visit_variable_declarator(&mut self, it: &VariableDeclarator<'a>) {
        if let (BindingPattern::BindingIdentifier(id), Some(init)) = (&it.id, &it.init)
            && self.c.parser_root(init, 0)
        {
            let key = self.parsers.key_of(self.c, init);
            self.parsers
                .var_keys
                .insert(id.name.as_str().to_string(), key);
        }
        let origins = it
            .init
            .as_ref()
            .and_then(|e| self.parsers.result(self.c, &self.vars, e));
        if let Some(origins) = origins {
            self.bind(&it.id, origins);
        }
        walk::walk_variable_declarator(self, it);
    }

    fn visit_assignment_expression(&mut self, it: &AssignmentExpression<'a>) {
        if let (AssignmentOperator::Assign, AssignmentTarget::AssignmentTargetIdentifier(id)) =
            (it.operator, &it.left)
            && let Some(origins) = self.parsers.result(self.c, &self.vars, &it.right)
        {
            self.bind_name(id.name.as_str(), origins);
        }
        walk::walk_assignment_expression(self, it);
    }
}

struct Finder<'a, 'c> {
    c: &'c mut Collector,
    vars: HashMap<String, Origins>,
    parsers: Parsers,
    declared: HashSet<String>,
    /// The handlers seen in a call, not yet opened: start of the function → name of its
    /// parameter and origins of the object it receives.
    handlers: HashMap<u32, (String, Origins)>,
    /// The open handlers: their parameter stands for their command's object, more precisely
    /// than the union of all parameters of the same name.
    scopes: Vec<(u32, String, Origins)>,
    /// The open nodes, from the program to the parent of the current node.
    parents: Vec<AstKind<'a>>,
}

impl<'a> Visit<'a> for Finder<'a, '_> {
    fn enter_node(&mut self, kind: AstKind<'a>) {
        self.check(kind);
        self.parents.push(kind);
    }

    fn leave_node(&mut self, kind: AstKind<'a>) {
        self.parents.pop();
        let function = matches!(
            kind,
            AstKind::ArrowFunctionExpression(_) | AstKind::Function(_)
        );
        if function && self.scopes.last().is_some_and(|s| s.0 == kind.span().start) {
            self.scopes.pop();
        }
    }

    fn visit_ts_type_annotation(&mut self, _it: &TSTypeAnnotation<'a>) {}
}

impl<'a> Finder<'a, '_> {
    /// The origins of the object a name holds: the parameter of the nearest open handler,
    /// otherwise all the bindings of the name.
    fn origins_of(&self, name: &str) -> Option<&Origins> {
        self.scopes
            .iter()
            .rev()
            .find(|s| s.1 == name)
            .map(|s| &s.2)
            .or_else(|| self.vars.get(name))
    }

    fn check(&mut self, kind: AstKind<'a>) {
        match kind {
            AstKind::ArrowFunctionExpression(_) | AstKind::Function(_) => {
                let start = kind.span().start;
                if let Some((name, origins)) = self.handlers.remove(&start) {
                    self.scopes.push((start, name, origins));
                }
            }
            AstKind::IdentifierReference(id) => {
                let strict = match self.origins_of(id.name.as_str()) {
                    Some(origins) => self.parsers.is_strict(origins),
                    None => true,
                };
                if !strict {
                    self.result_use(id.span);
                }
            }
            AstKind::StaticMemberExpression(m)
                if m.property.name.as_str() == "argv" && self.c.parser_root(&m.object, 0) =>
            {
                let origins = vec![vec![self.parsers.key_of(self.c, &m.object)]];
                if !self.parsers.is_strict(&origins) {
                    self.result_use(m.span);
                }
            }
            AstKind::CallExpression(call) => {
                if let Some(r) = receiver(call).filter(|_| is_result_call(self.c, call)) {
                    let origins = vec![vec![self.parsers.key_of(self.c, r)]];
                    if !self.parsers.is_strict(&origins) {
                        self.result_use(call.span);
                    }
                }
                let Some(function) = handler(call) else {
                    return;
                };
                let origins = self.parsers.handler_origins(self.c, call);
                let strict = self.parsers.is_strict(&origins);
                let param = first_param(function);
                match param {
                    Some(BindingPattern::ObjectPattern(object)) if !strict => {
                        self.pattern(object);
                    }
                    Some(BindingPattern::BindingIdentifier(id)) => {
                        let start = function.get_inner_expression().span().start;
                        self.handlers
                            .insert(start, (id.name.as_str().to_string(), origins));
                    }
                    // Without a parameter, the handler does not receive the object; when strict,
                    // every name it reads is declared.
                    None => {}
                    Some(_) if strict => {}
                    // `([a]) =>`: a form that is not read.
                    Some(other) => self.leak(other.span()),
                }
            }
            _ => {}
        }
    }

    /// A read of the name `name` on the parsed object.
    fn read(&mut self, name: &str, span: Span) {
        if !self.declared.contains(&canonical(name)) {
            let reason = format!("argv.{name} is read but not declared");
            self.c.unresolved(Family::Flag, span, &reason);
        }
    }

    fn leak(&mut self, span: Span) {
        self.c.unresolved(Family::Flag, span, LEAK);
    }

    /// `const { a, b: c, ...rest } = argv`.
    fn pattern(&mut self, object: &ObjectPattern<'_>) {
        for property in &object.properties {
            match key_name(&property.key) {
                Some(name) if !property.computed => self.read(&name, property.span),
                _ => self.leak(property.span),
            }
        }
        if let Some(rest) = &object.rest {
            self.leak(rest.span);
        }
    }

    /// The object is at `span`: go up to the parent that decides what is done with it.
    fn result_use(&mut self, span: Span) {
        let mut child = span;
        let parents: Vec<AstKind<'a>> =
            self.parents.iter().rev().take(MAX_DEPTH).copied().collect();
        for parent in parents {
            match parent {
                AstKind::ParenthesizedExpression(_)
                | AstKind::TSAsExpression(_)
                | AstKind::TSSatisfiesExpression(_)
                | AstKind::TSNonNullExpression(_)
                | AstKind::TSTypeAssertion(_)
                | AstKind::ChainExpression(_)
                | AstKind::AwaitExpression(_) => child = parent.span(),
                AstKind::StaticMemberExpression(m) => {
                    if m.object.span() == child {
                        self.read(m.property.name.as_str(), m.span);
                    }
                    return;
                }
                AstKind::ComputedMemberExpression(m) => {
                    let key = m.static_property_name();
                    match key.as_ref().and_then(|k| k.as_str()) {
                        Some(name) if m.object.span() == child => self.read(name, m.span),
                        _ => self.leak(m.span),
                    }
                    return;
                }
                AstKind::VariableDeclarator(d) => {
                    if d.init.as_ref().is_some_and(|e| e.span() == child) {
                        match &d.id {
                            BindingPattern::BindingIdentifier(_) => {}
                            BindingPattern::ObjectPattern(object) => self.pattern(object),
                            other => self.leak(other.span()),
                        }
                    }
                    return;
                }
                AstKind::AssignmentExpression(a) => {
                    let alias = matches!(a.left, AssignmentTarget::AssignmentTargetIdentifier(_));
                    if a.right.span() == child && !alias {
                        self.leak(a.span);
                    }
                    return;
                }
                AstKind::BinaryExpression(b) => {
                    if b.operator == BinaryOperator::In && b.right.span() == child {
                        match text(&b.left) {
                            Some(name) => self.read(&name, b.span),
                            None => self.leak(b.span),
                        }
                    }
                    return;
                }
                AstKind::CallExpression(call) => {
                    if call.callee.span() != child {
                        self.leak(call.span);
                    }
                    return;
                }
                AstKind::UnaryExpression(_)
                | AstKind::IfStatement(_)
                | AstKind::WhileStatement(_)
                | AstKind::DoWhileStatement(_)
                | AstKind::ExpressionStatement(_) => return,
                AstKind::LogicalExpression(l) => {
                    if !(l.operator == LogicalOperator::And && l.left.span() == child) {
                        self.leak(l.span);
                    }
                    return;
                }
                AstKind::ConditionalExpression(c) => {
                    if c.test.span() != child {
                        self.leak(c.span);
                    }
                    return;
                }
                AstKind::SequenceExpression(s) => {
                    if s.expressions.last().is_some_and(|e| e.span() == child) {
                        self.leak(s.span);
                    }
                    return;
                }
                other => {
                    self.leak(other.span());
                    return;
                }
            }
        }
    }
}
