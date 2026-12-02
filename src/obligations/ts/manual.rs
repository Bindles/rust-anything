//! Hand-written routing and routing by file convention: routes that exist without being
//! nameable, so unenumerated sites.
//!
//! - A file's path can be the route (`app/api/users/route.ts`, `pages/api/x.ts`...).
//! - A file that imports a server and compares the request path (`req.url === "/ping"`,
//!   `switch (ctx.path)`, `req.url.startsWith("/api")`) routes by hand.

use super::imports::Imports;
use super::syntax::{as_call, as_member, ident, key_name, member_name, method, receiver};
use super::{Collector, FRAMEWORKS, HTTP_MODULES, MAX_DEPTH, OTHER_SERVER_PREFIXES, OTHER_SERVERS};
use crate::obligations::Family;
use oxc_ast::ast::{
    BinaryExpression, BindingPattern, CallExpression, Expression, SwitchStatement,
    VariableDeclarator,
};

const BY_HAND: &str = "the path is matched by hand";

/// The expressions that read a request's path.
const PATH_SUBJECTS: &[&[&str]] = &[
    &["req", "url"],
    &["req", "path"],
    &["req", "originalUrl"],
    &["request", "url"],
    &["ctx", "path"],
    &["ctx", "url"],
    &["ctx", "request", "path"],
    &["ctx", "request", "url"],
    &["req", "nextUrl", "pathname"],
    &["request", "nextUrl", "pathname"],
];

/// The methods that compare a text to a pattern.
const MATCHERS: &[&str] = &[
    "startsWith",
    "endsWith",
    "match",
    "matchAll",
    "includes",
    "indexOf",
    "search",
    "test",
    "exec",
];

/// The file convention that makes the path a route, if it follows one. Some conventions
/// hold only if the file imports the framework (a `pages/` folder can have nothing to do with
/// Next).
pub(super) fn file_convention(path: &str, imports: &Imports) -> Option<&'static str> {
    let normalized = path.replace('\\', "/");
    let segments: Vec<&str> = normalized.split('/').filter(|s| !s.is_empty()).collect();
    let (file, dirs) = segments.split_last()?;
    let (stem, ext) = file.rsplit_once('.').unwrap_or((file, ""));
    let in_dir = |name: &str| dirs.contains(&name);
    let nested = |outer: &str, inner: &str| dirs.windows(2).any(|w| w[0] == outer && w[1] == inner);
    let script = matches!(ext, "ts" | "tsx" | "js" | "jsx" | "mjs");
    let next = imports.has(&["next"]);
    let react = imports.has(&["react"]);
    if stem == "route" && in_dir("app") {
        Some("app/**/route")
    } else if stem == "page" && in_dir("app") && script {
        Some("app/**/page")
    } else if nested("pages", "api") {
        Some("pages/api/**")
    } else if in_dir("pages")
        && script
        && !matches!(stem, "_app" | "_document" | "_error")
        && (next || react)
    {
        Some("pages/**")
    } else if stem == "middleware"
        && matches!(ext, "ts" | "js" | "mjs")
        && (dirs.is_empty() || dirs == ["src"])
        && next
    {
        Some("middleware")
    } else if nested("server", "api") {
        Some("server/api/**")
    } else if nested("server", "routes") {
        Some("server/routes/**")
    } else if nested("server", "middleware") {
        Some("server/middleware/**")
    } else if stem == "+server" {
        Some("**/+server")
    } else if nested("app", "routes") {
        Some("app/routes/**")
    } else if stem == "+page.server" && nested("src", "routes") {
        Some("src/routes/**/+page.server")
    } else {
        None
    }
}

/// Does the file import a server (framework, `http`, koa, or a framework without a detector)?
pub(super) fn serves(imports: &Imports) -> bool {
    imports.all().iter().any(|i| {
        let package = i.package.as_str();
        FRAMEWORKS.contains(&package)
            || HTTP_MODULES.contains(&package)
            || OTHER_SERVERS.contains(&package)
            || OTHER_SERVER_PREFIXES.iter().any(|p| package.starts_with(p))
            || matches!(package, "koa" | "next" | "nuxt" | "@sveltejs/kit")
            || package.starts_with("@remix-run/")
    })
}

/// `a.b.c` as segments; `None` if it is not a chain of static accesses on a name.
fn dotted(expr: &Expression<'_>) -> Option<Vec<String>> {
    let mut parts = Vec::new();
    let mut current = expr;
    for _ in 0..MAX_DEPTH {
        if let Some(name) = ident(current) {
            parts.push(name.to_string());
            parts.reverse();
            return Some(parts);
        }
        let member = as_member(current)?;
        parts.push(member_name(member)?);
        current = member.object();
    }
    None
}

fn is_subject_path(parts: &[String]) -> bool {
    PATH_SUBJECTS
        .iter()
        .any(|s| s.len() == parts.len() && s.iter().zip(parts).all(|(a, b)| a == b))
}

impl Collector {
    /// Does the expression read the request's path?
    fn is_path_subject(&self, expr: &Expression<'_>) -> bool {
        if let Some(parts) = dotted(expr) {
            if is_subject_path(&parts) {
                return true;
            }
            if let [name] = parts.as_slice() {
                return self.path_aliases.contains(name);
            }
            // `url.pathname` of an address built on the request's path.
            if let (Some(member), Some("pathname")) =
                (as_member(expr), parts.last().map(String::as_str))
            {
                return self.is_url_object(member.object());
            }
            return false;
        }
        as_member(expr).is_some_and(|m| {
            member_name(m).as_deref() == Some("pathname") && self.is_url_object(m.object())
        })
    }

    /// `new URL(req.url, base)`, `url.parse(req.url)` or a variable that holds one.
    fn is_url_object(&self, expr: &Expression<'_>) -> bool {
        let inner = expr.get_inner_expression();
        if let Some(name) = ident(inner) {
            return self.url_aliases.contains(name);
        }
        if let Expression::NewExpression(new) = inner {
            return ident(&new.callee) == Some("URL")
                && new
                    .arguments
                    .first()
                    .and_then(|a| a.as_expression())
                    .is_some_and(|a| self.is_path_subject(a));
        }
        as_call(inner).is_some_and(|call| {
            method(call).as_deref() == Some("parse")
                && call
                    .arguments
                    .first()
                    .and_then(|a| a.as_expression())
                    .is_some_and(|a| self.is_path_subject(a))
        })
    }

    pub(super) fn manual_binary(&mut self, it: &BinaryExpression<'_>) {
        if self.serves
            && it.operator.is_equality()
            && (self.is_path_subject(&it.left) || self.is_path_subject(&it.right))
        {
            self.unresolved(Family::Route, it.span, BY_HAND);
        }
    }

    pub(super) fn manual_switch(&mut self, it: &SwitchStatement<'_>) {
        if self.serves && self.is_path_subject(&it.discriminant) {
            self.unresolved(Family::Route, it.span, BY_HAND);
        }
    }

    pub(super) fn manual_call(&mut self, it: &CallExpression<'_>) {
        if !self.serves {
            return;
        }
        let Some(name) = method(it) else { return };
        if !MATCHERS.contains(&name.as_str()) {
            return;
        }
        let on_receiver = receiver(it).is_some_and(|r| self.is_path_subject(r));
        let on_argument = it
            .arguments
            .first()
            .and_then(|a| a.as_expression())
            .is_some_and(|a| self.is_path_subject(a));
        if on_receiver || on_argument {
            self.unresolved(Family::Route, it.span, BY_HAND);
        }
    }

    /// `const path = req.url`, `const u = new URL(req.url, base)`, `const { pathname } = u`.
    pub(super) fn manual_declarator(&mut self, it: &VariableDeclarator<'_>) {
        let Some(init) = &it.init else { return };
        match &it.id {
            BindingPattern::BindingIdentifier(id) => {
                let name = id.name.as_str().to_string();
                if self.is_path_subject(init) {
                    self.path_aliases.insert(name);
                } else if self.is_url_object(init) {
                    self.url_aliases.insert(name);
                }
            }
            BindingPattern::ObjectPattern(object) => {
                let url = self.is_url_object(init);
                let base = dotted(init);
                for p in &object.properties {
                    let (Some(key), Some(local)) =
                        (key_name(&p.key), p.value.get_identifier_name())
                    else {
                        continue;
                    };
                    let from_request = base.as_ref().is_some_and(|b| {
                        let mut parts = b.clone();
                        parts.push(key.clone());
                        is_subject_path(&parts)
                    });
                    if (url && key == "pathname") || from_request {
                        self.path_aliases.insert(local.as_str().to_string());
                    }
                }
            }
            _ => {}
        }
    }
}
