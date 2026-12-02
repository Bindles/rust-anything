//! The closure of imports: the files that discovery skips (`database.config.ts`, a `testing`
//! subpackage) but that an inventoried file imports by a literal specifier. The registry reads
//! them like the others; a file that nothing imports stays outside the registry.
//!
//! An import that cannot be followed and could still name code of the repository (an alias that
//! does not resolve, a package that nobody declares) becomes a site: the registry does not
//! conclude that there is nothing behind it.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;

use super::facts::normalize;
use super::python_modules;
use super::ts_file;
use crate::lang::Lang;
use crate::ts::tsconfig::PathAliases;

/// The folders that no read opens. A `target` is not among them: `lang::skips_dir` says where
/// discovery leaves one out (anywhere for Python; for TypeScript at the root or beside a
/// `package.json`, and `src/target` is code).
const NEVER: [&str; 2] = [".git", "node_modules"];

/// The code extensions that a TS closure reads (UI files and types alone are not among them).
const TS_SOURCES: [&str; 6] = ["ts", "mts", "cts", "js", "mjs", "cjs"];

/// The extensions of a file that Node loads as native code: no reader opens it.
const NATIVE: [&str; 2] = ["node", "wasm"];

/// What becomes of an import.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Followed {
    /// A file of the repository, to read.
    File(String),
    /// Nothing to read: a built-in module, a declared package, a data file (JSON, CSS...) or a
    /// types-only import.
    Ignored,
    /// Code of the repository may hide behind it; the reason for the site.
    Unfollowed(String),
}

/// What must be known about the repository to follow an import.
pub(super) struct Resolver<'a> {
    pub root: &'a Path,
    pub lang: Lang,
    /// The roots where an absolute Python import is looked up.
    pub bases: &'a [String],
    /// The package names that the repository's `package.json` files declare or are.
    pub declared: &'a HashSet<String>,
    /// The names of the repository's own packages (the workspace's `package.json` files).
    pub workspace: &'a HashSet<String>,
    /// At least one `package.json` of the repository declares a dependency.
    pub has_dependencies: bool,
    /// The aliases of the nearest `tsconfig.json`, by folder.
    pub aliases: RefCell<HashMap<String, PathAliases>>,
}

impl Resolver<'_> {
    /// Follows `spec`, imported from `from`. `type_only`: the import leaves no trace at run time;
    /// it is read if it resolves but is never a site.
    pub fn follow(&self, from: &str, spec: &str, type_only: bool) -> Followed {
        match self.lang {
            Lang::Ts => self.follow_ts(from, spec, type_only),
            Lang::Python => self.follow_python(from, spec, type_only),
            // The closure follows only TS and Python: the other languages have no import reader
            // (`Reader::imports` returns nothing for them).
            _ => Followed::Ignored,
        }
    }

    /// Whether the package `package`, imported from `from` by one of the specifiers `specs` (those
    /// of the file that name it; the bare name by default), is code of the repository: a workspace
    /// package, a `tsconfig` alias that leads to a file that is read, a Python module or package
    /// present under the search roots. The rules are those of `follow`: the repository is
    /// recognised the way the closure recognises it.
    pub fn owns(&self, from: &str, package: &str, specs: &[&str]) -> bool {
        let tried: Vec<&str> = if specs.is_empty() {
            vec![package]
        } else {
            specs.to_vec()
        };
        match self.lang {
            Lang::Ts => {
                self.workspace.contains(package)
                    || tried
                        .iter()
                        .any(|spec| matches!(self.follow(from, spec, false), Followed::File(_)))
            }
            Lang::Python => tried.iter().any(|spec| {
                matches!(self.follow(from, spec, false), Followed::File(_))
                    || self.namespace_package(from, spec)
            }),
            _ => false,
        }
    }

    /// Whether a folder of the repository without `__init__.py` holds the top-level module of
    /// `spec`: a namespace package (PEP 420).
    fn namespace_package(&self, from: &str, spec: &str) -> bool {
        let top = spec.split('.').next().unwrap_or(spec);
        if top.is_empty() {
            return false;
        }
        let beside = from.rsplit_once('/').map_or("", |(d, _)| d).to_string();
        self.bases
            .iter()
            .chain(std::iter::once(&beside))
            .map(|base| {
                if base.is_empty() {
                    top.to_string()
                } else {
                    format!("{base}/{top}")
                }
            })
            .any(|dir| {
                !skipped(self.root, self.lang, &format!("{dir}/x")) && self.root.join(dir).is_dir()
            })
    }

    fn follow_python(&self, from: &str, spec: &str, type_only: bool) -> Followed {
        let candidates = python_modules(from, spec, self.bases);
        if let Some(file) = self.first_readable(candidates.clone()) {
            return Followed::File(file);
        }
        if type_only {
            return Followed::Ignored;
        }
        if let Some(hidden) = self.unread_code(&candidates) {
            return not_read(spec, &hidden);
        }
        // An absolute import with no file under the search roots is an installed package; the
        // surface detector classifies it (`Surface::unknown_packages`).
        if !spec.starts_with('.') {
            return Followed::Ignored;
        }
        // A relative import names the repository. With no `.py` file, what is left is the folder
        // of a namespace package (its modules are in the inventory, or the folder is skipped), or
        // nothing readable: a compiled module (`.so`, `.pyd`), one generated at build time, or a
        // broken import. Nothing then proves that there is no surface behind it.
        let folder = candidates
            .iter()
            .filter_map(|c| c.strip_suffix("__init__.py"))
            .map(|d| d.trim_end_matches('/'))
            .find(|d| self.root.join(d).is_dir());
        match folder {
            Some(dir) if skipped(self.root, self.lang, &format!("{dir}/x")) => not_read(spec, dir),
            Some(_) => Followed::Ignored,
            None => Followed::Unfollowed(format!(
                "import \"{spec}\" is not followed: no file of the repository backs it \
                 (a compiled or generated module?)"
            )),
        }
    }

    fn follow_ts(&self, from: &str, spec: &str, type_only: bool) -> Followed {
        if spec.starts_with("./") || spec.starts_with("../") {
            let candidates = ts_file::candidates(from, spec);
            if let Some(file) = self.first_readable(candidates.clone()) {
                return Followed::File(file);
            }
            if type_only {
                return Followed::Ignored;
            }
            if let Some(hidden) = self.unread_code(&candidates) {
                return not_read(spec, &hidden);
            }
            // A file that is present and is not code (JSON, CSS, text) is data: the code that
            // reads it is read. A declarations file alone (`x.d.ts`) holds only types, which
            // compilation erases along with the import.
            let declarations = |c: &String| {
                c.strip_suffix(".ts")
                    .filter(|stem| !stem.ends_with(".d"))
                    .is_some_and(|stem| self.root.join(format!("{stem}.d.ts")).is_file())
            };
            if candidates
                .iter()
                .any(|c| self.root.join(c).is_file() || declarations(c))
            {
                return Followed::Ignored;
            }
            // No file: a module generated at build time, or a broken import. It cannot be proved
            // that there is nothing behind it.
            return Followed::Unfollowed(format!(
                "import \"{spec}\" is not followed: no file of the repository backs it \
                 (a generated file?)"
            ));
        }
        if crate::ts::scan::platform_of(spec).is_some() {
            return Followed::Ignored;
        }
        if let Some(found) = self.alias(from, spec) {
            return match found {
                Some(file) => Followed::File(file),
                None if type_only => Followed::Ignored,
                None => unfollowed(spec),
            };
        }
        if type_only || self.declared.contains(crate::ts::deps::package_name(spec)) {
            return Followed::Ignored;
        }
        // A bundler alias is written like a package; only those written in a way that no package
        // has (`#x`, `~/x`, `@/x`) are recognised without the manifest. A repository where no
        // manifest declares a dependency says nothing about packages: a bare name is ignored
        // there rather than making a site of every import (`commander`, `express`...). The
        // surface families lose nothing: a package that the detector does not know makes a site
        // there through `Surface::unknown_packages`. What stays unproved: a bundler alias to
        // code of the repository that is not in the inventory (a skipped folder), for exports
        // and error paths.
        let alias_shaped = spec.starts_with(['#', '~']) || spec.starts_with("@/");
        if alias_shaped || self.has_dependencies {
            return unfollowed(spec);
        }
        Followed::Ignored
    }

    /// `None`: `spec` is not an alias of the nearest `tsconfig.json`. `Some(file)`: an alias, and
    /// the readable file it names if there is one.
    fn alias(&self, from: &str, spec: &str) -> Option<Option<String>> {
        let dir = from.rsplit_once('/').map_or("", |(d, _)| d);
        let bases = self
            .aliases
            .borrow_mut()
            .entry(dir.to_string())
            .or_insert_with(|| PathAliases::nearest(self.root, dir))
            .candidates(spec);
        if bases.is_empty() {
            return None;
        }
        Some(
            bases
                .iter()
                .filter_map(|b| normalize(b))
                .find_map(|b| self.first_readable(ts_file::expand(&b))),
        )
    }

    fn first_readable(&self, candidates: Vec<String>) -> Option<String> {
        candidates
            .into_iter()
            .find(|c| readable(self.root, self.lang, c))
    }

    /// The first candidate that is present and is code but that the closure cannot read: kept in
    /// a folder that no read opens, or of a form it does not read (`.tsx`, `.jsx`, native module
    /// `.node`).
    fn unread_code(&self, candidates: &[String]) -> Option<String> {
        candidates
            .iter()
            .find(|c| {
                let name = c.rsplit('/').next().unwrap_or("");
                let ext = name.rsplit_once('.').map_or("", |(_, e)| e);
                let code = match self.lang {
                    Lang::Ts => {
                        (TS_SOURCES.contains(&ext)
                            || crate::ts::discover::UI_EXTS.contains(&ext)
                            || NATIVE.contains(&ext))
                            && !name.contains(".d.")
                    }
                    Lang::Python => ext == "py",
                    _ => false,
                };
                code && !readable(self.root, self.lang, c) && self.root.join(c.as_str()).is_file()
            })
            .cloned()
    }
}

fn not_read(spec: &str, file: &str) -> Followed {
    Followed::Unfollowed(format!(
        "import \"{spec}\" is not followed: it loads {file}, which the scan does not read"
    ))
}

fn unfollowed(spec: &str) -> Followed {
    Followed::Unfollowed(format!(
        "import \"{spec}\" is not followed: it is neither a relative path, a resolved alias nor \
         a declared package"
    ))
}

/// The folders in which an absolute Python import names a package of the repository: the parent
/// of each top-level package (a folder with `__init__.py` whose parent has none).
pub(super) fn package_roots(root: &Path, lang: Lang, files: &[String]) -> BTreeSet<String> {
    let with_init: HashSet<&str> = files
        .iter()
        .filter_map(|f| f.strip_suffix("/__init__.py"))
        .collect();
    with_init
        .iter()
        .filter(|dir| !skipped(root, lang, &format!("{dir}/__init__.py")))
        .filter_map(|dir| {
            let parent = dir.rsplit_once('/').map_or("", |(p, _)| p);
            (!with_init.contains(parent)).then(|| parent.to_string())
        })
        .collect()
}

/// Whether the path goes through a folder that reading does not open: one that nothing reads, or
/// one `lang`'s discovery skips (`lang::skips_dir`, discovery's own rule).
fn skipped(root: &Path, lang: Lang, path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    let dirs = parts.len().saturating_sub(1);
    (1..=dirs).any(|n| {
        NEVER.contains(&parts[n - 1]) || crate::lang::skips_dir(lang, root, &parts[..n].join("/"))
    })
}

/// A real file of the right language, outside the skipped folders.
fn readable(root: &Path, lang: Lang, path: &str) -> bool {
    if skipped(root, lang, path) {
        return false;
    }
    let name = path.rsplit('/').next().unwrap_or("");
    let ext = name.rsplit_once('.').map_or("", |(_, e)| e);
    let right_kind = match lang {
        Lang::Ts => TS_SOURCES.contains(&ext) && !name.contains(".d."),
        Lang::Python => ext == "py",
        _ => false,
    };
    right_kind && root.join(path).is_file()
}
