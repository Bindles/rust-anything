//! HTTP routes: express, koa-router, fastify, hono, tinyhttp, restify, polka, itty-router, hapi;
//! and raw servers (`http.createServer`, `Bun.serve`, `Deno.serve`), which cannot be
//! enumerated.
//!
//! Routes are read only in a file that imports one of these frameworks. A call
//! `x.get("/path", handler)` is a route: a literal first argument starting with `/` or
//! `*` and at least one more argument, which rules out `map.get("/x")` and an HTTP client.

use oxc_ast::ast::ArrayExpressionElement;
use oxc_ast::ast::{
    Argument, ArrayExpression, BinaryExpression, BinaryOperator, CallExpression, Expression,
    NewExpression, ObjectExpression,
};
use oxc_span::Span;

use super::mounts::{Foot, Kit, Mount, Node, Own, Plugin, Role, key};
use super::packages::{KNOWN_INERT, NODE_BUILTINS};
use super::syntax::{
    arg_object, arg_text, as_call, as_member, callee_ident_name, ident, is_function, last_name,
    member_name, method, method_span, object_of, prop, receiver, text, texts,
};
use super::{Collector, ENV_LIBRARIES, FRAMEWORKS, HTTP_MODULES, MAX_DEPTH};
use crate::obligations::Family;
use oxc_ast::ast::VariableDeclarator;
use oxc_ast::ast::{AssignmentExpression, AssignmentOperator, AssignmentTarget, BindingPattern};

const NOT_LITERAL_PATH: &str = "route path is not a string literal";
const RAW_SERVER: &str = "requests are handled by a raw http server; routes cannot be enumerated";

/// Where an object comes from, on which `x.get("/path", h)` is called.
#[derive(Clone, PartialEq, Eq)]
pub(super) enum Origin {
    /// An object of a server framework (`express()`, `new Hono()`, `Router()`...).
    Framework,
    /// An object of an external package that is not a known server framework (HTTP client,
    /// cache...): never a route, but a call shaped like a route on it is a site.
    External(String),
    /// An object known not to be from the framework (`new Map()`, a literal...).
    Other,
    /// Parameter, import of a local file, property `this.x`...
    Unknown,
}

/// What a call `x.verb(path, ...)` is, given the origin of `x`.
enum Receiver {
    Route,
    NotRoute,
    /// Not an obligation: a site if the call is shaped like a route. `external`: the object
    /// comes from a named package, which the registry classifies elsewhere (a package known to
    /// declare nothing, or the unknown package's site); otherwise its origin is unknown.
    Site {
        reason: String,
        external: bool,
    },
}

/// The native classes: constructing one proves the object is not a framework object.
const GLOBAL_CLASSES: &[&str] = &[
    "Map",
    "Set",
    "WeakMap",
    "WeakSet",
    "Array",
    "Object",
    "Headers",
    "URLSearchParams",
    "FormData",
    "Request",
    "Response",
    "Promise",
    "Date",
    "URL",
    "Error",
];

/// The methods that every framework the detector reads declares (express, koa-router, fastify,
/// hono, tinyhttp, restify, polka, itty-router): on an object of unknown origin, they are routes.
const COMMON_VERBS: &[(&str, &str)] = &[
    ("get", "GET"),
    ("post", "POST"),
    ("put", "PUT"),
    ("patch", "PATCH"),
    ("delete", "DELETE"),
    ("del", "DELETE"),
    ("head", "HEAD"),
    ("options", "OPTIONS"),
    ("all", "ALL"),
];

/// The other routing methods. Express (`app.METHOD`, `router.METHOD`, `route.METHOD`),
/// koa-router and tinyhttp define one per entry of Node's `http.METHODS`, in lowercase
/// (Node 24: ACL ... UNSUBSCRIBE, read from `require("http").METHODS`); tinyhttp adds `pri`,
/// hono `query`, polka `connect` and `trace`, restify writes `opts` for OPTIONS (and `del`).
/// These names are used elsewhere too (`fs.copy`, `lock`, `search`): they make a route only on
/// a framework object, and a site on an object of unknown origin.
const OTHER_VERBS: &[(&str, &str)] = &[
    ("opts", "OPTIONS"),
    ("acl", "ACL"),
    ("bind", "BIND"),
    ("checkout", "CHECKOUT"),
    ("connect", "CONNECT"),
    ("copy", "COPY"),
    ("link", "LINK"),
    ("lock", "LOCK"),
    ("m-search", "M-SEARCH"),
    ("merge", "MERGE"),
    ("mkactivity", "MKACTIVITY"),
    ("mkcalendar", "MKCALENDAR"),
    ("mkcol", "MKCOL"),
    ("move", "MOVE"),
    ("notify", "NOTIFY"),
    ("pri", "PRI"),
    ("propfind", "PROPFIND"),
    ("proppatch", "PROPPATCH"),
    ("purge", "PURGE"),
    ("query", "QUERY"),
    ("rebind", "REBIND"),
    ("report", "REPORT"),
    ("search", "SEARCH"),
    ("source", "SOURCE"),
    ("subscribe", "SUBSCRIBE"),
    ("trace", "TRACE"),
    ("unbind", "UNBIND"),
    ("unlink", "UNLINK"),
    ("unlock", "UNLOCK"),
    ("unsubscribe", "UNSUBSCRIBE"),
];

/// The methods of a framework object that take a path without declaring a route
/// (`app.listen("/tmp/app.sock", f)`, hono's `app.request("/x", init)`, fastify's `inject`).
const NOT_ROUTE_METHODS: &[&str] = &[
    "listen", "set", "engine", "render", "request", "inject", "fetch", "url",
];

/// The HTTP method for a call's method name (`get` → `GET`, `del` → `DELETE`), and whether it
/// is common to all the frameworks the detector reads.
pub(super) fn http_verb(name: &str) -> Option<(&'static str, bool)> {
    if let Some((_, verb)) = COMMON_VERBS.iter().find(|(n, _)| *n == name) {
        return Some((verb, true));
    }
    OTHER_VERBS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, verb)| (*verb, false))
}

fn is_route_path(path: &str) -> bool {
    path.starts_with('/') || path.starts_with('*')
}

pub(super) fn prefix_reason(prefix: Option<&str>) -> String {
    match prefix {
        Some(p) => format!(
            "routes are mounted under a prefix \"{p}\"; listed paths under it are relative"
        ),
        None => "routes are mounted under a prefix that is not a string literal; listed paths under it are relative".to_string(),
    }
}

/// What the first argument of `use(x, ...)` is.
enum Prefix {
    /// Not a prefix: a function, a router, a middleware from a package, `"/"`.
    None,
    /// Literal paths (an array gives several).
    Paths(Vec<String>),
    /// May be a path that is not read.
    Computed,
}

impl Prefix {
    fn of_text(text: &str) -> Self {
        // `use("/", r)` prefixes nothing; `use("name", r)` is not a path.
        if text.starts_with('/') && text != "/" {
            Self::Paths(vec![text.to_string()])
        } else {
            Self::None
        }
    }
}

/// The methods that return the object they are called on (or, for koa-router's `routes()`,
/// what mounts it): the foot of a chain for mounts.
const CHAINABLE: &[&str] = &[
    "route",
    "use",
    "register",
    "on",
    "routes",
    "middleware",
    "prefix",
];

/// The path of `app.route("/x")` that a `.get(h).post(h)` chain starts from.
pub(super) fn chain_route_arg<'e, 'a>(recv: &'e Expression<'a>) -> Option<&'e Argument<'a>> {
    let mut current = recv;
    for _ in 0..MAX_DEPTH {
        let call = as_call(current)?;
        match method(call)?.as_str() {
            "route" if call.arguments.len() == 1 => return call.arguments.first(),
            name if http_verb(name).is_some() => current = receiver(call)?,
            _ => return None,
        }
    }
    None
}

/// The foot of a chain of verbs: `doc` in `doc.get(h).post(h)`.
fn chain_foot_name<'a>(recv: &Expression<'a>) -> Option<&'a str> {
    let mut current = recv;
    for _ in 0..MAX_DEPTH {
        if let Some(name) = ident(current) {
            return Some(name);
        }
        let call = as_call(current)?;
        if !method(call)
            .as_deref()
            .is_some_and(|m| http_verb(m).is_some())
        {
            return None;
        }
        current = receiver(call)?;
    }
    None
}

impl Collector {
    /// A route that was read; it is listed only at the end (`emit_routes`), once the mounts of
    /// the file are known.
    fn found_route(&mut self, verb: &str, path: &str, span: Span, handler: Option<String>) {
        let (foot, unknown) = self
            .mounts
            .current
            .clone()
            .unwrap_or((Foot::Unknown, false));
        let line = self.lines.of(span);
        self.mounts.routes.push(super::mounts::Pending {
            verb: verb.to_string(),
            path: path.to_string(),
            line,
            handler,
            foot,
            unknown,
        });
        for name in self.libs.frameworks.clone() {
            self.recognise(Family::Route, name);
        }
    }

    /// The origin of the object an expression stands for.
    pub(super) fn origin(&self, expr: &Expression<'_>, depth: usize) -> Origin {
        if depth > MAX_DEPTH {
            return Origin::Unknown;
        }
        let inner = expr.get_inner_expression();
        match inner {
            Expression::Identifier(id) => self.name_origin(id.name.as_str()),
            Expression::NewExpression(new) => self.callee_origin(&new.callee, depth + 1),
            Expression::StringLiteral(_)
            | Expression::NumericLiteral(_)
            | Expression::BooleanLiteral(_)
            | Expression::NullLiteral(_)
            | Expression::BigIntLiteral(_)
            | Expression::RegExpLiteral(_)
            | Expression::TemplateLiteral(_)
            | Expression::ArrayExpression(_)
            | Expression::ObjectExpression(_)
            | Expression::ArrowFunctionExpression(_)
            | Expression::FunctionExpression(_) => Origin::Other,
            _ => match as_call(inner) {
                Some(call) => match call.common_js_require() {
                    Some(lit) => package_origin(&lit.value.display().to_string()),
                    // A method called on an object returns an object of the same origin.
                    None => match receiver(call) {
                        Some(object) => self.origin(object, depth + 1),
                        None => self.callee_origin(&call.callee, depth + 1),
                    },
                },
                None => Origin::Unknown,
            },
        }
    }

    /// The origin of what `callee(...)` or `new callee(...)` returns.
    fn callee_origin(&self, callee: &Expression<'_>, depth: usize) -> Origin {
        if let Some(name) = ident(callee) {
            return match self.name_origin(name) {
                Origin::Unknown if GLOBAL_CLASSES.contains(&name) => Origin::Other,
                origin => origin,
            };
        }
        match as_member(callee) {
            Some(member) => self.origin(member.object(), depth + 1),
            None => self.origin(callee, depth + 1),
        }
    }

    /// A variable declared here, otherwise an import, otherwise nothing known.
    fn name_origin(&self, name: &str) -> Origin {
        // Bound several times (two declarations, a parameter of the same name...): without
        // scopes, it is not known which one is at play.
        if self.bindings.is_ambiguous(name) {
            return Origin::Unknown;
        }
        if let Some(origin) = self.origins.get(name) {
            return origin.clone();
        }
        self.imports
            .package_for(name)
            .map_or(Origin::Unknown, package_origin)
    }

    /// The first external package (neither a module of the project nor a Node module) that the
    /// file imports.
    fn external_import(&self) -> Option<String> {
        self.imports
            .all()
            .iter()
            .map(|i| i.package.as_str())
            .find(|p| !super::imports::is_relative_package(p) && !NODE_BUILTINS.contains(p))
            .map(str::to_string)
    }

    /// `const app = express()`: remembers where the variable comes from.
    pub(super) fn track_origin(&mut self, it: &VariableDeclarator<'_>) {
        let (BindingPattern::BindingIdentifier(id), Some(init)) = (&it.id, &it.init) else {
            return;
        };
        let is_require = as_call(init).is_some_and(|c| c.common_js_require().is_some());
        if is_require {
            return;
        }
        let origin = self.origin(init, 0);
        self.origins.insert(id.name.as_str().to_string(), origin);
    }

    /// `app = express()`.
    pub(super) fn track_origin_assignment(&mut self, it: &AssignmentExpression<'_>) {
        if let (AssignmentOperator::Assign, AssignmentTarget::AssignmentTargetIdentifier(id)) =
            (it.operator, &it.left)
        {
            let origin = self.origin(&it.right, 0);
            let name = id.name.as_str().to_string();
            // A reassignment to another origin makes the origin unknown.
            let merged = match self.origins.get(&name) {
                Some(old) if *old != origin => Origin::Unknown,
                _ => origin,
            };
            self.origins.insert(name, merged);
        }
    }

    /// Is a call `x.verb(path, ...)` a route, given the origin of `x`? A framework object,
    /// yes. An object of another origin, no: `Other` is proven (`new Map()`, a literal, a
    /// function), never assumed. An object of another package is not one but a site; of unknown
    /// origin, a route or a site (`unknown_receiver`), unless nothing after the path is
    /// anything but an object literal (`client.post("/x", { a })`).
    fn route_receiver(&self, it: &CallExpression<'_>) -> Receiver {
        match receiver(it).map_or(Origin::Unknown, |r| self.origin(r, 0)) {
            Origin::Framework => Receiver::Route,
            Origin::Other => Receiver::NotRoute,
            Origin::External(package) => Receiver::Site {
                reason: format!(
                    "route-shaped call on an object from {package}, which is not a known server framework"
                ),
                external: true,
            },
            Origin::Unknown if only_objects_after_path(it) || only_literals_after_path(it) => {
                Receiver::NotRoute
            }
            Origin::Unknown => self.unknown_receiver(it),
        }
    }

    /// An object of unknown origin stays a route, except in a file that imports no framework
    /// but another package, and whose object does not come from a module of the project: the
    /// object (a parameter) may come from that package, so the call is a site.
    fn unknown_receiver(&self, it: &CallExpression<'_>) -> Receiver {
        if !self.libs.frameworks.is_empty() {
            return Receiver::Route;
        }
        let from_project = receiver(it)
            .map(super::cli::root_expr)
            .and_then(ident)
            .is_some_and(|name| self.imports.is_relative(name));
        match self.external_import() {
            Some(package) if !from_project => Receiver::Site {
                reason: format!(
                    "route-shaped call on an object of unknown origin, in a file that imports {package} and no server framework"
                ),
                external: false,
            },
            _ => Receiver::Route,
        }
    }

    pub(super) fn route_call(&mut self, it: &CallExpression<'_>) {
        let span = method_span(it);
        self.mounts.current = Some(match receiver(it) {
            Some(object) => (self.foot(object), self.origin(object, 0) == Origin::Unknown),
            None => (Foot::Unknown, false),
        });
        // Before the verbs: `bind` is also the HTTP method BIND, but `app.get.bind(app)` is the
        // indirect call of a routing method, not a BIND route.
        if self.indirect_call(it) {
            return;
        }
        // An HTTP verb is read everywhere: a router imported from another file does not need
        // this one to import a framework.
        if let Some((verb, common)) = method(it).as_deref().and_then(http_verb) {
            self.verb_call(it, verb, common, span);
            return;
        }
        if self.detached_call(it) || self.static_files(it) {
            return;
        }
        self.computed_verb_call(it);
        if self.libs.frameworks.is_empty() {
            // `router.use("/api", sub)` on a router received from elsewhere: the prefix counts
            // outside a framework file too. The other forms (`route`, `register`, `on`,
            // `basePath`) are read only under their framework: outside it, they are not routes
            // (`i18n.use(x)`, `emitter.on("e", f)`).
            let origin = receiver(it).map(|r| self.origin(r, 0));
            let unknown = matches!(origin, Some(Origin::Unknown | Origin::Framework));
            if unknown && method(it).as_deref() == Some("use") {
                self.mount_use(it, span, origin == Some(Origin::Framework));
            } else if origin == Some(Origin::Framework)
                && let Some(name) = method(it)
            {
                self.other_framework_method(it, &name, span);
            }
            return;
        }
        let Some(name) = method(it) else {
            if matches!(callee_ident_name(it), Some("Router" | "AutoRouter")) {
                let koa = self.created_by(&it.callee) == Some((Kit::Koa, Role::Router));
                self.router_options(it.arguments.first(), span, koa);
            }
            return;
        };
        match name.as_str() {
            "route" => self.route_registration(it, span),
            "use" => {
                // A prefix that is not a literal is looked for only on an object that may be from
                // the framework (`passport.use(name, strategy)` has none).
                let loose = receiver(it).is_none_or(|r| {
                    matches!(self.origin(r, 0), Origin::Unknown | Origin::Framework)
                });
                self.mount_use(it, span, loose);
            }
            "register" => self.fastify_register(it, span),
            "basePath" if self.libs.has_framework("hono") => self.base_path(it, span),
            "basePath" => {
                let prefix = it.arguments.first().and_then(arg_text);
                self.unresolved(Family::Route, span, &prefix_reason(prefix.as_deref()));
            }
            "prefix" if self.is_koa_router() => self.koa_prefix(it, span),
            "on" if self.libs.has_framework("hono") => self.hono_on(it, span),
            "redirect" if self.is_koa_router() => self.koa_redirect(it, span),
            "mount" if self.libs.has_framework("hono") => self.hono_mount(it, span),
            other => self.other_framework_method(it, other, span),
        }
    }

    fn is_koa_router(&self) -> bool {
        self.libs.has_framework("@koa/router") || self.libs.has_framework("koa-router")
    }

    /// Does the object the method is called on come from a framework (or, in a framework
    /// file, from an unknown origin)?
    fn framework_receiver(&self, it: &CallExpression<'_>) -> bool {
        match receiver(it).map_or(Origin::Unknown, |r| self.origin(r, 0)) {
            Origin::Framework => true,
            Origin::Unknown => !self.libs.frameworks.is_empty(),
            _ => false,
        }
    }

    /// Another method of a framework object, called with a path and a handler: the detector
    /// does not know what it declares (itty-router makes a route of any method name, a plugin
    /// can add some).
    fn other_framework_method(&mut self, it: &CallExpression<'_>, name: &str, span: Span) {
        if NOT_ROUTE_METHODS.contains(&name)
            || it.arguments.len() < 2
            || only_objects_after_path(it)
            || !receiver(it).is_some_and(|r| self.origin(r, 0) == Origin::Framework)
        {
            return;
        }
        if it
            .arguments
            .first()
            .and_then(arg_text)
            .is_some_and(|p| is_route_path(&p))
        {
            let reason = format!(
                "route-shaped call to .{name}() on a server framework object, a method the detector does not read"
            );
            self.unresolved(Family::Route, span, &reason);
        }
    }

    /// koa-router `router.redirect("/old", "/new")` declares `ALL /old` (`this.all(source, ...)`
    /// in `@koa/router`); a source that does not start with `/` is a route name.
    fn koa_redirect(&mut self, it: &CallExpression<'_>, span: Span) {
        let framework = receiver(it).is_some_and(|r| self.origin(r, 0) == Origin::Framework);
        let second_is_text = it.arguments.get(1).and_then(arg_text).is_some();
        // koa's `ctx.redirect("/login")` has only one argument.
        if !framework && !(second_is_text && it.arguments.len() >= 2) {
            return;
        }
        match it.arguments.first().and_then(arg_text) {
            Some(source) if is_route_path(&source) => {
                let detail = it
                    .arguments
                    .get(1)
                    .and_then(arg_text)
                    .map(|d| format!("redirect to {d}"));
                self.found_route("ALL", &source, span, detail);
            }
            Some(_) => self.unresolved(
                Family::Route,
                span,
                "redirect source is a route name, so its path cannot be listed",
            ),
            None => self.unresolved(Family::Route, span, NOT_LITERAL_PATH),
        }
    }

    /// hono `app.mount("/legacy", handler)`: another application serves everything under the
    /// path.
    fn hono_mount(&mut self, it: &CallExpression<'_>, span: Span) {
        if !self.framework_receiver(it) || it.arguments.len() < 2 {
            return;
        }
        let reason = match it.arguments.first().and_then(arg_text) {
            Some(path) => format!(
                "requests under \"{path}\" are handled by a mounted application, whose routes cannot be enumerated"
            ),
            None => "requests under a path that is not a string literal are handled by a mounted application, whose routes cannot be enumerated".to_string(),
        };
        self.unresolved(Family::Route, span, &reason);
    }

    /// `express.static("public")`: the files served are paths that cannot be listed.
    fn static_files(&mut self, it: &CallExpression<'_>) -> bool {
        let is_static = match method(it).as_deref() {
            Some("static") => receiver(it).is_some_and(|r| self.is_express_module(r)),
            Some(_) => false,
            None => callee_ident_name(it).is_some_and(|name| {
                !self.bindings.is_ambiguous(name)
                    && self.imports.local(name) == Some(("express", Some("static")))
            }),
        };
        if is_static {
            let directory = it.arguments.first().and_then(arg_text);
            let reason = match directory {
                Some(d) => format!(
                    "files under \"{d}\" are served by express.static; their paths cannot be enumerated"
                ),
                None => "files are served by express.static from a directory that is not a string literal; their paths cannot be enumerated".to_string(),
            };
            self.unresolved(Family::Route, method_span(it), &reason);
        }
        is_static
    }

    /// The express module itself (`import express from "express"`, `require("express")`).
    pub(super) fn is_express_module(&self, expr: &Expression<'_>) -> bool {
        if let Some(name) = ident(expr) {
            return !self.bindings.is_ambiguous(name)
                && self.imports.local(name) == Some(("express", None));
        }
        as_call(expr)
            .and_then(CallExpression::common_js_require)
            .is_some_and(|s| {
                super::imports::package_of(&s.value.display().to_string()) == "express"
            })
    }

    /// `get("/x", h)` where `get` is a routing method detached from its object
    /// (`const get = app.get.bind(app)`, `const { get } = app`).
    fn detached_call(&mut self, it: &CallExpression<'_>) -> bool {
        let Some(name) = callee_ident_name(it) else {
            return false;
        };
        if self.bindings.is_ambiguous(name) {
            return false;
        }
        let Some(detached) = self.constants.detached(name).cloned() else {
            return false;
        };
        let origin = detached
            .object
            .as_deref()
            .map_or(Origin::Unknown, |o| self.name_origin(o));
        let framework = match origin {
            Origin::Framework => true,
            Origin::Unknown => !self.libs.frameworks.is_empty(),
            _ => false,
        };
        if !framework {
            return false;
        }
        let span = it.span;
        self.mounts.current = Some((
            detached
                .object
                .clone()
                .map_or(Foot::Unknown, |o| Foot::Name(o, it.span.start)),
            origin == Origin::Unknown,
        ));
        let Some((verb, common)) = http_verb(&detached.method) else {
            if matches!(
                detached.method.as_str(),
                "use" | "route" | "register" | "on"
            ) {
                self.unresolved(
                    Family::Route,
                    span,
                    "a routing method is called detached from its object, so what it declares cannot be read",
                );
            }
            return true;
        };
        let (path, handlers) = match detached.bound_path {
            Some(path) => (path, it.arguments.len()),
            None => (
                it.arguments.first().and_then(arg_text),
                it.arguments.len().saturating_sub(1),
            ),
        };
        if handlers == 0 {
            return true;
        }
        match path {
            Some(path) if is_route_path(&path) && (common || origin == Origin::Framework) => {
                self.found_route(verb, &path, span, handler_name(it));
            }
            Some(path) if !is_route_path(&path) => {}
            _ => self.unresolved(Family::Route, span, NOT_LITERAL_PATH),
        }
        true
    }

    /// `app.post.call(app, "/x", h)`, `app.post.apply(app, ["/x", h])` and
    /// `app.get.bind(app)` passed anywhere other than to a variable read here.
    fn indirect_call(&mut self, it: &CallExpression<'_>) -> bool {
        let Some(kind) = method(it).filter(|m| matches!(m.as_str(), "call" | "apply" | "bind"))
        else {
            return false;
        };
        let Some(target) = receiver(it).and_then(as_member) else {
            return false;
        };
        let Some(name) = member_name(target) else {
            return false;
        };
        let verb = http_verb(&name);
        let routing = verb.is_some() || matches!(name.as_str(), "use" | "route" | "register");
        let origin = self.origin(target.object(), 0);
        let framework = match origin {
            Origin::Framework => true,
            Origin::Unknown => !self.libs.frameworks.is_empty(),
            _ => false,
        };
        if !routing || !framework {
            return false;
        }
        let span = method_span(it);
        self.mounts.current = Some((self.foot(target.object()), origin == Origin::Unknown));
        let indirect = "a routing method is called through .call, .apply or .bind, so what it declares cannot be read";
        let Some((verb, common)) = verb.filter(|_| kind != "bind") else {
            if !(kind == "bind" && self.constants.is_tracked_bind(it.span.start)) {
                self.unresolved(Family::Route, span, indirect);
            }
            return true;
        };
        // The arguments of the method, without `this`.
        let args: Vec<Option<&Expression<'_>>> = if kind == "call" {
            it.arguments
                .iter()
                .skip(1)
                .map(Argument::as_expression)
                .collect()
        } else {
            match it
                .arguments
                .get(1)
                .and_then(|a| a.as_expression())
                .map(Expression::get_inner_expression)
            {
                Some(Expression::ArrayExpression(array)) => array
                    .elements
                    .iter()
                    .map(ArrayExpressionElement::as_expression)
                    .collect(),
                _ => {
                    self.unresolved(Family::Route, span, indirect);
                    return true;
                }
            }
        };
        if args.len() < 2 {
            return true;
        }
        match args[0].and_then(text) {
            Some(path) if is_route_path(&path) && (common || origin == Origin::Framework) => {
                let handler = args.last().copied().flatten().and_then(last_name);
                self.found_route(verb, &path, span, handler);
            }
            Some(path) if !is_route_path(&path) => {}
            _ => self.unresolved(Family::Route, span, indirect),
        }
        true
    }

    /// `new Router({ prefix: "/api" })`.
    pub(super) fn router_options_new(&mut self, it: &NewExpression<'_>) {
        if !self.libs.frameworks.is_empty() && last_name(&it.callee).as_deref() == Some("Router") {
            let koa = self.created_by(&it.callee) == Some((Kit::Koa, Role::Router));
            self.router_options(it.arguments.first(), it.span, koa);
        }
    }

    /// `koa`: a koa-router router created here, whose literal prefix is composed with its
    /// paths (`koa_own`) instead of leaving a site.
    fn router_options(&mut self, options: Option<&Argument<'_>>, span: Span, koa: bool) {
        let Some(options) = options else {
            return;
        };
        let Some(object) = arg_object(options) else {
            self.unresolved(
                Family::Route,
                span,
                "router options are not an object literal, so a path prefix cannot be ruled out",
            );
            return;
        };
        if koa && prop(object, "prefix").and_then(text).is_some() {
            // Composed with the router's paths.
        } else if let Some(prefix) = prop(object, "prefix").or_else(|| prop(object, "base")) {
            self.unresolved(Family::Route, span, &prefix_reason(text(prefix).as_deref()));
        } else if object.properties.iter().any(|p| p.is_spread()) {
            self.unresolved(
                Family::Route,
                span,
                "router options are spread from another object, so a path prefix cannot be ruled out",
            );
        }
    }

    // --- `app.get("/path", handler)` ---

    /// The path of `app.route(path)` that the verb chain `recv` starts from, directly or
    /// through a variable (`const doc = app.route("/doc"); doc.get(h)`): `Some(None)` if it is
    /// computed.
    fn chain_path(&self, recv: &Expression<'_>) -> Option<Option<String>> {
        if let Some(arg) = chain_route_arg(recv) {
            return Some(arg_text(arg));
        }
        let name = chain_foot_name(recv)?;
        if self.bindings.is_ambiguous(name) {
            return None;
        }
        self.constants
            .route_var(name)
            .map(|path| path.map(str::to_string))
    }

    fn verb_call(&mut self, it: &CallExpression<'_>, verb: &str, common: bool, span: Span) {
        let handler = handler_name(it);
        if let Some(path) = receiver(it).and_then(|r| self.chain_path(r)) {
            match path {
                Some(path) => self.found_route(verb, &path, span, handler),
                None => self.unresolved(Family::Route, span, NOT_LITERAL_PATH),
            }
            return;
        }
        // `app.get(...args)`: the path is computed, and may be followed by a handler. Only an
        // object proven not to be from a framework (`new Map()`) rules it out.
        if it
            .arguments
            .first()
            .is_some_and(|a| a.as_expression().is_none())
        {
            if !receiver(it).is_some_and(|r| self.origin(r, 0) == Origin::Other) {
                self.unresolved(Family::Route, span, NOT_LITERAL_PATH);
            }
            return;
        }
        let receiver_kind = match self.route_receiver(it) {
            // A method that only some frameworks declare (`copy`, `search`...) is a route only
            // on a framework object; elsewhere, at most a site.
            Receiver::Route
                if !common
                    && !receiver(it).is_some_and(|r| self.origin(r, 0) == Origin::Framework) =>
            {
                if !may_be_handler(it) {
                    return;
                }
                Receiver::Site {
                    reason: format!(
                        "route-shaped call to .{}() on an object of unknown origin; only some frameworks declare {verb} routes this way",
                        method(it).unwrap_or_default()
                    ),
                    external: false,
                }
            }
            other => other,
        };
        // Without an argument after the path, `x.get("/p")` reads a value (a `Map`, an express
        // setting, a client): no route is declared without a handler.
        let [first, rest @ ..] = &it.arguments[..] else {
            return;
        };
        if rest.is_empty() {
            return;
        }
        let Some(expr) = first.as_expression() else {
            return;
        };
        match receiver_kind {
            Receiver::Route => {}
            // Proven not to be from a framework (see `route_receiver`), or only object literals
            // after the path of an unknown object.
            Receiver::NotRoute => return,
            Receiver::Site { reason, external } => {
                // The shape of a route: a literal path `/...` followed by something other than
                // object literals (`client.post("/x", { a })` is not one), or a computed path
                // followed by a handler: `handler_shaped` on an object of a named package,
                // `may_be_handler` on an object of unknown origin, which nothing else
                // flags. A literal that does not start with `/` or `*`
                // (`cache.get("key", fallback)`) is not a path.
                let shaped = match text(expr) {
                    Some(path) => is_route_path(&path) && !only_objects_after_path(it),
                    None if external => handler_shaped(it),
                    None => may_be_handler(it),
                };
                if shaped {
                    self.unresolved(Family::Route, span, &reason);
                }
                return;
            }
        }
        if let Some(path) = text(expr) {
            self.literal_path(it, verb, &path, span, handler);
        } else if let Expression::ArrayExpression(paths) = expr.get_inner_expression() {
            self.array_paths(paths, verb, span, handler);
        } else if self.reports_computed_path(it) {
            self.unresolved(Family::Route, span, NOT_LITERAL_PATH);
        }
    }

    /// A computed path is an unenumerated site in a framework file or on a framework object;
    /// elsewhere, the object is of unknown origin (a router received as a parameter, imported
    /// from another file) and the call is a site as soon as its last argument may be a
    /// handler. `map.get(key, fallback)` makes one too many; `app.get(PATH, handler)` no
    /// longer passes in silence.
    fn reports_computed_path(&self, it: &CallExpression<'_>) -> bool {
        if !self.libs.frameworks.is_empty() {
            return true;
        }
        if receiver(it).is_some_and(|r| self.origin(r, 0) == Origin::Framework) {
            return true;
        }
        may_be_handler(it)
    }

    /// `app[m]("/p", h)`: a call whose method is computed and that has the shape of a route
    /// (literal path `/...`, or computed path in a framework file or on a framework object,
    /// followed by something other than object literals). An object proven not to be from a
    /// framework does not make it one.
    pub(super) fn computed_verb_call(&mut self, it: &CallExpression<'_>) {
        let Some(member) = as_member(&it.callee) else {
            return;
        };
        if member.static_property_name().is_some() || only_objects_after_path(it) {
            return;
        }
        let origin = self.origin(member.object(), 0);
        let path = it.arguments.first().and_then(|a| a.as_expression());
        let shaped = match path.and_then(text) {
            Some(path) => is_route_path(&path),
            None => {
                path.is_some() && (!self.libs.frameworks.is_empty() || origin == Origin::Framework)
            }
        };
        if shaped && origin != Origin::Other {
            self.unresolved(Family::Route, it.span, "route method is computed");
        }
    }

    /// A literal path; koa-router accepts a route name before the path.
    fn literal_path(
        &mut self,
        it: &CallExpression<'_>,
        verb: &str,
        path: &str,
        span: Span,
        handler: Option<String>,
    ) {
        if is_route_path(path) {
            self.found_route(verb, path, span, handler);
            return;
        }
        let named = it.arguments.get(1).and_then(arg_text);
        if let (true, Some(path)) = (it.arguments.len() >= 3, named)
            && is_route_path(&path)
        {
            self.found_route(verb, &path, span, handler);
        }
    }

    /// `app.get(["/a", "/b"], h)`; a computed element is flagged only if the array is a list
    /// of paths.
    fn array_paths(
        &mut self,
        paths: &ArrayExpression<'_>,
        verb: &str,
        span: Span,
        handler: Option<String>,
    ) {
        let items: Vec<Option<String>> = paths
            .elements
            .iter()
            .map(|e| match e {
                ArrayExpressionElement::SpreadElement(_) | ArrayExpressionElement::Elision(_) => {
                    None
                }
                other => other.as_expression().and_then(text),
            })
            .collect();
        if !items.iter().flatten().any(|p| is_route_path(p)) {
            if items.iter().any(Option::is_none) {
                self.unresolved(Family::Route, span, NOT_LITERAL_PATH);
            }
            return;
        }
        for item in &items {
            match item {
                Some(path) if is_route_path(path) => {
                    self.found_route(verb, path, span, handler.clone());
                }
                // A literal that is not a path (koa-router: a route name).
                Some(_) => {}
                None => self.unresolved(Family::Route, span, NOT_LITERAL_PATH),
            }
        }
    }

    // --- `app.route(...)`, `use`, `register`, `on` ---

    /// `route({ method, url })`, `route([{...}])`, `route("/prefix", sub)`; `route("/x")` alone
    /// opens a verb chain read at each verb.
    fn route_registration(&mut self, it: &CallExpression<'_>, span: Span) {
        let args: Vec<Option<&Expression<'_>>> =
            it.arguments.iter().map(|a| a.as_expression()).collect();
        match args.as_slice() {
            [Some(first)] => match first.get_inner_expression() {
                Expression::ObjectExpression(object) => self.route_object(object, span),
                Expression::ArrayExpression(array) => self.route_array(array, span),
                other if text(other).is_none() && self.has_object_routes() => {
                    self.unresolved(
                        Family::Route,
                        span,
                        "route definition is not an object literal",
                    );
                }
                // `route("/x")` opens a chain read at each verb (`chain_route_arg`), and
                // `route(path)` without a verb declares nothing.
                _ => {}
            },
            [Some(first), Some(sub)] if self.libs.has_framework("hono") => {
                // hono `app.route("/books", books)`: the routes of `books` go under the path
                // (`mergePath`).
                let prefix = text(first);
                let line = self.lines.of(span);
                let mount = Mount {
                    children: vec![self.mount_child(sub)],
                    parent: receiver(it).map_or(Foot::Unknown, |r| self.foot(r)),
                    site: Some((line, prefix_reason(prefix.as_deref()))),
                    prefixes: prefix.map(|p| vec![p]),
                    join: Some(Kit::Hono),
                    forced: false,
                };
                self.mounts.mounts.push(mount);
            }
            // A spread or several definitions: the objects are not seen.
            [] => {}
            _ if self.has_object_routes() => self.unresolved(
                Family::Route,
                span,
                "route definition is not an object literal",
            ),
            _ => {}
        }
    }

    /// fastify and hapi describe a route with an object.
    fn has_object_routes(&self) -> bool {
        self.libs.has_framework("fastify") || self.libs.has_framework("@hapi/hapi")
    }

    fn route_array(&mut self, array: &ArrayExpression<'_>, span: Span) {
        for element in &array.elements {
            match element.as_expression().and_then(object_of) {
                Some(object) => self.route_object(object, span),
                None => self.unresolved(
                    Family::Route,
                    span,
                    "route definition is not an object literal",
                ),
            }
        }
    }

    /// `{ method: "GET" | ["GET", "POST"], url | path: "/x" }`.
    fn route_object(&mut self, object: &ObjectExpression<'_>, span: Span) {
        let methods = prop(object, "method").and_then(texts);
        let path = prop(object, "url")
            .or_else(|| prop(object, "path"))
            .and_then(text);
        let (Some(methods), Some(path)) = (methods, path) else {
            self.unresolved(
                Family::Route,
                span,
                "route method or path is not a string literal",
            );
            return;
        };
        let handler = prop(object, "handler").and_then(last_name);
        for method in methods {
            let verb = if method == "*" {
                "ALL".to_string()
            } else {
                method.to_uppercase()
            };
            self.found_route(&verb, &path, span, handler.clone());
        }
    }

    /// `app.use("/prefix", router)`: the router's paths are relative to the prefix.
    /// `loose`: the object may be from the framework, so a first argument that is not a
    /// literal (imported constant, parameter, call) may be a prefix; otherwise only texts
    /// are.
    fn mount_use(&mut self, it: &CallExpression<'_>, span: Span, loose: bool) {
        let prefix = match it.arguments.first() {
            None => return,
            // `use(router)`: a mount without a prefix.
            Some(_) if it.arguments.len() < 2 => Prefix::None,
            Some(first) => match first.as_expression() {
                Some(first) => self.mount_prefix(first, loose, 0),
                // `use(...args, r)`: the prefix may be in the spread.
                None if loose => Prefix::Computed,
                None => Prefix::None,
            },
        };
        let skip = usize::from(!matches!(prefix, Prefix::None));
        let children: Vec<Foot> = it
            .arguments
            .iter()
            .skip(skip)
            .map(|a| {
                a.as_expression()
                    .map_or(Foot::Unknown, |e| self.mount_child(e))
            })
            .collect();
        let parent = receiver(it).map_or(Foot::Unknown, |r| self.foot(r));
        let line = self.lines.of(span);
        let (prefixes, site) = match prefix {
            Prefix::None => (Some(vec![String::new()]), None),
            Prefix::Paths(paths) => {
                let reason = match paths.as_slice() {
                    [one] => prefix_reason(Some(one)),
                    several => format!(
                        "routes are mounted under the prefixes {}; listed paths under them are relative",
                        several
                            .iter()
                            .map(|p| format!("\"{p}\""))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                };
                (Some(paths), Some((line, reason)))
            }
            Prefix::Computed => (None, Some((line, prefix_reason(None)))),
        };
        self.mounts.mounts.push(Mount {
            children,
            parent,
            prefixes,
            join: None,
            site,
            forced: false,
        });
    }

    /// What the first argument of `use` is: a path, maybe a path, or surely not one
    /// (function, router, middleware from a package).
    fn mount_prefix(&self, expr: &Expression<'_>, loose: bool, depth: usize) -> Prefix {
        if depth > MAX_DEPTH {
            return Prefix::Computed;
        }
        if let Some(t) = text(expr) {
            return Prefix::of_text(&t);
        }
        let inner = expr.get_inner_expression();
        match inner {
            Expression::TemplateLiteral(_) | Expression::RegExpLiteral(_) => Prefix::Computed,
            Expression::BinaryExpression(b) => {
                if b.operator == BinaryOperator::Addition || starts_with_path(b) {
                    Prefix::Computed
                } else {
                    Prefix::None
                }
            }
            Expression::ArrayExpression(array) => {
                let mut paths = Vec::new();
                let mut computed = false;
                for element in &array.elements {
                    match element.as_expression() {
                        Some(e) => match self.mount_prefix(e, loose, depth + 1) {
                            Prefix::Paths(p) => paths.extend(p),
                            Prefix::Computed => computed = true,
                            Prefix::None => {}
                        },
                        None => {
                            computed |= matches!(element, ArrayExpressionElement::SpreadElement(_))
                        }
                    }
                }
                if computed {
                    Prefix::Computed
                } else if paths.is_empty() {
                    Prefix::None
                } else {
                    Prefix::Paths(paths)
                }
            }
            Expression::Identifier(id) => self.prefix_name(id.name.as_str(), loose),
            Expression::ArrowFunctionExpression(_)
            | Expression::FunctionExpression(_)
            | Expression::ClassExpression(_)
            | Expression::ObjectExpression(_)
            | Expression::NumericLiteral(_)
            | Expression::BooleanLiteral(_)
            | Expression::NullLiteral(_) => Prefix::None,
            _ if !loose => Prefix::None,
            _ => {
                let origin = match as_member(inner) {
                    Some(member) if as_call(inner).is_none() => self.origin(member.object(), 0),
                    _ => self.origin(inner, 0),
                };
                if middleware_origin(&origin) {
                    Prefix::None
                } else {
                    Prefix::Computed
                }
            }
        }
    }

    /// A name passed as the first argument of `use`.
    fn prefix_name(&self, name: &str, loose: bool) -> Prefix {
        if self.bindings.is_ambiguous(name) {
            return if loose {
                Prefix::Computed
            } else {
                Prefix::None
            };
        }
        match self.constants.string(name) {
            Some(Some(t)) => return Prefix::of_text(t),
            Some(None) => return Prefix::Computed,
            None => {}
        }
        if self.constants.is_function(name) {
            return Prefix::None;
        }
        if !loose {
            // Outside a framework file, a name imported from a project module may be a
            // prefix (`import { PREFIX } from './config'`): when in doubt, a site.
            let relative = self
                .imports
                .package_for(name)
                .is_some_and(super::imports::is_relative_package);
            return if relative {
                Prefix::Computed
            } else {
                Prefix::None
            };
        }
        if middleware_origin(&self.name_origin(name)) {
            Prefix::None
        } else {
            Prefix::Computed
        }
    }

    /// fastify `register(plugin, { prefix: "/x" })`, hapi
    /// `register(plugin, { routes: { prefix } })`. Options that are not an object literal may
    /// carry a prefix.
    fn fastify_register(&mut self, it: &CallExpression<'_>, span: Span) {
        if !self.framework_receiver(it) {
            return;
        }
        // The prefixes, and the site that the registration leaves if it is not followed.
        let (prefixes, reason) = match it.arguments.get(1) {
            None => (Some(String::new()), None),
            Some(options) => match arg_object(options) {
                None => (
                    None,
                    Some("plugin options are not an object literal, so a path prefix cannot be ruled out".to_string()),
                ),
                Some(object) => {
                    let hapi_routes = prop(object, "routes");
                    let prefix = prop(object, "prefix").or_else(|| {
                        hapi_routes
                            .and_then(object_of)
                            .and_then(|routes| prop(routes, "prefix"))
                    });
                    if let Some(prefix) = prefix {
                        let prefix = text(prefix);
                        let reason = prefix_reason(prefix.as_deref());
                        (prefix, Some(reason))
                    } else if object.properties.iter().any(|p| p.is_spread())
                        || hapi_routes.is_some_and(|r| object_of(r).is_none())
                    {
                        (
                            None,
                            Some("plugin options are not all literal, so a path prefix cannot be ruled out".to_string()),
                        )
                    } else {
                        (Some(String::new()), None)
                    }
                }
            },
        };
        let line = self.lines.of(span);
        match self.inline_plugin(it) {
            // A plugin written inline: its routes go under the prefix (fastify ignores the
            // prefix of a plugin wrapped by `fastify-plugin`, which is not written inline).
            Some(node) => {
                let mount = Mount {
                    children: vec![Foot::Expr(node)],
                    parent: receiver(it).map_or(Foot::Unknown, |r| self.foot(r)),
                    prefixes: prefixes.map(|p| vec![p]),
                    join: Some(Kit::Fastify),
                    site: reason.map(|r| (line, r)),
                    forced: false,
                };
                self.mounts.mounts.push(mount);
            }
            None => {
                if let Some(reason) = reason {
                    self.unresolved_at(Family::Route, line, &reason);
                }
            }
        }
    }

    /// fastify `register(async (instance) => { ... })`: the plugin becomes a routing object,
    /// and its parameter names it in its body.
    fn inline_plugin(&mut self, it: &CallExpression<'_>) -> Option<u64> {
        if !self.libs.has_framework("fastify") {
            return None;
        }
        let (span, params) = match it
            .arguments
            .first()?
            .as_expression()?
            .get_inner_expression()
        {
            Expression::ArrowFunctionExpression(f) => (f.span, &f.params),
            Expression::FunctionExpression(f) => (f.span, &f.params),
            _ => return None,
        };
        let node = Node {
            kit: Kit::Fastify,
            role: Role::Router,
            own: Own::None,
        };
        self.mounts.nodes.insert(key(span), node);
        if let Some(BindingPattern::BindingIdentifier(id)) =
            params.items.first().map(|p| &p.pattern)
        {
            self.mounts.plugins.push(Plugin {
                param: id.name.as_str().to_string(),
                node: key(span),
                start: span.start,
                end: span.end,
            });
        }
        Some(key(span))
    }

    /// hono `app.basePath("/api")`: a new object that shares the application's routes and
    /// prefixes its own.
    fn base_path(&mut self, it: &CallExpression<'_>, span: Span) {
        let prefix = it.arguments.first().and_then(arg_text);
        let own = prefix.clone().map_or(Own::Unread, Own::Prefix);
        let node = Node {
            kit: Kit::Hono,
            role: Role::Router,
            own,
        };
        self.mounts.nodes.insert(key(it.span), node);
        let line = self.lines.of(span);
        let mount = Mount {
            children: vec![Foot::Expr(key(it.span))],
            parent: receiver(it).map_or(Foot::Unknown, |r| self.foot(r)),
            prefixes: Some(vec![String::new()]),
            join: Some(Kit::Hono),
            site: Some((line, prefix_reason(prefix.as_deref()))),
            forced: prefix.is_none(),
        };
        self.mounts.mounts.push(mount);
    }

    /// koa-router `router.prefix("/api")`: the router's own prefix, judged at the end.
    fn koa_prefix(&mut self, it: &CallExpression<'_>, span: Span) {
        if !self.framework_receiver(it) {
            return;
        }
        let prefix = it.arguments.first().and_then(arg_text);
        let foot = receiver(it).map_or(Foot::Unknown, |r| self.foot(r));
        let line = self.lines.of(span);
        self.mounts.prefix_calls.push((foot, prefix, line));
    }

    /// The foot of an expression for mounts: the name or object at the end of the calls that
    /// return the same object (`app.use(...).get(...)`, `router.routes()`).
    pub(super) fn foot(&self, expr: &Expression<'_>) -> Foot {
        let mut current = expr;
        for _ in 0..MAX_DEPTH {
            let inner = current.get_inner_expression();
            if let Expression::Identifier(id) = inner {
                return Foot::Name(id.name.as_str().to_string(), id.span.start);
            }
            if let Expression::NewExpression(new) = inner {
                return Foot::Expr(key(new.span));
            }
            let Some(call) = as_call(inner) else {
                return Foot::Unknown;
            };
            let chained = method(call)
                .is_some_and(|m| CHAINABLE.contains(&m.as_str()) || http_verb(&m).is_some());
            match receiver(call) {
                Some(object) if chained => current = object,
                _ => return Foot::Expr(key(call.span)),
            }
        }
        Foot::Unknown
    }

    /// What a mounted argument is: a routing object (judged at the end) or, proven, something
    /// else (a function, `express.json()`, a middleware from a package).
    fn mount_child(&self, expr: &Expression<'_>) -> Foot {
        let inner = expr.get_inner_expression();
        if is_function(inner) || matches!(inner, Expression::ClassExpression(_)) {
            return Foot::NotRouter;
        }
        // An array may mix routers and middlewares.
        if matches!(inner, Expression::ArrayExpression(_)) {
            return Foot::Unknown;
        }
        if let Some(name) = ident(inner)
            && !self.bindings.is_ambiguous(name)
            && self.constants.is_function(name)
        {
            return Foot::NotRouter;
        }
        if let Some(call) = as_call(inner)
            && method(call).is_some_and(|m| m != "Router")
            && receiver(call).is_some_and(|r| self.is_express_module(r))
        {
            return Foot::NotRouter;
        }
        if matches!(self.origin(inner, 0), Origin::External(_) | Origin::Other) {
            return Foot::NotRouter;
        }
        self.foot(inner)
    }

    /// The routing object that a call `callee(...)` or `new callee(...)` creates.
    pub(super) fn created_by(&self, callee: &Expression<'_>) -> Option<(Kit, Role)> {
        let callee = callee.get_inner_expression();
        let (package, imported) = match ident(callee) {
            Some(name) => {
                if self.bindings.is_ambiguous(name) {
                    return None;
                }
                let (package, imported) = self.imports.local(name)?;
                (package.to_string(), imported.map(str::to_string))
            }
            None => {
                let literal = as_call(callee)?.common_js_require()?;
                (
                    super::imports::package_of(&literal.value.display().to_string()),
                    None,
                )
            }
        };
        match (package.as_str(), imported.as_deref()) {
            ("express", None) => Some((Kit::Express, Role::App)),
            ("express", Some("Router")) => Some((Kit::Express, Role::Router)),
            ("fastify", None | Some("fastify" | "default")) => Some((Kit::Fastify, Role::App)),
            ("@koa/router" | "koa-router", None | Some("Router" | "default")) => {
                Some((Kit::Koa, Role::Router))
            }
            ("koa", None) => Some((Kit::Koa, Role::App)),
            ("hono", Some("Hono")) => Some((Kit::Hono, Role::App)),
            _ => None,
        }
    }

    /// `express()`, `express.Router()`, `Fastify()`, koa-router's `Router({ prefix })`.
    pub(super) fn mount_node_call(&mut self, it: &CallExpression<'_>) {
        let created = match method(it).as_deref() {
            None => self.created_by(&it.callee),
            Some("Router") if receiver(it).is_some_and(|r| self.is_express_module(r)) => {
                Some((Kit::Express, Role::Router))
            }
            Some(_) => None,
        };
        if let Some((kit, role)) = created {
            let own = koa_own(kit, role, it.arguments.first());
            self.mounts
                .nodes
                .insert(key(it.span), Node { kit, role, own });
        }
    }

    /// `new Hono()`, `new Router({ prefix })`, `new Koa()`, `new express.Router()`.
    pub(super) fn mount_node_new(&mut self, it: &NewExpression<'_>) {
        let created = match as_member(&it.callee) {
            Some(member) => (member_name(member).as_deref() == Some("Router")
                && self.is_express_module(member.object()))
            .then_some((Kit::Express, Role::Router)),
            None => self.created_by(&it.callee),
        };
        if let Some((kit, role)) = created {
            let own = koa_own(kit, role, it.arguments.first());
            self.mounts
                .nodes
                .insert(key(it.span), Node { kit, role, own });
        }
    }

    /// `const api = express.Router()`: what the name refers to, judged at the end.
    pub(super) fn mount_var(&mut self, it: &VariableDeclarator<'_>) {
        if let (BindingPattern::BindingIdentifier(id), Some(init)) = (&it.id, &it.init) {
            let foot = self.foot(init);
            self.mounts.vars.push((id.name.as_str().to_string(), foot));
        }
    }

    /// `app = express()`; any other assignment of the name makes it unknown.
    pub(super) fn mount_assignment(&mut self, it: &AssignmentExpression<'_>) {
        if let AssignmentTarget::AssignmentTargetIdentifier(id) = &it.left {
            let foot = if it.operator == AssignmentOperator::Assign {
                self.foot(&it.right)
            } else {
                Foot::Unknown
            };
            self.mounts.vars.push((id.name.as_str().to_string(), foot));
        }
    }

    /// hono `app.on("GET", "/x", handler)` and `app.on(["GET", "POST"], "/x", handler)`.
    fn hono_on(&mut self, it: &CallExpression<'_>, span: Span) {
        // `app.on("evt", f)` with two arguments is not a route.
        let [methods, path, _, ..] = &it.arguments[..] else {
            return;
        };
        let (Some(path), Some(methods)) = (arg_text(path), methods.as_expression().and_then(texts))
        else {
            self.unresolved(
                Family::Route,
                span,
                "route method or path is not a string literal",
            );
            return;
        };
        if is_route_path(&path) {
            for method in methods {
                self.found_route(&method.to_uppercase(), &path, span, handler_name(it));
            }
        }
    }

    // --- raw servers ---

    /// An HTTP server without a framework: `http.createServer(handler)`, `Bun.serve`,
    /// `Deno.serve`.
    pub(super) fn server_call(&mut self, it: &CallExpression<'_>) {
        if !self.libs.frameworks.is_empty() || !self.is_raw_server(it) {
            return;
        }
        self.unresolved(Family::Route, method_span(it), RAW_SERVER);
    }

    fn is_raw_server(&self, it: &CallExpression<'_>) -> bool {
        match method(it).as_deref() {
            Some("createServer" | "createSecureServer") => {
                receiver(it).is_some_and(|r| self.is_http_module(r))
            }
            Some("serve") => receiver(it)
                .and_then(ident)
                .is_some_and(|o| o == "Bun" || o == "Deno"),
            Some(_) => false,
            None => callee_ident_name(it).is_some_and(|callee| {
                self.imports.locals(HTTP_MODULES).any(|l| {
                    l.name == callee
                        && matches!(
                            l.imported.as_deref(),
                            Some("createServer" | "createSecureServer")
                        )
                })
            }),
        }
    }

    /// A value that refers to the `http`, `https` or `http2` module.
    fn is_http_module(&self, expr: &Expression<'_>) -> bool {
        if let Some(name) = ident(expr) {
            return self
                .imports
                .locals(HTTP_MODULES)
                .any(|l| l.name == name && l.imported.is_none());
        }
        as_call(expr)
            .and_then(|c| c.common_js_require())
            .is_some_and(|s| {
                let package = super::imports::package_of(&s.value.display().to_string());
                HTTP_MODULES.contains(&package.as_str())
            })
    }
}

/// The own prefix of a koa-router router: `new Router({ prefix: "/api" })`. Options that are
/// not an object literal, or that are spread, may carry one that is not read.
fn koa_own(kit: Kit, role: Role, options: Option<&Argument<'_>>) -> Own {
    if (kit, role) != (Kit::Koa, Role::Router) {
        return Own::None;
    }
    let Some(options) = options else {
        return Own::None;
    };
    let Some(object) = arg_object(options) else {
        return Own::Unread;
    };
    match prop(object, "prefix") {
        Some(prefix) => text(prefix).map_or(Own::Unread, Own::Prefix),
        None if object.properties.iter().any(|p| p.is_spread()) => Own::Unread,
        None => Own::None,
    }
}

/// The origin of an imported package.
fn package_origin(specifier: &str) -> Origin {
    let package = super::imports::package_of(specifier);
    if FRAMEWORKS.contains(&package.as_str()) {
        Origin::Framework
    } else if super::imports::is_relative_package(&package) {
        Origin::Unknown
    } else if KNOWN_INERT.contains(&package.as_str()) {
        // A package on the list declares no route by definition (`axios`, `lru-cache`).
        Origin::Other
    } else {
        Origin::External(package)
    }
}

/// The handler of a route: the last argument if it is a named reference.
/// Nothing after the first argument is anything but an object literal (or there is nothing).
/// An object that carries a `handler` property is not data: fastify declares a route this way
/// (`fastify.get("/x", { schema, handler })`).
fn only_objects_after_path(it: &CallExpression<'_>) -> bool {
    it.arguments.iter().skip(1).all(|a| {
        a.as_expression()
            .and_then(object_of)
            .is_some_and(|o| prop(o, "handler").is_none())
    })
}

/// Nothing after the path is anything but literal data: text, number, boolean, `null`,
/// template, array of such data, object without a `handler` property
/// (`sftp.get("/remote", "/local")`). On an object of unknown origin, this is not a route.
fn only_literals_after_path(it: &CallExpression<'_>) -> bool {
    it.arguments
        .iter()
        .skip(1)
        .all(|a| a.as_expression().is_some_and(|e| is_literal_value(e, 0)))
}

fn is_literal_value(expr: &Expression<'_>, depth: usize) -> bool {
    if depth > MAX_DEPTH {
        return false;
    }
    match expr.get_inner_expression() {
        Expression::StringLiteral(_)
        | Expression::NumericLiteral(_)
        | Expression::BigIntLiteral(_)
        | Expression::BooleanLiteral(_)
        | Expression::NullLiteral(_)
        | Expression::TemplateLiteral(_) => true,
        Expression::ArrayExpression(array) => array.elements.iter().all(|e| {
            e.as_expression()
                .is_some_and(|e| is_literal_value(e, depth + 1))
        }),
        Expression::ObjectExpression(object) => prop(object, "handler").is_none(),
        _ => false,
    }
}

/// After a computed path on an object of unknown origin, the last argument may be a
/// handler: a function, a name, a member, a call, an array of handlers, spread
/// arguments. Only a literal that is never a function rules it out
/// (`cache.get(key, 0)`, `client.post(url, { a })`).
fn may_be_handler(it: &CallExpression<'_>) -> bool {
    let Some(last) = it.arguments.last().filter(|_| it.arguments.len() > 1) else {
        return false;
    };
    let Some(last) = last.as_expression() else {
        return true;
    };
    match last.get_inner_expression() {
        Expression::StringLiteral(_)
        | Expression::NumericLiteral(_)
        | Expression::BooleanLiteral(_)
        | Expression::NullLiteral(_)
        | Expression::BigIntLiteral(_)
        | Expression::RegExpLiteral(_)
        | Expression::TemplateLiteral(_) => false,
        Expression::ObjectExpression(o) => prop(o, "handler").is_some(),
        _ => true,
    }
}

/// After a computed path, the last argument looks like a handler: a function written
/// inline, a member (`ctrl.list`) or a call (`wrap(fn)`). A plain name or a
/// literal is not one (`map.get(key, fallback)`,`cache.get(key, 0)`).
fn handler_shaped(it: &CallExpression<'_>) -> bool {
    it.arguments.len() > 1
        && it
            .arguments
            .last()
            .and_then(|a| a.as_expression())
            .is_some_and(|last| {
                let last = last.get_inner_expression();
                is_function(last) || as_member(last).is_some() || as_call(last).is_some()
            })
}

fn handler_name(it: &CallExpression<'_>) -> Option<String> {
    let last = it.arguments.last()?.as_expression()?;
    if as_member(last).is_some() {
        return as_member(last).and_then(member_name);
    }
    ident(last).map(str::to_string)
}

/// `"/a" + x`: the concatenation starts with a path.
fn starts_with_path(binary: &BinaryExpression<'_>) -> bool {
    text(&binary.left).is_some_and(|s| is_route_path(&s))
}

/// An object that never carries a path: a framework object (a router, `express.json()`),
/// a proven object (a function, `new Map()`), or an object of a package that is neither a
/// Node module nor a configuration library (`cors()`, `helmet()`, `passport.authenticate()`).
fn middleware_origin(origin: &Origin) -> bool {
    match origin {
        Origin::Framework | Origin::Other => true,
        Origin::External(package) => {
            !NODE_BUILTINS.contains(&package.as_str()) && !ENV_LIBRARIES.contains(&package.as_str())
        }
        Origin::Unknown => false,
    }
}
