//! Directory walks that read `.gitignore` the way git does: from the repository root down to the
//! scanned folder and below it, never from folders above the repository (a `*` in a home-folder
//! `.gitignore` would otherwise hide every file).

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ignore::gitignore::Gitignore;
use ignore::{DirEntry, WalkBuilder};

/// `.gitignore` files in the folders between the repository root and the scanned folder.
struct Outer {
    root: PathBuf,
    base: PathBuf,
    matchers: Vec<Gitignore>,
}

impl Outer {
    fn new(root: &Path) -> Option<Self> {
        let base = root.canonical().ok()?;
        if base.join(".git").exists() {
            return None;
        }
        let repo = base.ancestors().skip(1).find(|d| d.join(".git").exists())?;
        let mut matchers: Vec<Gitignore> = base
            .ancestors()
            .skip(1)
            .take_while(|d| d.starts_with(repo))
            .filter_map(|d| {
                let file = d.join(".gitignore");
                file.is_file().then(|| Gitignore::new(file).0)
            })
            .collect();
        matchers.reverse();
        (!matchers.is_empty()).then(|| Self {
            root: root.to_path_buf(),
            base,
            matchers,
        })
    }

    fn ignores(&self, entry: &DirEntry) -> bool {
        if entry.depth() == 0 {
            return false;
        }
        let rel = entry
            .path()
            .strip_prefix(&self.root)
            .unwrap_or(entry.path());
        let path = self.base.join(rel);
        let is_dir = entry.file_type().is_some_and(|t| t.is_dir());
        for m in self.matchers.iter().rev() {
            let found = m.matched(&path, is_dir);
            if found.is_ignore() {
                return true;
            }
            if found.is_whitelist() {
                return false;
            }
        }
        false
    }
}

/// `path` without Windows' `\\?\` verbatim prefix, `None` when there is nothing to drop: a
/// `\\?\UNC\server\share` path is the verbatim form of `\\server\share`, and dropping the prefix
/// would name a folder called `UNC` instead.
pub(crate) fn without_verbatim(path: &str) -> Option<&str> {
    match path.strip_prefix(r"\\?\") {
        Some(rest) if !rest.starts_with(r"UNC\") => Some(rest),
        _ => None,
    }
}

/// `canonicalize` without Windows' `\\?\` verbatim prefix, which `java -cp`, `-D` library
/// paths and other tools reject. Elsewhere it is `canonicalize` itself.
pub trait Canonical {
    fn canonical(&self) -> std::io::Result<PathBuf>;
}

impl Canonical for Path {
    fn canonical(&self) -> std::io::Result<PathBuf> {
        let path = self.canonicalize()?;
        Ok(match path.to_str().and_then(without_verbatim) {
            Some(rest) => PathBuf::from(rest),
            None => path,
        })
    }
}

/// `root` as [`Canonical::canonical`] resolves it, or `no folder <root>` when it does not exist,
/// the words `analyze`, `log` and `rules` use, instead of the operating system's error.
pub fn resolve_root(root: &Path) -> anyhow::Result<PathBuf> {
    use anyhow::Context;
    require_existing_path(root, "")?;
    root.canonical()
        .with_context(|| format!("resolving {}", root.display()))
}

pub(crate) fn require_existing_path(path: &Path, hint: &str) -> anyhow::Result<()> {
    use anyhow::Context;
    if !path
        .try_exists()
        .with_context(|| format!("reading {}", path.display()))?
    {
        anyhow::bail!("no folder {}{hint}", path.display());
    }
    Ok(())
}

/// [`resolve_root`] for a command that runs a workload in the folder: a file as the root would
/// become the workload's working directory, and the spawn would fail with an error that reads as
/// if the interpreter were missing.
pub fn resolve_workload_root(root: &Path, command: &str) -> anyhow::Result<PathBuf> {
    let resolved = resolve_root(root)?;
    anyhow::ensure!(
        resolved.is_dir(),
        "{} is a file; `{command}` takes the folder of the repository",
        root.display()
    );
    Ok(resolved)
}

/// The path a `file://` URL names, percent-decoded. On Windows the URL is `file:///C:/...`; when
/// `root` is a drive path the slash before the drive letter is dropped so the path compares with
/// it. Under a Unix root `/C:/repo` the slash is part of the path and stays.
pub fn file_url_path(url: &str, root: &Path) -> Option<String> {
    let path =
        percent_encoding::percent_decode_str(url.strip_prefix("file://")?).decode_utf8_lossy();
    Some(match path.strip_prefix('/') {
        Some(rest) if has_drive(rest) && has_drive(&root.to_string_lossy()) => rest.to_string(),
        _ => path.into_owned(),
    })
}

/// Whether a path starts with a Windows drive: `C:/` or `C:\`.
pub fn has_drive(path: &str) -> bool {
    let b = path.as_bytes();
    b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && matches!(b[2], b'/' | b'\\')
}

/// A crate `bridge` generated inside the project: its wrappers reuse the original's names, so a
/// source walk that entered it would find every class or module twice.
fn bridge_crate(entry: &DirEntry) -> bool {
    entry.depth() > 0
        && entry.file_type().is_some_and(|t| t.is_dir())
        && entry.path().join(crate::bridge::MANIFEST).is_file()
}

/// The repository's `rust/` folder once rust-anything works in it (a recording in `app-cases/`
/// or a front door in `app/`): everything a port writes lives there, and none of it is the
/// original's source. A project's own `rust/` folder without that state is walked as usual.
fn port_folder(entry: &DirEntry) -> bool {
    entry.depth() == 1
        && entry.file_name() == "rust"
        && entry.file_type().is_some_and(|t| t.is_dir())
        && ["app-cases", "app"]
            .iter()
            .any(|d| entry.path().join(d).join(crate::app::CONFIG_FILE).is_file())
}

/// Folders that never hold source: dependencies, build output and version control. Language
/// discovery leaves most of them to ignore rules, so a walk without those rules skips them itself.
const NEVER: [&str; 6] = ["node_modules", "target", "vendor", ".git", "dist", "build"];

thread_local! {
    static RULES_OFF: Cell<bool> = const { Cell::new(false) };
}

/// Runs `f` with every walk `filtered` builds on this thread reading no ignore rules
/// (`.gitignore`, `.ignore`, git's excludes and an enclosing repository's), and skipping the
/// folders that never hold source instead. A language's own discovery run inside `f` finds what it
/// would find if those rules excluded nothing.
pub fn without_ignore_rules<T>(f: impl FnOnce() -> T) -> T {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            RULES_OFF.with(|off| off.set(self.0));
        }
    }
    let _restore = Restore(RULES_OFF.with(|off| off.replace(true)));
    f()
}

/// A walk of `root` that keeps an entry when `keep` says so and git would not ignore it.
pub fn filtered<F>(root: &Path, keep: F) -> WalkBuilder
where
    F: Fn(&DirEntry) -> bool + Send + Sync + 'static,
{
    let mut walk = WalkBuilder::new(root);
    walk.parents(false);
    let rules_off = RULES_OFF.with(Cell::get);
    if rules_off {
        walk.git_ignore(false)
            .git_exclude(false)
            .git_global(false)
            .ignore(false);
    }
    let outer = (!rules_off)
        .then(|| Outer::new(root))
        .flatten()
        .map(Arc::new);
    walk.filter_entry(move |e| {
        keep(e)
            && !bridge_crate(e)
            && !port_folder(e)
            && !outer.as_ref().is_some_and(|o| o.ignores(e))
            // The walks never filter `root` itself: a repository in a folder called `build` is
            // walked.
            && !(rules_off && NEVER.contains(&e.file_name().to_string_lossy().as_ref()))
    });
    walk
}

/// A walk of `root` that skips only what git would ignore.
pub fn builder(root: &Path) -> WalkBuilder {
    filtered(root, |_| true)
}

/// Files with one of `extensions` under `root` that ignore rules exclude, outside folders that
/// never hold source (dependencies, build output, version control). `analyze` counts ignored
/// source with each language's own discovery inside `without_ignore_rules` instead, so a folder
/// that discovery skips holds none; this count goes by extension only.
pub fn ignored_files(root: &Path, extensions: &[&str]) -> usize {
    let has_ext = |p: &Path| {
        p.extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| extensions.contains(&e))
    };
    let all = WalkBuilder::new(root)
        .standard_filters(false)
        .hidden(true)
        .filter_entry(|e| !NEVER.contains(&e.file_name().to_string_lossy().as_ref()))
        .build()
        .flatten()
        .filter(|e| e.file_type().is_some_and(|t| t.is_file()) && has_ext(e.path()))
        .count();
    let kept = builder(root)
        .hidden(true)
        .require_git(false)
        .build()
        .flatten()
        .filter(|e| e.file_type().is_some_and(|t| t.is_file()) && has_ext(e.path()))
        .filter(|e| {
            !e.path()
                .components()
                .any(|c| NEVER.contains(&c.as_os_str().to_string_lossy().as_ref()))
        })
        .count();
    all.saturating_sub(kept)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_workload_root_that_is_a_file_is_refused_by_name() {
        let dir = std::env::temp_dir().join(format!("ra-workload-root-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("package.json");
        std::fs::write(&file, "{}").unwrap();
        for command in ["profile", "go"] {
            let message = format!("{:#}", resolve_workload_root(&file, command).unwrap_err());
            assert_eq!(
                message,
                format!(
                    "{} is a file; `{command}` takes the folder of the repository",
                    file.display()
                )
            );
        }
        assert_eq!(
            resolve_workload_root(&dir, "profile").unwrap(),
            dir.canonical().unwrap()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_missing_root_is_no_folder_not_an_os_error() {
        let missing =
            std::env::temp_dir().join(format!("ra-no-such-folder-{}", std::process::id()));
        let message = format!("{:#}", resolve_root(&missing).unwrap_err());
        assert_eq!(message, format!("no folder {}", missing.display()));
        let here = std::env::temp_dir();
        assert_eq!(resolve_root(&here).unwrap(), here.canonical().unwrap());
    }

    fn files(root: &Path) -> Vec<String> {
        let mut out: Vec<String> = builder(root)
            .hidden(true)
            .require_git(false)
            .build()
            .flatten()
            .filter(|e| e.file_type().is_some_and(|t| t.is_file()))
            .map(|e| {
                e.path()
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/")
            })
            .collect();
        out.sort();
        out
    }

    #[test]
    fn ignore_files_above_the_repository_are_not_read() {
        let tmp = std::env::temp_dir().join(format!("ra-walk-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let repo = tmp.join("home/proj");
        std::fs::create_dir_all(repo.join("src/gen")).unwrap();
        std::fs::write(tmp.join("home/.gitignore"), "*\n").unwrap();
        std::fs::write(repo.join("src/a.ts"), "").unwrap();
        std::fs::write(repo.join("src/gen/b.ts"), "").unwrap();
        assert_eq!(
            files(&repo),
            ["src/a.ts", "src/gen/b.ts"],
            "not a repository"
        );

        std::fs::create_dir(repo.join(".git")).unwrap();
        std::fs::write(repo.join(".gitignore"), "/src/gen/\n").unwrap();
        assert_eq!(files(&repo), ["src/a.ts"], "repository root");
        assert_eq!(
            files(&repo.join("src")),
            ["a.ts"],
            "folder inside the repository"
        );

        std::fs::remove_dir_all(&tmp).unwrap();
    }

    #[test]
    fn bridge_crates_inside_the_project_are_not_source() {
        let tmp = std::env::temp_dir().join(format!("ra-walk-bridge-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(tmp.join("src")).unwrap();
        std::fs::create_dir_all(tmp.join("rust/x-rs/java")).unwrap();
        std::fs::write(tmp.join("src/A.java"), "").unwrap();
        std::fs::write(tmp.join("rust/x-rs/rust-anything.json"), "{}").unwrap();
        std::fs::write(tmp.join("rust/x-rs/java/A.java"), "").unwrap();
        assert_eq!(files(&tmp), ["src/A.java"]);
        assert!(
            files(&tmp.join("rust/x-rs")).contains(&"java/A.java".to_string()),
            "a walk of the crate itself still sees its files"
        );
        std::fs::remove_dir_all(&tmp).unwrap();
    }

    #[test]
    fn a_verbatim_prefix_is_dropped_but_a_verbatim_unc_share_is_kept() {
        assert_eq!(without_verbatim(r"\\?\C:\repo\a.ts"), Some(r"C:\repo\a.ts"));
        // `\\?\UNC\server\share` is `\\server\share`, so the prefix is part of the name.
        assert_eq!(without_verbatim(r"\\?\UNC\server\share\a.ts"), None);
        assert_eq!(without_verbatim(r"C:\repo\a.ts"), None);
    }
}
