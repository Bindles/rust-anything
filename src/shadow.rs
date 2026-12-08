//! Step 4: a drop-in module that runs the TS original and the Rust port side by side.
//!
//! Import the generated module where the app imported the original. Every call returns the
//! original's result; the Rust result is compared and mismatches are reported. Once production
//! traffic shows no mismatches, `RUST_ANYTHING_MODE=new` switches to Rust, still without a code change.

use crate::walk::Canonical;
use std::path::{Component, Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::Serialize;

use crate::bridge::Manifest;
use crate::harness::CODEC_JS;

#[derive(Debug, Serialize)]
pub struct ShadowOutcome {
    pub path: PathBuf,
    pub exports: Vec<String>,
}

pub(crate) fn manual_switch_advice(crate_dir: &Path, manifest: &Manifest) -> Option<String> {
    use crate::lang::Lang;

    let advice = match manifest.language {
        Lang::Php => format!(
            "PHP cannot redefine a function once the original is loaded, so there is no shadow \
             module for PHP yet; once `diff` passes, require {} in place of the original files{}",
            crate_dir
                .join(crate::codegen_php::wrapper_path(manifest))
                .display(),
            kept_first(manifest)
        ),
        Lang::Swift => format!(
            "Swift binds calls when it compiles, so there is no shadow module for Swift yet; once \
             `diff` passes, compile {} into the target in place of the original file{}",
            crate_dir
                .join(crate::codegen_swift::wrapper_path(manifest))
                .display(),
            kept_first(manifest)
        ),
        Lang::Csharp => format!(
            "C# binds calls when it compiles, so there is no shadow module for C# yet; once `diff` \
             passes, compile {} into the project and call the {} classes (or alias \
             them with `using`), with the built library next to the app",
            crate_dir
                .join(crate::codegen_csharp::wrapper_path(manifest))
                .display(),
            crate::codegen_csharp::rust_namespaces_text(manifest)
        ),
        _ => return None,
    };
    Some(advice)
}

pub(crate) fn link_switch_advice(crate_dir: &Path, manifest: &Manifest) -> Option<String> {
    (manifest.language == crate::lang::Lang::C).then(|| {
        format!(
            "C switches at link time. From {}, to switch to Rust, link target/release/lib{}.a \
             (or the .so) instead of the C objects. To run both and compare, run `rust-anything \
             shadow`, compile the original C sources with the -D flags in shadow/flags.txt, then \
             link the shadow with those compiled objects{}",
            crate_dir.display(),
            manifest.lib_name(),
            kept_first(manifest),
        )
    })
}

pub(crate) fn unsupported_shadow_advice(crate_dir: &Path, manifest: &Manifest) -> Option<String> {
    if manifest.language == crate::lang::Lang::Powershell {
        return Some(format!(
            "there is no shadow module for PowerShell yet; once `diff` passes, `rust-anything \
             enable {}` dot-sources {} at the end of the original file",
            crate::app::cli_path(crate_dir),
            crate_dir
                .join(crate::codegen_powershell::wrapper_path(manifest))
                .display()
        ));
    }
    manual_switch_advice(crate_dir, manifest)
}

pub fn shadow(crate_dir: &Path, out: Option<&Path>) -> Result<ShadowOutcome> {
    let manifest = Manifest::load(crate_dir)?;
    let crate_dir = crate_dir
        .canonical()
        .with_context(|| format!("resolving {}", crate_dir.display()))?;
    if manifest.language == crate::lang::Lang::Python {
        return shadow_python(&crate_dir, &manifest, out);
    }
    if manifest.kind == crate::bridge::Kind::CAbi {
        return shadow_c(&crate_dir, &manifest, out);
    }
    if matches!(
        manifest.language,
        crate::lang::Lang::Java | crate::lang::Lang::Kotlin
    ) {
        let dir = out.map_or_else(|| crate_dir.join("java"), Path::to_path_buf);
        let port = std::fs::read_to_string(crate_dir.join("src/port.rs")).unwrap_or_default();
        let mut api = crate::codegen::parse_port(&port);
        crate::bridge::match_export_names(&manifest, &mut api);
        let files = crate::codegen_java::shadows(&manifest, &api);
        for (path, _) in &files {
            let target = dir.join(path.trim_start_matches("shadow/"));
            if target.exists() {
                bail!("{} exists; remove it first or pass --out", target.display());
            }
        }
        let mut first = None;
        for (path, text) in &files {
            let target = dir.join(path.trim_start_matches("shadow/"));
            let folder = target.parent().context("no folder")?;
            std::fs::create_dir_all(folder)
                .with_context(|| format!("creating {}", folder.display()))?;
            std::fs::write(&target, with_kill_switch(text, &manifest.crate_name))
                .with_context(|| format!("writing {}", target.display()))?;
            first.get_or_insert(target);
        }
        return Ok(ShadowOutcome {
            path: first.context("no class to shadow")?,
            exports: manifest.exports.iter().map(|f| f.name.clone()).collect(),
        });
    }
    if let Some(advice) = unsupported_shadow_advice(&crate_dir, &manifest) {
        bail!("{advice}");
    }
    if manifest.language == crate::lang::Lang::Ruby {
        let path = match out {
            Some(p) => p.to_path_buf(),
            None => crate_dir
                .join("ruby")
                .join(format!("{}_shadow.rb", manifest.lib_name())),
        };
        if path.exists() {
            bail!("{} exists; remove it first or pass --out", path.display());
        }
        let dir = path.parent().context("output path has no folder")?;
        std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
        // `build` puts the extension in `<crate>/ruby`; the shadow may be written anywhere, so say
        // where it is from the shadow's own folder (just its name when they are the same folder).
        let extension = crate_dir
            .canonical()?
            .join("ruby")
            .join(format!("{}_native", manifest.lib_name()));
        let native = relative(&dir.canonical()?, &extension);
        let native = native.strip_prefix("./").unwrap_or(&native);
        std::fs::write(
            &path,
            with_kill_switch(
                &crate::codegen_ruby::shadow(&manifest, native),
                &manifest.crate_name,
            ),
        )
        .with_context(|| format!("writing {}", path.display()))?;
        return Ok(ShadowOutcome {
            path,
            exports: manifest.exports.iter().map(|f| f.name.clone()).collect(),
        });
    }
    if manifest.language == crate::lang::Lang::Go {
        let pkg = crate::codegen_go::package_name(&manifest);
        let path = match out {
            Some(p) => p.to_path_buf(),
            None => crate_dir
                .join("go")
                .join("shadow")
                .join(format!("{pkg}.go")),
        };
        if path.exists() {
            bail!("{} exists; remove it first or pass --out", path.display());
        }
        let dir = path.parent().context("output path has no folder")?;
        std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
        let original = crate::harness_go::import_path(&manifest)?;
        std::fs::write(
            &path,
            with_kill_switch(
                &crate::codegen_go::shadow(&manifest, &original),
                &manifest.crate_name,
            ),
        )
        .with_context(|| format!("writing {}", path.display()))?;
        let _ = crate::process::output(
            std::process::Command::new("gofmt").arg("-w").arg(&path),
            crate::process::QUICK,
        );
        return Ok(ShadowOutcome {
            path,
            exports: manifest.exports.iter().map(|f| f.name.clone()).collect(),
        });
    }
    let mut files: Vec<&str> = manifest
        .exports
        .iter()
        .map(|f| f.file.as_str())
        .chain(manifest.js_only.iter().map(|j| j.file.as_str()))
        .chain(manifest.classes.iter().map(|c| c.file.as_str()))
        .collect();
    files.sort_unstable();
    files.dedup();
    let stem = manifest.crate_name.trim_end_matches("-rs");
    let path = match out {
        Some(p) => p.to_path_buf(),
        None => crate_dir.join("shadow").join(format!("{stem}.shadow.ts")),
    };
    if path.exists() {
        bail!("{} exists; remove it first or pass --out", path.display());
    }
    let dir = path.parent().context("output path has no folder")?;
    std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    let dir = dir.canonical()?;

    let mut shadow_helper = "raShadow".to_owned();
    let exported_names = manifest
        .exports
        .iter()
        .map(|f| f.name.as_str())
        .chain(manifest.classes.iter().map(|c| c.name.as_str()))
        .chain(manifest.js_only.iter().map(|j| j.name.as_str()))
        .collect::<std::collections::HashSet<_>>();
    let mut suffix = 0;
    while exported_names.contains(shadow_helper.as_str()) {
        suffix += 1;
        shadow_helper = format!("raShadow{suffix}");
    }

    let mut code = String::from(
        "// Generated by rust-anything: runs the TS original and the Rust port side by side.\n\
         // RUST_ANYTHING_MODE=old: original only. shadow (default): original result, Rust compared.\n\
         // new: Rust only. Report mismatches with `onMismatch`; counts are in `shadowStats`.\n\
         /* eslint-disable */\n\
         import { createRequire } from 'node:module'\n",
    );
    for (i, file) in files.iter().enumerate() {
        code.push_str(&format!(
            "import * as legacy{i} from '{}'\n",
            relative(&dir, &manifest.root.join(file))
        ));
    }
    code.push_str(&format!(
        "\ntype Mode = 'old' | 'shadow' | 'new'\n\
         export interface Mismatch {{ fn: string, args: unknown[], expected: unknown, actual: unknown }}\n\
         // The helpers live in one object, so an export named `enc`, `same`, `check`... cannot clash\n\
         // with them (each export is declared at the top level under its own name).\n\
         const {shadow_helper} = (() => {{\n\
         const mode: Mode = ((globalThis as any).process?.env?.RUST_ANYTHING_MODE ?? 'shadow') as Mode\n\
         let native: any = null\n\
         if (mode !== 'old') {{\n\
         \x20 try {{\n\
         \x20   native = createRequire(import.meta.url)('{native}')\n\
         \x20 }}\n\
         \x20 catch (error) {{\n\
         \x20   if (mode === 'new') throw error\n\
         \x20   console.warn('[rust-anything] Rust module not loaded, running the original only:', (error as Error).message)\n\
         \x20 }}\n\
         }}\n\
         const shadowStats = {{ calls: 0, mismatches: 0 }}\n\
         let report = (m: Mismatch): void => {{\n\
         \x20 if (shadowStats.mismatches <= 10) console.warn('[rust-anything] mismatch in', m.fn, JSON.stringify(encoded(m.args)), 'expected', JSON.stringify(m.expected), 'got', JSON.stringify(m.actual))\n\
         }}\n\
         function onMismatch(handler: (m: Mismatch) => void): void {{\n\
         \x20 report = handler\n\
         }}\n\
         {codec}\n\
         let unencodable = 0\n\
         function encoded(v: unknown): unknown {{\n\
         \x20 try {{\n\
         \x20   return enc(v)\n\
         \x20 }}\n\
         \x20 catch {{\n\
         \x20   return {{ $unencodable: (v as any)?.constructor?.name ?? typeof v, seq: ++unencodable }}\n\
         \x20 }}\n\
         }}\n\
         function compare(name: string, args: unknown[], want: unknown, actual: unknown): void {{\n\
         \x20 if (!same(want, actual)) {{\n\
         \x20   shadowStats.mismatches++\n\
         \x20   report({{ fn: name, args, expected: want, actual }})\n\
         \x20 }}\n\
         }}\n\
         function check(name: string, args: unknown[], want: unknown, run: () => unknown): void {{\n\
         \x20 shadowStats.calls++\n\
         \x20 let result: unknown\n\
         \x20 try {{\n\
         \x20   result = run()\n\
         \x20 }}\n\
         \x20 catch (error) {{\n\
         \x20   return compare(name, args, want, {{ error: thrownText(error) }})\n\
         \x20 }}\n\
         \x20 // An async port: compare when it settles; callers never wait for Rust.\n\
         \x20 if (result && typeof (result as any).then === 'function') {{\n\
         \x20   (result as Promise<unknown>).then(\n\
         \x20     value => compare(name, args, want, {{ ok: encoded(value) }}),\n\
         \x20     error => compare(name, args, want, {{ error: thrownText(error) }}),\n\
         \x20   )\n\
         \x20   return\n\
         \x20 }}\n\
         \x20 compare(name, args, want, {{ ok: encoded(result) }})\n\
         }}\n\
         function thrown(error: unknown): {{ error: string }} {{\n\
         \x20 return {{ error: thrownText(error) }}\n\
         }}\n\
         // What a throw says, compared as a port can say it: a Rust String has no lone surrogate, so\n\
         // each one in the original's message reads as U+FFFD, as recordings keep it.\n\
         function thrownText(error: unknown): string {{\n\
         \x20 const text = String((error as Error)?.message ?? error)\n\
         \x20 let out = ''\n\
         \x20 for (let i = 0; i < text.length; i++) {{\n\
         \x20   const unit = text.charCodeAt(i)\n\
         \x20   if (unit >= 0xd800 && unit <= 0xdbff && (text.charCodeAt(i + 1) & 0xfc00) === 0xdc00) {{\n\
         \x20     out += text.slice(i, i + 2)\n\
         \x20     i++\n\
         \x20   }}\n\
         \x20   else out += unit >= 0xd800 && unit <= 0xdfff ? '\\ufffd' : text[i]\n\
         \x20 }}\n\
         \x20 return out\n\
         }}\n\
         /** What a call changed and printed, for the exports whose port changes arguments or prints. */\n\
         const effectful = new Set<string>({effectful})\n\
         function ran(run: () => unknown, passThrough: boolean): {{ value?: unknown, error?: unknown, threw: boolean, text: string }} {{\n\
         \x20 const stream = process.stdout\n\
         \x20 const original = stream.write\n\
         \x20 let text = ''\n\
         \x20 stream.write = function (chunk: any, ...rest: any[]): boolean {{\n\
         \x20   text += typeof chunk === 'string' ? chunk : Buffer.from(chunk).toString()\n\
         \x20   return passThrough ? original.call(stream, chunk, ...rest) : true\n\
         \x20 }} as any\n\
         \x20 try {{\n\
         \x20   return {{ value: run(), threw: false, text }}\n\
         \x20 }}\n\
         \x20 catch (error) {{\n\
         \x20   return {{ error, threw: true, text }}\n\
         \x20 }}\n\
         \x20 finally {{\n\
         \x20   stream.write = original\n\
         \x20 }}\n\
         }}\n\
         // The original runs on the caller's arguments and prints as usual; Rust runs on copies taken\n\
         // before, with its output held back, and both are compared on result, arguments after the\n\
         // call and what was printed.\n\
         function callEffectful(name: string, legacy: any, args: unknown[]): any {{\n\
         \x20 let theirs: unknown[] | null = null\n\
         \x20 try {{ theirs = structuredClone(args) }} catch {{ theirs = null }}\n\
         \x20 const first = ran(() => legacy(...args), true)\n\
         \x20 if (theirs && !(first.value && typeof (first.value as any).then === 'function')) {{\n\
         \x20   shadowStats.calls++\n\
         \x20   const second = ran(() => native[name](...theirs!), false)\n\
         \x20   const view = (r: typeof first, after: unknown[]): unknown => ({{ ...(r.threw ? {{ error: thrownText(r.error) }} : {{ ok: encoded(r.value) }}), args_after: encoded(after), stdout: r.text }})\n\
         \x20   compare(name, args, view(first, args), view(second, theirs))\n\
         \x20 }}\n\
         \x20 if (first.threw) throw first.error\n\
         \x20 return first.value\n\
         }}\n\
         function call(name: string, legacy: any, args: unknown[]): any {{\n\
         \x20 if (mode === 'old' || !native) return legacy(...args)\n\
         \x20 if (mode === 'new') return native[name](...args)\n\
         \x20 if (effectful.has(name)) return callEffectful(name, legacy, args)\n\
         \x20 // The original's result is always what callers get; it runs first and may throw, and then\n\
         \x20 // Rust has to fail the same way (the message is compared), which is where a port that\n\
         \x20 // validates differently shows.\n\
         \x20 let expected: unknown\n\
         \x20 try {{\n\
         \x20   expected = legacy(...args)\n\
         \x20 }} catch (error) {{\n\
         \x20   check(name, args, thrown(error), () => native[name](...args))\n\
         \x20   throw error\n\
         \x20 }}\n\
         \x20 if (expected && typeof (expected as any).then === 'function') {{\n\
         \x20   return (expected as Promise<unknown>).then((value) => {{\n\
         \x20     check(name, args, {{ ok: encoded(value) }}, () => native[name](...args))\n\
         \x20     return value\n\
         \x20   }}, (error) => {{\n\
         \x20     check(name, args, thrown(error), () => native[name](...args))\n\
         \x20     throw error\n\
         \x20   }})\n\
         \x20 }}\n\
         \x20 check(name, args, {{ ok: encoded(expected) }}, () => native[name](...args))\n\
         \x20 return expected\n\
         }}\n\
         return {{ mode, native, shadowStats, onMismatch, report: (m: Mismatch): void => report(m), encoded, thrown, check, call }}\n\
         }})()\n\
         export const shadowStats = {shadow_helper}.shadowStats\n\
         /** Replace the default reporter (console.warn for the first 10 mismatches). */\n\
         export function onMismatch(handler: (m: Mismatch) => void): void {{\n\
         \x20 {shadow_helper}.onMismatch(handler)\n\
         }}\n",
        native = relative(&dir, &crate_dir.join("index.cjs")),
        effectful = serde_json::to_string(
            &manifest
                .exports
                .iter()
                .filter(|f| !f.mutates.is_empty() || f.prints)
                .map(|f| f.name.as_str())
                .collect::<Vec<_>>()
        )?,
        codec = CODEC_JS.trim().replace("const enc = (v, stack = [])", "const enc = (v: any, stack: any[] = []): any")
            .replace("const dec = (v)", "const dec = (v: any): any")
            .replace("const canon = (v, sort)", "const canon = (v: any, sort: boolean): any")
            .replace("const same = (a, b, sort = false)", "const same = (a: unknown, b: unknown, sort = false): boolean"),
        shadow_helper = shadow_helper,
    ));
    for f in &manifest.exports {
        let i = files.iter().position(|file| *file == f.file).unwrap_or(0);
        code.push_str(&format!(
            "\nexport const {name}: typeof legacy{i}.{name} = ((...args: unknown[]) => {shadow_helper}.call('{name}', legacy{i}.{name}, args)) as any\n",
            name = f.name,
            shadow_helper = shadow_helper
        ));
    }
    for c in &manifest.classes {
        let i = files.iter().position(|file| *file == c.file).unwrap_or(0);
        let methods: String = c
            .methods
            .iter()
            .map(|m| format!("  {name}(...args: any[]): any {{\n    return this.#call('{name}', args)\n  }}\n", name = m.name))
            .collect();
        code.push_str(&format!(
            "\n/** `{name}`: a TS instance and a Rust instance side by side; callers get the TS results. */\n\
             export class {name} {{\n\
             \x20 #legacy: any = null\n\
             \x20 #native: any = null\n\
             \x20 constructor(...args: any[]) {{\n\
             \x20   if ({shadow_helper}.mode === 'new' && {shadow_helper}.native) {{\n\
             \x20     this.#native = new {shadow_helper}.native.{name}(...args)\n\
             \x20     return\n\
             \x20   }}\n\
             \x20   this.#legacy = new (legacy{i} as any).{name}(...args)\n\
             \x20   if ({shadow_helper}.mode === 'old' || !{shadow_helper}.native) return\n\
             \x20   try {{\n\
             \x20     this.#native = new {shadow_helper}.native.{name}(...args)\n\
             \x20   }}\n\
             \x20   catch (error) {{\n\
             \x20     shadowStats.mismatches++\n\
             \x20     {shadow_helper}.report({{ fn: '{name} constructor', args, expected: {{ ok: true }}, actual: {{ error: String((error as Error)?.message ?? error) }} }})\n\
             \x20   }}\n\
             \x20 }}\n\
             {methods}             \x20 #call(method: string, args: unknown[]): any {{\n\
             \x20   if (!this.#legacy) return this.#native[method](...args)\n\
             \x20   if (!this.#native) return this.#legacy[method](...args)\n\
             \x20   let expected: unknown\n\
             \x20   try {{\n\
             \x20     expected = this.#legacy[method](...args)\n\
             \x20   }} catch (error) {{\n\
             \x20     {shadow_helper}.check(`{name}.${{method}}`, args, {shadow_helper}.thrown(error), () => this.#native[method](...args))\n\
             \x20     throw error\n\
             \x20   }}\n\
             \x20   {shadow_helper}.check(`{name}.${{method}}`, args, {{ ok: {shadow_helper}.encoded(expected) }}, () => this.#native[method](...args))\n\
             \x20   return expected\n\
             \x20 }}\n\
             }}\n",
            name = c.name,
            shadow_helper = shadow_helper
        ));
    }
    for j in &manifest.js_only {
        let i = files.iter().position(|file| *file == j.file).unwrap_or(0);
        code.push_str(&format!(
            "\n/** Stays in TS ({}). */\nexport const {name} = legacy{i}.{name}\n",
            j.reason,
            name = j.name
        ));
    }
    let defaults: Vec<&&str> = files
        .iter()
        .filter(|file| has_default_export(&manifest.root.join(file)))
        .collect();
    for file in &files {
        let target = relative(&dir, &manifest.root.join(file));
        code.push_str(&format!("\nexport * from '{target}'\n"));
        if defaults.len() == 1 && defaults[0] == file {
            code.push_str(&format!("export {{ default }} from '{target}'\n"));
        }
    }
    std::fs::write(&path, with_kill_switch(&code, &manifest.crate_name))
        .with_context(|| format!("writing {}", path.display()))?;
    Ok(ShadowOutcome {
        path,
        exports: manifest
            .exports
            .iter()
            .map(|f| f.name.clone())
            .chain(manifest.classes.iter().map(|c| format!("class {}", c.name)))
            .collect(),
    })
}

/// Makes the shadow honor the unit's kill switch, `RUST_ANYTHING_UNIT_<NAME>=original`, before
/// `RUST_ANYTHING_MODE`: the original package can send one unit back on its own.
/// What a refusal adds when the wrapper it points to leaves out functions that stay in the
/// original file (issue #1198); empty when none stay.
fn kept_first(manifest: &Manifest) -> String {
    crate::bridge::kept_cut_over(&manifest.js_only, manifest.language.name(), None)
        .map(|note| format!("; {note}"))
        .unwrap_or_default()
}

fn has_default_export(path: &std::path::Path) -> bool {
    let Ok(src) = std::fs::read_to_string(path) else {
        return false;
    };
    src.lines().any(|line| {
        let trimmed = line.trim_start();
        trimmed.starts_with("export default ")
            || trimmed.starts_with("export default{")
            || trimmed.starts_with("export default(")
            || (trimmed.starts_with("export {") && trimmed.contains("as default"))
    })
}

fn with_kill_switch(text: &str, crate_name: &str) -> String {
    let switch = crate::front_door::kill_switch(crate_name);
    text.replacen(
        "((globalThis as any).process?.env?.RUST_ANYTHING_MODE ?? 'shadow')",
        &format!(
            "((globalThis as any).process?.env?.{switch} === 'original' ? 'old' : ((globalThis as any).process?.env?.RUST_ANYTHING_MODE ?? 'shadow'))"
        ),
        1,
    )
    .replacen(
        "_MODE = os.environ.get(\"RUST_ANYTHING_MODE\", \"shadow\")",
        &format!(
            "_MODE = \"old\" if os.environ.get(\"{switch}\") == \"original\" else os.environ.get(\"RUST_ANYTHING_MODE\", \"shadow\")"
        ),
        1,
    )
    .replacen(
        "MODE = ENV.fetch(\"RUST_ANYTHING_MODE\", \"shadow\")",
        &format!(
            "MODE = ENV[\"{switch}\"] == \"original\" ? \"old\" : ENV.fetch(\"RUST_ANYTHING_MODE\", \"shadow\")"
        ),
        1,
    )
    .replacen(
        "var mode = func() string {\n",
        &format!(
            "var mode = func() string {{\n\tif os.Getenv(\"{switch}\") == \"original\" {{\n\t\treturn \"old\"\n\t}}\n"
        ),
        1,
    )
    .replace(
        "System.getProperty(\"rust-anything.mode\", \"shadow\")",
        &format!(
            "(\"original\".equals(System.getenv(\"{switch}\")) ? \"old\" : System.getProperty(\"rust-anything.mode\", \"shadow\"))"
        ),
    )
}

/// An ES import specifier for `to`, relative to the folder `from`.
pub(crate) fn relative(from: &Path, to: &Path) -> String {
    let from: Vec<Component> = from.components().collect();
    let to_parts: Vec<Component> = to.components().collect();
    let common = from
        .iter()
        .zip(&to_parts)
        .take_while(|(a, b)| a == b)
        .count();
    let mut parts: Vec<String> =
        std::iter::repeat_n("..".to_string(), from.len() - common).collect();
    parts.extend(
        to_parts[common..]
            .iter()
            .map(|c| c.as_os_str().to_string_lossy().into_owned()),
    );
    let joined = parts.join("/");
    if joined.starts_with("..") {
        joined
    } else {
        format!("./{joined}")
    }
}

/// The Python shadow module: same functions and classes, original first, Rust compared.
fn shadow_python(
    crate_dir: &Path,
    manifest: &Manifest,
    out: Option<&Path>,
) -> Result<ShadowOutcome> {
    let stem = manifest
        .crate_name
        .trim_end_matches("-rs")
        .replace('-', "_");
    let path = match out {
        Some(p) => p.to_path_buf(),
        None => crate_dir.join("shadow").join(format!("{stem}_shadow.py")),
    };
    if path.exists() {
        bail!("{} exists; remove it first or pass --out", path.display());
    }
    let dir = path.parent().context("output path has no folder")?;
    std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    let mut files: Vec<&str> = manifest
        .exports
        .iter()
        .map(|f| f.file.as_str())
        .chain(manifest.classes.iter().map(|c| c.file.as_str()))
        .chain(manifest.js_only.iter().map(|j| j.file.as_str()))
        .collect();
    files.sort_unstable();
    files.dedup();
    let module_of = |file: &str| files.iter().position(|f| *f == file).unwrap_or(0);
    let sources = format!(
        "[{}]",
        files
            .iter()
            .map(|f| format!("{:?}", manifest.root.join(f).to_string_lossy()))
            .collect::<Vec<_>>()
            .join(", ")
    );
    // The exports whose port changes arguments or prints: run on copies, compared on all three.
    let effectful_names = format!(
        "{{{}}}",
        manifest
            .exports
            .iter()
            .filter(|f| !f.mutates.is_empty() || f.prints)
            .map(|f| format!("{:?}", f.name))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let mut code = format!(
        "\"\"\"Generated by rust-anything: runs the Python original and the Rust port side by side.\n\n\
         RUST_ANYTHING_MODE=old: original only. shadow (default): original result, Rust compared.\n\
         new: Rust only. Report mismatches with `on_mismatch`; counts are in `stats`.\n\"\"\"\n\
         import contextlib\nimport copy\nimport importlib\nimport io\nimport json\nimport math\nimport os\nimport sys\nimport threading\n\n\
         _MODE = os.environ.get(\"RUST_ANYTHING_MODE\", \"shadow\")\n\
         _SOURCES = {sources}\n\
         _PACKAGE_DIR = {package_dir:?}\n{driver_helpers}\n\
         _legacy = [load(p) for p in _SOURCES]\n\
         _native = None\n\
         if _MODE != \"old\":\n    try:\n        sys.path.insert(0, _PACKAGE_DIR)\n        _native = importlib.import_module({lib:?})\n\
         \x20   except ImportError as error:\n        if _MODE == \"new\":\n            raise\n\
         \x20       print(\"[rust-anything] Rust module not loaded, running the original only:\", error, file=sys.stderr)\n\n\
         stats = {{\"calls\": 0, \"mismatches\": 0}}\n\n\n\
         def _default_report(m):\n    if stats[\"mismatches\"] <= 10:\n        print(\"[rust-anything] mismatch in\", m[\"fn\"], m, file=sys.stderr)\n\n\n\
         _report = _default_report\n\n\n\
         def on_mismatch(handler):\n    \"\"\"Replace the default reporter (stderr for the first 10 mismatches).\"\"\"\n    global _report\n    _report = handler\n\n\n\
         def _snapshot(kwargs):\n    \"\"\"The keyword arguments as they are before the call, detached from what the call may change.\n\n    The shadow must never fail the caller's call: a value that cannot be encoded (an iterator that\n    raises, a structure too deep) is named by its type instead.\n    \"\"\"\n    if not kwargs:\n        return None\n    return {{key: _encoded(value) for key, value in kwargs.items()}}\n\n\n\
         def _encoded(value):\n    try:\n        return enc(value)\n    except (KeyboardInterrupt, SystemExit):\n        raise\n    except BaseException:  # noqa: BLE001\n        return {{\"$unencodable\": type(value).__name__}}\n\n\n\
         def _entry(name, args, snapshot, expected, actual):\n    \"\"\"One mismatch report; the keyword arguments of the call are in it when it had any.\"\"\"\n    entry = {{\"fn\": name, \"args\": args, \"expected\": expected, \"actual\": actual}}\n    if snapshot:\n        entry[\"kwargs\"] = snapshot\n    return entry\n\n\n\
         def _check(name, args, snapshot, expected, run, raised=None):\n    stats[\"calls\"] += 1\n    try:\n        actual = {{\"ok\": enc(run())}}\n\
         \x20   except (KeyboardInterrupt, SystemExit):\n        raise\n    except BaseException as e:  # noqa: BLE001\n        actual = {{\"error\": error_text(e)}}\n\
         \x20   want = {{\"error\": error_text(raised)}} if raised is not None else {{\"ok\": _encoded(expected)}}\n    if canon(want, False) != canon(actual, False):\n\
         \x20       stats[\"mismatches\"] += 1\n        _report(_entry(name, args, snapshot, want, actual))\n\n\n\
         _EFFECTFUL = {effectful}\n\n\n\
         _local = threading.local()\n_lock = threading.Lock()\n_stdout = {{\"proxy\": None, \"users\": 0}}\n\n\n\
         class _Stdout:\n    def __init__(self, real):\n        self._real = real\n\n\
         \x20   def write(self, text):\n        for buffer, passes in reversed(getattr(_local, \"sinks\", [])):\n            buffer.write(text)\n            if not passes:\n                return len(text)\n        return self._real.write(text)\n\n\
         \x20   def writelines(self, lines):\n        for line in lines:\n            self.write(line)\n\n\
         \x20   def __getattr__(self, name):\n        return getattr(self._real, name)\n\n\n\
         class _Capture(io.StringIO):\n    # A call's output, and the empty writes in it: a `stdout` string cannot show those.\n    def __init__(self):\n        super().__init__()\n        self.empty = 0\n\n    def write(self, text):\n        if not text:\n            self.empty += 1\n        return super().write(text)\n\n\n\
         @contextlib.contextmanager\ndef _printed(buffer, passes):\n    with _lock:\n        if _stdout[\"users\"] == 0:\n            _stdout[\"proxy\"] = _Stdout(sys.stdout)\n            sys.stdout = _stdout[\"proxy\"]\n        _stdout[\"users\"] += 1\n\
         \x20   sinks = getattr(_local, \"sinks\", None)\n    if sinks is None:\n        sinks = _local.sinks = []\n    sinks.append((buffer, passes))\n    try:\n        yield\n    finally:\n        sinks.pop()\n\
         \x20       with _lock:\n            _stdout[\"users\"] -= 1\n            if _stdout[\"users\"] == 0:\n                if sys.stdout is _stdout[\"proxy\"]:\n                    sys.stdout = _stdout[\"proxy\"]._real\n                _stdout[\"proxy\"] = None\n\n\n\
         def _call_effectful(module, name, args, kwargs):\n    \"\"\"The original runs on the caller's arguments and prints as usual; Rust runs on copies taken before,\n    with its output held back; both are compared on result, arguments after the call and output.\"\"\"\n\
         \x20   legacy = getattr(_legacy[module], name)\n    try:\n        theirs = copy.deepcopy((args, kwargs))\n    except BaseException:  # noqa: BLE001\n        theirs = None\n\
         \x20   printed, raised, expected = _Capture(), None, None\n    try:\n        with _printed(printed, True):\n            expected = legacy(*args, **kwargs)\n\
         \x20   except (KeyboardInterrupt, SystemExit):\n        raise\n    except BaseException as e:  # noqa: BLE001\n        raised = e\n\
         \x20   if theirs is not None:\n        stats[\"calls\"] += 1\n        want = {{\"error\": error_text(raised)}} if raised is not None else {{\"ok\": _encoded(expected)}}\n\
         \x20       want[\"args_after\"], want[\"stdout\"] = [_encoded(a) for a in args], printed.getvalue()\n        held = io.StringIO()\n        try:\n            with _printed(held, False):\n                got = {{\"ok\": enc(getattr(_native, name)(*theirs[0], **theirs[1]))}}\n\
         \x20       except (KeyboardInterrupt, SystemExit):\n            raise\n        except BaseException as e:  # noqa: BLE001\n            got = {{\"error\": error_text(e)}}\n\
         \x20       got[\"args_after\"], got[\"stdout\"] = [_encoded(a) for a in theirs[0]], held.getvalue()\n\
         \x20       if canon(want, False) != canon(got, False):\n            stats[\"mismatches\"] += 1\n            _report(_entry(name, list(args), _snapshot(kwargs), want, got))\n        elif printed.empty:\n            stats[\"uncompared_empty_writes\"] = stats.get(\"uncompared_empty_writes\", 0) + 1\n            if stats[\"uncompared_empty_writes\"] <= 10:\n                print(\"[rust-anything] empty write not compared in\", name, file=sys.stderr)\n\
         \x20   if raised is not None:\n        raise raised\n    return expected\n\n\n\
         def _call(module, name, args, kwargs):\n    legacy = getattr(_legacy[module], name)\n    if _native is None:\n        return legacy(*args, **kwargs)\n\
         \x20   if _MODE == \"new\":\n        return getattr(_native, name)(*args, **kwargs)\n    if name in _EFFECTFUL:\n        return _call_effectful(module, name, args, kwargs)\n    snapshot = _snapshot(kwargs)\n    try:\n        expected = legacy(*args, **kwargs)\n\
         \x20   except (KeyboardInterrupt, SystemExit):\n        raise\n    except BaseException as e:  # noqa: BLE001\n\
         \x20       # The original raised: callers get that, and Rust has to raise the same.\n\
         \x20       _check(name, list(args), snapshot, None, lambda: getattr(_native, name)(*args, **kwargs), e)\n        raise\n\
         \x20   _check(name, list(args), snapshot, expected, lambda: getattr(_native, name)(*args, **kwargs))\n    return expected\n",
        sources = sources,
        package_dir = crate_dir.join("python").to_string_lossy(),
        effectful = effectful_names,
        lib = manifest.lib_name(),
        driver_helpers = py_helpers(),
    );
    for f in &manifest.exports {
        code.push_str(&format!(
            "\n\ndef {name}(*args, **kwargs):\n    return _call({m}, {name:?}, args, kwargs)\n",
            name = f.name,
            m = module_of(&f.file)
        ));
    }
    for c in &manifest.classes {
        let methods: String = c
            .methods
            .iter()
            .map(|m| {
                format!(
                    "\n    def {name}(self, *args, **kwargs):\n        return self._call({name:?}, args, kwargs)\n",
                    name = m.name
                )
            })
            .collect();
        code.push_str(&format!(
            "\n\nclass {name}:\n    \"\"\"A Python instance and a Rust instance side by side; callers get the Python results.\"\"\"\n\n\
             \x20   def __init__(self, *args, **kwargs):\n        self._legacy = None\n        self._native = None\n\
             \x20       if _MODE == \"new\" and _native is not None:\n            self._native = _native.{name}(*args, **kwargs)\n            return\n\
             \x20       snapshot = _snapshot(kwargs)\n        self._legacy = getattr(_legacy[{m}], {name:?})(*args, **kwargs)\n        if _native is None or _MODE == \"old\":\n            return\n\
             \x20       try:\n            self._native = _native.{name}(*args, **kwargs)\n        except (KeyboardInterrupt, SystemExit):\n            raise\n        except BaseException as e:  # noqa: BLE001\n\
             \x20           stats[\"mismatches\"] += 1\n            _report(_entry(\"{name} constructor\", list(args), snapshot, {{\"ok\": True}}, {{\"error\": error_text(e)}}))\n\n\
             \x20   def _call(self, method, args, kwargs):\n        if self._legacy is None:\n            return getattr(self._native, method)(*args, **kwargs)\n\
             \x20       if self._native is None:\n            return getattr(self._legacy, method)(*args, **kwargs)\n\
             \x20       snapshot = _snapshot(kwargs)\n        try:\n            expected = getattr(self._legacy, method)(*args, **kwargs)\n\
             \x20       except (KeyboardInterrupt, SystemExit):\n            raise\n        except BaseException as e:  # noqa: BLE001\n\
             \x20           _check(f\"{name}.{{method}}\", list(args), snapshot, None, lambda: getattr(self._native, method)(*args, **kwargs), e)\n            raise\n\
             \x20       _check(f\"{name}.{{method}}\", list(args), snapshot, expected, lambda: getattr(self._native, method)(*args, **kwargs))\n        return expected\n{methods}",
            name = c.name,
            m = module_of(&c.file)
        ));
    }
    for j in &manifest.js_only {
        code.push_str(&format!(
            "\n\n# Stays in Python ({}).\n{name} = _legacy[{m}].{name}\n",
            j.reason,
            name = j.name,
            m = module_of(&j.file)
        ));
    }
    std::fs::write(&path, with_kill_switch(&code, &manifest.crate_name))
        .with_context(|| format!("writing {}", path.display()))?;
    Ok(ShadowOutcome {
        path,
        exports: manifest
            .exports
            .iter()
            .map(|f| f.name.clone())
            .chain(manifest.classes.iter().map(|c| format!("class {}", c.name)))
            .collect(),
    })
}

/// Builds `BIG`, `enc`, `enc_str`, `standard_value` from `harness_py::DRIVER_PY` so shadow
/// comparisons stay in sync with the Python driver, paired with the shadow-only helpers below.
fn py_helpers() -> String {
    let driver = crate::harness_py::DRIVER_PY;
    let start = driver
        .find("BIG = ")
        .expect("harness_py::DRIVER_PY must define BIG");
    let end = driver[start..]
        .find("\ndef dec(")
        .expect("harness_py::DRIVER_PY must define dec after standard_value");
    let driver_enc = &driver[start..start + end];
    format!("\n{driver_enc}{PY_HELPERS}")
}

/// `canon`, `error_text`, and `load` helpers for the Python shadow module; `BIG`, `enc`,
/// `enc_str`, and `standard_value` are sliced directly from `harness_py::DRIVER_PY`.
const PY_HELPERS: &str = r#"


def canon(v, sort):
    return json.dumps(v, sort_keys=sort, ensure_ascii=False)


def error_text(e):
    return f"{type(e).__name__}: {e}"


def load(path):
    path = os.path.abspath(path)
    directory, filename = os.path.split(path)
    parts = [os.path.splitext(filename)[0]]
    while os.path.exists(os.path.join(directory, "__init__.py")):
        directory, package = os.path.split(directory)
        parts.insert(0, package)
    if parts[-1] == "__init__":
        parts.pop()
    if directory not in sys.path:
        sys.path.insert(0, directory)
    return importlib.import_module(".".join(parts))
"#;

/// C: a shadow translation unit, and the `-D` flags that rename the originals beside it.
fn shadow_c(crate_dir: &Path, manifest: &Manifest, out: Option<&Path>) -> Result<ShadowOutcome> {
    let stem = manifest
        .crate_name
        .trim_end_matches("-rs")
        .replace('-', "_");
    let path = match out {
        Some(p) => p.to_path_buf(),
        None => crate_dir.join("shadow").join(format!("{stem}_shadow.c")),
    };
    if path.exists() {
        bail!("{} exists; remove it first or pass --out", path.display());
    }
    let dir = path.parent().context("output path has no folder")?;
    std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    std::fs::write(&path, crate::codegen_c::shadow_c(manifest))
        .with_context(|| format!("writing {}", path.display()))?;
    let flags = dir.join("flags.txt");
    std::fs::write(&flags, crate::codegen_c::shadow_flags(manifest))
        .with_context(|| format!("writing {}", flags.display()))?;
    Ok(ShadowOutcome {
        path,
        exports: manifest.exports.iter().map(|f| f.name.clone()).collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::{py_helpers, relative};
    use std::path::Path;

    #[test]
    fn builds_relative_specifiers() {
        assert_eq!(
            relative(Path::new("/r/rust/x/shadow"), Path::new("/r/src/a.ts")),
            "../../../src/a.ts"
        );
        assert_eq!(
            relative(Path::new("/r/rust/x"), Path::new("/r/rust/x/index.cjs")),
            "./index.cjs"
        );
    }

    fn bridged(name: &str, file: &str, source: &str) -> (std::path::PathBuf, std::path::PathBuf) {
        let root = std::env::temp_dir().join(format!(
            "rust-anything-shadow-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join(file), source).unwrap();
        let crate_dir = root.join("rust/orig-rs");
        crate::bridge::bridge(&crate::bridge::Options {
            root: &root,
            unit: file,
            kind: None,
            out: Some(crate_dir.clone()),
            name: Some("orig-rs".into()),
            force: false,
            keep: Vec::new(),
            lang: None,
            batch: Vec::new(),
            as_json: Vec::new(),
            allocator: Default::default(),
        })
        .unwrap();
        (root, crate_dir)
    }

    #[test]
    fn the_php_refusal_names_what_stays_in_php() {
        // Issue #1198: requiring the wrapper in place of the original drops what stayed there.
        let source = "<?php\nfunction slugify(string $s): string { return strtolower($s); }\n\
                      function total(int ...$xs): int { return array_sum($xs); }\n";
        let (root, crate_dir) = bridged("php-kept", "text.php", source);
        let refused = super::shadow(&crate_dir, None).unwrap_err().to_string();
        assert!(refused.contains("no shadow module for PHP"), "{refused}");
        assert!(
            refused.contains(
                "in place of the original files; `total` stays in PHP: move it out of `text.php` \
                 into a file you keep first"
            ),
            "{refused}"
        );
        let _ = std::fs::remove_dir_all(root);

        let source = "<?php\nfunction slugify(string $s): string { return strtolower($s); }\n";
        let (root, crate_dir) = bridged("php-none-kept", "text.php", source);
        let refused = super::shadow(&crate_dir, None).unwrap_err().to_string();
        assert!(
            refused.ends_with("in place of the original files"),
            "{refused}"
        );
        let _ = std::fs::remove_dir_all(root);
    }

    fn python() -> Option<&'static str> {
        ["python3", "python"].into_iter().find(|p| {
            std::process::Command::new(p)
                .arg("--version")
                .output()
                .is_ok_and(|o| o.status.success())
        })
    }

    fn python_shadow(name: &str, source: &str, stand_in: &str, script: &str) -> serde_json::Value {
        let python = python().expect("python3");
        let (root, crate_dir) = bridged(name, "orig.py", source);
        let package = crate_dir.join("python/orig_rs");
        std::fs::create_dir_all(&package).unwrap();
        std::fs::write(package.join("__init__.py"), stand_in).unwrap();
        let shadow = super::shadow(&crate_dir, None).unwrap();
        let out = std::process::Command::new(python)
            .args(["-c", script])
            .arg(shadow.path.parent().unwrap())
            .env("PYTHONDONTWRITEBYTECODE", "1")
            .env_remove("RUST_ANYTHING_MODE")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let _ = std::fs::remove_dir_all(root);
        let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        serde_json::from_str(stdout.lines().last().unwrap_or_default()).unwrap()
    }

    #[test]
    fn python_shadow_calls_on_two_threads_leave_stdout_to_the_app() {
        if python().is_none() {
            return;
        }
        let source = "import threading\n\ngates = {}\n\n\ndef shout(x):\n    print(\"orig:\", x)\n    \
                      gate = gates.get(x)\n    if gate:\n        gate[0].set()\n        gate[1].wait()\n    return x\n";
        let stand_in = "import sys\n\n\ndef shout(x):\n    sys.stdout.write(\"orig: %s\\n\" % x)\n    return x\n";
        let script = "import io, json, sys, threading\n\
                      sys.path.insert(0, sys.argv[1])\n\
                      real = io.StringIO()\n\
                      sys.stdout = real\n\
                      import orig_shadow as s\n\
                      import orig\n\
                      gates = {x: (threading.Event(), threading.Event()) for x in (1, 2)}\n\
                      orig.gates.update(gates)\n\
                      a = threading.Thread(target=s.shout, args=(1,))\n\
                      a.start()\n\
                      gates[1][0].wait()\n\
                      b = threading.Thread(target=s.shout, args=(2,))\n\
                      b.start()\n\
                      gates[2][0].wait()\n\
                      print(\"app\")\n\
                      gates[1][1].set()\n\
                      a.join()\n\
                      gates[2][1].set()\n\
                      b.join()\n\
                      restored = sys.stdout is real\n\
                      print(\"after\")\n\
                      sys.stdout = sys.__stdout__\n\
                      print(json.dumps({\"restored\": restored, \"text\": real.getvalue(), \"stats\": s.stats}))\n";
        let out = python_shadow("threads", source, stand_in, script);
        assert_eq!(out["restored"], true, "{out}");
        assert_eq!(out["text"], "orig: 1\norig: 2\napp\nafter\n", "{out}");
        assert_eq!(
            out["stats"],
            serde_json::json!({ "calls": 2, "mismatches": 0 })
        );
    }

    #[test]
    fn python_shadow_returns_a_result_too_deep_to_compare() {
        if python().is_none() {
            return;
        }
        let source = "def nest(n):\n    v = []\n    for _ in range(n):\n        v = [v]\n    return v\n\n\n\
                      def nest_loud(n):\n    print(\"nest\")\n    return nest(n)\n";
        let stand_in = "import sys\n\n\ndef nest(n):\n    return []\n\n\n\
                        def nest_loud(n):\n    sys.stdout.write(\"nest\\n\")\n    return []\n";
        let script = "import json, sys\n\
                      sys.path.insert(0, sys.argv[1])\n\
                      import orig_shadow as s\n\
                      seen = []\n\
                      s.on_mismatch(seen.append)\n\
                      out = []\n\
                      for f in (s.nest, s.nest_loud):\n\
                      \x20   try:\n\
                      \x20       v = f(5000)\n\
                      \x20       out.append(type(v).__name__)\n\
                      \x20   except BaseException as e:\n\
                      \x20       out.append(type(e).__name__)\n\
                      print(json.dumps({\"out\": out, \"stats\": s.stats, \"seen\": len(seen)}))\n";
        let out = python_shadow("deep", source, stand_in, script);
        assert_eq!(out["out"], serde_json::json!(["list", "list"]), "{out}");
        assert_eq!(
            out["stats"],
            serde_json::json!({ "calls": 2, "mismatches": 2 })
        );
        assert_eq!(out["seen"], 2, "{out}");
    }

    #[test]
    fn typescript_shadow_returns_a_result_too_deep_to_compare() {
        if !std::process::Command::new("node")
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success())
        {
            return;
        }
        let source = "export function nest(n: number): unknown[] {\n  let v: unknown[] = []\n  \
                      for (let i = 0; i < n; i++) v = [v]\n  return v\n}\n\n\
                      export async function nestLater(n: number): Promise<unknown[]> {\n  return nest(n)\n}\n\n\
                      export function nestTwin(n: number): unknown {\n  return nest(n)\n}\n";
        let (root, crate_dir) = bridged("deep-ts", "deep.ts", source);
        std::fs::write(
            crate_dir.join("index.cjs"),
            "exports.nest = () => []\nexports.nestLater = async () => []\n\
             exports.nestTwin = () => ({ $unencodable: 'Array' })\n",
        )
        .unwrap();
        let shadow = super::shadow(&crate_dir, None).unwrap();
        let out = std::process::Command::new("node")
            .args(["--no-warnings", "--input-type=module", "-e"])
            .arg(
                "import { pathToFileURL } from 'node:url'\n\
                 const s = await import(pathToFileURL(process.argv[1]).href)\n\
                 s.onMismatch(() => {})\n\
                 const out = []\n\
                 for (const f of [s.nest, s.nestLater, s.nestTwin]) {\n\
                 \x20 try { out.push(Array.isArray(await f(200000))) } catch (e) { out.push(e.constructor.name) }\n\
                 }\n\
                 await new Promise(r => setTimeout(r, 0))\n\
                 console.log(JSON.stringify({ out, stats: s.shadowStats }))",
            )
            .arg(&shadow.path)
            .current_dir(&root)
            .env_remove("RUST_ANYTHING_MODE")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let out: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(out["out"], serde_json::json!([true, true, true]), "{out}");
        assert_eq!(
            out["stats"],
            serde_json::json!({ "calls": 3, "mismatches": 3 }),
            "a port answering what an unencodable result is named as is no match"
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn typescript_shadow_reexports_constants_and_default() {
        if !std::process::Command::new("node")
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success())
        {
            return;
        }
        let source = "export const SEP = '-'\n\
                      export function trim(s: string): string { return s.trim() }\n\
                      export default function slug(s: string): string { return trim(s).toLowerCase().replace(/ +/g, SEP) }\n";
        let (root, crate_dir) = bridged("slug-ts", "slug.ts", source);
        let shadow = super::shadow(&crate_dir, None).unwrap();
        let out = std::process::Command::new("node")
            .args(["--no-warnings", "--input-type=module", "-e"])
            .arg(
                "import { pathToFileURL } from 'node:url'\n\
                 const mod = await import(pathToFileURL(process.argv[1]).href)\n\
                 console.log(mod.default(' Hello World '), mod.SEP)",
            )
            .arg(&shadow.path)
            .current_dir(&root)
            .env("RUST_ANYTHING_MODE", "old")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "hello-world -");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn typescript_shadow_loads_with_exports_named_like_its_helpers() {
        if !std::process::Command::new("node")
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success())
        {
            return;
        }
        let source = "export function enc(s: string): string { return s.split('').reverse().join('') }\n\
                      export function same(a: string, b: string): boolean { return a.toLowerCase() === b.toLowerCase() }\n\
                      export function check(s: string): boolean { return s.length > 0 }\n\
                      export function raShadow(s: string): string { return s.toUpperCase() }\n";
        let (root, crate_dir) = bridged("codec-ts", "codec.ts", source);
        let shadow = super::shadow(&crate_dir, None).unwrap();
        let out = std::process::Command::new("node")
            .args(["--no-warnings", "--input-type=module", "-e"])
            .arg(
                "import { pathToFileURL } from 'node:url'\n\
                 const mod = await import(pathToFileURL(process.argv[1]).href)\n\
                 console.log(mod.enc('abc'), mod.same('A', 'a'), mod.check('x'), mod.raShadow('ok'))",
            )
            .arg(&shadow.path)
            .current_dir(&root)
            .env("RUST_ANYTHING_MODE", "old")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&out.stdout).trim(),
            "cba true true OK"
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn typescript_shadow_of_a_folder_with_two_default_exports_still_loads() {
        if !std::process::Command::new("node")
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success())
        {
            return;
        }
        let root = std::env::temp_dir().join(format!(
            "rust-anything-shadow-two-defaults-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("lib")).unwrap();
        std::fs::write(
            root.join("lib/a.ts"),
            "export function plus1(n: number): number { return n + 1 }\n\
             export default function a(n: number): number { return plus1(n) * 2 }\n",
        )
        .unwrap();
        std::fs::write(
            root.join("lib/b.ts"),
            "export function minus1(n: number): number { return n - 1 }\n\
             export default function b(n: number): number { return minus1(n) * 3 }\n",
        )
        .unwrap();
        let crate_dir = root.join("rust/lib-rs");
        crate::bridge::bridge(&crate::bridge::Options {
            root: &root,
            unit: "lib",
            kind: None,
            out: Some(crate_dir.clone()),
            name: Some("lib-rs".into()),
            force: false,
            keep: Vec::new(),
            lang: None,
            batch: Vec::new(),
            as_json: Vec::new(),
            allocator: Default::default(),
        })
        .unwrap();
        let shadow = super::shadow(&crate_dir, None).unwrap();
        let text = std::fs::read_to_string(&shadow.path).unwrap();
        assert!(!text.contains("export { default }"), "{text}");
        let out = std::process::Command::new("node")
            .args(["--no-warnings", "--input-type=module", "-e"])
            .arg(
                "import { pathToFileURL } from 'node:url'\n\
                 const mod = await import(pathToFileURL(process.argv[1]).href)\n\
                 console.log(mod.plus1(1), mod.minus1(1))",
            )
            .arg(&shadow.path)
            .current_dir(&root)
            .env("RUST_ANYTHING_MODE", "old")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "2 0");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn python_shadow_helpers_come_from_driver_py() {
        let helpers = py_helpers();
        assert!(helpers.contains("BIG = 2 ** 53"));
        assert!(helpers.contains("def enc("));
        assert!(helpers.contains("def enc_str("));
        assert!(helpers.contains("def standard_value("));
        assert!(helpers.contains("def canon("));
        assert!(!helpers.contains("def dec("));
    }

    #[test]
    fn an_out_under_a_file_names_the_file() {
        // Issue #1749: the folder could not be created, and the error named nothing.
        let source = "def shout(s: str) -> str:\n    return s.upper() + \"!\"\n";
        let (root, crate_dir) = bridged("out-under-file", "shout.py", source);
        let notes = root.join("notes.txt");
        std::fs::write(&notes, "").unwrap();
        let out = notes.join("shout_shadow.py");
        let refused = format!("{:#}", super::shadow(&crate_dir, Some(&out)).unwrap_err());
        assert!(
            refused.starts_with(&format!("creating {}: ", notes.display())),
            "{refused}"
        );
        let _ = std::fs::remove_dir_all(root);
    }
}
