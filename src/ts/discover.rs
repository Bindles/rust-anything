//! Finds the packages and source files of a JS/TS repository.

use crate::walk::Canonical;
use std::path::Path;

use anyhow::{Context, Result};

/// A folder with a `package.json`.
#[derive(Clone, Debug)]
pub struct Package {
    pub name: String,
    /// Path relative to the root, `/`-separated; empty for the root.
    pub dir: String,
    /// `dir/src` when it exists, else `dir`.
    pub src_root: String,
    /// Runtime dependencies (`dependencies`, `peerDependencies`, `optionalDependencies`).
    pub deps: Vec<String>,
    pub dev_deps: Vec<String>,
    /// Namespaces the package's own code declares (PHP's PSR-4 `autoload` and `autoload-dev`
    /// prefixes); empty for the other languages.
    pub namespaces: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    Source,
    Test,
    /// Components and single-file components: flagged, not ported.
    Ui,
}

#[derive(Clone, Debug)]
pub struct SourceFile {
    /// Path relative to the root, `/`-separated.
    pub path: String,
    pub package: usize,
    pub kind: FileKind,
}

#[derive(Debug)]
pub struct Workspace {
    pub packages: Vec<Package>,
    pub files: Vec<SourceFile>,
}

/// Folders that never hold product code.
const SKIP_DIRS: &[&str] = &[
    "node_modules",
    "fixtures",
    "__fixtures__",
    "__snapshots__",
    "playground",
    "examples",
];
/// Build output, skipped beside a `package.json` (or at the root): `src/commands/build` is code.
const OUTPUT_DIRS: &[&str] = &["dist", "build", "out", "target", "coverage"];
pub(crate) const SOURCE_EXTS: &[&str] = &["ts", "mts", "cts", "js", "mjs", "cjs"];
pub(crate) const UI_EXTS: &[&str] = &["tsx", "jsx", "vue", "svelte", "astro"];
const TEST_DIRS: &[&str] = &["test", "tests", "__tests__", "e2e"];

/// Whether discovery skips the folder named `name` under `parent`, in the repository `top`,
/// because of that name. The obligation registry asks here too, so the folders it calls skipped
/// are the ones the walk below leaves out.
pub(crate) fn skips(top: &Path, parent: Option<&Path>, name: &str) -> bool {
    SKIP_DIRS.contains(&name)
        || (OUTPUT_DIRS.contains(&name)
            && parent.is_some_and(|parent| parent == top || parent.join("package.json").is_file()))
}

pub fn discover(root: &Path) -> Result<Workspace> {
    let mut manifests = Vec::new();
    let mut candidates = Vec::new();
    let top = root.to_path_buf();
    let walker = crate::walk::filtered(root, move |entry| {
        let name = entry.file_name().to_string_lossy();
        !(entry.file_type().is_some_and(|t| t.is_dir())
            && skips(&top, entry.path().parent(), &name))
    })
    .hidden(true)
    .require_git(false)
    .build();
    for entry in walker {
        let entry = match entry {
            Ok(entry) => entry,
            Err(e) if e.depth().is_some_and(|d| d > 0) => continue,
            Err(e) => return Err(e.into()),
        };
        if !entry.file_type().is_some_and(|t| t.is_file()) {
            continue;
        }
        let Ok(rel) = entry.path().strip_prefix(root) else {
            continue;
        };
        let rel = rel.to_string_lossy().replace('\\', "/");
        if rel == "package.json" || rel.ends_with("/package.json") {
            manifests.push(rel);
        } else if let Some(kind) = classify(&rel) {
            candidates.push((rel, kind));
        }
    }

    let mut packages: Vec<Package> = manifests
        .iter()
        .filter_map(|rel| read_package(root, rel).ok())
        .collect();
    if !packages.iter().any(|p| p.dir.is_empty()) {
        let name = root
            .canonical()
            .ok()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
            .unwrap_or_else(|| "root".into());
        packages.push(Package {
            src_root: if root.join("src").is_dir() {
                "src".into()
            } else {
                String::new()
            },
            name,
            dir: String::new(),
            deps: Vec::new(),
            dev_deps: Vec::new(),
            namespaces: Vec::new(),
        });
    }
    packages.sort_by(|a, b| a.dir.cmp(&b.dir));

    candidates.sort_by(|a, b| a.0.cmp(&b.0));
    let files = candidates
        .into_iter()
        .map(|(path, kind)| SourceFile {
            package: owning_package(&packages, &path),
            path,
            kind,
        })
        .collect();
    Ok(Workspace { packages, files })
}

/// What a file is, or `None` when it is not code we analyze.
fn classify(rel: &str) -> Option<FileKind> {
    let name = rel.rsplit('/').next().unwrap_or(rel);
    let ext = name.rsplit_once('.').map(|(_, e)| e)?;
    if name.ends_with(".d.ts") || name.ends_with(".d.mts") || name.ends_with(".d.cts") {
        return None;
    }
    // Tool configs (`vite.config.ts`, `eslint.config.js`) are not product code.
    if name.contains(".config.") || name.starts_with('.') {
        return None;
    }
    let is_test = name.contains(".test.")
        || name.contains(".spec.")
        || rel.split('/').any(|part| TEST_DIRS.contains(&part));
    if SOURCE_EXTS.contains(&ext) {
        Some(if is_test {
            FileKind::Test
        } else {
            FileKind::Source
        })
    } else if UI_EXTS.contains(&ext) {
        Some(if is_test {
            FileKind::Test
        } else {
            FileKind::Ui
        })
    } else {
        None
    }
}

fn read_package(root: &Path, rel: &str) -> Result<Package> {
    let text = std::fs::read_to_string(root.join(rel)).with_context(|| format!("reading {rel}"))?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    let json: serde_json::Value =
        serde_json::from_str(text).with_context(|| format!("parsing {rel}"))?;
    let dir = rel
        .strip_suffix("package.json")
        .unwrap_or("")
        .trim_end_matches('/')
        .to_string();
    let keys = |field: &str| -> Vec<String> {
        json.get(field)
            .and_then(|v| v.as_object())
            .map(|o| o.keys().cloned().collect())
            .unwrap_or_default()
    };
    let mut deps = keys("dependencies");
    deps.extend(keys("peerDependencies"));
    deps.extend(keys("optionalDependencies"));
    let src = join(&dir, "src");
    Ok(Package {
        name: json.get("name").and_then(|v| v.as_str()).map_or_else(
            || {
                if dir.is_empty() {
                    "root".into()
                } else {
                    dir.clone()
                }
            },
            str::to_owned,
        ),
        src_root: if root.join(&src).is_dir() {
            src
        } else {
            dir.clone()
        },
        dir,
        deps,
        dev_deps: keys("devDependencies"),
        namespaces: Vec::new(),
    })
}

/// The package whose folder is the longest prefix of `path`.
fn owning_package(packages: &[Package], path: &str) -> usize {
    packages
        .iter()
        .enumerate()
        .filter(|(_, p)| p.dir.is_empty() || path.starts_with(&format!("{}/", p.dir)))
        .max_by_key(|(_, p)| p.dir.len())
        .map_or(0, |(i, _)| i)
}

pub fn join(dir: &str, rest: &str) -> String {
    if dir.is_empty() {
        rest.to_string()
    } else {
        format!("{dir}/{rest}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_files() {
        assert_eq!(classify("src/a.ts"), Some(FileKind::Source));
        assert_eq!(classify("src/a.test.ts"), Some(FileKind::Test));
        assert_eq!(classify("test/_utils.ts"), Some(FileKind::Test));
        assert_eq!(classify("src/App.vue"), Some(FileKind::Ui));
        assert_eq!(classify("src/types.d.ts"), None);
        assert_eq!(classify("vite.config.ts"), None);
        assert_eq!(classify("README.md"), None);
    }

    #[test]
    fn reads_package_json_with_utf8_bom() {
        let root = std::env::temp_dir().join(format!("ra-ts-bom-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(
            root.join("package.json"),
            "\u{feff}{\"name\":\"demo\",\"version\":\"1.0.0\"}\n",
        )
        .unwrap();
        std::fs::write(
            root.join("src/index.ts"),
            "export const f = (a: number) => a + 1;\n",
        )
        .unwrap();

        let pkg = read_package(&root, "package.json").unwrap();
        assert_eq!(pkg.name, "demo");
        let ws = discover(&root).unwrap();
        assert_eq!(ws.packages.len(), 1);
        assert_eq!(ws.packages[0].name, "demo");

        let _ = std::fs::remove_dir_all(&root);
    }

    fn tree(tag: &str, files: &[(&str, &str)]) -> std::path::PathBuf {
        let root =
            std::env::temp_dir().join(format!("ra-ts-discover-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for (path, text) in files {
            let path = root.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        root
    }

    fn paths(ws: &Workspace) -> Vec<&str> {
        ws.files.iter().map(|f| f.path.as_str()).collect()
    }

    #[test]
    fn a_template_package_json_does_not_stop_the_walk() {
        let root = tree(
            "template",
            &[
                ("package.json", r#"{"name":"a"}"#),
                ("src/index.ts", "export const f = (a: number) => a + 1\n"),
                (
                    "templates/app/package.json",
                    "{\n  \"name\": \"<%= name %>\",\n  \"private\": <%= isPrivate %>\n}\n",
                ),
            ],
        );
        let ws = discover(&root).unwrap();
        assert_eq!(paths(&ws), ["src/index.ts"]);
        assert_eq!(ws.packages.len(), 1);
        assert_eq!(ws.packages[0].name, "a");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn an_unreadable_folder_does_not_stop_the_walk() {
        use std::os::unix::fs::PermissionsExt;
        let root = tree(
            "unreadable",
            &[
                ("package.json", r#"{"name":"b"}"#),
                ("src/index.ts", "export const f = (a: number) => a + 1\n"),
                ("secret/x.ts", "export const g = 1\n"),
            ],
        );
        let secret = root.join("secret");
        std::fs::set_permissions(&secret, std::fs::Permissions::from_mode(0o000)).unwrap();
        let readable = std::fs::read_dir(&secret).is_ok();
        let ws = discover(&root);
        std::fs::set_permissions(&secret, std::fs::Permissions::from_mode(0o755)).unwrap();
        let _ = std::fs::remove_dir_all(&root);
        if readable {
            return;
        }
        assert_eq!(paths(&ws.unwrap()), ["src/index.ts"]);
    }

    #[test]
    fn build_output_names_are_skipped_only_beside_a_package_json() {
        let root = tree(
            "nested-build",
            &[
                ("package.json", r#"{"name":"cli"}"#),
                ("src/commands/build/index.ts", "export const b = 1\n"),
                ("src/commands/serve/index.ts", "export const s = 1\n"),
                ("src/out/index.ts", "export const o = 1\n"),
                ("build/index.js", "exports.b = 1\n"),
                ("dist/index.js", "exports.d = 1\n"),
                ("packages/x/package.json", r#"{"name":"x"}"#),
                ("packages/x/dist/index.js", "exports.d = 1\n"),
                ("packages/x/lib/index.ts", "export const x = 1\n"),
                ("src/node_modules/y/index.js", "exports.y = 1\n"),
            ],
        );
        let ws = discover(&root).unwrap();
        assert_eq!(
            paths(&ws),
            [
                "packages/x/lib/index.ts",
                "src/commands/build/index.ts",
                "src/commands/serve/index.ts",
                "src/out/index.ts",
            ]
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
