//! Batch classes: a function run over many items that stay on the Rust side.
//!
//! `bridge --batch fuzzyScore:text` gives the crate a `FuzzyScoreBatch` class: the constructor
//! takes the items (the `text` values) once; `run(query)` applies the port to every item on all
//! cores and returns the results as one typed array; `rank(query, min)` returns the indexes of
//! the items whose result is at least `min`, best first. One call does what a loop of per-item
//! calls did, so the crossing is paid once instead of per item.
//!
//! The default index calls the port per item. A port can do better by defining
//! `pub struct FuzzyScoreIndex` in `port.rs` with `pub fn new(items: Vec<T>) -> Self` and
//! `pub fn run(&self, <other params>) -> Result<Vec<R>, String>`: it can prepare the items once
//! (lowercase them, build masks) and the class uses it instead.

use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use crate::bridge::{Kind, Manifest, snake_case};
use crate::codegen::{PortApi, PortFn};

/// `--batch function:param`: run `function` over many values of `param`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Batch {
    pub function: String,
    pub param: String,
}

impl Batch {
    pub fn parse(spec: &str) -> Option<Self> {
        let (function, param) = spec.split_once(':')?;
        let (function, param) = (function.trim(), param.trim());
        if function.is_empty() || param.is_empty() {
            return None;
        }
        Some(Self {
            function: function.into(),
            param: param.into(),
        })
    }
}

pub fn pascal(name: &str) -> String {
    let mut out = String::new();
    let mut up = true;
    for c in name.chars() {
        if c.is_alphanumeric() {
            if up {
                out.extend(c.to_uppercase());
                up = false;
            } else {
                out.push(c);
            }
        } else {
            up = true;
        }
    }
    if out.chars().next().is_some_and(char::is_numeric) {
        out.insert(0, '_');
    }
    out
}

/// A batch the port's signature allows.
pub(crate) struct Spec<'a> {
    pub f: &'a PortFn,
    pub item: usize,
    /// The stored item type (`&str` items are stored as `String`).
    pub item_ty: String,
    pub class: String,
    pub index: String,
    pub custom: bool,
    /// The custom index has its own `rank(&self, <fixed>, min: f64) -> Result<Vec<u32>, String>`.
    pub custom_rank: bool,
}

const ITEMS: &[&str] = &["String", "&str", "f64", "i64", "bool"];
/// Whether a parameter type is `Copy`, so each item's call takes it as is; the rest are cloned.
pub(crate) fn is_copy(ty: &str) -> bool {
    let ty = ty.trim();
    if let Some(inner) = ty.strip_prefix("Option<").and_then(|t| t.strip_suffix('>')) {
        return is_copy(inner);
    }
    if let Some(items) = ty.strip_prefix('(').and_then(|t| t.strip_suffix(')')) {
        return items
            .split(',')
            .filter(|t| !t.trim().is_empty())
            .all(is_copy);
    }
    matches!(
        ty,
        "f64"
            | "f32"
            | "i64"
            | "i32"
            | "i16"
            | "i8"
            | "u64"
            | "u32"
            | "u16"
            | "u8"
            | "usize"
            | "isize"
            | "bool"
            | "char"
    )
}

const RESULTS: &[&str] = &["f64", "i64", "bool", "String", "Vec<u16>"];

/// A result of JS string code units (lone surrogates kept): napi hands them back as they are;
/// wasm and Python batches have no such string, so they refuse it.
const UNITS: &str = "Vec<u16>";

/// Why a batch over this result cannot be generated for `kind`, if it cannot.
pub(crate) fn result_refused(ret: &str, kind: &str) -> Option<String> {
    (ret == UNITS).then(|| {
        format!("batch results of `Vec<u16>` (strings with lone surrogates) need a napi crate; this one is {kind}")
    })
}

/// Whether a parameter crosses as JSON text through `index.cjs`'s codec, as it does in a plain
/// call: napi's own conversion of a `serde_json::Value` turns a Date into `{}` and drops
/// bigints, `undefined`, NaN and the other markers.
fn as_json(ty: &str) -> bool {
    crate::codegen::wire(ty) == crate::codegen::Wire::Json
}

/// `names` joined with commas, or `none`.
fn listed<'a>(names: impl Iterator<Item = &'a str>) -> String {
    let names: Vec<&str> = names.collect();
    if names.is_empty() {
        "none".into()
    } else {
        names.join(", ")
    }
}

/// Why a batch cannot be generated, or its spec.
fn spec<'a>(b: &Batch, api: &'a PortApi) -> Result<Spec<'a>, String> {
    spec_with(b, api, false)
}

/// The spec; `dynamic` also accepts `serde_json::Value` items and results (Ruby converts them
/// per item in Rust).
pub(crate) fn spec_with<'a>(
    b: &Batch,
    api: &'a PortApi,
    dynamic: bool,
) -> Result<Spec<'a>, String> {
    spec_of(b, api, dynamic).map_err(|e| format!("batch `{}:{}`: {e}", b.function, b.param))
}

fn spec_of<'a>(b: &Batch, api: &'a PortApi, dynamic: bool) -> Result<Spec<'a>, String> {
    let f = api
        .functions
        .iter()
        .find(|f| f.js_name == b.function)
        .ok_or_else(|| {
            format!(
                "`{}` is not a function of src/port.rs (functions: {})",
                b.function,
                listed(api.functions.iter().map(|f| f.js_name.as_str()))
            )
        })?;
    if f.has_effects() {
        return Err(format!(
            "`{}` changes an argument in place or prints: a batch returns only results",
            b.function
        ));
    }
    let wanted = snake_case(&b.param);
    let item = f
        .params
        .iter()
        .position(|(n, _)| *n == wanted || *n == b.param)
        .ok_or_else(|| {
            format!(
                "`{}` has no parameter `{}` (parameters: {})",
                b.function,
                b.param,
                listed(f.params.iter().map(|(n, _)| n.as_str()))
            )
        })?;
    let ty = f.params[item].1.trim();
    let value = |t: &str| dynamic && matches!(t, "Value" | "serde_json::Value");
    if !ITEMS.contains(&ty) && !value(ty) {
        return Err(format!(
            "batch items must be strings, numbers or booleans; `{}` is `{ty}`",
            b.param
        ));
    }
    if f.is_async {
        return Err(format!("`{}` is async", b.function));
    }
    if !RESULTS.contains(&f.ret.trim()) && !value(f.ret.trim()) {
        return Err(format!(
            "batch results must be numbers, booleans or strings (`String` or `Vec<u16>`); `{}` returns `{}`; \
             drop the batch: leave out `--batch`, or, if the crate already has it, run \
             `rust-anything refresh <crate> --no-batch {}`",
            b.function, f.ret, b.function
        ));
    }
    let base = pascal(&f.js_name);
    let custom = api.structs.iter().any(|s| *s == format!("{base}Index"));
    let custom_rank = custom && api.ranked.iter().any(|s| *s == format!("{base}Index"));
    Ok(Spec {
        f,
        item,
        item_ty: if ty == "&str" {
            "String".into()
        } else {
            ty.into()
        },
        class: format!("{base}Batch"),
        index: if custom {
            format!("port::{base}Index")
        } else {
            format!("{base}DefaultIndex")
        },
        custom,
        custom_rank,
    })
}

/// The non-item parameters, as `name: Type` (by value: `&str` becomes `String`).
pub(crate) fn fixed(s: &Spec) -> Vec<(String, String)> {
    s.f.params
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != s.item)
        .map(|(_, (n, t))| {
            (
                n.clone(),
                if t.trim() == "&str" {
                    "String".to_string()
                } else {
                    t.clone()
                },
            )
        })
        .collect()
}

/// The default index: the items as the port takes them, the port called per item.
pub(crate) fn default_index(s: &Spec, parallel: bool) -> String {
    let fixed = fixed(s);
    let fixed_names: Vec<&str> = fixed.iter().map(|(n, _)| n.as_str()).collect();
    let item_var = local("item", &fixed_names);
    let params: Vec<String> = fixed.iter().map(|(n, t)| format!("{n}: {t}")).collect();
    let args: Vec<String> =
        s.f.params
            .iter()
            .enumerate()
            .map(|(i, (n, t))| {
                let by_ref = t.trim() == "&str";
                match (i == s.item, by_ref) {
                    (true, true) => format!("{item_var}.as_str()"),
                    (true, false) if is_copy(&s.item_ty) => format!("*{item_var}"),
                    (true, false) => format!("{item_var}.clone()"),
                    (false, true) => format!("{n}.as_str()"),
                    (false, false) if is_copy(t) => n.clone(),
                    (false, false) => format!("{n}.clone()"),
                }
            })
            .collect();
    let call = format!("port::{}({})", s.f.rust_name, args.join(", "));
    let call = if s.f.fallible {
        call
    } else {
        format!("Ok::<_, String>({call})")
    };
    let iter = if parallel { "par_iter" } else { "iter" };
    format!(
        "\n/// The items of `{class}` as the port takes them; the port runs per item. Define\n\
         /// `pub struct {base}Index` in `port.rs` (with `new` and `run`) to prepare items once.\n\
         pub struct {index} {{\n    items: Vec<{item}>,\n}}\n\n\
         impl {index} {{\n    pub fn new(items: Vec<{item}>) -> Self {{\n        Self {{ items }}\n    }}\n\n    \
         pub fn run(&self, {params}) -> Result<Vec<{ret}>, String> {{\n        \
         {use_rayon}self.items.{iter}().map(|{item_var}| {call}).collect::<Vec<_>>().into_iter().collect()\n    }}\n}}\n",
        class = s.class,
        base = s.class.strip_suffix("Batch").unwrap_or(&s.class),
        index = s.index,
        item = s.item_ty,
        params = params.join(", "),
        ret = s.f.ret,
        use_rayon = if parallel {
            "use rayon::prelude::*;\n        "
        } else {
            ""
        },
    )
}

/// How each language hands back a `Vec<R>`.
fn napi_out(ret: &str) -> (&'static str, &'static str) {
    match ret {
        "f64" => (
            "napi::bindgen_prelude::Float64Array",
            "napi::bindgen_prelude::Float64Array::new(out)",
        ),
        "i64" => (
            "napi::bindgen_prelude::Float64Array",
            "napi::bindgen_prelude::Float64Array::new(out.into_iter().map(|x| x as f64).collect())",
        ),
        "bool" => (
            "napi::bindgen_prelude::Uint8Array",
            "napi::bindgen_prelude::Uint8Array::new(out.into_iter().map(u8::from).collect())",
        ),
        UNITS => (
            "Vec<napi::bindgen_prelude::Utf16String>",
            "out.into_iter().map(napi::bindgen_prelude::Utf16String::from).collect()",
        ),
        _ => ("Vec<String>", "out"),
    }
}

/// A name for a local the generated `rank` binds: `base`, or `base_` (`base__`, ...) when one of
/// the ports' own parameters, which are in scope there, already declares it. The parameter list of
/// the function being generated is the list: a second one would drift from it.
pub(crate) fn local(base: &str, params: &[&str]) -> String {
    let mut name = base.to_string();
    while params.contains(&name.as_str()) {
        name.push('_');
    }
    name
}

/// The result `rank` sorts by, as a Rust expression over `r`, when results can be ranked.
fn rank_value(ret: &str) -> Option<&'static str> {
    match ret {
        "f64" => Some("r"),
        "i64" => Some("r as f64"),
        _ => None,
    }
}

/// Whether a batch over a port returning `ret` gets a `rank` at all.
pub(crate) fn ranked(ret: &str) -> bool {
    rank_value(ret).is_some()
}

/// The ranking code for a spec: the index's own `rank` when it has one, else the generic body
/// over `run`'s results (the generated call is switched by [`use_custom_rank`]). `names` is the
/// generated function's own parameter list, which the threshold's name must stay free of.
pub(crate) fn rank_for(s: &Spec, names: &[&str]) -> Option<String> {
    let body = rank_body(s.f.ret.trim(), &local("min", names))?;
    Some(if s.custom_rank {
        "let order: Vec<u32> = out;".to_string()
    } else {
        body
    })
}

/// In code appended to `out` since `from`: calls the index's `rank(<fixed>, min)` instead of
/// `run(<fixed>)`, when it has one.
pub(crate) fn use_custom_rank(out: &mut String, from: usize, s: &Spec, names: &[&str]) {
    if !s.custom_rank {
        return;
    }
    let args = names.join(", ");
    let min = local("min", names);
    let with_min = if args.is_empty() {
        min
    } else {
        format!("{args}, {min}")
    };
    let tail = out.split_off(from);
    out.push_str(&tail.replacen(&format!(".run({args})"), &format!(".rank({with_min})"), 1));
}

/// The generic `rank` body over `run`'s results, reading the threshold from `min`: the caller
/// passes the name its own parameter list leaves free (see [`local`]).
pub(crate) fn rank_body(ret: &str, min: &str) -> Option<String> {
    let value = rank_value(ret)?;
    Some(format!(
        "let mut hits: Vec<(f64, u32)> = out\n            .into_iter()\n            .enumerate()\n            \
         .map(|(i, r)| ({value}, u32::try_from(i).unwrap_or(u32::MAX)))\n            .filter(|(r, _)| *r >= {min})\n            .collect();\n        \
         // Stable: equal results keep the items' order, as JS `sort` and Python `sorted` do.\n        \
         hits.sort_by(|a, b| b.0.total_cmp(&a.0));\n        let order: Vec<u32> = hits.into_iter().map(|(_, i)| i).collect();"
    ))
}

/// Batch classes for a napi-rs or wasm-bindgen `lib.rs`.
pub fn js_rs(m: &Manifest, api: &PortApi) -> Result<String, String> {
    let mut out = String::new();
    let parallel = m.kind == Kind::Napi;
    let fast = if parallel {
        fast_batches(m, api)
    } else {
        Vec::new()
    };
    if fast.iter().any(|b| b.strings_out) {
        out.push_str(JOINED_OUT_RS);
    }
    if fast.iter().any(|b| b.units_out) {
        out.push_str(JOINED_UNITS_RS);
    }
    if fast.iter().any(|b| b.items == Items::Strings) {
        out.push_str(JOINED_IN_RS);
    }
    for b in &m.batches {
        let s = spec(b, api)?;
        let ret = s.f.ret.trim();
        if m.kind == Kind::Wasm
            && let Some(why) = result_refused(ret, "wasm")
        {
            return Err(why);
        }
        if !s.custom {
            out.push_str(&default_index(&s, parallel));
        }
        let fixed = fixed(&s);
        let params: Vec<String> = fixed
            .iter()
            .map(|(n, t)| {
                if as_json(t) {
                    format!("{n}: String")
                } else {
                    format!("{n}: {t}")
                }
            })
            .collect();
        let names: Vec<&str> = fixed.iter().map(|(n, _)| n.as_str()).collect();
        let (out_ty, out_expr) = napi_out(ret);
        let wasm = m.kind == Kind::Wasm;
        // Structured parameters arrive as JSON text and are read as a plain call reads them: a
        // typed one with `from_plain_json`, which reads `undefined` as `null` and unwraps the
        // `$object` escapes, unless the port takes `serde_json::Value` (`codegen::body`).
        let decode: String = fixed
            .iter()
            .filter(|(_, t)| as_json(t))
            .map(|(n, t)| {
                let helper = if crate::codegen::uses_json_value(api, t) {
                    "from_json"
                } else {
                    "from_plain_json"
                };
                if wasm {
                    format!(
                        "let {n}: {t} = crate::js::{helper}(&{n}).map_err(|e| JsError::new(&e))?;\n        "
                    )
                } else {
                    format!("let {n}: {t} = crate::js::{helper}(&{n})?;\n            ")
                }
            })
            .collect();
        let (attr, ctor_attr, err, res) = if wasm {
            (
                "wasm_bindgen",
                "#[wasm_bindgen(constructor)]",
                ".map_err(|e| JsError::new(&e))",
                "Result<{T}, JsError>",
            )
        } else {
            ("napi", "#[napi(constructor)]", "", "napi::Result<{T}>")
        };
        let call = |body: &str| -> String {
            if wasm {
                format!(
                    "{decode}let out = self.inner.run({}){err}?;\n        {body}",
                    names.join(", ")
                )
            } else if decode.is_empty() {
                format!(
                    "let out = crate::run(|| self.inner.run({}))?;\n        {body}",
                    names.join(", ")
                )
            } else {
                format!(
                    "let out = crate::run(|| {{\n            {decode}self.inner.run({})\n        }})?;\n        {body}",
                    names.join(", ")
                )
            }
        };
        let out_ty = if wasm {
            out_ty
                .replace("napi::bindgen_prelude::", "Vec<")
                .replace("Float64Array", "f64>")
                .replace("Uint8Array", "u8>")
        } else {
            out_ty.to_string()
        };
        let out_expr = if wasm {
            match ret {
                "i64" => "out.into_iter().map(|x| x as f64).collect()".to_string(),
                "bool" => "out.into_iter().map(u8::from).collect()".to_string(),
                _ => "out".to_string(),
            }
        } else {
            out_expr.to_string()
        };
        let _ = write!(
            out,
            "\n/// `{js}` over many `{param}` values kept in Rust: `run` maps them all in one call{cores}{rank_doc}.\n\
             #[{attr}(js_name = \"{class}\")]\npub struct {class} {{\n    inner: {index},\n}}\n\n\
             {impl_attr}\nimpl {class} {{\n    {ctor_attr}\n    pub fn new(items: Vec<{item}>) -> Self {{\n        Self {{ inner: {index}::new(items) }}\n    }}\n{from_joined}\n    \
             /// The result for every item, in order.\n    #[{attr}]\n    pub fn run(&self, {params}) -> {res_run} {{\n        {run_body}\n    }}\n{run_joined}",
            impl_attr = if wasm {
                format!("#[wasm_bindgen(js_class = \"{}\")]", s.class)
            } else {
                "#[napi]".to_string()
            },
            js = s.f.js_name,
            param = b.param,
            cores = if parallel { ", on all cores" } else { "" },
            rank_doc = if ranked(ret) {
                ";\n/// `rank` returns the indexes of results >= `min`, best first"
            } else {
                ""
            },
            class = s.class,
            index = s.index,
            item = s.item_ty,
            params = params.join(", "),
            res_run = res.replace("{T}", &out_ty),
            run_body = call(&format!("Ok({out_expr})")),
            from_joined = if parallel && s.item_ty == "String" {
                format!(
                    "\n    /// `new` for items sent as one joined string and their UTF-16 end offsets.\n    \
                     #[napi(factory, js_name = \"fromJoined\")]\n    \
                     pub fn from_joined(text: String, ends: napi::bindgen_prelude::Uint32Array) -> Self {{\n        \
                     Self {{ inner: {}::new(split_joined(&text, &ends)) }}\n    }}\n",
                    s.index
                )
            } else if parallel && s.item_ty == "f64" {
                format!(
                    "\n    /// `new` for items sent as one `Float64Array`.\n    \
                     #[napi(factory, js_name = \"fromFloat64\")]\n    \
                     pub fn from_float64(items: napi::bindgen_prelude::Float64Array) -> Self {{\n        \
                     Self {{ inner: {}::new(items.to_vec()) }}\n    }}\n",
                    s.index
                )
            } else {
                String::new()
            },
            run_joined = if parallel && ret == "String" {
                format!(
                    "\n    /// `run` with the results joined into one string and their UTF-16 end offsets.\n    \
                     #[napi(js_name = \"runJoined\")]\n    \
                     pub fn run_joined(&self, {}) -> napi::Result<JoinedStrings> {{\n        {}\n    }}\n",
                    params.join(", "),
                    call("Ok(crate::joined(out))")
                )
            } else if parallel && ret == UNITS {
                format!(
                    "\n    /// `run` with the results joined into one string of code units and their end offsets.\n    \
                     #[napi(js_name = \"runJoined\")]\n    \
                     pub fn run_joined(&self, {}) -> napi::Result<JoinedUnits> {{\n        {}\n    }}\n",
                    params.join(", "),
                    call("Ok(crate::joined_units(out))")
                )
            } else {
                String::new()
            },
        );
        if let Some(rank) = rank_for(&s, &names) {
            let from = out.len();
            let order_ty = if wasm {
                "Vec<u32>"
            } else {
                "napi::bindgen_prelude::Uint32Array"
            };
            let order_expr = if wasm {
                "order"
            } else {
                "napi::bindgen_prelude::Uint32Array::new(order)"
            };
            let sep = if params.is_empty() { "" } else { ", " };
            // A port parameter called `min` is in `rank`'s own parameter list: the threshold must
            // not be declared beside it.
            let min = local("min", &names);
            let _ = write!(
                out,
                "\n    /// Indexes of the items whose result is at least `min`, highest result first.\n    #[{attr}]\n    \
                 pub fn rank(&self, {}{sep}{min}: f64) -> {} {{\n        {}\n    }}\n",
                params.join(", "),
                res.replace("{T}", order_ty),
                call(&format!("{rank}\n        Ok({order_expr})"))
            );
            use_custom_rank(&mut out, from, &s, &names);
        }
        out.push_str("}\n");
    }
    Ok(out)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Items {
    Strings,
    Numbers,
    Other,
}

/// A napi batch whose values cross in bulk instead of one JS value per item.
pub(crate) struct FastBatch {
    class: String,
    items: Items,
    strings_out: bool,
    /// Results of code units (`Vec<u16>`), joined the same way.
    units_out: bool,
}

/// The napi batches whose items or results cross in bulk. One JS value per item costs more than
/// the work of a small function, so `index.cjs` joins string items into one string, packs number
/// items into a `Float64Array`, and splits joined string results with `slice`.
pub(crate) fn fast_batches(m: &Manifest, api: &PortApi) -> Vec<FastBatch> {
    if m.kind != Kind::Napi {
        return Vec::new();
    }
    m.batches
        .iter()
        .filter_map(|b| spec(b, api).ok())
        .map(|s| FastBatch {
            class: s.class.clone(),
            items: match s.item_ty.as_str() {
                "String" => Items::Strings,
                "f64" => Items::Numbers,
                _ => Items::Other,
            },
            strings_out: s.f.ret.trim() == "String",
            units_out: s.f.ret.trim() == UNITS,
        })
        .filter(|b| b.items != Items::Other || b.strings_out || b.units_out)
        .collect()
}

/// Batch classes whose `run` and `rank` take structured parameters, with their positions: JS
/// encodes those as a plain call does, and the class reads them back.
fn json_params(m: &Manifest, api: &PortApi) -> Vec<(String, Vec<usize>)> {
    if !matches!(m.kind, Kind::Napi | Kind::Wasm) {
        return Vec::new();
    }
    m.batches
        .iter()
        .filter_map(|b| spec(b, api).ok())
        .filter_map(|s| {
            let positions: Vec<usize> = fixed(&s)
                .iter()
                .enumerate()
                .filter(|(_, (_, t))| as_json(t))
                .map(|(i, _)| i)
                .collect();
            (!positions.is_empty()).then(|| (s.class.clone(), positions))
        })
        .collect()
}

const JOINED_OUT_RS: &str = r#"
/// Strings joined into one, with the UTF-16 end offset of each (what JS `slice` takes).
#[napi(object)]
pub struct JoinedStrings {
    pub text: String,
    pub ends: napi::bindgen_prelude::Uint32Array,
}

fn joined(out: Vec<String>) -> JoinedStrings {
    let mut text = String::with_capacity(out.iter().map(String::len).sum());
    let mut ends = Vec::with_capacity(out.len());
    let mut at = 0u32;
    for s in &out {
        text.push_str(s);
        let units = if s.is_ascii() { s.len() } else { s.encode_utf16().count() };
        at = at.saturating_add(u32::try_from(units).unwrap_or(u32::MAX));
        ends.push(at);
    }
    JoinedStrings {
        text,
        ends: napi::bindgen_prelude::Uint32Array::new(ends),
    }
}

"#;

const JOINED_UNITS_RS: &str = r#"
/// Code-unit strings joined into one JS string (lone surrogates kept), with the end offset of each.
#[napi(object)]
pub struct JoinedUnits {
    pub text: napi::bindgen_prelude::Utf16String,
    pub ends: napi::bindgen_prelude::Uint32Array,
}

fn joined_units(out: Vec<Vec<u16>>) -> JoinedUnits {
    let mut text = Vec::with_capacity(out.iter().map(Vec::len).sum());
    let mut ends = Vec::with_capacity(out.len());
    for s in &out {
        text.extend_from_slice(s);
        ends.push(u32::try_from(text.len()).unwrap_or(u32::MAX));
    }
    JoinedUnits {
        text: napi::bindgen_prelude::Utf16String::from(text),
        ends: napi::bindgen_prelude::Uint32Array::new(ends),
    }
}

"#;

const JOINED_IN_RS: &str = r#"
/// Splits `text` at UTF-16 end offsets. A lone surrogate arrived as U+FFFD, one unit as before.
fn split_joined(text: &str, ends: &[u32]) -> Vec<String> {
    let ascii = text.is_ascii()
        && ends.last().is_none_or(|&e| e as usize == text.len())
        && ends.windows(2).all(|w| w[0] <= w[1]);
    let mut out = Vec::with_capacity(ends.len());
    if ascii {
        let mut from = 0;
        for &e in ends {
            out.push(text[from..e as usize].to_string());
            from = e as usize;
        }
        return out;
    }
    let mut chars = text.chars();
    let mut unit = 0usize;
    for &e in ends {
        let mut s = String::new();
        while unit < e as usize {
            let Some(c) = chars.next() else { break };
            unit += c.len_utf16();
            s.push(c);
        }
        out.push(s);
    }
    out
}
"#;

/// The `index.cjs` part that sends and receives the values of [`fast_batches`] in bulk, and
/// encodes the structured parameters of every batch's `run` and `rank`.
pub fn index_cjs(m: &Manifest, api: &PortApi) -> String {
    let mut out = String::new();
    let json = json_params(m, api);
    if !json.is_empty() {
        out.push_str(ENCODE_PARAMS_CJS);
        for (class, positions) in &json {
            let list: Vec<String> = positions.iter().map(usize::to_string).collect();
            let _ = writeln!(out, "encodeParams('{class}', [{}])", list.join(", "));
        }
    }
    out.push_str(&fast_cjs(m, api));
    // After `splitResults`, which replaces `run`, so a refusal names the method that was called.
    let strings = string_params(m, api);
    if !strings.is_empty() {
        out.push_str(CHECK_STRINGS_CJS);
        for (class, positions) in &strings {
            let list: Vec<String> = positions.iter().map(usize::to_string).collect();
            let _ = writeln!(out, "checkStrings('{class}', [{}])", list.join(", "));
        }
    }
    out
}

/// For each batch class, the positions of the `run` and `rank` parameters a Rust `String` holds
/// (`String`, `&str`, `Option<String>`, `Vec<String>`): napi and wasm-bindgen put U+FFFD in place
/// of a lone surrogate there without a word, where a plain call refuses it
/// (`codegen::string_params`).
fn string_params(m: &Manifest, api: &PortApi) -> Vec<(String, Vec<usize>)> {
    if !matches!(m.kind, Kind::Napi | Kind::Wasm) {
        return Vec::new();
    }
    m.batches
        .iter()
        .filter_map(|b| spec(b, api).ok())
        .filter_map(|s| {
            let positions: Vec<usize> = fixed(&s)
                .iter()
                .enumerate()
                .filter(|(_, (_, t))| {
                    let t: String = t.chars().filter(|c| !c.is_whitespace()).collect();
                    matches!(t.as_str(), "String" | "Option<String>" | "Vec<String>")
                })
                .map(|(i, _)| i)
                .collect();
            (!positions.is_empty()).then(|| (s.class.clone(), positions))
        })
        .collect()
}

const CHECK_STRINGS_CJS: &str = r#"
// A batch's string parameters refuse a lone surrogate, as a plain call's do.
const checkStrings = (name, positions) => {
  const lone = v => typeof v === 'string' ? !v.isWellFormed() : Array.isArray(v) && v.some(lone)
  const proto = native[name].prototype
  for (const method of ['run', 'runJoined', 'rank']) {
    const f = proto[method]
    if (typeof f !== 'function') continue
    Object.defineProperty(proto, method, {
      value: function (...a) {
        for (const i of positions) {
          if (lone(a[i])) throw new TypeError(`${name}.${method}: argument ${i + 1} has a lone surrogate, which a Rust String cannot hold`)
        }
        return f.apply(this, a)
      },
      writable: true,
      configurable: true,
    })
  }
}
"#;

const ENCODE_PARAMS_CJS: &str = r#"
// A batch's structured parameters cross as JSON text, as they do in a plain call.
const encodeParams = (name, positions) => {
  const proto = native[name].prototype
  for (const method of ['run', 'runJoined', 'rank']) {
    const f = proto[method]
    if (typeof f !== 'function') continue
    Object.defineProperty(proto, method, {
      value: function (...a) {
        for (const i of positions) a[i] = encode(a[i])
        return f.apply(this, a)
      },
      writable: true,
      configurable: true,
    })
  }
}
"#;

fn fast_cjs(m: &Manifest, api: &PortApi) -> String {
    let batches = fast_batches(m, api);
    if batches.is_empty() {
        return String::new();
    }
    let list = |pick: &dyn Fn(&FastBatch) -> bool| -> String {
        batches
            .iter()
            .filter(|b| pick(b))
            .map(|b| format!("'{}'", b.class))
            .collect::<Vec<_>>()
            .join(", ")
    };
    format!(
        "{JOINED_CJS}for (const name of [{}]) joinItems(name)\n\
         for (const name of [{}]) packNumbers(name)\n\
         for (const name of [{}]) splitResults(name)\n",
        list(&|b| b.items == Items::Strings),
        list(&|b| b.items == Items::Numbers),
        list(&|b| b.strings_out || b.units_out)
    )
}

const JOINED_CJS: &str = r#"
// Batches: strings cross as one joined string and the UTF-16 end offset of each, numbers as one
// Float64Array, which costs far less than one JS value per item. `new Batch(items)` and
// `batch.run()` keep their shape.
const joinItems = name => {
  const Native = native[name]
  const Batch = { [name]: function (items) {
    if (!Array.isArray(items)) throw new TypeError(`${name}: items must be an array of strings`)
    const ends = new Uint32Array(items.length)
    let at = 0
    for (let i = 0; i < items.length; i++) {
      if (typeof items[i] !== 'string') throw new TypeError(`${name}: items must be an array of strings`)
      if (!items[i].isWellFormed()) throw new TypeError(`${name}: item ${i} has a lone surrogate, which a Rust String cannot hold`)
      ends[i] = at += items[i].length
    }
    return Native.fromJoined(items.join(''), ends)
  } }[name]
  Batch.prototype = Native.prototype
  Batch.fromJoined = Native.fromJoined
  module.exports[name] = Batch
}
const packNumbers = name => {
  const Native = native[name]
  const Batch = { [name]: function (items) {
    if (!Array.isArray(items)) throw new TypeError(`${name}: items must be an array of numbers`)
    const packed = new Float64Array(items.length)
    for (let i = 0; i < items.length; i++) {
      if (typeof items[i] !== 'number') throw new TypeError(`${name}: items must be an array of numbers`)
      packed[i] = items[i]
    }
    return Native.fromFloat64(packed)
  } }[name]
  Batch.prototype = Native.prototype
  Batch.fromFloat64 = Native.fromFloat64
  module.exports[name] = Batch
}
const splitResults = name => {
  Object.defineProperty(native[name].prototype, 'run', {
    value: function (...a) {
      const { text, ends } = this.runJoined(...a)
      const out = new Array(ends.length)
      for (let i = 0, from = 0; i < ends.length; from = ends[i++]) out[i] = text.slice(from, ends[i])
      return out
    },
    writable: true,
    configurable: true,
  })
}
"#;

/// Batch classes for a PyO3 `lib.rs`, and the names to register.
pub fn py_rs(m: &Manifest, api: &PortApi) -> Result<(String, Vec<String>), String> {
    let mut out = String::new();
    let mut classes = Vec::new();
    for b in &m.batches {
        let s = spec(b, api)?;
        let ret = s.f.ret.trim();
        if let Some(why) = result_refused(ret, "a Python extension") {
            return Err(why);
        }
        if !s.custom {
            out.push_str(&default_index(&s, true));
        }
        let fixed = fixed(&s);
        let params: Vec<String> = fixed.iter().map(|(n, t)| format!("{n}: {t}")).collect();
        let names: Vec<&str> = fixed.iter().map(|(n, _)| n.as_str()).collect();
        let py = local("py", &names);
        let sep = if params.is_empty() { "" } else { ", " };
        let _ = write!(
            out,
            "\n/// `{js}` over many `{param}` values kept in Rust: `run` maps them all in one call, on all\n\
             /// cores, without the GIL; `rank` returns the indexes of results >= `min`, best first.\n\
             #[pyclass(name = \"{class}\")]\npub struct {class} {{\n    inner: {index},\n}}\n\n#[pymethods]\nimpl {class} {{\n    \
             #[new]\n    fn new(items: Vec<{item}>) -> Self {{\n        Self {{ inner: {index}::new(items) }}\n    }}\n\n    \
             /// The result for every item, in order.\n    fn run(&self, {py}: Python<'_>{sep}{params}) -> PyResult<Vec<{ret}>> {{\n        \
             {py}.detach(|| self.inner.run({names})).map_err(crate::error)\n    }}\n",
            js = s.f.js_name,
            param = b.param,
            class = s.class,
            index = s.index,
            item = s.item_ty,
            params = params.join(", "),
            names = names.join(", "),
        );
        if let Some(rank) = rank_for(&s, &names) {
            let from = out.len();
            let min = local("min", &names);
            let _ = write!(
                out,
                "\n    /// Indexes of the items whose result is at least `min`, highest result first.\n    \
                 fn rank(&self, {py}: Python<'_>{sep}{params}, {min}: f64) -> PyResult<Vec<u32>> {{\n        \
                 let out = {py}.detach(|| self.inner.run({names})).map_err(crate::error)?;\n        {rank}\n        Ok(order)\n    }}\n",
                params = params.join(", "),
                names = names.join(", "),
            );
            use_custom_rank(&mut out, from, &s, &names);
        }
        out.push_str("}\n");
        classes.push(s.class);
    }
    Ok((out, classes))
}

/// Whether the crate depends on rayon: every crate with batches. Wasm gets it too, so a
/// `port.rs` index using it builds for both kinds: without threads, rayon runs on the calling
/// thread.
pub fn needs_rayon(m: &Manifest) -> bool {
    !m.batches.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_only_copy_types() {
        for t in ["f64", "Option<i64>", "(f64, bool)", "Option<(u32, char)>"] {
            assert!(is_copy(t), "{t}");
        }
        for t in [
            "String",
            "Option<String>",
            "Vec<f64>",
            "(f64, String)",
            "serde_json::Value",
        ] {
            assert!(!is_copy(t), "{t}");
        }
    }

    #[test]
    fn unknown_names_list_the_choices() {
        let api = crate::codegen::parse_port(
            "pub fn add(a: f64, b: f64) -> f64 {\n    a + b\n}\npub fn neg(x: f64) -> f64 {\n    -x\n}\n",
        );
        let batch = |spec: &str| Batch::parse(spec).unwrap();
        let err = spec(&batch("nope:a"), &api).err().unwrap();
        assert!(err.contains("(functions: add, neg)"), "{err}");
        let err = spec(&batch("add:zz"), &api).err().unwrap();
        assert!(err.contains("(parameters: a, b)"), "{err}");
        for empty in ["add:", ":a", " : ", "add: "] {
            assert_eq!(Batch::parse(empty), None, "{empty:?}");
        }
    }

    #[test]
    fn parses_and_names() {
        let b = Batch::parse("fuzzyScore:text").unwrap();
        assert_eq!(
            b,
            Batch {
                function: "fuzzyScore".into(),
                param: "text".into()
            }
        );
        assert_eq!(pascal("fuzzyScore"), "FuzzyScore");
        assert_eq!(pascal("rgb_to_hsv"), "RgbToHsv");
    }

    fn manifest(batches: Vec<Batch>) -> Manifest {
        Manifest {
            proved: Vec::new(),
            schema: "1".into(),
            root: std::path::PathBuf::from("/tmp"),
            root_written: None,
            unit: "a.ts".into(),
            language: crate::lang::Lang::Ts,
            kind: crate::bridge::Kind::Napi,
            crate_name: "a-rs".into(),
            exports: Vec::new(),
            classes: Vec::new(),
            js_only: Vec::new(),
            batches,
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        }
    }

    #[test]
    fn code_unit_results_are_napi_only_and_structured_params_cross_as_json() {
        let api = crate::codegen::parse_port(
            "pub fn cut(s: String, opts: serde_json::Value) -> Result<Vec<u16>, String> {\n    Ok(Vec::new())\n}\n",
        );
        let mut m = manifest(vec![Batch::parse("cut:s").unwrap()]);
        let js = js_rs(&m, &api).unwrap();
        assert!(
            js.contains("pub fn run_joined(&self, opts: String) -> napi::Result<JoinedUnits>"),
            "{js}"
        );
        assert!(
            js.contains("let opts: serde_json::Value = crate::js::from_json(&opts)?;"),
            "{js}"
        );
        // Each helper only where a batch uses it: no string results here.
        assert!(js.contains("fn joined_units("), "{js}");
        assert!(!js.contains("fn joined("), "{js}");
        // No `rank` for code units, and the doc does not promise one.
        assert!(
            !js.contains("pub fn rank(") && !js.contains("`rank`"),
            "{js}"
        );
        let cjs = index_cjs(&m, &api);
        assert!(cjs.contains("encodeParams('CutBatch', [0])"), "{cjs}");
        assert!(
            cjs.contains("for (const name of ['CutBatch']) splitResults(name)"),
            "{cjs}"
        );
        assert!(cjs.contains("isWellFormed()"), "{cjs}");
        m.kind = Kind::Wasm;
        let err = js_rs(&m, &api).unwrap_err();
        assert!(err.contains("need a napi crate; this one is wasm"), "{err}");
        m.kind = Kind::Pyo3;
        let err = py_rs(&m, &api).unwrap_err();
        assert!(err.contains("need a napi crate"), "{err}");
    }

    /// Review of the Maskito port: a batch's `String` parameters other than the items went through
    /// napi's conversion, which puts U+FFFD in place of a lone surrogate, while a plain call refuses
    /// one with a `TypeError`.
    #[test]
    fn string_parameters_of_a_batch_refuse_a_lone_surrogate() {
        let api = crate::codegen::parse_port(
            "pub fn cut(s: String, sep: String, n: f64, more: Vec<String>) -> String {\n    s\n}\n",
        );
        let m = manifest(vec![Batch::parse("cut:s").unwrap()]);
        let cjs = index_cjs(&m, &api);
        assert!(cjs.contains("checkStrings('CutBatch', [0, 2])"), "{cjs}");
        // The generated runtime, run over a stand-in for the native class.
        let script = format!(
            "const native = {{ CutBatch: class {{ constructor (items) {{ this.items = items }} \
             run (sep, n, more) {{ return this.items.map(s => s + sep + more.join('')) }} \
             runJoined (sep, n, more) {{ const t = this.items.map(s => s + sep + more.join('')); \
             return {{ text: t.join(''), ends: t.map((_, i) => t.slice(0, i + 1).join('').length) }} }} \
             static fromJoined (text, ends) {{ return new native.CutBatch([text]) }} }} }}\n\
             const module = {{ exports: {{}} }}\n{cjs}\n\
             const b = new native.CutBatch(['a'])\n\
             const said = f => {{ try {{ return JSON.stringify(f()) }} catch (e) {{ return `${{e.constructor.name}}: ${{e.message}}` }} }}\n\
             console.log(said(() => b.run('\\ud83d', 1, [])))\n\
             console.log(said(() => b.run('-', 1, ['x', '\\udc00'])))\n\
             console.log(said(() => b.run('\\ud83d\\ude00', 1, ['x'])))\n"
        );
        let Ok(out) = std::process::Command::new("node")
            .args(["-e", &script])
            .output()
        else {
            return;
        };
        let said = String::from_utf8_lossy(&out.stdout);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let lines: Vec<&str> = said.lines().collect();
        assert_eq!(
            lines,
            [
                "TypeError: CutBatch.run: argument 1 has a lone surrogate, which a Rust String cannot hold",
                "TypeError: CutBatch.run: argument 3 has a lone surrogate, which a Rust String cannot hold",
                "[\"a\u{1F600}x\"]",
            ],
            "{said}"
        );
    }

    /// Review of the Maskito port: a batch read every structured parameter with `from_json`,
    /// where a plain call reads a typed one with `from_plain_json`: `undefined` for an
    /// `Option<Opts>` whose fields are all optional became `Some(Opts { .. })` in a batch and
    /// `None` in a plain call, and an `$object` escape failed to read in a batch only.
    #[test]
    fn a_batch_reads_structured_parameters_as_a_plain_call_does() {
        // A port that never names `serde_json::Value` reads typed parameters with
        // `from_plain_json`; one that does reads every structured parameter with `from_json`.
        for (port, helper) in [
            (
                "pub struct Opts {\n    pub sep: Option<String>,\n}\n\
                 /// Port of `cut`\n\
                 pub fn cut(s: String, opts: Option<Opts>) -> String {\n    s\n}\n",
                "from_plain_json",
            ),
            (
                "/// Port of `cut`\n\
                 pub fn cut(s: String, opts: serde_json::Value) -> String {\n    s\n}\n",
                "from_json",
            ),
        ] {
            let api = crate::codegen::parse_port(port);
            let mut m = manifest(vec![Batch::parse("cut:s").unwrap()]);
            for kind in [Kind::Napi, Kind::Wasm] {
                m.kind = kind;
                let js = js_rs(&m, &api).unwrap();
                let plain = crate::codegen::body(
                    &api,
                    &api.functions[0],
                    "crate::port::cut",
                    kind,
                    false,
                    false,
                );
                let call = format!("crate::js::{helper}(&opts)");
                assert!(plain.contains(&call), "{kind:?} plain call: {plain}");
                assert!(
                    js.contains(&call),
                    "{kind:?} batch reads opts otherwise: {js}"
                );
            }
        }
    }

    #[test]
    fn rank_threshold_avoids_a_port_parameter_called_min() {
        let api = crate::codegen::parse_port(
            "pub fn clamp(v: i64, min: i64) -> f64 {\n    v.max(min) as f64\n}\n\
             pub fn scale(v: i64, by: i64) -> f64 {\n    (v * by) as f64\n}\n",
        );
        let m = manifest(vec![
            Batch::parse("clamp:v").unwrap(),
            Batch::parse("scale:v").unwrap(),
        ]);
        let js = js_rs(&m, &api).unwrap();
        // The port's own `min` is in `rank`'s parameter list: the threshold is renamed, once.
        assert!(
            js.contains("pub fn rank(&self, min: i64, min_: f64)"),
            "{js}"
        );
        // One `min_` for the port that declares `min`, one `min` for the one that does not.
        assert_eq!(js.matches(">= min_)").count(), 1, "{js}");
        // A port that does not declare `min` keeps the name it always had.
        assert!(js.contains("pub fn rank(&self, by: i64, min: f64)"), "{js}");
        assert_eq!(js.matches(">= min)").count(), 1, "{js}");

        let py = py_rs(&m, &api).unwrap().0;
        assert!(
            py.contains("fn rank(&self, py: Python<'_>, min: i64, min_: f64)"),
            "{py}"
        );
        assert!(
            py.contains("fn rank(&self, py: Python<'_>, by: i64, min: f64)"),
            "{py}"
        );

        // A custom index's `rank` is called with the same free name.
        let mut s = spec(&Batch::parse("clamp:v").unwrap(), &api).unwrap();
        s.custom_rank = true;
        let mut out = "x.run(min)".to_string();
        use_custom_rank(&mut out, 0, &s, &["min"]);
        assert_eq!(out, "x.rank(min, min_)");
    }

    #[test]
    fn js_and_py_batch_wrappers_avoid_runtime_and_token_param_collisions() {
        let api = crate::codegen::parse_port(
            "pub fn fmt_item(text: String, run: String, joined: String, py: i64, error: f64) -> String {\n    format!(\"{text}:{run}:{joined}:{py}:{error}\")\n}\n\
             pub fn score(text: String, run: f64, py: i64, error: f64) -> f64 {\n    run + py as f64 + error + text.len() as f64\n}\n\
             pub fn plain(text: String, factor: f64) -> f64 {\n    factor + text.len() as f64\n}\n",
        );
        let m = manifest(vec![
            Batch::parse("fmtItem:text").unwrap(),
            Batch::parse("score:text").unwrap(),
            Batch::parse("plain:text").unwrap(),
        ]);

        let js = js_rs(&m, &api).unwrap();
        assert!(
            js.contains("let out = crate::run(|| self.inner.run(run, joined, py, error))?;\n"),
            "Napi batch wrapper must call crate::run when a parameter is named `run`:\n{js}"
        );
        assert!(
            js.contains("let out = crate::run(|| self.inner.run(factor))?;\n"),
            "{js}"
        );
        assert!(js.contains("Ok(crate::joined(out))"), "{js}");
        assert!(!js.contains("let out = run(||"), "{js}");

        let py = py_rs(&m, &api).unwrap().0;
        assert!(
            py.contains(
                "fn run(&self, py_: Python<'_>, run: String, joined: String, py: i64, error: f64)"
            ),
            "{py}"
        );
        assert!(
            py.contains(
                "py_.detach(|| self.inner.run(run, joined, py, error)).map_err(crate::error)"
            ),
            "{py}"
        );
        assert!(
            py.contains("fn rank(&self, py_: Python<'_>, run: f64, py: i64, error: f64, min: f64)"),
            "{py}"
        );
        assert!(
            py.contains("py_.detach(|| self.inner.run(run, py, error)).map_err(crate::error)?"),
            "{py}"
        );
        // Non-colliding batch keeps ordinary `py`.
        assert!(
            py.contains("fn run(&self, py: Python<'_>, factor: f64)"),
            "{py}"
        );
        assert!(
            py.contains("fn rank(&self, py: Python<'_>, factor: f64, min: f64)"),
            "{py}"
        );
        assert!(!py.contains(".map_err(error)"), "{py}");
    }

    #[test]
    fn default_index_closure_avoids_a_fixed_parameter_called_item() {
        let api = crate::codegen::parse_port(
            "pub fn tag(text: String, item: i64) -> String {\n    format!(\"{text}:{item}\")\n}\n\
             pub fn echo(item: String, count: i64) -> String {\n    format!(\"{item}:{count}\")\n}\n",
        );
        let s_collision = spec(&Batch::parse("tag:text").unwrap(), &api).unwrap();
        let idx_collision = default_index(&s_collision, false);
        assert!(
            idx_collision.contains("map(|item_| Ok::<_, String>(port::tag(item_.clone(), item)))"),
            "{idx_collision}"
        );

        let s_batched_item = spec(&Batch::parse("echo:item").unwrap(), &api).unwrap();
        let idx_batched_item = default_index(&s_batched_item, false);
        assert!(
            idx_batched_item
                .contains("map(|item| Ok::<_, String>(port::echo(item.clone(), count)))"),
            "{idx_batched_item}"
        );
    }

    #[test]
    fn dollar_named_exports_get_valid_batch_type_names() {
        assert_eq!(pascal("$price"), "Price");
        assert_eq!(pascal("foo$bar"), "FooBar");
        assert_eq!(pascal("1price"), "_1price");
        let api = crate::codegen::parse_port(
            "/// Port of `$price`\npub fn _price(text: String, rate: f64) -> f64 {\n    rate + text.len() as f64\n}\n",
        );
        assert_eq!(api.functions[0].js_name, "$price");
        let m = manifest(vec![Batch::parse("$price:text").unwrap()]);
        let js = js_rs(&m, &api).unwrap();
        assert!(js.contains("pub struct PriceBatch"), "{js}");
        assert!(!js.contains("$priceBatch"), "{js}");
        let py = py_rs(&m, &api).unwrap().0;
        assert!(py.contains("pub struct PriceBatch"), "{py}");
        assert!(!py.contains("$priceBatch"), "{py}");
    }

    #[test]
    fn batch_function_keeps_trailing_batch_in_index_doc() {
        let api = crate::codegen::parse_port(
            "pub fn run_batch(text: String) -> f64 {\n    text.len() as f64\n}\n",
        );
        let m = manifest(vec![Batch::parse("runBatch:text").unwrap()]);
        let js = js_rs(&m, &api).unwrap();
        assert!(js.contains("RunBatchIndex"), "{js}");
    }
}
