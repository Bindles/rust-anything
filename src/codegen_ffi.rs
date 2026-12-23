//! The JSON bridge for Go, Ruby and Java: the port is plain Rust over serde types, and one
//! dispatcher takes a function name and its arguments as JSON and answers
//! `{"ok": value}`, `{"error": message}` or `{"panic": message}`.
//!
//! Go and Ruby reach the dispatcher through two C functions, `rust_anything_call` and
//! `rust_anything_free`; Java through one JNI method. The language side is a generated wrapper with
//! the original names and signatures, so callers do not change.

use crate::MIN_RUST;
use std::fmt::Write as _;

use crate::bridge::Manifest;
use crate::codegen::{PortApi, PortFn};
use crate::lang::Lang;

/// The Cargo feature that owns the process-global native bridge symbols. It is on by default for
/// a standalone bridge; crates used as Rust dependencies disable default features so only the
/// final bridge exports them (and owns its allocator).
pub const BRIDGE_EXPORTS: &str = "bridge-exports";

/// How a wrapper class or package names the JNI entry point: `rust-anything.<Lib>Native`.
pub fn java_native_class(m: &Manifest) -> String {
    let mut out = String::new();
    for part in m.lib_name().split('_') {
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    format!("{out}Native")
}

fn arg_expr(ty: &str, i: usize) -> String {
    match ty.trim().strip_prefix("&mut ").unwrap_or(ty.trim()) {
        "f64" => format!("num(args, {i})?"),
        "Option<f64>" => format!("opt_num(args, {i})?"),
        "Vec<f64>" => format!("num_vec(args, {i})?"),
        "Option<Vec<f64>>" => format!("opt_num_vec(args, {i})?"),
        _ => format!("arg(args, {i})?"),
    }
}

fn out_expr(f: &PortFn) -> &'static str {
    match f.ret.as_str() {
        "f64" => "out_num(out)",
        "Option<f64>" => "out.map_or(Value::Null, out_num)",
        "Vec<f64>" => "Value::Array(out.into_iter().map(out_num).collect())",
        "Option<Vec<f64>>" => {
            "out.map_or(Value::Null, |v| Value::Array(v.into_iter().map(out_num).collect()))"
        }
        "()" => "Value::Null",
        _ => "serde_json::to_value(out).map_err(|e| e.to_string())?",
    }
}

/// A port value as JSON, by its type: floats keep NaN, infinities and -0.
fn json_of(ty: &str, x: &str) -> String {
    match ty.trim() {
        "f64" => format!("out_num({x})"),
        "Option<f64>" => format!("{x}.map_or(Value::Null, out_num)"),
        "Vec<f64>" => format!("Value::Array({x}.iter().map(|n| out_num(*n)).collect())"),
        "Option<Vec<f64>>" => format!(
            "{x}.as_ref().map_or(Value::Null, |v| Value::Array(v.iter().map(|n| out_num(*n)).collect()))"
        ),
        _ => format!("serde_json::to_value({x}).map_err(|e| e.to_string())?"),
    }
}

/// The local an argument is read into: `ra0`, `ra1`, ... The name is the generator's, not the
/// port's, so a parameter the caller named cannot take it. A port parameter called `args` used to
/// be the binder too, which hid the dispatcher's own argument slice for every argument read after
/// it, and one called `arg` hid the helper that reads an argument: the crate did not compile.
fn binder(index: usize) -> String {
    format!("ra{index}")
}

/// The arm of a function whose port changes arguments or prints: it answers
/// `{"ret", "after": [changed arguments], "error", "stdout"}` as one value, so the wrapper can
/// hand each part back to its caller.
fn effects_arm(f: &PortFn) -> String {
    let visible = f.visible();
    // The sink of what the port prints is the one binder past the caller's arguments.
    let sink = binder(visible.len());
    let mut next = 0;
    let binders: Vec<String> = f
        .params
        .iter()
        .map(|(n, t)| {
            if PortFn::is_stdout_sink(n, t) {
                sink.clone()
            } else {
                let name = binder(next);
                next += 1;
                name
            }
        })
        .collect();
    let mut body = String::new();
    for (i, (_, t, mutable)) in visible.iter().enumerate() {
        let _ = writeln!(
            body,
            "            let {}{} = {};",
            if *mutable { "mut " } else { "" },
            binder(i),
            arg_expr(t, i)
        );
    }
    if f.prints() {
        let _ = writeln!(body, "            let mut {sink} = String::new();");
    }
    let args: Vec<String> = binders
        .iter()
        .zip(&f.params)
        .map(|(b, (_, t))| {
            if t.trim_start().starts_with("&mut ") {
                format!("&mut {b}")
            } else {
                b.clone()
            }
        })
        .collect();
    let call = format!("port::{}({})", f.rust_name, args.join(", "));
    let call = if f.fallible {
        call
    } else {
        format!("Ok::<_, String>({call})")
    };
    let unit = f.ret.trim() == "()";
    let ok = if unit {
        "Value::Null".to_string()
    } else {
        json_of(&f.ret, "out")
    };
    let _ = writeln!(
        body,
        "            let (ret, error): (Value, Option<String>) = match {call} {{\n                \
         Ok({}) => ({ok}, None),\n                Err(e) => (Value::Null, Some(e)),\n            }};",
        if unit { "_" } else { "out" }
    );
    let after: Vec<String> = visible
        .iter()
        .enumerate()
        .filter(|(_, (_, _, m))| *m)
        .map(|(i, (_, t, _))| json_of(t, &binder(i)))
        .collect();
    let _ = writeln!(
        body,
        "            Ok(json!({{\"ret\": ret, \"after\": [{}], \"error\": error, \"stdout\": {}}}))",
        after.join(", "),
        if f.prints() { sink.as_str() } else { "\"\"" }
    );
    format!("        \"{}\" => {{\n{body}        }}\n", f.js_name)
}

pub fn lib_rs(m: &Manifest, api: &PortApi) -> String {
    let mut arms = String::new();
    for f in &api.functions {
        if f.has_effects() {
            arms.push_str(&effects_arm(f));
            continue;
        }
        let args: Vec<String> = f
            .params
            .iter()
            .enumerate()
            .map(|(i, (_, t))| arg_expr(t, i))
            .collect();
        let call = format!("port::{}({})", f.rust_name, args.join(", "));
        let call = if f.fallible { format!("{call}?") } else { call };
        let binding = if f.ret == "()" {
            "let () ="
        } else {
            "let out ="
        };
        let _ = writeln!(
            arms,
            "        \"{name}\" => {{\n            {binding} {call};\n            Ok({out})\n        }}",
            name = f.js_name,
            out = out_expr(f),
        );
    }
    // With no argument to read in any arm, a plain `args` fails the gate's `clippy -D warnings`.
    let dispatch_args = if api.functions.iter().all(|f| f.visible().is_empty()) {
        "_args"
    } else {
        "args"
    };
    let entry = if matches!(m.language, Lang::Java | Lang::Kotlin) {
        format!(
            r#"
/// `static native String call(String name, String args)` of `rustanything.{class}`.
#[cfg_attr(not(feature = "bridge-exports"), allow(dead_code))]
#[cfg(feature = "bridge-exports")]
// SAFETY: the JNI symbol name of that method; nothing else defines it.
#[unsafe(no_mangle)]
pub extern "system" fn Java_rustanything_{mangled}_call<'local>(
    mut env: jni::JNIEnv<'local>,
    _class: jni::objects::JClass<'local>,
    name: jni::objects::JString<'local>,
    args: jni::objects::JString<'local>,
) -> jni::sys::jstring {{
    let read = |env: &mut jni::JNIEnv<'local>, s: &jni::objects::JString<'local>| -> String {{
        env.get_string(s).map(Into::into).unwrap_or_default()
    }};
    let name = read(&mut env, &name);
    let args = read(&mut env, &args);
    env.new_string(call_json(&name, &args))
        .map_or(std::ptr::null_mut(), jni::objects::JString::into_raw)
}}
"#,
            class = java_native_class(m),
            mangled = crate::codegen_java::mangle_jni_component(&java_native_class(m)),
        )
    } else {
        r#"
/// The C entry point: `char *rust_anything_call(const char *name, const char *args)`. Free the
/// answer with `rust_anything_free`.
///
/// # Safety
///
/// `name` and `args` must be NUL-terminated strings, valid for the call.
#[cfg_attr(not(feature = "bridge-exports"), allow(dead_code))]
#[cfg(feature = "bridge-exports")]
// SAFETY: exported unmangled under a name only rust-anything defines.
#[unsafe(no_mangle)]
// SAFETY: callers uphold the contract under `# Safety`.
pub unsafe extern "C" fn rust_anything_call(name: *const c_char, args: *const c_char) -> *mut c_char {
    let text = |ptr: *const c_char| -> String {
        if ptr.is_null() {
            return String::new();
        }
        // SAFETY: the caller passes NUL-terminated strings that live for the call (see above).
        unsafe { CStr::from_ptr(ptr) }.to_string_lossy().into_owned()
    };
    let answer = call_json(&text(name), &text(args));
    // A JSON text never contains NUL: serde_json escapes it as \u0000.
    CString::new(answer).map_or(std::ptr::null_mut(), CString::into_raw)
}

/// Frees an answer of `rust_anything_call`.
///
/// # Safety
///
/// `ptr` must come from `rust_anything_call` and not be freed before; NULL is ignored.
#[cfg_attr(not(feature = "bridge-exports"), allow(dead_code))]
#[cfg(feature = "bridge-exports")]
// SAFETY: exported unmangled under a name only rust-anything defines.
#[unsafe(no_mangle)]
// SAFETY: callers uphold the contract under `# Safety`.
pub unsafe extern "C" fn rust_anything_free(ptr: *mut c_char) {
    if !ptr.is_null() {
        // SAFETY: `ptr` was made by `CString::into_raw` in `rust_anything_call` (see above).
        drop(unsafe { CString::from_raw(ptr) });
    }
}
"#
        .to_string()
    };
    let imports = if matches!(m.language, Lang::Java | Lang::Kotlin) {
        "use serde_json::{Value, json};\n"
    } else {
        "use std::ffi::{CStr, CString, c_char};\n\nuse serde_json::{Value, json};\n"
    };
    format!(
        r#"//! The {lang} bridge for `{unit}`, generated by rust-anything from `src/port.rs`: a JSON
//! dispatcher over the port, and its entry point. Regenerate with `rust-anything refresh`.

#[cfg_attr(not(feature = "bridge-exports"), allow(unused_imports))]
{imports}
pub mod port;

/// Argument `i`, decoded from JSON into the port's parameter type.
#[allow(dead_code)]
fn arg<T: serde::de::DeserializeOwned>(args: &[Value], i: usize) -> Result<T, String> {{
    serde_json::from_value(args.get(i).cloned().unwrap_or(Value::Null))
        .map_err(|e| format!("argument {{i}}: {{e}}"))
}}

/// A float argument: JSON has no NaN or infinities, so they arrive as `{{"$num": "NaN"}}`.
#[allow(dead_code)]
fn num(args: &[Value], i: usize) -> Result<f64, String> {{
    match args.get(i) {{
        Some(Value::Object(o)) => match o.get("$num").and_then(Value::as_str) {{
            Some("NaN") => Ok(f64::NAN),
            Some("Infinity") => Ok(f64::INFINITY),
            Some("-Infinity") => Ok(f64::NEG_INFINITY),
            Some("-0") => Ok(-0.0),
            _ => Err(format!("argument {{i}}: not a number")),
        }},
        _ => arg(args, i),
    }}
}}

#[allow(dead_code)]
fn num_vec(args: &[Value], i: usize) -> Result<Vec<f64>, String> {{
    match args.get(i) {{
        Some(Value::Array(items)) => (0..items.len()).map(|j| num(items, j)).collect(),
        _ => arg(args, i),
    }}
}}

#[allow(dead_code)]
fn opt_num_vec(args: &[Value], i: usize) -> Result<Option<Vec<f64>>, String> {{
    match args.get(i) {{
        None | Some(Value::Null) => Ok(None),
        Some(_) => num_vec(args, i).map(Some),
    }}
}}

#[allow(dead_code)]
fn opt_num(args: &[Value], i: usize) -> Result<Option<f64>, String> {{
    match args.get(i) {{
        None | Some(Value::Null) => Ok(None),
        Some(_) => num(args, i).map(Some),
    }}
}}

#[allow(dead_code)]
fn out_num(x: f64) -> Value {{
    if x.is_nan() {{
        json!({{"$num": "NaN"}})
    }} else if x.is_infinite() {{
        json!({{"$num": if x > 0.0 {{ "Infinity" }} else {{ "-Infinity" }}}})
    }} else if x == 0.0 && x.is_sign_negative() {{
        json!({{"$num": "-0"}})
    }} else {{
        json!(x)
    }}
}}

#[cfg_attr(not(feature = "bridge-exports"), allow(dead_code))]
fn dispatch(name: &str, {dispatch_args}: &[Value]) -> Result<Value, String> {{
    match name {{
{arms}        _ => Err(format!("no function `{{name}}`")),
    }}
}}

/// Runs `name` on the JSON array `args`; never unwinds into the caller.
#[cfg_attr(not(feature = "bridge-exports"), allow(dead_code))]
pub fn call_json(name: &str, args: &str) -> String {{
    let result = std::panic::catch_unwind(|| {{
        let args: Vec<Value> = serde_json::from_str(args).map_err(|e| e.to_string())?;
        dispatch(name, &args)
    }});
    match result {{
        Ok(Ok(value)) => json!({{"ok": value}}),
        Ok(Err(message)) => json!({{"error": message}}),
        Err(panic) => {{
            let message = panic
                .downcast_ref::<&str>()
                .map(ToString::to_string)
                .or_else(|| panic.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "panic".into());
            json!({{"panic": message}})
        }}
    }}
    .to_string()
}}
{entry}"#,
        lang = m.language.name(),
        unit = m.unit,
    )
}

pub fn cargo_toml(m: &Manifest) -> String {
    let (crate_types, extra) = match m.language {
        Lang::Java | Lang::Kotlin => ("\"cdylib\", \"rlib\"", "jni = \"0.21\"\n"),
        Lang::Go => ("\"cdylib\", \"rlib\"", ""),
        _ => ("\"cdylib\", \"staticlib\", \"rlib\"", ""),
    };
    // Ruby hashes and Java's LinkedHashMap keep insertion order; Go's encoder sorts map keys.
    // `float_roundtrip`: the default float parser can be off by one ULP.
    let serde_json = if m.language == Lang::Go {
        "serde_json = { version = \"1\", features = [\"float_roundtrip\"] }\n"
    } else {
        "serde_json = { version = \"1\", features = [\"preserve_order\", \"float_roundtrip\"] }\n"
    };
    let release = if m.language == Lang::Swift {
        "lto = true\noverflow-checks = true\n"
    } else {
        "lto = true\n"
    };
    format!(
        "[package]\nname = \"{}\"\nversion = \"0.1.0\"\nedition = \"2024\"\nrust-version = \"{MIN_RUST}\"\npublish = false\n\
         description = {}\n\n\
         [lib]\ncrate-type = [{crate_types}]\n\n[features]\n# A path dependency must not export the process-global bridge symbols or own its allocator.\n# Use `default-features = false` on that dependency.\ndefault = [\"{BRIDGE_EXPORTS}\"]\n{BRIDGE_EXPORTS} = []\n\n[dependencies]\nserde = {{ version = \"1\", features = [\"derive\"] }}\n\
         {serde_json}{extra}\n[profile.release]\n{release}\n[lints.clippy]\nall = {{ level = \"warn\", priority = -1 }}\n\n[lints.rust]\nunused_lifetimes = \"warn\"\ntrivial_numeric_casts = \"warn\"\n",
        m.crate_name,
        crate::codegen::description(m)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(crate_name: &str) -> Manifest {
        Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: std::path::PathBuf::new(),
            root_written: None,
            unit: "unit".into(),
            language: Lang::Java,
            kind: crate::bridge::Kind::Ffi,
            crate_name: crate_name.into(),
            exports: Vec::new(),
            classes: Vec::new(),
            js_only: Vec::new(),
            batches: Vec::new(),
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        }
    }

    fn port_fn(params: Vec<(&str, &str)>, ret: &str) -> PortFn {
        PortFn {
            js_name: "test".into(),
            rust_name: "test".into(),
            params: params
                .into_iter()
                .map(|(n, t)| (n.into(), t.into()))
                .collect(),
            ret: ret.into(),
            fallible: false,
            is_async: false,
        }
    }

    #[test]
    fn test_java_native_class() {
        // Multi-part name (hyphenated and underscored)
        let m1 = manifest("text-kit-rs");
        assert_eq!(java_native_class(&m1), "TextKitRsNative");

        let m2 = manifest("my_awesome_tool");
        assert_eq!(java_native_class(&m2), "MyAwesomeToolNative");

        // Doubled underscore (or doubled hyphen)
        let m3 = manifest("foo__bar");
        assert_eq!(java_native_class(&m3), "FooBarNative");

        let m4 = manifest("double--hyphen__lib");
        assert_eq!(java_native_class(&m4), "DoubleHyphenLibNative");

        // Single part
        let m5 = manifest("simple");
        assert_eq!(java_native_class(&m5), "SimpleNative");
    }

    #[test]
    fn native_bridge_exports_are_on_by_default_and_can_be_disabled() {
        let mut m = manifest("unit-rs");
        m.language = Lang::Go;
        let cargo = cargo_toml(&m);
        let doc = cargo.parse::<toml_edit::DocumentMut>().unwrap();
        assert_eq!(
            doc["features"]["default"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(toml_edit::Value::as_str)
                .collect::<Vec<_>>(),
            [BRIDGE_EXPORTS]
        );
        assert!(doc["features"].get(BRIDGE_EXPORTS).is_some(), "{cargo}");

        let lib = lib_rs(&m, &PortApi::default());
        assert!(
            !lib.contains("#![cfg_attr(not(feature = \"bridge-exports\")"),
            "{lib}"
        );
        assert!(
            lib.contains(
                "#[cfg_attr(not(feature = \"bridge-exports\"), allow(unused_imports))]\nuse "
            ),
            "{lib}"
        );
        assert!(
            lib.contains(
                "pub mod port;\n\n/// Argument `i`, decoded from JSON into the port's parameter type.\n#[allow(dead_code)]"
            ),
            "{lib}"
        );
        for symbol in ["rust_anything_call", "rust_anything_free"] {
            let at = lib.find(&format!("fn {symbol}")).unwrap();
            assert!(
                lib[..at].ends_with(
                    "#[cfg(feature = \"bridge-exports\")]\n// SAFETY: exported unmangled under a name only rust-anything defines.\n#[unsafe(no_mangle)]\n// SAFETY: callers uphold the contract under `# Safety`.\npub unsafe extern \"C\" "
                ),
                "{symbol}: {lib}"
            );
        }
    }

    #[test]
    fn test_arg_expr() {
        let f = port_fn(
            vec![
                ("a", "f64"),
                ("b", "Option<f64>"),
                ("c", "Vec<f64>"),
                ("d", "Option<Vec<f64>>"),
                ("e", "String"),
                ("f", "i32"),
            ],
            "()",
        );

        let expr = |i: usize| arg_expr(&f.params[i].1, i);
        assert_eq!(expr(0), "num(args, 0)?");
        assert_eq!(expr(1), "opt_num(args, 1)?");
        assert_eq!(expr(2), "num_vec(args, 2)?");
        assert_eq!(expr(3), "opt_num_vec(args, 3)?");
        assert_eq!(expr(4), "arg(args, 4)?");
        assert_eq!(expr(5), "arg(args, 5)?");
    }

    #[test]
    fn test_out_expr() {
        let f_f64 = port_fn(vec![], "f64");
        assert_eq!(out_expr(&f_f64), "out_num(out)");

        let f_opt_f64 = port_fn(vec![], "Option<f64>");
        assert_eq!(out_expr(&f_opt_f64), "out.map_or(Value::Null, out_num)");

        let f_vec_f64 = port_fn(vec![], "Vec<f64>");
        assert_eq!(
            out_expr(&f_vec_f64),
            "Value::Array(out.into_iter().map(out_num).collect())"
        );

        let f_unit = port_fn(vec![], "()");
        assert_eq!(out_expr(&f_unit), "Value::Null");

        let f_string = port_fn(vec![], "String");
        assert_eq!(
            out_expr(&f_string),
            "serde_json::to_value(out).map_err(|e| e.to_string())?"
        );

        let f_custom = port_fn(vec![], "MyStruct");
        assert_eq!(
            out_expr(&f_custom),
            "serde_json::to_value(out).map_err(|e| e.to_string())?"
        );

        let f_opt_vec = port_fn(vec![], "Option<Vec<f64>>");
        assert!(out_expr(&f_opt_vec).contains("out_num"));
    }

    #[test]
    fn dispatch_marks_its_arguments_unused_only_when_no_function_reads_one() {
        // #2921: `args` that no arm reads fails the gate's `clippy -D warnings`.
        let lib = |functions: Vec<PortFn>| {
            let api = PortApi {
                functions,
                ..Default::default()
            };
            lib_rs(&manifest("unit-rs"), &api)
        };
        let unused = "fn dispatch(name: &str, _args: &[Value])";
        let used = "fn dispatch(name: &str, args: &[Value])";
        let plain = || port_fn(vec![], "i64");
        // The text a port prints is no argument of its caller.
        let prints = || port_fn(vec![("stdout", "&mut String")], "()");
        assert!(lib(vec![plain()]).contains(unused));
        assert!(lib(vec![plain(), prints()]).contains(unused));
        assert!(lib(vec![plain(), port_fn(vec![("a", "i64")], "i64")]).contains(used));
        let both = vec![("a", "i64"), ("stdout", "&mut String")];
        assert!(lib(vec![port_fn(both, "()")]).contains(used));
    }

    #[test]
    fn effects_arm_reads_each_argument_by_its_own_type_and_keeps_nan() {
        let f = port_fn(
            vec![
                ("stdout", "&mut String"),
                ("xs", "&mut Vec<f64>"),
                ("k", "Option<f64>"),
                ("o", "&mut Option<f64>"),
            ],
            "Option<Vec<f64>>",
        );
        let arm = effects_arm(&f);
        assert!(
            arm.contains(&format!("let mut {} = num_vec(args, 0)?;", binder(0))),
            "{arm}"
        );
        assert!(
            arm.contains(&format!("let {} = opt_num(args, 1)?;", binder(1))),
            "{arm}"
        );
        assert!(
            arm.contains(&format!("let mut {} = opt_num(args, 2)?;", binder(2))),
            "{arm}"
        );
        assert!(!arm.contains("serde_json::to_value"), "{arm}");
    }

    #[test]
    fn an_argument_binder_never_takes_the_ports_own_parameter_name() {
        // Family of #1775: the binder used to be the port's parameter name. A port parameter
        // named `args` hid the dispatcher's argument slice for every argument read after it, and
        // one named `arg` (or `num`) hid the helper that reads it, so the crate did not compile:
        // `let mut args = arg(args, 0)?; let sep = arg(args, 1)?;` passed the first argument
        // where the list was expected.
        for taken in ["args", "arg", "num", "out", "stdout"] {
            let f = port_fn(
                vec![(taken, "&mut Vec<String>"), ("sep", "String")],
                "String",
            );
            let arm = effects_arm(&f);
            for (name, _) in &f.params {
                assert!(
                    !arm.contains(&format!("let {name} = ")),
                    "`{name}` is a binder again: {arm}"
                );
                assert!(
                    !arm.contains(&format!("let mut {name} = ")),
                    "`{name}` is a binder again: {arm}"
                );
            }
            assert!(
                arm.contains(&format!("let mut {} = arg(args, 0)?;", binder(0))),
                "{arm}"
            );
            assert!(
                arm.contains(&format!("let {} = arg(args, 1)?;", binder(1))),
                "{arm}"
            );
            assert!(
                arm.contains(&format!("port::test(&mut {}, {})", binder(0), binder(1))),
                "{arm}"
            );
        }
    }
}
