//! Batch classes for Ruby (magnus), Go (cgo) and Java (JNI): the same `run` and `rank` as the
//! TS and Python batches in `codegen_batch`, over items kept in Rust and run on all cores.

use std::fmt::Write as _;

use crate::bridge::Manifest;
use crate::codegen::PortApi;
use crate::codegen_batch::{
    Batch, default_index, fixed, local, rank_for, ranked, result_refused, spec_with,
    use_custom_rank,
};
use crate::ts::exports::ExportedFn;

/// The export a batch belongs to.
fn export<'m>(m: &'m Manifest, b: &Batch) -> Result<&'m ExportedFn, String> {
    m.exports
        .iter()
        .find(|e| e.name == b.function)
        .ok_or_else(|| format!("`{}` is not an export of the unit", b.function))
}

fn is_value(t: &str) -> bool {
    matches!(t.trim(), "Value" | "serde_json::Value")
}

// ---- Ruby ------------------------------------------------------------------------------------

/// Splits a Ruby parameter list at its top-level commas.
fn split_params(sig: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for c in sig.chars() {
        match (quote, escaped, c) {
            (Some(_), true, _) => escaped = false,
            (Some(_), false, '\\') => escaped = true,
            (Some(q), false, ch) if ch == q => quote = None,
            (Some(_), false, _) => {}
            (None, _, '"' | '\'') => quote = Some(c),
            (None, _, '(' | '[' | '{') => depth += 1,
            (None, _, ')' | ']' | '}') => depth -= 1,
            (None, _, ',') if depth == 0 => {
                out.push(String::new());
                continue;
            }
            _ => {}
        }
        if let Some(last) = out.last_mut() {
            last.push(c);
        }
    }
    out.into_iter()
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty())
        .collect()
}

/// The name a Ruby parameter declares: `sep = "-"` is `sep`, `max: nil` is `max`.
fn param_name(p: &str) -> &str {
    let p = p.trim_start_matches(['*', '&']);
    let end = p
        .find(|c: char| !(c.is_alphanumeric() || c == '_'))
        .unwrap_or(p.len());
    &p[..end]
}

/// Batch classes for the magnus extension: `(Rust code, init lines)`.
pub fn ruby_rs(m: &Manifest, api: &PortApi) -> Result<(String, String), String> {
    let mut code = String::new();
    let mut init = String::new();
    for b in &m.batches {
        let s = spec_with(b, api, true)?;
        if let Some(why) = result_refused(s.f.ret.trim(), "a Ruby extension") {
            return Err(why);
        }
        if !s.custom {
            code.push_str(&default_index(&s, true));
        }
        let fixed = fixed(&s);
        let item_value = is_value(&s.item_ty);
        let ret = s.f.ret.trim();
        let ret_value = is_value(ret);
        let params: Vec<String> = fixed
            .iter()
            .map(|(n, t)| {
                if is_value(t) {
                    format!("{n}: magnus::Value")
                } else {
                    format!("{n}: {t}")
                }
            })
            .collect();
        let names: Vec<&str> = fixed.iter().map(|(n, _)| n.as_str()).collect();
        // `run` receives the port's own parameters beside magnus's `ruby` and `rb_self`: a port
        // parameter called `ruby` must not be declared twice.
        let ruby = local("ruby", &names);
        let this = local("rb_self", &names);
        let mut convert = String::new();
        for (n, t) in fixed.iter().filter(|(_, t)| is_value(t)) {
            let _ = writeln!(
                convert,
                "        let {n}: {t} = rbconv::arg({n}).map_err(|m| crate::error({ruby}, m))?;"
            );
        }
        let sep = if params.is_empty() { "" } else { ", " };
        let (items_param, items_convert) = if item_value {
            (
                "items: magnus::RArray".to_string(),
                "        let items = (0..items.len())\n            \
                 .map(|i| rbconv::from_rb(items.entry(isize::try_from(i).unwrap_or(isize::MAX)).map_err(|e| e.to_string())?))\n            \
                 .collect::<Result<Vec<_>, _>>()\n            .map_err(|m| crate::error(ruby, m))?;\n"
                    .to_string(),
            )
        } else {
            (format!("items: Vec<{}>", s.item_ty), String::new())
        };
        let (run_ret, run_tail) = if ret_value {
            (
                "magnus::RArray".to_string(),
                format!(
                    "\n            .and_then(|out| {{\n                let array = {ruby}.ary_new_capa(out.len());\n                \
                     for v in &out {{\n                    array.push(rbconv::to_rb({ruby}, v)?)?;\n                }}\n                Ok(array)\n            }})"
                ),
            )
        } else {
            (format!("Vec<{ret}>"), String::new())
        };
        let _ = write!(
            code,
            "\n/// `{js}` over many `{param}` values kept in Rust: `run` maps them all in one call, on\n\
             /// all cores; `rank` returns the indexes of results >= `min`, best first.\n\
             #[magnus::wrap(class = \"RustAnythingNative{camel}::{class}\", free_immediately, size)]\n\
             pub struct {class} {{\n    inner: {index},\n}}\n\n\
             impl {class} {{\n    \
             fn new(ruby: &Ruby, {items_param}) -> Result<Self, Error> {{\n{items_convert}        \
             crate::guard(ruby, || Ok(Self {{ inner: {index}::new(items) }}))\n    }}\n\n    \
             fn run({ruby}: &Ruby, {this}: &Self{sep}{params}) -> Result<{run_ret}, Error> {{\n{convert}        \
             crate::guard({ruby}, || {this}.inner.run({names})){run_tail}\n    }}\n",
            js = s.f.js_name,
            param = b.param,
            camel = crate::codegen_ruby::camel(&m.lib_name()),
            class = s.class,
            index = s.index,
            params = params.join(", "),
            names = names.join(", "),
            ruby = ruby,
            this = this,
        );
        let n = fixed.len();
        let _ = write!(
            init,
            "    let class = native.define_class(\"{class}\", ruby.class_object())?;\n    \
             class.define_singleton_method(\"new\", function!({class}::new, 1))?;\n    \
             class.define_method(\"run\", method!({class}::run, {n}))?;\n",
            class = s.class,
        );
        if let Some(rank) = rank_for(&s, &names) {
            let from = code.len();
            let min = local("min", &names);
            let _ = write!(
                code,
                "\n    fn rank({ruby}: &Ruby, {this}: &Self{sep}{params}, {min}: f64) -> Result<Vec<u32>, Error> {{\n{convert}        \
                 let out = crate::guard({ruby}, || {this}.inner.run({names}))?;\n        {rank}\n        Ok(order)\n    }}\n",
                params = params.join(", "),
                names = names.join(", "),
                ruby = ruby,
                this = this,
            );
            use_custom_rank(&mut code, from, &s, &names);
            let _ = writeln!(
                init,
                "    class.define_method(\"rank\", method!({}::rank, {}))?;",
                s.class,
                n + 1
            );
        }
        code.push_str("}\n");
    }
    Ok((code, init))
}

/// Ruby classes in the original modules: `Textkit::SlugifyBatch.new(texts)`, then `run` and
/// `rank` with the original's other parameters, defaults and keywords included.
pub fn ruby_wrapper(m: &Manifest, api: &PortApi) -> Result<String, String> {
    let lib = m.lib_name();
    let mut out = String::new();
    for b in &m.batches {
        let s = spec_with(b, api, true)?;
        let e = export(m, b)?;
        let (recv, _) = crate::lang::ruby::receiver(e);
        let item = e
            .params
            .get(s.item)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| b.param.clone());
        let rest: Vec<String> = split_params(&crate::lang::ruby::signature(e))
            .into_iter()
            .filter(|p| param_name(p) != item)
            .collect();
        let args: Vec<&str> = e
            .params
            .iter()
            .filter(|p| p.name != item)
            .map(|p| p.name.as_str())
            .collect();
        let native = format!(
            "RustAnythingNative{}::{}",
            crate::codegen_ruby::camel(&lib),
            s.class
        );
        let rank = if ranked(s.f.ret.trim()) {
            // The port's own parameters are `rank`'s parameter list too: its threshold must not
            // take one of their names.
            let names: Vec<&str> = rest.iter().map(|p| param_name(p)).collect();
            let min = local("min", &names);
            let mut rank_sig = rest.clone();
            rank_sig.push(format!("{min}: 0"));
            let mut rank_args: Vec<&str> = args.clone();
            rank_args.push(&min);
            format!(
                "\n\n  # Indexes of the items whose result is at least `min`, highest result first.\n  \
                 def rank({})\n    @native.rank({})\n  end",
                rank_sig.join(", "),
                rank_args.join(", ")
            )
        } else {
            String::new()
        };
        let class = format!(
            "# `{name}` over many `{item}` values kept in Rust: built once, then each `run` maps them all\n\
             # in one call, on all cores.\n\
             class {class}\n  def initialize({item}s)\n    @native = {native}.new({item}s.to_a)\n  end\n\n  \
             # The result for every item, in order.\n  def run({sig})\n    @native.run({args})\n  end{rank}\nend",
            name = e.name,
            class = s.class,
            sig = rest.join(", "),
            args = args.join(", "),
        );
        let parts: Vec<&str> = recv.split("::").filter(|p| *p != "Object").collect();
        let scope = parts.join("::");
        let mut code = if scope.is_empty() {
            String::new()
        } else {
            crate::codegen_ruby::reopen(&scope)
        };
        let class = if scope.is_empty() {
            class
        } else {
            class.replacen(
                &format!("class {}\n", s.class),
                &format!("class {scope}::{}\n", s.class),
                1,
            )
        };
        for line in class.lines() {
            code.push_str(line);
            code.push('\n');
        }
        let _ = write!(out, "\n{code}");
    }
    Ok(out)
}

// ---- Go --------------------------------------------------------------------------------------

/// A Go batch: the export, its spec, and the Go types of the item, the other parameters and the
/// result.
struct GoBatch<'a> {
    e: &'a ExportedFn,
    s: crate::codegen_batch::Spec<'a>,
    item: crate::codegen_go::Typed,
    /// `(name, Go type, typed)` of the other parameters, in order.
    fixed: Vec<(String, String, crate::codegen_go::Typed)>,
    result: String,
    result_c: &'static str,
    fallible: bool,
}

fn go_batches<'a>(m: &'a Manifest, api: &'a PortApi) -> Result<Vec<GoBatch<'a>>, String> {
    use crate::codegen_go::typed_type;
    let mut out = Vec::new();
    for b in &m.batches {
        let s = spec_with(b, api, false)?;
        if let Some(why) = result_refused(s.f.ret.trim(), "a Go module") {
            return Err(why);
        }
        let e = export(m, b)?;
        let typed = |p: &crate::ts::exports::Param| {
            let go = p.native_type.clone().unwrap_or_default();
            match typed_type(&go) {
                Some(t) => Ok((go, t)),
                None => Err(format!(
                    "Go batches take numbers, booleans and strings; `{}` is `{go}`",
                    p.name
                )),
            }
        };
        let (_, item) = typed(
            e.params
                .get(s.item)
                .ok_or("parameter count differs from port.rs")?,
        )?;
        let mut fixed = Vec::new();
        for (i, p) in e.params.iter().enumerate().filter(|(i, _)| *i != s.item) {
            let (go, t) = typed(p)?;
            let rust = &s.f.params[i].0;
            fixed.push((rust.clone(), go, t));
        }
        let (results, fallible) = crate::codegen_go::results(e);
        let [result] = results.as_slice() else {
            return Err(format!("`{}` must return one value to batch", e.name));
        };
        let t = typed_type(result).ok_or_else(|| {
            format!(
                "Go batches return numbers, booleans or strings; `{}` returns `{result}`",
                e.name
            )
        })?;
        out.push(GoBatch {
            e,
            s,
            item,
            fixed,
            result: result.clone(),
            result_c: t.c,
            fallible,
        });
    }
    Ok(out)
}

/// The C parameters of the items, as declared and as Rust takes them.
fn go_item_params(item_c: &str) -> (&'static str, &'static str) {
    match item_c {
        "string" => (
            "const uint8_t *bytes, size_t bytes_len, const size_t *lens, size_t count",
            "bytes: *const u8, bytes_len: usize, lens: *const usize, count: usize",
        ),
        "int64_t" => (
            "const int64_t *items, size_t count",
            "items: *const i64, count: usize",
        ),
        "double" => (
            "const double *items, size_t count",
            "items: *const f64, count: usize",
        ),
        _ => (
            "const bool *items, size_t count",
            "items: *const bool, count: usize",
        ),
    }
}

/// The other parameters in C and Rust; strings as bytes and length.
fn go_fixed_params(
    fixed: &[(String, String, crate::codegen_go::Typed)],
) -> (Vec<String>, Vec<String>, String) {
    let (mut c, mut rust, mut convert) = (Vec::new(), Vec::new(), String::new());
    for (n, _, t) in fixed {
        if t.c == "string" {
            c.push(format!("const uint8_t *{n}_ptr, size_t {n}_len"));
            rust.push(format!("{n}_ptr: *const u8, {n}_len: usize"));
            let _ = writeln!(
                convert,
                "    // SAFETY: Go passes the string's bytes and length.\n    let {n} = unsafe {{ crate::go_str({n}_ptr, {n}_len) }};"
            );
        } else {
            c.push(format!("{} {n}", t.c));
            rust.push(format!("{n}: {}", t.rust));
        }
    }
    (c, rust, convert)
}

/// The results' C out-parameters: Go-owned for numbers and booleans; for strings, the results
/// stay in Rust until Go has a buffer of their total size (`rust_anything_b_take_strings`).
fn go_out_params(result_c: &str, l: &GoLocals) -> (String, String) {
    match result_c {
        "string" => (
            format!("void **{}, size_t *{}", l.res, l.total),
            format!("{}: *mut *mut Vec<String>, {}: *mut usize", l.res, l.total),
        ),
        "int64_t" => (
            format!("int64_t *{}, size_t {}", l.out, l.cap),
            format!("{}: *mut i64, {}: usize", l.out, l.cap),
        ),
        "double" => (
            format!("double *{}, size_t {}", l.out, l.cap),
            format!("{}: *mut f64, {}: usize", l.out, l.cap),
        ),
        _ => (
            format!("bool *{}, size_t {}", l.out, l.cap),
            format!("{}: *mut bool, {}: usize", l.out, l.cap),
        ),
    }
}

/// The names the exported `run` and `rank` bind, in Rust and in C: the handle, the error slot, the
/// results' out-parameters. None repeats one of the port's own parameters, which arrive in the same
/// list.
struct GoLocals {
    h: String,
    index: String,
    err: String,
    res: String,
    total: String,
    out: String,
    cap: String,
    order_out: String,
    n: String,
}

impl GoLocals {
    fn new(names: &[&str]) -> Self {
        Self {
            h: local("h", names),
            index: local("index", names),
            err: local("err", names),
            res: local("res", names),
            total: local("total", names),
            out: local("out", names),
            cap: local("cap", names),
            order_out: local("order_out", names),
            n: local("n", names),
        }
    }
}

/// C prototypes of the batch functions, for the cgo preamble.
pub fn go_prototypes(m: &Manifest, api: &PortApi) -> String {
    let Ok(batches) = go_batches(m, api) else {
        return String::new();
    };
    let mut out = String::new();
    if !batches.is_empty() {
        out.push_str(
            "void rust_anything_b_take_strings(void *res, uint8_t *buf, size_t len, size_t *lens, size_t cap);\n",
        );
    }
    for g in &batches {
        let name = &g.e.name;
        let (items, _) = go_item_params(g.item.c);
        let (fixed, _, _) = go_fixed_params(&g.fixed);
        let pre: String = fixed.iter().map(|p| format!(", {p}")).collect();
        let names: Vec<&str> = g.fixed.iter().map(|(n, ..)| n.as_str()).collect();
        let l = GoLocals::new(&names);
        let (outs, _) = go_out_params(g.result_c, &l);
        let _ = writeln!(out, "void *rust_anything_b_{name}_new({items});");
        let _ = writeln!(out, "void rust_anything_b_{name}_free(void *h);");
        let _ = writeln!(
            out,
            "int rust_anything_b_{name}_run(const void *{h}{pre}, {outs}, char **{err});",
            h = l.h,
            err = l.err
        );
        if ranked(g.s.f.ret.trim()) {
            // The port's parameters are declared in the same C parameter list: a second `min`
            // is a redefinition there, as it is in the Rust shim.
            let names: Vec<&str> = g.fixed.iter().map(|(n, ..)| n.as_str()).collect();
            let min = local("min", &names);
            let _ = writeln!(
                out,
                "int rust_anything_b_{name}_rank(const void *{h}{pre}, double {min}, uint32_t *{order}, size_t {cap}, size_t *{n}, char **{err});",
                h = l.h,
                order = l.order_out,
                cap = l.cap,
                n = l.n,
                err = l.err
            );
        }
    }
    out
}

const GO_BATCH_RS: &str = r#"
/// A slice from a pointer and length that may be null and 0.
///
/// # Safety
///
/// `ptr` points at `len` readable values, or `len` is 0.
#[cfg_attr(not(feature = "bridge-exports"), allow(dead_code))]
// SAFETY: unsafe to call; callers uphold the contract above.
unsafe fn batch_in<'a, T>(ptr: *const T, len: usize) -> &'a [T] {
    if len == 0 || ptr.is_null() {
        return &[];
    }
    // SAFETY: the caller passes a valid pointer and length (see above).
    unsafe { std::slice::from_raw_parts(ptr, len) }
}

/// Strings packed by Go: their bytes, one after another, and each one's length.
///
/// # Safety
///
/// `bytes` holds `bytes_len` bytes and `lens` holds `count` lengths that sum to at most it.
#[cfg_attr(not(feature = "bridge-exports"), allow(dead_code))]
// SAFETY: unsafe to call; callers uphold the contract above.
unsafe fn batch_strings(bytes: *const u8, bytes_len: usize, lens: *const usize, count: usize) -> Vec<String> {
    // SAFETY: as documented above.
    let (bytes, lens) = unsafe { (batch_in(bytes, bytes_len), batch_in(lens, count)) };
    let mut at = 0usize;
    lens.iter()
        .map(|&n| {
            let end = at.saturating_add(n).min(bytes.len());
            let s = String::from_utf8_lossy(&bytes[at.min(end)..end]).into_owned();
            at = end;
            s
        })
        .collect()
}

/// Writes up to `cap` values to a Go slice.
///
/// # Safety
///
/// `out` points at `cap` writable values, or `cap` is 0.
#[cfg_attr(not(feature = "bridge-exports"), allow(dead_code))]
// SAFETY: unsafe to call; callers uphold the contract above.
unsafe fn batch_out<T: Copy>(out: *mut T, cap: usize, values: &[T]) {
    if cap == 0 || out.is_null() {
        return;
    }
    // SAFETY: Go passes a slice of `cap` values (see above).
    let out = unsafe { std::slice::from_raw_parts_mut(out, cap) };
    for (o, v) in out.iter_mut().zip(values) {
        *o = *v;
    }
}

/// Moves string results into Go's buffer: their bytes one after another, and each one's length.
/// The copies and the frees run on all cores.
///
/// # Safety
///
/// `res` comes from a batch's `run` and is taken once; `buf` holds `len` bytes, the results'
/// total from `run`, and `lens` holds `cap` values.
#[cfg_attr(not(feature = "bridge-exports"), allow(dead_code))]
#[cfg(feature = "bridge-exports")]
// SAFETY: exported unmangled under a name only rust-anything defines.
#[unsafe(no_mangle)]
// SAFETY: callers uphold the contract under `# Safety`.
pub unsafe extern "C" fn rust_anything_b_take_strings(res: *mut Vec<String>, buf: *mut u8, len: usize, lens: *mut usize, cap: usize) {
    use rayon::prelude::*;
    if res.is_null() {
        return;
    }
    // SAFETY: `res` was boxed by `run` and is taken once (see above).
    let values: Vec<String> = *unsafe { Box::from_raw(res) };
    let sizes: Vec<usize> = values.iter().map(String::len).collect();
    // SAFETY: Go passes `lens` of `cap` values (see above).
    unsafe { batch_out(lens, cap, &sizes) };
    if len > 0 && !buf.is_null() {
        // SAFETY: Go passes `len` writable bytes, for this call only (see above).
        let mut rest = unsafe { std::slice::from_raw_parts_mut(buf, len) };
        let mut parts = Vec::with_capacity(values.len());
        for n in &sizes {
            let all = std::mem::take(&mut rest);
            let (head, tail) = all.split_at_mut((*n).min(all.len()));
            parts.push(head);
            rest = tail;
        }
        parts
            .into_par_iter()
            .zip(values.par_iter())
            .with_min_len(256)
            .for_each(|(dst, v)| dst.copy_from_slice(&v.as_bytes()[..dst.len()]));
    }
    values.into_par_iter().with_min_len(256).for_each(drop);
}
"#;

/// The batch functions for `lib.rs`.
pub fn go_rs(m: &Manifest, api: &PortApi) -> Result<String, String> {
    let batches = go_batches(m, api)?;
    if batches.is_empty() {
        return Ok(String::new());
    }
    let mut out = GO_BATCH_RS.to_string();
    for g in &batches {
        let s = &g.s;
        if !s.custom {
            out.push_str(&default_index(s, true));
        }
        let name = &g.e.name;
        let index = &s.index;
        let (_, items) = go_item_params(g.item.c);
        let read_items = if g.item.c == "string" {
            "batch_strings(bytes, bytes_len, lens, count)".to_string()
        } else {
            "batch_in(items, count).to_vec()".to_string()
        };
        let (_, fixed, convert) = go_fixed_params(&g.fixed);
        let pre: String = fixed.iter().map(|p| format!(", {p}")).collect();
        let names: Vec<&str> = g.fixed.iter().map(|(n, ..)| n.as_str()).collect();
        let l = GoLocals::new(&names);
        let (_, outs) = go_out_params(g.result_c, &l);
        let write = if g.result_c == "string" {
            format!(
                "            // SAFETY: Go passes valid `{res}` and `{total}`, and takes the results with\n            \
                 // `rust_anything_b_take_strings`.\n            \
                 unsafe {{\n                *{total} = values.iter().map(String::len).sum();\n                \
                 *{res} = Box::into_raw(Box::new(values));\n            }}",
                res = l.res,
                total = l.total
            )
        } else {
            format!(
                "            // SAFETY: Go passes a slice of `{}` values.\n            unsafe {{ crate::batch_out({}, {}, &values) }};",
                l.cap, l.out, l.cap
            )
        };
        let _ = write!(
            out,
            "\n/// Builds a `{class}`: the items cross once.\n///\n/// # Safety\n///\n/// Called by the generated Go wrapper with valid pointers.\n\
             #[cfg_attr(not(feature = \"bridge-exports\"), allow(dead_code))]\n#[cfg(feature = \"bridge-exports\")]\n// SAFETY: exported unmangled under a name only rust-anything defines.\n#[unsafe(no_mangle)]\n\
             // SAFETY: callers uphold the contract under `# Safety`.\n\
             pub unsafe extern \"C\" fn rust_anything_b_{name}_new({items}) -> *mut {index} {{\n    \
             // SAFETY: Go passes its items' memory (see above).\n    let items = unsafe {{ {read_items} }};\n    \
             std::panic::catch_unwind(|| {index}::new(items))\n        .map_or(std::ptr::null_mut(), |index| Box::into_raw(Box::new(index)))\n}}\n\n\
             /// Frees a `{class}`.\n///\n/// # Safety\n///\n/// `h` comes from `rust_anything_b_{name}_new`, once.\n\
             #[cfg_attr(not(feature = \"bridge-exports\"), allow(dead_code))]\n#[cfg(feature = \"bridge-exports\")]\n// SAFETY: exported unmangled under a name only rust-anything defines.\n#[unsafe(no_mangle)]\n\
             // SAFETY: callers uphold the contract under `# Safety`.\n\
             pub unsafe extern \"C\" fn rust_anything_b_{name}_free(h: *mut {index}) {{\n    if !h.is_null() {{\n        \
             // SAFETY: `h` was boxed by `_new` and is freed once.\n        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| drop(unsafe {{ Box::from_raw(h) }})));\n    }}\n}}\n\n\
             /// `{name}` over every item: 0, or 1 with the error in `err`.\n///\n/// # Safety\n///\n/// Called by the generated Go wrapper with a live handle and valid pointers.\n\
             #[cfg_attr(not(feature = \"bridge-exports\"), allow(dead_code))]\n#[cfg(feature = \"bridge-exports\")]\n// SAFETY: exported unmangled under a name only rust-anything defines.\n#[unsafe(no_mangle)]\n\
             // SAFETY: callers uphold the contract under `# Safety`.\n\
             pub unsafe extern \"C\" fn rust_anything_b_{name}_run({h}: *const {index}{pre}, {outs}, {err}: *mut *mut c_char) -> i32 {{\n    \
             if {h}.is_null() {{\n        // SAFETY: Go passes a valid `{err}`.\n        return unsafe {{ crate::fail({err}, \"{class} is closed\".into()) }};\n    }}\n{convert}    \
             // SAFETY: Go keeps the batch alive during the call.\n    let {handle} = unsafe {{ &*{h} }};\n    \
             match crate::run(|| {handle}.run({args})) {{\n        Ok(values) => {{\n{write}\n            0\n        }}\n        \
             // SAFETY: Go passes a valid `{err}`.\n        Err(message) => unsafe {{ crate::fail({err}, message) }},\n    }}\n}}\n",
            class = s.class,
            args = names.join(", "),
            h = l.h,
            handle = l.index,
            err = l.err,
        );
        if let Some(rank) = rank_for(s, &names) {
            let from = out.len();
            let min = local("min", &names);
            let _ = write!(
                out,
                "\n/// Indexes of the items whose result is at least `min`, best first: 0, or 1 with the error.\n///\n/// # Safety\n///\n\
                 /// Called by the generated Go wrapper with a live handle and valid pointers.\n\
                 #[cfg_attr(not(feature = \"bridge-exports\"), allow(dead_code))]\n#[cfg(feature = \"bridge-exports\")]\n// SAFETY: exported unmangled under a name only rust-anything defines.\n#[unsafe(no_mangle)]\n\
                 // SAFETY: callers uphold the contract under `# Safety`.\n\
                 pub unsafe extern \"C\" fn rust_anything_b_{name}_rank({h}: *const {index}{pre}, {min}: f64, {order_out}: *mut u32, {cap}: usize, {n}: *mut usize, {err}: *mut *mut c_char) -> i32 {{\n    \
                 if {h}.is_null() {{\n        // SAFETY: Go passes a valid `{err}`.\n        return unsafe {{ crate::fail({err}, \"{class} is closed\".into()) }};\n    }}\n{convert}    \
                 // SAFETY: Go keeps the batch alive during the call.\n    let {handle} = unsafe {{ &*{h} }};\n    \
                 match crate::run(|| {handle}.run({args})) {{\n        Ok(out) => {{\n            {rank}\n            \
                 // SAFETY: Go passes `{order_out}` of `{cap}` values and a valid `{n}`.\n            unsafe {{\n                \
                 crate::batch_out({order_out}, {cap}, &order);\n                *{n} = order.len().min({cap});\n            }}\n            0\n        }}\n        \
                 // SAFETY: Go passes a valid `{err}`.\n        Err(message) => unsafe {{ crate::fail({err}, message) }},\n    }}\n}}\n",
                class = s.class,
                args = names.join(", "),
                h = l.h,
                handle = l.index,
                err = l.err,
                order_out = l.order_out,
                cap = l.cap,
                n = l.n,
            );
            use_custom_rank(&mut out, from, s, &names);
        }
    }
    Ok(out)
}

/// The Go side: a `<Fn>Batch` type per batch in the wrapper package.
pub fn go_wrapper(m: &Manifest, api: &PortApi) -> Result<String, String> {
    let mut out = String::new();
    for g in go_batches(m, api)? {
        let name = &g.e.name;
        let class = &g.s.class;
        let item_go = g.e.params[g.s.item].native_type.clone().unwrap_or_default();
        let items = match g.item.c {
            "string" => format!(
                "\ttotal := 0\n\tfor _, s := range items {{\n\t\ttotal += len(s)\n\t}}\n\
                 \tbytes := make([]byte, 0, total)\n\tlens := make([]C.size_t, len(items))\n\
                 \tfor i, s := range items {{\n\t\tbytes = append(bytes, s...)\n\t\tlens[i] = C.size_t(len(s))\n\t}}\n\
                 \th := C.rust_anything_b_{name}_new(rustAnythingBytes(bytes), C.size_t(len(bytes)), rustAnythingPtr(lens), C.size_t(len(items)))\n"
            ),
            c => {
                let cty = match c {
                    "int64_t" => "C.int64_t",
                    "double" => "C.double",
                    _ => "C.bool",
                };
                format!(
                    "\tvalues := make([]{cty}, len(items))\n\tfor i, v := range items {{\n\t\tvalues[i] = {cty}(v)\n\t}}\n\
                     \th := C.rust_anything_b_{name}_new(rustAnythingPtr(values), C.size_t(len(items)))\n"
                )
            }
        };
        let params: Vec<String> = g
            .fixed
            .iter()
            .map(|(n, go, _)| format!("{n} {go}"))
            .collect();
        let mut args = String::new();
        for (n, _, t) in &g.fixed {
            let _ = write!(
                args,
                ", {}",
                match t.c {
                    "string" => format!("rustAnythingStr({n}), C.size_t(len({n}))"),
                    "int64_t" => format!("C.int64_t({n})"),
                    "double" => format!("C.double({n})"),
                    _ => format!("C.bool({n})"),
                }
            );
        }
        let names: Vec<&str> = g.fixed.iter().map(|(n, ..)| n.as_str()).collect();
        let recv = local("b", &names);
        let errp = local("errp", &names);
        let res = local("res", &names);
        let total = local("total", &names);
        let status = local("status", &names);
        let buf = local("buf", &names);
        let lens = local("lens", &names);
        let all = local("all", &names);
        let out_var = local("out", &names);
        let at = local("at", &names);
        let values = local("values", &names);
        let i_var = local("i", &names);
        let n_var = local("n", &names);
        let v_var = local("v", &names);
        let fail = |zero: &str, status: &str, errp: &str| {
            if g.fallible {
                format!(
                    "\tif {status} == 1 {{\n\t\treturn {zero}, rustAnythingToErr(rustAnythingErr({errp}))\n\t}}\n"
                )
            } else {
                format!("\tif {status} == 1 {{\n\t\tpanic(rustAnythingErr({errp}))\n\t}}\n")
            }
        };
        let ok = if g.fallible { ", nil" } else { "" };
        let wrap = |t: &str| {
            if g.fallible {
                format!("([]{t}, error)")
            } else {
                format!("[]{t}")
            }
        };
        let result = &g.result;
        let run_body = match g.result_c {
            "string" => format!(
                "\t{recv}.mu.RLock()\n\tdefer {recv}.mu.RUnlock()\n\tif {recv}.h == nil {{\n\t\tpanic(\"rust-anything: {class} is closed\")\n\t}}\n\
                 \tvar {errp} *C.char\n\tvar {res} unsafe.Pointer\n\tvar {total} C.size_t\n\
                 \t{status} := C.rust_anything_b_{name}_run({recv}.h{args}, &{res}, &{total}, &{errp})\n\
                 \truntime.KeepAlive({recv})\n{fail}\
                 \t// Rust writes the results straight into Go memory; each result is a slice of it.\n\
                 \t{buf} := make([]byte, int({total}))\n\t{lens} := make([]C.size_t, {recv}.n)\n\
                 \tC.rust_anything_b_take_strings({res}, rustAnythingBytes({buf}), {total}, rustAnythingPtr({lens}), C.size_t({recv}.n))\n\
                 \t{all} := unsafe.String(unsafe.SliceData({buf}), len({buf}))\n\
                 \t{out_var} := make([]{result}, {recv}.n)\n\t{at} := 0\n\tfor {i_var}, {n_var} := range {lens} {{\n\t\t{out_var}[{i_var}] = {result}({all}[{at} : {at}+int({n_var})])\n\t\t{at} += int({n_var})\n\t}}\n\
                 \treturn {out_var}{ok}\n",
                fail = fail("nil", &status, &errp),
            ),
            c => {
                let cty = match c {
                    "int64_t" => "C.int64_t",
                    "double" => "C.double",
                    _ => "C.bool",
                };
                format!(
                    "\t{recv}.mu.RLock()\n\tdefer {recv}.mu.RUnlock()\n\tif {recv}.h == nil {{\n\t\tpanic(\"rust-anything: {class} is closed\")\n\t}}\n\
                     \tvar {errp} *C.char\n\t{values} := make([]{cty}, {recv}.n)\n\
                     \t{status} := C.rust_anything_b_{name}_run({recv}.h{args}, rustAnythingPtr({values}), C.size_t({recv}.n), &{errp})\n\
                     \truntime.KeepAlive({recv})\n{fail}\
                     \t{out_var} := make([]{result}, {recv}.n)\n\tfor {i_var}, {v_var} := range {values} {{\n\t\t{out_var}[{i_var}] = {result}({v_var})\n\t}}\n\
                     \treturn {out_var}{ok}\n",
                    fail = fail("nil", &status, &errp),
                )
            }
        };
        let rank = if ranked(g.s.f.ret.trim()) {
            // `Rank`'s own parameter list is the port's: a parameter called `min` must not be
            // declared twice.
            let min = local("min", &names);
            let mut rank_names = names.clone();
            rank_names.push(&min);
            let r_recv = local("b", &rank_names);
            let r_errp = local("errp", &rank_names);
            let r_order = local("order", &rank_names);
            let r_n = local("n", &rank_names);
            let r_status = local("status", &rank_names);
            let r_out = local("out", &rank_names);
            let r_i = local("i", &rank_names);
            let mut rank_params = params.clone();
            rank_params.push(format!("{min} float64"));
            format!(
                "\n// Rank returns the indexes of the items whose result is at least min, highest first.\n\
                 func ({r_recv} *{class}) Rank({}) {} {{\n\
                 \t{r_recv}.mu.RLock()\n\tdefer {r_recv}.mu.RUnlock()\n\tif {r_recv}.h == nil {{\n\t\tpanic(\"rust-anything: {class} is closed\")\n\t}}\n\
                 \tvar {r_errp} *C.char\n\t{r_order} := make([]C.uint32_t, {r_recv}.n)\n\tvar {r_n} C.size_t\n\
                 \t{r_status} := C.rust_anything_b_{name}_rank({r_recv}.h{args}, C.double({min}), rustAnythingPtr({r_order}), C.size_t({r_recv}.n), &{r_n}, &{r_errp})\n\
                 \truntime.KeepAlive({r_recv})\n{}\
                 \t{r_out} := make([]int, int({r_n}))\n\tfor {r_i} := range {r_out} {{\n\t\t{r_out}[{r_i}] = int({r_order}[{r_i}])\n\t}}\n\treturn {r_out}{ok}\n}}\n",
                rank_params.join(", "),
                wrap("int"),
                fail("nil", &r_status, &r_errp),
            )
        } else {
            String::new()
        };
        let _ = write!(
            out,
            "\n// {class} runs {name} over many {item} values kept in Rust: built once, then each\n\
             // Run maps them all in one call, on all cores. Safe for concurrent Run and Rank; call\n\
             // Close when done (a finalizer frees it otherwise).\n\
             type {class} struct {{\n\tmu sync.RWMutex\n\th unsafe.Pointer\n\tn int\n}}\n\n\
             // New{class} copies the items into Rust.\nfunc New{class}(items []{item_go}) *{class} {{\n{items}\
             \tif h == nil {{\n\t\tpanic(\"rust-anything: building {class} failed\")\n\t}}\n\
             \tb := &{class}{{h: h, n: len(items)}}\n\truntime.SetFinalizer(b, (*{class}).Close)\n\treturn b\n}}\n\n\
             // Close frees the items on the Rust side.\nfunc (b *{class}) Close() {{\n\tb.mu.Lock()\n\tdefer b.mu.Unlock()\n\tif b.h != nil {{\n\t\tC.rust_anything_b_{name}_free(b.h)\n\t\tb.h = nil\n\t\truntime.SetFinalizer(b, nil)\n\t}}\n}}\n\n\
             // Run returns {name}'s result for every item, in order.\nfunc ({recv} *{class}) Run({params}) {ret} {{\n{run_body}}}\n{rank}",
            item = g.e.params[g.s.item].name,
            params = params.join(", "),
            ret = wrap(result),
        );
    }
    if !out.is_empty() {
        out.insert_str(
            0,
            "\n// rustAnythingPtr is a slice's first element for C; nil when empty.\n\
             func rustAnythingPtr[T any](s []T) *T {\n\tif len(s) == 0 {\n\t\treturn nil\n\t}\n\treturn &s[0]\n}\n\n\
             // rustAnythingBytes is a byte slice for C; nil when empty.\n\
             func rustAnythingBytes(b []byte) *C.uint8_t {\n\tif len(b) == 0 {\n\t\treturn nil\n\t}\n\treturn (*C.uint8_t)(unsafe.Pointer(&b[0]))\n}\n",
        );
    }
    Ok(out)
}

// ---- Java ------------------------------------------------------------------------------------

/// A Java type a batch carries: Java name, JNI scalar, JNI array type, port type, and how a
/// port value becomes the JNI scalar.
struct JavaTy {
    java: &'static str,
    scalar: &'static str,
    array: &'static str,
    port: &'static str,
    /// `new_<x>_array` / `<x>_array_region` in the jni crate.
    region: &'static str,
    /// The conversion of a port value to the JNI scalar, as a function path; `None` when it is the
    /// same type.
    to_jni: Option<&'static str>,
    /// The conversion of a JNI scalar to the port value.
    from_jni: Option<&'static str>,
}

/// `expr` converted by `f`.
fn apply(f: Option<&str>, expr: &str) -> String {
    f.map_or_else(|| expr.to_string(), |f| format!("{f}({expr})"))
}

/// `.map(f)` over an iterator, or nothing.
fn map(f: Option<&str>) -> String {
    f.map(|f| format!(".map({f})")).unwrap_or_default()
}

fn java_ty(java: &str) -> Option<JavaTy> {
    Some(match java.trim() {
        "int" => JavaTy {
            java: "int",
            scalar: "jni::sys::jint",
            array: "jni::objects::JIntArray<'local>",
            port: "i64",
            region: "int",
            to_jni: Some("crate::batch_jint"),
            from_jni: Some("i64::from"),
        },
        "long" => JavaTy {
            java: "long",
            scalar: "jni::sys::jlong",
            array: "jni::objects::JLongArray<'local>",
            port: "i64",
            region: "long",
            to_jni: None,
            from_jni: None,
        },
        "double" => JavaTy {
            java: "double",
            scalar: "jni::sys::jdouble",
            array: "jni::objects::JDoubleArray<'local>",
            port: "f64",
            region: "double",
            to_jni: None,
            from_jni: None,
        },
        "boolean" => JavaTy {
            java: "boolean",
            scalar: "jni::sys::jboolean",
            array: "jni::objects::JBooleanArray<'local>",
            port: "bool",
            region: "boolean",
            to_jni: Some("jni::sys::jboolean::from"),
            from_jni: Some("crate::batch_bool"),
        },
        "String" => JavaTy {
            java: "String",
            scalar: "jni::objects::JString<'local>",
            array: "jni::objects::JObjectArray<'local>",
            port: "String",
            region: "",
            to_jni: None,
            from_jni: None,
        },
        _ => return None,
    })
}

struct JavaBatch<'a> {
    e: &'a ExportedFn,
    s: crate::codegen_batch::Spec<'a>,
    package: String,
    item: JavaTy,
    /// `(Rust name, Java name, type)` of the other parameters.
    fixed: Vec<(String, String, JavaTy)>,
    result: JavaTy,
}

fn java_batches<'a>(m: &'a Manifest, api: &'a PortApi) -> Result<Vec<JavaBatch<'a>>, String> {
    let mut out = Vec::new();
    for b in &m.batches {
        let s = spec_with(b, api, false)?;
        if let Some(why) = result_refused(s.f.ret.trim(), "a JVM library") {
            return Err(why);
        }
        let e = export(m, b)?;
        let ty = |java: &str, what: &str| {
            java_ty(java).ok_or_else(|| {
                format!("Java batches take and return int, long, double, boolean or String; {what} is `{java}`")
            })
        };
        let p = e
            .params
            .get(s.item)
            .ok_or("parameter count differs from port.rs")?;
        let item = ty(
            p.native_type.as_deref().unwrap_or_default(),
            &format!("`{}`", p.name),
        )?;
        let mut fixed = Vec::new();
        for (i, p) in e.params.iter().enumerate().filter(|(i, _)| *i != s.item) {
            let t = ty(
                p.native_type.as_deref().unwrap_or_default(),
                &format!("`{}`", p.name),
            )?;
            fixed.push((s.f.params[i].0.clone(), p.name.clone(), t));
        }
        let result = ty(
            e.native_return.as_deref().unwrap_or("void"),
            &format!("`{}`'s result", e.name),
        )?;
        let (class, _) = crate::lang::java::receiver(e);
        let package = class
            .rsplit_once('.')
            .map(|(p, _)| p.to_string())
            .unwrap_or_default();
        out.push(JavaBatch {
            e,
            s,
            package,
            item,
            fixed,
            result,
        });
    }
    Ok(out)
}

/// The JNI symbol of `method` in `package.class`.
fn jni_symbol(package: &str, class: &str, method: &str) -> String {
    let mangle = crate::codegen_java::mangle_jni_component;
    let mut parts: Vec<String> = package
        .split('.')
        .filter(|p| !p.is_empty())
        .map(mangle)
        .collect();
    parts.push(mangle(class));
    parts.push(mangle(method));
    format!("Java_{}", parts.join("_"))
}

const JAVA_BATCH_RS: &str = r#"
/// A batch's handle as Java holds it.
///
/// # Safety
///
/// `handle` comes from a batch's `nNew` and is not freed yet; Java checks it is not 0.
#[cfg_attr(not(feature = "bridge-exports"), allow(dead_code))]
// SAFETY: unsafe to call; callers uphold the contract above.
unsafe fn batch_ref<'a, T>(handle: jni::sys::jlong) -> &'a T {
    // SAFETY: as documented above.
    unsafe { &*(handle as *const T) }
}

/// A Java `String[]` as strings; `None` with a NullPointerException pending for a null element.
#[cfg_attr(not(feature = "bridge-exports"), allow(dead_code))]
fn batch_strings(env: &mut jni::JNIEnv, items: &jni::objects::JObjectArray) -> Option<Vec<String>> {
    let n = env.get_array_length(items).ok()?;
    let mut out = Vec::with_capacity(usize::try_from(n).unwrap_or(0));
    for i in 0..n {
        let item = jni::objects::JString::from(env.get_object_array_element(items, i).ok()?);
        let value = string_arg(env, &item);
        let _ = env.delete_local_ref(item);
        out.push(value?);
    }
    Some(out)
}

/// String results as one `char[]` of UTF-16, each result's length written to `lens`: Java
/// slices it into strings, instead of one JNI call per string. Encoding and freeing run on all
/// cores.
#[cfg_attr(not(feature = "bridge-exports"), allow(dead_code))]
fn batch_utf16(env: &mut jni::JNIEnv, values: Vec<String>, lens: &jni::objects::JIntArray) -> jni::sys::jcharArray {
    use rayon::prelude::*;
    let sizes: Vec<usize> = values.par_iter().with_min_len(256).map(|v| v.encode_utf16().count()).collect();
    let mut chars = vec![0u16; sizes.iter().sum()];
    let mut rest = chars.as_mut_slice();
    let mut parts = Vec::with_capacity(values.len());
    for n in &sizes {
        let (head, tail) = std::mem::take(&mut rest).split_at_mut(*n);
        parts.push(head);
        rest = tail;
    }
    parts.into_par_iter().zip(values.par_iter()).with_min_len(256).for_each(|(dst, v)| {
        for (d, u) in dst.iter_mut().zip(v.encode_utf16()) {
            *d = u;
        }
    });
    values.into_par_iter().with_min_len(256).for_each(drop);
    let counts: Vec<jni::sys::jint> = sizes.iter().map(|&n| jni::sys::jint::try_from(n).unwrap_or(jni::sys::jint::MAX)).collect();
    if env.set_int_array_region(lens, 0, &counts).is_err() {
        return std::ptr::null_mut();
    }
    let Ok(n) = jni::sys::jsize::try_from(chars.len()) else {
        let _ = env.throw_new("java/lang/OutOfMemoryError", "batch results over 2^31 characters");
        return std::ptr::null_mut();
    };
    match env.new_char_array(n) {
        Ok(array) => {
            let _ = env.set_char_array_region(&array, 0, &chars);
            array.into_raw()
        }
        Err(_) => std::ptr::null_mut(),
    }
}

/// A port's integer as a Java `int`, wrapping like a Java cast.
#[allow(dead_code)]
fn batch_jint(v: i64) -> jni::sys::jint {
    v as jni::sys::jint
}

/// A Java `boolean`.
#[allow(dead_code)]
fn batch_bool(v: jni::sys::jboolean) -> bool {
    v != 0
}

/// Indexes as a Java `int[]`.
#[cfg_attr(not(feature = "bridge-exports"), allow(dead_code))]
fn batch_int_array(env: &mut jni::JNIEnv, order: &[u32]) -> jni::sys::jintArray {
    let values: Vec<jni::sys::jint> = order.iter().map(|&i| jni::sys::jint::try_from(i).unwrap_or(jni::sys::jint::MAX)).collect();
    let n = jni::sys::jsize::try_from(values.len()).unwrap_or(jni::sys::jsize::MAX);
    match env.new_int_array(n) {
        Ok(array) => {
            let _ = env.set_int_array_region(&array, 0, &values);
            array.into_raw()
        }
        Err(_) => std::ptr::null_mut(),
    }
}
"#;

/// The names the exported `nRun` and `nRank` bind beside JNI's `env`, `_class`, `handle` and
/// `slot`: none repeats one of the port's own parameters, which arrive in the same list.
struct JavaLocals {
    env: String,
    class: String,
    handle: String,
    slot: String,
    lens: String,
    index: String,
}

impl JavaLocals {
    fn new(names: &[&str]) -> Self {
        Self {
            env: local("env", names),
            class: local("_class", names),
            handle: local("handle", names),
            slot: local("slot", names),
            lens: local("lens", names),
            index: local("index", names),
        }
    }
}

/// The batch functions for `lib.rs`.
pub fn java_rs(m: &Manifest, api: &PortApi) -> Result<String, String> {
    let batches = java_batches(m, api)?;
    if batches.is_empty() {
        return Ok(String::new());
    }
    let mut out = JAVA_BATCH_RS.to_string();
    for g in &batches {
        let s = &g.s;
        if !s.custom {
            out.push_str(&default_index(s, true));
        }
        let index = &s.index;
        let sym = |method: &str| jni_symbol(&g.package, &s.class, method);
        let read_items = if g.item.port == "String" {
            "    let Some(items) = batch_strings(&mut env, &items) else {\n        return 0;\n    };\n".to_string()
        } else {
            format!(
                "    let n = env.get_array_length(&items).unwrap_or(0);\n    \
                 let mut raw: Vec<{scalar}> = vec![Default::default(); usize::try_from(n).unwrap_or(0)];\n    \
                 if env.get_{region}_array_region(&items, 0, &mut raw).is_err() {{\n        return 0;\n    }}\n    \
                 let items: Vec<{port}> = raw.into_iter(){from}.collect();\n",
                scalar = g.item.scalar,
                region = g.item.region,
                port = g.item.port,
                from = map(g.item.from_jni),
            )
        };
        let taken: Vec<&str> = g.fixed.iter().map(|(n, ..)| n.as_str()).collect();
        let l = JavaLocals::new(&taken);
        let mut params = String::new();
        let mut convert = String::new();
        let mut args = Vec::new();
        for (n, _, t) in &g.fixed {
            let _ = write!(params, ", {n}: {}", t.scalar);
            if t.port == "String" {
                let _ = writeln!(
                    convert,
                    "    let Some({n}) = crate::string_arg(&mut {env}, &{n}) else {{\n        return std::ptr::null_mut();\n    }};",
                    env = l.env
                );
            } else {
                if t.from_jni.is_some() {
                    let _ = writeln!(convert, "    let {n} = {};", apply(t.from_jni, n));
                }
            }
            args.push(n.as_str());
        }
        let (array_ty, write) = if g.result.port == "String" {
            (
                "jni::sys::jcharArray".to_string(),
                format!("crate::batch_utf16(&mut {}, values, &{})", l.env, l.lens),
            )
        } else {
            (
                format!("jni::sys::j{}Array", g.result.region),
                format!(
                    "{{\n            let raw: Vec<{scalar}> = values.into_iter(){to}.collect();\n            \
                     let n = jni::sys::jsize::try_from(raw.len()).unwrap_or(jni::sys::jsize::MAX);\n            \
                     match {env}.new_{region}_array(n) {{\n                Ok(array) => {{\n                    \
                     let _ = {env}.set_{region}_array_region(&array, 0, &raw);\n                    array.into_raw()\n                }}\n                \
                     Err(_) => std::ptr::null_mut(),\n            }}\n        }}",
                    scalar = g.result.scalar,
                    to = map(g.result.to_jni),
                    region = g.result.region,
                    env = l.env,
                ),
            )
        };
        let _ = write!(
            out,
            "\n/// Builds a `{class}`: the items cross once; Java keeps the handle.\n\
             #[cfg_attr(not(feature = \"bridge-exports\"), allow(dead_code))]\n#[cfg(feature = \"bridge-exports\")]\n// SAFETY: the JNI symbol of `{package}.{class}.nNew`; nothing else defines it.\n#[unsafe(no_mangle)]\n\
             pub extern \"system\" fn {new}<'local>(mut env: jni::JNIEnv<'local>, _class: jni::objects::JClass<'local>, items: {item_array}) -> jni::sys::jlong {{\n\
             {read_items}    match std::panic::catch_unwind(|| {index}::new(items)) {{\n        \
             Ok(index) => Box::into_raw(Box::new(index)) as jni::sys::jlong,\n        \
             Err(_) => {{\n            let _ = env.throw_new(\"java/lang/RuntimeException\", \"Rust panic building {class}\");\n            0\n        }}\n    }}\n}}\n\n\
             /// Frees a `{class}`.\n#[cfg_attr(not(feature = \"bridge-exports\"), allow(dead_code))]\n#[cfg(feature = \"bridge-exports\")]\n// SAFETY: the JNI symbol of `{package}.{class}.nFree`; nothing else defines it.\n#[unsafe(no_mangle)]\n\
             pub extern \"system\" fn {free}<'local>(_env: jni::JNIEnv<'local>, _class: jni::objects::JClass<'local>, handle: jni::sys::jlong) {{\n    \
             if handle != 0 {{\n        // SAFETY: Java frees each handle from `nNew` once (its Cleaner runs once).\n        \
             let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| drop(unsafe {{ Box::from_raw(handle as *mut {index}) }})));\n    }}\n}}\n\n\
             /// `{name}` over every item; errors go to `slot`.\n#[cfg_attr(not(feature = \"bridge-exports\"), allow(dead_code))]\n#[cfg(feature = \"bridge-exports\")]\n// SAFETY: the JNI symbol of `{package}.{class}.nRun`; nothing else defines it.\n#[unsafe(no_mangle)]\n\
             pub extern \"system\" fn {run}<'local>(mut {env}: jni::JNIEnv<'local>, {this}: jni::objects::JClass<'local>, {handle}: jni::sys::jlong{params}{lens_param}, {slot}: jni::objects::JObjectArray<'local>) -> {array_ty} {{\n    \
             if {handle} == 0 {{\n        crate::report(&mut {env}, &{slot}, \"IllegalStateException: {class} is closed\");\n        return std::ptr::null_mut();\n    }}\n\
             {convert}    // SAFETY: Java passes a live handle (it checks for 0 and holds the read lock across the call).\n    \
             let {batch}: &{index} = unsafe {{ crate::batch_ref({handle}) }};\n    \
             match crate::run(|| {batch}.run({args})) {{\n        Ok(values) => {write},\n        \
             Err(message) => {{\n            crate::report(&mut {env}, &{slot}, &message);\n            std::ptr::null_mut()\n        }}\n    }}\n}}\n",
            class = s.class,
            package = g.package,
            name = g.e.name,
            new = sym("nNew"),
            free = sym("nFree"),
            run = sym("nRun"),
            item_array = g.item.array,
            lens_param = if g.result.port == "String" {
                format!(", {}: jni::objects::JIntArray<'local>", l.lens)
            } else {
                String::new()
            },
            args = args.join(", "),
            env = l.env,
            this = l.class,
            handle = l.handle,
            slot = l.slot,
            batch = l.index,
        );
        if let Some(rank) = rank_for(s, &args) {
            let from = out.len();
            // The port's parameters are in `nRank`'s own parameter list: a parameter called `min`
            // must not be declared twice.
            let min = local("min", &args);
            let _ = write!(
                out,
                "\n/// Indexes of the items whose result is at least `min`, best first.\n\
                 #[cfg_attr(not(feature = \"bridge-exports\"), allow(dead_code))]\n#[cfg(feature = \"bridge-exports\")]\n// SAFETY: the JNI symbol of `{package}.{class}.nRank`; nothing else defines it.\n#[unsafe(no_mangle)]\n\
                 pub extern \"system\" fn {rank_sym}<'local>(mut {env}: jni::JNIEnv<'local>, {this}: jni::objects::JClass<'local>, {handle}: jni::sys::jlong{params}, {min}: jni::sys::jdouble, {slot}: jni::objects::JObjectArray<'local>) -> jni::sys::jintArray {{\n    \
                 if {handle} == 0 {{\n        crate::report(&mut {env}, &{slot}, \"IllegalStateException: {class} is closed\");\n        return std::ptr::null_mut();\n    }}\n\
                 {convert}    // SAFETY: Java passes a live handle (it checks for 0 and holds the read lock across the call).\n    \
                 let {batch}: &{index} = unsafe {{ crate::batch_ref({handle}) }};\n    \
                 match crate::run(|| {batch}.run({args})) {{\n        Ok(out) => {{\n            {rank}\n            crate::batch_int_array(&mut {env}, &order)\n        }}\n        \
                 Err(message) => {{\n            crate::report(&mut {env}, &{slot}, &message);\n            std::ptr::null_mut()\n        }}\n    }}\n}}\n",
                class = s.class,
                package = g.package,
                rank_sym = sym("nRank"),
                args = args.join(", "),
                env = l.env,
                this = l.class,
                handle = l.handle,
                slot = l.slot,
                batch = l.index,
            );
            use_custom_rank(&mut out, from, s, &args);
        }
    }
    Ok(out)
}

/// The Java classes: `(path, source)`, one `<Fn>Batch` per batch, beside the original class.
pub fn java_files(m: &Manifest, api: &PortApi) -> Result<Vec<(String, String)>, String> {
    let native = crate::codegen_ffi::java_native_class(m);
    let mut files = Vec::new();
    for g in java_batches(m, api)? {
        let class = &g.s.class;
        let item = &g.e.params[g.s.item].name;
        let item_java = g.item.java;
        let params: Vec<String> = g
            .fixed
            .iter()
            .map(|(_, n, t)| format!("{} {n}", t.java))
            .collect();
        let native_params: String = g
            .fixed
            .iter()
            .map(|(_, n, t)| format!(", {} {n}", t.java))
            .collect();
        let args: String = g.fixed.iter().map(|(_, n, _)| format!(", {n}")).collect();
        let names: Vec<&str> = g.fixed.iter().map(|(_, n, _)| n.as_str()).collect();
        let slot = local("slot", &names);
        let lens_var = local("lens", &names);
        let chars = local("chars", &names);
        let out_var = local("out", &names);
        let at = local("at", &names);
        let i_var = local("i", &names);
        let handle = local("handle", &names);
        let list = if item_java == "String" {
            format!(
                "\n    /** Copies the items into Rust. */\n    public {class}(java.util.List<String> {item}s) {{\n        this({item}s.toArray(new String[0]));\n    }}\n"
            )
        } else {
            String::new()
        };
        let rank = if ranked(g.s.f.ret.trim()) {
            // `rank`'s own parameter list is the port's: a parameter called `min` must not be
            // declared twice.
            let min = local("min", &names);
            let mut rank_names = names.clone();
            rank_names.push(&min);
            let r_slot = local("slot", &rank_names);
            let r_out = local("out", &rank_names);
            let r_handle = local("handle", &rank_names);
            let mut rank_params = params.clone();
            rank_params.push(format!("double {min}"));
            format!(
                "\n    /** Indexes of the items whose result is at least {{@code min}}, highest result first. */\n    \
                 public int[] rank({}) {{\n        this.state.lock.readLock().lock();\n        try {{\n            \
                 String[] {r_slot} = RustAnythingError.slot();\n            \
                 int[] {r_out} = nRank(this.state.requireHandle(){args}, {min}, {r_slot});\n            RustAnythingError.check({r_slot});\n            \
                 java.lang.ref.Reference.reachabilityFence(this);\n            return {r_out};\n        }} finally {{\n            \
                 this.state.lock.readLock().unlock();\n        }}\n    }}\n\n    \
                 private static native int[] nRank(long {r_handle}{native_params}, double {min}, String[] {r_slot});\n",
                rank_params.join(", ")
            )
        } else {
            String::new()
        };
        let strings = g.result.java == "String";
        let run_body = if strings {
            format!(
                "        this.state.lock.readLock().lock();\n        try {{\n            \
                 String[] {slot} = RustAnythingError.slot();\n            int[] {lens_var} = new int[this.count];\n            \
                 char[] {chars} = nRun(this.state.requireHandle(){args}, {lens_var}, {slot});\n            RustAnythingError.check({slot});\n            \
                 java.lang.ref.Reference.reachabilityFence(this);\n            \
                 // One array from Rust; each result is a slice of it.\n            \
                 String[] {out_var} = new String[this.count];\n            int {at} = 0;\n            for (int {i_var} = 0; {i_var} < this.count; {i_var}++) {{\n                \
                 {out_var}[{i_var}] = new String({chars}, {at}, {lens_var}[{i_var}]);\n                {at} += {lens_var}[{i_var}];\n            }}\n            return {out_var};\n        }} finally {{\n            \
                 this.state.lock.readLock().unlock();\n        }}\n"
            )
        } else {
            format!(
                "        this.state.lock.readLock().lock();\n        try {{\n            \
                 String[] {slot} = RustAnythingError.slot();\n            {ret}[] {out_var} = nRun(this.state.requireHandle(){args}, {slot});\n            \
                 RustAnythingError.check({slot});\n            java.lang.ref.Reference.reachabilityFence(this);\n            return {out_var};\n        }} finally {{\n            \
                 this.state.lock.readLock().unlock();\n        }}\n",
                ret = g.result.java
            )
        };
        let mut src = String::new();
        if !g.package.is_empty() {
            let _ = writeln!(src, "package {};\n", g.package);
        }
        let _ = write!(
            src,
            "import rustanything.RustAnythingError;\n\n\
             /**\n * {{@code {name}}} over many {{@code {item}}} values kept in Rust, generated by rust-anything: built once,\n \
             * then each {{@link #run}} maps them all in one call, on all cores. Safe for concurrent use;\n \
             * close it when done (a Cleaner frees it otherwise).\n */\n\
             public final class {class} implements AutoCloseable {{\n    \
             static {{\n        try {{\n            Class.forName(\"rustanything.{native}\");\n        }} catch (ClassNotFoundException e) {{\n            \
             throw new ExceptionInInitializerError(e);\n        }}\n    }}\n\n    \
             private static final java.lang.ref.Cleaner CLEANER = java.lang.ref.Cleaner.create();\n\n    \
             /** The Rust handle; freed once, by {{@link #close}} or the Cleaner. */\n    \
             private static final class State implements Runnable {{\n        final java.util.concurrent.locks.ReentrantReadWriteLock lock = new java.util.concurrent.locks.ReentrantReadWriteLock();\n        private long handle;\n\n        \
             State(long handle) {{\n            this.handle = handle;\n        }}\n\n        \
             @Override\n        public void run() {{\n            lock.writeLock().lock();\n            try {{\n                if (handle != 0) {{\n                    nFree(handle);\n                    handle = 0;\n                }}\n            }} finally {{\n                lock.writeLock().unlock();\n            }}\n        }}\n\n        \
             long requireHandle() {{\n            if (handle == 0) {{\n                throw new IllegalStateException(\"{class} is closed\");\n            }}\n            return handle;\n        }}\n    }}\n\n    \
             private final State state;\n    private final java.lang.ref.Cleaner.Cleanable cleanable;\n    private final int count;\n\n    \
             /** Copies the items into Rust. */\n    public {class}({item_java}[] {item}s) {{\n        \
             state = new State(nNew({item}s));\n        count = {item}s.length;\n        cleanable = CLEANER.register(this, state);\n    }}\n{list}\n    \
             /** {{@code {name}}}'s result for every item, in order. */\n    public {ret}[] run({params}) {{\n{run_body}    }}\n{rank}\n    \
             /** Frees the items on the Rust side. */\n    @Override\n    public void close() {{\n        cleanable.clean();\n    }}\n\n    \
             private static native long nNew({item_java}[] items);\n\n    \
             private static native void nFree(long handle);\n\n    \
             private static native {native_ret}[] nRun(long {handle}{native_params}{lens_param}, String[] {slot});\n}}\n",
            name = g.e.name,
            ret = g.result.java,
            params = params.join(", "),
            native_ret = if strings { "char" } else { g.result.java },
            lens_param = if strings {
                format!(", int[] {lens_var}")
            } else {
                String::new()
            },
        );
        let path = java_path(&g.package, class)
            .ok_or_else(|| format!("`{}` does not make a Java class name", g.e.name))?;
        files.push((path, src));
    }
    Ok(files)
}

/// Where a batch class is written, beside the original class: `None` when the names would put it
/// anywhere but under `java/` (a function called `../../X`).
fn java_path(package: &str, class: &str) -> Option<String> {
    let path = if package.is_empty() {
        format!("java/{class}.java")
    } else {
        format!("java/{}/{class}.java", package.replace('.', "/"))
    };
    std::path::Path::new(&path)
        .components()
        .all(|c| matches!(c, std::path::Component::Normal(_)))
        .then_some(path)
}

/// The files `java_files` writes for the manifest's batches, named from the manifest alone: a
/// crate whose port no longer serves its batches (the reason to drop them) still says which
/// files they left.
pub fn java_paths(m: &Manifest) -> Vec<String> {
    m.batches
        .iter()
        .filter_map(|b| {
            let (class, _) = crate::lang::java::receiver(export(m, b).ok()?);
            let package = class.rsplit_once('.').map_or("", |(p, _)| p);
            let class = format!("{}Batch", crate::codegen_batch::pascal(&b.function));
            java_path(package, &class)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A unit with one batch class, as `bridge --batch` builds it.
    fn manifest(language: crate::lang::Lang, unit: &str, src: &str, batch: &str) -> Manifest {
        let exports = match language {
            crate::lang::Lang::Go => crate::lang::go::exports(unit, src),
            crate::lang::Lang::Java => crate::lang::java::exports(unit, src),
            crate::lang::Lang::Ruby => crate::lang::ruby::exports(unit, src),
            other => panic!("{other:?} has no batch generator"),
        };
        Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: std::path::PathBuf::new(),
            root_written: None,
            unit: unit.into(),
            language,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "names-rs".into(),
            exports,
            classes: vec![],
            js_only: vec![],
            batches: vec![crate::codegen_batch::Batch::parse(batch).unwrap()],
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        }
    }

    /// Review of the Maskito port: `spec_with` accepts a `Vec<u16>` result, which only a napi
    /// crate can hand back as a string, and the Ruby, Go and Java generators emitted code for it
    /// (arrays of integers in Ruby, code that does not compile in Go and Java) instead of refusing.
    #[test]
    fn a_code_unit_result_is_refused_outside_napi() {
        use crate::lang::Lang;
        let units = "/// Port of `NAME`\npub fn spaced(text: String) -> Vec<u16> {\n    text.encode_utf16().collect()\n}\n";
        for (lang, unit, src, name) in [
            (
                Lang::Go,
                "names.go",
                "package names\n\nfunc Spaced(text string) string {\n\treturn text\n}\n",
                "Spaced",
            ),
            (
                Lang::Java,
                "com/example/Textkit.java",
                "package com.example;\n\npublic class Textkit {\n    public static String spaced(String text) {\n        return text;\n    }\n}\n",
                "spaced",
            ),
            (
                Lang::Ruby,
                "names.rb",
                "def spaced(text)\n  text\nend\n",
                "spaced",
            ),
        ] {
            let m = manifest(lang, unit, src, &format!("{name}:text"));
            let mut api = crate::codegen::parse_port(&units.replace("NAME", name));
            crate::bridge::match_export_names(&m, &mut api);
            let refused = match lang {
                Lang::Go => go_rs(&m, &api).err(),
                Lang::Java => java_rs(&m, &api).err(),
                _ => ruby_rs(&m, &api).err(),
            };
            let why = refused.unwrap_or_else(|| panic!("{lang:?}: a Vec<u16> batch was generated"));
            assert!(why.contains("need a napi crate"), "{lang:?}: {why}");
        }
    }

    /// The generated code for that manifest, parsed the way `refresh` does.
    fn generated<T>(m: &Manifest, f: impl Fn(&Manifest, &PortApi) -> T) -> T {
        let mut api = crate::codegen::parse_port(&crate::codegen::port_rs(m));
        crate::bridge::match_export_names(m, &mut api);
        f(m, &api)
    }

    /// The parameters of the `fn` that starts with `header` (which ends at its `(`).
    fn params_of(code: &str, header: &str) -> Vec<String> {
        let start = code
            .find(header)
            .unwrap_or_else(|| panic!("no `{header}` in\n{code}"))
            + header.len();
        let mut depth = 0i32;
        let mut out = vec![String::new()];
        for c in code[start..].chars() {
            match c {
                '(' | '[' | '<' => depth += 1,
                ')' | ']' | '>' if depth == 0 => break,
                ')' | ']' | '>' => depth -= 1,
                ',' if depth == 0 => {
                    out.push(String::new());
                    continue;
                }
                _ => {}
            }
            out.last_mut().unwrap().push(c);
        }
        out.into_iter()
            .map(|p| p.trim().to_string())
            .filter(|p| !p.is_empty())
            .collect()
    }

    /// A batch's `run` declares the port's own parameters beside the ones the generator binds
    /// itself (`index` for the handle, `env`, `_class`, `handle`, `slot` and `lens` for JNI, `h`,
    /// `err` and the results' out-parameters for C, `ruby` and `rb_self` for magnus). A port
    /// parameter with one of those names made the crate stop at E0415 (`run` declared `total`
    /// twice) or E0308 (the handle shadowed `index` and was passed where the port takes an `i64`).
    #[test]
    fn a_batch_run_does_not_reuse_the_ports_parameter_names() {
        let go = manifest(
            crate::lang::Lang::Go,
            "names.go",
            "package names\n\nfunc Spaced(text string, index int) string {\n\treturn text\n}\n",
            "Spaced:text",
        );
        let rs = generated(&go, |m, api| go_rs(m, api).unwrap());
        assert!(
            rs.lines().any(|l| l == "    let index_ = unsafe { &*h };"),
            "{rs}"
        );
        assert!(
            rs.lines()
                .any(|l| l == "    match crate::run(|| index_.run(index)) {"),
            "{rs}"
        );

        let go = manifest(
            crate::lang::Lang::Go,
            "names.go",
            "package names\n\nfunc Spaced(text string, total int) string {\n\treturn text\n}\n",
            "Spaced:text",
        );
        let rs = generated(&go, |m, api| go_rs(m, api).unwrap());
        assert_eq!(
            params_of(&rs, "fn rust_anything_b_Spaced_run("),
            [
                "h: *const SpacedDefaultIndex",
                "total: i64",
                "res: *mut *mut Vec<String>",
                "total_: *mut usize",
                "err: *mut *mut c_char",
            ]
        );

        let java = |param: &str| {
            manifest(
                crate::lang::Lang::Java,
                "com/example/Textkit.java",
                &format!(
                    "package com.example;\n\npublic final class Textkit {{\n    public static String spaced(String text, int {param}) {{\n        return text;\n    }}\n}}\n"
                ),
                "spaced:text",
            )
        };
        let rs = generated(&java("index"), |m, api| java_rs(m, api).unwrap());
        assert!(
            rs.lines().any(|l| l
                == "    let index_: &SpacedDefaultIndex = unsafe { crate::batch_ref(handle) };"),
            "{rs}"
        );
        assert!(
            rs.lines()
                .any(|l| l == "    match crate::run(|| index_.run(index)) {"),
            "{rs}"
        );
        let rs = generated(&java("slot"), |m, api| java_rs(m, api).unwrap());
        assert!(
            params_of(&rs, "fn Java_com_example_SpacedBatch_nRun<'local>(").last()
                == Some(&"slot_: jni::objects::JObjectArray<'local>".to_string()),
            "{rs}"
        );

        let ruby = manifest(
            crate::lang::Lang::Ruby,
            "lib/textkit.rb",
            "module Textkit\n  def self.spaced(text, rb_self)\n    text\n  end\nend\n",
            "spaced:text",
        );
        let rs = generated(&ruby, |m, api| ruby_rs(m, api).unwrap().0);
        assert!(
            rs.lines().any(|l| l
                .starts_with("    fn run(ruby: &Ruby, rb_self_: &Self, rb_self: magnus::Value)")),
            "{rs}"
        );
    }

    #[test]
    fn ruby_params() {
        assert_eq!(
            split_params("text, sep = \"-,\", max: nil, opts = {a: 1, b: 2}"),
            ["text", "sep = \"-,\"", "max: nil", "opts = {a: 1, b: 2}"]
        );
        assert_eq!(param_name("max: nil"), "max");
        assert_eq!(param_name("*rest"), "rest");
        assert_eq!(param_name("sep = \"-\""), "sep");
    }

    #[test]
    fn split_params_keeps_escaped_quotes_and_commas() {
        assert_eq!(
            split_params("text, sep = \"a\\\",b\", quote = 'it\\'s, ok'"),
            ["text", "sep = \"a\\\",b\"", "quote = 'it\\'s, ok'"]
        );
    }

    #[test]
    fn go_rank_threshold_avoids_a_port_parameter_called_min() {
        let api = crate::codegen::parse_port(
            "pub fn clamp(v: i64, min: i64) -> f64 {\n    v.max(min) as f64\n}\n",
        );
        let item = |name: &str| crate::ts::exports::Param {
            name: name.into(),
            native_type: Some("int64".into()),
            ..Default::default()
        };
        let m = crate::bridge::Manifest {
            proved: Vec::new(),
            schema: "1".into(),
            root: std::path::PathBuf::from("/tmp"),
            root_written: None,
            unit: "rankkit/rankkit.go".into(),
            language: crate::lang::Lang::Go,
            kind: crate::bridge::Kind::CAbi,
            crate_name: "rankkit-rs".into(),
            exports: vec![ExportedFn {
                name: "clamp".into(),
                file: "rankkit/rankkit.go".into(),
                line: 1,
                params: vec![item("v"), item("min")],
                returns: "float64".into(),
                native_return: Some("float64".into()),
                ..Default::default()
            }],
            classes: Vec::new(),
            js_only: Vec::new(),
            batches: vec![Batch::parse("clamp:v").unwrap()],
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        // The C prototype and the Rust shim declare the port's parameters and the threshold in
        // one parameter list: the threshold takes a free name instead of a second `min`.
        let proto = go_prototypes(&m, &api);
        assert!(proto.contains("int64_t min, double min_,"), "{proto}");
        let rs = go_rs(&m, &api).unwrap();
        assert!(rs.contains(", min: i64, min_: f64,"), "{rs}");
        assert_eq!(rs.matches(">= min_)").count(), 1, "{rs}");
        assert_eq!(rs.matches(">= min)").count(), 0, "{rs}");
    }

    #[test]
    fn native_batch_helpers_are_allowed_when_exports_are_disabled() {
        let allow = "#[cfg_attr(not(feature = \"bridge-exports\"), allow(dead_code))]";
        let gate = "#[cfg(feature = \"bridge-exports\")]";

        let go = manifest(
            crate::lang::Lang::Go,
            "score.go",
            "package score\n\nfunc Score(text string) float64 { return float64(len(text)) }\n",
            "Score:text",
        );
        let go_rs = generated(&go, |m, api| go_rs(m, api).unwrap());
        for helper in ["batch_in", "batch_strings", "batch_out"] {
            let header = format!("unsafe fn {helper}");
            let at = go_rs
                .find(&header)
                .unwrap_or_else(|| panic!("no {header} in\n{go_rs}"));
            assert!(
                go_rs[..at].ends_with(&format!(
                    "{allow}\n// SAFETY: unsafe to call; callers uphold the contract above.\n"
                )),
                "{helper}: {go_rs}"
            );
        }
        let go_export_attributes = format!(
            "{allow}\n{gate}\n// SAFETY: exported unmangled under a name only rust-anything defines.\n#[unsafe(no_mangle)]\n"
        );
        for export in [
            "rust_anything_b_take_strings",
            "rust_anything_b_Score_new",
            "rust_anything_b_Score_free",
            "rust_anything_b_Score_run",
            "rust_anything_b_Score_rank",
        ] {
            let at = go_rs
                .find(&format!("fn {export}"))
                .unwrap_or_else(|| panic!("no {export} in\n{go_rs}"));
            assert!(
                go_rs[..at].ends_with(&format!(
                    "{go_export_attributes}// SAFETY: callers uphold the contract under `# Safety`.\npub unsafe extern \"C\" "
                )),
                "{export}: {go_rs}"
            );
        }

        let java = manifest(
            crate::lang::Lang::Java,
            "com/example/Score.java",
            "package com.example;\n\npublic final class Score {\n    public static int score(String text) { return text.length(); }\n}\n",
            "score:text",
        );
        let java_rs = generated(&java, |m, api| java_rs(m, api).unwrap());
        for helper in ["batch_strings", "batch_utf16", "batch_int_array"] {
            let header = format!("fn {helper}");
            let at = java_rs
                .find(&header)
                .unwrap_or_else(|| panic!("no {header} in\n{java_rs}"));
            assert!(
                java_rs[..at].ends_with(&format!("{allow}\n")),
                "{helper}: {java_rs}"
            );
        }
        let at = java_rs.find("unsafe fn batch_ref").unwrap();
        assert!(
            java_rs[..at].ends_with(&format!(
                "{allow}\n// SAFETY: unsafe to call; callers uphold the contract above.\n"
            )),
            "batch_ref: {java_rs}"
        );
        for helper in ["batch_jint", "batch_bool"] {
            let header = format!("fn {helper}");
            let at = java_rs
                .find(&header)
                .unwrap_or_else(|| panic!("no {header} in\n{java_rs}"));
            assert!(
                java_rs[..at].ends_with("#[allow(dead_code)]\n"),
                "{helper}: {java_rs}"
            );
        }
        for export in ["nNew", "nFree", "nRun", "nRank"] {
            let at = java_rs
                .find(&format!("fn Java_com_example_ScoreBatch_{export}"))
                .unwrap_or_else(|| panic!("no {export} in\n{java_rs}"));
            assert!(
                java_rs[..at].ends_with(&format!(
                    "{allow}\n{gate}\n// SAFETY: the JNI symbol of `com.example.ScoreBatch.{export}`; nothing else defines it.\n#[unsafe(no_mangle)]\npub extern \"system\" "
                )),
                "{export}: {java_rs}"
            );
        }
    }

    #[test]
    fn native_batch_rust_shims_qualify_helpers_on_param_collisions() {
        let ruby = manifest(
            crate::lang::Lang::Ruby,
            "lib/textkit.rb",
            "module Textkit\n  def self.score(text, opts = [], error = 1, guard = 2)\n    0.0\n  end\nend\n",
            "score:text",
        );
        let port_ruby = "\
/// Port of `score`.
pub fn score(text: String, opts: serde_json::Value, error: i64, guard: i64) -> f64 {
    let _ = opts;
    text.len() as f64 + (error + guard) as f64
}
";
        let api_ruby = crate::codegen::parse_port(port_ruby);
        let rb = ruby_rs(&ruby, &api_ruby).unwrap().0;
        assert!(rb.contains("crate::error(ruby, m)"), "{rb}");
        assert!(rb.contains("crate::guard(ruby, ||"), "{rb}");
        assert!(!rb.contains("|m| error("), "{rb}");
        assert!(!rb.contains(" guard(ruby, ||"), "{rb}");

        let go = manifest(
            crate::lang::Lang::Go,
            "names.go",
            "package names\n\nfunc Score(text string, tag string, run int, fail int, goStr int, batchOut int) float64 {\n\treturn 0\n}\n",
            "Score:text",
        );
        let go_rs_src = generated(&go, |m, api| go_rs(m, api).unwrap());
        assert!(
            go_rs_src.contains("crate::go_str(tag_ptr, tag_len)"),
            "{go_rs_src}"
        );
        assert!(go_rs_src.contains("crate::fail(err,"), "{go_rs_src}");
        assert!(go_rs_src.contains("match crate::run(||"), "{go_rs_src}");
        assert!(go_rs_src.contains("crate::batch_out("), "{go_rs_src}");

        let java = manifest(
            crate::lang::Lang::Java,
            "com/example/Textkit.java",
            "package com.example;\n\npublic final class Textkit {\n    public static int score(String text, String label, boolean flag, int run, int report, int stringArg, int batchRef, int batchBool, int batchJint, int batchIntArray) {\n        return 0;\n    }\n}\n",
            "score:text",
        );
        let java_rs_src = generated(&java, |m, api| java_rs(m, api).unwrap());
        assert!(
            java_rs_src.contains("crate::string_arg(&mut env, &label)"),
            "{java_rs_src}"
        );
        assert!(
            java_rs_src.contains("crate::batch_bool(flag)"),
            "{java_rs_src}"
        );
        assert!(
            java_rs_src.contains(".map(crate::batch_jint)"),
            "{java_rs_src}"
        );
        assert!(
            java_rs_src.contains("crate::report(&mut env, &slot,"),
            "{java_rs_src}"
        );
        assert!(
            java_rs_src.contains("crate::batch_ref(handle)"),
            "{java_rs_src}"
        );
        assert!(java_rs_src.contains("match crate::run(||"), "{java_rs_src}");
        assert!(
            java_rs_src.contains("crate::batch_int_array(&mut env, &order)"),
            "{java_rs_src}"
        );

        let java_str = manifest(
            crate::lang::Lang::Java,
            "com/example/Textkit.java",
            "package com.example;\n\npublic final class Textkit {\n    public static String join(String text, int batchUtf16) {\n        return text;\n    }\n}\n",
            "join:text",
        );
        let java_str_rs = generated(&java_str, |m, api| java_rs(m, api).unwrap());
        assert!(
            java_str_rs.contains("crate::batch_utf16(&mut env, values, &lens)"),
            "{java_str_rs}"
        );
    }

    #[test]
    fn go_and_java_wrappers_avoid_ports_parameter_names() {
        let go_int = manifest(
            crate::lang::Lang::Go,
            "names.go",
            "package names\n\nfunc Spaced(text string, b int, status int, out int, n int, values int, errp int, order int) int {\n\treturn len(text) + b + status + out + n + values + errp + order\n}\n",
            "Spaced:text",
        );
        let go_src = generated(&go_int, |m, api| go_wrapper(m, api).unwrap());
        assert!(
            go_src.contains("func (b_ *SpacedBatch) Run(b int, status int, out int, n int, values int, errp int, order int) []int"),
            "{go_src}"
        );
        assert!(
            go_src.contains("values_ := make([]C.int64_t, b_.n)"),
            "{go_src}"
        );
        assert!(
            go_src.contains(
                "status_ := C.rust_anything_b_Spaced_run(b_.h, C.int64_t(b), C.int64_t(status),"
            ),
            "{go_src}"
        );
        assert!(go_src.contains("out_ := make([]int, b_.n)"), "{go_src}");
        assert!(
            go_src.contains("func (b_ *SpacedBatch) Rank(b int, status int, out int, n int, values int, errp int, order int, min float64)"),
            "{go_src}"
        );
        assert!(
            go_src.contains("order_ := make([]C.uint32_t, b_.n)"),
            "{go_src}"
        );
        assert!(go_src.contains("var n_ C.size_t"), "{go_src}");
        assert!(go_src.contains("var errp_ *C.char"), "{go_src}");

        let go_str = manifest(
            crate::lang::Lang::Go,
            "names.go",
            "package names\n\nfunc JoinText(text string, b int, res int, total int, buf int, lens int, all int, at int) string {\n\treturn text\n}\n",
            "JoinText:text",
        );
        let go_str_src = generated(&go_str, |m, api| go_wrapper(m, api).unwrap());
        assert!(
            go_str_src.contains("var res_ unsafe.Pointer"),
            "{go_str_src}"
        );
        assert!(go_str_src.contains("var total_ C.size_t"), "{go_str_src}");
        assert!(
            go_str_src.contains("buf_ := make([]byte, int(total_))"),
            "{go_str_src}"
        );
        assert!(
            go_str_src.contains("lens_ := make([]C.size_t, b_.n)"),
            "{go_str_src}"
        );
        assert!(go_str_src.contains("all_ := unsafe.String"), "{go_str_src}");
        assert!(go_str_src.contains("at_ := 0"), "{go_str_src}");

        let java_str = manifest(
            crate::lang::Lang::Java,
            "com/example/Textkit.java",
            "package com.example;\n\npublic final class Textkit {\n    public static String spaced(String text, int slot, int lens, int chars, int out, int at, int i, int state, int count, int handle) {\n        return text;\n    }\n}\n",
            "spaced:text",
        );
        let (_, java_src) = generated(&java_str, |m, api| java_files(m, api).unwrap())
            .into_iter()
            .next()
            .unwrap();
        assert!(
            java_src.contains("this.state.lock.readLock().lock();"),
            "{java_src}"
        );
        assert!(java_src.contains("new int[this.count]"), "{java_src}");
        assert!(
            java_src.contains("String[] slot_ = RustAnythingError.slot();"),
            "{java_src}"
        );
        assert!(
            java_src.contains("int[] lens_ = new int[this.count];"),
            "{java_src}"
        );
        assert!(
            java_src.contains("char[] chars_ = nRun(this.state.requireHandle()"),
            "{java_src}"
        );
        assert!(
            java_src.contains("String[] out_ = new String[this.count];"),
            "{java_src}"
        );
        assert!(java_src.contains("int at_ = 0;"), "{java_src}");
        assert!(
            java_src.contains("for (int i_ = 0; i_ < this.count; i_++)"),
            "{java_src}"
        );
        assert!(
            java_src.contains("private static native char[] nRun(long handle_"),
            "{java_src}"
        );
        assert!(
            java_src.contains(", int[] lens_, String[] slot_);"),
            "{java_src}"
        );

        let java_int = manifest(
            crate::lang::Lang::Java,
            "com/example/Textkit.java",
            "package com.example;\n\npublic final class Textkit {\n    public static long score(String text, int slot, int out, int handle, int state) {\n        return text.length();\n    }\n}\n",
            "score:text",
        );
        let (_, java_rank_src) = generated(&java_int, |m, api| java_files(m, api).unwrap())
            .into_iter()
            .next()
            .unwrap();
        assert!(
            java_rank_src.contains("int[] out_ = nRank(this.state.requireHandle()"),
            "{java_rank_src}"
        );
        assert!(
            java_rank_src.contains("private static native int[] nRank(long handle_"),
            "{java_rank_src}"
        );
        assert!(
            java_rank_src.contains(", double min, String[] slot_);"),
            "{java_rank_src}"
        );
    }
}
