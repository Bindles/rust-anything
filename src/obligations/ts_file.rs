//! Reading of a TS/JS file for the registry: everything it exports and names, what it exports
//! without being able to name it, and every `throw` with the function that contains it.
//!
//! The exported functions come from `exported_functions` (one source of truth with the bridge);
//! the rest (values, enums, classes, namespaces, `export default`, re-exports, CommonJS) comes
//! from the AST read here, in one pass for the exports and one for the rest.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use oxc_allocator::Allocator;
use oxc_ast::ast::{
    Argument, AssignmentExpression, AssignmentTarget, BindingPattern, CallExpression, Class,
    ClassElement, Declaration, ExportAllDeclaration, ExportDefaultDeclaration,
    ExportDefaultDeclarationKind, ExportFromDeclaration, Expression, Function, IdentifierReference,
    MethodDefinition, MethodDefinitionKind, ObjectExpression, ObjectProperty, ObjectPropertyKind,
    PropertyDefinition, PropertyKey, Statement, StaticMemberExpression, TSAccessibility,
    TSNamespaceDeclaration, TSNamespaceDeclarationBody, ThrowStatement, VariableDeclarator,
};
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_span::{GetSpan, SourceType};
use oxc_syntax::scope::ScopeFlags;
use regex::Regex;

use super::facts::{FileFacts, Lines, MAX_DEPTH, Named, Raise, collapse, dedupe_last, normalize};

/// The extensions a relative import may omit or rewrite (`./x.js` for `x.ts`).
const EXTENSIONS: [&str; 8] = ["ts", "tsx", "mts", "cts", "js", "jsx", "mjs", "cjs"];

static EXTENSION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\.(?:[cm]?[jt]s|[jt]sx)$").expect("valid regex"));

/// The paths that `specifier`, written in `file`, can stand for: as is, with an extension added
/// or rewritten, or as a folder holding `index`. Empty when it would leave the root.
pub(super) fn candidates(file: &str, specifier: &str) -> Vec<String> {
    let dir = file.rsplit_once('/').map_or("", |(d, _)| d);
    match normalize(&format!("{dir}/{specifier}")) {
        Some(base) => expand(&base),
        None => Vec::new(),
    }
}

/// The paths that a path without an extension, already from the root, can stand for.
pub(super) fn expand(base: &str) -> Vec<String> {
    let base = base.to_string();
    let bare = EXTENSION.replace(&base, "").to_string();
    let mut out = vec![base.clone()];
    for stem in [&base, &bare] {
        for ext in EXTENSIONS {
            out.push(format!("{stem}.{ext}"));
            out.push(format!("{stem}/index.{ext}"));
        }
    }
    out
}

/// Whether `specifier`, written in `file`, points to a file of the inventory (`known`).
pub(super) fn resolves(file: &str, specifier: &str, known: &HashSet<String>) -> bool {
    candidates(file, specifier)
        .iter()
        .any(|c| known.contains(c))
}

fn is_relative(specifier: &str) -> bool {
    specifier.starts_with("./") || specifier.starts_with("../")
}

/// Nesting of parentheses, brackets and braces beyond which a file is not given to the parser: a
/// level there costs more stack than the byte that opens it reserves (`on_stack_for`).
const MAX_BRACKET_NESTING: usize = 1000;

/// The line where the open parentheses, brackets and braces exceed `MAX_BRACKET_NESTING`.
/// An estimate that also counts those inside strings and comments: being wrong this way costs
/// one site too many, never a file read halfway. Angle brackets do not count: `a < b` closes
/// none, and an ordinary file would pass the limit through comparisons alone.
fn nests_too_deep(source: &str) -> Option<u32> {
    let mut depth = 0usize;
    let mut line = 1u32;
    for byte in source.bytes() {
        match byte {
            b'\n' => line += 1,
            b'(' | b'[' | b'{' => {
                depth += 1;
                if depth > MAX_BRACKET_NESTING {
                    return Some(line);
                }
            }
            b')' | b']' | b'}' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    None
}

/// What `read` knows about a TS/JS file.
pub(super) fn read(path: &str, source: &str) -> FileFacts {
    // The parser descends recursively: a file whose brackets nest too deep would overflow the
    // stack before this reader sees a single node.
    if let Some(line) = nests_too_deep(source) {
        return FileFacts {
            unreadable: vec![(
                line,
                format!(
                    "the file nests brackets deeper than {MAX_BRACKET_NESTING} levels: it is not read"
                ),
            )],
            ..FileFacts::default()
        };
    }
    super::facts::on_stack_for(source, &|| read_file(path, source))
}

fn read_file(path: &str, source: &str) -> FileFacts {
    let source_type = SourceType::from_path(path).unwrap_or_else(|_| SourceType::ts());
    let allocator = Allocator::default();
    let ret = Parser::new(&allocator, source, source_type).parse();
    let lines = Lines::new(source);

    let functions: Vec<Named> = super::super::ts::exports::exported_functions(path, source)
        .into_iter()
        .map(|f| Named::new(f.name, f.line, None))
        .collect();
    let function_names: HashSet<String> = functions.iter().map(|f| f.name.clone()).collect();

    let mut module = Module {
        lines: &lines,
        functions: &function_names,
        locals: HashMap::new(),
        named: Vec::new(),
        unresolved: Vec::new(),
        relative: Vec::new(),
    };
    module.collect_locals(&ret.program.body);
    for statement in &ret.program.body {
        module.statement(statement);
    }

    let top_expressions: HashSet<(u32, u32)> = ret
        .program
        .body
        .iter()
        .filter_map(|s| match s {
            Statement::ExpressionStatement(e) => {
                Some((e.expression.span().start, e.expression.span().end))
            }
            _ => None,
        })
        .collect();
    let local_classes: HashSet<String> = module
        .locals
        .iter()
        .filter(|(_, l)| matches!(l, Local::Class(_)))
        .map(|(name, _)| name.clone())
        .collect();
    let mut walk = Walk {
        source,
        lines: &lines,
        local_classes,
        top_expressions,
        handled: HashSet::new(),
        named: Vec::new(),
        unresolved: Vec::new(),
        raises: Vec::new(),
        owners: Vec::new(),
        classes: Vec::new(),
        pending: None,
        depth: 0,
        unreadable: Vec::new(),
    };
    walk.visit_program(&ret.program);

    // A CommonJS assignment read here replaces what `exported_functions` says about it: it gives
    // the line of the assignment and, for a reassignment, the last one wins.
    let commonjs: HashSet<&str> = walk.named.iter().map(|n| n.name.as_str()).collect();
    let mut named: Vec<Named> = functions
        .into_iter()
        .filter(|f| !commonjs.contains(f.name.as_str()))
        .collect();
    named.extend(module.named);
    named.extend(walk.named);
    let mut unresolved = module.unresolved;
    unresolved.extend(walk.unresolved);
    FileFacts {
        parse_errors: ret.diagnostics.len(),
        named: dedupe_last(named),
        unresolved,
        relative_reexports: module.relative,
        raises: walk.raises,
        unreadable: walk.unreadable,
    }
}

/// A name declared at file level, to resolve `export { x }`.
enum Local<'p, 'a> {
    Class(&'p Class<'a>),
    Value,
    Enum,
    Function,
}

/// The `export ...` exports at file level.
struct Module<'p, 'a, 'm> {
    lines: &'m Lines,
    /// The functions that `exported_functions` already listed.
    functions: &'m HashSet<String>,
    locals: HashMap<String, Local<'p, 'a>>,
    named: Vec<Named>,
    unresolved: Vec<(u32, String)>,
    relative: Vec<(u32, String)>,
}

/// The names a binding pattern declares. `false` when the pattern is deeper than the bound: the
/// names below it are not read.
fn binding_names(pattern: &BindingPattern, out: &mut Vec<String>, depth: usize) -> bool {
    if depth >= MAX_DEPTH {
        return false;
    }
    let mut complete = true;
    match pattern {
        BindingPattern::BindingIdentifier(id) => out.push(id.name.to_string()),
        BindingPattern::ObjectPattern(object) => {
            for property in &object.properties {
                complete &= binding_names(&property.value, out, depth + 1);
            }
            if let Some(rest) = &object.rest {
                complete &= binding_names(&rest.argument, out, depth + 1);
            }
        }
        BindingPattern::ArrayPattern(array) => {
            for element in array.elements.iter().flatten() {
                complete &= binding_names(element, out, depth + 1);
            }
            if let Some(rest) = &array.rest {
                complete &= binding_names(&rest.argument, out, depth + 1);
            }
        }
        BindingPattern::AssignmentPattern(assignment) => {
            complete &= binding_names(&assignment.left, out, depth + 1);
        }
    }
    complete
}

fn is_function_value(init: Option<&Expression>) -> bool {
    matches!(
        init,
        Some(Expression::ArrowFunctionExpression(_) | Expression::FunctionExpression(_))
    )
}

/// The name of a key written out in full, `None` for a computed key.
fn static_key(key: &PropertyKey) -> Option<String> {
    key.static_name()
        .and_then(|n| n.as_str().map(str::to_string))
}

impl<'p, 'a> Module<'p, 'a, '_> {
    fn collect_locals(&mut self, body: &'p [Statement<'a>]) {
        for statement in body {
            match statement {
                Statement::ClassDeclaration(c) => {
                    if let Some(id) = &c.id {
                        self.locals.insert(id.name.to_string(), Local::Class(c));
                    }
                }
                Statement::VariableDeclaration(v) => {
                    for declarator in &v.declarations {
                        let mut names = Vec::new();
                        binding_names(&declarator.id, &mut names, 0);
                        for name in names {
                            self.locals.insert(name, Local::Value);
                        }
                    }
                }
                Statement::TSEnumDeclaration(e) => {
                    self.locals.insert(e.id.name.to_string(), Local::Enum);
                }
                Statement::FunctionDeclaration(f) => {
                    if let Some(id) = &f.id {
                        self.locals.insert(id.name.to_string(), Local::Function);
                    }
                }
                _ => {}
            }
        }
    }

    fn push(&mut self, name: String, line: u32, detail: Option<&str>) {
        self.named.push(Named::new(name, line, detail));
    }

    fn unresolve(&mut self, line: u32, reason: String) {
        self.unresolved.push((line, reason));
    }

    fn statement(&mut self, statement: &'p Statement<'a>) {
        let line = self.lines.at(statement.span().start);
        match statement {
            Statement::ExportDeclaration(e) => self.declaration(&e.declaration, "", true, line),
            Statement::ExportNamedDeclaration(e) if !e.export_kind.is_type() => {
                for spec in e.specifiers.iter().filter(|s| !s.export_kind.is_type()) {
                    self.listed(&spec.local.name(), &spec.exported.name(), line);
                }
            }
            Statement::ExportFromDeclaration(e) if !e.export_kind.is_type() => {
                self.reexport_named(e, line);
            }
            Statement::ExportAllDeclaration(e) if !e.export_kind.is_type() => self.all(e, line),
            Statement::ExportDefaultDeclaration(e) => self.default(e, line),
            Statement::TSExportAssignment(e) => match &e.expression {
                Expression::Identifier(id) => {
                    self.push(
                        "default".into(),
                        line,
                        Some(&format!("export = {}", id.name)),
                    );
                    if let Some(Local::Class(class)) = self.locals.get(id.name.as_str()) {
                        let class: &Class = class;
                        self.class_members(class, "default");
                    }
                }
                Expression::FunctionExpression(_)
                | Expression::ArrowFunctionExpression(_)
                | Expression::ClassExpression(_)
                | Expression::ObjectExpression(_) => {
                    self.push("default".into(), line, Some("export ="));
                }
                _ => self.unresolve(
                    line,
                    "`export =` of an expression the scan cannot read".into(),
                ),
            },
            // Types only, or imports: no surface at run time.
            Statement::ExportNamedDeclaration(_)
            | Statement::ExportFromDeclaration(_)
            | Statement::ExportAllDeclaration(_)
            | Statement::TSNamespaceExportDeclaration(_)
            | Statement::ImportDeclaration(_) => {}
            // An export form that is not known does not vanish in silence.
            other if other.as_module_declaration().is_some() => {
                self.unresolve(line, "a module declaration the scan does not handle".into());
            }
            // A statement that is not a module declaration exports nothing this way; the
            // CommonJS exports it contains are read by `Walk`.
            _ => {}
        }
    }

    /// `export { local as exported }`.
    fn listed(&mut self, local: &str, exported: &str, line: u32) {
        if self.functions.contains(exported) {
            return;
        }
        match self.locals.get(local) {
            Some(Local::Class(class)) => {
                let class: &Class = class;
                self.class(class, exported, line);
            }
            Some(Local::Enum) => self.push(exported.to_string(), line, Some("enum")),
            Some(Local::Value) => self.push(exported.to_string(), line, Some("value")),
            Some(Local::Function) => self.push(exported.to_string(), line, None),
            None => self.push(exported.to_string(), line, Some("binding")),
        }
    }

    fn reexport_named(&mut self, e: &ExportFromDeclaration, line: u32) {
        let source = e.source.value.display().to_string();
        for spec in e.specifiers.iter().filter(|s| !s.export_kind.is_type()) {
            let (local, exported) = (
                spec.local.name().to_string(),
                spec.exported.name().to_string(),
            );
            self.push(
                exported,
                line,
                Some(&format!("re-export of {local} from '{source}'")),
            );
        }
    }

    fn all(&mut self, e: &ExportAllDeclaration, line: u32) {
        let source = e.source.value.display().to_string();
        match (&e.exported, is_relative(&source)) {
            (Some(ns), _) => self.unresolve(
                line,
                format!(
                    "`export * as {} from '{source}'` re-exports names this scan does not list",
                    ns.name()
                ),
            ),
            (None, true) => self.relative.push((line, source)),
            (None, false) => self.unresolve(
                line,
                format!("`export * from '{source}'` re-exports names this scan does not list"),
            ),
        }
    }

    fn default(&mut self, e: &ExportDefaultDeclaration, line: u32) {
        match &e.declaration {
            ExportDefaultDeclarationKind::FunctionDeclaration(f) => {
                let local = f.id.as_ref().map(|i| i.name.to_string());
                self.named.push(Named {
                    name: "default".into(),
                    line,
                    detail: local,
                });
            }
            ExportDefaultDeclarationKind::ClassDeclaration(class) => {
                let local = class.id.as_ref().map(|i| i.name.to_string());
                self.named.push(Named {
                    name: "default".into(),
                    line,
                    detail: local,
                });
                let before = self.named.len();
                self.class_members(class, "default");
                debug_assert!(self.named.len() >= before);
            }
            // An interface is a type: nothing at run time.
            ExportDefaultDeclarationKind::TSInterfaceDeclaration(_) => {}
            other => {
                let local = match other.as_expression() {
                    Some(Expression::Identifier(id)) => Some(id.name.to_string()),
                    _ => None,
                };
                let class = match local.as_deref().and_then(|l| self.locals.get(l)) {
                    Some(Local::Class(class)) => Some(*class),
                    _ => None,
                };
                self.named.push(Named {
                    name: "default".into(),
                    line,
                    detail: local,
                });
                if let Some(class) = class {
                    self.class_members(class, "default");
                }
            }
        }
    }

    /// An exported declaration. `top`: at file level, where `exported_functions` already listed
    /// the functions; inside a namespace, they are listed here.
    fn declaration(&mut self, declaration: &Declaration, prefix: &str, top: bool, line: u32) {
        match declaration {
            Declaration::VariableDeclaration(v) if !v.declare => {
                for declarator in &v.declarations {
                    let mut names = Vec::new();
                    if !binding_names(&declarator.id, &mut names, 0) {
                        self.unresolve(line, "a binding pattern nested too deeply to read".into());
                    }
                    let function = is_function_value(declarator.init.as_ref())
                        && matches!(declarator.id, BindingPattern::BindingIdentifier(_));
                    if function && top {
                        continue;
                    }
                    let detail = if function { None } else { Some("value") };
                    for name in names {
                        self.push(format!("{prefix}{name}"), line, detail);
                    }
                }
            }
            Declaration::FunctionDeclaration(f) if !top && !f.declare && f.body.is_some() => {
                if let Some(id) = &f.id {
                    self.push(format!("{prefix}{}", id.name), line, None);
                }
            }
            Declaration::ClassDeclaration(c) if !c.declare => {
                if let Some(id) = &c.id {
                    self.class(c, &format!("{prefix}{}", id.name), line);
                }
            }
            Declaration::TSEnumDeclaration(e) if !e.declare => {
                self.push(format!("{prefix}{}", e.id.name), line, Some("enum"));
            }
            Declaration::TSNamespaceDeclaration(ns) if !ns.declare => {
                self.namespace(ns, prefix, line);
            }
            Declaration::TSImportEqualsDeclaration(_) => {
                self.unresolve(line, "`export import` alias is not listed".into());
            }
            // Ambient declarations, types: no surface at run time. The forms are named one by one
            // so that a variant added to `Declaration` breaks the build.
            Declaration::VariableDeclaration(_)
            | Declaration::FunctionDeclaration(_)
            | Declaration::ClassDeclaration(_)
            | Declaration::TSEnumDeclaration(_)
            | Declaration::TSNamespaceDeclaration(_)
            | Declaration::TSTypeAliasDeclaration(_)
            | Declaration::TSInterfaceDeclaration(_)
            | Declaration::TSExternalModuleDeclaration(_)
            | Declaration::TSGlobalDeclaration(_) => {}
        }
    }

    fn namespace(&mut self, ns: &TSNamespaceDeclaration, prefix: &str, line: u32) {
        // The depth of a namespace is read from its dotted prefix.
        if prefix.matches('.').count() >= MAX_DEPTH {
            self.unresolve(line, "namespaces nested too deeply to read".into());
            return;
        }
        let inner = format!("{prefix}{}.", ns.id.name);
        let before = self.named.len();
        match &ns.body {
            TSNamespaceDeclarationBody::TSModuleBlock(block) => {
                for statement in &block.body {
                    if let Statement::ExportDeclaration(e) = statement {
                        let at = self.lines.at(statement.span().start);
                        self.declaration(&e.declaration, &inner, false, at);
                    }
                }
            }
            TSNamespaceDeclarationBody::TSNamespaceDeclaration(nested) => {
                self.namespace(nested, &inner, line);
            }
        }
        if self.named.len() == before {
            self.push(format!("{prefix}{}", ns.id.name), line, Some("namespace"));
        }
    }

    /// An exported class: its public members, or the class itself when it has none.
    fn class(&mut self, class: &Class, name: &str, line: u32) {
        let before = self.named.len();
        self.class_members(class, name);
        if self.named.len() == before {
            self.push(name.to_string(), line, Some("class"));
        }
    }

    fn class_members(&mut self, class: &Class, name: &str) {
        for element in &class.body.body {
            match element {
                ClassElement::MethodDefinition(m) => self.method(m, name),
                ClassElement::PropertyDefinition(p) => self.property(p, name),
                ClassElement::AccessorProperty(a) => {
                    if !hidden(&a.key, None) {
                        self.member(&a.key, name, a.span.start, "accessor");
                    }
                }
                // A `static {}` block has no name (what it throws is read by `Walk`); an index
                // signature is a type.
                ClassElement::StaticBlock(_) | ClassElement::TSIndexSignature(_) => {}
            }
        }
    }

    fn method(&mut self, m: &MethodDefinition, class: &str) {
        if hidden(&m.key, m.accessibility) {
            return;
        }
        let kind = match (m.kind, m.r#static) {
            (MethodDefinitionKind::Constructor, _) => {
                let line = self.lines.at(m.span.start);
                self.push(format!("{class}.constructor"), line, Some("constructor"));
                return;
            }
            (MethodDefinitionKind::Get, _) => "getter",
            (MethodDefinitionKind::Set, _) => "setter",
            (MethodDefinitionKind::Method, true) => "static method",
            (MethodDefinitionKind::Method, false) => "method",
        };
        self.member(&m.key, class, m.span.start, kind);
    }

    fn property(&mut self, p: &PropertyDefinition, class: &str) {
        if hidden(&p.key, p.accessibility) {
            return;
        }
        let kind = if p.r#static { "static field" } else { "field" };
        self.member(&p.key, class, p.span.start, kind);
    }

    fn member(&mut self, key: &PropertyKey, class: &str, offset: u32, kind: &str) {
        let line = self.lines.at(offset);
        match static_key(key) {
            Some(name) => self.push(format!("{class}.{name}"), line, Some(kind)),
            None => self.unresolve(line, format!("a computed member name in `{class}`")),
        }
    }
}

/// A private member is not a surface.
fn hidden(key: &PropertyKey, accessibility: Option<TSAccessibility>) -> bool {
    key.is_private_identifier()
        || matches!(
            accessibility,
            Some(TSAccessibility::Private | TSAccessibility::Protected)
        )
}

/// The walk over the whole AST: CommonJS assignments at any depth and the `throw`s.
struct Walk<'s> {
    source: &'s str,
    lines: &'s Lines,
    local_classes: HashSet<String>,
    /// The expressions that are statements at file level.
    top_expressions: HashSet<(u32, u32)>,
    /// The references to `exports` or `module.exports` whose use is understood.
    handled: HashSet<u32>,
    named: Vec<Named>,
    unresolved: Vec<(u32, String)>,
    raises: Vec<Raise>,
    /// The enclosing named functions; an anonymous function adds none.
    owners: Vec<String>,
    classes: Vec<Option<String>>,
    /// The name that the construct that just opened gives to the function it contains.
    pending: Option<String>,
    /// Nesting depth of the expressions, statements and types already descended.
    depth: usize,
    unreadable: Vec<(u32, String)>,
}

/// Start of the expression if it is `exports` or `module.exports`.
fn exports_ref(e: &Expression) -> Option<u32> {
    match e {
        Expression::Identifier(id) if id.name == "exports" => Some(id.span.start),
        Expression::StaticMemberExpression(m) if is_module_exports(m) => Some(m.span.start),
        _ => None,
    }
}

fn is_module_exports(m: &StaticMemberExpression) -> bool {
    m.property.name == "exports"
        && matches!(&m.object, Expression::Identifier(o) if o.name == "module")
}

fn is_function(e: &Expression) -> bool {
    matches!(
        e,
        Expression::ArrowFunctionExpression(_) | Expression::FunctionExpression(_)
    )
}

/// The static start of a computed specifier is a relative path (`./${name}`, `'./' + x`).
fn relative_head(e: &Expression) -> bool {
    let relative = |s: &str| s.starts_with("./") || s.starts_with("../");
    match e {
        Expression::StringLiteral(s) => relative(&s.value.display().to_string()),
        Expression::TemplateLiteral(t) => t
            .quasis
            .first()
            .is_some_and(|q| relative(q.value.raw.as_str())),
        Expression::BinaryExpression(b) => relative_head(&b.left),
        Expression::ParenthesizedExpression(p) => relative_head(&p.expression),
        _ => false,
    }
}

impl Walk<'_> {
    /// An explicit stop other than a `throw`: `process.exit(2)`, `Promise.reject(...)`,
    /// `ctx.throw(...)`. `exit(0)` and `exit()` are a normal exit.
    fn explicit_failure(&mut self, call: &CallExpression) {
        let Expression::StaticMemberExpression(callee) = &call.callee else {
            return;
        };
        let Expression::Identifier(object) = &callee.object else {
            return;
        };
        let fails = match (object.name.as_str(), callee.property.name.as_str()) {
            ("process" | "Deno", "exit") => {
                match call.arguments.first().and_then(Argument::as_expression) {
                    None => false,
                    Some(Expression::NumericLiteral(n)) => n.value != 0.0,
                    Some(_) => true,
                }
            }
            ("Promise", "reject") | ("ctx", "throw") => true,
            _ => false,
        };
        if fails {
            self.raises.push(Raise {
                owner: self.owner(),
                line: self.line(call.span.start),
                statement: self.text(call.span.start, call.span.end),
            });
        }
    }

    fn too_deep(&mut self, offset: u32) {
        // Once per file: the rest below is not read either.
        if !self
            .unreadable
            .iter()
            .any(|(_, r)| r.starts_with("the file nests"))
        {
            let line = self.line(offset);
            self.unreadable.push((
                line,
                format!(
                    "the file nests deeper than {MAX_DEPTH} levels: the part below is not read"
                ),
            ));
        }
    }

    /// An `import(...)` or a `require(...)` whose specifier is not a string literal: the import
    /// scanner does not list it, so the closure does not follow it. Relative, it loads a file of
    /// the repository; otherwise a module that nobody names (plugin, command loaded by its
    /// name), which can also belong to the repository.
    fn computed_import(&mut self, offset: u32, specifier: &Expression) {
        let line = self.line(offset);
        let reason = if relative_head(specifier) {
            "a relative import whose specifier is not a literal: the file it loads is not read"
        } else {
            "an import whose specifier is not a literal: the module it loads is not known"
        };
        self.unreadable.push((line, reason.to_string()));
    }

    fn line(&self, offset: u32) -> u32 {
        self.lines.at(offset)
    }

    fn unresolve(&mut self, offset: u32, reason: &str) {
        let line = self.line(offset);
        self.unresolved.push((line, reason.to_string()));
    }

    /// A named CommonJS export, if it is written at file level.
    fn exported(&mut self, name: String, offset: u32, top: bool) {
        if top {
            let line = self.line(offset);
            self.named.push(Named::new(name, line, Some("commonjs")));
        } else {
            self.unresolve(
                offset,
                &format!("`{name}` is exported inside a function or block"),
            );
        }
    }

    fn properties(&mut self, object: &ObjectExpression, top: bool) {
        for property in &object.properties {
            match property {
                ObjectPropertyKind::ObjectProperty(p) => match static_key(&p.key) {
                    Some(name) => self.exported(name, p.span.start, top),
                    None => self.unresolve(p.span.start, "a computed key in an exported object"),
                },
                ObjectPropertyKind::SpreadProperty(s) => {
                    self.unresolve(s.span.start, "a spread in an exported object");
                }
            }
        }
    }

    fn module_exports(&mut self, right: &Expression, offset: u32, top: bool) {
        match right {
            Expression::ObjectExpression(object) => self.properties(object, top),
            Expression::CallExpression(call) if is_require(call) => {
                self.unresolve(offset, "`module.exports` re-exports a `require(...)`");
            }
            _ => self.exported("default".into(), offset, top),
        }
    }

    fn text(&self, start: u32, end: u32) -> String {
        collapse(&self.source[start as usize..end as usize])
    }

    fn owner(&self) -> String {
        self.owners
            .last()
            .cloned()
            .unwrap_or_else(|| "(module)".to_string())
    }
}

fn is_require(call: &CallExpression) -> bool {
    matches!(&call.callee, Expression::Identifier(id) if id.name == "require")
}

impl<'a> Visit<'a> for Walk<'_> {
    fn visit_throw_statement(&mut self, it: &ThrowStatement<'a>) {
        self.raises.push(Raise {
            owner: self.owner(),
            line: self.line(it.span.start),
            statement: self.text(it.span.start, it.span.end),
        });
        walk::walk_throw_statement(self, it);
    }

    fn visit_function(&mut self, it: &Function<'a>, flags: ScopeFlags) {
        let name = it
            .id
            .as_ref()
            .map(|i| i.name.to_string())
            .or_else(|| self.pending.take());
        self.pending = None;
        let named = name.is_some();
        self.owners.extend(name);
        walk::walk_function(self, it, flags);
        if named {
            self.owners.pop();
        }
    }

    fn visit_arrow_function_expression(&mut self, it: &oxc_ast::ast::ArrowFunctionExpression<'a>) {
        let name = self.pending.take();
        let named = name.is_some();
        self.owners.extend(name);
        walk::walk_arrow_function_expression(self, it);
        if named {
            self.owners.pop();
        }
    }

    fn visit_class(&mut self, it: &Class<'a>) {
        self.pending = None;
        self.classes
            .push(it.id.as_ref().map(|i| i.name.to_string()));
        walk::walk_class(self, it);
        self.classes.pop();
    }

    fn visit_method_definition(&mut self, it: &MethodDefinition<'a>) {
        let name = static_key(&it.key).unwrap_or_else(|| "(computed)".to_string());
        self.pending = Some(match self.classes.last().cloned().flatten() {
            Some(class) => format!("{class}.{name}"),
            None => name,
        });
        walk::walk_method_definition(self, it);
        self.pending = None;
    }

    fn visit_property_definition(&mut self, it: &PropertyDefinition<'a>) {
        if it.value.as_ref().is_some_and(is_function)
            && let Some(name) = static_key(&it.key)
        {
            self.pending = Some(match self.classes.last().cloned().flatten() {
                Some(class) => format!("{class}.{name}"),
                None => name,
            });
        }
        walk::walk_property_definition(self, it);
        self.pending = None;
    }

    fn visit_object_property(&mut self, it: &ObjectProperty<'a>) {
        if is_function(&it.value)
            && let Some(name) = static_key(&it.key)
        {
            self.pending = Some(name);
        }
        walk::walk_object_property(self, it);
        self.pending = None;
    }

    fn visit_variable_declarator(&mut self, it: &VariableDeclarator<'a>) {
        if is_function_value(it.init.as_ref())
            && let BindingPattern::BindingIdentifier(id) = &it.id
        {
            self.pending = Some(id.name.to_string());
        }
        walk::walk_variable_declarator(self, it);
        self.pending = None;
    }

    fn visit_assignment_expression(&mut self, it: &AssignmentExpression<'a>) {
        let top = self.top_expressions.contains(&(it.span.start, it.span.end));
        let offset = it.span.start;
        let mut owner_name = None;
        let mut exported = false;
        match &it.left {
            AssignmentTarget::StaticMemberExpression(m) if is_module_exports(m) => {
                self.handled.insert(m.span.start);
                self.module_exports(&it.right, offset, top);
                exported = true;
            }
            AssignmentTarget::StaticMemberExpression(m) => {
                if let Some(start) = exports_ref(&m.object) {
                    self.handled.insert(start);
                    exported = true;
                    self.exported(m.property.name.to_string(), offset, top);
                    owner_name = Some(m.property.name.to_string());
                } else {
                    owner_name = Some(self.text(m.span.start, m.span.end));
                }
            }
            AssignmentTarget::ComputedMemberExpression(m) => {
                if let Some(start) = exports_ref(&m.object) {
                    self.handled.insert(start);
                    match &m.expression {
                        Expression::StringLiteral(key) => {
                            exported = true;
                            self.exported(key.value.display().to_string(), offset, top);
                            owner_name = Some(key.value.display().to_string());
                        }
                        _ => self.unresolve(offset, "a computed key on `exports`"),
                    }
                }
            }
            // A variable or a pattern: not a property of `exports`. An `exports` that appears
            // there otherwise is picked up by `visit_identifier_reference`.
            _ => {}
        }
        if exported
            && top
            && let Expression::Identifier(id) = it.right.get_inner_expression()
            && self.local_classes.contains(id.name.as_str())
        {
            self.unresolve(
                offset,
                &format!(
                    "the class `{}` is exported by assignment: its methods are not listed",
                    id.name
                ),
            );
        }
        if is_function(&it.right) {
            self.pending = owner_name;
        }
        walk::walk_assignment_expression(self, it);
        self.pending = None;
    }

    fn visit_expression(&mut self, it: &Expression<'a>) {
        if self.depth >= MAX_DEPTH {
            self.too_deep(it.span().start);
            return;
        }
        self.depth += 1;
        walk::walk_expression(self, it);
        self.depth -= 1;
    }

    fn visit_statement(&mut self, it: &Statement<'a>) {
        if self.depth >= MAX_DEPTH {
            self.too_deep(it.span().start);
            return;
        }
        self.depth += 1;
        walk::walk_statement(self, it);
        self.depth -= 1;
    }

    fn visit_ts_type(&mut self, it: &oxc_ast::ast::TSType<'a>) {
        if self.depth >= MAX_DEPTH {
            self.too_deep(it.span().start);
            return;
        }
        self.depth += 1;
        walk::walk_ts_type(self, it);
        self.depth -= 1;
    }

    fn visit_import_expression(&mut self, it: &oxc_ast::ast::ImportExpression<'a>) {
        if !matches!(it.source, Expression::StringLiteral(_)) {
            self.computed_import(it.span.start, &it.source);
        }
        walk::walk_import_expression(self, it);
    }

    fn visit_call_expression(&mut self, it: &CallExpression<'a>) {
        self.explicit_failure(it);
        if matches!(&it.callee, Expression::Identifier(id) if id.name == "eval")
            && !it.arguments.is_empty()
        {
            self.unresolve(
                it.span.start,
                "code is evaluated from a string: the exports it makes are not listed",
            );
        }
        // The first argument of `require`: a string literal is followed by the closure, any
        // other form is a site.
        if matches!(&it.callee, Expression::Identifier(id) if id.name == "require") {
            match it.arguments.first().map(Argument::as_expression) {
                Some(Some(Expression::StringLiteral(_))) => {}
                Some(Some(first)) => self.computed_import(it.span.start, first),
                Some(None) => {
                    let line = self.line(it.span.start);
                    self.unreadable.push((
                        line,
                        "a `require` of a spread argument: the module it loads is not known"
                            .to_string(),
                    ));
                }
                // `require()` without an argument throws at run time and loads nothing.
                None => {}
            }
        }
        if let Expression::StaticMemberExpression(callee) = &it.callee
            && matches!(&callee.object, Expression::Identifier(o) if o.name == "Object")
        {
            let top = self.top_expressions.contains(&(it.span.start, it.span.end));
            let target = it
                .arguments
                .first()
                .and_then(Argument::as_expression)
                .and_then(exports_ref);
            if let Some(start) = target {
                self.handled.insert(start);
                self.object_call(it, callee.property.name.as_str(), top);
            }
        }
        walk::walk_call_expression(self, it);
    }

    fn visit_static_member_expression(&mut self, it: &StaticMemberExpression<'a>) {
        if is_module_exports(it) && !self.handled.contains(&it.span.start) {
            self.unresolve(
                it.span.start,
                "`module.exports` is used in a way the scan cannot follow",
            );
        }
        walk::walk_static_member_expression(self, it);
    }

    fn visit_identifier_reference(&mut self, it: &IdentifierReference<'a>) {
        if it.name == "exports" && !self.handled.contains(&it.span.start) {
            self.unresolve(
                it.span.start,
                "`exports` is used in a way the scan cannot follow",
            );
        }
        walk::walk_identifier_reference(self, it);
    }
}

impl Walk<'_> {
    /// `Object.defineProperty(exports, 'h', ...)` and `Object.assign(module.exports, { a, b })`.
    fn object_call(&mut self, call: &CallExpression, method: &str, top: bool) {
        let offset = call.span.start;
        match method {
            "defineProperty" => match call.arguments.get(1).and_then(Argument::as_expression) {
                Some(Expression::StringLiteral(key)) => {
                    self.exported(key.value.display().to_string(), offset, top);
                }
                _ => self.unresolve(
                    offset,
                    "`Object.defineProperty` on `exports` with a computed key",
                ),
            },
            "assign" => {
                for argument in call.arguments.iter().skip(1) {
                    match argument.as_expression() {
                        Some(Expression::ObjectExpression(object)) => self.properties(object, top),
                        _ => self.unresolve(offset, "`Object.assign` on `exports` with a value that is not an object literal"),
                    }
                }
            }
            _ => self.unresolve(
                offset,
                "`exports` is passed to an `Object` method the scan cannot follow",
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEPTH: usize = 3000;

    fn survives(source: &str) {
        let facts = read("deep.ts", source);
        assert!(
            !facts.unreadable.is_empty(),
            "the guard should have stopped it"
        );
    }

    #[test]
    fn deep_arrays_do_not_overflow_the_stack() {
        survives(&format!(
            "export const a = {}1{};
",
            "[".repeat(DEPTH),
            "]".repeat(DEPTH)
        ));
    }

    #[test]
    fn deep_parentheses_do_not_overflow_the_stack() {
        survives(&format!(
            "export const a = {}1{};
",
            "(".repeat(DEPTH),
            ")".repeat(DEPTH)
        ));
    }

    #[test]
    fn deep_blocks_around_a_throw_do_not_overflow_the_stack() {
        survives(&format!(
            "export function f() {}throw new Error('x'){}
",
            "{ if (x) ".repeat(DEPTH),
            " }".repeat(DEPTH)
        ));
    }

    #[test]
    fn deep_types_do_not_overflow_the_stack() {
        survives(&format!(
            "export type T = {}number{};
",
            "Array<".repeat(DEPTH),
            ">".repeat(DEPTH)
        ));
    }

    #[test]
    fn a_deep_binding_pattern_does_not_overflow_the_stack() {
        survives(&format!(
            "export const {}x{}: any = y;
",
            "{ a: ".repeat(DEPTH),
            " }".repeat(DEPTH)
        ));
    }

    #[test]
    fn nesting_just_under_the_guard_is_read_without_a_crash() {
        let blocks = format!(
            "export function f() {}throw new Error('x'){}
",
            "{ if (x) ".repeat(120),
            " }".repeat(120)
        );
        let facts = read("deep.ts", &blocks);
        assert!(facts.unreadable.is_empty());
        assert_eq!(facts.raises.len(), 1);
        let arrays = format!(
            "export const a = {}1{};
",
            "[".repeat(250),
            "]".repeat(250)
        );
        assert!(read("deep.ts", &arrays).unreadable.is_empty());
    }

    #[test]
    fn a_file_nested_past_the_guard_is_unreadable_not_parsed() {
        let facts = read(
            "deep.ts",
            &format!(
                "export const a = {}1{};
",
                "[".repeat(1200),
                "]".repeat(1200)
            ),
        );
        assert_eq!(facts.unreadable.len(), 1);
        assert_eq!(facts.unreadable[0].0, 1);
        assert!(facts.named.is_empty());
    }

    #[test]
    fn comparisons_do_not_count_as_nesting() {
        // Two thousand `<` that are never closed: an ordinary file, read in full.
        let source = format!(
            "{}export function last() {{ throw new Error('x'); }}\n",
            "for (let i = 0; i < n; i++) {}\n".repeat(2000)
        );
        let facts = read("loops.ts", &source);
        assert!(facts.unreadable.is_empty(), "{:?}", facts.unreadable);
        assert_eq!(facts.named.len(), 1);
        assert_eq!(facts.raises.len(), 1);
    }
}
