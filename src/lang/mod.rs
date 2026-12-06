//! Source languages. TypeScript/JavaScript lives in `crate::ts`; the others are plugins that
//! produce the same workspace, facts and exports, with types mapped into the TS-like type
//! dialect the planner, generators and port stubs use (`string`, `number`, `int`, `T[]`, ...).

use std::path::Path;

use serde::{Deserialize, Serialize};

pub mod c;
pub mod csharp;
pub mod effects;
pub mod go;
pub mod java;
pub mod kotlin;
pub mod php;
pub mod powershell;
pub mod python;
pub mod ruby;
pub mod swift;
pub mod syntax;

/// Why an export of an overloaded name stays in the original: the bindings name each export by
/// its name alone, so one name cannot carry several signatures.
pub const OVERLOADED: &str = "overloaded: one name, several signatures";

/// `text` without a leading byte-order mark. Windows editors save manifests with one and
/// `npm` accepts it, but `serde_json` does not, so a manifest read for its JSON goes through here.
pub fn without_bom(text: &str) -> &str {
    text.strip_prefix('\u{feff}').unwrap_or(text)
}

/// Why an export that takes or returns an object of a class stays in the original.
pub fn uses_class(class: &str) -> String {
    format!("uses the class `{class}`")
}

/// Whether `reason` is [`uses_class`]: the export hands over an object, and state the original
/// owns with it.
pub fn is_uses_class(reason: &str) -> bool {
    reason.starts_with("uses the class `")
}

/// Why an export that reads state the running app owns stays in the original, `what` naming that
/// state: a singleton's accessor, a static field.
pub fn reads_app_state(what: &str) -> String {
    format!("reads app state ({what})")
}

/// Whether `reason` says the export depends on state the original owns: an object of a class,
/// app state, the clock or the default locale.
pub fn holds_state(reason: &str) -> bool {
    is_uses_class(reason)
        || [
            "reads app state (",
            "reads the clock (",
            "reads the default locale (",
        ]
        .iter()
        .any(|p| reason.starts_with(p))
}

/// Whether `reason` keeps an export for something it reads that a caller could pass in instead
/// (the environment, the clock or randomness, state outside its arguments), not for its shape.
pub fn reads_outside_input(reason: &str) -> bool {
    holds_state(reason)
        || [
            "reads ",
            "takes nothing and reads ",
            "uses state outside its arguments (",
        ]
        .iter()
        .any(|p| reason.starts_with(p))
}

/// Whether `call`, as a plugin names it in `ExportedFn::calls`, reaches a singleton through a
/// static accessor: `LocaleManager.instance`, `AppService.getInstance`, a bare `getInstance`.
pub fn is_singleton_call(call: &str) -> bool {
    let (owner, name) = call.rsplit_once('.').unwrap_or(("", call));
    let accessor = matches!(name, "instance" | "getInstance");
    let class = owner
        .rsplit('.')
        .next()
        .and_then(|o| o.chars().next())
        .is_some_and(char::is_uppercase);
    accessor && (class || (owner.is_empty() && name == "getInstance"))
}

fn ends_with_call(call: &str, name: &str) -> bool {
    call == name
        || call
            .strip_suffix(name)
            .is_some_and(|prefix| prefix.ends_with('.'))
}

/// Why a Java or Kotlin export that reads the clock stays in the original.
pub fn reads_clock(calls: &[String]) -> Option<String> {
    const CLOCK: [&str; 15] = [
        "System.currentTimeMillis",
        "System.nanoTime",
        "Instant.now",
        "LocalDate.now",
        "LocalTime.now",
        "LocalDateTime.now",
        "ZonedDateTime.now",
        "OffsetDateTime.now",
        "OffsetTime.now",
        "Year.now",
        "YearMonth.now",
        "MonthDay.now",
        "Clock.systemUTC",
        "Clock.systemDefaultZone",
        "Clock.system",
    ];
    calls
        .iter()
        .find(|call| CLOCK.iter().any(|name| ends_with_call(call, name)))
        .map(|call| format!("reads the clock (`{call}`)"))
}

/// The JVM calls that read the machine's default locale, time zone or charset.
const DEFAULT_LOCALE: [&str; 4] = [
    "Locale.getDefault",
    "TimeZone.getDefault",
    "ZoneId.systemDefault",
    "Charset.defaultCharset",
];

/// Why a Java or Kotlin export that reads the machine's default locale, time zone or charset
/// stays in the original: case folding, number formatting and the first day of the week follow
/// the machine the port runs on, not the one the original ran on. `calls` are named as in
/// `ExportedFn::calls`, so `java.util.Locale.getDefault` matches too.
pub fn reads_default_locale(calls: &[String]) -> Option<String> {
    calls
        .iter()
        .find(|call| DEFAULT_LOCALE.iter().any(|name| ends_with_call(call, name)))
        .map(|call| format!("reads the default locale (`{call}`)"))
}

/// Why a function that calls a singleton's static accessor stays in the original.
pub fn reads_singleton(calls: &[String]) -> Option<String> {
    calls
        .iter()
        .find(|call| is_singleton_call(call))
        .map(|call| reads_app_state(&format!("`{call}`")))
}

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize, clap::ValueEnum,
)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    Ts,
    Python,
    C,
    Go,
    Ruby,
    Java,
    Kotlin,
    Php,
    Csharp,
    Powershell,
    Swift,
}

impl Lang {
    pub fn name(self) -> &'static str {
        match self {
            Self::Ts => "TypeScript/JavaScript",
            Self::Python => "Python",
            Self::C => "C",
            Self::Go => "Go",
            Self::Ruby => "Ruby",
            Self::Java => "Java",
            Self::Kotlin => "Kotlin",
            Self::Php => "PHP",
            Self::Csharp => "C#",
            Self::Powershell => "PowerShell",
            Self::Swift => "Swift",
        }
    }

    /// Where third-party dependencies come from in this language: used when a dependency
    /// is not in the crate table, so a Python stdlib omission is not reported as `npm`.
    pub fn registry(self) -> &'static str {
        match self {
            Self::Ts => "npm",
            Self::Python => "PyPI",
            Self::C => "system libraries",
            Self::Go => "Go modules",
            Self::Ruby => "gems",
            Self::Java => "Maven",
            Self::Kotlin => "Maven",
            Self::Php => "Composer",
            Self::Csharp => "NuGet",
            Self::Powershell => "the PowerShell Gallery",
            Self::Swift => "Swift packages",
        }
    }

    /// The language of a repository: from its manifest files, else its most common source files.
    pub fn detect(root: &Path) -> Self {
        Self::detect_optional(root).unwrap_or(Self::Ts)
    }

    /// Like `detect`, but returns `None` when there are no manifest files and no source files
    /// of any supported language.
    pub fn detect_optional(root: &Path) -> Option<Self> {
        let has = |name: &str| root.join(name).exists();
        if has("go.mod") {
            return Some(Self::Go);
        }
        if has("pom.xml") || has("build.gradle") || has("build.gradle.kts") {
            // A Gradle Kotlin DSL module can hold Kotlin, Java or both. Kotlin owns only a
            // module with Kotlin sources and no Java sources; mixed modules stay Java in
            // phase 1. `pom.xml` modules are Java unless `--lang kotlin` overrides.
            if !has("pom.xml") && (has("build.gradle.kts") || has("build.gradle")) {
                let mut kt = 0usize;
                let mut java = 0usize;
                let module = root.to_path_buf();
                for entry in crate::walk::filtered(root, move |e| {
                    if !e.file_type().is_some_and(|kind| kind.is_dir()) {
                        return true;
                    }
                    let name = e.file_name().to_string_lossy();
                    if ![
                        "build",
                        ".gradle",
                        ".kotlin",
                        "out",
                        "node_modules",
                        "target",
                    ]
                    .contains(&name.as_ref())
                    {
                        return true;
                    }
                    // `src/main/java/com/acme/build/` is a package, not build output.
                    e.path()
                        .strip_prefix(&module)
                        .unwrap_or(e.path())
                        .components()
                        .any(|c| c.as_os_str() == std::ffi::OsStr::new("src"))
                })
                .hidden(true)
                .require_git(false)
                .build()
                .flatten()
                {
                    if !entry.file_type().is_some_and(|kind| kind.is_file()) {
                        continue;
                    }
                    match entry.path().extension().and_then(|e| e.to_str()) {
                        // `kts` is the Gradle Kotlin DSL build script, not Kotlin source.
                        Some("kt") => kt += 1,
                        Some("java") => java += 1,
                        _ => {}
                    }
                }
                if kt > 0 && java == 0 {
                    return Some(Self::Kotlin);
                }
            }
            return Some(Self::Java);
        }
        let dotnet = std::fs::read_dir(root).is_ok_and(|entries| {
            entries.flatten().any(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                name.ends_with(".csproj") || name.ends_with(".sln") || name.ends_with(".slnx")
            })
        });
        if dotnet || has("Directory.Build.props") {
            return Some(Self::Csharp);
        }
        if has("pyproject.toml") || has("setup.py") || has("setup.cfg") {
            return Some(Self::Python);
        }
        if has("Gemfile") {
            return Some(Self::Ruby);
        }
        if has("composer.json") {
            return Some(Self::Php);
        }
        if has("package.json") {
            return Some(Self::Ts);
        }
        if has("Package.swift") {
            return Some(Self::Swift);
        }
        let mut counts = [0usize; Self::ALL.len()];
        for entry in crate::walk::builder(root)
            .hidden(true)
            .require_git(false)
            .build()
            .flatten()
        {
            let ext = entry
                .path()
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("");
            if !entry.file_type().is_some_and(|kind| kind.is_file()) {
                continue;
            }
            if let Some(i) = Self::ALL.iter().position(|l| l.extensions().contains(&ext)) {
                counts[i] += 1;
            }
        }
        if counts.iter().all(|&c| c == 0) {
            return None;
        }
        let best = (0..Self::ALL.len())
            .max_by_key(|&i| (counts[i], std::cmp::Reverse(i)))
            .unwrap_or(0);
        Some(Self::ALL[best])
    }

    pub const ALL: [Self; 11] = [
        Self::Ts,
        Self::Python,
        Self::C,
        Self::Go,
        Self::Ruby,
        Self::Java,
        Self::Kotlin,
        Self::Php,
        Self::Csharp,
        Self::Powershell,
        Self::Swift,
    ];

    /// Starts of a line that is a comment, not code, for counting lines of code. `* ` and `*/`
    /// rather than `*`, so a C or Go line that starts with a dereference stays code.
    pub fn comment_prefixes(self) -> &'static [&'static str] {
        match self {
            Lang::Python => &["#"],
            Lang::Ruby => &["#", "=begin"],
            Lang::Php => &["//", "#", "/*", "* ", "*/"],
            Lang::Powershell => &["#", "<#"],
            _ => &["//", "/*", "* ", "*/"],
        }
    }

    /// File extensions of the language's source files.
    pub fn extensions(self) -> &'static [&'static str] {
        match self {
            Self::Ts => &[
                "ts", "mts", "cts", "js", "mjs", "cjs", "tsx", "jsx", "vue", "svelte", "astro",
            ],
            Self::Python => &["py"],
            Self::C => &["c", "h"],
            Self::Go => &["go"],
            Self::Ruby => &["rb"],
            Self::Java => &["java"],
            Self::Kotlin => &["kt"],
            Self::Php => &["php"],
            Self::Csharp => &["cs"],
            Self::Powershell => &["ps1", "psm1"],
            Self::Swift => &["swift"],
        }
    }
}

/// Where an import points, for languages other than TS.
pub enum Resolution {
    File(usize),
    External(String),
    Stdlib,
    Unresolved,
}

pub fn discover(lang: Lang, root: &Path) -> anyhow::Result<crate::ts::discover::Workspace> {
    match lang {
        Lang::Python => python::discover(root),
        Lang::C => c::discover(root),
        Lang::Go => go::discover(root),
        Lang::Ruby => ruby::discover(root),
        Lang::Java => java::discover(root),
        Lang::Kotlin => kotlin::discover(root),
        Lang::Php => php::discover(root),
        Lang::Csharp => csharp::discover(root),
        Lang::Powershell => powershell::discover(root),
        Lang::Swift => swift::discover(root),
        _ => anyhow::bail!("{} is not supported yet", lang.name()),
    }
}

/// Whether `lang`'s discovery skips the folder `dir` of the repository `root` (a path relative to
/// the root, with `/`) because of its name. TypeScript's answer is discovery's own
/// (`ts::discover::skips`), which also looks at where the folder sits: a build-output name is
/// skipped only at the root or beside a `package.json`.
pub fn skips_dir(lang: Lang, root: &Path, dir: &str) -> bool {
    let (parent, name) = dir.rsplit_once('/').unwrap_or(("", dir));
    let named: &[&str] = match lang {
        Lang::Ts => {
            let parent = if parent.is_empty() {
                root.to_path_buf()
            } else {
                root.join(parent)
            };
            return crate::ts::discover::skips(root, Some(&parent), name);
        }
        Lang::Python => python::SKIP_DIRS,
        Lang::C => c::SKIP_DIRS,
        Lang::Go => go::SKIP_DIRS,
        Lang::Ruby => ruby::SKIP_DIRS,
        Lang::Java => java::SKIP_DIRS,
        Lang::Kotlin => kotlin::SKIP_DIRS,
        Lang::Php => php::SKIP_DIRS,
        Lang::Csharp => csharp::SKIP_DIRS,
        Lang::Powershell => powershell::SKIP_DIRS,
        Lang::Swift => swift::SKIP_DIRS,
    };
    named.contains(&name)
}

pub fn scan(lang: Lang, _path: &str, text: &str) -> crate::ts::scan::FileFacts {
    let mut facts = scan_syntax(lang, text);
    effects::scan_risks(lang, text, &mut facts);
    facts
}

pub(crate) fn scan_syntax(lang: Lang, text: &str) -> crate::ts::scan::FileFacts {
    match lang {
        Lang::Python => python::scan(text),
        Lang::C => c::scan(text),
        Lang::Go => go::scan(text),
        Lang::Ruby => ruby::scan(text),
        Lang::Java => java::scan(text),
        Lang::Kotlin => kotlin::scan(text),
        Lang::Php => php::scan(text),
        Lang::Csharp => csharp::scan(text),
        Lang::Powershell => powershell::scan(text),
        Lang::Swift => swift::scan(text),
        _ => crate::ts::scan::FileFacts::default(),
    }
}

pub fn resolve(
    lang: Lang,
    from: &str,
    spec: &str,
    index: &std::collections::HashMap<&str, usize>,
    ws: &crate::ts::discover::Workspace,
) -> Resolution {
    resolve_cached(lang, from, spec, index, ws, &ResolveCache::default())
}

/// Lookup tables for [`resolve_cached`] that a run builds once, on first use by the language
/// that needs them, instead of once per import.
#[derive(Default)]
pub struct ResolveCache<'a> {
    python: std::cell::OnceCell<python::PathIndex<'a>>,
}

/// [`resolve`] sharing the tables of `cache` with every other call that uses it. Keep one cache
/// per run over one `index` and `ws`: it does not notice either changing.
pub fn resolve_cached<'a>(
    lang: Lang,
    from: &str,
    spec: &str,
    index: &std::collections::HashMap<&'a str, usize>,
    ws: &'a crate::ts::discover::Workspace,
    cache: &ResolveCache<'a>,
) -> Resolution {
    match lang {
        Lang::Python => match python::resolve_with(
            from,
            spec,
            index,
            cache
                .python
                .get_or_init(|| python::PathIndex::new(index, ws)),
        ) {
            python::Resolution::File(i) => Resolution::File(i),
            python::Resolution::External(n) => Resolution::External(n),
            python::Resolution::Stdlib => Resolution::Stdlib,
            python::Resolution::Unresolved => Resolution::Unresolved,
        },
        Lang::C => c::resolve(from, spec, index),
        Lang::Go => go::resolve(spec, index, ws),
        Lang::Ruby => ruby::resolve(from, spec, index, ws),
        Lang::Java => java::resolve(spec, index, ws),
        Lang::Kotlin => kotlin::resolve(spec, index, ws),
        Lang::Php => php::resolve(from, spec, index, ws),
        Lang::Csharp => csharp::resolve(spec, index, ws),
        Lang::Powershell => powershell::resolve(from, spec, index, ws),
        Lang::Swift => swift::resolve(spec, index, ws),
        _ => Resolution::Unresolved,
    }
}

pub fn exports(
    lang: Lang,
    path: &str,
    text: &str,
) -> (
    Vec<crate::ts::exports::ExportedFn>,
    Vec<crate::ts::exports::ExportedClass>,
) {
    match lang {
        Lang::Python => python::exports(path, text),
        Lang::C => (c::exports(path, text), Vec::new()),
        Lang::Go => (go::exports(path, text), Vec::new()),
        Lang::Ruby => (ruby::exports(path, text), Vec::new()),
        Lang::Java => (java::exports(path, text), Vec::new()),
        Lang::Kotlin => (kotlin::exports(path, text), Vec::new()),
        Lang::Php => (php::exports(path, text), Vec::new()),
        Lang::Csharp => (csharp::exports(path, text), Vec::new()),
        Lang::Powershell => (powershell::exports(path, text), Vec::new()),
        Lang::Swift => (swift::exports(path, text), Vec::new()),
        _ => (Vec::new(), Vec::new()),
    }
}

/// Dependency tables of the languages without their own module entry yet.
pub fn lookup(lang: Lang, name: &str) -> Option<crate::ts::deps::CrateMatch> {
    match lang {
        Lang::C => c::lookup(name),
        Lang::Go => go::lookup(name),
        Lang::Ruby => ruby::lookup(name),
        Lang::Java => java::lookup(name),
        Lang::Kotlin => kotlin::lookup(name),
        Lang::Php => php::lookup(name),
        Lang::Csharp => csharp::lookup(name),
        Lang::Powershell => powershell::lookup(name),
        Lang::Swift => swift::lookup(name),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::Lang;
    use std::path::PathBuf;

    fn project(name: &str, files: &[(&str, &str)]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "rust-anything-detect-{}-{name}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        for (path, text) in files {
            let full = dir.join(path);
            std::fs::create_dir_all(full.parent().unwrap()).unwrap();
            std::fs::write(full, text).unwrap();
        }
        dir
    }

    #[test]
    fn kotlin_dsl_with_only_kotlin_sources_is_kotlin() {
        let dir = project(
            "kotlin-only",
            &[
                ("build.gradle.kts", "plugins { kotlin(\"jvm\") }\n"),
                ("src/main/kotlin/com/example/A.kt", "package com.example\n"),
            ],
        );
        assert_eq!(Lang::detect(&dir), Lang::Kotlin);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_mixed_module_stays_java() {
        let dir = project(
            "mixed",
            &[
                ("build.gradle.kts", "plugins { kotlin(\"jvm\") }\n"),
                ("src/main/kotlin/A.kt", "package a\n"),
                ("src/main/java/B.java", "package a;\n"),
            ],
        );
        assert_eq!(Lang::detect(&dir), Lang::Java);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_build_script_alone_does_not_make_a_kotlin_project() {
        let dir = project("script-only", &[("build.gradle.kts", "plugins { java }\n")]);
        assert_eq!(Lang::detect(&dir), Lang::Java);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn maven_with_kotlin_sources_stays_java_until_overridden() {
        let dir = project(
            "maven-kotlin",
            &[
                ("pom.xml", "<project/>\n"),
                ("src/main/kotlin/A.kt", "package a\n"),
            ],
        );
        assert_eq!(Lang::detect(&dir), Lang::Java);
        let _ = std::fs::remove_dir_all(dir);
    }
}
