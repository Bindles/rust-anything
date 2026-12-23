use std::fs;
use std::path::PathBuf;

use rust_anything::bridge::{Kind, Manifest};
use rust_anything::lang::Lang;
use rust_anything::ts::exports::{ExportedFn, Param};

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "rust-anything-sec-reg-{name}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn csharp_project_allowlists_nullable_and_implicit_usings() {
    let raw = "<Project><PropertyGroup>\
        <Nullable>enable</PropertyGroup><Target Name=\"X\" /><PropertyGroup></Nullable>\
        <ImplicitUsings>bad<Tag/></ImplicitUsings>\
        </PropertyGroup></Project>";
    let xml = rust_anything::codegen_csharp::project("net8.0<bad>", &[], Some(raw));
    assert!(xml.contains("<Nullable>disable</Nullable>"), "{xml}");
    assert!(
        xml.contains("<ImplicitUsings>disable</ImplicitUsings>"),
        "{xml}"
    );
    assert!(
        xml.contains("<TargetFramework>net8.0&lt;bad&gt;</TargetFramework>"),
        "{xml}"
    );
    assert!(!xml.contains("<Target "), "{xml}");
}

#[test]
fn powershell_wrapper_avoids_args_variable_collision_and_sanitizes_unit() {
    let m = Manifest {
        proved: Vec::new(),
        schema: "rust-anything/bridge@1".into(),
        unit: "mod.psm1\nWrite-Host bad".into(),
        crate_name: "ps-rs".into(),
        kind: Kind::Ffi,
        language: Lang::Powershell,
        root: PathBuf::from("."),
        root_written: None,
        exports: vec![ExportedFn {
            name: "Get-ItemVal".into(),
            file: "mod.psm1".into(),
            line: 1,
            params: vec![Param {
                name: "rustAnythingArgs".into(),
                ts_type: "string".into(),
                optional: false,
                rest: false,
                default: None,
                keyword_only: false,
                positional_only: None,
                native_type: None,
            }],
            returns: "string".into(),
            prototype: Some("param([string]$rustAnythingArgs)".into()),
            is_async: false,
            is_generator: false,
            type_params: Vec::new(),
            uses_instanceof: false,
            calls: Vec::new(),
            mutates: Vec::new(),
            prints: false,
            warnings: Vec::new(),
            native_return: None,
            blocker: None,
            whole_module: false,
            throws: vec![],
            throws_imports: vec![],
        }],
        classes: Vec::new(),
        js_only: Vec::new(),
        batches: Vec::new(),
        float_tolerance: None,
        ignore_key_order: false,
        messages: false,
        no_messages: false,
        allocator: Default::default(),
        end_state: None,
        domain: Default::default(),
    };
    let ps = rust_anything::codegen_powershell::wrapper(&m);
    assert!(!ps.contains("\nWrite-Host bad"), "{ps}");
    assert!(
        ps.contains("$rustAnythingArgs_ = [object[]]::new(1)"),
        "{ps}"
    );
    assert!(
        ps.contains("$rustAnythingArgs_[0] = ${rustAnythingArgs}"),
        "{ps}"
    );
}

#[test]
fn error_paths_panics_scans_past_top_cfg_test_module() {
    let port = r#"
#[cfg(test)]
mod _t {
    fn ok() { let _ = Some(1).unwrap(); }
}

pub fn parse(x: Option<i64>) -> Result<i64, String> {
    Ok(x.unwrap())
}
"#;
    let found = rust_anything::error_paths::panics(port);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].function, "parse");
}

#[test]
fn wire_template_enforces_i64_float_bounds_and_255_field_index_cap() {
    let wire_rs = rust_anything::wire::WIRE_RS;
    assert!(
        wire_rs.contains("f >= (i64::MIN as f64)")
            && wire_rs.contains("f < 9_223_372_036_854_775_808.0"),
        "wire::WIRE_RS must bound f64 before casting to i64"
    );
    assert!(
        wire_rs.contains("index < 255"),
        "wire::WIRE_RS must reserve 0xff sentinel for unknown keys in Obj"
    );
}

#[test]
fn powershell_output_type_keeps_array_brackets() {
    let src = r#"
function Get-Names {
    [OutputType([string[]])]
    param([string]$Prefix)
    return @($Prefix)
}
"#;
    let exports = rust_anything::lang::powershell::exports("mod.psm1", src);
    assert_eq!(exports.len(), 1);
    assert_eq!(exports[0].returns, "string[]");
}

#[test]
fn swift_scan_flags_additive_overflow_trap() {
    let src = "public func add(_ a: Int, _ b: Int) -> Int { return a + b }\n";
    let facts = rust_anything::lang::swift::scan(src);
    assert!(
        facts
            .risks
            .iter()
            .any(|(risk, _)| *risk == rust_anything::risks::Risk::SwiftTraps),
        "{:?}",
        facts.risks
    );
}

#[test]
fn kotlin_expression_body_without_return_type_is_blocked() {
    let src = "package demo\nfun add(a: Int, b: Int) = a + b\n";
    let exports = rust_anything::lang::kotlin::exports("Demo.kt", src);
    assert_eq!(exports.len(), 1);
    assert!(
        exports[0].blocker.is_some(),
        "expression body without explicit return type must be blocked: {:?}",
        exports[0]
    );
}

#[test]
fn python_requirements_rejects_parent_traversal() {
    let outer = temp("py-req");
    let repo = outer.join("repo");
    fs::create_dir_all(&repo).unwrap();
    fs::write(outer.join("secret.txt"), "leaked-pkg==1.0\n").unwrap();
    fs::write(
        repo.join("requirements.txt"),
        "-r ../secret.txt\nrequests==2.31.0\n",
    )
    .unwrap();
    fs::write(repo.join("app.py"), "import requests\n").unwrap();
    let ws = rust_anything::lang::python::discover(&repo).unwrap();
    let all_deps: Vec<&str> = ws
        .packages
        .iter()
        .flat_map(|p| p.deps.iter().map(String::as_str))
        .collect();
    assert!(all_deps.contains(&"requests"), "{all_deps:?}");
    assert!(!all_deps.contains(&"leaked-pkg"), "{all_deps:?}");
    let _ = fs::remove_dir_all(&outer);
}

#[test]
fn tsconfig_cyclic_extends_and_wildcard_paths_are_safe() {
    let dir = temp("tsconfig");
    fs::write(
        dir.join("tsconfig.json"),
        r#"{
            "extends": ["./tsconfig.json", "./tsconfig.json", "./tsconfig.json", "./tsconfig.json"],
            "compilerOptions": { "paths": { "*": ["src/*"] } }
        }"#,
    )
    .unwrap();
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(
        dir.join("package.json"),
        r#"{"name":"demo","dependencies":{"lodash":"^4.0.0"}}"#,
    )
    .unwrap();
    fs::write(
        dir.join("src/index.ts"),
        "import { debounce } from 'lodash';\nexport function f(x: number): number { return x + 1; }\n",
    )
    .unwrap();
    let report = rust_anything::analyze::analyze(&dir).unwrap();
    assert!(
        report.dependencies.iter().any(|d| d.name == "lodash"),
        "wildcard tsconfig paths must not hide npm deps: {:?}",
        report.dependencies
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn generated_go_java_python_templates_include_safety_guards() {
    assert!(
        rust_anything::codegen_py::PYCONV_RS.contains("CycleGuard"),
        "PYCONV_RS must detect cyclic Python containers"
    );
    let m_c = Manifest {
        proved: Vec::new(),
        schema: "rust-anything/bridge@1".into(),
        unit: "m.c".into(),
        crate_name: "m-rs".into(),
        kind: Kind::CAbi,
        language: Lang::C,
        root: PathBuf::from("."),
        root_written: None,
        exports: vec![ExportedFn {
            name: "hash".into(),
            file: "m.c".into(),
            line: 1,
            params: vec![
                Param {
                    name: "buf".into(),
                    ts_type: "bytes".into(),
                    optional: false,
                    rest: false,
                    default: None,
                    keyword_only: false,
                    positional_only: None,
                    native_type: Some("const uint8_t *".into()),
                },
                Param {
                    name: "len".into(),
                    ts_type: "len:0".into(),
                    optional: false,
                    rest: false,
                    default: None,
                    keyword_only: false,
                    positional_only: None,
                    native_type: Some("size_t".into()),
                },
            ],
            returns: "number".into(),
            prototype: Some("uint32_t hash(const uint8_t *buf, size_t len)".into()),
            is_async: false,
            is_generator: false,
            type_params: Vec::new(),
            uses_instanceof: false,
            calls: Vec::new(),
            mutates: Vec::new(),
            prints: false,
            warnings: Vec::new(),
            native_return: Some("uint32_t".into()),
            blocker: None,
            whole_module: false,
            throws: vec![],
            throws_imports: vec![],
        }],
        classes: Vec::new(),
        js_only: Vec::new(),
        batches: Vec::new(),
        float_tolerance: None,
        ignore_key_order: false,
        messages: false,
        no_messages: false,
        allocator: Default::default(),
        end_state: None,
        domain: Default::default(),
    };
    let c_lib = rust_anything::codegen_c::lib_rs(&m_c, "");
    assert!(
        c_lib.contains("len > isize::MAX as usize"),
        "C FFI lib_rs must reject len > isize::MAX before slice::from_raw_parts:\n{c_lib}"
    );
    let mut m_buffer = m_c.clone();
    m_buffer.exports[0].params[0].ts_type = "buffer".into();
    m_buffer.exports[0].params[0].native_type = Some("uint8_t *".into());
    let c_shadow = rust_anything::codegen_c::shadow_c(&m_buffer);
    let copies: Vec<&str> = c_shadow.lines().filter(|l| l.contains("memcpy(")).collect();
    assert!(
        c_shadow.contains("unsigned char *copy_buf = (buf && len_buf) ? malloc(len_buf) : NULL;")
            && !copies.is_empty()
            && copies.iter().all(|l| l
                .trim_start()
                .starts_with("if (copy_buf) memcpy(copy_buf, buf, len_buf);")),
        "C shadow must guard NULL pointers before memcpy:\n{c_shadow}"
    );

    let fallible_api = rust_anything::codegen::PortApi {
        functions: vec![rust_anything::codegen::PortFn {
            js_name: "parse".into(),
            rust_name: "parse".into(),
            params: vec![("s".into(), "String".into())],
            ret: "String".into(),
            fallible: true,
            is_async: false,
        }],
        ..Default::default()
    };
    let m_py = Manifest {
        proved: Vec::new(),
        kind: Kind::Pyo3,
        language: Lang::Python,
        exports: vec![ExportedFn {
            name: "parse".into(),
            file: "m.py".into(),
            line: 1,
            params: vec![Param {
                name: "s".into(),
                ts_type: "string".into(),
                optional: false,
                rest: false,
                default: None,
                keyword_only: false,
                positional_only: None,
                native_type: None,
            }],
            returns: "string".into(),
            prototype: None,
            whole_module: false,
            throws: vec![],
            throws_imports: vec![],
            is_async: false,
            is_generator: false,
            type_params: Vec::new(),
            uses_instanceof: false,
            calls: Vec::new(),
            mutates: Vec::new(),
            prints: false,
            warnings: Vec::new(),
            native_return: None,
            blocker: None,
        }],
        ..m_c.clone()
    };
    let py_lib = rust_anything::codegen_py::lib_rs(
        &m_py,
        &fallible_api,
        &rust_anything::codegen::Modules {
            utf16: false,
            js: false,
        },
    )
    .unwrap();
    // Match each guard with its own import, regardless of whitespace and
    // whether the match arm uses a block. Counting the two independently
    // would allow an inverted guard or a swapped fallback arm to pass.
    let compact: String = py_lib.split_whitespace().collect();
    assert_eq!(compact.matches("getattr(\"modules\")").count(), 2);
    let lookup = "py.import(module).ok()?.into_any()";
    assert_eq!(compact.matches(lookup).count(), 2);
    let arms: Vec<_> = compact
        .split("Err(_)ifORIGINAL_PACKAGES.contains(&top)||IMPORTED_MODULES.contains(&module)=>")
        .skip(1)
        .collect();
    assert_eq!(arms.len(), 2);
    for arm in arms {
        assert!(
            arm.strip_prefix('{').unwrap_or(arm).starts_with(lookup),
            "the allow-list must guard the import itself"
        );
    }

    let m_java = Manifest {
        proved: Vec::new(),
        kind: Kind::Ffi,
        language: Lang::Java,
        exports: m_py.exports.clone(),
        ..m_c
    };
    let java_rs = rust_anything::codegen_java::typed_rs(&m_java, &fallible_api);
    assert!(
        java_rs.contains("exception_check"),
        "Java JNI codegen must check for pending exceptions before further JNI calls"
    );
}

#[test]
fn rust_literal_accepts_uppercase_exponent_floats() {
    assert_eq!(
        rust_anything::codegen_py::rust_literal("1E-5").as_deref(),
        Some("1E-5_f64")
    );
    assert_eq!(
        rust_anything::codegen_py::rust_literal("1E5").as_deref(),
        Some("1E5_f64")
    );
    assert_eq!(
        rust_anything::codegen_py::rust_literal("-2.5E+3").as_deref(),
        Some("-2.5E+3")
    );
}
