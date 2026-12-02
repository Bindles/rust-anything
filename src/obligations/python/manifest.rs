//! The entry points that Python manifests declare: `scripts=` and `entry_points=` of `setup.py`,
//! `[options] scripts` and `[options.entry_points]` of `setup.cfg`,
//! `[tool.setuptools] script-files`, `[project.entry-points.console_scripts]` and
//! `[project.gui-scripts]` of `pyproject.toml`, and extensionless scripts whose first line runs
//! Python.
//!
//! `[project.scripts]` (and `[tool.poetry.scripts]`) of the root `pyproject.toml` are not read
//! again here: `whole_app` already reads them, and the registry receives its entry points.
//!
//! A Python script, or the module of a command, that exists in the repository is returned to be
//! read for its surface; what cannot be read (a shell script, a missing module, a computed value)
//! becomes a site on the commands, the flags and the environment.

use std::collections::BTreeSet;
use std::io::Read as _;
use std::path::{Component, Path};

use tree_sitter::Node;

use super::ast::{Args, literal_string, literal_strings};
use crate::lang::syntax::{self, line, named_children, text};
use crate::obligations::Family;
use crate::obligations::gaps::Gap;
use crate::ts::discover::{Package, Workspace};
use crate::whole_app::EntryPoint;

/// What an installed executable can read and its declaration does not say.
const COMMAND: [Family; 3] = [Family::Command, Family::Flag, Family::Env];

/// The entry point groups that install a command.
const SCRIPT_GROUPS: [&str; 2] = ["console_scripts", "gui_scripts"];

/// The folders that discovery treats as tests: a script that lives there is not the application.
const TEST_DIRS: [&str; 3] = ["tests", "test", "testing"];

/// What the manifests declare.
#[derive(Default)]
pub(in crate::obligations) struct Entries {
    /// The Python files to read for their surface, sorted: scripts, command modules, files with a
    /// Python shebang.
    pub files: Vec<String>,
    /// What cannot be read.
    pub gaps: Vec<Gap>,
    /// A manifest or a shebang declares at least one command.
    pub cli: bool,
}

/// A command declared by `name = module:attribute`.
struct Spec {
    /// The manifest field, for the message (`entry_points` `console_scripts`).
    field: String,
    /// The manifest and the line of the declaration.
    site: String,
    text: String,
}

/// A script declared by its path, relative to the manifest.
struct Script {
    field: String,
    site: String,
    path: String,
}

/// The reading of the manifests of one package.
struct Collect<'a> {
    root: &'a Path,
    package: &'a Package,
    scripts: Vec<Script>,
    specs: Vec<Spec>,
    gaps: Vec<Gap>,
}

/// The entry points declared by the manifests of `workspace`. `files` are all the files of the
/// repository (`gaps::repo_files`), `declared` those that `whole_app` read.
pub(in crate::obligations) fn entries(
    root: &Path,
    workspace: &Workspace,
    files: &[String],
    declared: &[EntryPoint],
) -> Entries {
    let mut out = Entries::default();
    let mut read = BTreeSet::new();
    for package in &workspace.packages {
        let mut collect = Collect {
            root,
            package,
            scripts: Vec::new(),
            specs: Vec::new(),
            gaps: Vec::new(),
        };
        collect.setup_py();
        collect.setup_cfg();
        collect.pyproject();
        if package.dir.is_empty() && crate::obligations::stays_inside(root, "pyproject.toml") {
            // `[project.scripts]` of the root `pyproject.toml`, as `whole_app` read it. One that
            // a link takes out of the repository is already a site (`pyproject`).
            for entry in declared
                .iter()
                .filter(|e| e.evidence == "pyproject.toml scripts")
            {
                let name = entry.name.as_deref().unwrap_or("");
                let site = format!("pyproject.toml:{}", line_with(root, "pyproject.toml", name));
                if entry.path.is_empty() {
                    collect.gaps.push(Gap {
                        families: COMMAND.to_vec(),
                        site,
                        reason: format!(
                            "`[project.scripts]` entry `{name}` is not a string: its target is not known"
                        ),
                    });
                    continue;
                }
                collect.specs.push(Spec {
                    field: String::from("`[project.scripts]`"),
                    site,
                    text: format!("{name} = {}", entry.path),
                });
            }
        }
        out.cli |= !(collect.scripts.is_empty() && collect.specs.is_empty());
        out.cli |= !collect.gaps.is_empty();
        collect.resolve(&mut read);
        out.gaps.extend(collect.gaps);
    }
    for file in shebang_scripts(root, files) {
        out.cli = true;
        read.insert(file);
    }
    out.files = read.into_iter().collect();
    out
}

impl Collect<'_> {
    fn path(&self, name: &str) -> String {
        if self.package.dir.is_empty() {
            name.to_string()
        } else {
            format!("{}/{name}", self.package.dir)
        }
    }

    fn gap(&mut self, site: String, reason: String) {
        self.gaps.push(Gap {
            families: COMMAND.to_vec(),
            site,
            reason,
        });
    }

    /// The text of the manifest `manifest`, if it exists. A manifest that a link takes out of the
    /// repository is not opened: what it declares stays a site.
    fn source(&mut self, manifest: &str) -> Option<String> {
        if !crate::obligations::stays_inside(self.root, manifest) {
            self.gap(
                format!("{manifest}:1"),
                format!(
                    "`{manifest}` is a link that leaves the repository: the commands it declares are not read"
                ),
            );
            return None;
        }
        std::fs::read_to_string(self.root.join(manifest)).ok()
    }

    /// `setup(scripts=[...], entry_points={...})`.
    fn setup_py(&mut self) {
        let manifest = self.path("setup.py");
        let Some(source) = self.source(&manifest) else {
            return;
        };
        let language = tree_sitter_python::LANGUAGE.into();
        let Some(tree) = syntax::parse(&language, &source) else {
            return;
        };
        let mut calls = Vec::new();
        syntax::walk(tree.root_node(), |node| {
            if node.kind() == "call"
                && node.child_by_field_name("function").is_some_and(|f| {
                    let callee = text(f, &source);
                    callee == "setup" || callee.ends_with(".setup")
                })
            {
                calls.push(node);
            }
        });
        for call in calls {
            self.setup_call(&manifest, call, &source);
        }
    }

    fn setup_call(&mut self, manifest: &str, call: Node, source: &str) {
        let args = Args::read(call, source);
        let at = |node: Node| format!("{manifest}:{}", line(node));
        if args.splat
            && (args.keyword("scripts").is_none() || args.keyword("entry_points").is_none())
        {
            self.gap(
                at(call),
                String::from(
                    "setup() takes *args or **kwargs: the scripts and entry points it declares are not known",
                ),
            );
        }
        if let Some(value) = args.keyword("scripts") {
            match literal_strings(value, source) {
                Some(paths) => {
                    for path in paths {
                        self.scripts.push(Script {
                            field: String::from("setup() `scripts`"),
                            site: at(value),
                            path,
                        });
                    }
                }
                None => self.gap(
                    at(value),
                    String::from(
                        "setup() `scripts` is not a list of string literals: the scripts it installs are not known",
                    ),
                ),
            }
        }
        if let Some(value) = args.keyword("entry_points") {
            self.entry_points(manifest, value, source);
        }
    }

    /// `entry_points={"console_scripts": ["x = pkg.cli:main"]}`, or the same text in INI format.
    fn entry_points(&mut self, manifest: &str, value: Node, source: &str) {
        let at = |node: Node| format!("{manifest}:{}", line(node));
        const NOT_LITERAL: &str =
            "setup() `entry_points` is not a literal: the commands it declares are not known";
        if let Some(ini) = literal_string(value, source) {
            let base = line(value);
            for entry in ini_entries(&ini) {
                if entry.section == "console_scripts" || entry.section == "gui_scripts" {
                    for (spec, offset) in entry.values {
                        self.specs.push(Spec {
                            field: format!("setup() `entry_points` `{}`", entry.section),
                            // The line of the value in the string, counted from the literal's.
                            site: format!(
                                "{manifest}:{}",
                                (base + entry.line + offset).saturating_sub(2)
                            ),
                            text: format!("{} = {spec}", entry.key),
                        });
                    }
                }
            }
            return;
        }
        if value.kind() != "dictionary" {
            self.gap(at(value), String::from(NOT_LITERAL));
            return;
        }
        for pair in named_children(value) {
            match pair.kind() {
                "comment" => {}
                "pair" => {
                    let (Some(k), Some(v)) = (
                        pair.child_by_field_name("key"),
                        pair.child_by_field_name("value"),
                    ) else {
                        continue;
                    };
                    let Some(group) = literal_string(k, source) else {
                        self.gap(at(pair), String::from(NOT_LITERAL));
                        continue;
                    };
                    if !SCRIPT_GROUPS.contains(&group.as_str()) {
                        continue;
                    }
                    match literal_strings(v, source) {
                        Some(specs) => {
                            for spec in specs {
                                self.specs.push(Spec {
                                    field: format!("setup() `entry_points` `{group}`"),
                                    site: at(v),
                                    text: spec,
                                });
                            }
                        }
                        None => self.gap(
                            at(v),
                            format!(
                                "setup() `entry_points` `{group}` is not a list of string literals: the commands it declares are not known"
                            ),
                        ),
                    }
                }
                // `**others`, or a form that the reading does not know.
                _ => self.gap(at(pair), String::from(NOT_LITERAL)),
            }
        }
    }

    /// `[options] scripts =` and `[options.entry_points]` of `setup.cfg`.
    fn setup_cfg(&mut self) {
        let manifest = self.path("setup.cfg");
        let Some(source) = self.source(&manifest) else {
            return;
        };
        for entry in ini_entries(&source) {
            let site = format!("{manifest}:{}", entry.line);
            let script_list = entry.section == "options" && entry.key == "scripts";
            let entry_list = entry.section == "options.entry_points"
                && SCRIPT_GROUPS.contains(&entry.key.as_str());
            if !(script_list || entry_list) {
                continue;
            }
            let field = if script_list {
                String::from("setup.cfg `[options] scripts`")
            } else {
                format!("setup.cfg `[options.entry_points] {}`", entry.key)
            };
            let joined: Vec<&str> = entry.values.iter().map(|(v, _)| v.as_str()).collect();
            let first = joined.first().copied().unwrap_or("");
            if first.starts_with("file:") || first.starts_with("attr:") {
                self.gap(
                    site,
                    format!("{field} is read from `{first}`: what it declares is not known"),
                );
                continue;
            }
            for (value, offset) in &entry.values {
                let at = format!("{manifest}:{}", entry.line + offset - 1);
                if script_list {
                    for path in value.split(',').map(str::trim).filter(|p| !p.is_empty()) {
                        self.scripts.push(Script {
                            field: field.clone(),
                            site: at.clone(),
                            path: path.to_string(),
                        });
                    }
                } else {
                    self.specs.push(Spec {
                        field: field.clone(),
                        site: at,
                        text: value.clone(),
                    });
                }
            }
        }
    }

    /// `[tool.setuptools] script-files`, `[project.entry-points.console_scripts]` and
    /// `[project.gui-scripts]`.
    fn pyproject(&mut self) {
        let manifest = self.path("pyproject.toml");
        let Some(source) = self.source(&manifest) else {
            return;
        };
        let Ok(doc) = source.parse::<toml_edit::DocumentMut>() else {
            return;
        };
        let at = |key: &str| format!("{manifest}:{}", key_line(&source, key));
        if let Some(files) = doc
            .get("tool")
            .and_then(|t| t.get("setuptools"))
            .and_then(|s| s.get("script-files"))
        {
            let field = String::from("`[tool.setuptools] script-files`");
            match files.as_array() {
                Some(list) => {
                    for item in list.iter() {
                        match item.as_str() {
                            Some(path) => self.scripts.push(Script {
                                field: field.clone(),
                                site: at("script-files"),
                                path: path.to_string(),
                            }),
                            None => self.gap(
                                at("script-files"),
                                format!("{field} holds a value that is not a string: the scripts it installs are not known"),
                            ),
                        }
                    }
                }
                None => self.gap(
                    at("script-files"),
                    format!(
                        "{field} is not a list of strings: the scripts it installs are not known"
                    ),
                ),
            }
        }
        let project = doc.get("project");
        let groups = [
            (
                "`[project.entry-points.console_scripts]`",
                project
                    .and_then(|p| p.get("entry-points"))
                    .and_then(|e| e.get("console_scripts")),
            ),
            (
                "`[project.entry-points.gui_scripts]`",
                project
                    .and_then(|p| p.get("entry-points"))
                    .and_then(|e| e.get("gui_scripts")),
            ),
            (
                "`[project.gui-scripts]`",
                project.and_then(|p| p.get("gui-scripts")),
            ),
        ];
        for (field, table) in groups {
            let Some(table) = table else {
                continue;
            };
            let Some(table) = table.as_table_like() else {
                self.gap(
                    at(field.trim_matches(['`', '[', ']'])),
                    format!("{field} is not a table: the commands it declares are not known"),
                );
                continue;
            };
            for (name, target) in table.iter() {
                match target.as_str() {
                    Some(target) => self.specs.push(Spec {
                        field: field.to_string(),
                        site: at(name),
                        text: format!("{name} = {target}"),
                    }),
                    None => self.gap(
                        at(name),
                        format!("{field} entry `{name}` is not a string: its target is not known"),
                    ),
                }
            }
        }
    }

    /// Returns the files to read, and a site for what cannot be read.
    fn resolve(&mut self, read: &mut BTreeSet<String>) {
        for script in std::mem::take(&mut self.scripts) {
            let Script {
                field,
                site,
                path: written,
            } = script;
            // Judged as written, before it is brought back to the root: behind the package
            // folder, `/usr/bin/x` would look like a file of the repository. A manifest has no
            // business making us read a file of the machine.
            let inside = repo_path(&self.package.dir, &written)
                .filter(|path| crate::obligations::stays_inside(self.root, path));
            let Some(path) = inside else {
                self.gap(
                    site,
                    format!(
                        "{field} lists `{written}`, which is outside the repository: it is not read"
                    ),
                );
                continue;
            };
            if !self.root.join(&path).is_file() {
                self.gap(
                    site,
                    format!("{field} lists `{path}`, which is not in the repository: the command it installs is not read"),
                );
            } else if path.ends_with(".py") || python_shebang(self.root, &path) {
                read.insert(path);
            } else {
                self.gap(
                    site,
                    format!("{field} lists `{path}`, which is not Python: the commands, flags and environment variables it reads are not read"),
                );
            }
        }
        for spec in std::mem::take(&mut self.specs) {
            let Spec { field, site, text } = spec;
            let Some((name, target)) = text.split_once('=') else {
                self.gap(
                    site,
                    format!("{field} entry `{text}` is not `name = module:attribute`: its target is not known"),
                );
                continue;
            };
            let (name, target) = (name.trim(), target.trim());
            let module = target
                .split(['[', ' ', '\t'])
                .next()
                .unwrap_or("")
                .split(':')
                .next()
                .unwrap_or("");
            let valid = !module.is_empty()
                && module.split('.').all(|part| {
                    part.chars()
                        .next()
                        .is_some_and(|c| c.is_alphabetic() || c == '_')
                        && part.chars().all(|c| c.is_alphanumeric() || c == '_')
                });
            if !valid {
                self.gap(
                    site,
                    format!("{field} entry `{name}` points at `{target}`, which is not a module path: its target is not known"),
                );
                continue;
            }
            match self.module_file(module) {
                Some(file) => {
                    read.insert(file);
                }
                None => self.gap(
                    site,
                    format!("{field} entry `{name}` points at `{target}`, whose module `{module}` is not in the repository"),
                ),
            }
        }
    }

    /// The file of the module `module`, under the package's source root or its folder.
    fn module_file(&self, module: &str) -> Option<String> {
        let relative = module.replace('.', "/");
        let bases: BTreeSet<&str> = [self.package.src_root.as_str(), self.package.dir.as_str()]
            .into_iter()
            .collect();
        bases.into_iter().find_map(|base| {
            let base = if base.is_empty() {
                relative.clone()
            } else {
                format!("{base}/{relative}")
            };
            [format!("{base}.py"), format!("{base}/__init__.py")]
                .into_iter()
                // A module that a link takes out of the repository is not a module of the
                // repository.
                .find(|candidate| {
                    self.root.join(candidate).is_file()
                        && crate::obligations::stays_inside(self.root, candidate)
                })
        })
    }
}

/// A key of an INI file, with its value lines (text, rank counted from 1 at the key).
struct IniEntry {
    section: String,
    key: String,
    line: u32,
    values: Vec<(String, u32)>,
}

/// The keys of an INI text as `configparser` reads them: `key = value` or `key: value`, an
/// indented line continues the value, `#` and `;` at the start of a line comment. Key names are
/// lowercased, as `configparser` does.
fn ini_entries(source: &str) -> Vec<IniEntry> {
    let mut out: Vec<IniEntry> = Vec::new();
    let mut section = String::new();
    // The open key can receive continuation lines.
    let mut open = false;
    for (i, raw) in source.lines().enumerate() {
        let number = u32::try_from(i + 1).unwrap_or(u32::MAX);
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with(['#', ';']) {
            continue;
        }
        let indented = raw.starts_with([' ', '\t']);
        if indented && open {
            if let Some(entry) = out.last_mut() {
                let offset = number.saturating_sub(entry.line) + 1;
                entry.values.push((trimmed.to_string(), offset));
            }
            continue;
        }
        if let Some(name) = trimmed.strip_prefix('[').and_then(|t| t.strip_suffix(']')) {
            section = name.trim().to_string();
            open = false;
            continue;
        }
        let Some(split) = trimmed.find(['=', ':']) else {
            open = false;
            continue;
        };
        let key = trimmed[..split].trim().to_lowercase();
        let value = trimmed[split + 1..].trim();
        let mut values = Vec::new();
        if !value.is_empty() {
            values.push((value.to_string(), 1));
        }
        out.push(IniEntry {
            section: section.clone(),
            key,
            line: number,
            values,
        });
        open = true;
    }
    out
}

/// The line of `source` that assigns the key `key` (`key =`, `"key" =`), else the first that
/// contains it, 1 by default.
fn key_line(source: &str, key: &str) -> usize {
    let assigns = |l: &str| {
        let l = l.trim_start().trim_start_matches(['"', '\'']);
        l.strip_prefix(key).is_some_and(|rest| {
            rest.trim_start_matches(['"', '\''])
                .trim_start()
                .starts_with('=')
        })
    };
    source
        .lines()
        .position(assigns)
        .or_else(|| source.lines().position(|l| l.contains(key)))
        .map_or(1, |i| i + 1)
}

/// `key_line` in the file `file` of the repository.
fn line_with(root: &Path, file: &str, key: &str) -> usize {
    crate::obligations::read_inside(root, file).map_or(1, |t| key_line(&t, key))
}

/// The path `written` of a manifest in the folder `dir`, brought back to the repository root
/// (`/` separators, no `.` or `..`). `None` if it is absolute, has a drive prefix or climbs above
/// the root.
fn repo_path(dir: &str, written: &str) -> Option<String> {
    let mut parts: Vec<&str> = dir.split('/').filter(|part| !part.is_empty()).collect();
    for component in Path::new(written).components() {
        match component {
            Component::Normal(name) => parts.push(name.to_str()?),
            Component::CurDir => {}
            Component::ParentDir => {
                parts.pop()?;
            }
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    Some(parts.join("/"))
}

/// The first line of the file runs Python (`#!/usr/bin/env python3`, `#!/usr/bin/python`).
fn python_shebang(root: &Path, path: &str) -> bool {
    let Ok(file) = std::fs::File::open(root.join(path)) else {
        return false;
    };
    let mut head = Vec::new();
    if file.take(256).read_to_end(&mut head).is_err() {
        return false;
    }
    let first = head.split(|b| *b == b'\n').next().unwrap_or_default();
    let first = String::from_utf8_lossy(first);
    first.starts_with("#!")
        && first
            .split(['/', ' ', '\t'])
            .any(|word| word.trim().starts_with("python"))
}

/// The extensionless files, outside skipped folders and test folders, whose first line runs
/// Python: an executable script that discovery, which takes only `.py` files, leaves out.
fn shebang_scripts(root: &Path, files: &[String]) -> Vec<String> {
    let skip = crate::lang::python::SKIP_DIRS;
    files
        .iter()
        .filter(|path| {
            let mut parts: Vec<&str> = path.split('/').collect();
            let name = parts.pop().unwrap_or("");
            !name.contains('.')
                && !parts
                    .iter()
                    .any(|dir| skip.contains(dir) || TEST_DIRS.contains(dir))
        })
        .filter(|path| python_shebang(root, path))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ini_values_continue_on_indented_lines_and_keys_are_lowercased() {
        let entries = ini_entries(
            "[options]\nScripts = bin/a, bin/b\n\n[options.entry_points]\n# command\nconsole_scripts =\n    x = pkg.cli:main\n\ty = pkg.other:run\nother: z\n",
        );
        // Section, key, line and values with their offset.
        type Shown<'a> = (&'a str, &'a str, u32, Vec<(&'a str, u32)>);
        let shown: Vec<Shown> = entries
            .iter()
            .map(|e| {
                (
                    e.section.as_str(),
                    e.key.as_str(),
                    e.line,
                    e.values.iter().map(|(v, o)| (v.as_str(), *o)).collect(),
                )
            })
            .collect();
        assert_eq!(
            shown,
            [
                ("options", "scripts", 2, vec![("bin/a, bin/b", 1)]),
                (
                    "options.entry_points",
                    "console_scripts",
                    6,
                    vec![("x = pkg.cli:main", 2), ("y = pkg.other:run", 3)]
                ),
                ("options.entry_points", "other", 9, vec![("z", 1)]),
            ]
        );
    }

    #[test]
    fn a_script_path_is_brought_back_to_the_root_or_refused() {
        assert_eq!(repo_path("", "bin/tool").as_deref(), Some("bin/tool"));
        assert_eq!(repo_path("", "./bin//tool").as_deref(), Some("bin/tool"));
        assert_eq!(
            repo_path("sub", "bin/tool").as_deref(),
            Some("sub/bin/tool")
        );
        assert_eq!(
            repo_path("a/b", "../bin/tool").as_deref(),
            Some("a/bin/tool")
        );
        assert_eq!(
            repo_path("sub", "../sibling/t.py").as_deref(),
            Some("sibling/t.py")
        );
        // Absolute: never behind the package folder.
        assert_eq!(repo_path("sub", "/usr/bin/env"), None);
        assert_eq!(repo_path("", "/usr/bin/env"), None);
        // Above the root.
        assert_eq!(repo_path("", "../x"), None);
        assert_eq!(repo_path("sub", "../../x"), None);
        assert_eq!(repo_path("sub", "bin/../../../x"), None);
    }
}
