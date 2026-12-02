//! The leaks of the tracked objects, read after the main visit (once all the aliases and all
//! the variables that hold a parser are known).
//!
//! The rule is inverted: the bad forms are not searched for, the forms that consume a tracked
//! object are enumerated (member access, declared alias, test, `addCommand`...). Any other
//! reference is a leak: the value is exported, passed to a function, returned, stored in a
//! property, spread... and what is read from it elsewhere is not seen here.
//!
//! - `process` (and its aliases): an Env, Command and Flag site (the environment and `argv`
//!   leave with it).
//! - the parser object of commander or yargs: a Command and Flag site, because where its
//!   commands and flags attach is decided elsewhere.
//! - an exported alias of the environment (`export const env = process.env`, `export { e }`): an
//!   Env site. Its other uses are already read by the main visit.
//! - `env` or `argv` re-exported from the `process` module.

use oxc_ast::AstKind;
use oxc_ast::ast::{
    AssignmentTarget, BindingPattern, CallExpression, ComputedMemberExpression,
    ExportAllDeclaration, ExportFromDeclaration, IdentifierReference, LogicalOperator,
    ModuleExportName, Program, StaticMemberExpression, TSInterfaceDeclaration,
    TSTypeAliasDeclaration, TSTypeAnnotation, TSTypeParameterInstantiation, TSTypeQuery,
    VariableDeclarator,
};
use oxc_ast_visit::Visit;
use oxc_span::{GetSpan, Span};

use super::imports::package_of;
use super::syntax::{ident, method};
use super::{Collector, MAX_DEPTH};
use crate::obligations::Family;

const PARSER_LEAK: &str = "the parser object leaves this file (exported, passed on, stored or returned), so where its commands and flags attach is decided elsewhere";
const ENV_EXPORTED: &str = "the environment object is exported, so the variables read through it elsewhere cannot be listed";
const ARGV_EXPORTED: &str = "process.argv is exported";

/// What is tracked: the forms that consume it are not the same.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tracked {
    Process,
    Parser,
}

/// Reads the file's leaks and adds them to the collector's sites.
pub(super) fn find(collector: &mut Collector, program: &Program<'_>) {
    let mut finder = Finder {
        c: collector,
        parents: Vec::new(),
    };
    finder.visit_program(program);
}

struct Finder<'a, 'c> {
    c: &'c mut Collector,
    /// The open nodes, from the program to the parent of the current node.
    parents: Vec<AstKind<'a>>,
}

impl<'a> Visit<'a> for Finder<'a, '_> {
    fn enter_node(&mut self, kind: AstKind<'a>) {
        self.check(kind);
        self.parents.push(kind);
    }

    fn leave_node(&mut self, _kind: AstKind<'a>) {
        self.parents.pop();
    }

    // Type positions hold no value.
    fn visit_ts_type_annotation(&mut self, _it: &TSTypeAnnotation<'a>) {}

    fn visit_ts_type_query(&mut self, _it: &TSTypeQuery<'a>) {}

    fn visit_ts_type_alias_declaration(&mut self, _it: &TSTypeAliasDeclaration<'a>) {}

    fn visit_ts_interface_declaration(&mut self, _it: &TSInterfaceDeclaration<'a>) {}

    fn visit_ts_type_parameter_instantiation(&mut self, _it: &TSTypeParameterInstantiation<'a>) {}
}

/// `globalThis.process`, `global.process` (also through `["process"]`).
fn is_global_process(object: &oxc_ast::ast::Expression<'_>, property: Option<&str>) -> bool {
    property == Some("process") && matches!(ident(object), Some("globalThis" | "global"))
}

/// `require("process")` or `require("node:process")`.
fn is_require_process(call: &CallExpression<'_>) -> bool {
    call.common_js_require()
        .is_some_and(|s| package_of(&s.value.display().to_string()) == "process")
}

/// The specifier `"process"` or `"node:process"`.
fn is_process_specifier(source: &oxc_ast::ast::Expression<'_>) -> bool {
    super::syntax::text(source).is_some_and(|s| package_of(&s) == "process")
}

impl<'a> Finder<'a, '_> {
    fn check(&mut self, kind: AstKind<'a>) {
        match kind {
            AstKind::IdentifierReference(id) => self.identifier(id),
            AstKind::StaticMemberExpression(m) => self.static_member(m),
            AstKind::ComputedMemberExpression(m) => self.computed_member(m),
            AstKind::CallExpression(call) => {
                if is_require_process(call) {
                    self.process_use(call.span);
                } else if self.c.parser_call(call, 0) {
                    self.parser_use(call.span);
                }
            }
            AstKind::NewExpression(new) => {
                if self.c.parser_new(new) {
                    self.parser_use(new.span);
                }
            }
            // `await import("process")` reads as `process`; the promise itself
            // (`import("process").then(...)`) leaves without seeing what is read from it.
            AstKind::ImportExpression(import) if is_process_specifier(&import.source) => {
                if self.awaited() {
                    self.process_use(import.span);
                } else {
                    self.c.process_leak(import.span);
                }
            }
            AstKind::VariableDeclarator(d) => self.declarator(d),
            AstKind::ExportFromDeclaration(e) => self.reexport(e),
            AstKind::ExportAllDeclaration(e) => self.reexport_all(e),
            _ => {}
        }
    }

    fn identifier(&mut self, id: &IdentifierReference<'_>) {
        let name = id.name.as_str();
        // A `process` bound in the file without coming from the module
        // (`const process = spawn(...)`) is not the global object.
        let process = self.c.process_names.contains(name)
            || (name == "process" && !self.c.bindings.is_bound(name));
        if process {
            self.process_use(id.span);
        } else if self.c.parser_ident(name) {
            self.parser_use(id.span);
        }
        if self.parent_is_export_specifier() {
            if self.c.env_aliases.contains(name) {
                self.c.unresolved(Family::Env, id.span, ENV_EXPORTED);
            }
            if self.c.argv_names.contains(name) {
                let line = self.c.lines.of(id.span);
                self.c.argv_sites.push((line, ARGV_EXPORTED));
            }
        }
    }

    fn static_member(&mut self, m: &StaticMemberExpression<'_>) {
        if is_global_process(&m.object, Some(m.property.name.as_str())) {
            self.process_use(m.span);
        }
    }

    fn computed_member(&mut self, m: &ComputedMemberExpression<'_>) {
        let key = m.static_property_name();
        if is_global_process(&m.object, key.as_ref().and_then(|k| k.as_str())) {
            self.process_use(m.span);
        }
    }

    /// Is the current node awaited (`await x`, through parentheses)?
    fn awaited(&self) -> bool {
        self.parents
            .iter()
            .rev()
            .find(|p| !matches!(p, AstKind::ParenthesizedExpression(_)))
            .is_some_and(|p| matches!(p, AstKind::AwaitExpression(_)))
    }

    fn parent_is_export_specifier(&self) -> bool {
        matches!(self.parents.last(), Some(AstKind::ExportSpecifier(_)))
    }

    fn process_use(&mut self, span: Span) {
        if !self.consumed(span, Tracked::Process) {
            self.c.process_leak(span);
        }
    }

    fn parser_use(&mut self, span: Span) {
        if !self.consumed(span, Tracked::Parser) {
            let line = self.c.lines.of(span);
            self.c.unresolved_at(Family::Command, line, PARSER_LEAK);
            self.c.unresolved_at(Family::Flag, line, PARSER_LEAK);
        }
    }

    /// `export const env = process.env`: the alias leaves the file.
    fn declarator(&mut self, d: &VariableDeclarator<'_>) {
        let index = self.parents.len();
        let exported = self.exported(index);
        if exported
            && matches!(d.id, BindingPattern::BindingIdentifier(_))
            && d.init.as_ref().is_some_and(|e| self.c.is_env_object(e))
        {
            self.c.unresolved(Family::Env, d.span, ENV_EXPORTED);
        }
    }

    /// `export { env, argv } from "process"`.
    fn reexport(&mut self, e: &ExportFromDeclaration<'_>) {
        if package_of(&e.source.value.display().to_string()) != "process" {
            return;
        }
        for specifier in &e.specifiers {
            let local = match &specifier.local {
                ModuleExportName::IdentifierName(n) => n.name.as_str(),
                ModuleExportName::IdentifierReference(n) => n.name.as_str(),
                ModuleExportName::StringLiteral(s) => s.value.as_str().unwrap_or_default(),
            };
            match local {
                "env" => self.c.unresolved(Family::Env, specifier.span, ENV_EXPORTED),
                "argv" => {
                    let line = self.c.lines.of(specifier.span);
                    self.c.argv_sites.push((line, ARGV_EXPORTED));
                }
                "default" => self.c.process_leak(specifier.span),
                // The other members of `process` (`cwd`, `platform`...) do not carry the surface.
                _ => {}
            }
        }
    }

    /// `export * from "process"`.
    fn reexport_all(&mut self, e: &ExportAllDeclaration<'_>) {
        if package_of(&e.source.value.display().to_string()) == "process" {
            self.c.process_leak(e.span);
        }
    }

    /// Is the declarator open at `index` in `parents` (or the current node if `index` is the
    /// length) part of an `export const ...`?
    fn exported(&self, index: usize) -> bool {
        index >= 2
            && matches!(
                self.parents.get(index - 1),
                Some(AstKind::VariableDeclaration(_))
            )
            && matches!(
                self.parents.get(index - 2),
                Some(AstKind::ExportDeclaration(_))
            )
    }

    /// Is the value at `span` consumed by a recognized form? Go up the parents through
    /// parentheses, type assertions, `await` and `?.`, up to the first that decides.
    fn consumed(&self, span: Span, tracked: Tracked) -> bool {
        let mut child = span;
        for (index, parent) in self.parents.iter().enumerate().rev().take(MAX_DEPTH) {
            match parent {
                AstKind::ParenthesizedExpression(_)
                | AstKind::TSAsExpression(_)
                | AstKind::TSSatisfiesExpression(_)
                | AstKind::TSNonNullExpression(_)
                | AstKind::TSTypeAssertion(_)
                | AstKind::TSInstantiationExpression(_)
                | AstKind::ChainExpression(_)
                | AstKind::AwaitExpression(_) => child = parent.span(),
                AstKind::StaticMemberExpression(m) => return m.object.span() == child,
                AstKind::PrivateFieldExpression(m) => return m.object.span() == child,
                AstKind::ComputedMemberExpression(m) => {
                    // `process[name]` can read `env` or `argv`.
                    return m.object.span() == child
                        && (tracked == Tracked::Parser || m.static_property_name().is_some());
                }
                AstKind::CallExpression(call) => {
                    return call.callee.span() == child
                        || (tracked == Tracked::Parser
                            && method(call).as_deref() == Some("addCommand"));
                }
                AstKind::VariableDeclarator(d) => {
                    let is_init = d.init.as_ref().is_some_and(|e| e.span() == child);
                    return !is_init
                        || (matches!(
                            d.id,
                            BindingPattern::BindingIdentifier(_) | BindingPattern::ObjectPattern(_)
                        ) && !self.exported(index));
                }
                AstKind::AssignmentExpression(a) => {
                    return a.right.span() != child
                        || matches!(a.left, AssignmentTarget::AssignmentTargetIdentifier(_));
                }
                // Tests and comparisons: `typeof process`, `!process`, `process === undefined`.
                AstKind::UnaryExpression(_)
                | AstKind::BinaryExpression(_)
                | AstKind::IfStatement(_)
                | AstKind::WhileStatement(_)
                | AstKind::DoWhileStatement(_) => return true,
                AstKind::LogicalExpression(l) => {
                    return l.operator == LogicalOperator::And && l.left.span() == child;
                }
                AstKind::ConditionalExpression(c) => return c.test.span() == child,
                AstKind::SequenceExpression(s) => {
                    return s.expressions.last().is_some_and(|e| e.span() != child);
                }
                // A discarded value. The brace-less body of an arrow function
                // (`() => value`) has the function itself as its parent: it returns the value.
                AstKind::ExpressionStatement(_) => return true,
                _ => return false,
            }
        }
        false
    }
}
