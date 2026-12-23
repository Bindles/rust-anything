//! The C# side of the JSON bridge: a wrapper with the original classes and signatures under
//! `<namespace>.Rust`, each method calling the Rust library through P/Invoke, and the driver that
//! records the original and diffs the wrapper.

use std::fmt::Write as _;

use crate::bridge::Manifest;
use crate::ts::exports::ExportedFn;

pub fn wrapper_path(m: &Manifest) -> String {
    format!("cs/{}.cs", crate::codegen_ruby::camel(&m.lib_name()))
}

pub fn native_class(m: &Manifest) -> String {
    format!("{}Native", crate::codegen_ruby::camel(&m.lib_name()))
}

fn codec_class(m: &Manifest) -> String {
    format!("{}Codec", crate::codegen_ruby::camel(&m.lib_name()))
}

/// `(namespace, class, method)` of an exported static method, from its prototype
/// (`Acme.Text.Slug.Slugify(string text)`).
pub fn qualified(f: &ExportedFn) -> (String, String, String) {
    let proto = f.prototype.as_deref().unwrap_or(&f.name);
    let head = proto.split('(').next().unwrap_or(proto).trim();
    let (class, method) = head.rsplit_once('.').unwrap_or(("", head));
    let (ns, class) = class.rsplit_once('.').unwrap_or(("", class));
    (ns.to_string(), class.to_string(), method.to_string())
}

/// The namespace of the wrapper classes for an original namespace.
pub fn rust_namespace(ns: &str) -> String {
    if ns.is_empty() {
        "Rust".into()
    } else {
        format!("{ns}.Rust")
    }
}

/// Unique `<original>.Rust` namespaces produced for a C# unit's exports, in source order.
pub fn rust_namespaces(m: &Manifest) -> Vec<String> {
    let mut out = Vec::new();
    for f in &m.exports {
        let rns = rust_namespace(&qualified(f).0);
        if !out.contains(&rns) {
            out.push(rns);
        }
    }
    if out.is_empty() {
        out.push("Rust".into());
    }
    out
}

/// Backticked list of wrapper namespaces for the wrapper header, README, and `shadow` refusal.
pub fn rust_namespaces_text(m: &Manifest) -> String {
    let namespaces: Vec<String> = rust_namespaces(m)
        .into_iter()
        .map(|ns| format!("`{ns}`"))
        .collect();
    match namespaces.len() {
        0 => "`Rust`".into(),
        1 => namespaces[0].clone(),
        2 => format!("{} and {}", namespaces[0], namespaces[1]),
        n => format!(
            "{} and {}",
            namespaces[..n - 1].join(", "),
            namespaces[n - 1]
        ),
    }
}

fn alias_example(m: &Manifest) -> Option<String> {
    m.exports.iter().find_map(|f| {
        let (ns, class, _) = qualified(f);
        if class.is_empty() {
            return None;
        }
        let rns = rust_namespace(&ns);
        Some(format!("using {class} = {rns}.{class};"))
    })
}

/// The name the CLR uses for a C# identifier path: `@class` compiles to `class`, and each
/// namespace segment is a separate identifier.
fn reflection_name(name: &str) -> String {
    name.split('.')
        .map(|part| part.strip_prefix('@').unwrap_or(part))
        .collect::<Vec<_>>()
        .join(".")
}

/// `{ name: { original: "Ns.Class", rust: "Ns.Rust.Class", method } }` for the driver.
pub fn targets(m: &Manifest) -> serde_json::Value {
    serde_json::Value::Object(
        m.exports
            .iter()
            .map(|f| {
                let (ns, class, method) = qualified(f);
                let class = reflection_name(&class);
                let join = |ns: &str| {
                    let ns = reflection_name(ns);
                    if ns.is_empty() {
                        class.clone()
                    } else {
                        format!("{ns}.{class}")
                    }
                };
                (
                    f.name.clone(),
                    serde_json::json!({
                        "original": join(&ns),
                        "rust": join(&rust_namespace(&ns)),
                        "method": reflection_name(&method),
                    }),
                )
            })
            .collect(),
    )
}

fn usings(m: &Manifest) -> Vec<String> {
    let mut files: Vec<&str> = m.exports.iter().map(|f| f.file.as_str()).collect();
    files.sort_unstable();
    files.dedup();
    let mut owned_files: Vec<String> = files.iter().map(|file| (*file).to_string()).collect();
    owned_files.extend(m.js_only.iter().map(|function| function.file.clone()));
    owned_files.sort_unstable();
    owned_files.dedup();
    let alias_collisions =
        crate::lang::csharp::discover_unit_alias_collisions(&m.root, &owned_files);
    let mut out: Vec<String> = Vec::new();
    let mut aliases = std::collections::HashSet::new();
    for file in files {
        let text = std::fs::read_to_string(m.root.join(file)).unwrap_or_default();
        for line in crate::lang::csharp::using_directives(&text) {
            let parsed = crate::lang::csharp::parse_using_directive(&line);
            if parsed.as_ref().is_some_and(|directive| directive.global) {
                continue;
            }
            if let Some(identity) = parsed.and_then(|directive| directive.alias) {
                let needed =
                    crate::lang::csharp::alias_needed_by_exports(file, &identity.0, &m.exports);
                if needed
                    && !alias_collisions.wrapper().contains(&identity.0)
                    && aliases.insert(identity)
                {
                    out.push(line);
                }
            } else if !line.contains('=') && !out.contains(&line) {
                out.push(line);
            }
        }
    }
    out
}

fn param_list(f: &ExportedFn) -> String {
    f.params
        .iter()
        .map(|p| {
            let ty = p.native_type.as_deref().unwrap_or("object");
            match &p.default {
                Some(d) => format!("{ty} {} = {d}", p.name),
                None => format!("{ty} {}", p.name),
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn codec(class: &str, visibility: &str) -> String {
    CODEC_CS
        .replace("__CODEC__", class)
        .replace("__VISIBILITY__", visibility)
}

/// A local of the effects body that no parameter of `f` takes. `var error = fx.GetProperty("error")`
/// would otherwise collide with a parameter named `error` (C# rejects the redeclaration), so the
/// name grows a leading underscore until it is free, as the PHP wrapper's `$__response` does.
fn local(f: &ExportedFn, base: &str) -> String {
    let mut name = base.to_string();
    while f.params.iter().any(|p| p.name == name) {
        name.insert(0, '_');
    }
    name
}

pub fn wrapper(m: &Manifest, api: &crate::codegen::PortApi) -> String {
    let native = native_class(m);
    let codec_name = codec_class(m);
    let ns_text = rust_namespaces_text(m);
    let alias_hint = match alias_example(m) {
        Some(alias) => format!(" (or alias them: `{alias}`)"),
        None => String::new(),
    };
    let mut out = format!(
        "// The Rust port of `{unit}`, generated by rust-anything: the same classes and methods under\n\
         // {ns_text}, each calling the Rust library through P/Invoke. Call them in place of\n\
         // the originals{alias_hint}.\n\
         // Regenerate with `rust-anything refresh`.\n\n\
         #nullable enable\n\n",
        unit = m.unit,
    );
    for line in usings(m) {
        let _ = writeln!(out, "{line}");
    }
    let _ = write!(
        out,
        "\nnamespace RustAnything\n{{\n{codec}\n    internal static class {native}\n    {{\n        \
         internal const string Library = \"{lib}\";\n\n        \
         public sealed class RustPanicException : global::System.Exception\n        {{\n            \
         public RustPanicException(string message) : base(\"Rust panic: \" + message) {{ }}\n        }}\n\n        \
         [global::System.Runtime.InteropServices.DllImport(Library, CallingConvention = global::System.Runtime.InteropServices.CallingConvention.Cdecl)]\n        \
         private static extern global::System.IntPtr rust_anything_call(byte[] name, byte[] args);\n\n        \
         [global::System.Runtime.InteropServices.DllImport(Library, CallingConvention = global::System.Runtime.InteropServices.CallingConvention.Cdecl)]\n        \
         private static extern void rust_anything_free(global::System.IntPtr ptr);\n\n        \
         private static byte[] Z(string s)\n        {{\n            \
         var bytes = global::System.Text.Encoding.UTF8.GetBytes(s);\n            \
         global::System.Array.Resize(ref bytes, bytes.Length + 1);\n            return bytes;\n        }}\n\n        \
         private static global::System.Text.Json.JsonElement Invoke(string name, object?[] args)\n        {{\n            \
         var ptr = rust_anything_call(Z(name), Z({codec_name}.Serialize(args)));\n            \
         if (ptr == global::System.IntPtr.Zero)\n            {{\n                \
         throw new global::System.InvalidOperationException(\"rust-anything: no answer from `\" + name + \"`\");\n            }}\n            \
         string text;\n            \
         try\n            {{\n                \
         text = global::System.Runtime.InteropServices.Marshal.PtrToStringUTF8(ptr) ?? \"\";\n            }}\n            \
         finally\n            {{\n                rust_anything_free(ptr);\n            }}\n            \
         using var doc = global::System.Text.Json.JsonDocument.Parse(text, {codec_name}.DocumentOptions);\n            \
         var root = doc.RootElement;\n            \
         if (root.TryGetProperty(\"ok\", out var ok))\n            {{\n                return ok.Clone();\n            }}\n            \
         if (root.TryGetProperty(\"panic\", out var panic))\n            {{\n                \
         throw new RustPanicException(panic.GetString() ?? \"\");\n            }}\n            \
         throw {codec_name}.Error(root.GetProperty(\"error\").GetString() ?? \"\");\n        }}\n\n        \
         internal static T Call<T>(string name, object?[] args) => {codec_name}.Deserialize<T>(Invoke(name, args));\n\n        \
         internal static void CallVoid(string name, object?[] args) => Invoke(name, args);\n\n        \
         /// <summary>A call that changes arguments or prints: answers ret, after, error and stdout.</summary>\n        \
         internal static global::System.Text.Json.JsonElement Effects(string name, object?[] args) => Invoke(name, args);\n\n        \
         internal static T Convert<T>(global::System.Text.Json.JsonElement e) => {codec_name}.Deserialize<T>(e);\n\n        \
         internal static global::System.Exception Failure(string message) => {codec_name}.Error(message);\n\n        \
         /// <summary>Writes source into the caller's own array, list or dictionary, so the call's change is seen.</summary>\n        \
         internal static void WriteBack(object? target, object? source)\n        {{\n            \
         if (target == null || source == null)\n            {{\n                return;\n            }}\n            \
         if (target is global::System.Array t && source is global::System.Array s)\n            {{\n                \
         global::System.Array.Copy(s, t, global::System.Math.Min(s.Length, t.Length));\n            }}\n            \
         else if (target is global::System.Collections.IDictionary td && source is global::System.Collections.IDictionary sd)\n            {{\n                \
         var entries = new global::System.Collections.Generic.List<global::System.Collections.DictionaryEntry>();\n                \
         foreach (global::System.Collections.DictionaryEntry e in sd)\n                {{\n                    entries.Add(e);\n                }}\n                \
         td.Clear();\n                foreach (var e in entries)\n                {{\n                    td[e.Key] = e.Value;\n                }}\n            }}\n            \
         else if (target is global::System.Collections.IList tl && source is global::System.Collections.IList sl)\n            {{\n                \
         var items = new global::System.Collections.Generic.List<object?>();\n                \
         foreach (var item in sl)\n                {{\n                    items.Add(item);\n                }}\n                \
         tl.Clear();\n                foreach (var item in items)\n                {{\n                    tl.Add(item);\n                }}\n            }}\n        }}\n    }}\n}}\n",
        codec = codec(&codec_name, "internal"),
        lib = m.lib_name(),
    );
    let mut by_class: Vec<((String, String), Vec<String>)> = Vec::new();
    for f in &m.exports {
        let (ns, class, method) = qualified(f);
        let ret = f.native_return.as_deref().unwrap_or("void");
        let args: Vec<&str> = f.params.iter().map(|p| p.name.as_str()).collect();
        let array = format!("new object?[] {{ {} }}", args.join(", "));
        let call = if ret == "void" {
            format!(
                "global::RustAnything.{native}.CallVoid({}, {array})",
                crate::codegen::quoted(&f.name)
            )
        } else {
            format!(
                "global::RustAnything.{native}.Call<{ret}>({}, {array})",
                crate::codegen::quoted(&f.name)
            )
        };
        let def = if !f.mutates.is_empty() || f.prints {
            // The dispatcher answers {ret, after, error, stdout}: each changed argument is written
            // back into the caller's own collection, the text goes to Console, then the result is
            // returned or the error thrown.
            let n = format!("global::RustAnything.{native}");
            let fx = local(f, "fx");
            let after = local(f, "after");
            let error = local(f, "error");
            let mut body = format!(
                "var {fx} = {n}.Effects({name}, {array});\n    var {after} = {fx}.GetProperty(\"after\");\n",
                name = crate::codegen::quoted(&f.name)
            );
            for (i, p) in crate::codegen::changed_params(f, api) {
                let ty = p.native_type.as_deref().unwrap_or("object");
                let _ = writeln!(
                    body,
                    "    {n}.WriteBack({name}, {n}.Convert<{ty}>({after}[{i}]));",
                    name = p.name
                );
            }
            body.push_str(&format!(
                "    global::System.Console.Out.Write({fx}.GetProperty(\"stdout\").GetString());\n    \
                 var {error} = {fx}.GetProperty(\"error\");\n    \
                 if ({error}.ValueKind != global::System.Text.Json.JsonValueKind.Null)\n    {{\n        throw {n}.Failure({error}.GetString() ?? \"\");\n    }}"
            ));
            if ret != "void" {
                let _ = write!(
                    body,
                    "\n    return {n}.Convert<{ret}>({fx}.GetProperty(\"ret\"));"
                );
            }
            format!(
                "public static {ret} {method}({params})\n{{\n    {body}\n}}",
                params = param_list(f),
            )
        } else {
            format!(
                "public static {ret} {method}({params}) =>\n    {call};",
                params = param_list(f),
            )
        };
        let key = (rust_namespace(&ns), class);
        match by_class.iter_mut().find(|(k, _)| *k == key) {
            Some((_, defs)) => defs.push(def),
            None => by_class.push((key, vec![def])),
        }
    }
    for ((ns, class), defs) in by_class {
        let _ = write!(
            out,
            "\nnamespace {ns}\n{{\n    public static class {class}\n    {{\n"
        );
        for (i, def) in defs.iter().enumerate() {
            if i > 0 {
                out.push('\n');
            }
            for line in def.lines() {
                let _ = writeln!(out, "        {line}");
            }
        }
        out.push_str("    }\n}\n");
    }
    out
}

pub fn driver() -> String {
    format!(
        "#nullable enable\n\nnamespace RustAnything.Driver\n{{\n{}\n}}\n\n{DRIVER_CS}",
        codec("DriverCodec", "internal")
    )
}

/// The driver's project: the owning project's sources, its package references and settings.
pub fn project(
    framework: &str,
    sources: &[std::path::PathBuf],
    project_text: Option<&str>,
) -> String {
    let setting = |name: &str, fallback: &str| -> String {
        project_text
            .and_then(|t| {
                let t = crate::lang::syntax::without_xml_comments(t);
                let value = t
                    .split(&format!("<{name}>"))
                    .nth(1)?
                    .split(&format!("</{name}>"))
                    .next()?
                    .trim()
                    .to_string();
                (!value.is_empty()).then_some(value)
            })
            .unwrap_or_else(|| fallback.to_string())
    };
    let mut items = String::new();
    for s in sources {
        let _ = writeln!(
            items,
            "    <Compile Include=\"{}\" />",
            xml_escape(&s.to_string_lossy())
        );
    }
    if let Some(text) = project_text {
        for tag in package_references(text) {
            let _ = writeln!(items, "    {tag}");
        }
    }
    let safe_nullable = match setting("Nullable", "disable").as_str() {
        s if s.eq_ignore_ascii_case("enable") => "enable",
        s if s.eq_ignore_ascii_case("warnings") => "warnings",
        s if s.eq_ignore_ascii_case("annotations") => "annotations",
        _ => "disable",
    };
    let safe_implicit = match setting("ImplicitUsings", "disable").as_str() {
        s if s.eq_ignore_ascii_case("enable") || s.eq_ignore_ascii_case("true") => "enable",
        _ => "disable",
    };
    let safe_framework = xml_escape(framework);
    format!(
        "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <PropertyGroup>\n    \
         <OutputType>Exe</OutputType>\n    \
         <TargetFramework>{safe_framework}</TargetFramework>\n    \
         <AssemblyName>RustAnythingDriver</AssemblyName>\n    \
         <RootNamespace>RustAnything.Driver</RootNamespace>\n    \
         <StartupObject>RustAnything.Driver.Program</StartupObject>\n    \
         <EnableDefaultCompileItems>false</EnableDefaultCompileItems>\n    \
         <Nullable>{safe_nullable}</Nullable>\n    \
         <ImplicitUsings>{safe_implicit}</ImplicitUsings>\n    \
         <LangVersion>latest</LangVersion>\n    \
         <AllowUnsafeBlocks>true</AllowUnsafeBlocks>\n    \
         <WarningLevel>0</WarningLevel>\n    \
         <TreatWarningsAsErrors>false</TreatWarningsAsErrors>\n    \
         <RollForward>Major</RollForward>\n    \
         <SatelliteResourceLanguages>en</SatelliteResourceLanguages>\n  \
         </PropertyGroup>\n  <ItemGroup>\n{items}    <Compile Include=\"Driver.cs\" />\n  </ItemGroup>\n</Project>\n"
    )
}

/// The project's unconditional `<PackageReference>` tags, without build-only tooling (Source Link,
/// reference assemblies, analyzers, versioning): references under a `Condition` target other
/// frameworks than the driver's.
pub fn package_references(project: &str) -> Vec<String> {
    let text = crate::lang::syntax::without_xml_comments(project);
    let mut out = Vec::new();
    for group in text.split("<ItemGroup").skip(1) {
        if !group
            .chars()
            .next()
            .is_some_and(|c| c.is_whitespace() || c == '>' || c == '/')
        {
            continue;
        }
        let Some(head_end) = crate::lang::csharp::open_tag_end(group) else {
            continue;
        };
        let head = &group[..head_end];
        if head.trim_end().ends_with('/')
            || crate::lang::csharp::attribute(head, "Condition").is_some()
        {
            continue;
        }
        let body = &group[head_end + 1..];
        let body = body
            .match_indices("</ItemGroup")
            .find(|&(i, _)| {
                body[i + "</ItemGroup".len()..]
                    .trim_start()
                    .starts_with('>')
            })
            .map_or(body, |(i, _)| &body[..i]);
        for tag in body.split("<PackageReference").skip(1) {
            if !tag
                .chars()
                .next()
                .is_some_and(|c| c.is_whitespace() || c == '>' || c == '/')
            {
                continue;
            }
            let Some(open_end) = crate::lang::csharp::open_tag_end(tag) else {
                continue;
            };
            let open = &tag[..open_end];
            let end = if open.trim_end().ends_with('/') {
                open_end + 1
            } else {
                let rest = &tag[open_end + 1..];
                let Some((close_start, _)) =
                    rest.match_indices("</PackageReference").find(|&(i, _)| {
                        rest[i + "</PackageReference".len()..]
                            .trim_start()
                            .starts_with('>')
                    })
                else {
                    continue;
                };
                let close = &rest[close_start..];
                let Some(close_end) = close.find('>') else {
                    continue;
                };
                open_end + 1 + close_start + close_end + 1
            };
            let name = crate::lang::csharp::attribute(open, "Include").unwrap_or_default();
            if crate::lang::csharp::attribute(open, "Condition").is_some()
                || crate::lang::csharp::is_build_only(&name)
            {
                continue;
            }
            out.push(format!("<PackageReference{}", &tag[..end]));
        }
    }
    out
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

const CODEC_CS: &str = r#"    __VISIBILITY__ static class __CODEC__
    {
        internal static readonly global::System.Text.Json.JsonSerializerOptions Options = Make();

        internal static readonly global::System.Text.Json.JsonDocumentOptions DocumentOptions =
            new global::System.Text.Json.JsonDocumentOptions { MaxDepth = 4096 };

        private static global::System.Text.Json.JsonSerializerOptions Make()
        {
            var o = new global::System.Text.Json.JsonSerializerOptions
            {
                Encoder = global::System.Text.Encodings.Web.JavaScriptEncoder.UnsafeRelaxedJsonEscaping,
                IncludeFields = true,
                MaxDepth = 4096,
            };
            o.Converters.Add(new DoubleConverter());
            o.Converters.Add(new SingleConverter());
            o.Converters.Add(new StringConverter());
            // A value tuple crosses as a JSON array: `IncludeFields` would otherwise write
            // `{"Item1": …}` and the element names would look like data (issue #1048).
            o.Converters.Add(new RATupleConverterFactory());
            return o;
        }

        private sealed class RATupleConverterFactory : global::System.Text.Json.Serialization.JsonConverterFactory
        {
            public override bool CanConvert(global::System.Type t) =>
                typeof(global::System.Runtime.CompilerServices.ITuple).IsAssignableFrom(t);

            public override global::System.Text.Json.Serialization.JsonConverter CreateConverter(
                global::System.Type t,
                global::System.Text.Json.JsonSerializerOptions o) =>
                (global::System.Text.Json.Serialization.JsonConverter)global::System.Activator.CreateInstance(
                    typeof(RATupleConverter<>).MakeGenericType(t), o)!;
        }

        private sealed class RATupleConverter<T> : global::System.Text.Json.Serialization.JsonConverter<T>
        {
            public RATupleConverter(global::System.Text.Json.JsonSerializerOptions o) { }

            public override T Read(ref global::System.Text.Json.Utf8JsonReader r, global::System.Type t, global::System.Text.Json.JsonSerializerOptions o)
            {
                var types = t.GetGenericArguments();
                if (r.TokenType != global::System.Text.Json.JsonTokenType.StartArray)
                {
                    throw new global::System.Text.Json.JsonException("expected an array of " + types.Length + " values for " + t);
                }
                var values = new object?[types.Length];
                var i = 0;
                while (r.Read() && r.TokenType != global::System.Text.Json.JsonTokenType.EndArray)
                {
                    if (i == types.Length)
                    {
                        throw new global::System.Text.Json.JsonException("more than " + types.Length + " values for " + t);
                    }
                    values[i] = global::System.Text.Json.JsonSerializer.Deserialize(ref r, types[i], o);
                    i++;
                }
                if (i != types.Length)
                {
                    throw new global::System.Text.Json.JsonException(i + " of " + types.Length + " values for " + t);
                }
                return (T)global::System.Activator.CreateInstance(t, values)!;
            }

            public override void Write(global::System.Text.Json.Utf8JsonWriter w, T v, global::System.Text.Json.JsonSerializerOptions o)
            {
                var types = typeof(T).GetGenericArguments();
                w.WriteStartArray();
                var tuple = (global::System.Runtime.CompilerServices.ITuple)v!;
                for (var i = 0; i < tuple.Length; i++)
                {
                    var type = i < types.Length ? types[i] : typeof(object);
                    global::System.Text.Json.JsonSerializer.Serialize(w, tuple[i], type, o);
                }
                w.WriteEndArray();
            }
        }

        private sealed class StringConverter : global::System.Text.Json.Serialization.JsonConverter<string>
        {
            public override bool HandleNull => false;

            public override string? Read(ref global::System.Text.Json.Utf8JsonReader r, global::System.Type t, global::System.Text.Json.JsonSerializerOptions o)
            {
                if (r.TokenType != global::System.Text.Json.JsonTokenType.StartObject)
                {
                    return r.GetString();
                }
                var units = new global::System.Text.StringBuilder();
                var found = false;
                while (r.Read() && r.TokenType != global::System.Text.Json.JsonTokenType.EndObject)
                {
                    var key = r.GetString();
                    r.Read();
                    if (key == "$utf16" && r.TokenType == global::System.Text.Json.JsonTokenType.StartArray)
                    {
                        found = true;
                        while (r.Read() && r.TokenType != global::System.Text.Json.JsonTokenType.EndArray)
                        {
                            units.Append((char)r.GetUInt16());
                        }
                    }
                    else
                    {
                        r.Skip();
                    }
                }
                if (!found)
                {
                    throw new global::System.Text.Json.JsonException("not a string");
                }
                return units.ToString();
            }

            public override void Write(global::System.Text.Json.Utf8JsonWriter w, string v, global::System.Text.Json.JsonSerializerOptions o)
            {
                for (var i = 0; i < v.Length; i++)
                {
                    if (char.IsHighSurrogate(v[i]) && i + 1 < v.Length && char.IsLowSurrogate(v[i + 1]))
                    {
                        i++;
                    }
                    else if (char.IsSurrogate(v[i]))
                    {
                        w.WriteStartObject();
                        w.WriteStartArray("$utf16");
                        foreach (var c in v)
                        {
                            w.WriteNumberValue((int)c);
                        }
                        w.WriteEndArray();
                        w.WriteEndObject();
                        return;
                    }
                }
                w.WriteStringValue(v);
            }
        }

        private static double ReadNumber(ref global::System.Text.Json.Utf8JsonReader r)
        {
            if (r.TokenType != global::System.Text.Json.JsonTokenType.StartObject)
            {
                return r.GetDouble();
            }
            string? v = null;
            while (r.Read() && r.TokenType != global::System.Text.Json.JsonTokenType.EndObject)
            {
                var key = r.GetString();
                r.Read();
                if (key == "$num" && r.TokenType == global::System.Text.Json.JsonTokenType.String)
                {
                    v = r.GetString();
                }
                else
                {
                    r.Skip();
                }
            }
            return v switch
            {
                "NaN" => double.NaN,
                "Infinity" => double.PositiveInfinity,
                "-Infinity" => double.NegativeInfinity,
                "-0" => -0.0,
                _ => throw new global::System.Text.Json.JsonException("not a number"),
            };
        }

        private static void WriteNumber(global::System.Text.Json.Utf8JsonWriter w, double v, global::System.Action plain)
        {
            string? special = double.IsNaN(v) ? "NaN"
                : double.IsPositiveInfinity(v) ? "Infinity"
                : double.IsNegativeInfinity(v) ? "-Infinity"
                : v == 0 && double.IsNegative(v) ? "-0"
                : null;
            if (special == null)
            {
                plain();
                return;
            }
            w.WriteStartObject();
            w.WriteString("$num", special);
            w.WriteEndObject();
        }

        private sealed class DoubleConverter : global::System.Text.Json.Serialization.JsonConverter<double>
        {
            public override double Read(ref global::System.Text.Json.Utf8JsonReader r, global::System.Type t, global::System.Text.Json.JsonSerializerOptions o) => ReadNumber(ref r);

            public override void Write(global::System.Text.Json.Utf8JsonWriter w, double v, global::System.Text.Json.JsonSerializerOptions o) =>
                WriteNumber(w, v, () => w.WriteNumberValue(v));
        }

        private sealed class SingleConverter : global::System.Text.Json.Serialization.JsonConverter<float>
        {
            public override float Read(ref global::System.Text.Json.Utf8JsonReader r, global::System.Type t, global::System.Text.Json.JsonSerializerOptions o) => (float)ReadNumber(ref r);

            public override void Write(global::System.Text.Json.Utf8JsonWriter w, float v, global::System.Text.Json.JsonSerializerOptions o) =>
                WriteNumber(w, v, () => w.WriteNumberValue(v));
        }

        internal static string Serialize(object?[] args) =>
            global::System.Text.Json.JsonSerializer.Serialize(args, Options);

        internal static T Deserialize<T>(global::System.Text.Json.JsonElement e) =>
            global::System.Text.Json.JsonSerializer.Deserialize<T>(e, Options)!;

        internal static global::System.Exception Error(string message)
        {
            var i = message.IndexOf(": ", global::System.StringComparison.Ordinal);
            if (i > 0 && global::System.Text.RegularExpressions.Regex.IsMatch(message.Substring(0, i), @"^[A-Za-z_][A-Za-z0-9_]*([.+][A-Za-z_][A-Za-z0-9_]*)*$"))
            {
                var name = message.Substring(0, i);
                var type = global::System.Type.GetType(name);
                if (type == null)
                {
                    foreach (var a in global::System.AppDomain.CurrentDomain.GetAssemblies())
                    {
                        type = a.GetType(name);
                        if (type != null)
                        {
                            break;
                        }
                    }
                }
                if (type != null && typeof(global::System.Exception).IsAssignableFrom(type))
                {
                    var text = message.Substring(i + 2);
                    var parameter = global::System.Text.RegularExpressions.Regex.Match(text, @"^(.*) \(Parameter '([^']*)'\)$", global::System.Text.RegularExpressions.RegexOptions.Singleline);
                    if (parameter.Success && typeof(global::System.ArgumentException).IsAssignableFrom(type)
                        && Bare(type, parameter.Groups[1].Value, parameter.Groups[2].Value) is global::System.Exception named
                        && named.Message == text)
                    {
                        return named;
                    }
                    global::System.Exception? built = null;
                    try
                    {
                        built = global::System.Activator.CreateInstance(type, text) as global::System.Exception;
                    }
                    catch (global::System.Exception)
                    {
                    }
                    if (built != null && built.Message == text)
                    {
                        return built;
                    }
                    if (Bare(type, text, null) is global::System.Exception bare && bare.Message == text)
                    {
                        return bare;
                    }
                    if (built != null)
                    {
                        return built;
                    }
                }
            }
            return new global::System.InvalidOperationException(message);
        }

        /// <summary>
        /// <paramref name="type"/> built without its constructors, with <paramref name="text"/> as
        /// its message (and <paramref name="parameter"/> as an ArgumentException's ParamName): a
        /// constructor that takes a parameter name or rewrites the message cannot hand the
        /// original's message back. Null where the runtime refuses.
        /// </summary>
        private static global::System.Exception? Bare(global::System.Type type, string text, string? parameter)
        {
            try
            {
                var e = (global::System.Exception)global::System.Runtime.CompilerServices.RuntimeHelpers.GetUninitializedObject(type);
                var flags = global::System.Reflection.BindingFlags.NonPublic | global::System.Reflection.BindingFlags.Instance;
                typeof(global::System.Exception).GetField("_message", flags)!.SetValue(e, text);
                if (parameter != null)
                {
                    typeof(global::System.ArgumentException).GetField("_paramName", flags)!.SetValue(e, parameter);
                }
                return e;
            }
            catch (global::System.Exception)
            {
                return null;
            }
        }
    }
"#;

const DRIVER_CS: &str = r#"namespace RustAnything.Driver
{
    using global::System;
    using global::System.Collections.Generic;
    using global::System.IO;
    using global::System.Reflection;
    using global::System.Text.Json;
    using global::System.Text.Json.Nodes;

    public static class Program
    {
        private sealed class Result
        {
            public JsonElement? Ok;
            public string? Error;
            public string? ErrorType;
            public string Output = "";
            // The arguments after the call when it changed them, and after it either way.
            public string? ArgsAfter;
            public string Now = "[]";
        }

        private static bool IsUndefined(JsonElement e) =>
            e.ValueKind == JsonValueKind.Object && e.TryGetProperty("$undefined", out _);

        private static JsonNode? Defined(JsonElement e)
        {
            if (IsUndefined(e))
            {
                return null;
            }
            if (e.ValueKind == JsonValueKind.Array)
            {
                var a = new JsonArray();
                foreach (var x in e.EnumerateArray())
                {
                    a.Add(Defined(x));
                }
                return a;
            }
            if (e.ValueKind == JsonValueKind.Object)
            {
                var o = new JsonObject();
                foreach (var p in e.EnumerateObject())
                {
                    o[p.Name] = Defined(p.Value);
                }
                return o;
            }
            return JsonValue.Create(e);
        }

        private static object? Missing(ParameterInfo p)
        {
            if (p.HasDefaultValue && p.DefaultValue != null && p.DefaultValue != DBNull.Value)
            {
                return p.DefaultValue;
            }
            return p.ParameterType.IsValueType && Nullable.GetUnderlyingType(p.ParameterType) == null
                ? Activator.CreateInstance(p.ParameterType)
                : null;
        }

        private static object?[]? Arguments(MethodInfo m, JsonElement args)
        {
            var ps = m.GetParameters();
            var given = new List<JsonElement>();
            if (args.ValueKind == JsonValueKind.Array)
            {
                foreach (var a in args.EnumerateArray())
                {
                    given.Add(a);
                }
            }
            if (given.Count > ps.Length)
            {
                return null;
            }
            var out_ = new object?[ps.Length];
            for (var i = 0; i < ps.Length; i++)
            {
                if (i >= given.Count || IsUndefined(given[i]))
                {
                    out_[i] = Missing(ps[i]);
                    continue;
                }
                try
                {
                    out_[i] = Defined(given[i]).Deserialize(ps[i].ParameterType, DriverCodec.Options);
                }
                catch (Exception)
                {
                    return null;
                }
            }
            return out_;
        }

        private static Result Call(MethodInfo m, object?[] args)
        {
            var result = new Result();
            var before = DriverCodec.Serialize(args);
            var old = Console.Out;
            var sw = new StringWriter { NewLine = "\n" };
            Console.SetOut(sw);
            try
            {
                var r = m.Invoke(null, BindingFlags.DoNotWrapExceptions, null, args, null);
                result.Ok = m.ReturnType == typeof(void)
                    ? JsonSerializer.SerializeToElement<object?>(null, DriverCodec.Options)
                    : JsonSerializer.SerializeToElement(r, m.ReturnType, DriverCodec.Options);
            }
            catch (Exception e)
            {
                result.Error = e.Message;
                result.ErrorType = e.GetType().FullName;
            }
            finally
            {
                Console.Out.Flush();
                Console.SetOut(old);
            }
            result.Output = sw.ToString();
            result.Now = DriverCodec.Serialize(args);
            if (result.Now != before)
            {
                result.ArgsAfter = result.Now;
            }
            return result;
        }

        private static string Canonical(MethodInfo m, JsonElement e)
        {
            if (m.ReturnType == typeof(void))
            {
                return e.GetRawText();
            }
            try
            {
                return JsonSerializer.Serialize(e.Deserialize(m.ReturnType, DriverCodec.Options), m.ReturnType, DriverCodec.Options);
            }
            catch (Exception)
            {
                return e.GetRawText();
            }
        }

        private static readonly bool SortKeys = Environment.GetEnvironmentVariable("RUST_ANYTHING_KEY_ORDER") == "sort";

        /// <summary>JSON to compare: with object keys sorted when `record --ignore-key-order` asked.</summary>
        private static string Sorted(string json)
        {
            if (!SortKeys)
            {
                return json;
            }
            try
            {
                using var doc = JsonDocument.Parse(json, DriverCodec.DocumentOptions);
                var buffer = new MemoryStream();
                using (var w = new Utf8JsonWriter(buffer, WriterOptions))
                {
                    WriteSorted(w, doc.RootElement);
                }
                return global::System.Text.Encoding.UTF8.GetString(buffer.ToArray());
            }
            catch (Exception)
            {
                return json;
            }
        }

        private static void WriteSorted(Utf8JsonWriter w, JsonElement e)
        {
            switch (e.ValueKind)
            {
                case JsonValueKind.Object:
                    w.WriteStartObject();
                    foreach (var p in global::System.Linq.Enumerable.OrderBy(e.EnumerateObject(), p => p.Name, StringComparer.Ordinal))
                    {
                        w.WritePropertyName(p.Name);
                        WriteSorted(w, p.Value);
                    }
                    w.WriteEndObject();
                    break;
                case JsonValueKind.Array:
                    w.WriteStartArray();
                    foreach (var x in e.EnumerateArray())
                    {
                        WriteSorted(w, x);
                    }
                    w.WriteEndArray();
                    break;
                default:
                    e.WriteTo(w);
                    break;
            }
        }

        private static void WriteResult(Utf8JsonWriter w, Result r)
        {
            if (r.Error != null || r.ErrorType != null)
            {
                w.WriteString("error", r.Error ?? "");
                w.WriteString("error_type", r.ErrorType ?? "");
            }
            else
            {
                w.WritePropertyName("ok");
                r.Ok!.Value.WriteTo(w);
            }
            if (r.Output.Length > 0)
            {
                w.WriteString("output", r.Output);
            }
        }

        private static MethodInfo Method(Assembly asm, JsonElement targets, string fn, string side)
        {
            var t = targets.GetProperty(fn);
            var typeName = t.GetProperty(side).GetString()!;
            var type = asm.GetType(typeName) ?? throw new InvalidOperationException("no type " + typeName);
            return type.GetMethod(t.GetProperty("method").GetString()!, BindingFlags.Public | BindingFlags.Static)
                ?? throw new InvalidOperationException("no method " + fn + " on " + typeName);
        }

        private static JsonWriterOptions WriterOptions => new JsonWriterOptions
        {
            Encoder = DriverCodec.Options.Encoder,
            SkipValidation = true,
        };

        public static int Main(string[] argv)
        {
            var mode = argv[0];
            var side = argv.Length > 5 ? "rust" : "original";
            if (argv.Length > 6)
            {
                var libName = argv[5];
                var libPath = argv[6];
                global::System.Runtime.InteropServices.NativeLibrary.SetDllImportResolver(
                    typeof(Program).Assembly,
                    (name, asm, path) => name == libName
                        ? global::System.Runtime.InteropServices.NativeLibrary.Load(libPath)
                        : IntPtr.Zero);
            }
            var asm = typeof(Program).Assembly;
            using var targetsDoc = JsonDocument.Parse(File.ReadAllText(argv[1]), DriverCodec.DocumentOptions);
            var targets = targetsDoc.RootElement;
            var casesPath = argv[2];
            var outPath = argv[3];
            var minMs = long.Parse(argv[4]);
            var lines = new List<JsonDocument>();
            if (mode == "record")
            {
                using var all = JsonDocument.Parse(File.ReadAllText(casesPath), DriverCodec.DocumentOptions);
                foreach (var c in all.RootElement.EnumerateArray())
                {
                    lines.Add(JsonDocument.Parse(c.GetRawText(), DriverCodec.DocumentOptions));
                }
            }
            else
            {
                foreach (var line in File.ReadLines(casesPath))
                {
                    if (line.Trim().Length > 0)
                    {
                        lines.Add(JsonDocument.Parse(line, DriverCodec.DocumentOptions));
                    }
                }
            }
            var progress = Environment.GetEnvironmentVariable("RUST_ANYTHING_PROGRESS");
            switch (mode)
            {
                case "record":
                {
                    using var file = File.Create(outPath);
                    for (var index = 0; index < lines.Count; index++)
                    {
                        if (!string.IsNullOrEmpty(progress))
                        {
                            File.AppendAllText(progress, index + "\n");
                        }
                        var c = lines[index].RootElement;
                        var fn = c.GetProperty("fn").GetString()!;
                        var args = c.TryGetProperty("args", out var a) ? a : default;
                        var m = Method(asm, targets, fn, side);
                        var converted = Arguments(m, args);
                        if (converted == null)
                        {
                            // The arguments do not fit the parameter types: tell `record`, which lists it.
                            if (!string.IsNullOrEmpty(progress))
                            {
                                File.AppendAllText(progress, index + " invalid\n");
                            }
                            continue;
                        }
                        var r = Call(m, converted);
                        var buffer = new MemoryStream();
                        try
                        {
                            using (var w = new Utf8JsonWriter(buffer, WriterOptions))
                            {
                                w.WriteStartObject();
                                w.WriteString("fn", fn);
                                w.WritePropertyName("args");
                                if (args.ValueKind == JsonValueKind.Undefined)
                                {
                                    w.WriteStartArray();
                                    w.WriteEndArray();
                                }
                                else
                                {
                                    args.WriteTo(w);
                                }
                                WriteResult(w, r);
                                // `post`: this line holds what the call changed and printed, so the
                                // port is compared on both.
                                w.WriteBoolean("post", true);
                                if (r.ArgsAfter != null)
                                {
                                    w.WritePropertyName("args_after");
                                    w.WriteRawValue(r.ArgsAfter);
                                }
                                w.WriteEndObject();
                            }
                        }
                        catch (Exception)
                        {
                            continue;
                        }
                        buffer.WriteByte((byte)'\n');
                        buffer.Position = 0;
                        buffer.CopyTo(file);
                        file.Flush();
                    }
                    break;
                }
                case "diff":
                {
                    var messages = global::System.Environment.GetEnvironmentVariable("RUST_ANYTHING_MESSAGES") == "1";
                    int total = 0, passed = 0, failed = 0, legacy = 0;
                    var effectsSame = true;
                    var mismatches = new List<(JsonElement c, Result r)>();
                    foreach (var doc in lines)
                    {
                        var c = doc.RootElement;
                        total++;
                        var fn = c.GetProperty("fn").GetString()!;
                        var m = Method(asm, targets, fn, side);
                        var converted = Arguments(m, c.GetProperty("args"));
                        var r = converted == null
                            ? new Result { Error = "the recorded arguments do not convert to the parameter types", ErrorType = "RustAnything.InputError" }
                            : Call(m, converted);
                        var expectedOutput = c.TryGetProperty("output", out var o) ? o.GetString() ?? "" : "";
                        bool same;
                        if (c.TryGetProperty("post", out _))
                        {
                            var wanted = c.TryGetProperty("args_after", out var aa) ? aa.GetRawText() : null;
                            var got = r.ArgsAfter;
                            effectsSame = Sorted(wanted == null ? "null" : JsonSerializer.Serialize(JsonDocument.Parse(wanted).RootElement)) ==
                                Sorted(got == null ? "null" : JsonSerializer.Serialize(JsonDocument.Parse(got).RootElement));
                        }
                        else
                        {
                            legacy++;
                            effectsSame = true;
                        }
                        if (!effectsSame)
                        {
                            same = false;
                        }
                        else if (r.ErrorType != null && r.ErrorType.EndsWith("RustPanicException", StringComparison.Ordinal))
                        {
                            same = false;
                        }
                        else if (expectedOutput != r.Output)
                        {
                            same = false;
                        }
                        else if (c.TryGetProperty("error_type", out var et))
                        {
                            same = r.ErrorType != null && r.ErrorType == et.GetString()
                                && (!messages || (c.TryGetProperty("error", out var em) && r.Error == em.GetString()));
                        }
                        else
                        {
                            same = r.ErrorType == null && c.TryGetProperty("ok", out var ok)
                                && Sorted(Canonical(m, ok)) == Sorted(Canonical(m, r.Ok!.Value));
                        }
                        if (same)
                        {
                            passed++;
                        }
                        else
                        {
                            failed++;
                            mismatches.Add((c, r));
                        }
                    }
                    using var file = File.Create(outPath);
                    using var w = new Utf8JsonWriter(file, WriterOptions);
                    w.WriteStartObject();
                    w.WriteNumber("total", total);
                    w.WriteNumber("passed", passed);
                    w.WriteNumber("failed", failed);
                    w.WriteNumber("legacy_cases", legacy);
                    w.WriteStartArray("missing");
                    w.WriteEndArray();
                    w.WriteStartArray("mismatches");
                    foreach (var (c, r) in mismatches)
                    {
                        w.WriteStartObject();
                        w.WritePropertyName("fn");
                        c.GetProperty("fn").WriteTo(w);
                        w.WritePropertyName("args");
                        c.GetProperty("args").WriteTo(w);
                        w.WriteStartObject("expected");
                        var post = c.TryGetProperty("post", out _);
                        foreach (var key in new[] { "ok", "error", "error_type", "output", "args_after" })
                        {
                            if ((key != "args_after" || post) && c.TryGetProperty(key, out var v))
                            {
                                w.WritePropertyName(key);
                                v.WriteTo(w);
                            }
                        }
                        w.WriteEndObject();
                        w.WriteStartObject("actual");
                        WriteResult(w, r);
                        // A mismatch shows the arguments after the call, changed or not.
                        if (post && c.TryGetProperty("args_after", out _))
                        {
                            w.WritePropertyName("args_after");
                            w.WriteRawValue(r.ArgsAfter ?? r.Now);
                        }
                        w.WriteEndObject();
                        w.WriteEndObject();
                    }
                    w.WriteEndArray();
                    w.WriteEndObject();
                    break;
                }
                case "bench":
                {
                    var groups = new Dictionary<string, (MethodInfo m, List<object?[]> args)>();
                    var order = new List<string>();
                    foreach (var doc in lines)
                    {
                        var c = doc.RootElement;
                        var fn = c.GetProperty("fn").GetString()!;
                        if (!groups.ContainsKey(fn))
                        {
                            groups[fn] = (Method(asm, targets, fn, side), new List<object?[]>());
                            order.Add(fn);
                        }
                        var converted = Arguments(groups[fn].m, c.GetProperty("args"));
                        if (converted != null)
                        {
                            groups[fn].args.Add(converted);
                        }
                    }
                    var old = Console.Out;
                    Console.SetOut(TextWriter.Null);
                    using var file = File.Create(outPath);
                    using var w = new Utf8JsonWriter(file, WriterOptions);
                    w.WriteStartObject();
                    foreach (var fn in order)
                    {
                        var (m, prepared) = groups[fn];
                        if (prepared.Count == 0)
                        {
                            continue;
                        }
                        void Once()
                        {
                            foreach (var args in prepared)
                            {
                                try
                                {
                                    m.Invoke(null, BindingFlags.DoNotWrapExceptions, null, (object?[])args.Clone(), null);
                                }
                                catch (Exception)
                                {
                                }
                            }
                        }
                        Once();
                        var passes = 0;
                        var watch = global::System.Diagnostics.Stopwatch.StartNew();
                        while (true)
                        {
                            Once();
                            passes++;
                            if (watch.ElapsedMilliseconds >= minMs)
                            {
                                break;
                            }
                        }
                        var ns = watch.Elapsed.TotalMilliseconds * 1e6 / (passes * (double)prepared.Count);
                        w.WriteStartObject(fn);
                        w.WriteNumber("cases", prepared.Count);
                        w.WriteNumber("ns", ns);
                        w.WriteEndObject();
                    }
                    w.WriteEndObject();
                    Console.SetOut(old);
                    break;
                }
            }
            return 0;
        }
    }
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn qualified_splits_namespace_class_method_and_falls_back_to_name() {
        let fn_with = |name: &str, prototype: Option<&str>| ExportedFn {
            name: name.into(),
            prototype: prototype.map(Into::into),
            ..Default::default()
        };

        // Fallback to name when prototype is None
        assert_eq!(
            qualified(&fn_with("Slugify", None)),
            (String::new(), String::new(), "Slugify".into())
        );

        // No namespace, no class
        assert_eq!(
            qualified(&fn_with("Slugify", Some("Slugify(string text)"))),
            (String::new(), String::new(), "Slugify".into())
        );

        // Class with no namespace
        assert_eq!(
            qualified(&fn_with("Slugify", Some("Slug.Slugify(string text)"))),
            (String::new(), "Slug".into(), "Slugify".into())
        );

        // One level namespace
        assert_eq!(
            qualified(&fn_with("Slugify", Some("Text.Slug.Slugify(string text)"))),
            ("Text".into(), "Slug".into(), "Slugify".into())
        );

        // Several levels namespace
        assert_eq!(
            qualified(&fn_with(
                "Slugify",
                Some("Acme.Text.Slug.Slugify(string text)")
            )),
            ("Acme.Text".into(), "Slug".into(), "Slugify".into())
        );

        // Prototype with spaces before '('
        assert_eq!(
            qualified(&fn_with(
                "Slugify",
                Some("Acme.Text.Slug.Slugify   (string text)")
            )),
            ("Acme.Text".into(), "Slug".into(), "Slugify".into())
        );
    }

    #[test]
    fn keeps_unconditional_package_references_without_build_tooling() {
        let project = r#"<Project Sdk="Microsoft.NET.Sdk">
  <ItemGroup>
    <PackageReference Include="Microsoft.SourceLink.GitHub" PrivateAssets="All" Version="1.0.0"/>
    <PackageReference Include="Newtonsoft.Json" Version="13.0.3" />
    <!-- <PackageReference Include="Commented.Out" Version="1.0.0" /> -->
    <PackageReference Include="Serilog"><Version>4.0.0</Version></PackageReference>
  </ItemGroup>
  <ItemGroup Condition=" '$(TargetFramework)' == 'net45' ">
    <PackageReference Include="System.Memory" Version="4.5.3"/>
  </ItemGroup>
</Project>"#;
        assert_eq!(
            package_references(project),
            [
                r#"<PackageReference Include="Newtonsoft.Json" Version="13.0.3" />"#,
                r#"<PackageReference Include="Serilog"><Version>4.0.0</Version></PackageReference>"#,
            ]
        );
    }

    #[test]
    fn parses_package_references_as_msbuild_xml() {
        let project = r#"<Project Sdk="Microsoft.NET.Sdk">
  <ItemGroup Condition="'$(TargetFramework)' == 'net45'" />
  <ItemGroup Label="Conditional">
    <PackageReference Include='StyleCop.Analyzers' Version='1.1.1' />
    <PackageReference Include="ConditionalAccess" Version="1.0.0" />
    <PackageReference Include="CsvHelper" Label="Condition=none" Version="30.0.0" />
    <PackageReference Include="Dapper" Label="a>b" Version="2.1.0" />
    <PackageReference Include="Polly" Version="8.0.0"><Note>a/>b</Note></PackageReference>
    <PackageReference Include="Guarded" Condition="'$(TargetFramework)' == 'net8.0'" Version="1.0.0" />
    <PackageReference Include="Greater" Condition="'$(Major)' > '5'" Version="1.0.0" />
    <PackageReferenceCustom Include="Fake" Version="1.0.0" />
  </ItemGroup>
  <ItemGroupExtra>
    <PackageReference Include="NotInItemGroup" Version="1.0.0" />
  </ItemGroupExtra>
</Project>"#;
        assert_eq!(
            package_references(project),
            [
                r#"<PackageReference Include="ConditionalAccess" Version="1.0.0" />"#,
                r#"<PackageReference Include="CsvHelper" Label="Condition=none" Version="30.0.0" />"#,
                r#"<PackageReference Include="Dapper" Label="a>b" Version="2.1.0" />"#,
                r#"<PackageReference Include="Polly" Version="8.0.0"><Note>a/>b</Note></PackageReference>"#,
            ]
        );
    }

    #[test]
    fn effects_read_each_changed_argument_at_its_place_among_the_ports_mut_parameters() {
        let param = |name: &str| crate::ts::exports::Param {
            name: name.into(),
            native_type: Some("int[]".into()),
            ..Default::default()
        };
        let m = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: std::path::PathBuf::new(),
            root_written: None,
            unit: "Fill.cs".into(),
            language: crate::lang::Lang::Csharp,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "fill-rs".into(),
            exports: vec![ExportedFn {
                name: "Fill".into(),
                prototype: Some("Arrays.Fill(int[] a, int[] b)".into()),
                params: vec![param("a"), param("b")],
                mutates: vec!["b".into(), "gone".into(), "a".into()],
                ..Default::default()
            }],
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
        };
        let cs = wrapper(&m, &Default::default());
        let a = cs.find("WriteBack(a,").unwrap();
        let b = cs.find("WriteBack(b,").unwrap();
        assert!(
            cs[a..].lines().next().unwrap().ends_with("(after[0]));"),
            "{cs}"
        );
        assert!(
            cs[b..].lines().next().unwrap().ends_with("(after[1]));"),
            "{cs}"
        );

        let api = crate::codegen::PortApi {
            functions: vec![crate::codegen::PortFn {
                js_name: "Fill".into(),
                rust_name: "fill".into(),
                params: vec![
                    ("a".into(), "Vec<i64>".into()),
                    ("b".into(), "&mut Vec<i64>".into()),
                ],
                ret: "()".into(),
                fallible: false,
                is_async: false,
            }],
            ..Default::default()
        };
        let cs = wrapper(&m, &api);
        assert!(!cs.contains("WriteBack(a,"), "{cs}");
        let b = cs.find("WriteBack(b,").unwrap();
        assert!(
            cs[b..].lines().next().unwrap().ends_with("(after[0]));"),
            "{cs}"
        );
    }

    #[test]
    fn wrapper_header_and_namespaces_use_real_namespaces_instead_of_placeholders() {
        let exp = |name: &str, proto: &str| ExportedFn {
            name: name.into(),
            prototype: Some(proto.into()),
            ..Default::default()
        };
        let manifest_with = |exports: Vec<ExportedFn>| Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: std::path::PathBuf::new(),
            root_written: None,
            unit: "src/Text/".into(),
            language: crate::lang::Lang::Csharp,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "text-rs".into(),
            exports,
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
        };

        let single = manifest_with(vec![exp(
            "Make",
            "Acme.Textkit.Text.Slug.Make(string text)",
        )]);
        assert_eq!(rust_namespaces(&single), ["Acme.Textkit.Text.Rust"]);
        assert_eq!(rust_namespaces_text(&single), "`Acme.Textkit.Text.Rust`");
        let cs = wrapper(&single, &crate::codegen::PortApi::default());
        let header: String = cs.lines().take(4).collect::<Vec<_>>().join("\n");
        assert!(header.contains("`Acme.Textkit.Text.Rust`"), "{header}");
        assert!(
            header.contains("using Slug = Acme.Textkit.Text.Rust.Slug;"),
            "{header}"
        );
        assert!(!header.contains("<namespace>"), "{header}");
        assert!(!header.contains("Acme.Text.Rust"), "{header}");

        let multi = manifest_with(vec![
            exp("One", "Alpha.Core.Parser.One()"),
            exp("Two", "Alpha.Core.Lexer.Two()"),
            exp("Three", "Beta.Util.Helper.Three()"),
        ]);
        assert_eq!(
            rust_namespaces(&multi),
            ["Alpha.Core.Rust", "Beta.Util.Rust"]
        );
        assert_eq!(
            rust_namespaces_text(&multi),
            "`Alpha.Core.Rust` and `Beta.Util.Rust`"
        );

        let global = manifest_with(vec![exp("Run", "GlobalTool.Run()")]);
        assert_eq!(rust_namespaces(&global), ["Rust"]);
        let global_cs = wrapper(&global, &crate::codegen::PortApi::default());
        let g_hdr: String = global_cs.lines().take(4).collect::<Vec<_>>().join("\n");
        assert!(
            g_hdr.contains("using GlobalTool = Rust.GlobalTool;"),
            "{g_hdr}"
        );
    }

    #[test]
    fn effects_locals_take_no_parameter_name() {
        // `var error = fx.GetProperty("error")` under a parameter named `error` does not compile
        // (CS0136), and the same goes for `fx` and `after`.
        let param = |name: &str, ty: &str| crate::ts::exports::Param {
            name: name.into(),
            native_type: Some(ty.into()),
            ..Default::default()
        };
        let m = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: std::path::PathBuf::new(),
            root_written: None,
            unit: "Fill.cs".into(),
            language: crate::lang::Lang::Csharp,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "fill-rs".into(),
            exports: vec![ExportedFn {
                name: "Fill".into(),
                prototype: Some("Acme.Fill(List<int> fx, List<int> after, string error)".into()),
                params: vec![
                    param("fx", "List<int>"),
                    param("after", "List<int>"),
                    param("error", "string"),
                ],
                mutates: vec!["fx".into()],
                ..Default::default()
            }],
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
        };
        let cs = wrapper(&m, &Default::default());
        // Every parameter keeps its name; the three locals move out of their way.
        assert!(
            cs.contains("public static void Fill(List<int> fx, List<int> after, string error)"),
            "{cs}"
        );
        assert!(
            cs.contains("var _fx = global::RustAnything.FillRsNative.Effects(\"Fill\""),
            "{cs}"
        );
        assert!(
            cs.contains("var _after = _fx.GetProperty(\"after\");"),
            "{cs}"
        );
        assert!(cs.contains("Convert<List<int>>(_after[0])"), "{cs}");
        assert!(
            cs.contains("var _error = _fx.GetProperty(\"error\");"),
            "{cs}"
        );
        assert!(
            cs.contains("if (_error.ValueKind != global::System.Text.Json.JsonValueKind.Null)"),
            "{cs}"
        );
        assert!(cs.contains("Failure(_error.GetString() ?? \"\")"), "{cs}");
    }

    #[test]
    fn escaped_method_names_are_unescaped_in_driver_targets() {
        let source = "namespace Acme.Tools;\n\
            public static class Runner\n\
            {\n\
                public static int @class(string @event = \"x\") => @event.Length;\n\
            }\n";
        let fns = crate::lang::csharp::exports("Runner.cs", source);
        assert_eq!(fns.len(), 1);
        assert_eq!(fns[0].name, "@class");
        assert!(fns[0].blocker.is_none(), "{:?}", fns[0].blocker);
        let m = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: std::path::PathBuf::new(),
            root_written: None,
            unit: "Runner.cs".into(),
            language: crate::lang::Lang::Csharp,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "runner-rs".into(),
            exports: fns,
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
        };
        let t = &targets(&m)["@class"];
        assert_eq!(t["original"], "Acme.Tools.Runner");
        assert_eq!(t["rust"], "Acme.Tools.Rust.Runner");
        assert_eq!(t["method"], "class");
        let cs = wrapper(&m, &Default::default());
        assert!(
            cs.contains("public static int @class(string @event = \"x\")"),
            "{cs}"
        );
    }

    #[test]
    fn wrapper_path_keeps_native_suffix_in_crate_name() {
        let make = |crate_name: &str| Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: std::path::PathBuf::new(),
            root_written: None,
            unit: "Foo.cs".into(),
            language: crate::lang::Lang::Csharp,
            kind: crate::bridge::Kind::Ffi,
            crate_name: crate_name.into(),
            exports: vec![],
            classes: vec![],
            js_only: vec![],
            batches: vec![],
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        assert_eq!(wrapper_path(&make("native")), "cs/Native.cs");
        assert_eq!(wrapper_path(&make("foo_native")), "cs/FooNative.cs");
    }
}
