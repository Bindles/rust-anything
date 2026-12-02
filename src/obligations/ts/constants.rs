//! What the file binds once and for all, read before the visit: text constants
//! (`const API_PREFIX = "/api/v1"`), function and class names, and routing methods detached
//! from their object (`const get = app.get.bind(app)`, `const { get } = app`).
//!
//! Read ahead, because a function written above the constant uses it too. A name bound more
//! than once is never resolved here: the caller checks `Bindings::is_ambiguous`.

use std::collections::{HashMap, HashSet};

use oxc_ast::ast::{
    BinaryOperator, BindingPattern, Class, Expression, Function, Program, VariableDeclaration,
    VariableDeclarationKind,
};
use oxc_ast_visit::{Visit, walk};

use super::MAX_DEPTH;
use super::syntax::{as_call, as_member, ident, key_name, member_name, method, text};

/// A method of an object detached from it: `get` in `const get = app.get.bind(app)`.
#[derive(Clone, Debug)]
pub(super) struct Detached {
    /// The method name (`get`, `post`, `route`...).
    pub method: String,
    /// The variable it comes from (`app`), if it is a plain name.
    pub object: Option<String>,
    /// The arguments bound ahead by `bind` after `this`: the path at most. `Some(None)`: a
    /// bound argument that is not a literal.
    pub bound_path: Option<Option<String>>,
}

#[derive(Default)]
pub(super) struct Constants {
    /// `const NAME = "text"` (`Some`), or a computed text (`None`: template with expressions,
    /// concatenation, `let`/`var` initialized with a text, which can change).
    strings: HashMap<String, Option<String>>,
    /// The declared functions and classes (`function f`, `class C`, `const f = () => {}`).
    functions: HashSet<String>,
    /// The detached methods, by variable name.
    detached: HashMap<String, Detached>,
    /// The starts of the `x.m.bind(...)` calls that initialize a variable read here.
    bind_spans: HashSet<u32>,
    /// `const doc = app.route("/doc")`: the path (`None` if it is not a literal) whose verbs
    /// called on the variable declare the route.
    route_vars: HashMap<String, Option<String>>,
}

impl Constants {
    pub(super) fn read(program: &Program<'_>) -> Self {
        let mut reader = Self::default();
        reader.visit_program(program);
        reader
    }

    /// The text of a constant: `Some(Some(t))` literal, `Some(None)` computed, `None` if the
    /// name holds no known text.
    pub(super) fn string(&self, name: &str) -> Option<Option<&str>> {
        self.strings.get(name).map(Option::as_deref)
    }

    pub(super) fn is_function(&self, name: &str) -> bool {
        self.functions.contains(name)
    }

    pub(super) fn detached(&self, name: &str) -> Option<&Detached> {
        self.detached.get(name)
    }

    /// Does the `bind` call that starts at `start` initialize a tracked variable?
    pub(super) fn is_tracked_bind(&self, start: u32) -> bool {
        self.bind_spans.contains(&start)
    }

    /// The path of a variable that holds `app.route(path)`: `Some(None)` if it is computed.
    pub(super) fn route_var(&self, name: &str) -> Option<Option<&str>> {
        self.route_vars.get(name).map(Option::as_deref)
    }

    fn declare(
        &mut self,
        kind: VariableDeclarationKind,
        pattern: &BindingPattern<'_>,
        init: &Expression<'_>,
    ) {
        match pattern {
            BindingPattern::BindingIdentifier(id) => {
                let name = id.name.as_str().to_string();
                let inner = init.get_inner_expression();
                if matches!(
                    inner,
                    Expression::ArrowFunctionExpression(_)
                        | Expression::FunctionExpression(_)
                        | Expression::ClassExpression(_)
                ) {
                    self.functions.insert(name.clone());
                }
                if let Some(value) = text_value(init) {
                    let fixed = kind == VariableDeclarationKind::Const;
                    self.strings.insert(name.clone(), value.filter(|_| fixed));
                }
                if let Some(path) = super::routes::chain_route_arg(init) {
                    let path = path.as_expression().and_then(text);
                    self.route_vars.insert(name.clone(), path);
                }
                if let Some(detached) = self.detach(init) {
                    self.detached.insert(name, detached);
                }
            }
            // `const { get, post: p } = app`: each method taken from the object.
            BindingPattern::ObjectPattern(object) => {
                let Some(source) = ident(init) else { return };
                for p in &object.properties {
                    if let (Some(key), Some(local)) =
                        (key_name(&p.key), p.value.get_identifier_name())
                    {
                        self.detached.insert(
                            local.as_str().to_string(),
                            Detached {
                                method: key,
                                object: Some(source.to_string()),
                                bound_path: None,
                            },
                        );
                    }
                }
            }
            _ => {}
        }
    }

    /// `app.get.bind(app, ...)` or `app.get` alone.
    fn detach(&mut self, init: &Expression<'_>) -> Option<Detached> {
        if let Some(call) = as_call(init) {
            if method(call).as_deref() != Some("bind") {
                return None;
            }
            let target = as_member(&call.callee)?.object();
            let member = as_member(target)?;
            self.bind_spans.insert(call.span.start);
            let bound_path = call
                .arguments
                .get(1)
                .map(|a| a.as_expression().and_then(text));
            return Some(Detached {
                method: member_name(member)?,
                object: ident(member.object()).map(str::to_string),
                bound_path,
            });
        }
        let member = as_member(init)?;
        Some(Detached {
            method: member_name(member)?,
            object: Some(ident(member.object())?.to_string()),
            bound_path: None,
        })
    }
}

/// A text: `Some(Some(t))` literal, `Some(None)` template with expressions or concatenation.
fn text_value(expr: &Expression<'_>) -> Option<Option<String>> {
    if let Some(t) = text(expr) {
        return Some(Some(t));
    }
    is_text(expr, 0).then_some(None)
}

/// Does the expression return a text (template, or concatenation with a text on one side)?
/// Beyond the depth bound, the answer is yes: a computed text is a site, never a silence.
fn is_text(expr: &Expression<'_>, depth: usize) -> bool {
    if depth > MAX_DEPTH {
        return true;
    }
    match expr.get_inner_expression() {
        Expression::StringLiteral(_) | Expression::TemplateLiteral(_) => true,
        Expression::BinaryExpression(b) if b.operator == BinaryOperator::Addition => {
            is_text(&b.left, depth + 1) || is_text(&b.right, depth + 1)
        }
        _ => false,
    }
}

impl<'a> Visit<'a> for Constants {
    fn visit_variable_declaration(&mut self, it: &VariableDeclaration<'a>) {
        for d in &it.declarations {
            if let Some(init) = &d.init {
                self.declare(it.kind, &d.id, init);
            }
        }
        walk::walk_variable_declaration(self, it);
    }

    fn visit_function(&mut self, it: &Function<'a>, flags: oxc_syntax::scope::ScopeFlags) {
        if let Some(id) = &it.id {
            self.functions.insert(id.name.as_str().to_string());
        }
        walk::walk_function(self, it, flags);
    }

    fn visit_class(&mut self, it: &Class<'a>) {
        if let Some(id) = &it.id {
            self.functions.insert(id.name.as_str().to_string());
        }
        walk::walk_class(self, it);
    }
}
