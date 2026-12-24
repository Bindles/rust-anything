//! Step 2: scaffold a Rust crate for one unit, with JS bindings and a manifest the later
//! steps read.
//!
//! The crate splits bindings from logic: `src/lib.rs` holds thin `#[napi]` or
//! `#[wasm_bindgen]` wrappers, `src/port.rs` holds the port in plain Rust with
//! `#![forbid(unsafe_code)]`, so it can be tested without a JS runtime.

use crate::walk::Canonical;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};

use crate::analyze::{self, Bridge, Status};
use crate::codegen;
use crate::risks::Risk;
#[cfg(test)]
use crate::ts::exports::local_types;
use crate::ts::exports::{
    ExportedClass, ExportedFn, LocalType, Param, exported_classes, exported_functions,
};

pub const MANIFEST: &str = "rust-anything.json";
pub const SCHEMA: &str = "rust-anything/bridge@1";
/// Ends the "no manifest" error that names the crates under `rust/`; the CLI's `--json` error code
/// and the MCP classifier look for it to call that error `not_bridged` too.
pub const PASS_THE_CRATE: &str = "pass the crate folder, as in";

/// The crate folders under `<dir>/rust` (each with a manifest), sorted and shown relative to the
/// current folder when they are inside it.
fn crates_under_rust(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir.join("rust")) else {
        return Vec::new();
    };
    let here = std::env::current_dir().ok();
    let mut crates: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.join(MANIFEST).is_file())
        .map(
            |p| match here.as_deref().and_then(|h| p.strip_prefix(h).ok()) {
                Some(rel) => rel.to_path_buf(),
                None => p,
            },
        )
        .collect();
    crates.sort();
    crates
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Napi,
    Wasm,
    Pyo3,
    /// `extern "C"` functions with the original names: a drop-in replacement for C code.
    #[serde(rename = "c-abi")]
    CAbi,
    /// A JSON dispatcher over the port, called from a generated Go, Ruby or Java wrapper.
    Ffi,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Napi => "napi-rs",
            Kind::Wasm => "wasm-bindgen",
            Kind::Pyo3 => "PyO3",
            Kind::CAbi => "the C ABI",
            Kind::Ffi => "a JSON dispatcher",
        }
    }

    /// The label naming the language's bridge when it is more specific than the kind.
    pub fn label_for(self, lang: crate::lang::Lang) -> &'static str {
        match (self, Bridge::for_lang(lang)) {
            (Kind::Ffi, Bridge::Cgo) => "cgo, a JSON dispatcher",
            (Kind::Ffi, Bridge::Magnus) => "magnus, a JSON dispatcher",
            (Kind::Ffi, Bridge::Jni) => "JNI, a JSON dispatcher",
            _ => self.label(),
        }
    }
}

/// The global allocator of a crate (`bridge --allocator`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
pub enum Allocator {
    /// mimalloc, built from C with `cc`. Wasm crates keep Rust's default allocator.
    #[default]
    #[serde(rename = "mimalloc")]
    #[value(name = "mimalloc")]
    Mimalloc,
    /// rusty_alloc, a pure-Rust remake of mimalloc: no C compiler, and wasm crates get it too.
    #[serde(rename = "rusty_alloc")]
    #[value(name = "rusty_alloc", alias = "rusty-alloc")]
    RustyAlloc,
}

impl Allocator {
    fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// What a unit's bindings are for once the port is done (`bridge --end-state`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum EndState {
    /// The Rust replaces the original, which is deleted after cut-over.
    Replace,
    /// Callers keep importing the unit through the bindings for good: they are public API.
    Bindings,
    /// The bindings are temporary and are deleted at cut-over.
    Scaffold,
}

impl EndState {
    pub fn name(self) -> &'static str {
        match self {
            Self::Replace => "replace",
            Self::Bindings => "bindings",
            Self::Scaffold => "scaffold",
        }
    }

    /// What is left to do once the port matches, for people reading a report.
    pub fn after_cut_over(self) -> &'static str {
        match self {
            Self::Replace => "delete the original once callers use the Rust",
            Self::Bindings => "the bindings stay as public API: version and document them",
            Self::Scaffold => "delete the bindings at cut-over",
        }
    }
}

/// Records the unit's end state in its manifest.
pub fn set_end_state(crate_dir: &Path, end_state: EndState) -> Result<()> {
    let mut manifest = Manifest::load(crate_dir)?;
    manifest.end_state = Some(end_state);
    manifest.save(crate_dir)
}

/// How a crate folder inside `root` names the repository: `../..` for `<root>/rust/x-rs`.
/// `None` when the crate is outside it, where only an absolute path says where the repository
/// is (and ties the manifest to one machine).
fn relative_root(crate_dir: &Path, root: &Path) -> Option<PathBuf> {
    let inside = crate_dir.strip_prefix(root).ok()?;
    if !inside
        .components()
        .all(|c| matches!(c, std::path::Component::Normal(_)))
    {
        return None;
    }
    let depth = inside.components().count();
    Some(if depth == 0 {
        PathBuf::from(".")
    } else {
        PathBuf::from(vec![".."; depth].join("/"))
    })
}

/// What `bridge` generated; every later step starts from it. A field it does not know is refused,
/// so a misspelled setting (`"mesages": true`) cannot leave a comparison looser than it reads.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub schema: String,
    /// The repository root: absolute, or relative to the crate folder (so a crate kept inside
    /// the repository it ports works in any clone). Resolved when the manifest is loaded.
    pub root: PathBuf,
    /// `root` as written in the file, when it was relative; written back instead of the resolved
    /// path.
    #[serde(skip)]
    pub root_written: Option<PathBuf>,
    pub unit: String,
    #[serde(default)]
    pub language: crate::lang::Lang,
    pub kind: Kind,
    pub crate_name: String,
    /// Exports ported to Rust.
    pub exports: Vec<ExportedFn>,
    /// Exported classes ported to Rust: a struct with `new` and methods.
    #[serde(default)]
    pub classes: Vec<ExportedClass>,
    /// Exports that cannot cross the bridge as they are; they stay in TS and the shadow module
    /// re-exports them from the original.
    #[serde(default)]
    pub js_only: Vec<JsOnly>,
    /// Functions run over many items kept in Rust (`--batch function:param`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub batches: Vec<crate::codegen_batch::Batch>,
    /// The global allocator of the crate (`bridge --allocator`).
    #[serde(default, skip_serializing_if = "Allocator::is_default")]
    pub allocator: Allocator,
    /// Floats match within this relative tolerance (`record --float-tolerance`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub float_tolerance: Option<f64>,
    /// Objects match regardless of key order (`record --ignore-key-order`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ignore_key_order: bool,
    /// Errors match on their message as well as their class (`record --messages`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub messages: bool,
    /// Error text is not compared, also for Go, C and Swift, which compare it by default
    /// (`record --no-messages`): a Go or C error matches any error for the same case, a Swift
    /// error matches on its type. An error against a return, a Swift trap against a thrown error
    /// and a different Go sentinel still differ.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub no_messages: bool,
    /// What the bindings are for once the port is done (`bridge --end-state`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_state: Option<EndState>,
    #[serde(default, skip_serializing_if = "Domain::is_empty")]
    pub domain: Domain,
    /// Path dependencies proved against the original by a named test in this crate: `gate`
    /// leaves them out of `size`, `literals`, `runtime` and `spawns`, pinned to the sources the
    /// test proved. A changed dependency is read like the port again until its pin is renewed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub proved: Vec<ProvedDep>,
}

/// One path dependency proved by a test in the port (`proved` in `rust-anything.json`).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProvedDep {
    /// The dependency's name in `Cargo.toml`.
    pub crate_name: String,
    /// The test that proves it: a `fn` name under `src/` or `tests/`, or a file path such as
    /// `tests/proved.rs`.
    pub test: String,
    /// The dependency's source id when the pin was written. A passing `gate` fills it in when
    /// it is absent; a changed dependency no longer matches and is named with its current id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gate_input_id: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Domain {
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub params: std::collections::BTreeMap<
        String,
        std::collections::BTreeMap<String, Vec<serde_json::Value>>,
    >,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generator: Option<String>,
}

impl Domain {
    pub fn is_empty(&self) -> bool {
        self.params.is_empty() && self.generator.is_none()
    }

    pub fn values(&self, function: &str, param: &str) -> Option<&[serde_json::Value]> {
        self.params
            .get(function)?
            .get(param)
            .map(Vec::as_slice)
            .filter(|v| !v.is_empty())
    }

    pub fn describe(&self) -> Option<String> {
        let mut parts: Vec<String> = self
            .params
            .iter()
            .flat_map(|(f, params)| {
                params.iter().map(move |(p, values)| {
                    format!(
                        "{f}.{p}: {} value{}",
                        values.len(),
                        if values.len() == 1 { "" } else { "s" }
                    )
                })
            })
            .collect();
        if let Some(command) = &self.generator {
            parts.push(format!("generator `{command}`"));
        }
        (!parts.is_empty()).then(|| parts.join(", "))
    }

    pub fn check(&self, m: &Manifest) -> Result<()> {
        for (function, params) in &self.params {
            let Some(f) = m.exports.iter().find(|f| &f.name == function) else {
                bail!(
                    "the domain in {MANIFEST} names `{function}`, which is not a bridged function \
                     of this crate"
                );
            };
            for (param, values) in params {
                if !f.params.iter().any(|p| &p.name == param) {
                    bail!(
                        "the domain in {MANIFEST} names `{function}.{param}`, but `{function}` has \
                         no parameter `{param}`"
                    );
                }
                if values.is_empty() {
                    bail!(
                        "the domain in {MANIFEST} gives `{function}.{param}` no values: list the \
                         values it takes, or remove it"
                    );
                }
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct JsOnly {
    pub name: String,
    pub file: String,
    pub line: u32,
    pub reason: String,
}

/// The local types by name, so that following a type's mentions is a lookup, not a scan of every
/// type in scope (a file importing generated code can have thousands).
struct TypesByName<'a> {
    by_name: std::collections::HashMap<&'a str, &'a LocalType>,
}

// How many `walk` steps this thread ran: the count a timing test cannot give (issue #1058).
// Per thread, not per process: tests run in parallel, and other tests walk types of their own, so a
// shared counter would mix their steps into this one's.
#[cfg(test)]
thread_local! {
    pub(crate) static WALK_STEPS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
pub(crate) fn take_walk_steps() -> usize {
    WALK_STEPS.with(|steps| steps.replace(0))
}

impl<'a> TypesByName<'a> {
    /// The first type of each name, which is the one a linear search finds.
    fn new(types: &'a [LocalType]) -> Self {
        let mut by_name = std::collections::HashMap::new();
        for t in types {
            by_name.entry(t.name.as_str()).or_insert(t);
        }
        Self { by_name }
    }

    /// Why `word`, a name in a type, is not known to be data: a capitalized name that is neither
    /// a built-in data type nor declared in the project (`Logger`, a class, a library's type), or a
    /// project type that mentions one. `None` for anything else, lowercase words included.
    fn opaque(&self, word: &str) -> Option<String> {
        self.opaque_in(word, &mut std::collections::HashSet::new())
            .map(|name| {
                if name == word {
                    format!(
                        "uses `{word}`, a type the bridge cannot see through: a class or library type crosses as a plain JSON object"
                    )
                } else {
                    format!("uses `{word}`, which mentions `{name}`, a class or library type")
                }
            })
    }

    fn opaque_in(
        &self,
        word: &str,
        seen: &mut std::collections::HashSet<String>,
    ) -> Option<String> {
        if !word.starts_with(|c: char| c.is_ascii_uppercase()) || DATA_TYPES.contains(&word) {
            return None;
        }
        let Some(t) = self.by_name.get(word) else {
            return Some(word.to_string());
        };
        if !seen.insert(word.to_string()) {
            return None;
        }
        // The type's own type parameters (`interface Box<T>`) are not mentions.
        let header = t.text.lines().next().unwrap_or("");
        let params: Vec<&str> = header
            .split_once('<')
            .and_then(|(_, rest)| rest.split_once('>'))
            .map(|(p, _)| {
                p.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'))
                    .filter(|w| !w.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        let body = without_literals(&t.text);
        let mut rest = body.as_str();
        while let Some(start) = rest.find(|c: char| c.is_ascii_uppercase()) {
            rest = &rest[start..];
            let end = rest
                .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'))
                .unwrap_or(rest.len());
            let (name, after) = rest.split_at(end);
            let before_ok = body[..body.len() - rest.len()]
                .chars()
                .next_back()
                .is_none_or(|c| !(c.is_alphanumeric() || c == '_' || c == '$' || c == '.'));
            let after = after.trim_start();
            // A property called `Name:` or `Name?:` is a key, not a type.
            let key = after.starts_with(':') || after.starts_with("?:");
            rest = after_name(rest, end);
            if before_ok
                && !key
                && name.len() > 2
                && name != word
                && !params.contains(&name)
                && let Some(found) = self.opaque_in(name, seen)
            {
                return Some(found);
            }
        }
        None
    }

    /// Whether values of the local type `name` can hold functions: the type has a function or
    /// method member, or extends or mentions a type that does.
    fn has_functions(&self, name: &str) -> bool {
        self.walk(name, &mut std::collections::HashSet::new())
    }

    fn has_symbols(&self, name: &str) -> bool {
        self.walk_symbols(name, &mut std::collections::HashSet::new())
    }

    fn walk_symbols<'s>(
        &'s self,
        name: &'s str,
        seen: &mut std::collections::HashSet<&'s str>,
    ) -> bool {
        if !seen.insert(name) {
            return false;
        }
        let Some(t) = self.by_name.get(name) else {
            return false;
        };
        let params = interface_type_params(&t.text);
        let body = local_type_rhs(&t.text);
        let mut keys = property_key_counts(body);
        let clean = without_literals(body);
        let mut after_typeof = false;
        for word in clean
            .split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'))
            .filter(|w| !w.is_empty())
        {
            let is_key = keys.get_mut(word).is_some_and(|n| {
                let key = *n > 0;
                *n = n.saturating_sub(1);
                key
            });
            if is_key {
                after_typeof = false;
                continue;
            }
            if word == "typeof" {
                after_typeof = true;
                continue;
            }
            if std::mem::take(&mut after_typeof) {
                continue;
            }
            if matches!(word, "symbol" | "Symbol") {
                return true;
            }
            if word != name
                && !params.contains(&word)
                && let Some((&next, _)) = self.by_name.get_key_value(word)
                && self.walk_symbols(next, seen)
            {
                return true;
            }
        }
        false
    }

    fn walk<'s>(&'s self, name: &'s str, seen: &mut std::collections::HashSet<&'s str>) -> bool {
        if !seen.insert(name) {
            return false;
        }
        // A type is visited once, whatever the graph: an unwinding walk visits it again per edge,
        // which is the quadratic shape this counts (issue #1058).
        #[cfg(test)]
        WALK_STEPS.with(|steps| steps.set(steps.get() + 1));
        let Some(t) = self.by_name.get(name) else {
            return false;
        };
        let text = &t.text;
        // Members are split by line and by `;`, the declaration's own head (`interface A {`) is
        // dropped, so a one-line `interface Svc { run(x: number): number }` is read too.
        let body = text.split_once('{').map_or("", |(_, body)| body);
        // A method or a call signature has a `(`: one scan rules out a type that has none, before
        // the body is split into members.
        let method = body.contains('(')
            && body.split(['\n', ';']).any(|l| {
                let l = l.trim().trim_start_matches("readonly ").trim();
                let Some((head, _)) = l.split_once('(') else {
                    return false;
                };
                // A call or construct signature (`(x: number): number`, `new (x: number): T`), or a
                // method (`run(x)`, `map<T>(x: T)`, `m?(x)`).
                let head = head.trim();
                let generic_end = head.find('<').unwrap_or(head.len());
                let name = head[..generic_end].trim_end_matches('?');
                // `"run"(x: number): number`: a quoted method name is a method too.
                let quoted =
                    name.len() > 1 && name.starts_with(['"', '\'']) && name.ends_with(['"', '\'']);
                head.is_empty()
                    || head == "new"
                    || quoted
                    || (!name.is_empty()
                        && name
                            .chars()
                            .all(|c| c.is_alphanumeric() || c == '_' || c == '$'))
            });
        if text.contains("=>") || method {
            return true;
        }
        text.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'))
            .filter(|w| !w.is_empty() && *w != name)
            .any(|w| self.walk(w, seen))
    }
}

/// The exported functions of a TS/JS `file` with the types `bridge` judges them by: a sibling
/// `.d.ts` applied, aliases resolved and generic constraints substituted. `analyze` counts
/// bridgeable exports from the same list.
/// Original 1-based declaration line of every exported function and class method in `text`.
pub(crate) fn export_lines(lang: crate::lang::Lang, file: &str, text: &str) -> Vec<(String, u32)> {
    let (functions, classes) = if lang == crate::lang::Lang::Ts {
        (exported_functions(file, text), exported_classes(file, text))
    } else {
        crate::lang::exports(lang, file, text)
    };
    let mut out: Vec<(String, u32)> = functions.into_iter().map(|f| (f.name, f.line)).collect();
    for class in classes {
        out.push((class.name.clone(), class.line));
        for m in class.methods {
            out.push((format!("{}.{}", class.name, m.name), m.line));
            out.push((m.name, m.line));
        }
    }
    out
}

pub fn ts_functions(root: &Path, file: &str, text: &str, types: &[LocalType]) -> Vec<ExportedFn> {
    let mut functions = exported_functions(file, text);
    crate::ts::jsdoc::apply_declarations(root, file, &mut functions);
    let aliases = AliasIndex::new(types);
    for f in &mut functions {
        for p in &mut f.params {
            p.ts_type = resolve_aliases_with(&p.ts_type, &aliases);
        }
        f.returns = resolve_aliases_with(&f.returns, &aliases);
        substitute_constraints(f, types);
    }
    functions
}

/// Why a class has to stay in the source language: its blocker, else the first method (and, for
/// TS/JS, the constructor) that cannot cross. `None` when it can be bridged.
pub fn class_reason(class: &ExportedClass, types: &[LocalType], ts: bool) -> Option<String> {
    let constructor = ts.then(|| ExportedFn {
        name: format!("{} constructor", class.name),
        file: class.file.clone(),
        line: class.line,
        params: class.constructor.clone(),
        returns: "void".into(),
        ..Default::default()
    });
    class.blocker.clone().or_else(|| {
        constructor
            .iter()
            .chain(&class.methods)
            .find_map(|m| signature_reason(m, types).map(|r| format!("`{}`: {r}", m.name)))
    })
}

/// Why an export cannot cross a JS/Rust bridge unchanged, if it cannot.
///
/// Functions, iterators and objects with function members are JS values a Rust function can
/// neither take nor return; porting them would change the public API. A TS/JS `RegExp` crosses
/// as its source and flags (`crate::js::RegExp`).
pub fn js_only_reason(f: &ExportedFn, local_types: &[LocalType]) -> Option<String> {
    signature_reason(f, local_types).or_else(|| unobserved_reason(f))
}

/// Why a top-level function cannot be checked by `record`, which compares return values only:
/// it returns nothing. (Printing and changing an argument in place are found by the language
/// plugins and arrive as the function's blocker.) C records its `out` and `buffer` arguments
/// back after the call, and a Go function that returns only an `error` returns that error.
fn unobserved_reason(f: &ExportedFn) -> Option<String> {
    if !crate::lang::effects::returns_nothing(&f.returns) {
        return None;
    }
    // TS/JS and Python record the arguments after the call and what it printed: a function that
    // returns nothing but changes an argument or prints is seen through those.
    if !f.mutates.is_empty() || f.prints {
        return None;
    }
    let observed_args = f.prototype.is_some()
        && f.native_return.as_deref() == Some("void")
        && f.params
            .iter()
            .any(|p| p.ts_type == "buffer" || p.ts_type.starts_with("out"));
    let go_error_only = f.native_return.as_deref() == Some("(error)");
    (!observed_args && !go_error_only).then(|| crate::lang::effects::RETURNS_NOTHING.to_string())
}

/// The part of [`js_only_reason`] that judges the signature, which holds for a class's methods
/// as well: a method that returns nothing is seen through the calls that follow it.
fn signature_reason(f: &ExportedFn, local_types: &[LocalType]) -> Option<String> {
    if (f.file.ends_with(".py") || f.file.ends_with(".pyi"))
        && f.blocker
            .as_deref()
            .is_some_and(|reason| reason.starts_with("type alias `"))
    {
        return f.blocker.clone();
    }
    // A function type is the plainest reason, and the one a `.d.ts` or JSDoc gives an untyped
    // function whose body only calls its parameter.
    if f.params
        .iter()
        .map(|p| p.ts_type.as_str())
        .chain(std::iter::once(f.returns.as_str()))
        .any(|t| t.contains("=>"))
    {
        return Some("takes or returns a function".into());
    }
    if let Some(blocker) = &f.blocker {
        return Some(blocker.clone());
    }
    if f.is_generator {
        return Some("generator: returns a lazy iterator".into());
    }
    if f.uses_instanceof {
        return Some("checks `instanceof`: class identity does not survive the bridge".into());
    }
    let types: Vec<&str> = f
        .params
        .iter()
        .map(|p| p.ts_type.as_str())
        .chain(std::iter::once(f.returns.as_str()))
        .collect();
    if types.iter().any(|t| t.contains("=>")) {
        return Some("takes or returns a function".into());
    }
    let words = |t: &str| -> Vec<String> {
        without_literals(t)
            .split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$'))
            .filter(|w| !w.is_empty())
            .map(str::to_string)
            .collect()
    };
    // A TS/JS type the bridge cannot see through (a class, an external or a library type) would
    // cross as a plain JSON object: the port could not call its methods and a recording of it
    // holds the flattened object or only throws. Types read from other languages are in the
    // dialect, which has no such names.
    let ts = crate::lang::Lang::Ts
        .extensions()
        .iter()
        .any(|e| f.file.ends_with(&format!(".{e}")));
    let mut by_name: Option<TypesByName> = None;
    for t in &types {
        let scan = type_for_scan(t);
        let mut keys = property_key_counts(scan);
        let mut after_typeof = false;
        for word in words(scan) {
            // A property key (`{ Name: string }`) names no type: use up one key occurrence.
            let is_key = keys.get_mut(&word).is_some_and(|n| {
                let key = *n > 0;
                *n = n.saturating_sub(1);
                key
            });
            if is_key {
                after_typeof = false;
                continue;
            }
            if word == "typeof" {
                after_typeof = true;
                continue;
            }
            let is_typeof_operand = std::mem::take(&mut after_typeof);
            match word.as_str() {
                "RegExp" if !ts => return Some("takes or returns a RegExp".into()),
                "Generator" | "Iterator" | "IterableIterator" | "AsyncGenerator"
                | "AsyncIterable" => {
                    return Some(format!("uses `{word}`, a lazy iterator"));
                }
                "Function" => return Some("takes or returns a function".into()),
                "symbol" | "Symbol" if !is_typeof_operand => {
                    return Some(
                        "takes or returns a symbol: its identity does not survive the bridge"
                            .into(),
                    );
                }
                _ => {}
            }
            if f.type_params.contains(&word) {
                return Some(format!(
                    "generic over `{word}`: values of any shape, functions included"
                ));
            }
            if by_name
                .get_or_insert_with(|| TypesByName::new(local_types))
                .has_functions(&word)
            {
                return Some(format!("uses `{word}`, which has function members"));
            }
            if ts
                && !is_typeof_operand
                && by_name
                    .get_or_insert_with(|| TypesByName::new(local_types))
                    .has_symbols(&word)
            {
                return Some(format!(
                    "uses `{word}`, which contains a symbol: its identity does not survive the bridge"
                ));
            }
            if ts
                && let Some(why) = by_name
                    .get_or_insert_with(|| TypesByName::new(local_types))
                    .opaque(&word)
            {
                return Some(why);
            }
        }
    }
    param_name_clash(f)
}

pub(crate) fn type_reason(ty: &str, file: &str) -> Option<String> {
    signature_reason(
        &ExportedFn {
            file: file.into(),
            params: vec![Param {
                ts_type: ty.into(),
                ..Default::default()
            }],
            returns: "unknown".into(),
            ..Default::default()
        },
        &[],
    )
}

fn after_name(rest: &str, end: usize) -> &str {
    &rest[end..]
}

/// Strip the `interface Name` declaration header from an interface's `LocalType.text` so `Name`
/// itself is not scanned while `extends ...` and `{ ... }` remain intact. Type-alias `LocalType`
/// texts already store only the alias right-hand side and are returned unchanged.
fn local_type_rhs(text: &str) -> &str {
    let mut rest = text.trim_start();
    for kw in ["export", "declare"] {
        if let Some(after) = rest.strip_prefix(kw)
            && after.starts_with(char::is_whitespace)
        {
            rest = after.trim_start();
        }
    }
    let Some(after_iface) = rest
        .strip_prefix("interface")
        .filter(|s| s.starts_with(char::is_whitespace))
    else {
        return text;
    };
    after_iface
        .trim_start()
        .trim_start_matches(|c: char| c.is_alphanumeric() || c == '_' || c == '$')
}

/// Locally bound type parameter names declared on an interface (`interface Box<T, U = string>`).
fn interface_type_params(text: &str) -> Vec<&str> {
    let rhs = local_type_rhs(text);
    if std::ptr::eq(rhs, text) {
        return Vec::new();
    }
    let Some(after_lt) = rhs.trim_start().strip_prefix('<') else {
        return Vec::new();
    };
    let mut depth = 1usize;
    let mut end = None;
    for (i, c) in after_lt.char_indices() {
        match c {
            '<' => depth += 1,
            '>' => {
                depth -= 1;
                if depth == 0 {
                    end = Some(i);
                    break;
                }
            }
            _ => {}
        }
    }
    let Some(end) = end else {
        return Vec::new();
    };
    let inside = &after_lt[..end];
    let mut params = Vec::new();
    let mut nested = 0usize;
    let mut start = 0usize;
    for (i, c) in inside.char_indices() {
        match c {
            '<' | '(' | '[' | '{' => nested += 1,
            '>' | ')' | ']' | '}' => nested = nested.saturating_sub(1),
            ',' if nested == 0 => {
                if let Some(p) = inside[start..i]
                    .split(|ch: char| !(ch.is_alphanumeric() || ch == '_' || ch == '$'))
                    .find(|w| !w.is_empty())
                {
                    params.push(p);
                }
                start = i + 1;
            }
            _ => {}
        }
    }
    if let Some(p) = inside[start..]
        .split(|ch: char| !(ch.is_alphanumeric() || ch == '_' || ch == '$'))
        .find(|w| !w.is_empty())
    {
        params.push(p);
    }
    params
}

/// Drop the parameter subject of a TS type predicate (`symbol is string` -> `string`,
/// `asserts symbol is string` -> `string`) so the parameter name is not read as a type name.
fn type_for_scan(t: &str) -> &str {
    let trimmed = t.trim();
    let is_ident = |s: &str| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_alphanumeric() || c == '_' || c == '$')
    };
    if let Some(after_asserts) = trimmed.strip_prefix("asserts ") {
        let rest = after_asserts.trim_start();
        if let Some((subject, target)) = rest.split_once(" is ")
            && is_ident(subject.trim())
        {
            return target;
        }
        if is_ident(rest) {
            return "";
        }
    } else if let Some((subject, target)) = trimmed.split_once(" is ")
        && is_ident(subject.trim())
    {
        return target;
    }
    t
}

/// Whether `prefix` ends in a position where a TS property key or labeled member can start
/// (`{`, `;`, `,`, `(`, `[`, newline, or `readonly` after one of those) — never after `?`, `|`,
/// or `&` in conditional/union/intersection types.
fn is_property_key_prefix(prefix: &str) -> bool {
    let trimmed = prefix.trim_end_matches([' ', '\t', '\r']);
    if trimmed.is_empty() || trimmed.ends_with(['{', ';', ',', '(', '[', '\n']) {
        return true;
    }
    if let Some(before) = trimmed.strip_suffix("readonly") {
        let boundary = before
            .chars()
            .next_back()
            .is_none_or(|c| !(c.is_alphanumeric() || c == '_' || c == '$'));
        return boundary && is_property_key_prefix(before);
    }
    false
}

/// How many times each name in `t` is a property key (`{ Name: string }`, `Name?: number`) and so
/// names no type there.
fn property_key_counts(t: &str) -> std::collections::HashMap<String, usize> {
    static KEY: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let key =
        KEY.get_or_init(|| regex::Regex::new(r"([A-Za-z_$][A-Za-z0-9_$]*)\s*\??\s*:").unwrap());
    let clean = without_literals(t);
    let mut counts = std::collections::HashMap::new();
    for found in key.captures_iter(&clean) {
        let start = found.get(1).unwrap().start();
        if !is_property_key_prefix(&clean[..start]) {
            continue;
        }
        *counts.entry(found[1].to_string()).or_insert(0) += 1;
    }
    counts
}

/// `t` with the insides of string literals and comments blanked (`'A' | 'B'` and `/* symbol */`
/// name no types), preserving newlines.
fn without_literals(t: &str) -> String {
    let mut out = String::with_capacity(t.len());
    let mut quote = None;
    let mut chars = t.chars().peekable();
    while let Some(c) = chars.next() {
        if let Some(q) = quote {
            if c == '\\' && chars.peek().is_some() {
                let next = chars.next().unwrap();
                out.push(' ');
                out.push(if next == '\n' { '\n' } else { ' ' });
                continue;
            }
            quote = (c != q).then_some(q);
            out.push(if c == '\n' { '\n' } else { ' ' });
        } else if matches!(c, '\'' | '"' | '`') {
            quote = Some(c);
            out.push(' ');
        } else if c == '/' && chars.peek() == Some(&'*') {
            chars.next();
            out.push_str("  ");
            let mut prev = '\0';
            for d in chars.by_ref() {
                out.push(if d == '\n' { '\n' } else { ' ' });
                if prev == '*' && d == '/' {
                    break;
                }
                prev = d;
            }
        } else if c == '/' && chars.peek() == Some(&'/') {
            chars.next();
            out.push_str("  ");
            for d in chars.by_ref() {
                if d == '\n' {
                    out.push('\n');
                    break;
                }
                out.push(' ');
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Why every default export of a unit with several stays in TS.
pub(crate) const MULTI_DEFAULT_REASON: &str = "the unit has more than one default export";

/// Types a bridge carries as data though they are not declared in the project.
const DATA_TYPES: &[&str] = &[
    "Array",
    "ReadonlyArray",
    "Record",
    "Partial",
    "Required",
    "Readonly",
    "Pick",
    "Omit",
    "NonNullable",
    "Exclude",
    "Extract",
    "Promise",
    "Awaited",
    "Map",
    "Set",
    "ReadonlyMap",
    "ReadonlySet",
    "Date",
    "RegExp",
    "Uint8Array",
    "Uint8ClampedArray",
    "Int8Array",
    "Int16Array",
    "Uint16Array",
    "Int32Array",
    "Uint32Array",
    "Float32Array",
    "Float64Array",
    "BigInt64Array",
    "BigUint64Array",
    "ArrayBuffer",
    "Buffer",
    "Error",
    "Object",
    "String",
    "Number",
    "Boolean",
    "BigInt",
    "NaN",
    "Infinity",
    "Uppercase",
    "Lowercase",
    "Capitalize",
    "Uncapitalize",
];

/// For each of a unit's functions, why it reaches state the original owns: it takes or returns an
/// object of a class, or calls a function of the unit that does, directly or through others
/// ("calls `instance`, which uses the class `Config`"). A port in Rust has no such object to call
/// it with, so a caller stays with it. A function kept for its signature alone (overloaded, takes
/// a callback) can be ported along with its caller and keeps no one.
pub fn state_through_calls(fns: &[ExportedFn]) -> Vec<Option<String>> {
    state_through_calls_with(fns, &[])
}

/// [`state_through_calls`], with functions of other units that this one calls: they carry the reason the
/// chain continues with (`calls `X.y`, which reads app state (`Z.instance`)`).
pub fn state_through_calls_with(fns: &[ExportedFn], outside: &[ExportedFn]) -> Vec<Option<String>> {
    // The outside functions join the same loop: they carry the reason the chain continues with.
    let mut all: Vec<ExportedFn> = fns.to_vec();
    all.extend(outside.iter().cloned());
    // The unit's own reasons are the plugin's, filtered the way every other caller filters them; a
    // collector's outside reason is already a chain (`calls `X.y`, which reads app state (…)`), so it is
    // taken as it is.
    let inside = fns.len();
    let mut state: Vec<Option<String>> = all
        .iter()
        .enumerate()
        .map(|(i, f)| {
            f.blocker
                .clone()
                .filter(|b| i >= inside || crate::lang::holds_state(b))
        })
        .collect();
    loop {
        let before = state.clone();
        for (i, f) in all.iter().enumerate() {
            if state[i].is_some() {
                continue;
            }
            state[i] = f.calls.iter().find_map(|call| {
                all.iter()
                    .zip(&before)
                    .enumerate()
                    .find_map(|(j, (g, why))| {
                        let why = why.as_deref()?;
                        // The call as the plugin wrote it: `PostDataHelper.createQueryTV` names the
                        // helper the reader has to go and look at (issue #1042).
                        (j != i && (j < inside || call.contains('.')) && is_call_to(call, g))
                            .then(|| format!("calls `{call}`, which {why}"))
                    })
            });
        }
        if state == before {
            state.truncate(fns.len());
            return state;
        }
    }
}

/// Every function of the repository's `lang` files that reaches state, with the reason as its
/// blocker, after following each file's own calls (`createQueryTV` -> `PostDataHelper.language` ->
/// `LocaleManager.instance`). The prototype the plugin wrote stays, so a call is matched against the
/// declaring class and its package (issue #1042).
pub fn outside_state(lang: crate::lang::Lang, root: &std::path::Path) -> Vec<ExportedFn> {
    let mut out = Vec::new();
    let walker = crate::walk::filtered(root, |_| true)
        .hidden(true)
        .require_git(false)
        .build();
    for entry in walker.flatten() {
        if !entry.file_type().is_some_and(|t| t.is_file()) {
            continue;
        }
        let path = entry.path();
        if !path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| lang.extensions().contains(&e))
        {
            continue;
        }
        let Some((text, _)) = crate::analyze::read_source(path) else {
            continue;
        };
        let file = path
            .strip_prefix(root)
            .unwrap_or(path)
            .to_string_lossy()
            .to_string();
        let (functions, _) = crate::lang::exports(lang, &file, &text);
        let states = state_through_calls(&functions);
        out.extend(functions.into_iter().zip(states).filter_map(|(f, why)| {
            Some(ExportedFn {
                blocker: Some(why?),
                ..f
            })
        }));
    }
    out
}

/// The functions of other units that `fns` call through an owner (`PostDataHelper.createQueryTV`),
/// from [`outside_state`]. The repository is read once, on the first unit that needs it, and kept in
/// `index` for the next.
pub fn outside_state_calls(
    lang: crate::lang::Lang,
    root: &std::path::Path,
    index: &mut Option<Vec<ExportedFn>>,
    fns: &[ExportedFn],
) -> Vec<ExportedFn> {
    let wanted: std::collections::BTreeSet<&str> = fns
        .iter()
        .flat_map(|f| f.calls.iter())
        .filter_map(|call| call.rsplit_once('.').map(|(_, name)| name))
        .collect();
    if wanted.is_empty() || lang == crate::lang::Lang::Ts {
        return Vec::new();
    }
    index
        .get_or_insert_with(|| outside_state(lang, root))
        .iter()
        .filter(|f| wanted.contains(f.name.as_str()))
        .cloned()
        .collect()
}

/// Whether `call`, as a plugin names it in [`ExportedFn::calls`], is a call to `f`: the bare
/// name, or `Owner.name` matching the end of the qualified name in the prototype.
fn is_call_to(call: &str, f: &ExportedFn) -> bool {
    if !call.contains('.') {
        return call == f.name;
    }
    let qualified = f
        .prototype
        .as_deref()
        .and_then(|p| p.split('(').next())
        .map(str::to_string)
        .or_else(|| python_qualified(f))
        .unwrap_or_else(|| f.name.clone());
    qualified == call || qualified.ends_with(&format!(".{call}"))
}

/// A Python function's name with the module its file is: `src/pkg/_constants.py` gives
/// `src.pkg._constants.resolve_terminal`, which the call `_constants.resolve_terminal` ends.
fn python_qualified(f: &ExportedFn) -> Option<String> {
    let module = f.file.strip_suffix(".py")?.replace(['/', '\\'], ".");
    let module = module.strip_suffix(".__init__").unwrap_or(&module);
    Some(format!("{module}.{}", f.name))
}

/// The class a PHP static method belongs to (`Acme\Text\Words::count` -> `Acme\Text\Words`).
fn php_method_owner(f: &ExportedFn) -> Option<String> {
    let head = f.prototype.as_deref()?.split('(').next()?.trim();
    head.split_once("::").map(|(owner, _)| owner.to_string())
}

/// PHP wrappers replace a whole class, and PHP has no partial classes: when one method of a class
/// stays in PHP (a `void` return or `--keep`), its other methods stay too. A class with no method
/// that could bridge keeps each method's own reason.
pub(crate) fn keep_php_classes_together(planned: &mut [(ExportedFn, Option<String>)]) {
    let mut class_stays: Vec<(String, String, String)> = Vec::new();
    let mut class_has_export: Vec<String> = Vec::new();
    for (f, kept) in planned.iter() {
        let Some(owner) = php_method_owner(f) else {
            continue;
        };
        if let Some(why) = kept.clone()
            && !class_stays.iter().any(|(seen, _, _)| seen == &owner)
        {
            class_stays.push((owner.clone(), f.name.clone(), why));
        }
        if kept.is_none() && !class_has_export.contains(&owner) {
            class_has_export.push(owner);
        }
    }
    for (f, kept) in planned.iter_mut() {
        if kept.is_some() {
            continue;
        }
        let Some(owner) = php_method_owner(f) else {
            continue;
        };
        if !class_has_export.contains(&owner) {
            continue;
        }
        let Some((_, name, why)) = class_stays.iter().find(|(seen, _, _)| seen == &owner) else {
            continue;
        };
        let class = owner.rsplit('\\').next().unwrap_or(&owner);
        *kept = Some(format!(
            "`{class}` has a method that stays in PHP (`{name}`: {why}), so its static methods stay"
        ));
    }
}

impl Manifest {
    pub fn load(crate_dir: &Path) -> Result<Self> {
        let path = crate_dir.join(MANIFEST);
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Err(Self::missing(crate_dir));
            }
            Err(e) => {
                return Err(anyhow::Error::new(e).context(format!(
                    "reading {} (run `rust-anything bridge` first)",
                    path.display()
                )));
            }
        };
        Self::parse(&text, crate_dir)
    }

    pub(crate) fn missing(crate_dir: &Path) -> anyhow::Error {
        let dir = crate_dir.display();
        if !crate_dir.is_dir() {
            return anyhow::anyhow!("no folder {dir} (run `rust-anything bridge` first)");
        }
        // Run in the repository root, where `bridge` ran, the crate is one folder down: name it
        // rather than advise a second `bridge` (issue #1590).
        let crates = crates_under_rust(crate_dir);
        let Some(first) = crates.first() else {
            return anyhow::anyhow!("no {MANIFEST} in {dir} (run `rust-anything bridge` first)");
        };
        const SHOWN: usize = 3;
        let mut list = crates
            .iter()
            .take(SHOWN)
            .map(crate::app::cli_path)
            .collect::<Vec<_>>()
            .join(", ");
        if crates.len() > SHOWN {
            list.push_str(&format!(" and {} more", crates.len() - SHOWN));
        }
        let crates_here = if crates.len() == 1 {
            "the crate here is"
        } else {
            "the crates here are"
        };
        anyhow::anyhow!(
            "no {MANIFEST} in {dir}; {crates_here} {list}: {PASS_THE_CRATE} `rust-anything gate {}`",
            crate::app::cli_path(first)
        )
    }

    /// The manifest written in `text`, as found in `crate_dir`: `load` without the reading, for a
    /// caller that opens the file itself.
    pub fn parse(text: &str, crate_dir: &Path) -> Result<Self> {
        let path = crate_dir.join(MANIFEST);
        let mut raw: serde_json::Value = serde_json::from_str(crate::lang::without_bom(text))
            .with_context(|| format!("parsing {}", path.display()))?;
        // Read by `recording::verify` straight from the file.
        if let Some(fields) = raw.as_object_mut() {
            fields.remove("legacy_recording");
        }
        let mut manifest: Self = serde_json::from_value(raw).map_err(|e| {
            let hint = if e.to_string().starts_with("unknown field") {
                ": a misspelled setting, or one from a newer rust-anything (update it)"
            } else {
                ""
            };
            anyhow::anyhow!("parsing {}: {e}{hint}", path.display())
        })?;
        // The crate name names files inside the crate (`include/<lib>.h`, and
        // `python/<lib>/__init__.py`): `bridge` refuses a `--name` that would put one of them
        // outside the folder, so a manifest read from a repository is judged by the same rule.
        validate_crate_name(&manifest.crate_name)
            .map(|_| ())
            .with_context(|| format!("parsing {}", path.display()))?;
        validate_names(&manifest).with_context(|| format!("parsing {}", path.display()))?;
        if manifest.root.is_relative() {
            let resolved = crate_dir.join(&manifest.root);
            let resolved = resolved.canonical().unwrap_or(resolved);
            manifest.root_written = Some(std::mem::replace(&mut manifest.root, resolved));
        }
        Ok(manifest)
    }

    /// Writes the manifest back, keeping a relative root relative and keeping the
    /// `legacy_recording` marker `recording::verify` reads straight from the file.
    pub fn save(&self, crate_dir: &Path) -> Result<()> {
        let mut m = self.clone();
        if let Some(written) = m.root_written.take() {
            m.root = written;
        }
        let path = crate_dir.join(MANIFEST);
        let preserve_legacy = std::fs::read_to_string(&path)
            .ok()
            .and_then(|t| {
                serde_json::from_str::<serde_json::Value>(crate::lang::without_bom(&t)).ok()
            })
            .and_then(|v| v.get("legacy_recording").and_then(|b| b.as_bool()))
            .unwrap_or(false);
        let mut value = serde_json::to_value(&m)?;
        if preserve_legacy {
            if let Some(object) = value.as_object_mut() {
                object.insert("legacy_recording".into(), serde_json::Value::Bool(true));
            }
        }
        write_atomic(&path, &(serde_json::to_string_pretty(&value)? + "\n"))
            .with_context(|| format!("writing {}", path.display()))
    }

    /// Rust library name: the crate name with `-` replaced.
    pub fn lib_name(&self) -> String {
        self.crate_name.replace('-', "_")
    }
}

pub struct Options<'a> {
    pub root: &'a Path,
    pub unit: &'a str,
    pub kind: Option<Kind>,
    pub out: Option<PathBuf>,
    pub name: Option<String>,
    /// Bridge a unit the plan marks blocked or keep.
    pub force: bool,
    /// Exports to keep in TS, with an optional reason: `name` or `name: reason`.
    pub keep: Vec<String>,
    /// Source language; detected from the repository when `None`.
    pub lang: Option<crate::lang::Lang>,
    /// `function:param` pairs: batch classes running `function` over many `param` values.
    pub batch: Vec<String>,
    /// Type parameters the app only fills with data: bridged as JSON values instead of keeping
    /// the export in TS.
    pub as_json: Vec<String>,
    /// The global allocator of the crate.
    pub allocator: Allocator,
}

#[derive(Debug, Serialize)]
pub struct Outcome {
    pub crate_dir: PathBuf,
    pub kind: Kind,
    pub language: crate::lang::Lang,
    pub files: Vec<String>,
    pub exports: Vec<String>,
    /// The exports that stay in the original, each with where it is and why, as facts a caller
    /// can read without parsing `notes` (which say the same in sentences).
    pub kept: Vec<JsOnly>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub left_out: Vec<crate::export_gaps::LeftOut>,
    pub notes: Vec<String>,
}

/// A Rust type as seen by the port, from a TS type annotation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RType {
    Str,
    F64,
    /// A whole number (`int` in the type dialect: Python, Go, Java and C have one; JS does not).
    Int,
    Bool,
    /// A byte buffer (`bytes` in the type dialect): `Vec<u8>` in the port.
    Bytes,
    /// A `pathlib` path (`pypath` in the type dialect): `std::path::PathBuf` in the port.
    Path,
    Unit,
    Vec(Box<RType>),
    Opt(Box<RType>),
    RegExp,
    /// Anything structured: crosses the bridge as JSON.
    Json,
}

impl RType {
    pub fn from_ts(ts: &str) -> Self {
        let ts = ts.trim().trim_start_matches("readonly ").trim();
        // `(string | null)`: one parenthesized group around the whole type.
        if let Some(inner) = ts.strip_prefix('(').and_then(|t| t.strip_suffix(')'))
            && balanced(inner)
        {
            return Self::from_ts(inner);
        }
        if let Some(inner) = ts
            .strip_prefix("Promise<")
            .and_then(|t| t.strip_suffix('>'))
        {
            return Self::from_ts(inner);
        }
        let parts = split_top(ts, '|');
        if parts.len() > 1 {
            let (nullish, rest): (Vec<&str>, Vec<&str>) = parts
                .iter()
                .partition(|p| matches!(p.trim(), "undefined" | "null" | "void"));
            if rest.iter().all(|p| is_string_literal(p)) {
                return Self::wrap_opt(Self::Str, !nullish.is_empty());
            }
            if rest.len() == 1 {
                return Self::wrap_opt(Self::from_ts(rest[0]), !nullish.is_empty());
            }
            return Self::Json;
        }
        if let Some(inner) = ts.strip_suffix("[]") {
            // Only from_ts can tell whether parentheses enclose the entire
            // element. Trimming both ends independently breaks nested arrays.
            return Self::Vec(Box::new(Self::from_ts(inner)));
        }
        for wrapper in ["Array<", "ReadonlyArray<"] {
            if let Some(inner) = ts.strip_prefix(wrapper).and_then(|t| t.strip_suffix('>')) {
                return Self::Vec(Box::new(Self::from_ts(inner)));
            }
        }
        // `value is MessageLeaf`: a type predicate returns a boolean; `asserts x` returns nothing.
        if ts.starts_with("asserts ") {
            return Self::Unit;
        }
        if let Some((subject, _)) = ts.split_once(" is ")
            && subject
                .trim()
                .chars()
                .all(|c| c.is_alphanumeric() || c == '_' || c == '$')
        {
            return Self::Bool;
        }
        match ts {
            "string" => Self::Str,
            "number" => Self::F64,
            "int" => Self::Int,
            "boolean" => Self::Bool,
            "pybytes" => Self::Bytes,
            "pypath" => Self::Path,
            "void" | "undefined" => Self::Unit,
            "RegExp" => Self::RegExp,
            _ if is_string_literal(ts) => Self::Str,
            _ => Self::Json,
        }
    }

    fn wrap_opt(t: Self, optional: bool) -> Self {
        if optional { Self::Opt(Box::new(t)) } else { t }
    }

    pub fn rust(&self) -> String {
        match self {
            Self::Str => "String".into(),
            Self::F64 => "f64".into(),
            Self::Int => "i64".into(),
            Self::Bool => "bool".into(),
            Self::Bytes => "Vec<u8>".into(),
            Self::Path => "std::path::PathBuf".into(),
            Self::Unit => "()".into(),
            Self::Vec(t) => format!("Vec<{}>", t.rust()),
            Self::Opt(t) => format!("Option<{}>", t.rust()),
            Self::RegExp => "crate::js::RegExp".into(),
            Self::Json => "serde_json::Value".into(),
        }
    }

    pub fn contains_json(&self) -> bool {
        match self {
            Self::Json => true,
            Self::Vec(t) | Self::Opt(t) => t.contains_json(),
            _ => false,
        }
    }
}

fn is_string_literal(ts: &str) -> bool {
    let ts = ts.trim();
    ts.len() >= 2
        && ((ts.starts_with('\'') && ts.ends_with('\''))
            || (ts.starts_with('"') && ts.ends_with('"'))
            || (ts.starts_with('`') && ts.ends_with('`')))
}

fn balanced(ts: &str) -> bool {
    let mut depth = 0i32;
    for c in ts.chars() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
            }
            _ => {}
        }
    }
    depth == 0
}

/// Splits on `sep` outside brackets. The `>` of an arrow (`=>`) closes nothing.
fn split_top(ts: &str, sep: char) -> Vec<&str> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start = 0;
    let mut prev = None;
    for (i, c) in ts.char_indices() {
        let arrow = c == '>' && prev == Some('=');
        prev = Some(c);
        match c {
            '>' if arrow => {}
            '<' | '(' | '[' | '{' => depth += 1,
            '>' | ')' | ']' | '}' => depth -= 1,
            c if c == sep && depth == 0 => {
                out.push(ts[start..i].trim());
                start = i + c.len_utf8();
            }
            _ => {}
        }
    }
    out.push(ts[start..].trim());
    out.retain(|p| !p.is_empty());
    out
}

/// A parameter's type for the port, rest and optional parameters included.
pub fn param_type(p: &crate::ts::exports::Param) -> RType {
    let base = RType::from_ts(&p.ts_type);
    let base = if p.rest {
        match base {
            RType::Vec(_) => base,
            other => RType::Vec(Box::new(other)),
        }
    } else {
        base
    };
    if p.optional && !matches!(base, RType::Opt(_)) {
        RType::Opt(Box::new(base))
    } else {
        base
    }
}

pub fn snake_case(name: &str) -> String {
    let owned;
    let src = if name.contains("::") {
        owned = name.replace("::", "_");
        owned.as_str()
    } else {
        name
    };
    let chars: Vec<char> = src.chars().collect();
    let mut out = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if c.is_uppercase() {
            let prev = i.checked_sub(1).map(|j| chars[j]);
            let next = chars.get(i + 1);
            let boundary = prev.is_some_and(|p| p.is_lowercase() || p.is_ascii_digit())
                || (prev.is_some_and(char::is_uppercase) && next.is_some_and(|n| n.is_lowercase()));
            if boundary {
                out.push('_');
            }
            out.extend(c.to_lowercase());
        } else if c.is_alphanumeric() {
            out.push(c);
        } else {
            out.push('_');
        }
    }
    rust_ident(&out)
}

/// Two exports with different names that become the same Rust function (`fooBar` and `foo_bar`,
/// `$id` and `_id`, `self` and `Self`): `port.rs` and the bindings would define it twice. The
/// first pair in source order, or `None`. A repeated source name is refused before this.
pub(crate) fn rust_name_clash(exports: &[ExportedFn]) -> Option<(&ExportedFn, &ExportedFn)> {
    let mut named: Vec<(String, &ExportedFn)> =
        exports.iter().map(|f| (snake_case(&f.name), f)).collect();
    named.sort_by(|a, b| a.0.cmp(&b.0));
    named
        .windows(2)
        .find(|w| w[0].0 == w[1].0)
        .map(|w| (w[0].1, w[1].1))
}

/// Why the generated function would name two parameters the same: `fooBar` and `foo_bar`, or
/// `crate` and `crate_`. Rust refuses that ("bound more than once in this parameter list"), so
/// the crate would not build. The C ABI keeps the C names, apart from the few Rust reserves.
fn param_name_clash(f: &ExportedFn) -> Option<String> {
    let c = crate::lang::Lang::C
        .extensions()
        .iter()
        .any(|e| f.file.ends_with(&format!(".{e}")));
    let rust = |name: &str| {
        if c {
            rust_ident(name)
        } else {
            snake_case(name)
        }
    };
    let mut seen = std::collections::HashMap::new();
    f.params.iter().find_map(|p| {
        let name = rust(&p.name);
        let first = seen.insert(name.clone(), &p.name)?;
        Some(format!(
            "its parameters `{first}` and `{}` both become `{name}` in Rust (rename one of them)",
            p.name
        ))
    })
}

const KEYWORDS: &[&str] = &[
    "as", "break", "const", "continue", "else", "enum", "extern", "false", "fn", "for", "if",
    "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "static",
    "struct", "trait", "true", "type", "unsafe", "use", "where", "while", "async", "await", "dyn",
    "abstract", "become", "box", "do", "final", "macro", "override", "priv", "typeof", "unsized",
    "virtual", "yield", "try", "gen",
];

pub(crate) fn rust_ident(word: &str) -> String {
    if matches!(word, "self" | "Self" | "super" | "crate" | "_") {
        format!("{word}_")
    } else if KEYWORDS.contains(&word) {
        format!("r#{word}")
    } else {
        word.to_string()
    }
}

/// Types declared in `file` and in the files it imports relatively (one level deep).
pub fn types_in_scope(root: &Path, file: &str, text: &str) -> Vec<LocalType> {
    types_in_scope_cached(root, file, text, &mut TypeCache::default())
}

/// What `types_in_scope` needs of one file: its own types, and the files it imports or
/// re-exports that exist, root-relative and in import order.
struct ScopedFile {
    types: Vec<LocalType>,
    decoded: Vec<crate::ts::scan::Decoded>,
    imports: Vec<String>,
}

#[cfg(test)]
thread_local! {
    // Files parsed on this thread, for the tests that check a cache was shared.
    pub(crate) static TYPES_PARSED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The parsed files of one run of [`types_in_scope_cached`] calls. A file's import closure is
/// the same for every file that reaches it, so a run over many files (`analyze` over a package
/// that imports a barrel or another workspace package) parses each file once, not once per
/// importer. Keep one cache per run: it never notices a file changing.
#[derive(Default)]
pub struct TypeCache {
    files: std::collections::HashMap<String, std::rc::Rc<ScopedFile>>,
    packages: Option<std::collections::HashMap<String, String>>,
    /// Files parsed, hits not counted: what the tests check the sharing against.
    #[cfg(test)]
    parses: usize,
}

impl TypeCache {
    pub(crate) fn for_workspace(
        lang: crate::lang::Lang,
        workspace: &crate::ts::discover::Workspace,
    ) -> Self {
        Self {
            packages: (lang == crate::lang::Lang::Ts).then(|| {
                workspace
                    .packages
                    .iter()
                    .map(|p| (p.name.clone(), p.dir.clone()))
                    .collect()
            }),
            ..Self::default()
        }
    }

    /// Decoder hints from the same parse that supplied this file's types.
    pub(crate) fn decoded(&self, file: &str) -> &[crate::ts::scan::Decoded] {
        self.files
            .get(file)
            .map_or(&[], |entry| entry.decoded.as_slice())
    }

    /// The parsed `file`, from `text` when the caller already has it, else read from disk;
    /// `None` when it cannot be read.
    fn file(
        &mut self,
        root: &Path,
        file: &str,
        text: Option<&str>,
    ) -> Option<std::rc::Rc<ScopedFile>> {
        if let Some(hit) = self.files.get(file) {
            return Some(hit.clone());
        }
        let read;
        let text = match text {
            Some(text) => text,
            None => {
                read = crate::recording::original_text(&root.join(file))?;
                &read
            }
        };
        let script;
        let source = if crate::ts::is_component(file) {
            script = crate::ts::script_of(file, text);
            &script
        } else {
            text
        };
        let (facts, types) = crate::ts::scan::scan_with_types(file, source);
        let scoped = std::rc::Rc::new(ScopedFile {
            types,
            decoded: facts.decoded,
            imports: imported_files(root, file, facts.imports, &mut self.packages),
        });
        #[cfg(test)]
        {
            self.parses += 1;
            TYPES_PARSED.with(|c| c.set(c.get() + 1));
        }
        self.files.insert(file.to_string(), scoped.clone());
        Some(scoped)
    }
}

/// [`types_in_scope`] sharing the parsed files of `cache` with every other call that uses it.
pub fn types_in_scope_cached(
    root: &Path,
    file: &str,
    text: &str,
    cache: &mut TypeCache,
) -> Vec<LocalType> {
    let mut types = Vec::new();
    let mut seen = std::collections::HashSet::new();
    collect_types(root, file, Some(text), 0, cache, &mut seen, &mut types);
    types
}

/// Types of a file and of the files it imports or re-exports, a few levels deep
/// (`./types` -> `types/index.ts` -> `export * from './host'`).
fn collect_types(
    root: &Path,
    file: &str,
    text: Option<&str>,
    depth: usize,
    cache: &mut TypeCache,
    seen: &mut std::collections::HashSet<String>,
    types: &mut Vec<LocalType>,
) {
    if depth > 4 || !seen.insert(file.to_string()) {
        return;
    }
    let Some(scoped) = cache.file(root, file, text) else {
        return;
    };
    types.extend(scoped.types.iter().cloned());
    for found in &scoped.imports {
        collect_types(root, found, None, depth + 1, cache, seen, types);
    }
}

/// The files `file` imports or re-exports that exist, root-relative and in import order.
fn imported_files(
    root: &Path,
    file: &str,
    imports: Vec<crate::ts::scan::Import>,
    packages: &mut Option<std::collections::HashMap<String, String>>,
) -> Vec<String> {
    let dir = file.rsplit_once('/').map_or("", |(d, _)| d);
    let mut found_files = Vec::new();
    for import in imports {
        let spec = import.specifier;
        // Workspace packages (`@x18n/core`) are followed to their source entry.
        let base = if spec.starts_with('.') {
            let joined = if dir.is_empty() {
                spec.clone()
            } else {
                format!("{dir}/{spec}")
            };
            match normalize_rel(&joined) {
                Some(base) => base,
                None => continue,
            }
        } else {
            let name = crate::ts::deps::package_name(&spec);
            let Some(pkg_dir) = packages
                .get_or_insert_with(|| workspace_packages(root))
                .get(name)
                .cloned()
            else {
                continue;
            };
            let sub = spec[name.len()..].trim_start_matches('/');
            let src = if root.join(&pkg_dir).join("src").is_dir() {
                format!("{pkg_dir}/src")
            } else {
                pkg_dir
            };
            let src = src.trim_start_matches('/').to_string();
            if sub.is_empty() {
                format!("{src}/index")
            } else {
                format!("{src}/{sub}")
            }
        };
        let stem = base.trim_end_matches(".js");
        let candidates = [
            format!("{stem}.ts"),
            format!("{stem}.mts"),
            format!("{stem}.d.ts"),
            format!("{stem}/index.ts"),
            base.clone(),
        ];
        if let Some(found) = candidates.iter().find(|c| root.join(c).is_file()) {
            found_files.push(found.clone());
        }
    }
    found_files
}

/// Workspace package names and their root-relative folders.
fn workspace_packages(root: &Path) -> std::collections::HashMap<String, String> {
    crate::ts::discover::discover(root)
        .map(|ws| ws.packages.into_iter().map(|p| (p.name, p.dir)).collect())
        .unwrap_or_default()
}

/// Collapses `.` and `..` in a root-relative path.
fn normalize_rel(path: &str) -> Option<String> {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            _ => parts.push(part),
        }
    }
    Some(parts.join("/"))
}

/// `f<T extends string>(s: T)` takes a string: type parameters with a simple constraint are
/// replaced by it. The rest stay listed, and keep the function in TS.
pub fn substitute_constraints(f: &mut ExportedFn, types: &[LocalType]) {
    let mut remaining = Vec::new();
    let mut by_name: Option<TypesByName> = None;
    for tp in std::mem::take(&mut f.type_params) {
        let Some((name, constraint)) = tp.split_once(" extends ") else {
            remaining.push(tp);
            continue;
        };
        let constraint = resolve_aliases(constraint, types);
        // Data constraints (`string`, `string | readonly string[]`) are substituted; anything that
        // could hold a function keeps the type parameter, and the function stays in TS.
        let open_ended = constraint.contains("=>")
            || constraint
                .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .any(|w| {
                    matches!(w, "Function" | "object" | "unknown" | "any")
                        || by_name
                            .get_or_insert_with(|| TypesByName::new(types))
                            .has_functions(w)
                });
        if open_ended {
            remaining.push(name.to_string());
            continue;
        }
        let replacement = format!("({constraint})");
        for p in &mut f.params {
            p.ts_type = replace_word(&p.ts_type, name, &replacement);
        }
        f.returns = replace_word(&f.returns, name, &replacement);
    }
    f.type_params = remaining;
}

/// The name of a declared type parameter (`T` in `T extends object`).
fn type_param_name(tp: &str) -> &str {
    tp.split_once(" extends ").map_or(tp, |(n, _)| n).trim()
}

/// The type parameters `file`'s exports declare, read as `ts_functions` reads them but before
/// `substitute_constraints` resolves a data-constrained one (`T extends string`) away, plus those
/// of bodyless overload signatures, which `exported_functions` skips.
fn declared_type_params(root: &Path, file: &str, text: &str) -> Vec<String> {
    let mut functions = exported_functions(file, text);
    crate::ts::jsdoc::apply_declarations(root, file, &mut functions);
    functions
        .iter()
        .chain(&crate::ts::exports::declared_functions(file, text))
        .flat_map(|f| {
            f.type_params
                .iter()
                .map(|tp| type_param_name(tp).to_string())
        })
        .collect()
}

/// Turns the type parameters named in `names` into `unknown` (a JSON value on the Rust side).
pub fn substitute_json(f: &mut ExportedFn, names: &[String]) {
    let mut remaining = Vec::new();
    for tp in std::mem::take(&mut f.type_params) {
        let name = type_param_name(&tp);
        if !names.iter().any(|n| n == name) {
            remaining.push(tp);
            continue;
        }
        for p in &mut f.params {
            p.ts_type = replace_word(&p.ts_type, name, "unknown");
        }
        f.returns = replace_word(&f.returns, name, "unknown");
    }
    f.type_params = remaining;
}

fn replace_word(text: &str, word: &str, with: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        // Keep string literal types (`"T"`, `'T'`, template literals) intact.
        if matches!(c, '\'' | '"' | '`') {
            out.push(c);
            while let Some(d) = chars.next() {
                out.push(d);
                if d == '\\' {
                    if let Some(escaped) = chars.next() {
                        out.push(escaped);
                    }
                } else if d == c {
                    break;
                }
            }
            continue;
        }
        // Keep comments intact too.
        if c == '/' {
            match chars.peek().copied() {
                Some('/') => {
                    out.push(c);
                    for d in chars.by_ref() {
                        out.push(d);
                        if d == '\n' {
                            break;
                        }
                    }
                    continue;
                }
                Some('*') => {
                    out.push(c);
                    if let Some(d) = chars.next() {
                        out.push(d);
                    }
                    while let Some(d) = chars.next() {
                        out.push(d);
                        if d == '*' && chars.peek() == Some(&'/') {
                            out.push(chars.next().unwrap());
                            break;
                        }
                    }
                    continue;
                }
                _ => {}
            }
        }
        if c.is_alphanumeric() || c == '_' || c == '$' {
            let mut current = String::new();
            current.push(c);
            while let Some(&d) = chars.peek() {
                if d.is_alphanumeric() || d == '_' || d == '$' {
                    current.push(d);
                    chars.next();
                } else {
                    break;
                }
            }
            if current == word {
                // A property key, method key, tuple label or parameter label
                // (`T: string`, `T?: string`, `T(x): void`) is not a type reference.
                let mut look = chars.clone();
                let mut next_non_space = || look.by_ref().find(|&ch| !ch.is_whitespace());
                let first = next_non_space();
                let after_optional = if first == Some('?') {
                    next_non_space()
                } else {
                    first
                };
                if !matches!(after_optional, Some(':' | '(')) {
                    out.push_str(with);
                    continue;
                }
            }
            out.push_str(&current);
        } else {
            out.push(c);
        }
    }
    out
}

/// The `type X = …` aliases of a file, by name, so resolving a word is a lookup instead of a scan
/// of every type in scope (issue #1032: a closure with thousands of types paid that per word).
///
/// The first alias of a name wins, like the scan it replaces: a later duplicate never shadows it,
/// and a type that is not an alias is never in the map.
pub struct AliasIndex<'a> {
    by_name: std::collections::HashMap<&'a str, &'a LocalType>,
}

impl<'a> AliasIndex<'a> {
    pub fn new(types: &'a [LocalType]) -> Self {
        let mut by_name = std::collections::HashMap::new();
        for t in types {
            if t.alias {
                by_name.entry(t.name.as_str()).or_insert(t);
            }
        }
        Self { by_name }
    }

    fn get(&self, word: &str) -> Option<&'a LocalType> {
        self.by_name.get(word).copied()
    }

    /// How many names resolve; a test uses it to show that non-alias types are left out.
    pub fn len(&self) -> usize {
        self.by_name.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_name.is_empty()
    }
}

/// Replaces simple type aliases (`type KeyString = string`) by what they stand for.
///
/// Builds the index for one call; a caller that resolves many types against the same list (every
/// function of a file) should build `AliasIndex::new(types)` once and call `resolve_aliases_with`.
pub fn resolve_aliases(ts: &str, types: &[LocalType]) -> String {
    resolve_aliases_with(ts, &AliasIndex::new(types))
}

/// `resolve_aliases` against an index built once, for the hot path.
pub fn resolve_aliases_with(ts: &str, index: &AliasIndex<'_>) -> String {
    let mut out = ts.to_string();
    for _ in 0..4 {
        let mut changed = false;
        let mut next = String::with_capacity(out.len());
        let mut word = String::new();
        let flush = |word: &mut String, next: &mut String, changed: &mut bool| {
            if let Some(t) = index.get(word) {
                let text = t.text.trim();
                if text.contains('|') {
                    next.push('(');
                    next.push_str(text);
                    next.push(')');
                } else {
                    next.push_str(text);
                }
                *changed = true;
            } else {
                next.push_str(word);
            }
            word.clear();
        };
        for c in out.chars() {
            if c.is_alphanumeric() || c == '_' || c == '$' {
                word.push(c);
            } else {
                flush(&mut word, &mut next, &mut changed);
                next.push(c);
            }
        }
        flush(&mut word, &mut next, &mut changed);
        out = next;
        if !changed {
            break;
        }
    }
    out
}

fn needs_js(api: &codegen::PortApi) -> bool {
    api.needs_json()
}

/// The name and the reason of a `--keep name` or `--keep "name: reason"` entry, trimmed.
/// A `::` in a qualified name (e.g. `Str::length`) stays part of the name.
fn keep_entry(k: &str) -> (&str, &str) {
    let bytes = k.as_bytes();
    let split = bytes
        .iter()
        .enumerate()
        .find(|&(i, &b)| {
            b == b':'
                && bytes.get(i + 1) != Some(&b':')
                && i.checked_sub(1).and_then(|j| bytes.get(j)) != Some(&b':')
        })
        .map(|(i, _)| i);
    match split {
        Some(i) => (k[..i].trim(), k[i + 1..].trim()),
        None => (k.trim(), ""),
    }
}

/// Fails when a `--keep` entry names none of the unit's exports and classes (`names`), so a typo
/// does not bridge the export it meant to keep.
fn check_keep(keep: &[String], names: &[&str], unit: &str) -> Result<()> {
    if let Some((name, _)) = keep
        .iter()
        .map(|k| keep_entry(k))
        .find(|(name, _)| !names.contains(name))
    {
        let mut known = names.to_vec();
        known.sort_unstable();
        known.dedup();
        bail!(
            "--keep `{name}` is not an export of `{unit}` (exports: {})",
            known.join(", ")
        );
    }
    Ok(())
}

/// Refuses an `--as-json` name that no export declares as a type parameter, so a typo does not
/// leave the generic export in TS without a word.
fn check_as_json(as_json: &[String], type_params: &[String], unit: &str) -> Result<()> {
    if let Some(name) = as_json.iter().find(|n| !type_params.contains(n)) {
        let mut known = type_params.to_vec();
        known.sort_unstable();
        known.dedup();
        if known.is_empty() {
            bail!("--as-json `{name}` is not a type parameter of `{unit}` (it has none)");
        }
        bail!(
            "--as-json `{name}` is not a type parameter of `{unit}` (type parameters: {})",
            known.join(", ")
        );
    }
    Ok(())
}

/// The reason given with `--keep name` or `--keep "name: reason"`, if `name` is kept.
fn keep_reason(keep: &[String], name: &str) -> Option<String> {
    keep.iter().find_map(|k| {
        let (kept, reason) = keep_entry(k);
        (kept == name).then(|| {
            if reason.is_empty() {
                "kept on request".to_string()
            } else {
                reason.to_string()
            }
        })
    })
}

/// Formats the generated Rust, best effort: the gate checks formatting.
fn format_rust(crate_dir: &Path) {
    let files: Vec<PathBuf> = std::fs::read_dir(crate_dir.join("src"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "rs"))
        .collect();
    let _ = std::process::Command::new("rustfmt")
        .args(["--edition", "2024"])
        .args(&files)
        .output();
}

/// Formats a generated Go wrapper with `gofmt`, best effort.
fn format_wrapper(crate_dir: &Path) {
    if crate_dir.join("go").is_dir() {
        let _ = std::process::Command::new("gofmt")
            .arg("-w")
            .arg(crate_dir.join("go"))
            .output();
    }
}

/// `lib.rs` of a JS crate: the bindings, and the binary wire when functions use it.
fn js_lib_rs(m: &Manifest, api: &codegen::PortApi, modules: &codegen::Modules) -> Result<String> {
    let once = codegen::compile_once(m, api);
    let api = &codegen::without_compile_once(m, api);
    let lib = if m.kind == Kind::Pyo3 {
        crate::codegen_py::lib_rs(m, api, modules).map_err(anyhow::Error::msg)?
    } else {
        codegen::lib_rs(m, api, modules) + &codegen::compile_once_rs(api, &once)
    };
    let mut lib = with_allocator(m, lib);
    if m.kind != Kind::Pyo3 && !m.batches.is_empty() {
        lib.push_str(&crate::codegen_batch::js_rs(m, api).map_err(anyhow::Error::msg)?);
    }
    if !crate::codegen_tswire::uses_wire(m, api) {
        return Ok(lib);
    }
    Ok(lib.replacen(
        "pub mod port;",
        "pub mod port;\npub mod wire;\n\n#[allow(unused_imports)]\nuse serde_json::Value;",
        1,
    ) + &crate::codegen_tswire::napi_rs(m, api))
}

fn parse_batches(specs: &[String], flag: &str) -> Result<Vec<crate::codegen_batch::Batch>> {
    specs
        .iter()
        .map(|s| {
            crate::codegen_batch::Batch::parse(s)
                .with_context(|| format!("`{flag}` `{s}` must be written as function:param"))
        })
        .collect()
}

/// Fails when `lang` or `kind` has no batch generator yet, so `bridge` and `refresh --batch`
/// refuse `--batch` in one place with the same message, naming it `flag`.
fn ensure_batch_support(lang: crate::lang::Lang, kind: Kind, flag: &str) -> Result<()> {
    use crate::lang::Lang;
    let unsupported = match lang {
        Lang::C | Lang::Php | Lang::Csharp | Lang::Powershell | Lang::Swift => Some(lang.name()),
        _ if kind == Kind::CAbi => Some(Lang::C.name()),
        _ => None,
    };
    if let Some(name) = unsupported {
        bail!("`{flag}` is not available for {name} units yet");
    }
    Ok(())
}

/// Adds batch classes to a bridged crate, then regenerates its bindings.
pub fn add_batches(crate_dir: &Path, specs: &[String]) -> Result<Refreshed> {
    add_batches_as(crate_dir, specs, "--batch")
}

/// `add_batches`, naming the option as the caller spells it: `--batch` on the command line,
/// `batch` for the MCP tool.
pub fn add_batches_as(crate_dir: &Path, specs: &[String], flag: &str) -> Result<Refreshed> {
    let manifest = Manifest::load(crate_dir)?;
    if !specs.is_empty() {
        ensure_batch_support(manifest.language, manifest.kind, flag)?;
    }
    let batches = parse_batches(specs, flag)?;
    edit_manifest_and_refresh(crate_dir, |manifest| {
        for b in batches {
            if !manifest.batches.contains(&b) {
                manifest.batches.push(b);
            }
        }
    })
}

/// Applies `edit` to the manifest, then regenerates the bindings; if they cannot be generated
/// the crate is left as it was.
fn edit_manifest_and_refresh(
    crate_dir: &Path,
    edit: impl FnOnce(&mut Manifest),
) -> Result<Refreshed> {
    let path = crate_dir.join(MANIFEST);
    let before = std::fs::read_to_string(&path).with_context(|| format!("{}", path.display()))?;
    let mut manifest = Manifest::load(crate_dir)?;
    edit(&mut manifest);
    if let Some(written) = manifest.root_written.clone() {
        manifest.root = written;
    }
    let kept = Manifest::load(crate_dir)?.batches;
    write_atomic(&path, &(serde_json::to_string_pretty(&manifest)? + "\n"))?;
    // A batch the port cannot serve leaves the crate as it was.
    refresh_crate(crate_dir)
        .inspect_err(|_| {
            let _ = write_atomic(&path, &before);
        })
        .map_err(|e| with_drop_hint(e, crate_dir, &kept, "--no-batch"))
}

/// Drops batch classes of a bridged crate, `function` (all of its batches) or `function:param`,
/// or every batch when `specs` is empty, then regenerates its bindings (`refresh --no-batch`).
pub fn drop_batches(crate_dir: &Path, specs: &[String]) -> Result<Refreshed> {
    drop_batches_as(crate_dir, specs, "--no-batch")
}

pub fn drop_batches_as(crate_dir: &Path, specs: &[String], flag: &str) -> Result<Refreshed> {
    let manifest = Manifest::load(crate_dir)?;
    let mut kept = if specs.is_empty() {
        Vec::new()
    } else {
        manifest.batches.clone()
    };
    for spec in specs {
        let names = |b: &crate::codegen_batch::Batch| match spec.split_once(':') {
            Some((function, param)) => b.function == function.trim() && b.param == param.trim(),
            None => b.function == spec.trim(),
        };
        if !kept.iter().any(names) {
            let listed: Vec<String> = manifest
                .batches
                .iter()
                .map(|b| format!("{}:{}", b.function, b.param))
                .collect();
            bail!(
                "`{flag}` `{spec}` names no batch of this crate (batches: {})",
                if listed.is_empty() {
                    "none".to_string()
                } else {
                    listed.join(", ")
                }
            );
        }
        kept.retain(|b| !names(b));
    }
    let java_batch_files = |m: &Manifest| {
        if m.kind == Kind::Ffi
            && matches!(
                m.language,
                crate::lang::Lang::Java | crate::lang::Lang::Kotlin
            )
        {
            crate::codegen_batch_native::java_paths(m)
        } else {
            Vec::new()
        }
    };
    let still = java_batch_files(&Manifest {
        proved: Vec::new(),
        batches: kept.clone(),
        ..manifest.clone()
    });
    let stale: Vec<String> = java_batch_files(&manifest)
        .into_iter()
        .filter(|p| !still.contains(p))
        .collect();
    let refreshed = edit_manifest_and_refresh(crate_dir, |manifest| manifest.batches = kept)?;
    let failed: Vec<String> = stale
        .into_iter()
        .filter(|path| {
            std::fs::remove_file(crate_dir.join(path))
                .is_err_and(|e| e.kind() != std::io::ErrorKind::NotFound)
        })
        .collect();
    if !failed.is_empty() {
        bail!(
            "the batches were dropped, but removing {} failed (delete {} by hand)",
            failed.join(", "),
            if failed.len() == 1 { "it" } else { "them" }
        );
    }
    Ok(refreshed)
}

fn with_drop_hint(
    e: anyhow::Error,
    crate_dir: &Path,
    batches: &[crate::codegen_batch::Batch],
    flag: &str,
) -> anyhow::Error {
    let text = format!("{e:#}");
    match batches
        .iter()
        .find(|b| text.contains(&format!("batch `{}:{}`", b.function, b.param)))
    {
        Some(b) => anyhow::anyhow!(
            "{text}. To drop this batch and keep the rest: rust-anything refresh {} {flag} {}",
            crate::app::cli_path(crate_dir),
            b.function
        ),
        None => e,
    }
}

/// Cargo.toml with the dependencies and library types today's bindings need, for crates
/// bridged by an older rust-anything; versions and features already set are kept.
fn with_template_deps(cargo: &str, template: &str) -> Result<String> {
    let mut doc: toml_edit::DocumentMut = cargo.parse().context("Cargo.toml")?;
    let template: toml_edit::DocumentMut = template.parse().context("Cargo.toml template")?;
    if let Some(want) = template.get("dependencies").and_then(|d| d.as_table()) {
        let deps = doc["dependencies"].or_insert(toml_edit::table());
        for (name, item) in want {
            if deps.get(name).is_none() {
                deps[name] = item.clone();
            }
        }
    }
    if let Some(want) = template.get("features").and_then(|d| d.as_table()) {
        let wanted_default = want
            .get("default")
            .and_then(toml_edit::Item::as_array)
            .cloned();
        let features = doc["features"].or_insert(toml_edit::table());
        let mut added = std::collections::HashSet::new();
        for (name, item) in want {
            if name == "default" {
                continue;
            }
            if features.get(name).is_none() {
                features[name] = item.clone();
                added.insert(name);
            }
        }
        // A generated feature that defaults on is a compatibility contract, not merely a table
        // entry. Older bridges can already have defaults (notably `global-allocator`), so merge
        // newly introduced template features without overriding an explicit opt-out.
        if let Some(wanted) = wanted_default {
            let newly_enabled: Vec<_> = wanted
                .iter()
                .filter_map(toml_edit::Value::as_str)
                .filter(|feature| added.contains(feature))
                .collect();
            if features.get("default").is_none() && !newly_enabled.is_empty() {
                features["default"] = toml_edit::value(toml_edit::Array::new());
            }
            if !newly_enabled.is_empty() {
                let enabled = features["default"]
                    .as_array_mut()
                    .context("Cargo.toml [features].default is not a list")?;
                for feature in newly_enabled {
                    if !enabled.iter().any(|item| item.as_str() == Some(feature)) {
                        enabled.push(feature);
                    }
                }
            }
        }
    }
    if let Some(kinds) = template.get("lib").and_then(|l| l.get("crate-type")) {
        doc["lib"]["crate-type"] = kinds.clone();
    }
    Ok(doc.to_string())
}

/// The global allocator of a crate, if it sets one: every crate of a language whose bridge takes
/// batches, with or without them. mimalloc leaves wasm alone, which runs on one thread; rusty_alloc
/// also replaces Rust's wasm allocator. Only Rust code uses this heap; every buffer that crosses
/// the bridge is copied or freed by Rust.
pub(crate) fn global_allocator(m: &Manifest) -> Option<Allocator> {
    use crate::lang::Lang;
    if m.kind == Kind::CAbi
        || matches!(
            m.language,
            Lang::C | Lang::Php | Lang::Csharp | Lang::Powershell | Lang::Swift
        )
    {
        return None;
    }
    match m.allocator {
        Allocator::Mimalloc if m.kind == Kind::Wasm => None,
        a => Some(a),
    }
}

/// `lib.rs` with the [`global_allocator`].
fn with_allocator(m: &Manifest, lib: String) -> String {
    let line = match global_allocator(m) {
        None => return lib,
        Some(Allocator::Mimalloc) => {
            "/// mimalloc: faster than the system allocator per call, and batches on all cores do not\n\
             /// serialize on it.\n\
             #[cfg(feature = \"global-allocator\")]\n\
             #[global_allocator]\nstatic GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;\n"
        }
        Some(Allocator::RustyAlloc) => {
            "/// rusty_alloc: faster than the system allocator per call, and batches on all cores do\n\
             /// not serialize on it.\n\
             #[cfg(feature = \"global-allocator\")]\n\
             #[global_allocator]\n\
             static GLOBAL: rusty_alloc_api::RustyAlloc = rusty_alloc_api::RustyAlloc;\n"
        }
    };
    lib.replacen("pub mod port;", &format!("pub mod port;\n\n{line}"), 1)
}

/// Cargo.toml with rayon (and the global allocator) when batches run on all cores.
fn with_rayon(m: &Manifest, cargo: String) -> Result<String> {
    let mut doc: toml_edit::DocumentMut = cargo.parse().context("Cargo.toml")?;
    let deps = doc["dependencies"].or_insert(toml_edit::table());
    // Batch methods take their other parameters as napi values; structured ones need serde.
    if m.kind == Kind::Napi
        && !m.batches.is_empty()
        && let Some(napi) = deps.get_mut("napi")
    {
        let mut table = toml_edit::InlineTable::new();
        match napi {
            toml_edit::Item::Value(toml_edit::Value::String(v)) => {
                table.insert("version", v.value().clone().into());
            }
            toml_edit::Item::Value(toml_edit::Value::InlineTable(t)) => table = t.clone(),
            _ => {}
        }
        let mut features = table
            .get("features")
            .and_then(|f| f.as_array())
            .cloned()
            .unwrap_or_default();
        if !features.iter().any(|f| f.as_str() == Some("serde-json")) {
            features.push("serde-json");
        }
        table.insert("features", toml_edit::Value::Array(features));
        *napi = toml_edit::value(table);
    }
    if crate::codegen_batch::needs_rayon(m) && deps.get("rayon").is_none() {
        deps["rayon"] = toml_edit::value("1");
    }
    match global_allocator(m) {
        Some(Allocator::Mimalloc) => with_mimalloc(&mut doc),
        Some(Allocator::RustyAlloc) if deps.get("rusty_alloc-api").is_none() => {
            deps["rusty_alloc-api"] = toml_edit::value("2.6");
        }
        _ => {}
    }
    if global_allocator(m).is_some() {
        let features = doc["features"].or_insert(toml_edit::table());
        if features.get(ALLOCATOR_FEATURE).is_none() {
            features[ALLOCATOR_FEATURE] = toml_edit::value(toml_edit::Array::new());
        }
        // A Python extension owns its allocator, but multiple workspace rlibs must not each set one.
        let owner = if m.kind == Kind::Pyo3 {
            if let Some(default) = features.get_mut("default").and_then(|f| f.as_array_mut()) {
                default.retain(|f| f.as_str() != Some(ALLOCATOR_FEATURE));
            }
            codegen::PYTHON_MODULE
        } else {
            "default"
        };
        let enabled = features[owner].or_insert(toml_edit::value(toml_edit::Array::new()));
        if let Some(enabled) = enabled.as_array_mut()
            && !enabled
                .iter()
                .any(|f| f.as_str() == Some(ALLOCATOR_FEATURE))
        {
            enabled.push(ALLOCATOR_FEATURE);
        }
    }
    Ok(doc.to_string())
}

pub const ALLOCATOR_FEATURE: &str = "global-allocator";

pub(crate) fn allocator_in(lib: &str) -> Option<&'static str> {
    if lib.contains("static GLOBAL: mimalloc::MiMalloc") {
        Some("mimalloc")
    } else if lib.contains("static GLOBAL: rusty_alloc_api::RustyAlloc") {
        Some("rusty_alloc")
    } else if lib.contains("#[global_allocator]") {
        Some("a global allocator of its own")
    } else {
        None
    }
}

fn allocator_change(before: Option<&str>, after: Option<&str>) -> Option<String> {
    if before == after {
        return None;
    }
    Some(match (before, after) {
        (None, Some(now)) => format!(
            "The crate now uses {now} as its global allocator (every crate gets one, not only crates with batches); rebuild and run `bench` to see the difference."
        ),
        (Some(was), Some(now)) => format!(
            "The crate's global allocator changed from {was} to {now}; rebuild and run `bench` to see the difference."
        ),
        (Some(was), None) => format!(
            "The crate no longer sets a global allocator ({was} before), so it uses the system's; rebuild and run `bench` to see the difference."
        ),
        (None, None) => return None,
    })
}

/// The mimalloc feature a library loaded at run time needs. mimalloc's C code takes the
/// initial-exec TLS model by default, which needs static TLS, and glibc keeps only a small reserve
/// of it for the libraries `dlopen` loads: Node addons, Python and Ruby extensions, JNI and
/// P/Invoke libraries. A process that loads several bridged crates with batches runs out of it: the
/// second napi module failed with "cannot allocate memory in static TLS block". With this feature
/// the crate needs none.
pub const MIMALLOC_DLOPEN_FEATURE: &str = "local_dynamic_tls";

/// The targets that build mimalloc v2 (its `v2` feature) instead of v3, the crate's default since
/// 0.1.49. On Apple systems mimalloc v3 keeps a thread's heap in two fixed slots of the thread's
/// data (108 and 109), the same slots in every library, so a second crate with batches found the
/// first one's heap there: on macOS, a Node process with two such napi modules printed nothing,
/// not even an error. v2 keeps the heap in a thread local of each library. mimalloc moved v3 to
/// pthread keys on macOS in 3.4.4; the crate bundled 3.3.2 when this was written.
pub const MIMALLOC_V2_TARGET: &str = r#"cfg(target_vendor = "apple")"#;

/// The first mimalloc crate that offers its `v2` feature (0.1.48 and older build v2 alone).
const MIMALLOC_V2_VERSION: &str = "0.1.49";

/// Gives a crate mimalloc with [`MIMALLOC_DLOPEN_FEATURE`], and with `v2` on
/// [`MIMALLOC_V2_TARGET`]. `refresh` reads the Cargo.toml of a crate bridged before, which says
/// `mimalloc = "0.1"`: each entry keeps its version and features and gains the one it lacks.
fn with_mimalloc(doc: &mut toml_edit::DocumentMut) {
    mimalloc_with_feature(&mut doc["dependencies"], "0.1", MIMALLOC_DLOPEN_FEATURE);
    // Implicit, so that no empty `[target]` or `[target.'cfg(...)']` header is written.
    let implicit = || {
        let mut table = toml_edit::Table::new();
        table.set_implicit(true);
        toml_edit::Item::Table(table)
    };
    let deps = doc["target"].or_insert(implicit())[MIMALLOC_V2_TARGET]
        .or_insert(implicit())["dependencies"]
        .or_insert(toml_edit::table());
    mimalloc_with_feature(deps, MIMALLOC_V2_VERSION, "v2");
}

/// Adds `mimalloc = { version, features = [feature] }` to `deps`, or the feature to the mimalloc
/// that is there.
fn mimalloc_with_feature(deps: &mut toml_edit::Item, version: &str, feature: &str) {
    let version = match deps.get("mimalloc") {
        None => Some(version.to_owned()),
        Some(dep) => dep.as_str().map(str::to_owned),
    };
    if let Some(version) = version {
        let mut table = toml_edit::InlineTable::new();
        table.insert("version", version.into());
        deps["mimalloc"] = toml_edit::value(table);
    }
    let Some(dep) = deps
        .get_mut("mimalloc")
        .and_then(toml_edit::Item::as_table_like_mut)
    else {
        return;
    };
    let mut features = dep
        .get("features")
        .and_then(toml_edit::Item::as_array)
        .cloned()
        .unwrap_or_default();
    if !features.iter().any(|f| f.as_str() == Some(feature)) {
        features.push(feature);
        dep.insert("features", toml_edit::value(features));
    }
}

/// The language-side loader: `index.cjs` for JS, the wrapper package for Python.
pub(crate) fn loader_file(m: &Manifest, api: &codegen::PortApi) -> (String, String) {
    match m.kind {
        Kind::Pyo3 => (
            format!("python/{}/__init__.py", m.lib_name()),
            crate::codegen_py::package_init(m, api),
        ),
        _ => (
            "index.cjs".into(),
            codegen::index_cjs(m, &codegen::without_compile_once(m, api))
                + &crate::codegen_tswire::index_cjs(m, &codegen::without_compile_once(m, api))
                + &crate::codegen_batch::index_cjs(m, &codegen::without_compile_once(m, api))
                + &codegen::compile_once_cjs(&codegen::compile_once(m, api))
                + &codegen::guard_cjs(
                    api,
                    &crate::codegen_tswire::wired(m, &codegen::without_compile_once(m, api)),
                )
                + &adapter_guard(m).map_or_else(String::new, |file| {
                    codegen::adapter_guard_cjs(api, &guard_require(m, &file))
                })
                + codegen::whole_module_cjs(m),
        ),
    }
}

pub fn kind_advice(kind: Kind, planned: Bridge, crate_name: &str) -> Option<String> {
    match (kind, planned) {
        (Kind::Napi, Bridge::WasmBindgen) => Some(format!(
            "Kind: napi, to port and measure in Node (record, diff, bench and gate run it there). \
             The plan ships this unit as wasm-bindgen, which runs in browsers too: once gate passes, \
             bridge it again with `--kind wasm --name {crate_name}-wasm`, copy src/port.rs into \
             that crate and run `refresh`; one port.rs serves both"
        )),
        (Kind::Wasm, _) => Some(format!(
            "Kind: wasm, to ship (browsers and Node). To measure the port in Node without the \
             wasm boundary, bridge it again with `--kind napi --name {crate_name}-napi`, copy \
             src/port.rs into that crate and run `refresh`; one port.rs serves both"
        )),
        _ => None,
    }
}

pub fn regexp_costs(root: &Path, exports: &[ExportedFn]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut texts: std::collections::HashMap<&str, String> = std::collections::HashMap::new();
    let ident = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
    for f in exports {
        let advice = |what: &str, param: &str| {
            format!(
                "`{}` ({}:{}): {what}: the port must reproduce V8's RegExp parser, its errors and \
                 its matching for every pattern a caller can pass. Narrow what `record`, `fuzz` and \
                 `gate` draw with `\"domain\": {{ \"params\": {{ \"{}\": {{ \"{param}\": [...] }} }} }}` \
                 in {MANIFEST}, or accept that cost",
                f.name, f.file, f.line, f.name
            )
        };
        for p in &f.params {
            if without_literals(&p.ts_type)
                .split(|c: char| !ident(c))
                .any(|w| w == "RegExp")
            {
                out.push(advice(&format!("`{}` is a RegExp", p.name), &p.name));
            }
        }
        let text = texts
            .entry(f.file.as_str())
            .or_insert_with(|| std::fs::read_to_string(root.join(&f.file)).unwrap_or_default());
        let next = exports
            .iter()
            .filter(|g| g.file == f.file && g.line > f.line)
            .map(|g| g.line)
            .min();
        for (n, line) in text.lines().enumerate() {
            let n = u32::try_from(n + 1).unwrap_or(u32::MAX);
            if n < f.line || next.is_some_and(|next| n >= next) {
                continue;
            }
            for (at, _) in line.match_indices("RegExp(") {
                if line[..at].chars().next_back().is_some_and(ident) {
                    continue;
                }
                let arg = line[at + "RegExp(".len()..]
                    .split([',', ')'])
                    .next()
                    .unwrap_or_default()
                    .trim();
                let root_name: String = arg.chars().take_while(|c| ident(*c)).collect();
                if let Some(p) = f.params.iter().find(|p| p.name == root_name) {
                    out.push(advice(&format!("`{arg}` reaches `new RegExp`"), &p.name));
                }
            }
        }
    }
    out.dedup();
    out
}

const GUARD_EXTENSIONS: [&str; 6] = ["js", "cjs", "mjs", "ts", "mts", "cts"];

pub fn adapter_guard(m: &Manifest) -> Option<String> {
    if m.language != crate::lang::Lang::Ts {
        return None;
    }
    let mut files: Vec<&str> = Vec::new();
    for f in &m.exports {
        if !files.contains(&f.file.as_str()) {
            files.push(&f.file);
        }
    }
    files.into_iter().find_map(|file| {
        let (dir, name) = file.rsplit_once('/').map_or(("", file), |(d, n)| (d, n));
        let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
        GUARD_EXTENSIONS.iter().find_map(|ext| {
            let candidate = if dir.is_empty() {
                format!("{stem}.guard.{ext}")
            } else {
                format!("{dir}/{stem}.guard.{ext}")
            };
            m.root.join(&candidate).is_file().then_some(candidate)
        })
    })
}

pub(crate) fn guard_require(m: &Manifest, file: &str) -> String {
    let text = |s: &str| serde_json::to_string(s).unwrap_or_default();
    match &m.root_written {
        Some(root) => format!(
            "require('node:path').join(__dirname, {}, {})",
            text(&root.to_string_lossy().replace('\\', "/")),
            text(file)
        ),
        None => text(&m.root.join(file).to_string_lossy()),
    }
}

/// A port function whose doc line does not name an export (`/// Port of \`Integer.toString\``)
/// takes the name of the export it was generated for, matched by its Rust name. One that matches
/// no export and has no doc name keeps its Rust name in Python and Ruby, whose callers write
/// snake_case, instead of the camelCase default. Python's loader has `_names` of its own, so a
/// helper named like one keeps the default there.
pub fn match_export_names(m: &Manifest, api: &mut codegen::PortApi) {
    let python = m.language == crate::lang::Lang::Python;
    let snake = python || m.language == crate::lang::Lang::Ruby;
    for f in &mut api.functions {
        if m.exports.iter().any(|e| e.name == f.js_name) {
            continue;
        }
        let rust = f.rust_name.trim_start_matches("r#");
        if let Some(e) = m
            .exports
            .iter()
            .find(|e| snake_case(&e.name).trim_start_matches("r#") == rust)
        {
            f.js_name = e.name.clone();
        } else if snake
            && !api.doc_named.contains(&f.rust_name)
            && !(python && rust.starts_with('_'))
        {
            f.js_name = rust.to_string();
        }
    }
}

/// The Rust names of the port functions that match no export of the original.
fn not_exports(m: &Manifest, api: &codegen::PortApi) -> Vec<String> {
    let once = codegen::compile_once(m, api);
    api.functions
        .iter()
        .filter(|f| !m.exports.iter().any(|e| e.name == f.js_name))
        .filter(|f| !once.iter().any(|o| o.compile.rust_name == f.rust_name))
        .map(|f| f.rust_name.clone())
        .collect()
}

/// What `refresh` rewrote.
#[derive(Debug, Serialize)]
pub struct Refreshed {
    pub functions: Vec<String>,
    pub files: Vec<String>,
    /// Bound functions that match no export of the original, by Rust name: a `pub` helper in
    /// `port.rs` that is now part of the bridged API.
    pub not_exports: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allocator: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

/// Regenerates the binding layer (`lib.rs`, `index.cjs`, `js.rs`) from the signatures in
/// `port.rs`, and adds the dependencies they need to Cargo.toml. Never touches `port.rs`.
pub fn refresh(crate_dir: &Path) -> Result<Refreshed> {
    let batches = Manifest::load(crate_dir)?.batches;
    let lib = |dir: &Path| std::fs::read_to_string(dir.join("src/lib.rs")).unwrap_or_default();
    let before = allocator_in(&lib(crate_dir));
    let mut refreshed = refresh_crate(crate_dir)
        .map_err(|e| with_drop_hint(e, crate_dir, &batches, "--no-batch"))?;
    refreshed.allocator = allocator_change(before, allocator_in(&lib(crate_dir)));
    Ok(refreshed)
}

fn refresh_crate(crate_dir: &Path) -> Result<Refreshed> {
    let manifest = Manifest::load(crate_dir)?;
    if manifest.kind == Kind::CAbi {
        let port = std::fs::read_to_string(crate_dir.join("src/port.rs"))
            .context("reading src/port.rs")?;
        let mut files = c_bindings(&manifest, &port);
        let cargo =
            std::fs::read_to_string(crate_dir.join("Cargo.toml")).context("reading Cargo.toml")?;
        files.push((
            "Cargo.toml".into(),
            with_template_deps(&cargo, &crate::codegen_c::cargo_toml(&manifest))?,
        ));
        write_files(crate_dir, &files)?;
        format_rust(crate_dir);
        return Ok(Refreshed {
            functions: manifest.exports.iter().map(|f| f.name.clone()).collect(),
            files: files.into_iter().map(|(p, _)| p).collect(),
            not_exports: Vec::new(),
            allocator: None,
            notes: Vec::new(),
        });
    }
    if manifest.kind == Kind::Ffi {
        let port = std::fs::read_to_string(crate_dir.join("src/port.rs"))
            .context("reading src/port.rs")?;
        let mut api = codegen::parse_port(&port);
        match_export_names(&manifest, &mut api);
        let files = ffi_bindings(&manifest, &api)?;
        let cargo =
            std::fs::read_to_string(crate_dir.join("Cargo.toml")).context("reading Cargo.toml")?;
        let template = if manifest.language == crate::lang::Lang::Ruby {
            crate::codegen_ruby::cargo_toml(&manifest)
        } else {
            crate::codegen_ffi::cargo_toml(&manifest)
        };
        let cargo = with_template_deps(&cargo, &template)?;
        // Publish the feature contract before sources that rely on it. An interrupted refresh of
        // an older crate must not leave newly gated exports behind an older manifest.
        let files = ffi_refresh_files_manifest_first(files, with_rayon(&manifest, cargo)?);
        write_files(crate_dir, &files)?;
        format_rust(crate_dir);
        format_wrapper(crate_dir);
        return Ok(Refreshed {
            functions: api.functions.iter().map(|f| f.js_name.clone()).collect(),
            files: files.into_iter().map(|(p, _)| p).collect(),
            not_exports: not_exports(&manifest, &api),
            allocator: None,
            notes: Vec::new(),
        });
    }
    let port =
        std::fs::read_to_string(crate_dir.join("src/port.rs")).context("reading src/port.rs")?;
    let mut fns = codegen::parse_port(&port);
    match_export_names(&manifest, &mut fns);
    if fns.functions.is_empty() && fns.classes.is_empty() {
        bail!("src/port.rs has no `pub fn` or ported class: nothing to bind");
    }
    let modules = codegen::Modules {
        utf16: crate_dir.join("src/utf16.rs").exists(),
        js: needs_js(&fns) || crate_dir.join("src/js.rs").exists(),
    };
    let mut files: Vec<(String, String)> = vec![
        ("src/lib.rs".into(), js_lib_rs(&manifest, &fns, &modules)?),
        loader_file(&manifest, &fns),
    ];
    if modules.js {
        files.push(("src/js.rs".into(), codegen::JS_RS.to_string()));
    }
    if crate::codegen_tswire::uses_wire(&manifest, &codegen::without_compile_once(&manifest, &fns))
    {
        files.push(("src/wire.rs".into(), crate::wire::wire_rs(true)));
    }
    let extension = manifest.kind == Kind::Pyo3
        || (manifest.kind == Kind::Ffi && manifest.language == crate::lang::Lang::Ruby);
    let build_rs = crate_dir.join("build.rs");
    if extension
        && (!build_rs.exists()
            || std::fs::read_to_string(&build_rs).is_ok_and(|t| t == OLD_DYNAMIC_LOOKUP_BUILD_RS))
    {
        files.push(("build.rs".into(), DYNAMIC_LOOKUP_BUILD_RS.into()));
    }
    if manifest.kind == Kind::Pyo3 && fns.needs_json() {
        files.push(("src/pyconv.rs".into(), crate::codegen_py::PYCONV_RS.into()));
        files.push(("src/pynum.rs".into(), crate::codegen_py::PYNUM_RS.into()));
    }
    let cargo_path = crate_dir.join("Cargo.toml");
    let cargo = std::fs::read_to_string(&cargo_path).context("reading Cargo.toml")?;
    let cargo = codegen::ensure_deps(&cargo, manifest.kind, &fns, modules.js)
        .map_err(anyhow::Error::msg)?;
    let cargo = with_rayon(&manifest, cargo)?;
    files.push(("Cargo.toml".into(), cargo));
    write_files(crate_dir, &files)?;
    format_rust(crate_dir);
    Ok(Refreshed {
        functions: fns
            .functions
            .iter()
            .map(|f| f.js_name.clone())
            .chain(fns.classes.iter().map(|c| format!("class {}", c.js_name)))
            .collect(),
        files: files.into_iter().map(|(p, _)| p).collect(),
        not_exports: not_exports(&manifest, &fns),
        allocator: None,
        notes: Vec::new(),
    })
}

/// `build.rs` for Python and Ruby extensions: on macOS the library (and its test binary) links
/// against symbols the interpreter provides only at load time.
pub(crate) const DYNAMIC_LOOKUP_BUILD_RS: &str = r#"fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo:rustc-link-arg=-Wl,-undefined,dynamic_lookup");
    }
}
"#;

pub(crate) const OLD_DYNAMIC_LOOKUP_BUILD_RS: &str = r#"fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo:rustc-link-arg=-Wl,-undefined,dynamic_lookup");
    }
}
"#;

pub(crate) fn plain_name(name: &str) -> bool {
    let bare = name
        .strip_prefix('`')
        .and_then(|n| n.strip_suffix('`'))
        .or_else(|| name.strip_prefix('@'))
        .unwrap_or(name);
    !bare.is_empty()
        && bare.chars().all(|c| {
            if c.is_ascii() {
                c.is_ascii_alphanumeric() || matches!(c, '_' | '$' | '-' | '?' | '!' | '.' | ':')
            } else {
                !c.is_control() && !c.is_whitespace()
            }
        })
}

fn plain_path(path: &str, language: crate::lang::Lang) -> bool {
    use crate::lang::Lang;
    let unicode_escape =
        !cfg!(windows) && matches!(language, Lang::Java | Lang::Kotlin) && path.contains("\\u");
    !unicode_escape
        && !path.contains("*/")
        && !path.contains("\"\"\"")
        && !path
            .chars()
            .any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))
}

fn validate_names(m: &Manifest) -> Result<()> {
    let name = |what: &str, name: &str| -> Result<()> {
        ensure!(
            plain_name(name),
            "invalid {what} name {name:?}: a name written into generated code may hold only \
             letters, digits, `_`, `$`, `-`, `?`, `!`, `.` and `:`"
        );
        Ok(())
    };
    let path = |what: &str, path: &str| -> Result<()> {
        ensure!(
            plain_path(path, m.language),
            "invalid {what} path {path:?}: it is written into comments of the generated code, so \
             it cannot hold a line break, another control character, `*/` or `\"\"\"`"
        );
        Ok(())
    };
    path("unit", &m.unit)?;
    for f in m
        .exports
        .iter()
        .chain(m.classes.iter().flat_map(|c| &c.methods))
    {
        name("export", &f.name)?;
        path("source", &f.file)?;
        for p in &f.params {
            name("parameter", &p.name)?;
        }
        for t in &f.throws {
            name("exception", t)?;
        }
        for i in &f.throws_imports {
            let i = i.strip_prefix("static ").unwrap_or(i);
            name("import", i.strip_suffix(".*").unwrap_or(i))?;
        }
    }
    for b in &m.batches {
        name("batch function", &b.function)?;
        name("batch parameter", &b.param)?;
    }
    for c in &m.classes {
        name("class", &c.name)?;
        path("source", &c.file)?;
        for p in &c.constructor {
            name("parameter", &p.name)?;
        }
    }
    Ok(())
}

/// Rejects Cargo package names that would produce invalid `Cargo.toml` / Rust library names or
/// write outside `<root>/rust/` via path separators.
fn validate_crate_name(name: &str) -> Result<&str> {
    const RUST_KEYWORDS: &[&str] = &[
        "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum",
        "extern", "false", "fn", "for", "gen", "if", "impl", "in", "let", "loop", "match", "mod",
        "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super",
        "trait", "true", "type", "unsafe", "use", "where", "while", "abstract", "become", "box",
        "do", "final", "macro", "override", "priv", "try", "typeof", "unsized", "virtual", "yield",
    ];
    const WINDOWS_RESERVED: &[&str] = &[
        "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
        "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
    ];
    let first = name.bytes().next();
    let valid_chars = first.is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    if !valid_chars {
        bail!(
            "invalid crate name `{name}`: must be non-empty, start with an ASCII letter or `_`, \
             and use only ASCII letters, digits, `-` and `_`"
        );
    }
    let lib = name.replace('-', "_");
    if lib == "_" || RUST_KEYWORDS.contains(&lib.as_str()) {
        bail!("invalid crate name `{name}`: `{lib}` is a reserved Rust keyword");
    }
    let lower = name.to_ascii_lowercase();
    if WINDOWS_RESERVED.contains(&lower.as_str()) {
        bail!("invalid crate name `{name}`: `{name}` is a reserved filename on Windows");
    }
    Ok(name)
}

/// The crate folder `bridge` creates for a unit when `--out` and `--name` are not given.
pub(crate) fn default_crate_dir(root: &Path, unit_id: &str) -> PathBuf {
    root.join("rust").join(default_unit_crate_name(unit_id))
}

fn default_unit_crate_name(unit_id: &str) -> String {
    let stem = unit_id
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or("unit")
        .split('.')
        .next()
        .unwrap_or("unit");
    default_crate_name(stem)
}

/// Derives a valid Cargo crate name from a unit's file/folder stem.
fn default_crate_name(stem: &str) -> String {
    let clean: String = stem
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let trimmed = clean.trim_matches('-');
    if trimmed.is_empty() {
        "unit-rs".to_string()
    } else if trimmed.as_bytes()[0].is_ascii_digit() {
        format!("unit-{trimmed}-rs")
    } else {
        format!("{trimmed}-rs")
    }
}

pub fn bridge(opts: &Options) -> Result<Outcome> {
    bridge_as(opts, "--batch")
}

/// `bridge`, naming `batch` as the caller spells it: `--batch` on the command line, `batch` for
/// the MCP tool.
pub fn bridge_as(opts: &Options, batch_flag: &str) -> Result<Outcome> {
    bridge_selected(opts, batch_flag, None, None)
}

/// `go` profiles one function. For Go packages, retain all sibling declarations
/// and effects for analysis, then apply the selection to the eligible exports.
pub(crate) fn bridge_profiled(
    opts: &Options,
    function: &str,
    analysis: Option<analyze::Report>,
) -> Result<Outcome> {
    bridge_selected(opts, "--batch", Some(function), analysis)
}

fn bridge_selected(
    opts: &Options,
    batch_flag: &str,
    function: Option<&str>,
    analysis: Option<analyze::Report>,
) -> Result<Outcome> {
    let explicit_name = opts.name.as_deref().map(validate_crate_name).transpose()?;
    let root = crate::walk::resolve_root(opts.root)?;
    let lang = opts
        .lang
        .unwrap_or_else(|| crate::lang::Lang::detect(&root));
    let report = match analysis {
        Some(report) if report.language == lang => report,
        _ => analyze::analyze_lang(&root, lang)?,
    };
    let wanted = opts.unit.trim_start_matches("./");
    let whole = report.units.iter().find(|u| {
        std::iter::once(&u.id)
            .chain(&u.merged)
            .any(|id| id == wanted || id.trim_end_matches('/') == wanted.trim_end_matches('/'))
    });
    let single = || {
        report
            .units
            .iter()
            .find(|u| u.files.iter().any(|f| f == wanted))
            .map(|u| {
                let mut one = u.clone();
                one.id = wanted.to_string();
                // A Go file is not buildable on its own: its package is the unit, so the whole
                // unit's files stay, and a type in a sibling file is still visible.
                if lang != crate::lang::Lang::Go {
                    one.files = vec![wanted.to_string()];
                    // Only the selected file's own errors count when it is bridged on its own.
                    one.parse_errors = usize::from(u.parse_error_files.iter().any(|f| f == wanted));
                    one.parse_error_files.retain(|f| f == wanted);
                }
                one
            })
    };
    let unit = match whole.cloned().or_else(single) {
        Some(unit) => unit,
        None => bail!(
            "no unit or source file `{wanted}`; `rust-anything analyze` lists unit ids, and any \
             source file inside a unit can be bridged on its own"
        ),
    };
    let unit = &unit;
    if matches!(unit.status, Status::Keep | Status::Blocked) && !opts.force {
        bail!(
            "unit `{}` is {}: {}. Pass --force to bridge it anyway.",
            unit.id,
            unit.status.label(),
            unit.notes.first().map_or("", String::as_str)
        );
    }
    // A syntax error can hide the functions after it, or mangle one: the export list below would
    // be shorter than the file's, and nothing else says so.
    if unit.parse_errors > 0 && !opts.force {
        bail!(
            "unit `{}` has {} (a syntax error, or a file that is not UTF-8): its export list may \
             miss functions that follow the error. Fix the syntax or save the file as UTF-8 (run \
             `rust-anything analyze` to see where), or pass --force to bridge only what was read.",
            unit.id,
            crate::report::count(unit.parse_errors, "parse error"),
        );
    }
    if let Some(k @ (Kind::Napi | Kind::Wasm)) = opts.kind
        && lang != crate::lang::Lang::Ts
    {
        bail!(
            "--kind {} is for TS/JS units; {wanted} is {} and is bridged with {}",
            if k == Kind::Napi { "napi" } else { "wasm" },
            lang.name(),
            Bridge::for_lang(lang).label()
        );
    }
    let kind = opts.kind.unwrap_or(match unit.bridge {
        Bridge::WasmBindgen => Kind::Wasm,
        Bridge::Pyo3 => Kind::Pyo3,
        Bridge::CAbi => Kind::CAbi,
        Bridge::Cgo
        | Bridge::Magnus
        | Bridge::Jni
        | Bridge::PhpFfi
        | Bridge::DotnetFfi
        | Bridge::PwshFfi
        | Bridge::SwiftFfi => Kind::Ffi,
        _ => Kind::Napi,
    });
    if !opts.batch.is_empty() {
        ensure_batch_support(lang, kind, batch_flag)?;
    }

    let mut exports = Vec::new();
    let mut classes = Vec::new();
    let mut js_only = Vec::new();
    // Type parameters the exports declare, so an `--as-json` name none of them uses is refused.
    let mut type_params = Vec::new();
    // Name and file of each overloaded function already kept, so its other overloads join it.
    let mut kept_overloads = std::collections::HashSet::new();
    if lang == crate::lang::Lang::C {
        crate::lang::c::use_typedefs(&root);
    }
    if lang == crate::lang::Lang::Csharp {
        crate::lang::csharp::use_shapes(&root);
    }
    let mut foreign = Vec::new();
    let mut php_functions = Vec::new();
    let csharp_alias_collisions = if lang == crate::lang::Lang::Csharp {
        crate::lang::csharp::discover_unit_alias_collisions(&root, &unit.files)
    } else {
        crate::lang::csharp::UnitAliasCollisions::default()
    };
    // A Go package shares its types across files, so every file is read with its siblings.
    let mut go_package_texts = std::collections::BTreeMap::new();
    let mut skipped_go = Vec::new();
    if lang == crate::lang::Lang::Go {
        for file in &unit.files {
            match std::fs::read_to_string(root.join(file)) {
                Ok(text) => {
                    go_package_texts.insert(file, crate::recording::strip_enable_blocks(text));
                }
                Err(e) if opts.force => {
                    skipped_go.push(format!("Skipped Go source `{file}` under --force: {e}"))
                }
                Err(e) => return Err(e).with_context(|| format!("reading {file}")),
            }
        }
    }
    let mut go_exports = crate::lang::go::package_exports(
        go_package_texts
            .iter()
            .map(|(path, text)| (path.as_str(), text.as_str(), true)),
    );
    // The files of a unit share barrels and workspace packages: parse each once.
    let mut type_cache = TypeCache::default();
    for file in &unit.files {
        if file.ends_with(".vue") || file.ends_with(".svelte") || file.ends_with(".astro") {
            continue;
        }
        let text = if lang == crate::lang::Lang::Go {
            let Some(text) = go_package_texts.get(file) else {
                continue;
            };
            text.clone()
        } else if lang == crate::lang::Lang::Powershell {
            // PowerShell reads UTF-16 sources saved by the Windows ISE; Node and Python do not.
            let bytes =
                std::fs::read(root.join(file)).with_context(|| format!("reading {file}"))?;
            crate::recording::strip_enable_blocks(
                crate::lang::powershell::decode_source(&bytes)
                    .with_context(|| format!("reading {file}"))?
                    .into_owned(),
            )
        } else {
            crate::recording::strip_enable_blocks(
                std::fs::read_to_string(root.join(file))
                    .with_context(|| format!("reading {file}"))?,
            )
        };
        if lang != crate::lang::Lang::Ts {
            let (functions, foreign_classes) = if lang == crate::lang::Lang::Csharp {
                (
                    crate::lang::csharp::exports_with_alias_collisions(
                        file,
                        &text,
                        &csharp_alias_collisions.for_file(file),
                    ),
                    Vec::new(),
                )
            } else if lang == crate::lang::Lang::Go {
                (go_exports.remove(file).unwrap_or_default(), Vec::new())
            } else {
                crate::lang::project_exports(&root, lang, file, &text)
            };
            if lang == crate::lang::Lang::Php {
                php_functions.extend(functions);
            } else {
                foreign.extend(functions);
            }
            for class in foreign_classes {
                match keep_reason(&opts.keep, &class.name)
                    .or_else(|| class_reason(&class, &[], false))
                {
                    Some(reason) => js_only.push(JsOnly {
                        name: class.name,
                        file: class.file,
                        line: class.line,
                        reason: format!("class: {reason}"),
                    }),
                    None => classes.push(class),
                }
            }
            continue;
        }
        let types = types_in_scope_cached(&root, file, &text, &mut type_cache);
        let aliases = AliasIndex::new(&types);
        for mut class in exported_classes(file, &text) {
            let kept = keep_reason(&opts.keep, &class.name);
            match kept.or_else(|| class_reason(&class, &types, true)) {
                Some(reason) => js_only.push(JsOnly {
                    name: class.name,
                    file: class.file,
                    line: class.line,
                    reason: format!("class: {reason}"),
                }),
                None => {
                    for p in &mut class.constructor {
                        p.ts_type = resolve_aliases_with(&p.ts_type, &aliases);
                    }
                    for m in &mut class.methods {
                        for p in &mut m.params {
                            p.ts_type = resolve_aliases_with(&p.ts_type, &aliases);
                        }
                        m.returns = resolve_aliases_with(&m.returns, &aliases);
                    }
                    classes.push(class);
                }
            }
        }
        type_params.extend(declared_type_params(&root, file, &text));
        for mut f in ts_functions(&root, file, &text, &types) {
            substitute_json(&mut f, &opts.as_json);
            let kept = keep_reason(&opts.keep, &f.name);
            match kept.or_else(|| js_only_reason(&f, &types)) {
                Some(reason) => js_only.push(JsOnly {
                    name: f.name,
                    file: f.file,
                    line: f.line,
                    reason,
                }),
                None => exports.push(f),
            }
        }
    }
    // Java's nested methods can share a wire name with a top-level export in
    // another file. Resolve all receivers before deciding which methods stay.
    if lang == crate::lang::Lang::Java {
        crate::lang::java::qualify_clashing_methods(&mut foreign);
    }
    for f in foreign.iter().cloned() {
        // The overloads of one name (Java, Kotlin, C#) stay in the original together:
        // one name in one file, not two exports that would replace each other, whether
        // they stay for being overloaded or because `--keep` names them.
        let overload = f.blocker.as_deref() == Some(crate::lang::OVERLOADED);
        match keep_reason(&opts.keep, &f.name).or_else(|| js_only_reason(&f, &[])) {
            Some(_) if overload && !kept_overloads.insert((f.name.clone(), f.file.clone())) => {}
            Some(reason) => js_only.push(JsOnly {
                name: f.name,
                file: f.file,
                line: f.line,
                reason,
            }),
            None => exports.push(f),
        }
    }
    if lang == crate::lang::Lang::Php {
        crate::lang::php::resolve_unit_readers(&root, &mut php_functions);
        crate::lang::php::qualify_clashing_methods(&mut php_functions);
        foreign.extend(php_functions.iter().cloned());
        // A PHP class lives in one file: its methods get their reasons together, so one method
        // that stays keeps the whole class.
        let mut planned: Vec<(ExportedFn, Option<String>)> = php_functions
            .into_iter()
            .map(|f| {
                let reason = keep_reason(&opts.keep, &f.name).or_else(|| js_only_reason(&f, &[]));
                (f, reason)
            })
            .collect();
        keep_php_classes_together(&mut planned);
        for (f, reason) in planned {
            match reason {
                Some(reason) => js_only.push(JsOnly {
                    name: f.name,
                    file: f.file,
                    line: f.line,
                    reason,
                }),
                None => exports.push(f),
            }
        }
    }
    let outside = outside_state_calls(lang, &root, &mut None, &foreign);
    for (f, reason) in foreign
        .iter()
        .zip(state_through_calls_with(&foreign, &outside))
    {
        let Some(reason) = reason else { continue };
        if let Some(i) = exports
            .iter()
            .position(|e| e.name == f.name && e.file == f.file && e.line == f.line)
        {
            let f = exports.remove(i);
            js_only.push(JsOnly {
                name: f.name,
                file: f.file,
                line: f.line,
                reason,
            });
        }
    }
    if lang == crate::lang::Lang::Go
        && let Some(selected) = function
    {
        for f in exports.extract_if(.., |f| f.file != wanted || f.name != selected) {
            js_only.push(JsOnly {
                name: f.name,
                file: f.file,
                line: f.line,
                reason: "not hot in the profiled run; `go` ports one function".into(),
            });
        }
    }
    // A unit has one default export: when files bring more, they all stay in TS, since the port
    // names every export by itself.
    if lang == crate::lang::Lang::Ts
        && exports
            .iter()
            .map(|f| &f.name)
            .chain(js_only.iter().map(|j| &j.name))
            .filter(|n| *n == "default")
            .count()
            > 1
    {
        let (defaults, rest): (Vec<_>, Vec<_>) =
            exports.into_iter().partition(|f| f.name == "default");
        exports = rest;
        js_only.extend(defaults.into_iter().map(|f| JsOnly {
            name: f.name,
            file: f.file,
            line: f.line,
            reason: MULTI_DEFAULT_REASON.to_string(),
        }));
    }
    let named: Vec<(&str, &str)> = exports
        .iter()
        .map(|f| (f.file.as_str(), f.name.as_str()))
        .chain(classes.iter().map(|c| (c.file.as_str(), c.name.as_str())))
        .chain(js_only.iter().map(|j| (j.file.as_str(), j.name.as_str())))
        .collect();
    let mut gaps = crate::export_gaps::account(&root, lang, &named, &unit.files);
    let mut defined: Vec<(&str, String)> = exports
        .iter()
        .map(|f| (f.name.as_str(), format!("{}:{}", f.file, f.line)))
        .chain(
            classes
                .iter()
                .map(|c| (c.name.as_str(), format!("{}:{}", c.file, c.line))),
        )
        .chain(
            js_only
                .iter()
                .map(|j| (j.name.as_str(), format!("{}:{}", j.file, j.line))),
        )
        .collect();
    defined.sort();
    if let Some(left) = gaps
        .functions()
        .filter(|l| l.conditional && keep_reason(&opts.keep, &l.name).is_some())
        .find(|l| !defined.iter().any(|(name, _)| *name == l.name))
    {
        bail!(
            "--keep `{}`: it is defined only under a condition ({}:{}), so it stays in the original \
             and cannot get an entry of its own",
            left.name,
            left.file,
            left.line
        );
    }
    check_keep(
        &opts.keep,
        &defined
            .iter()
            .map(|(name, _)| *name)
            .chain(
                gaps.functions()
                    .filter(|l| !l.conditional)
                    .map(|l| l.name.as_str()),
            )
            .collect::<Vec<_>>(),
        &unit.id,
    )?;
    if lang != crate::lang::Lang::Ts && !opts.as_json.is_empty() {
        let tip = if lang == crate::lang::Lang::Python {
            " The Python bridge already maps generic data to JSON values."
        } else {
            ""
        };
        bail!(
            "--as-json is for TS/JS units. {wanted} is {} and uses {}.{tip}",
            lang.name(),
            Bridge::for_lang(lang).label()
        );
    }
    check_as_json(&opts.as_json, &type_params, &unit.id)?;
    if let Some(pair) = defined
        .windows(2)
        .find(|w| w[0].0 == w[1].0 && !(lang == crate::lang::Lang::Ts && w[0].0 == "default"))
    {
        bail!(
            "`{}` is defined twice in `{}` ({} and {}), and the bridge names every export by \
             itself, so one would silently replace the other. Bridge the module you want on its \
             own (`rust-anything bridge <root> <that file>`), or rename one of them",
            pair[0].0,
            unit.id,
            pair[0].1,
            pair[1].1
        );
    }
    let taken: std::collections::HashSet<String> =
        defined.iter().map(|(name, _)| name.to_string()).collect();
    let mut rows = Vec::new();
    gaps.left_out.retain(|l| {
        let kept = !l.constant
            && !l.conditional
            && !taken.contains(&l.name)
            && !rows.iter().any(|r: &JsOnly| r.name == l.name);
        if kept {
            rows.push(JsOnly {
                name: l.name.clone(),
                file: l.file.clone(),
                line: l.line,
                reason: keep_reason(&opts.keep, &l.name)
                    .unwrap_or_else(|| crate::export_gaps::kept_reason(l)),
            });
        }
        !kept
    });
    js_only.extend(rows);
    // The C ABI keeps the C names; every other kind names the port function `snake_case(name)`.
    if kind != Kind::CAbi
        && let Some((a, b)) = rust_name_clash(&exports)
    {
        bail!(
            "`{}` ({}:{}) and `{}` ({}:{}) both become `{}` in Rust, so the crate would define \
             it twice. Keep one of them in {} with `--keep '{}'`, or bridge the file you want on its \
             own (`rust-anything bridge <root> <that file>`)",
            a.name,
            a.file,
            a.line,
            b.name,
            b.file,
            b.line,
            snake_case(&a.name),
            lang.name(),
            b.name
        );
    }
    if exports.is_empty() && classes.is_empty() && !js_only.is_empty() {
        bail!(
            "every export of `{}` must stay in {}: {}",
            unit.id,
            lang.name(),
            js_only
                .iter()
                .map(|j| format!("{} ({})", j.name, j.reason))
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    if exports.is_empty() && classes.is_empty() {
        bail!(
            "unit `{}` exports no functions; bridge a unit with an exported function API{}",
            unit.id,
            gaps.notes(lang)
                .iter()
                .map(|note| format!(". {}", note.trim_end_matches('.')))
                .collect::<String>()
        );
    }

    let crate_name = explicit_name
        .map(str::to_string)
        .unwrap_or_else(|| default_unit_crate_name(&unit.id));
    let crate_dir = opts
        .out
        .clone()
        .unwrap_or_else(|| root.join("rust").join(&crate_name));
    if crate_dir.exists()
        && std::fs::read_dir(&crate_dir)
            .with_context(|| format!("reading {}", crate_dir.display()))?
            .next()
            .is_some()
    {
        bail!(
            "{dir} already exists and is not empty; rust-anything never overwrites a port in \
             progress. Run `rust-anything refresh {arg}` to regenerate the bindings, pass --out or \
             --name for a new crate, or remove the folder to start over",
            dir = crate_dir.display(),
            arg = crate::app::cli_path(&crate_dir)
        );
    }

    // UTF-16 helpers matter for JS strings only; Python indexes code points, like `chars()`.
    let utf16 =
        lang == crate::lang::Lang::Ts && unit.risks.iter().any(|r| r.risk == Risk::StringOffsets);
    let mut manifest = Manifest {
        proved: Vec::new(),
        schema: SCHEMA.into(),
        root: root.clone(),
        root_written: None,
        unit: unit.id.clone(),
        language: lang,
        kind,
        crate_name: crate_name.clone(),
        exports: exports.clone(),
        classes: classes.clone(),
        js_only: js_only.clone(),
        batches: parse_batches(&opts.batch, batch_flag)?,
        allocator: opts.allocator,
        float_tolerance: None,
        ignore_key_order: false,
        messages: false,
        no_messages: false,
        end_state: None,
        domain: Default::default(),
    };
    validate_names(&manifest)?;
    // A crate inside its repository names the root relatively, so the committed manifest is
    // the same in every clone and holds no path of this machine.
    let mut on_disk = manifest.clone();
    let absolute_dir = std::path::absolute(&crate_dir).unwrap_or_else(|_| crate_dir.clone());
    let canonical_dir = absolute_dir
        .ancestors()
        .find_map(|a| Some(a.canonical().ok()?.join(absolute_dir.strip_prefix(a).ok()?)))
        .unwrap_or_else(|| absolute_dir.clone());
    if let Some(relative) = relative_root(
        &canonical_dir,
        &root.canonical().unwrap_or_else(|_| root.clone()),
    ) {
        on_disk.root = relative.clone();
        manifest.root_written = Some(relative);
    }
    if kind == Kind::CAbi {
        return bridge_c(&manifest, &on_disk, &crate_dir, &js_only).map(|mut outcome| {
            outcome.notes.extend(gaps.notes(lang));
            with_parse_warning(outcome, unit.parse_errors)
        });
    }
    if kind == Kind::Ffi {
        let mut outcome = bridge_ffi(&manifest, &on_disk, &crate_dir, &js_only)?;
        outcome.notes.extend(gaps.notes(lang));
        outcome.notes.extend(skipped_go);
        return Ok(with_parse_warning(outcome, unit.parse_errors));
    }
    let port = codegen::port_rs(&manifest);
    let fns = codegen::parse_port(&port);
    let modules = codegen::Modules {
        utf16,
        js: needs_js(&fns),
    };
    let mut files: Vec<(String, String)> = vec![
        (
            "Cargo.toml".into(),
            with_rayon(&manifest, codegen::cargo_toml(&manifest, &fns))?,
        ),
        ("src/lib.rs".into(), js_lib_rs(&manifest, &fns, &modules)?),
        ("src/port.rs".into(), port),
        loader_file(&manifest, &fns),
        (
            ".gitignore".into(),
            "target/\n*.node\npkg/\n.rust-anything/\n*.so\n*.pyd\n__pycache__/\n".into(),
        ),
        ("README.md".into(), readme(&manifest)),
        (
            MANIFEST.into(),
            serde_json::to_string_pretty(&on_disk)? + "\n",
        ),
    ];
    match kind {
        Kind::Napi => files.push((
            "build.rs".into(),
            "fn main() {\n    napi_build::setup();\n}\n".into(),
        )),
        Kind::Pyo3 => files.push(("build.rs".into(), DYNAMIC_LOOKUP_BUILD_RS.into())),
        _ => {}
    }
    if utf16 {
        files.push(("src/utf16.rs".into(), UTF16_RS.into()));
    }
    if modules.js {
        files.push(("src/js.rs".into(), codegen::JS_RS.into()));
    }
    if crate::codegen_tswire::uses_wire(&manifest, &codegen::without_compile_once(&manifest, &fns))
    {
        files.push(("src/wire.rs".into(), crate::wire::wire_rs(true)));
    }
    if manifest.kind == Kind::Pyo3 && fns.needs_json() {
        files.push(("src/pyconv.rs".into(), crate::codegen_py::PYCONV_RS.into()));
        files.push(("src/pynum.rs".into(), crate::codegen_py::PYNUM_RS.into()));
    }
    write_files(&crate_dir, &files)?;

    format_rust(&crate_dir);
    let mut notes = vec![format!(
        "Port each function in src/port.rs, then: rust-anything record {0} && rust-anything build {0} && rust-anything diff {0}",
        crate::app::cli_path(&crate_dir)
    )];
    if unit.parse_errors > 0 {
        notes.push(parse_warning(unit.parse_errors));
    }
    if utf16 {
        notes.push("The unit works with string offsets: src/utf16.rs has UTF-16 helpers that match JS indexing. A substring that can cut a surrogate pair goes back to JS as a `serde_json::Value` built by `js::utf16_string(utf16::slice_units(..))`, not a `String` (run `refresh` after changing the signature).".into());
    }
    for j in &js_only {
        // The shadow forwards a default only when one source file has it.
        let tail = if j.reason == MULTI_DEFAULT_REASON {
            "The shadow module cannot forward it: keep default imports on the original files, or bridge each file on its own (`rust-anything bridge <root> <file>`)."
        } else {
            "The shadow module re-exports the original."
        };
        notes.push(format!(
            "`{}` stays in {}: {}. {tail}",
            j.name,
            lang.name(),
            j.reason
        ));
    }
    notes.extend(gaps.notes(lang));
    for f in &exports {
        notes.extend(
            f.warnings
                .iter()
                .map(|w| crate::analyze::port_warning(&f.name, w)),
        );
    }
    if lang == crate::lang::Lang::Ts {
        notes.extend(kind_advice(kind, unit.bridge, &crate_name));
        notes.extend(regexp_costs(&root, &exports));
    }
    if let Some(guard) = adapter_guard(&manifest) {
        notes.push(format!(
            "{guard} runs in JS before each call reaches Rust (index.cjs calls its function of the \
             same name), so the port need not repeat its checks or their messages"
        ));
    }
    if lang == crate::lang::Lang::Ts && exports.iter().any(codegen::is_async) {
        notes.push(
            "Async TS functions are `async fn` in the port; the bindings return promises.".into(),
        );
    }
    Ok(Outcome {
        crate_dir,
        kind,
        language: lang,
        files: files.into_iter().map(|(p, _)| p).collect(),
        exports: exports
            .iter()
            .map(|f| f.name.clone())
            .chain(classes.iter().map(|c| format!("class {}", c.name)))
            .collect(),
        kept: js_only,
        left_out: gaps.left_out,
        notes,
    })
}

fn write_files(crate_dir: &Path, files: &[(String, String)]) -> Result<()> {
    for (path, text) in files {
        let target = crate_dir.join(path);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("creating {}", parent.display()))?;
        }
        let text = if path == "Cargo.toml" {
            own_workspace(crate_dir, text)
        } else if path.ends_with(".rs") {
            target
                .parent()
                .and_then(|dir| rustfmt_text(dir, text))
                .unwrap_or_else(|| text.clone())
        } else {
            text.clone()
        };
        write_if_changed(&target, &text)
            .with_context(|| format!("writing {}", target.display()))?;
    }
    Ok(())
}

fn rustfmt_text(dir: &Path, text: &str) -> Option<String> {
    use std::io::Write;
    let mut child = std::process::Command::new("rustfmt")
        .args(["--edition", "2024", "--emit", "stdout"])
        .current_dir(dir)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .ok()?;
    let written = child
        .stdin
        .take()
        .is_some_and(|mut stdin| stdin.write_all(text.as_bytes()).is_ok());
    let out = child.wait_with_output().ok()?;
    if !written || !out.status.success() {
        return None;
    }
    String::from_utf8(out.stdout).ok()
}

pub(crate) fn write_if_changed(path: &Path, text: &str) -> std::io::Result<()> {
    if std::fs::read(path).is_ok_and(|on_disk| on_disk == text.as_bytes()) {
        return Ok(());
    }
    write_atomic(path, text)
}

/// A generated crate's `Cargo.toml` with an empty `[workspace]` table, so the crate is a
/// workspace of its own: cargo refuses to build a package that sits under another workspace (the
/// repository's own `Cargo.toml` with `[workspace]`) without being one of its members. Left as it
/// is when it has a `[workspace]` table already, or when the workspace above lists or globs it as
/// a member.
pub(crate) fn own_workspace(crate_dir: &Path, cargo: &str) -> String {
    let has_table = crate::lang::without_bom(cargo)
        .parse::<toml_edit::DocumentMut>()
        .map_or(true, |doc| doc.contains_key("workspace"));
    if has_table || member_of_workspace(crate_dir) {
        return cargo.to_string();
    }
    format!("{}\n\n[workspace]\n", cargo.trim_end())
}

/// Whether the nearest `Cargo.toml` with a `[workspace]` table above `crate_dir` lists it in
/// `members` (a path or a glob such as `rust/*`) and not in `exclude`.
fn member_of_workspace(crate_dir: &Path) -> bool {
    let dir = std::path::absolute(crate_dir).unwrap_or_else(|_| crate_dir.to_path_buf());
    for above in dir.ancestors().skip(1) {
        let Ok(text) = std::fs::read_to_string(above.join("Cargo.toml")) else {
            continue;
        };
        let Ok(doc) = crate::lang::without_bom(&text).parse::<toml_edit::DocumentMut>() else {
            continue;
        };
        let Some(workspace) = doc.get("workspace").and_then(|w| w.as_table_like()) else {
            continue;
        };
        let Ok(relative) = dir.strip_prefix(above) else {
            return false;
        };
        return workspace_membership(workspace, relative) == WorkspaceMembership::Listed;
    }
    false
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum WorkspaceMembership {
    Listed,
    Excluded,
    Unlisted,
}

/// Reuse the bridge's member glob matching when inspecting Cargo inputs.
/// A literal member prefix overrides exclusions. Descendants still need a
/// matching member entry to be listed, or a dependency to join implicitly.
pub(crate) fn workspace_membership(
    workspace: &dyn toml_edit::TableLike,
    relative: &Path,
) -> WorkspaceMembership {
    let relative: Vec<String> = relative
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    let listed = |key: &str| {
        workspace
            .get(key)
            .and_then(|v| v.as_array())
            .into_iter()
            .flat_map(|a| a.iter())
            .filter_map(|v| v.as_str())
    };
    fn parts(s: &str) -> Vec<&str> {
        s.split(['/', '\\'])
            .filter(|p| !p.is_empty() && *p != ".")
            .collect()
    }
    let is_prefix = |entry: &str| {
        let prefix = parts(entry);
        prefix.len() <= relative.len() && relative[..prefix.len()] == prefix
    };
    if listed("exclude").any(is_prefix) && !listed("members").any(is_prefix) {
        return WorkspaceMembership::Excluded;
    }
    if listed("members").any(|m| path_glob(&parts(m), &relative)) {
        return WorkspaceMembership::Listed;
    }
    WorkspaceMembership::Unlisted
}

/// A workspace member pattern against a path, folder by folder: `*` and `?` within a name, `**`
/// for any number of folders.
fn path_glob(pattern: &[&str], path: &[String]) -> bool {
    match pattern.split_first() {
        None => path.is_empty(),
        Some((&"**", rest)) => (0..=path.len()).any(|skip| path_glob(rest, &path[skip..])),
        Some((first, rest)) => path.split_first().is_some_and(|(name, tail)| {
            name_glob(first.as_bytes(), name.as_bytes()) && path_glob(rest, tail)
        }),
    }
}

fn name_glob(pattern: &[u8], name: &[u8]) -> bool {
    match pattern.split_first() {
        None => name.is_empty(),
        Some((b'*', rest)) => (0..=name.len()).any(|skip| name_glob(rest, &name[skip..])),
        Some((b'?', rest)) => !name.is_empty() && name_glob(rest, &name[1..]),
        Some((c, rest)) => name.first() == Some(c) && name_glob(rest, &name[1..]),
    }
}

/// Writes `text` to `path` through a temporary file and a rename, so a reader (cargo, the shared
/// build cache) never sees a half-written file.
fn write_atomic(path: &Path, text: &str) -> std::io::Result<()> {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let seq = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".rust-anything.{}.{seq}.tmp", std::process::id()));
    let tmp = path.with_file_name(name);
    std::fs::write(&tmp, text)
        .and_then(|()| std::fs::rename(&tmp, path))
        .inspect_err(|_| {
            let _ = std::fs::remove_file(&tmp);
        })
}

/// The generated C-side files: the `extern "C"` layer and its header. C signatures are fixed
/// by the original, so they come from the manifest, not from `port.rs`.
fn c_bindings(m: &Manifest, port: &str) -> Vec<(String, String)> {
    vec![
        ("src/lib.rs".into(), crate::codegen_c::lib_rs(m, port)),
        (
            format!("include/{}.h", m.lib_name()),
            crate::codegen_c::header(m),
        ),
    ]
}

/// The generated layers of a JSON-dispatcher crate: `lib.rs` and the language-side wrapper.
fn ffi_bindings(m: &Manifest, api: &codegen::PortApi) -> Result<Vec<(String, String)>> {
    let mut files = if m.language == crate::lang::Lang::Ruby {
        vec![
            (
                "src/lib.rs".to_string(),
                with_allocator(
                    m,
                    crate::codegen_ruby::lib_rs(m, api).map_err(anyhow::Error::msg)?,
                ),
            ),
            (
                "src/rbconv.rs".to_string(),
                crate::codegen_ruby::RBCONV_RS.to_string(),
            ),
            ("build.rs".to_string(), DYNAMIC_LOOKUP_BUILD_RS.to_string()),
        ]
    } else {
        let mut lib = crate::codegen_ffi::lib_rs(m, api);
        if matches!(
            m.language,
            crate::lang::Lang::Java | crate::lang::Lang::Kotlin
        ) {
            lib.push_str(&crate::codegen_java::typed_rs(m, api));
        }
        if m.language == crate::lang::Lang::Go {
            lib.push_str(&crate::codegen_go::typed_rs(m, api));
            lib.push_str(&crate::codegen_go::wire_rs(m, api));
            lib.push_str(&crate::codegen_batch_native::go_rs(m, api).map_err(anyhow::Error::msg)?);
        }
        if matches!(
            m.language,
            crate::lang::Lang::Java | crate::lang::Lang::Kotlin
        ) {
            lib.push_str(&crate::codegen_java::wire_rs(m, api));
            lib.push_str(
                &crate::codegen_batch_native::java_rs(m, api).map_err(anyhow::Error::msg)?,
            );
        }
        if matches!(
            m.language,
            crate::lang::Lang::Go | crate::lang::Lang::Java | crate::lang::Lang::Kotlin
        ) {
            lib = lib.replacen("pub mod port;", "pub mod port;\npub mod wire;", 1);
        }
        let mut files = vec![("src/lib.rs".to_string(), with_allocator(m, lib))];
        if matches!(
            m.language,
            crate::lang::Lang::Go | crate::lang::Lang::Java | crate::lang::Lang::Kotlin
        ) {
            files.push(("src/wire.rs".to_string(), crate::wire::wire_rs(false)));
        }
        files
    };
    match m.language {
        crate::lang::Lang::Go => {
            // The wrapper package takes its name and types from the original sources: without
            // them it would be written under a wrong name beside the old one.
            if crate::codegen_go::unit_sources(m).is_empty() {
                bail!(
                    "cannot read the Go sources of `{}` under {}: is `root` in {MANIFEST} right?",
                    m.unit,
                    m.root.display()
                );
            }
            files.push(("go/go.mod".into(), crate::harness_go::wrapper_go_mod(m)));
            files.push((
                format!("go/{}.go", crate::codegen_go::package_name(m)),
                crate::codegen_go::wrapper(m, api),
            ));
        }
        crate::lang::Lang::Ruby => {
            files.push((
                crate::harness_ruby::wrapper_path(m),
                crate::codegen_ruby::wrapper(m, api).map_err(anyhow::Error::msg)?,
            ));
        }
        crate::lang::Lang::Php => {
            files.push((
                crate::codegen_php::wrapper_path(m),
                crate::codegen_php::wrapper(m, api),
            ));
        }
        crate::lang::Lang::Csharp => {
            files.push((
                crate::codegen_csharp::wrapper_path(m),
                crate::codegen_csharp::wrapper(m, api),
            ));
        }
        crate::lang::Lang::Powershell => {
            files.push((
                crate::codegen_powershell::wrapper_path(m),
                crate::codegen_powershell::wrapper(m),
            ));
        }
        crate::lang::Lang::Swift => {
            files.push((
                crate::codegen_swift::wrapper_path(m),
                crate::codegen_swift::wrapper(m).map_err(anyhow::Error::msg)?,
            ));
            files.extend(crate::codegen_swift::module_files(m));
        }
        crate::lang::Lang::Java | crate::lang::Lang::Kotlin => {
            files.extend(crate::codegen_java::wrappers(m, api));
            files.extend(
                crate::codegen_batch_native::java_files(m, api).map_err(anyhow::Error::msg)?,
            );
            files.push((
                format!(
                    "java/rustanything/{}.java",
                    crate::codegen_ffi::java_native_class(m)
                ),
                crate::codegen_java::native_class(m, api),
            ));
            files.push((
                "java/rustanything/RustAnythingJson.java".into(),
                crate::codegen_java::JSON_JAVA.into(),
            ));
            files.push((
                "java/rustanything/RustAnythingWire.java".into(),
                crate::codegen_java::WIRE_JAVA.into(),
            ));
            files.push((
                "java/rustanything/RustAnythingError.java".into(),
                crate::codegen_java::ERROR_JAVA.into(),
            ));
        }
        other => bail!("no wrapper generator for {}", other.name()),
    }
    Ok(files)
}

fn ffi_refresh_files_manifest_first(
    mut bindings: Vec<(String, String)>,
    cargo: String,
) -> Vec<(String, String)> {
    bindings.insert(0, ("Cargo.toml".into(), cargo));
    bindings
}

fn bridge_ffi(
    manifest: &Manifest,
    on_disk: &Manifest,
    crate_dir: &Path,
    kept: &[JsOnly],
) -> Result<Outcome> {
    let port = codegen::port_rs(manifest);
    let api = codegen::parse_port(&port);
    let mut files = vec![
        (
            "Cargo.toml".to_string(),
            with_rayon(
                manifest,
                if manifest.language == crate::lang::Lang::Ruby {
                    crate::codegen_ruby::cargo_toml(manifest)
                } else {
                    crate::codegen_ffi::cargo_toml(manifest)
                },
            )?,
        ),
        ("src/port.rs".into(), port),
        (
            ".gitignore".into(),
            "target/\n.rust-anything/\nruby/*.so\nruby/*.bundle\nphp/*.so\nphp/*.dylib\nphp/*.dll\ncs/*.so\ncs/*.dylib\ncs/*.dll\nps/*.so\nps/*.dylib\nps/*.dll\nswift/*.so\nswift/*.dylib\nswift/*.dll\n".into(),
        ),
        ("README.md".into(), readme(manifest)),
        (
            MANIFEST.into(),
            serde_json::to_string_pretty(on_disk)? + "\n",
        ),
    ];
    files.extend(ffi_bindings(manifest, &api)?);
    write_files(crate_dir, &files)?;
    format_rust(crate_dir);
    format_wrapper(crate_dir);
    let mut notes = vec![format!(
        "Port each function in src/port.rs, then: rust-anything record {0} && rust-anything build {0} && rust-anything diff {0}",
        crate::app::cli_path(crate_dir)
    )];
    for j in kept {
        notes.push(format!(
            "`{}` stays in {}: {}.",
            j.name,
            manifest.language.name(),
            j.reason
        ));
    }
    Ok(Outcome {
        crate_dir: crate_dir.to_path_buf(),
        kind: Kind::Ffi,
        language: manifest.language,
        files: files.into_iter().map(|(p, _)| p).collect(),
        exports: manifest.exports.iter().map(|f| f.name.clone()).collect(),
        kept: kept.to_vec(),
        left_out: Vec::new(),
        notes,
    })
}

/// What a forced bridge of a unit with parse errors says: the export list may be short.
fn parse_warning(parse_errors: usize) -> String {
    format!(
        "Warning: this unit has {}, so the exports above are only the ones that were read: \
         functions after the error may be missing.",
        crate::report::count(parse_errors, "parse error")
    )
}

/// `outcome` with the warning about a unit's parse errors, when it has any.
fn with_parse_warning(mut outcome: Outcome, parse_errors: usize) -> Outcome {
    if parse_errors > 0 {
        outcome.notes.push(parse_warning(parse_errors));
    }
    outcome
}

/// Where a C crate's library and header are, under the crate folder (#1586). The file names are
/// the ones `build` publishes on this platform (see `cache::publish`). Paths go on from the crate
/// folder as it was given, with the separator it uses: `rust/add/target/...` after `rust/add`,
/// and on Windows backslashes after `rust\add` or a `\\?\` path, which Windows does not read `/`
/// in. Elsewhere a backslash is part of a folder name, so the paths go on with `/`.
fn c_link_note(crate_dir: &Path, lib: &str) -> String {
    let c = crate_dir.display().to_string();
    let sep = if cfg!(windows) && c.contains('\\') && !c.contains('/') {
        '\\'
    } else {
        '/'
    };
    let under = |rest: &str| {
        crate::app::cli_path(format!("{c}{sep}{}", rest.replace('/', &sep.to_string())))
    };
    let file = |name: String| under(&format!("target/release/{name}"));
    let (static_lib, shared) = if cfg!(windows) {
        (
            file(format!("{lib}.lib")),
            format!(
                "{} with {}",
                file(format!("{lib}.dll")),
                file(format!("{lib}.dll.lib"))
            ),
        )
    } else if cfg!(target_os = "macos") {
        (file(format!("lib{lib}.a")), file(format!("lib{lib}.dylib")))
    } else {
        (file(format!("lib{lib}.a")), file(format!("lib{lib}.so")))
    };
    let header = under(&format!("include/{lib}.h"));
    format!(
        "Link {static_lib} (or {shared}) instead of the C objects; {header} has the prototypes."
    )
}

fn bridge_c(
    manifest: &Manifest,
    on_disk: &Manifest,
    crate_dir: &Path,
    kept: &[JsOnly],
) -> Result<Outcome> {
    let mut files = vec![
        (
            "Cargo.toml".to_string(),
            crate::codegen_c::cargo_toml(manifest),
        ),
        ("src/port.rs".into(), crate::codegen_c::port_rs(manifest)),
        (
            ".gitignore".into(),
            "target/\n.rust-anything/\nruby/*.so\nruby/*.bundle\nphp/*.so\nphp/*.dylib\nphp/*.dll\n".into(),
        ),
        ("README.md".into(), readme(manifest)),
        (
            MANIFEST.into(),
            serde_json::to_string_pretty(on_disk)? + "\n",
        ),
    ];
    let port = crate::codegen_c::port_rs(manifest);
    files.extend(c_bindings(manifest, &port));
    write_files(crate_dir, &files)?;
    format_rust(crate_dir);
    let mut notes = vec![
        format!(
            "Port each function in src/port.rs, then: rust-anything record {0} && rust-anything build {0} && rust-anything diff {0}",
            crate::app::cli_path(crate_dir)
        ),
        c_link_note(crate_dir, &manifest.lib_name()),
    ];
    for j in kept {
        notes.push(format!("`{}` stays in C: {}.", j.name, j.reason));
    }
    // Issue #1198: the library has the bridged functions only, and the C objects it replaces
    // also hold what stays.
    if let Some(note) = kept_cut_over(kept, "C", Some("link the Rust library")) {
        notes.push(format!("{note}."));
    }
    Ok(Outcome {
        crate_dir: crate_dir.to_path_buf(),
        kind: Kind::CAbi,
        language: manifest.language,
        files: files.into_iter().map(|(p, _)| p).collect(),
        exports: manifest.exports.iter().map(|f| f.name.clone()).collect(),
        kept: kept.to_vec(),
        left_out: Vec::new(),
        notes,
    })
}

/// `a`, `b` and `c`: each item once, in backticks, in the order given.
fn backticked(items: impl Iterator<Item = impl AsRef<str>>) -> (String, usize) {
    let mut seen: Vec<String> = Vec::new();
    for item in items {
        let item = format!("`{}`", item.as_ref());
        if !seen.contains(&item) {
            seen.push(item);
        }
    }
    let text = match seen.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => seen.concat(),
    };
    (text, seen.len())
}

/// What to do about the functions that stay in the original language where the generated wrapper
/// (PHP, Swift) or library (C) takes the place of the original file: it defines the bridged
/// functions only, so what stays has to move out of that file first, or it is gone from the app
/// (issue #1198). `step` is what the user does next ("require `php/x.php`"); without one the
/// sentence ends in "first". Nothing kept gives `None`.
pub fn kept_cut_over(kept: &[JsOnly], original: &str, step: Option<&str>) -> Option<String> {
    if kept.is_empty() {
        return None;
    }
    let (names, count) = backticked(kept.iter().map(|j| &j.name));
    let (files, file_count) = backticked(kept.iter().map(|j| &j.file));
    let (stays, it) = if count == 1 {
        ("stays", "it")
    } else {
        ("stay", "them")
    };
    let (a_file, place) = if file_count == 1 {
        ("a file", "its place")
    } else {
        ("files", "their place")
    };
    let end = match step {
        Some(step) => format!("before you {step} in {place}"),
        None => "first".into(),
    };
    Some(format!(
        "{names} {stays} in {original}: move {it} out of {files} into {a_file} you keep {end}"
    ))
}

/// The line a PHP or Swift wrapper's header gets for [`kept_cut_over`]: the names that stay in
/// the original, so it is visible in the file that replaces it. Empty when nothing stays.
pub fn kept_header(kept: &[JsOnly], original: &str) -> String {
    if kept.is_empty() {
        return String::new();
    }
    let (names, _) = backticked(kept.iter().map(|j| &j.name));
    format!(
        "// Kept in {original} and not defined here: {names}. Move what is kept out of the original \
         before this file replaces it.\n"
    )
}

fn readme(m: &Manifest) -> String {
    use crate::lang::Lang;
    let section = |heading: &str, items: Vec<(&str, &str, u32)>| -> String {
        if items.is_empty() {
            return String::new();
        }
        let list: String = items
            .iter()
            .map(|(name, file, line)| format!("- `{name}` (`{file}:{line}`)\n"))
            .collect();
        format!("## {heading}\n\n{list}\n")
    };
    let listing = section(
        "Functions",
        m.exports
            .iter()
            .map(|f| (f.name.as_str(), f.file.as_str(), f.line))
            .collect(),
    ) + &section(
        "Classes",
        m.classes
            .iter()
            .map(|c| (c.name.as_str(), c.file.as_str(), c.line))
            .collect(),
    );
    let original = match m.language {
        Lang::Ts => "TS",
        other => other.name(),
    };
    let kept: String = m
        .js_only
        .iter()
        .map(|j| format!("- `{}` (`{}:{}`): {}\n", j.name, j.file, j.line, j.reason))
        .collect();
    let listing = if kept.is_empty() {
        listing
    } else {
        format!("{listing}## Kept in {original}\n\n{kept}\n")
    };
    let module = match m.kind {
        Kind::Napi => "napi-rs module",
        Kind::Wasm => "wasm-bindgen module",
        Kind::Pyo3 => "PyO3 module",
        Kind::CAbi => "C library",
        Kind::Ffi => "shared library",
    };
    let shadow = match m.language {
        Lang::Php | Lang::Csharp | Lang::Powershell | Lang::Swift => String::new(),
        _ => "rust-anything shadow .   # run both in the app, log mismatches\n".into(),
    };
    // Issue #1198: the wrapper replaces the original file, so what stays there has to move first.
    let kept_step = |step: &str| -> String {
        kept_cut_over(&m.js_only, original, Some(step))
            .map(|note| format!("{note}.\n"))
            .unwrap_or_default()
    };
    let switch = match m.language {
        Lang::Php => format!(
            "\nPHP has no shadow module: once `diff` passes, require `{}` in place of the original files.\n{}",
            crate::codegen_php::wrapper_path(m),
            kept_step(&format!(
                "require `{}`",
                crate::codegen_php::wrapper_path(m)
            ))
        ),
        Lang::Powershell => format!(
            "\nPowerShell has no shadow module: once `diff` passes, `rust-anything enable .` \
             dot-sources `{}` at the end of the original file, so every caller (the module's own \
             functions too) gets Rust. Most slow PowerShell is the start-up of a new `pwsh` per \
             command, which no port fixes: keep one shell open and call into it.\n",
            crate::codegen_powershell::wrapper_path(m)
        ),
        Lang::Csharp => format!(
            "\nC# has no shadow module: once `diff` passes, compile `{}` into the project and call \
             the {} classes, with the built library next to the app.\n",
            crate::codegen_csharp::wrapper_path(m),
            crate::codegen_csharp::rust_namespaces_text(m)
        ),
        Lang::Swift => format!(
            "\nSwift has no shadow module: once `diff` passes, compile `{}` into the target in place \
             of the original file, with `swift/` on the import path (`-I swift`) and the built \
             library on the link path (`-L swift`). A Rust panic stops the program, as a Swift \
             trap does.\n{}",
            crate::codegen_swift::wrapper_path(m),
            kept_step(&format!(
                "compile `{}`",
                crate::codegen_swift::wrapper_path(m)
            ))
        ),
        _ => String::new(),
    };
    format!(
        "# {name}\n\nRust port of `{unit}`, bridged with {kind}. Generated by rust-anything.\n\n{listing}\
         ## Loop\n\n```sh\nrust-anything record .   # record what the {original} code does\nrust-anything build .    # build the {module}\n\
         rust-anything diff .     # run the recorded cases against Rust\n{shadow}\
         rust-anything gate .     # fmt, clippy, tests, unsafe, API, diff\n```\n{switch}",
        name = m.crate_name,
        unit = m.unit,
        kind = m.kind.label_for(m.language),
    )
}

const UTF16_RS: &str = r#"//! JS string indexing in Rust.
//!
//! JS strings are indexed in UTF-16 code units; Rust `str` in UTF-8 bytes. A port that returns
//! or consumes offsets must use these helpers, or non-ASCII text gets wrong results silently.

#![forbid(unsafe_code)]

/// The UTF-16 code units of `s`, as JS sees the string.
pub fn units(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

/// The string `units[start..end]` decodes to. Unlike JS `slice`, a cut surrogate pair becomes
/// U+FFFD: to hand a substring back to JS exactly, keep `slice_units` and return it through
/// `js::utf16_string` (a `serde_json::Value`), which carries a lone surrogate as JS has it.
pub fn slice(units: &[u16], start: usize, end: usize) -> String {
    String::from_utf16_lossy(slice_units(units, start, end))
}

/// JS `slice` on code units, exactly: `units[start..end]`, clamped to the string, a lone
/// surrogate kept.
pub fn slice_units(units: &[u16], start: usize, end: usize) -> &[u16] {
    let end = end.min(units.len());
    let start = start.min(end);
    &units[start..end]
}

/// JS `haystack.indexOf(needle, from)`, in UTF-16 code units.
pub fn index_of(haystack: &[u16], needle: &[u16], from: usize) -> Option<usize> {
    let from = from.min(haystack.len());
    if needle.is_empty() {
        return Some(from);
    }
    haystack[from..]
        .windows(needle.len())
        .position(|w| w == needle)
        .map(|i| i + from)
}

/// JS `haystack.lastIndexOf(needle)`, in UTF-16 code units.
pub fn last_index_of(haystack: &[u16], needle: &[u16]) -> Option<usize> {
    if needle.is_empty() {
        return Some(haystack.len());
    }
    haystack.windows(needle.len()).rposition(|w| w == needle)
}

/// UTF-8 byte offset of a UTF-16 offset in `s`, for slicing a Rust `str`.
pub fn byte_offset(s: &str, utf16_offset: usize) -> usize {
    let mut seen = 0;
    for (byte, c) in s.char_indices() {
        if seen >= utf16_offset {
            return byte;
        }
        seen += c.len_utf16();
    }
    s.len()
}

/// UTF-16 offset of a UTF-8 byte offset in `s`, for returning ranges to JS.
pub fn utf16_offset(s: &str, byte_offset: usize) -> usize {
    s[..byte_offset.min(s.len())].encode_utf16().count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_js_indexing() {
        let s = units("a👍b");
        assert_eq!(s.len(), 4);
        assert_eq!(index_of(&s, &units("b"), 0), Some(3));
        assert_eq!(last_index_of(&s, &units("a")), Some(0));
        assert_eq!(slice(&s, 3, 4), "b");
        // A cut surrogate pair: JS keeps the half, `slice_units` too, `slice` cannot.
        assert_eq!(slice_units(&units("😀"), 0, 1), &[0xD83D]);
        assert_eq!(slice(&units("😀"), 0, 1), "\u{FFFD}");
        assert_eq!(byte_offset("a👍b", 3), 5);
        assert_eq!(utf16_offset("a👍b", 5), 3);
    }
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_python_unit_uses_its_allocator_only_for_its_own_extension() {
        let manifest: Manifest = serde_json::from_str(
            r#"{"schema":"rust-anything/bridge@1","root":".","unit":"f.py","language":"python","kind":"pyo3","crate_name":"f-rs","exports":[]}"#,
        )
        .unwrap();
        let cargo = "[dependencies]\n[features]\ndefault = [\"fast\", \"global-allocator\"]\npython-module = [\"other\"]\nfast = []\nother = []\n";
        let out = with_rayon(&manifest, cargo.to_string()).unwrap();
        assert!(out.contains("default = [\"fast\"]"), "{out}");
        assert!(
            out.contains("python-module = [\"other\", \"global-allocator\"]"),
            "{out}"
        );
        assert_eq!(with_rayon(&manifest, out.clone()).unwrap(), out);
    }

    #[test]
    fn refresh_keeps_new_default_features_enabled_in_an_older_manifest() {
        let manifest: Manifest = serde_json::from_str(
            r#"{"schema":"rust-anything/bridge@1","root":".","unit":"f.go","language":"go","kind":"ffi","crate_name":"f-rs","exports":[]}"#,
        )
        .unwrap();
        let older = "[package]\nname = \"f-rs\"\n\n[features]\ndefault = [\"global-allocator\"]\nglobal-allocator = []\n\n[dependencies]\n";
        let template = crate::codegen_ffi::cargo_toml(&manifest);
        let older_doc = older.parse::<toml_edit::DocumentMut>().unwrap();
        assert!(
            older_doc["features"]
                .get(crate::codegen_ffi::BRIDGE_EXPORTS)
                .is_none()
        );
        let out = with_template_deps(older, &template).unwrap();
        let doc = out.parse::<toml_edit::DocumentMut>().unwrap();
        let defaults: Vec<_> = doc["features"]["default"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(toml_edit::Value::as_str)
            .collect();
        assert_eq!(
            defaults,
            ["global-allocator", crate::codegen_ffi::BRIDGE_EXPORTS]
        );
        assert_eq!(with_template_deps(&out, &template).unwrap(), out);
    }

    #[test]
    fn refresh_preserves_an_explicit_default_feature_opt_out() {
        let manifest: Manifest = serde_json::from_str(
            r#"{"schema":"rust-anything/bridge@1","root":".","unit":"f.go","language":"go","kind":"ffi","crate_name":"f-rs","exports":[]}"#,
        )
        .unwrap();
        let opted_out = "[package]\nname = \"f-rs\"\n\n[features]\ndefault = [\"global-allocator\"]\nglobal-allocator = []\nbridge-exports = []\n\n[dependencies]\n";
        let template = crate::codegen_ffi::cargo_toml(&manifest);
        let out = with_template_deps(opted_out, &template).unwrap();
        let doc = out.parse::<toml_edit::DocumentMut>().unwrap();
        let defaults: Vec<_> = doc["features"]["default"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(toml_edit::Value::as_str)
            .collect();
        assert_eq!(defaults, ["global-allocator"]);
        assert_eq!(with_template_deps(&out, &template).unwrap(), out);
    }

    #[test]
    fn refresh_preserves_a_missing_default_when_bridge_exports_already_exists() {
        let manifest: Manifest = serde_json::from_str(
            r#"{"schema":"rust-anything/bridge@1","root":".","unit":"f.go","language":"go","kind":"ffi","crate_name":"f-rs","exports":[]}"#,
        )
        .unwrap();
        let opted_out =
            "[package]\nname = \"f-rs\"\n\n[features]\nbridge-exports = []\n\n[dependencies]\n";
        let template = crate::codegen_ffi::cargo_toml(&manifest);
        let out = with_template_deps(opted_out, &template).unwrap();
        let doc = out.parse::<toml_edit::DocumentMut>().unwrap();
        assert!(doc["features"].get("default").is_none(), "{out}");
        assert!(
            doc["features"]
                .get(crate::codegen_ffi::BRIDGE_EXPORTS)
                .is_some(),
            "{out}"
        );
        assert_eq!(with_template_deps(&out, &template).unwrap(), out);
    }

    #[test]
    fn ffi_refresh_writes_the_manifest_before_gated_sources() {
        let files = ffi_refresh_files_manifest_first(
            vec![
                ("src/lib.rs".into(), "gated source".into()),
                ("ps/unit.ps1".into(), "wrapper".into()),
            ],
            "[features]\nbridge-exports = []\n".into(),
        );
        assert_eq!(files[0].0, "Cargo.toml");
        assert_eq!(files[1].0, "src/lib.rs");
    }

    #[test]
    fn a_literal_member_prefix_prevents_exclusion_without_listing_the_child() {
        use WorkspaceMembership::*;
        let doc = "[workspace]\nmembers = ['crates/parent']\n\
                   exclude = ['crates/parent/nested', 'crates/parent2/nested']"
            .parse::<toml_edit::DocumentMut>()
            .unwrap();
        let workspace = doc["workspace"].as_table_like().unwrap();
        let membership = |path: &str| workspace_membership(workspace, Path::new(path));
        assert!(membership("crates/parent") == Listed);
        assert!(membership("crates/parent/nested") == Unlisted);
        assert!(membership("crates/parent2/nested") == Excluded);
    }

    #[test]
    fn a_crate_is_its_own_workspace_unless_the_one_above_lists_it() {
        let path = |p: &str| p.split('/').map(str::to_string).collect::<Vec<_>>();
        assert!(path_glob(&["rust", "*"], &path("rust/slug-rs")));
        assert!(path_glob(&["rust", "slug-?s"], &path("rust/slug-rs")));
        assert!(path_glob(&["**", "*-rs"], &path("a/b/slug-rs")));
        assert!(!path_glob(&["rust", "*"], &path("rust/a/slug-rs")));
        assert!(!path_glob(&["crates", "*"], &path("rust/slug-rs")));

        let root =
            std::env::temp_dir().join(format!("rust-anything-own-ws-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let krate = root.join("rust/slug-rs");
        let cargo = "[package]\nname = \"slug-rs\"\n";
        let own = "[package]\nname = \"slug-rs\"\n\n[workspace]\n";
        assert_eq!(own_workspace(&krate, cargo), own, "no workspace above");
        for (workspace, member) in [
            ("[workspace]\nmembers = []\n", false),
            ("[workspace]\nmembers = [\"rust/*\"]\n", true),
            ("[workspace]\nmembers = [\"./rust/slug-rs/\"]\n", true),
            (
                "[workspace]\nmembers = [\"rust/*\"]\nexclude = [\"rust/slug-rs\"]\n",
                false,
            ),
            ("[package]\nname = \"app\"\n", false),
        ] {
            std::fs::write(root.join("Cargo.toml"), workspace).unwrap();
            let want = if member { cargo } else { own };
            assert_eq!(own_workspace(&krate, cargo), want, "{workspace}");
        }
        assert_eq!(
            own_workspace(&krate, own),
            own,
            "a table already there stays one"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_folder_with_a_crate_under_rust_names_it_instead_of_advising_bridge() {
        // Issue #1590: run in the repository root, the crate commands said "run `rust-anything
        // bridge` first" with the crate already under `rust/`.
        let root = std::env::temp_dir().join(format!("ra-crates-here-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("rust")).unwrap();
        let message = || format!("{:#}", Manifest::load(&root).unwrap_err());
        assert_eq!(
            message(),
            format!(
                "no {MANIFEST} in {} (run `rust-anything bridge` first)",
                root.display()
            ),
            "with no crate under rust/, the advice stays"
        );

        let add = |name: &str| {
            let dir = root.join("rust").join(name);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join(MANIFEST), "{}").unwrap();
            crate::app::cli_path(dir)
        };
        let tally = add("tally-rs");
        std::fs::create_dir_all(root.join("rust/app-without-manifest")).unwrap();
        assert_eq!(
            message(),
            format!(
                "no {MANIFEST} in {}; the crate here is {tally}: {PASS_THE_CRATE} `rust-anything gate {tally}`",
                root.display()
            )
        );

        let others: Vec<String> = ["a-rs", "b-rs", "c-rs", "d-rs"].map(add).into();
        let shown = format!("{}, {}, {}", others[0], others[1], others[2]);
        assert_eq!(
            message(),
            format!(
                "no {MANIFEST} in {}; the crates here are {shown} and 2 more: {PASS_THE_CRATE} `rust-anything gate {}`",
                root.display(),
                others[0]
            )
        );
        let _ = std::fs::remove_dir_all(&root);
    }
    fn manifest_json(extra: &str) -> String {
        format!(
            r#"{{"schema":"{SCHEMA}","root":".","unit":"u","kind":"napi","crate_name":"u-rs","exports":[]{extra}}}"#
        )
    }

    #[test]
    fn a_manifest_written_before_end_states_has_none() {
        let dir = std::env::temp_dir().join(format!("ra-end-none-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(MANIFEST), manifest_json("")).unwrap();
        let m = Manifest::load(&dir).unwrap();
        assert_eq!(m.end_state, None);
        m.save(&dir).unwrap();
        let saved = std::fs::read_to_string(dir.join(MANIFEST)).unwrap();
        assert!(!saved.contains("end_state"), "{saved}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn set_end_state_keeps_the_rest_of_the_manifest() {
        let dir = std::env::temp_dir().join(format!("ra-end-set-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join(MANIFEST),
            manifest_json(r#","float_tolerance":0.001"#),
        )
        .unwrap();
        set_end_state(&dir, EndState::Scaffold).unwrap();
        let saved = std::fs::read_to_string(dir.join(MANIFEST)).unwrap();
        assert!(saved.contains(r#""end_state": "scaffold""#), "{saved}");
        assert!(saved.contains(r#""root": ".""#), "{saved}");
        let m = Manifest::load(&dir).unwrap();
        assert_eq!(m.end_state, Some(EndState::Scaffold));
        assert_eq!(m.float_tolerance, Some(0.001));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_manifest_whose_crate_name_leaves_the_folder_is_refused() {
        let dir = crate::app::temp_dir("bridge-manifest-name").unwrap();
        let write = |name: &str| {
            std::fs::write(
                dir.join(MANIFEST),
                format!(
                    r#"{{"schema":"{SCHEMA}","root":".","unit":"add.c","kind":"c-abi","crate_name":"{name}","exports":[]}}"#
                ),
            )
            .unwrap();
        };
        // `refresh` writes `include/<lib>.h` and `python/<lib>/__init__.py` from this name, so
        // `include/../../escaped.h` is a file three folders above the crate.
        write("../../escaped");
        let path = dir.join(MANIFEST);
        let err = format!("{:#}", Manifest::load(&dir).unwrap_err());
        assert!(
            err.starts_with(&format!(
                "parsing {}: invalid crate name `../../escaped`",
                path.display()
            )),
            "{err}"
        );
        // A name `bridge` writes for a C unit still loads, and its kind with it.
        write("add-rs");
        let m = Manifest::load(&dir).unwrap();
        assert_eq!((m.crate_name.as_str(), m.kind), ("add-rs", Kind::CAbi));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn kind_labels_match_documentation() {
        assert_eq!(Kind::Napi.label(), "napi-rs");
        assert_eq!(Kind::Wasm.label(), "wasm-bindgen");
        assert_eq!(Kind::Pyo3.label(), "PyO3");
        assert_eq!(Kind::CAbi.label(), "the C ABI");
        assert_eq!(Kind::Ffi.label(), "a JSON dispatcher");
    }

    #[test]
    fn bridge_labels_name_the_language_bridge() {
        use crate::lang::Lang;
        assert_eq!(Kind::Ffi.label_for(Lang::Ruby), "magnus, a JSON dispatcher");
        assert_eq!(Kind::Ffi.label_for(Lang::Go), "cgo, a JSON dispatcher");
        assert_eq!(Kind::Ffi.label_for(Lang::Kotlin), "JNI, a JSON dispatcher");
        assert_eq!(Kind::Ffi.label_for(Lang::Php), "a JSON dispatcher");
        for lang in [Lang::Ruby, Lang::Go, Lang::Java, Lang::Kotlin] {
            assert!(
                Kind::Ffi
                    .label_for(lang)
                    .contains(Bridge::for_lang(lang).label()),
                "{lang:?}: {}",
                Kind::Ffi.label_for(lang)
            );
        }
    }

    #[test]
    fn keep_entries_are_trimmed() {
        let keep = |k: &[&str]| k.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(
            keep_reason(&keep(&["add"]), "add").as_deref(),
            Some("kept on request")
        );
        assert_eq!(
            keep_reason(&keep(&[" add "]), "add").as_deref(),
            Some("kept on request")
        );
        assert_eq!(
            keep_reason(&keep(&[" add : slow in Rust "]), "add").as_deref(),
            Some("slow in Rust")
        );
        assert_eq!(
            keep_reason(&keep(&["add:"]), "add").as_deref(),
            Some("kept on request")
        );
        assert_eq!(keep_reason(&keep(&["add"]), "sub"), None);
    }

    #[test]
    fn unknown_keep_names_are_refused() {
        let keep = |k: &str| vec![k.to_string()];
        assert!(check_keep(&keep(" add : reason"), &["add", "Point"], "src/add.ts").is_ok());
        assert!(check_keep(&keep("Point"), &["add", "Point"], "src/add.ts").is_ok());
        let err = check_keep(&keep("nope"), &["sub", "add"], "src/add.ts")
            .unwrap_err()
            .to_string();
        assert_eq!(
            err,
            "--keep `nope` is not an export of `src/add.ts` (exports: add, sub)"
        );
    }

    #[test]
    fn bridge_refuses_unknown_keep_name() {
        let dir = crate::app::temp_dir("bridge-keep").unwrap();
        std::fs::write(
            dir.join("package.json"),
            r#"{"name":"demo","version":"1.0.0"}"#,
        )
        .unwrap();
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(
            dir.join("src/add.ts"),
            "export function add(a: number, b: number): number { return a + b; }\n",
        )
        .unwrap();
        let out = dir.join("rust/add-rs");
        let err = bridge(&Options {
            root: &dir,
            unit: "src/add.ts",
            kind: Some(Kind::Napi),
            out: Some(out.clone()),
            name: None,
            force: false,
            lang: None,
            keep: vec!["nope".into()],
            batch: vec![],
            allocator: Allocator::default(),
            as_json: vec![],
        })
        .unwrap_err();
        assert!(
            format!("{err:#}")
                .contains("--keep `nope` is not an export of `src/add.ts` (exports: add)"),
            "{err:#}"
        );
        assert!(!out.exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn python_bridge_publishes_the_alias_specific_refusal_reason() {
        let dir = crate::app::temp_dir("bridge-python-alias-reason").unwrap();
        std::fs::write(
            dir.join("app.py"),
            "from typing import Callable, TypeAlias\nCallback: TypeAlias = Callable[[int], int]\ndef run(callback: Callback) -> int: return callback(1)\n",
        )
        .unwrap();
        let err = bridge(&Options {
            root: &dir,
            unit: "app.py",
            kind: None,
            out: Some(dir.join("out")),
            name: Some("alias-reason-rs".into()),
            force: false,
            lang: None,
            keep: vec![],
            batch: vec![],
            allocator: Allocator::default(),
            as_json: vec![],
        })
        .unwrap_err();
        let message = format!("{err:#}");
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(message.contains("type alias `Callback`"), "{message}");
    }

    #[test]
    fn non_python_signatures_keep_function_reason_ahead_of_alias_blockers() {
        for file in ["app.go", "app.swift"] {
            let f = ExportedFn {
                file: file.into(),
                params: vec![Param {
                    ts_type: "(...args: unknown[]) => unknown".into(),
                    ..Default::default()
                }],
                blocker: Some("type alias `Callback` is unsupported".into()),
                ..Default::default()
            };
            assert_eq!(
                signature_reason(&f, &[]).as_deref(),
                Some("takes or returns a function"),
                "{file}"
            );
        }
    }

    #[test]
    fn writing_identical_bytes_leaves_the_file_and_its_mtime_alone() {
        let dir = crate::app::temp_dir("bridge-write-if-changed").unwrap();
        let path = dir.join("lib.rs");
        std::fs::write(&path, "pub fn f() {}\n").unwrap();
        let old = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000);
        let mtime = |p: &Path| std::fs::metadata(p).unwrap().modified().unwrap();
        std::fs::File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(old)
            .unwrap();
        write_if_changed(&path, "pub fn f() {}\n").unwrap();
        assert_eq!(mtime(&path), old);
        write_if_changed(&path, "pub fn g() {}\n").unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "pub fn g() {}\n");
        assert_ne!(mtime(&path), old);
        write_if_changed(&dir.join("new.rs"), "x").unwrap();
        assert_eq!(std::fs::read_to_string(dir.join("new.rs")).unwrap(), "x");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_extension_build_script_reruns_only_when_it_changes() {
        assert!(DYNAMIC_LOOKUP_BUILD_RS.contains("println!(\"cargo:rerun-if-changed=build.rs\");"));
        assert!(!OLD_DYNAMIC_LOOKUP_BUILD_RS.contains("rerun-if"));
        let dir = crate::app::temp_dir("bridge-python-build-script").unwrap();
        std::fs::write(
            dir.join("app.py"),
            "def double(n: int) -> int:\n    return n * 2\n",
        )
        .unwrap();
        let out = dir.join("out");
        bridge(&Options {
            root: &dir,
            unit: "app.py",
            kind: None,
            out: Some(out.clone()),
            name: Some("build-script-rs".into()),
            force: false,
            lang: None,
            keep: vec![],
            batch: vec![],
            allocator: Allocator::default(),
            as_json: vec![],
        })
        .unwrap();
        let build_rs = out.join("build.rs");
        let read = |p: &Path| std::fs::read_to_string(p).unwrap();
        assert_eq!(read(&build_rs), DYNAMIC_LOOKUP_BUILD_RS);
        std::fs::write(&build_rs, OLD_DYNAMIC_LOOKUP_BUILD_RS).unwrap();
        refresh(&out).unwrap();
        assert_eq!(read(&build_rs), DYNAMIC_LOOKUP_BUILD_RS);
        let old = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000);
        let mtime = |p: &Path| std::fs::metadata(p).unwrap().modified().unwrap();
        let generated = ["build.rs", "Cargo.toml", "src/lib.rs"].map(|f| out.join(f));
        for path in &generated {
            std::fs::File::options()
                .write(true)
                .open(path)
                .unwrap()
                .set_modified(old)
                .unwrap();
        }
        refresh(&out).unwrap();
        for path in &generated {
            assert_eq!(mtime(path), old, "{}", path.display());
        }
        std::fs::write(&build_rs, "fn main() {}\n").unwrap();
        refresh(&out).unwrap();
        assert_eq!(read(&build_rs), "fn main() {}\n");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn python_dataclass_callable_field_matches_inline_bridge_behavior() {
        let cases = [
            (
                "direct",
                "from dataclasses import dataclass\nfrom typing import Callable\n@dataclass\nclass Payload:\n    callback: Callable[[int], int]\ndef run(p: Payload) -> int: return p.callback(1)\n",
            ),
            (
                "alias",
                "from dataclasses import dataclass\nfrom typing import Callable, TypeAlias\nCallback: TypeAlias = Callable[[int], int]\n@dataclass\nclass Payload:\n    callback: Callback\ndef run(p: Payload) -> int: return p.callback(1)\n",
            ),
        ];
        for (name, source) in cases {
            let dir = crate::app::temp_dir(&format!("bridge-python-dataclass-{name}")).unwrap();
            std::fs::write(dir.join("app.py"), source).unwrap();
            let outcome = bridge(&Options {
                root: &dir,
                unit: "app.py",
                kind: None,
                out: Some(dir.join("out")),
                name: Some(format!("dataclass-{name}-rs")),
                force: false,
                lang: None,
                keep: vec![],
                batch: vec![],
                allocator: Allocator::default(),
                as_json: vec![],
            })
            .unwrap();
            assert_eq!(outcome.exports, ["run"], "{name}");
            assert_eq!(outcome.kept.len(), 1, "{name}: {:?}", outcome.kept);
            assert_eq!(outcome.kept[0].name, "Payload", "{name}");
            std::fs::remove_dir_all(&dir).unwrap();
        }
    }

    #[test]
    fn bridge_ports_a_file_whose_only_export_is_a_default_function() {
        let dir = crate::app::temp_dir("bridge-only-default").unwrap();
        std::fs::write(dir.join("package.json"), r#"{"name":"demo"}"#).unwrap();
        std::fs::create_dir(dir.join("src")).unwrap();
        std::fs::write(
            dir.join("src/add.ts"),
            "export default function (a: number, b: number): number { return a + b; }\n",
        )
        .unwrap();
        let out = dir.join("rust/add-rs");
        let outcome = bridge(&Options {
            root: &dir,
            unit: "src/add.ts",
            kind: Some(Kind::Napi),
            out: Some(out.clone()),
            name: None,
            force: false,
            lang: None,
            keep: vec![],
            batch: vec![],
            allocator: Allocator::default(),
            as_json: vec![],
        })
        .unwrap();
        assert_eq!(outcome.exports, vec!["default".to_string()]);
        let lib = std::fs::read_to_string(out.join("src/lib.rs")).unwrap();
        assert!(lib.contains("pub fn default"), "{lib}");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn bridge_reads_a_utf16_powershell_unit() {
        let dir = crate::app::temp_dir("bridge-utf16-powershell").unwrap();
        let source = "function Get-Double {\r\n    param([int]$n)\r\n    $n * 2 # café 🦀\r\n}";
        let mut bytes = vec![0xff, 0xfe];
        bytes.extend(source.encode_utf16().flat_map(u16::to_le_bytes));
        let path = dir.join("Tools.psm1");
        std::fs::write(&path, &bytes).unwrap();
        let out = dir.join("rust/tools");
        let outcome = bridge(&Options {
            root: &dir,
            unit: "Tools.psm1",
            kind: None,
            out: Some(out.clone()),
            name: Some("tools-rs".into()),
            force: false,
            lang: None,
            keep: vec![],
            batch: vec![],
            allocator: Allocator::default(),
            as_json: vec![],
        })
        .unwrap();
        assert_eq!(outcome.exports, ["Get-Double"]);
        let mut be = vec![0xfe, 0xff];
        be.extend(source.encode_utf16().flat_map(u16::to_be_bytes));
        let utf8_bom = format!("\u{feff}{source}").into_bytes();
        for original in [bytes, be, utf8_bom, source.as_bytes().to_vec()] {
            std::fs::write(&path, &original).unwrap();
            assert!(!crate::enable::is_enabled(&out).unwrap());
            assert_eq!(
                crate::enable::enable(&out).unwrap().functions,
                ["Get-Double"]
            );
            let switched = std::fs::read(&path).unwrap();
            assert!(switched.starts_with(&original));
            assert!(crate::enable::is_enabled(&out).unwrap());
            assert!(crate::enable::enable(&out).unwrap().files.is_empty());
            assert_eq!(
                crate::enable::disable(&out).unwrap().functions,
                ["Get-Double"]
            );
            assert_eq!(std::fs::read(&path).unwrap(), original);
            assert!(!crate::enable::is_enabled(&out).unwrap());
        }
        let malformed = [0xff, 0xfe, b'f'];
        std::fs::write(&path, malformed).unwrap();
        let err = crate::enable::enable(&out).unwrap_err();
        assert!(format!("{err:#}").contains("invalid UTF-16LE"), "{err:#}");
        assert_eq!(std::fs::read(&path).unwrap(), malformed);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn bridge_names_an_output_path_blocked_by_a_file() {
        let dir = crate::app::temp_dir("bridge-blocked-output").unwrap();
        std::fs::write(dir.join("package.json"), r#"{"name":"demo"}"#).unwrap();
        std::fs::create_dir(dir.join("src")).unwrap();
        std::fs::write(
            dir.join("src/add.ts"),
            "export function add(a: number, b: number): number { return a + b; }\n",
        )
        .unwrap();
        let file = dir.join("notes.txt");
        std::fs::write(&file, "notes\n").unwrap();
        let child = file.join("add-rs");
        let run = |out: &Path| {
            bridge(&Options {
                root: &dir,
                unit: "src/add.ts",
                kind: Some(Kind::Napi),
                out: Some(out.to_path_buf()),
                name: None,
                force: false,
                lang: None,
                keep: vec![],
                batch: vec![],
                allocator: Allocator::default(),
                as_json: vec![],
            })
            .unwrap_err()
        };
        let read = run(&file);
        let create = run(&child);
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(
            read.to_string()
                .contains(&format!("reading {}", file.display())),
            "{read:#}"
        );
        assert!(
            create
                .to_string()
                .contains(&format!("creating {}", child.display())),
            "{create:#}"
        );
    }

    #[test]
    fn bridge_refuses_as_json_for_python_units() {
        let dir = crate::app::temp_dir("bridge-python-as-json").unwrap();
        std::fs::write(
            dir.join("gen.py"),
            "from typing import TypeVar\nT = TypeVar('T')\n\
             def first(xs: list[T]) -> T:\n    return xs[0]\n",
        )
        .unwrap();
        let run = |as_json, keep| {
            bridge(&Options {
                root: &dir,
                unit: "gen.py",
                kind: None,
                out: None,
                name: None,
                force: false,
                lang: None,
                keep,
                batch: vec![],
                allocator: Allocator::default(),
                as_json,
            })
        };
        let refused = run(vec!["T".into()], vec![]);
        let bad_keep = run(vec!["T".into()], vec!["missing".into()]);
        let wrote_rust = dir.join("rust").exists();
        let default = run(vec![], vec![]);
        let port = std::fs::read_to_string(dir.join("rust/gen-rs/src/port.rs"));
        std::fs::remove_dir_all(dir).unwrap();

        let err = format!("{:#}", refused.unwrap_err());
        assert!(err.contains("--as-json is for TS/JS units"), "{err}");
        assert!(err.contains("gen.py is Python"), "{err}");
        assert!(err.contains("JSON values"), "{err}");
        assert!(!wrote_rust);
        let err = format!("{:#}", bad_keep.unwrap_err());
        assert!(err.contains("--keep `missing`"), "{err}");
        assert!(default.is_ok(), "{default:?}");
        assert!(port.unwrap().contains("Vec<serde_json::Value>"));
    }

    #[test]
    fn bridge_refuses_an_as_json_name_that_is_not_a_type_parameter() {
        let dir = crate::app::temp_dir("bridge-as-json").unwrap();
        std::fs::write(
            dir.join("package.json"),
            r#"{"name":"demo","version":"1.0.0"}"#,
        )
        .unwrap();
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(
            dir.join("src/math.ts"),
            "export function add(a: number, b: number): number { return a + b; }\n\
             export function first<T>(items: T[]): T { return items[0]; }\n",
        )
        .unwrap();
        let out = dir.join("rust/math-rs");
        let err = bridge(&Options {
            root: &dir,
            unit: "src/math.ts",
            kind: Some(Kind::Napi),
            out: Some(out.clone()),
            name: None,
            force: false,
            lang: None,
            keep: vec![],
            batch: vec![],
            allocator: Allocator::default(),
            as_json: vec!["Q".into()],
        })
        .unwrap_err();
        assert!(
            format!("{err:#}").contains(
                "--as-json `Q` is not a type parameter of `src/math.ts` (type parameters: T)"
            ),
            "{err:#}"
        );
        assert!(!out.exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn as_json_counts_type_parameters_declared_on_overload_signatures() {
        let root = std::env::temp_dir();
        let names = declared_type_params(
            &root,
            "src/id.ts",
            "export function identity<T>(x: T): T;\n\
             export function identity(x: unknown): unknown { return x; }\n",
        );
        assert_eq!(names, vec!["T".to_string()]);
    }

    #[test]
    fn bridge_accepts_as_json_for_a_type_parameter_its_constraint_resolved() {
        // `T extends string` is resolved to `string` before the bridge sees the export, but the
        // export still declares `T`, so naming it is not a typo.
        let dir = crate::app::temp_dir("bridge-as-json-constrained").unwrap();
        std::fs::write(
            dir.join("package.json"),
            r#"{"name":"demo","version":"1.0.0"}"#,
        )
        .unwrap();
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(
            dir.join("src/id.ts"),
            "export function identity<T extends string>(x: T): T { return x; }\n",
        )
        .unwrap();
        let outcome = bridge(&Options {
            root: &dir,
            unit: "src/id.ts",
            kind: Some(Kind::Napi),
            out: Some(dir.join("rust/id-rs")),
            name: None,
            force: false,
            lang: None,
            keep: vec![],
            batch: vec![],
            allocator: Allocator::default(),
            as_json: vec!["T".into()],
        })
        .unwrap();
        assert!(
            outcome.exports.iter().any(|e| e == "identity"),
            "{:?}",
            outcome.exports
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_outcome_lists_each_kept_export_with_its_place_and_reason() {
        let dir = crate::app::temp_dir("bridge-kept-outcome").unwrap();
        std::fs::write(
            dir.join("package.json"),
            r#"{"name":"demo","version":"1.0.0"}"#,
        )
        .unwrap();
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(
            dir.join("src/calc.ts"),
            "export function add(a: number, b: number): number { return a + b; }\n\
             export function apply(f: (x: number) => number, x: number): number { return f(x); }\n\
             export function twice(x: number): number { return x * 2; }\n",
        )
        .unwrap();
        let outcome = bridge(&Options {
            root: &dir,
            unit: "src/calc.ts",
            kind: Some(Kind::Napi),
            out: Some(dir.join("rust/calc-rs")),
            name: None,
            force: false,
            lang: None,
            keep: vec!["twice: callers compare it by identity".into()],
            batch: vec![],
            allocator: Allocator::default(),
            as_json: vec![],
        })
        .unwrap();
        assert_eq!(outcome.exports, ["add"]);
        let kept: Vec<(&str, &str, u32)> = outcome
            .kept
            .iter()
            .map(|k| (k.name.as_str(), k.file.as_str(), k.line))
            .collect();
        assert_eq!(
            kept,
            [("apply", "src/calc.ts", 2), ("twice", "src/calc.ts", 3)]
        );
        assert!(
            outcome.kept[0].reason.contains("function"),
            "{:?}",
            outcome.kept[0]
        );
        assert_eq!(outcome.kept[1].reason, "callers compare it by identity");
        // The JSON the MCP `bridge` tool answers with carries the same facts, and the notes still
        // say it in sentences.
        let json = serde_json::to_value(&outcome).unwrap();
        assert_eq!(json["kept"][0]["name"], "apply");
        assert_eq!(json["kept"][1]["line"], 3);
        assert!(
            outcome.notes.iter().any(|n| n.contains("apply")),
            "{:?}",
            outcome.notes
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_crate_inside_its_repository_names_the_root_relatively() {
        let root = Path::new("/work/repo");
        let relative = |crate_dir: &str| relative_root(Path::new(crate_dir), root);
        assert_eq!(
            relative("/work/repo/rust/x-rs"),
            Some(PathBuf::from("../.."))
        );
        assert_eq!(relative("/work/repo/x-rs"), Some(PathBuf::from("..")));
        assert_eq!(
            relative("/work/repo/a/b/c-rs"),
            Some(PathBuf::from("../../.."))
        );
        // At the root itself, and outside it, there is nothing portable to write.
        assert_eq!(relative("/work/repo"), Some(PathBuf::from(".")));
        assert_eq!(relative("/elsewhere/x-rs"), None);
        assert_eq!(relative("/work/repo-two/x-rs"), None);
        assert_eq!(relative("/work/repo/../x-rs"), None);
    }

    #[test]
    fn c_and_ffi_crates_inside_their_repository_name_the_root_relatively() {
        let dir = crate::app::temp_dir("bridge-c-ffi-root").unwrap();
        std::fs::write(
            dir.join("add.c"),
            "int add(int a, int b) { return a + b; }\n",
        )
        .unwrap();
        std::fs::write(dir.join("go.mod"), "module example.com/pkg\n\ngo 1.22\n").unwrap();
        std::fs::write(
            dir.join("main.go"),
            "package main\n\nfunc Add(a, b int) int { return a + b }\n",
        )
        .unwrap();
        for (unit, lang, kind, out) in [
            ("add.c", crate::lang::Lang::C, Kind::CAbi, "rust/add-rs"),
            (
                "main.go",
                crate::lang::Lang::Go,
                Kind::Ffi,
                "rust/go/main-rs",
            ),
        ] {
            let outcome = bridge(&Options {
                root: &dir,
                unit,
                kind: Some(kind),
                out: Some(dir.join(out)),
                name: None,
                force: true,
                lang: Some(lang),
                keep: vec![],
                batch: vec![],
                allocator: Allocator::default(),
                as_json: vec![],
            })
            .unwrap();
            assert_eq!(outcome.kind, kind);
            let written: serde_json::Value = serde_json::from_str(
                &std::fs::read_to_string(dir.join(out).join(MANIFEST)).unwrap(),
            )
            .unwrap();
            let depth = Path::new(out).components().count();
            assert_eq!(written["root"], vec![".."; depth].join("/"), "{unit}");
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_c_crate_link_note_names_the_crate_folder_and_this_platform_library() {
        // Issue #1586: the library and header are under the crate, not where `bridge` ran.
        let dir = crate::app::temp_dir("bridge-c-link-note").unwrap();
        std::fs::write(dir.join("add.h"), "int add(int a, int b);\n").unwrap();
        std::fs::write(
            dir.join("add.c"),
            "#include \"add.h\"\n\nint add(int a, int b) { return a + b; }\n",
        )
        .unwrap();
        let out = dir.join("rust").join("add");
        let outcome = bridge(&Options {
            root: &dir,
            unit: "add.c",
            kind: Some(Kind::CAbi),
            out: Some(out.clone()),
            name: None,
            force: true,
            lang: Some(crate::lang::Lang::C),
            keep: vec![],
            batch: vec![],
            allocator: Allocator::default(),
            as_json: vec![],
        })
        .unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        let note = outcome
            .notes
            .iter()
            .find(|n| n.starts_with("Link "))
            .unwrap_or_else(|| panic!("{:?}", outcome.notes));
        let (static_lib, shared) = if cfg!(windows) {
            ("add_rs.lib", "add_rs.dll")
        } else if cfg!(target_os = "macos") {
            ("libadd_rs.a", "libadd_rs.dylib")
        } else {
            ("libadd_rs.a", "libadd_rs.so")
        };
        // The temporary folder is written with this platform's separator, and the note goes on
        // with the same one.
        let release = out.join("target").join("release");
        for path in [
            release.join(static_lib),
            release.join(shared),
            out.join("include").join("add_rs.h"),
        ] {
            let path = crate::app::cli_path(&path);
            assert!(note.contains(&path), "{path} not in {note}");
        }
    }

    #[test]
    fn a_c_link_note_goes_on_with_the_separator_of_the_crate_folder() {
        // CodeRabbit on #1643: Windows does not read `/` inside a `\\?\` path.
        let windows = cfg!(windows);
        for (dir, header) in [
            ("rust/add", "rust/add/include/add_rs.h"),
            (
                r"rust\add",
                if windows {
                    r"rust\add\include\add_rs.h"
                } else {
                    r"rust\add/include/add_rs.h"
                },
            ),
            (
                r"\\?\C:\work\rust\add",
                if windows {
                    r"\\?\C:\work\rust\add\include\add_rs.h"
                } else {
                    r"\\?\C:\work\rust\add/include/add_rs.h"
                },
            ),
        ] {
            let note = c_link_note(Path::new(dir), "add_rs");
            assert!(note.contains(header), "{header} not in {note}");
            if windows || dir.contains('/') {
                let mixed = if dir.contains('/') { '\\' } else { '/' };
                assert!(!note.contains(mixed), "{note}");
            }
        }
    }

    #[cfg(unix)]
    #[test]
    fn saving_a_manifest_replaces_the_file_instead_of_truncating_it() {
        let dir = crate::app::temp_dir("bridge-save-atomic").unwrap();
        std::fs::write(
            dir.join(MANIFEST),
            r#"{"schema": "rust-anything/bridge@1", "root": ".", "unit": "src/x.ts", "kind": "napi", "crate_name": "x-rs", "exports": []}"#,
        )
        .unwrap();
        let before = std::fs::read_to_string(dir.join(MANIFEST)).unwrap();
        let mut reader = std::fs::File::open(dir.join(MANIFEST)).unwrap();
        let mut m = Manifest::load(&dir).unwrap();
        m.unit = "src/y.ts".into();
        m.save(&dir).unwrap();
        let mut seen = String::new();
        std::io::Read::read_to_string(&mut reader, &mut seen).unwrap();
        assert_eq!(seen, before, "a reader of the old file sees all of it");
        assert!(
            std::fs::read_to_string(dir.join(MANIFEST))
                .unwrap()
                .contains("src/y.ts")
        );
        let left: Vec<_> = std::fs::read_dir(&dir).unwrap().flatten().collect();
        assert_eq!(left.len(), 1, "no temporary file is left");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_workspace_package_added_later_is_followed_by_the_next_run() {
        let root = crate::app::temp_dir("bridge-ws-later").unwrap();
        let write = |path: &str, text: &str| {
            let path = root.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        };
        write("package.json", r#"{"name":"app","version":"1.0.0"}"#);
        let text =
            "import { Opts } from '@x/opts'\nexport function f(o: Opts): number { return o.n }\n";
        write("src/f.ts", text);
        let names = || -> Vec<String> {
            types_in_scope(&root, "src/f.ts", text)
                .into_iter()
                .map(|t| t.name)
                .collect()
        };
        assert!(names().is_empty());
        write(
            "packages/opts/package.json",
            r#"{"name":"@x/opts","version":"1.0.0"}"#,
        );
        write(
            "packages/opts/src/index.ts",
            "export interface Opts { n: number }\n",
        );
        assert_eq!(names(), ["Opts"]);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_relative_root_is_resolved_from_the_crate_and_kept_relative() {
        let base = std::env::temp_dir().join(format!("rust-anything-root-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let crate_dir = base.join("repo/rust/x-rs");
        std::fs::create_dir_all(&crate_dir).unwrap();
        std::fs::write(
            crate_dir.join(MANIFEST),
            r#"{"schema": "rust-anything/bridge@1", "root": "../..", "unit": "src/x.ts", "kind": "napi", "crate_name": "x-rs", "exports": []}"#,
        )
        .unwrap();
        let m = Manifest::load(&crate_dir).unwrap();
        assert_eq!(m.root, base.join("repo").canonical().unwrap());
        assert_eq!(m.root_written.as_deref(), Some(Path::new("../..")));
        // Written back, the file keeps the relative root.
        let mut back = m.clone();
        if let Some(w) = back.root_written.clone() {
            back.root = w;
        }
        assert!(
            serde_json::to_string(&back)
                .unwrap()
                .contains(r#""root":"../..""#)
        );
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn maps_ts_types() {
        assert_eq!(RType::from_ts("string").rust(), "String");
        assert_eq!(RType::from_ts("readonly string[]").rust(), "Vec<String>");
        assert_eq!(RType::from_ts("Array<number>").rust(), "Vec<f64>");
        let nested = crate::lang::php::php_to_ts("list<list<?int>>");
        assert_eq!(RType::from_ts(&nested).rust(), "Vec<Vec<Option<i64>>>");
        assert_eq!(
            RType::from_ts("string | undefined").rust(),
            "Option<String>"
        );
        assert_eq!(RType::from_ts("'a' | 'b'").rust(), "String");
        assert_eq!(RType::from_ts("`user-${number}`").rust(), "String");
        assert_eq!(RType::from_ts("`a` | `b`").rust(), "String");
        assert_eq!(RType::from_ts("Promise<boolean>").rust(), "bool");
        assert_eq!(
            RType::from_ts("Map<string, number>").rust(),
            "serde_json::Value"
        );
        assert_eq!(
            RType::from_ts("string | number").rust(),
            "serde_json::Value"
        );
        assert_eq!(
            RType::from_ts("Record<string, string | number>").rust(),
            "serde_json::Value"
        );
        assert_eq!(
            RType::from_ts("(string | undefined)").rust(),
            "Option<String>"
        );
        assert_eq!(RType::from_ts("(a) | (b)").rust(), "serde_json::Value");
    }

    #[test]
    fn balanced_wants_parentheses_closed_in_order() {
        assert!(balanced(""));
        assert!(balanced("string | null"));
        assert!(balanced("(a) | (b)"));
        assert!(balanced("(() => void)"));
        assert!(!balanced("(a))("));
        assert!(!balanced("(a"));
    }

    #[test]
    fn split_top_splits_outside_brackets_only() {
        assert_eq!(split_top("string | null", '|'), ["string", "null"]);
        assert_eq!(
            split_top("Map<string, number> | null", '|'),
            ["Map<string, number>", "null"]
        );
        assert_eq!(
            split_top("Map<string, number>, [a, b], {c: d}", ','),
            ["Map<string, number>", "[a, b]", "{c: d}"]
        );
        assert_eq!(split_top(" | a || ", '|'), ["a"]);
    }

    #[test]
    fn split_top_does_not_close_a_bracket_at_an_arrow() {
        assert_eq!(
            split_top("(() => void) | null", '|'),
            ["(() => void)", "null"]
        );
        assert_eq!(
            split_top("Map<string, () => number> | undefined", '|'),
            ["Map<string, () => number>", "undefined"]
        );
        assert_eq!(
            RType::from_ts("(() => void) | null").rust(),
            "Option<serde_json::Value>"
        );
    }

    #[test]
    fn rust_ident_escapes_keywords() {
        for word in ["self", "Self", "super", "crate", "_"] {
            assert_eq!(rust_ident(word), format!("{word}_"));
        }
        assert_eq!(rust_ident("type"), "r#type");
        assert_eq!(rust_ident("async"), "r#async");
        assert_eq!(rust_ident("name"), "name");
    }

    #[test]
    fn a_function_whose_parameters_become_one_rust_name_stays_in_the_original() {
        let reason = |file: &str, names: &[&str]| {
            let f = ExportedFn {
                name: "f".into(),
                file: file.into(),
                params: names
                    .iter()
                    .map(|n| crate::ts::exports::Param {
                        name: (*n).into(),
                        ts_type: "number".into(),
                        ..Default::default()
                    })
                    .collect(),
                returns: "number".into(),
                ..Default::default()
            };
            js_only_reason(&f, &[])
        };
        let clash = |file: &str, names: &[&str]| {
            reason(file, names).is_some_and(|r| r.contains("in Rust (rename one of them)"))
        };
        for file in ["m.ts", "m.py", "m.go", "M.java", "m.php", "m.rb", "M.cs"] {
            assert!(clash(file, &["fooBar", "foo_bar"]), "{file}");
            assert!(clash(file, &["x", "crate", "crate_"]), "{file}");
            assert_eq!(reason(file, &["foo", "bar"]), None, "{file}");
            assert_eq!(reason(file, &["type", "type_"]), None, "{file}");
        }
        // A C parameter keeps its spelling, apart from a name Rust reserves.
        assert_eq!(reason("m.c", &["fooBar", "foo_bar"]), None);
        assert!(clash("m.c", &["crate", "crate_"]));
        assert_eq!(
            reason("m.ts", &["fooBar", "foo_bar"]).unwrap(),
            "its parameters `fooBar` and `foo_bar` both become `foo_bar` in Rust (rename one of them)"
        );
    }

    #[test]
    fn keeps_unbridgeable_exports_in_js() {
        let source = "export interface LineIndex {\n  readonly lineCount: number\n  position(offset: number): number\n}\n\
            export interface Range { start: number, end: number }\n\
            export function keyMatcher(globs: readonly string[]): (key: string) => boolean { return () => true }\n\
            export function globToRegExp(glob: string): RegExp { return /x/ }\n\
            export function createLineIndex(text: string): LineIndex { return null! }\n\
            export function* walk(tree: object) {}\n\
            export function sortTree(tree: object, compare: (a: string, b: string) => number) {}\n\
            export function tag(name: string): symbol { return Symbol(name) }\n\
            export function label(s: symbol): string { return s.description ?? '' }\n\
            export function uniqueTag(): unique symbol { return Symbol('u') as any }\n\
            export function ticker(q: { symbol: string }): string { return q.symbol }\n\
            export function contains(range: Range, offset: number): boolean { return true }\n";
        let types = local_types("a.ts", source);
        let reasons: Vec<(String, Option<String>)> = exported_functions("a.ts", source)
            .iter()
            .map(|f| (f.name.clone(), js_only_reason(f, &types)))
            .collect();
        let js_only: Vec<&str> = reasons
            .iter()
            .filter(|(_, r)| r.is_some())
            .map(|(n, _)| n.as_str())
            .collect();
        assert_eq!(
            js_only,
            [
                "keyMatcher",
                "createLineIndex",
                "walk",
                "sortTree",
                "tag",
                "label",
                "uniqueTag"
            ]
        );
    }

    #[test]
    fn symbol_and_property_key_edge_cases() {
        let source = "\
            export interface Payload { id: symbol }\n\
            export interface Nested { inner: Payload }\n\
            export interface SafeKey { symbol: string; Function: string }\n\
            export type Token = symbol\n\
            export type Wrapper<T> = Payload\n\
            export interface Box<Payload> { value: Payload }\n\
            export interface Commented { /* symbol */ x: number }\n\
            export interface TypeofSym { id: typeof symbol }\n\
            export function echoDirect(p: Payload): Payload { return p }\n\
            export function echoNested(p: Nested): Nested { return p }\n\
            export function echoWrapped(p: { Function: Payload }): { Function: Payload } { return p }\n\
            export function takeToken(t: Token): string { return String(t) }\n\
            export function takeWrappedAlias(w: Wrapper<string>): string { return String(w) }\n\
            export function echoBoxString(p: Box<string>): Box<string> { return p }\n\
            export function echoBoxPayload(p: Box<Payload>): Box<Payload> { return p }\n\
            export function keepCommentedProp(p: { /* metadata */ symbol: string }): string { return p.symbol }\n\
            export function keepCommentedInterface(p: Commented): number { return p.x }\n\
            export function keepTypeofSym(p: TypeofSym): number { return p.id }\n\
            export function keepDirectTypeof(x: typeof symbol): number { return x }\n\
            export function blockTypeofKey(p: { typeof: symbol }): string { return String(p) }\n\
            export function keepPropNames(p: { Function: string; symbol: string }): string { return p.symbol }\n\
            export function keepSafeInterface(p: SafeKey): string { return p.symbol }\n\
            export function condRegExp(): number extends number ? RegExp : string { return /x/ }\n\
            export function isText(symbol: unknown): symbol is string { return typeof symbol === 'string' }\n\
            export function isSym(x: unknown): x is symbol { return typeof x === 'symbol' }\n";
        let types = local_types("a.ts", source);
        let reasons: Vec<(String, Option<String>)> = exported_functions("a.ts", source)
            .iter()
            .map(|f| (f.name.clone(), js_only_reason(f, &types)))
            .collect();
        let js_only: Vec<&str> = reasons
            .iter()
            .filter(|(_, r)| r.is_some())
            .map(|(n, _)| n.as_str())
            .collect();
        assert_eq!(
            js_only,
            [
                "echoDirect",
                "echoNested",
                "echoWrapped",
                "takeToken",
                "takeWrappedAlias",
                "echoBoxPayload",
                "blockTypeofKey",
                "isSym"
            ]
        );
    }

    /// The scan `resolve_aliases` used to run: kept so a test can prove the index answers the same.
    fn resolve_aliases_by_scan(ts: &str, types: &[LocalType]) -> String {
        let mut out = ts.to_string();
        for _ in 0..4 {
            let mut changed = false;
            let mut next = String::with_capacity(out.len());
            let mut word = String::new();
            let flush = |word: &mut String, next: &mut String, changed: &mut bool| {
                if let Some(t) = types.iter().find(|t| t.alias && t.name == *word) {
                    let text = t.text.trim();
                    if text.contains('|') {
                        next.push('(');
                        next.push_str(text);
                        next.push(')');
                    } else {
                        next.push_str(text);
                    }
                    *changed = true;
                } else {
                    next.push_str(word);
                }
                word.clear();
            };
            for c in out.chars() {
                if c.is_alphanumeric() || c == '_' || c == '$' {
                    word.push(c);
                } else {
                    flush(&mut word, &mut next, &mut changed);
                    next.push(c);
                }
            }
            flush(&mut word, &mut next, &mut changed);
            out = next;
            if !changed {
                break;
            }
        }
        out
    }

    #[test]
    fn the_index_answers_exactly_like_the_scan_it_replaces() {
        // Issue #1032: the lookup has to stay the first alias of a name, over the same four passes,
        // and must never substitute a type that is not an alias.
        let types = local_types(
            "m.ts",
            "export type KeyString = string\n             export type Leaf = string | null\n             export type Wrapped = Leaf\n             export type Chain = Wrapped\n             export type Dup = number\n             export type Dup = string\n             export interface NotAlias { a: string }\n             export type Gen<T> = T\n",
        );
        let index = AliasIndex::new(&types);
        for ts in [
            "KeyString",
            "readonly KeyString[]",
            "Leaf",
            "(Leaf | KeyString)",
            "Chain",
            "Wrapped | Chain",
            "Dup",
            "NotAlias",
            "Gen<KeyString>",
            "unknown",
            "",
            "a.b.KeyString",
        ] {
            assert_eq!(
                resolve_aliases_with(ts, &index),
                resolve_aliases_by_scan(ts, &types),
                "{ts}"
            );
        }
        // The index holds the aliases only, and a duplicated name once (the first one wins).
        assert_eq!(index.len(), 5, "five alias names, `Dup` counted once");
        assert!(!index.is_empty(), "the index is not empty for aliases");
        assert!(AliasIndex::new(&[]).is_empty(), "and empty for none");
        assert_eq!(
            resolve_aliases_with("Dup", &index),
            "number",
            "the first `Dup` wins"
        );
        assert_eq!(resolve_aliases_with("NotAlias", &index), "NotAlias");
    }

    #[test]
    fn resolves_simple_aliases() {
        let types = local_types(
            "m.ts",
            "export type KeyString = string\nexport type Leaf = string | null\nexport type Map2<T> = T\n",
        );
        assert_eq!(
            resolve_aliases("readonly KeyString[]", &types),
            "readonly string[]"
        );
        assert_eq!(resolve_aliases("Leaf", &types), "(string | null)");
        assert_eq!(resolve_aliases("Map2<KeyString>", &types), "Map2<string>");
    }

    #[test]
    fn substitutes_simple_constraints() {
        let found = exported_functions(
            "a.ts",
            "export function up<T extends string>(s: T): Uppercase<T> { return s as any }\n\
             export function pick<T>(x: T): T { return x }\n\
             export function first<S extends readonly string[]>(xs: S, n?: number): string { return '' }\n",
        );
        let mut fns = found;
        for f in &mut fns {
            substitute_constraints(f, &[]);
        }
        assert_eq!(fns[0].params[0].ts_type, "(string)");
        assert!(fns[0].type_params.is_empty());
        assert_eq!(fns[1].type_params, ["T"]);
        assert_eq!(fns[2].params[0].ts_type, "(readonly string[])");
        assert!(js_only_reason(&fns[0], &[]).is_none() && js_only_reason(&fns[1], &[]).is_some());
    }

    #[test]
    fn unknown_as_json_names_are_refused() {
        let names = |n: &[&str]| n.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(check_as_json(&names(&["T"]), &names(&["U", "T"]), "src/a.ts").is_ok());
        let err = check_as_json(&names(&["Q"]), &names(&["U", "T", "T"]), "src/a.ts")
            .unwrap_err()
            .to_string();
        assert_eq!(
            err,
            "--as-json `Q` is not a type parameter of `src/a.ts` (type parameters: T, U)"
        );
        let err = check_as_json(&names(&["T"]), &[], "src/a.ts")
            .unwrap_err()
            .to_string();
        assert_eq!(
            err,
            "--as-json `T` is not a type parameter of `src/a.ts` (it has none)"
        );
    }

    #[test]
    fn type_parameter_substitution_keeps_literals_and_keys() {
        let mut fns = exported_functions(
            "a.ts",
            "export function pick<T>(x: T, tag: \"T\", bag: { T: string }, cb: (T: string) => void): T { return x }\n",
        );
        substitute_json(&mut fns[0], &["T".to_string()]);
        assert_eq!(fns[0].params[0].ts_type, "unknown");
        assert_eq!(fns[0].params[1].ts_type, "\"T\"");
        assert_eq!(fns[0].params[2].ts_type, "{ T: string }");
        assert_eq!(fns[0].params[3].ts_type, "(T: string) => void");
        assert_eq!(fns[0].returns, "unknown");

        let mut bounded = exported_functions(
            "a.ts",
            "export function size<T extends string>(tag: \"T\", bag: { T: string }, value: T): T { return value }\n",
        );
        substitute_constraints(&mut bounded[0], &[]);
        assert_eq!(bounded[0].params[0].ts_type, "\"T\"");
        assert_eq!(bounded[0].params[1].ts_type, "{ T: string }");
        assert_eq!(bounded[0].params[2].ts_type, "(string)");
    }

    #[test]
    fn as_json_bridges_a_data_generic() {
        let mut fns = exported_functions(
            "a.ts",
            "export function paginate<T>(items: T[], page: number): { data: T[] } { return { data: items } }\n",
        );
        assert!(js_only_reason(&fns[0], &[]).is_some());
        substitute_json(&mut fns[0], &["T".to_string()]);
        assert!(fns[0].type_params.is_empty());
        assert_eq!(fns[0].params[0].ts_type, "unknown[]");
        assert_eq!(fns[0].returns, "{ data: unknown[] }");
        assert!(js_only_reason(&fns[0], &[]).is_none());
    }

    #[test]
    fn readme_fits_the_language() {
        let manifest = |language: &str, kind: &str| -> Manifest {
            serde_json::from_str(&format!(
                r#"{{"schema": "rust-anything/bridge@1", "root": ".", "unit": "src/X.cs", "language": "{language}", "kind": "{kind}", "crate_name": "x-rs", "exports": []}}"#
            ))
            .unwrap()
        };
        let ts = readme(&manifest("ts", "napi"));
        assert!(ts.contains("what the TS code does") && ts.contains("build the napi-rs module"));
        assert!(ts.contains("rust-anything shadow ."));
        let c = readme(&manifest("c", "c-abi"));
        assert!(c.contains("what the C code does") && c.contains("build the C library"));
        let cs = readme(&manifest("csharp", "ffi"));
        assert!(cs.contains("what the C# code does") && cs.contains("build the shared library"));
        assert!(!cs.contains("rust-anything shadow") && cs.contains("C# has no shadow module"));
        let php = readme(&manifest("php", "ffi"));
        assert!(!php.contains("rust-anything shadow") && php.contains("PHP has no shadow module"));
    }

    #[test]
    fn readme_names_the_language_bridge() {
        let readme = |language: &str| -> String {
            let manifest: Manifest = serde_json::from_str(&format!(
                r#"{{"schema": "rust-anything/bridge@1", "root": ".", "unit": "src/X", "language": "{language}", "kind": "ffi", "crate_name": "x-rs", "exports": []}}"#
            ))
            .unwrap();
            readme(&manifest)
        };
        assert!(readme("ruby").contains("bridged with magnus, a JSON dispatcher"));
        assert!(readme("go").contains("bridged with cgo, a JSON dispatcher"));
        assert!(readme("kotlin").contains("bridged with JNI, a JSON dispatcher"));
        assert!(readme("php").contains("bridged with a JSON dispatcher"));
    }

    #[test]
    fn the_cut_over_line_names_what_stays_in_the_original() {
        // Issue #1198: the wrapper replaces the original file, so a function kept there goes with it.
        let manifest = |language: &str, unit: &str, kept: &[(&str, &str)]| -> Manifest {
            let js_only: Vec<String> = kept
                .iter()
                .map(|(name, file)| {
                    format!(
                        r#"{{"name": "{name}", "file": "{file}", "line": 3, "reason": "variadic"}}"#
                    )
                })
                .collect();
            serde_json::from_str(&format!(
                r#"{{"schema": "rust-anything/bridge@1", "root": ".", "unit": "{unit}", "language": "{language}", "kind": "ffi", "crate_name": "text-rs", "exports": [], "js_only": [{}]}}"#,
                js_only.join(", ")
            ))
            .unwrap()
        };
        let php = readme(&manifest(
            "php",
            "src/text.php",
            &[("total", "src/text.php")],
        ));
        assert!(
            php.contains(
                "`total` stays in PHP: move it out of `src/text.php` into a file you keep before \
                 you require `php/text_rs.php` in its place.\n"
            ),
            "{php}"
        );
        let swift = readme(&manifest(
            "swift",
            "Sources/Text",
            &[
                ("total", "Sources/Text/Calc.swift"),
                ("mean", "Sources/Text/Calc.swift"),
                ("join", "Sources/Text/Words.swift"),
            ],
        ));
        assert!(
            swift.contains(
                "`total`, `mean` and `join` stay in Swift: move them out of \
                 `Sources/Text/Calc.swift` and `Sources/Text/Words.swift` into files you keep \
                 before you compile `swift/TextRs.swift` in their place.\n"
            ),
            "{swift}"
        );
        // Nothing kept: the line is as it was.
        for (language, unit) in [("php", "src/text.php"), ("swift", "Sources/Text")] {
            let plain = readme(&manifest(language, unit, &[]));
            assert!(plain.contains("has no shadow module"), "{plain}");
            assert!(!plain.contains("move"), "{plain}");
        }
        // A language with a shadow module re-exports what stays, so it gets no such line.
        let ts = readme(&manifest("ts", "src/text.ts", &[("total", "src/text.ts")]));
        assert!(ts.contains("## Kept in TS") && !ts.contains("move"), "{ts}");
    }

    fn local_type(name: &str, text: &str) -> LocalType {
        LocalType {
            name: name.into(),
            text: text.into(),
            alias: false,
        }
    }

    #[test]
    fn a_type_that_reaches_a_function_member_has_functions() {
        let types = [
            local_type("Plain", "interface Plain {\n  id: number\n}"),
            local_type(
                "WithMethod",
                "interface WithMethod {\n  run(x: number): void\n}",
            ),
            local_type(
                "WithArrow",
                "interface WithArrow {\n  cb: (x: number) => void\n}",
            ),
            // Mentions reach through other types, and a cycle ends.
            local_type("Outer", "interface Outer {\n  inner: Middle\n}"),
            local_type(
                "Middle",
                "interface Middle {\n  back: Outer\n  leaf: WithMethod\n}",
            ),
            local_type("LoopA", "interface LoopA {\n  b: LoopB\n}"),
            local_type("LoopB", "interface LoopB {\n  a: LoopA\n  self: LoopB\n}"),
            // The first type of a name is the one that counts.
            local_type("Twice", "interface Twice {\n  id: number\n}"),
            local_type("Twice", "interface Twice {\n  run(): void\n}"),
        ];
        let by_name = TypesByName::new(&types);
        for (name, expected) in [
            ("Plain", false),
            ("WithMethod", true),
            ("WithArrow", true),
            ("Outer", true),
            ("Middle", true),
            ("LoopA", false),
            ("LoopB", false),
            ("Twice", false),
            ("string", false),
            ("Unknown", false),
        ] {
            assert_eq!(by_name.has_functions(name), expected, "{name}");
        }
    }

    #[test]
    fn the_walk_counter_belongs_to_the_thread_that_walked() {
        // Issue #1058's review: the count has to be per thread, and the test has to show it even when
        // the storage is shared — so the main thread leaves its count pending while the child walks.
        let types = vec![local_type("T0", "interface T0 {\n  f: number\n}")];
        let by_name = TypesByName::new(&types);
        // How many steps this fixture costs in the main thread.
        take_walk_steps();
        assert!(!by_name.has_functions("T0"));
        let mine = take_walk_steps();
        assert!(mine > 0, "the fixture walks something");

        // Start again and leave the counter pending: a shared counter would then hold the child's
        // steps as well, and the final read would be larger than `mine`.
        take_walk_steps();
        assert!(!by_name.has_functions("T0"));
        let child = std::thread::scope(|scope| {
            scope
                .spawn(|| {
                    take_walk_steps();
                    assert!(!by_name.has_functions("T0"));
                    take_walk_steps()
                })
                .join()
                .unwrap()
        });
        assert!(child > 0, "the child counts its own steps");
        assert_eq!(
            take_walk_steps(),
            mine,
            "the main thread's count is its own: the child's {child} steps are not in it"
        );
    }

    #[test]
    fn has_functions_walks_each_type_once_per_size() {
        let steps = |count: usize| {
            let names: Vec<String> = (0..count).map(|i| format!("T{i}")).collect();
            let types: Vec<LocalType> = names
                .iter()
                .map(|n| {
                    let body: Vec<String> = names.iter().map(|m| format!("  f{m}: {m}")).collect();
                    local_type(n, &format!("interface {n} {{\n{}\n}}", body.join("\n")))
                })
                .collect();
            let by_name = TypesByName::new(&types);
            take_walk_steps();
            assert!(
                !by_name.has_functions("T0"),
                "no type has a function member"
            );
            take_walk_steps()
        };
        let small = steps(250);
        let large = steps(1_000);
        assert!(small >= 250, "250 types took only {small} steps");
        assert!(small <= 3 * 250, "250 types took {small} steps");
        assert!(large <= 3 * 1_000, "1,000 types took {large} steps");
        assert!(
            large <= 6 * small,
            "1,000 types took {large} steps against {small} for 250: that is not linear"
        );
    }

    #[test]
    fn readme_lists_classes_and_writes_no_empty_heading() {
        let export = r#"{"name": "add", "file": "a.ts", "line": 3, "params": [], "returns": "number", "is_async": false, "is_generator": false, "type_params": [], "uses_instanceof": false}"#;
        let class = r#"{"name": "Counter", "file": "counter.ts", "line": 1, "constructor": [], "methods": [], "blocker": null}"#;
        let readme_of = |exports: &str, classes: &str| {
            readme(
                &serde_json::from_str::<Manifest>(&format!(
                    r#"{{"schema": "rust-anything/bridge@1", "root": ".", "unit": "a.ts", "language": "ts", "kind": "napi", "crate_name": "a-rs", "exports": [{exports}], "classes": [{classes}]}}"#
                ))
                .unwrap(),
            )
        };
        // Exports only: what the README was.
        let fns = readme_of(export, "");
        assert!(
            fns.contains("## Functions\n\n- `add` (`a.ts:3`)\n\n## Loop"),
            "{fns}"
        );
        assert!(!fns.contains("## Classes"), "{fns}");
        // A class-only unit used to get `## Functions` with nothing under it.
        let only = readme_of("", class);
        assert!(
            only.contains("## Classes\n\n- `Counter` (`counter.ts:1`)\n\n## Loop"),
            "{only}"
        );
        assert!(!only.contains("## Functions"), "{only}");
        // Both are listed.
        let both = readme_of(export, class);
        assert!(
            both.contains("## Functions\n\n- `add` (`a.ts:3`)\n\n## Classes\n\n- `Counter`"),
            "{both}"
        );
        // Neither: no heading with nothing under it.
        let none = readme_of("", "");
        assert!(
            !none.contains("## Functions") && !none.contains("## Classes"),
            "{none}"
        );
        assert!(none.contains("## Loop"), "{none}");
    }

    #[test]
    fn files_sharing_an_import_closure_parse_it_once_and_get_the_same_types() {
        let root = std::env::temp_dir().join(format!("ra-type-cache-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("src/types")).unwrap();
        let write = |path: &str, text: &str| std::fs::write(root.join(path), text).unwrap();
        // A barrel over two type files, and three files that import the barrel.
        write(
            "src/types/index.ts",
            "export * from './a'\nexport * from './b'\n",
        );
        write("src/types/a.ts", "export interface A { x: number }\n");
        write("src/types/b.ts", "export interface B { y: string }\n");
        let importers = ["src/c1.ts", "src/c2.ts", "src/c3.ts"];
        for file in importers {
            write(
                file,
                "import { A } from './types'\nexport function f(a: A): number { return a.x }\n",
            );
        }
        let mut cache = TypeCache::default();
        for file in importers {
            let text = std::fs::read_to_string(root.join(file)).unwrap();
            let cached = types_in_scope_cached(&root, file, &text, &mut cache);
            // Same types, in the same order, as without sharing.
            assert_eq!(cached, types_in_scope(&root, file, &text), "{file}");
            let names: Vec<&str> = cached.iter().map(|t| t.name.as_str()).collect();
            assert_eq!(names, ["A", "B"], "{file}");
        }
        // Three importers, the barrel and its two files: six files, each parsed once. Parsing
        // the closure per importer would make it twelve.
        assert_eq!(cache.parses, 6);
        assert_eq!(cache.files.len(), 6);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn makes_rust_names() {
        assert_eq!(snake_case("fuzzyScore"), "fuzzy_score");
        assert_eq!(snake_case("type"), "r#type");
        assert_eq!(snake_case("toURL"), "to_url");
        assert_eq!(snake_case("parseHTMLString"), "parse_html_string");
        assert_eq!(snake_case("box"), "r#box");
        assert_eq!(snake_case("yield"), "r#yield");
        assert_eq!(snake_case("try"), "r#try");
        assert_eq!(snake_case("self"), "self_");
        assert_eq!(snake_case("Super"), "super_");
        assert_eq!(snake_case("Str::length"), "str_length");
        assert_eq!(snake_case("Arr::length"), "arr_length");
        assert_eq!(snake_case("HTTPClient::getURL"), "http_client_get_url");
    }

    #[test]
    fn validates_crate_names() {
        for good in ["add-rs", "my_crate", "_helper", "Foo2", "a-1_b"] {
            assert_eq!(validate_crate_name(good).unwrap(), good, "{good}");
        }
        for bad in [
            "",
            " ",
            " add-rs ",
            "foo bar",
            "123-rs",
            "-foo",
            "../escape",
            "a/b",
            "a\\b",
            "a\"b",
            "café",
            "_",
            "fn",
            "type",
            "self",
            "Self",
            "gen",
            "con",
            "NUL",
        ] {
            assert!(
                validate_crate_name(bad).is_err(),
                "expected error for {bad:?}"
            );
        }
    }

    #[test]
    fn default_crate_name_is_always_valid_for_cargo() {
        assert_eq!(default_crate_name("add"), "add-rs");
        assert_eq!(default_crate_name("my_util"), "my-util-rs");
        assert_eq!(default_crate_name("123"), "unit-123-rs");
        assert_eq!(default_crate_name("---"), "unit-rs");
        assert_eq!(default_crate_name(""), "unit-rs");
        for stem in ["add", "my_util", "123", "---", "", "00-index", "café"] {
            let name = default_crate_name(stem);
            assert!(
                validate_crate_name(&name).is_ok(),
                "{stem:?} -> {name:?} should be a valid crate name"
            );
        }
    }

    fn php_method(name: &str, prototype: &str, reason: Option<&str>) -> ExportedFn {
        ExportedFn {
            name: name.into(),
            prototype: Some(prototype.into()),
            blocker: reason.map(str::to_string),
            ..Default::default()
        }
    }

    #[test]
    fn php_keeps_a_whole_class_when_one_method_stays() {
        let count = |reason: Option<&str>| {
            (
                php_method("count", "App\\Words::count(int $x)", None),
                reason.map(str::to_string),
            )
        };
        let reset = |reason: Option<&str>| {
            (
                php_method("reset", "App\\Words::reset()", None),
                reason.map(str::to_string),
            )
        };

        let mut planned = vec![count(None), reset(Some("returns nothing"))];
        keep_php_classes_together(&mut planned);
        assert_eq!(
            planned[0].1.as_deref(),
            Some(
                "`Words` has a method that stays in PHP (`reset`: returns nothing), so its static methods stay"
            )
        );
        // The method that caused the class to stay keeps its own reason.
        assert_eq!(planned[1].1.as_deref(), Some("returns nothing"));

        // A class whose methods all stay keeps each method's own reason.
        let mut planned = vec![count(Some("first")), reset(Some("second"))];
        keep_php_classes_together(&mut planned);
        assert_eq!(planned[0].1.as_deref(), Some("first"));
        assert_eq!(planned[1].1.as_deref(), Some("second"));

        // `--keep` on one method keeps its class and keeps the user's reason there.
        let mut planned = vec![count(Some("kept by `--keep`")), reset(None)];
        keep_php_classes_together(&mut planned);
        assert_eq!(planned[0].1.as_deref(), Some("kept by `--keep`"));
        assert!(
            planned[1]
                .1
                .as_deref()
                .is_some_and(|why| why.contains("`count`: kept by `--keep`")),
            "{planned:?}"
        );
    }

    #[test]
    fn bridge_refuses_invalid_name_before_writing_anything() {
        let out = std::env::temp_dir().join(format!("ra-bridge-bad-name-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mini");
        for bad in ["../escape", "123bad", "", "fn"] {
            let err = bridge(&Options {
                root: &root,
                unit: "packages/a/src/util.ts",
                kind: Some(Kind::Napi),
                out: Some(out.clone()),
                name: Some(bad.to_string()),
                force: false,
                keep: Vec::new(),
                lang: None,
                batch: Vec::new(),
                as_json: Vec::new(),
                allocator: Allocator::default(),
            })
            .unwrap_err();
            assert!(
                format!("{err:#}").contains("invalid crate name"),
                "{bad:?}: {err:#}"
            );
            assert!(
                !out.exists(),
                "refused --name {bad:?} must not create folder"
            );
        }
    }

    #[test]
    fn php_clashing_static_methods_qualify_across_unit_and_keep_collision_guard() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/php-static-clash");
        let dir = std::env::temp_dir().join(format!("ra-php-clash-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let outcome = bridge(&Options {
            root: &root,
            unit: "src/",
            kind: None,
            out: Some(dir.clone()),
            name: Some("clash-rs".into()),
            force: false,
            keep: Vec::new(),
            lang: None,
            batch: Vec::new(),
            as_json: Vec::new(),
            allocator: Allocator::default(),
        })
        .unwrap();
        assert_eq!(outcome.exports, ["Arr::length", "Str::length"]);
        let port = std::fs::read_to_string(dir.join("src/port.rs")).unwrap();
        assert!(
            port.contains("pub fn arr_length(s: String) -> Result<i64, String>"),
            "{port}"
        );
        assert!(
            port.contains("pub fn str_length(s: String) -> Result<i64, String>"),
            "{port}"
        );
        let lib = std::fs::read_to_string(dir.join("src/lib.rs")).unwrap();
        assert!(
            lib.contains("\"Str::length\"") && lib.contains("port::str_length"),
            "{lib}"
        );
        assert!(
            lib.contains("\"Arr::length\"") && lib.contains("port::arr_length"),
            "{lib}"
        );
        let manifest = Manifest::load(&dir).unwrap();
        let wrapper =
            std::fs::read_to_string(dir.join(crate::codegen_php::wrapper_path(&manifest))).unwrap();
        assert_eq!(
            wrapper
                .matches("public static function length(string $s)")
                .count(),
            2,
            "{wrapper}"
        );
        assert!(wrapper.contains("call('Arr::length', [$s])"), "{wrapper}");
        assert!(wrapper.contains("call('Str::length', [$s])"), "{wrapper}");

        // `--keep Str::length` keeps Str in PHP while bridging Arr::length.
        let kept_dir =
            std::env::temp_dir().join(format!("ra-php-clash-keep-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&kept_dir);
        let kept = bridge(&Options {
            root: &root,
            unit: "src/",
            kind: None,
            out: Some(kept_dir.clone()),
            name: Some("clash-keep-rs".into()),
            force: false,
            keep: vec!["Str::length".into()],
            lang: None,
            batch: Vec::new(),
            as_json: Vec::new(),
            allocator: Allocator::default(),
        })
        .unwrap();
        assert_eq!(kept.exports, ["Arr::length"]);
        let kept_manifest = Manifest::load(&kept_dir).unwrap();
        assert_eq!(kept_manifest.js_only.len(), 1);
        assert_eq!(kept_manifest.js_only[0].name, "Str::length");
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&kept_dir);

        // A real Rust-name clash (`Str::length` vs top-level `str_length`) is still refused.
        let clash_root =
            std::env::temp_dir().join(format!("ra-php-rust-clash-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&clash_root);
        std::fs::create_dir_all(clash_root.join("src")).unwrap();
        std::fs::write(
            clash_root.join("composer.json"),
            r#"{"name":"acme/clash","autoload":{"files":["src/Str.php","src/Arr.php","src/top.php"]}}"#,
        )
        .unwrap();
        std::fs::write(
            clash_root.join("src/Str.php"),
            "<?php\nfinal class Str {\n    public static function length(string $s): int { return strlen($s); }\n}\n",
        )
        .unwrap();
        std::fs::write(
            clash_root.join("src/Arr.php"),
            "<?php\nfinal class Arr {\n    public static function length(string $s): int { return str_word_count($s); }\n}\n",
        )
        .unwrap();
        std::fs::write(
            clash_root.join("src/top.php"),
            "<?php\nfunction str_length(string $s): int { return strlen($s); }\n",
        )
        .unwrap();
        let err = bridge(&Options {
            root: &clash_root,
            unit: "src/",
            kind: None,
            out: Some(clash_root.join("out")),
            name: Some("rust-clash-rs".into()),
            force: false,
            keep: Vec::new(),
            lang: None,
            batch: Vec::new(),
            as_json: Vec::new(),
            allocator: Allocator::default(),
        })
        .unwrap_err();
        let _ = std::fs::remove_dir_all(&clash_root);
        assert!(
            format!("{err:#}").contains("both become `str_length` in Rust"),
            "{err:#}"
        );
    }

    #[test]
    fn manifest_parse_strips_utf8_bom() {
        let bom_manifest = format!(
            "\u{feff}{}",
            r#"{"schema":"rust-anything/bridge/1","root":".","language":"ts","kind":"napi","unit":"src/a.ts","crate_name":"a_rs","exports":[]}"#
        );
        let parsed = Manifest::parse(&bom_manifest, Path::new("/tmp/a_rs")).unwrap();
        assert_eq!(parsed.crate_name, "a_rs");
    }

    #[test]
    fn member_of_workspace_reads_parent_cargo_toml_with_utf8_bom() {
        let scratch = crate::harness::Scratch(crate::app::temp_dir("bridge-ws-bom").unwrap());
        let child = scratch.path().join("rust/unit");
        std::fs::create_dir_all(&child).unwrap();
        std::fs::write(
            scratch.path().join("Cargo.toml"),
            "\u{feff}[workspace]\nmembers = [\"rust/*\"]\n",
        )
        .unwrap();
        assert!(member_of_workspace(&child));
    }
}
