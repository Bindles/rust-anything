//! One cargo target folder for every port and bridge, so dependencies compile once.
//!
//! The folder is `CARGO_TARGET_DIR` when set, else `rust-anything/target` in the user's cache
//! folder. Cargo files a crate's build under its package name and its library under the library
//! name alone, so two crates with one of those names would overwrite each other's artifact there.
//! Each name therefore belongs to one crate folder (`owners.json`, written under a file lock);
//! another crate with that name, or a crate with a path dependency inside its own folder, builds
//! into its own `target/` as before. Built libraries are copied to the crate's own
//! `target/release`, where every loader reads them. Front doors keep their own `target/`.

use std::collections::BTreeMap;
use std::io::{Read as _, Seek as _, Write as _};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::Serialize;

const OWNERS: &str = "owners.json";
const LOCK: &str = "owners.lock";

/// The shared target folder in effect.
pub fn shared_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("CARGO_TARGET_DIR").filter(|d| !d.is_empty()) {
        let dir = PathBuf::from(dir);
        return std::path::absolute(&dir).unwrap_or(dir);
    }
    user_cache().join("rust-anything").join("target")
}

fn user_cache() -> PathBuf {
    let home = || {
        std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map_or_else(std::env::temp_dir, PathBuf::from)
    };
    if cfg!(windows) {
        return std::env::var_os("LOCALAPPDATA").map_or_else(home, PathBuf::from);
    }
    if cfg!(target_os = "macos") {
        return home().join("Library").join("Caches");
    }
    std::env::var_os("XDG_CACHE_HOME")
        .filter(|d| !d.is_empty())
        .map_or_else(|| home().join(".cache"), PathBuf::from)
}

/// Where cargo builds this crate: the shared folder, or the crate's own `target/` when another
/// crate with the same package name owns that name there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub dir: PathBuf,
    pub shared: bool,
}

pub fn target_for(crate_dir: &Path) -> Result<Target> {
    target_in(&shared_dir(), crate_dir)
}

pub fn target_in(shared: &Path, crate_dir: &Path) -> Result<Target> {
    let own = Target {
        dir: crate_dir.join("target"),
        shared: false,
    };
    let me = std::path::absolute(crate_dir)?;
    let me = me.canonicalize().unwrap_or(me);
    let Some(keys) = names(&me).filter(|n| !n.is_empty()) else {
        return Ok(own);
    };
    std::fs::create_dir_all(shared).with_context(|| format!("creating {}", shared.display()))?;
    let lock = lock(shared)?;
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(shared.join(OWNERS))?;
    let mut text = String::new();
    file.read_to_string(&mut text)?;
    let mut owners: BTreeMap<String, PathBuf> = serde_json::from_str(&text).unwrap_or_default();
    owners.retain(|n, dir| {
        names(dir).map_or_else(
            || dir.join("Cargo.toml").is_file(),
            |names| names.contains(n),
        )
    });
    let mine = keys.iter().all(|n| owners.get(n).is_none_or(|o| *o == me));
    if mine {
        if !owners.contains_key(&keys[0]) {
            forget_builds(shared, &keys[0]);
        }
        for n in keys {
            owners.insert(n, me.clone());
        }
    }
    let text = serde_json::to_string_pretty(&owners)? + "\n";
    file.set_len(0)?;
    file.rewind()?;
    file.write_all(text.as_bytes())?;
    drop(file);
    lock.unlock()?;
    Ok(if mine {
        Target {
            dir: shared.to_path_buf(),
            shared: true,
        }
    } else {
        own
    })
}

fn lock(shared: &Path) -> Result<std::fs::File> {
    let lock = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(shared.join(LOCK))
        .with_context(|| format!("opening {}", shared.join(LOCK).display()))?;
    lock.lock()?;
    Ok(lock)
}

fn forget_builds(shared: &Path, name: &str) {
    let dirs = |dir: &Path| -> Vec<PathBuf> {
        std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect()
    };
    let hashed = |entry: &Path| {
        entry
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| n.strip_prefix(name)?.strip_prefix('-'))
            .is_some_and(|hash| !hash.is_empty() && hash.chars().all(|c| c.is_ascii_hexdigit()))
    };
    let profiles = dirs(shared)
        .into_iter()
        .flat_map(|p| std::iter::once(p.clone()).chain(dirs(&p)));
    for profile in profiles {
        let _ = std::fs::remove_dir_all(profile.join("build").join(name));
        for folder in [".fingerprint", "build"] {
            for entry in dirs(&profile.join(folder)).iter().filter(|e| hashed(e)) {
                let _ = std::fs::remove_dir_all(entry);
            }
        }
    }
}

/// The names this crate's build is filed under in the folder: the package name (fingerprints) and
/// the library name (`release/lib<lib>.*`). `None` when the manifest cannot be read or names no
/// package right now; no names when a path dependency inside the crate would share another
/// crate's build (cargo files it by its relative path).
fn names(crate_dir: &Path) -> Option<Vec<String>> {
    let text = std::fs::read_to_string(crate_dir.join("Cargo.toml")).ok()?;
    let doc: toml_edit::DocumentMut = text.parse().ok()?;
    let package = doc.get("package")?.get("name")?.as_str()?.to_string();
    if has_inner_path_dependency(&doc, crate_dir) {
        return Some(Vec::new());
    }
    let lib = doc
        .get("lib")
        .and_then(|l| l.get("name"))
        .and_then(|n| n.as_str())
        .map_or_else(|| package.replace('-', "_"), str::to_string);
    let mut names = vec![package];
    if lib != names[0] {
        names.push(lib);
    }
    Some(names)
}

fn has_inner_path_dependency(doc: &toml_edit::DocumentMut, crate_dir: &Path) -> bool {
    const KINDS: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];
    let targets = doc
        .get("target")
        .and_then(|t| t.as_table_like())
        .into_iter()
        .flat_map(|t| t.iter().map(|(_, cfg)| cfg));
    std::iter::once(doc.as_item())
        .chain(targets)
        .flat_map(|item| {
            KINDS
                .iter()
                .filter_map(|kind| item.get(kind)?.as_table_like())
        })
        .flat_map(|deps| deps.iter().map(|(_, dep)| dep))
        .filter_map(|dep| dep.get("path")?.as_str())
        .any(|path| {
            let dep = crate_dir.join(path);
            dep.canonicalize().unwrap_or(dep).starts_with(crate_dir)
        })
}

/// Copies the crate's built libraries (`lib<name>.so`, `.dylib`, `.a`, `<name>.dll`, ...) from
/// `release` into the crate's own `target/release`, the path every loader reads. Only the kinds
/// its `crate-type` builds are copied: another kind there is a former owner's. Returns that
/// folder.
pub fn publish(
    target: &Target,
    crate_dir: &Path,
    lib: &str,
    release: &Path,
    started: std::time::SystemTime,
) -> Result<PathBuf> {
    let own = crate_dir.join("target").join("release");
    if !target.shared {
        return Ok(own);
    }
    std::fs::create_dir_all(&own)?;
    let types = crate_types(crate_dir);
    let builds = |kinds: &[&str]| {
        types
            .as_ref()
            .is_none_or(|types| types.iter().any(|t| kinds.contains(&t.as_str())))
    };
    let mut names = Vec::new();
    if builds(&["cdylib", "dylib"]) {
        names.extend([
            format!("lib{lib}.so"),
            format!("lib{lib}.dylib"),
            format!("{lib}.dll"),
            format!("{lib}.dll.lib"),
        ]);
    }
    if builds(&["staticlib"]) {
        names.extend([format!("lib{lib}.a"), format!("{lib}.lib")]);
    }
    for name in names {
        let from = release.join(&name);
        if from.is_file() {
            crate::harness::install_dated(&from, &own.join(&name), crate_dir, started)?;
        }
    }
    Ok(own)
}

/// The crate's `[lib] crate-type`, `["lib"]` when unset; `None` when Cargo.toml cannot be read.
fn crate_types(crate_dir: &Path) -> Option<Vec<String>> {
    let text = std::fs::read_to_string(crate_dir.join("Cargo.toml")).ok()?;
    let doc: toml_edit::DocumentMut = text.parse().ok()?;
    let Some(types) = doc.get("lib").and_then(|l| l.get("crate-type")) else {
        return Some(vec!["lib".into()]);
    };
    Some(
        types
            .as_array()?
            .iter()
            .filter_map(|t| t.as_str().map(str::to_string))
            .collect(),
    )
}

#[derive(Debug, Serialize)]
pub struct Cleaned {
    pub dir: PathBuf,
    /// Bytes the folder held when `clean` read it, whatever happened next.
    pub bytes: u64,
    /// Entries were removed. The folder itself stays, with the owners file and its lock, so
    /// `exists` still holds.
    pub removed: bool,
    /// `CARGO_TARGET_DIR` named the folder: other cargo projects may build there too.
    pub from_env: bool,
    /// The folder was there before this run.
    pub exists: bool,
    /// `--dry-run` asked to measure only. Without it, `removed: false` and `exists: true` is the
    /// `CARGO_TARGET_DIR` refusal the text names, not a measurement.
    pub dry_run: bool,
    /// The command that removes the folder now, when nothing was removed because
    /// `CARGO_TARGET_DIR` names it and `--force` was not passed: the text asks for `--force` at
    /// that point, so a caller reading `removed: false` learns it instead of passing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
}

/// Empties the shared target folder (or only measures it with `dry_run`), under the owners lock
/// and keeping the owners, so a build in progress keeps its name. A folder named by
/// `CARGO_TARGET_DIR` is emptied only with `force`, since other projects may use it.
pub fn clean(dry_run: bool, force: bool) -> Result<Cleaned> {
    let from_env = std::env::var_os("CARGO_TARGET_DIR").is_some_and(|d| !d.is_empty());
    clean_in(shared_dir(), from_env, dry_run, force)
}

pub(crate) fn clean_in(
    dir: PathBuf,
    from_env: bool,
    dry_run: bool,
    force: bool,
) -> Result<Cleaned> {
    let bytes = size(&dir);
    let exists = dir.exists();
    let removed = !dry_run && (!from_env || force) && exists;
    // The one state the text explains in words: `CARGO_TARGET_DIR` names the folder and `--force`
    // was not passed, so the run leaves it alone and asks for `--force`. Said here too, or a
    // caller reading `removed: false` cannot tell it from `--dry-run`.
    let next = (exists && from_env && !force).then(|| "rust-anything clean --force".to_string());
    if removed {
        let lock = lock(&dir)?;
        for entry in std::fs::read_dir(&dir)? {
            let entry = entry?;
            if [LOCK, OWNERS]
                .map(std::ffi::OsStr::new)
                .contains(&entry.file_name().as_os_str())
            {
                continue;
            }
            let path = entry.path();
            if entry.file_type()?.is_dir() {
                std::fs::remove_dir_all(&path)
            } else {
                std::fs::remove_file(&path)
            }
            .with_context(|| format!("removing {}", path.display()))?;
        }
        lock.unlock()?;
    }
    Ok(Cleaned {
        dir,
        bytes,
        removed,
        from_env,
        exists,
        dry_run,
        next,
    })
}

fn size(path: &Path) -> u64 {
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return 0;
    };
    if !meta.is_dir() {
        return meta.len();
    }
    std::fs::read_dir(path)
        .map(|entries| entries.flatten().map(|e| size(&e.path())).sum())
        .unwrap_or(0)
}

pub fn human(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    // One decimal of the unit below reads `1024.0` from `1023.95` up, so a value that rounds to it
    // belongs in the next unit: `human(1_048_575)` is `1.0 MB`, not `1024.0 KB`.
    while (unit == 0 && value >= 1023.5) || (unit > 0 && value >= 1023.95) {
        if unit == UNITS.len() - 1 {
            break;
        }
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("rust-anything-cache-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir.canonicalize().unwrap()
    }

    fn krate(dir: &Path, name: &str) {
        std::fs::create_dir_all(dir).unwrap();
        std::fs::write(
            dir.join("Cargo.toml"),
            format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\n"),
        )
        .unwrap();
    }

    #[test]
    fn a_package_name_builds_in_the_shared_folder_for_one_crate_only() {
        let root = scratch("owners");
        let shared = root.join("shared");
        let (a, b, c) = (root.join("a"), root.join("b"), root.join("c"));
        krate(&a, "fuzzy-rs");
        krate(&b, "fuzzy-rs");
        krate(&c, "slug-rs");

        let first = target_in(&shared, &a).unwrap();
        assert_eq!(
            (first.dir.as_path(), first.shared),
            (shared.as_path(), true)
        );
        assert_eq!(target_in(&shared, &a).unwrap(), first);
        let copy = target_in(&shared, &b).unwrap();
        assert_eq!((copy.dir, copy.shared), (b.join("target"), false));
        assert!(target_in(&shared, &c).unwrap().shared);

        std::fs::remove_dir_all(&a).unwrap();
        assert!(
            target_in(&shared, &b).unwrap().shared,
            "a's name is free again"
        );
        let owners = std::fs::read_to_string(shared.join(OWNERS)).unwrap();
        assert!(
            !owners.contains(&a.to_string_lossy().into_owned()),
            "{owners}"
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_crate_taking_over_a_name_never_reuses_the_last_owners_build() {
        let root = scratch("takeover");
        let shared = root.join("shared");
        let (a, b) = (root.join("a"), root.join("b"));
        krate(&a, "fuzzy-rs");
        krate(&b, "fuzzy-rs");
        assert!(target_in(&shared, &a).unwrap().shared);

        let old = [
            "release/build/fuzzy-rs/babdbbd54a0ea4bc/fingerprint",
            "release/.fingerprint/fuzzy-rs-0123abcd",
            "release/build/fuzzy-rs-0123abcd/out",
            "wasm32-unknown-unknown/release/build/fuzzy-rs/9f/out",
        ];
        let kept = [
            "release/build/slug-rs/77/fingerprint",
            "release/.fingerprint/fuzzy-rs-extra-0123abcd",
            "release/.fingerprint/fuzzy-0123abcd",
            "release/deps",
        ];
        for path in old.iter().chain(&kept) {
            std::fs::create_dir_all(shared.join(path)).unwrap();
        }
        assert!(target_in(&shared, &a).unwrap().shared);
        assert!(
            shared.join(old[0]).is_dir(),
            "the owner keeps its own build"
        );

        std::fs::remove_dir_all(&a).unwrap();
        assert!(target_in(&shared, &b).unwrap().shared);
        for path in old {
            assert!(!shared.join(path).exists(), "{path} was a's build");
        }
        for path in kept {
            assert!(shared.join(path).is_dir(), "{path} is not fuzzy-rs");
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn crates_with_one_library_name_never_share_the_folder() {
        let root = scratch("lib-names");
        let shared = root.join("shared");
        let (a, b, c) = (root.join("a"), root.join("b"), root.join("c"));
        krate(&a, "foo-rs");
        krate(&b, "foo_rs");
        std::fs::create_dir_all(&c).unwrap();
        std::fs::write(
            c.join("Cargo.toml"),
            "[package]\nname = \"bar-rs\"\n\n[lib]\nname = \"foo_rs\"\n",
        )
        .unwrap();

        assert!(target_in(&shared, &a).unwrap().shared);
        assert!(!target_in(&shared, &b).unwrap().shared);
        assert!(!target_in(&shared, &c).unwrap().shared);
        assert!(target_in(&shared, &a).unwrap().shared);

        std::fs::remove_dir_all(&a).unwrap();
        assert!(
            target_in(&shared, &b).unwrap().shared,
            "foo_rs is free again"
        );
        assert!(!target_in(&shared, &c).unwrap().shared);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_path_dependency_inside_the_crate_keeps_it_out_of_the_shared_folder() {
        let root = scratch("inner-deps");
        let shared = root.join("shared");
        let write = |name: &str, deps: &str| {
            let dir = root.join(name);
            krate(&dir.join("helper"), "helper");
            krate(&root.join("helper"), "helper");
            std::fs::write(
                dir.join("Cargo.toml"),
                format!("[package]\nname = \"{name}\"\n\n{deps}"),
            )
            .unwrap();
            dir
        };
        let inner = write("a-rs", "[dependencies]\nhelper = { path = \"helper\" }\n");
        let inner_dev = write(
            "b-rs",
            "[target.'cfg(unix)'.dev-dependencies.helper]\npath = \"./helper\"\n",
        );
        let outer = write(
            "c-rs",
            "[dependencies]\nhelper = { path = \"../helper\" }\n",
        );

        let t = target_in(&shared, &inner).unwrap();
        assert_eq!((t.dir, t.shared), (inner.join("target"), false));
        assert!(!target_in(&shared, &inner_dev).unwrap().shared);
        assert!(target_in(&shared, &outer).unwrap().shared);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn an_owner_whose_manifest_is_being_rewritten_keeps_its_name() {
        let root = scratch("glitch");
        let shared = root.join("shared");
        let (a, b) = (root.join("a"), root.join("b"));
        krate(&a, "fuzzy-rs");
        krate(&b, "fuzzy-rs");
        assert!(target_in(&shared, &a).unwrap().shared);

        let manifest = std::fs::read_to_string(a.join("Cargo.toml")).unwrap();
        std::fs::write(a.join("Cargo.toml"), "").unwrap();
        assert!(!target_in(&shared, &b).unwrap().shared);
        std::fs::write(a.join("Cargo.toml"), manifest).unwrap();
        assert!(target_in(&shared, &a).unwrap().shared);

        std::fs::remove_file(a.join("Cargo.toml")).unwrap();
        assert!(target_in(&shared, &b).unwrap().shared, "a is no crate now");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn clean_keeps_the_owners_so_a_build_in_progress_keeps_its_name() {
        let root = scratch("clean-owners");
        let shared = root.join("shared");
        let (a, b) = (root.join("a"), root.join("b"));
        krate(&a, "fuzzy-rs");
        krate(&b, "fuzzy-rs");
        assert!(target_in(&shared, &a).unwrap().shared);
        std::fs::create_dir_all(shared.join("release/.fingerprint/fuzzy-rs-0123abcd")).unwrap();
        std::fs::write(shared.join("CACHEDIR.TAG"), "x").unwrap();

        let c = clean_in(shared.clone(), false, false, false).unwrap();
        assert!(c.removed);
        let mut left: Vec<String> = std::fs::read_dir(&shared)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        left.sort();
        assert_eq!(left, [OWNERS, LOCK]);
        assert!(!target_in(&shared, &b).unwrap().shared);
        assert!(target_in(&shared, &a).unwrap().shared);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_crate_without_a_manifest_keeps_its_own_target() {
        let root = scratch("no-manifest");
        let t = target_in(&root.join("shared"), &root.join("x")).unwrap();
        assert_eq!((t.dir, t.shared), (root.join("x/target"), false));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn publish_copies_the_libraries_to_the_crates_own_folder() {
        let root = scratch("publish");
        let release = root.join("shared/release");
        std::fs::create_dir_all(&release).unwrap();
        std::fs::write(release.join("libfuzzy_rs.a"), "a").unwrap();
        std::fs::write(release.join("libfuzzy_rs.dylib"), "d").unwrap();
        std::fs::write(release.join("libother.dylib"), "o").unwrap();
        let crate_dir = root.join("crate");
        let target = Target {
            dir: root.join("shared"),
            shared: true,
        };
        let own = publish(
            &target,
            &crate_dir,
            "fuzzy_rs",
            &release,
            std::time::SystemTime::now(),
        )
        .unwrap();
        assert_eq!(own, crate_dir.join("target/release"));
        assert_eq!(
            std::fs::read_to_string(own.join("libfuzzy_rs.dylib")).unwrap(),
            "d"
        );
        assert!(own.join("libfuzzy_rs.a").is_file());
        assert!(!own.join("libother.dylib").exists());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_published_library_is_dated_when_its_build_started() {
        let root = scratch("publish-dated");
        let release = root.join("shared/release");
        std::fs::create_dir_all(&release).unwrap();
        std::fs::write(release.join("libdated_rs.so"), "so").unwrap();
        let crate_dir = root.join("crate");
        std::fs::create_dir_all(&crate_dir).unwrap();
        let target = Target {
            dir: root.join("shared"),
            shared: true,
        };
        let started = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
        let own = publish(&target, &crate_dir, "dated_rs", &release, started).unwrap();
        let modified = std::fs::metadata(own.join("libdated_rs.so"))
            .unwrap()
            .modified()
            .unwrap();
        std::fs::remove_dir_all(root).unwrap();
        assert!(
            modified < started + std::time::Duration::from_secs(60),
            "{modified:?} is not when the build started ({started:?})"
        );
    }

    #[test]
    fn publish_leaves_a_former_owners_library_kinds_behind() {
        let root = scratch("publish-kinds");
        let release = root.join("shared/release");
        std::fs::create_dir_all(&release).unwrap();
        for name in [
            "libfx_rs.a",
            "fx_rs.lib",
            "libfx_rs.dylib",
            "libfx_rs.so",
            "fx_rs.dll",
        ] {
            std::fs::write(release.join(name), name).unwrap();
        }
        let target = Target {
            dir: root.join("shared"),
            shared: true,
        };
        let published = |name: &str, types: &str| {
            let dir = root.join(name);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(
                dir.join("Cargo.toml"),
                format!("[package]\nname = \"fx-rs\"\n\n[lib]\ncrate-type = {types}\n"),
            )
            .unwrap();
            let own = publish(
                &target,
                &dir,
                "fx_rs",
                &release,
                std::time::SystemTime::now(),
            )
            .unwrap();
            let mut got: Vec<String> = std::fs::read_dir(own)
                .unwrap()
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            got.sort();
            got
        };
        assert_eq!(
            published("dylib", "[\"cdylib\"]"),
            ["fx_rs.dll", "libfx_rs.dylib", "libfx_rs.so"]
        );
        assert_eq!(
            published("static", "[\"staticlib\", \"rlib\"]"),
            ["fx_rs.lib", "libfx_rs.a"]
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn sizes_read_as_people_write_them() {
        assert_eq!(human(512), "512 B");
        assert_eq!(human(1536), "1.5 KB");
        assert_eq!(human(3 * 1024 * 1024 * 1024), "3.0 GB");
        // A value whose one-decimal form would read `1024.0` belongs in the next unit.
        assert_eq!(human(1_048_575), "1.0 MB");
        assert_eq!(human(1_073_741_823), "1.0 GB");
        assert_eq!(human(1_048_000), "1023.4 KB");
        assert_eq!(human(1023), "1023 B");
        assert_eq!(human(1024), "1.0 KB");
    }

    #[test]
    fn clean_missing_folder_reports_not_exists_and_not_removed() {
        let root = scratch("clean-missing");
        let missing = root.join("missing-dir");
        assert!(!missing.exists());

        // Without force
        let c = clean_in(missing.clone(), false, false, false).unwrap();
        assert!(!c.exists);
        assert!(!c.removed);
        assert_eq!(c.bytes, 0);

        // With force and from_env
        let c = clean_in(missing.clone(), true, false, true).unwrap();
        assert!(!c.exists);
        assert!(!c.removed);
        assert_eq!(c.bytes, 0);

        // Dry run
        let c = clean_in(missing.clone(), false, true, false).unwrap();
        assert!(!c.exists);
        assert!(!c.removed);
        assert_eq!(c.bytes, 0);

        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn clean_existing_folder_respects_dry_run_and_env_force() {
        let root = scratch("clean-existing");
        let target = root.join("target");
        std::fs::create_dir_all(&target).unwrap();
        std::fs::write(target.join("file.txt"), "hello").unwrap();
        assert!(target.exists());

        // from_env without force: not removed
        let c = clean_in(target.clone(), true, false, false).unwrap();
        assert!(c.exists);
        assert!(!c.removed);
        assert!(c.from_env);
        assert!(target.exists());

        // dry_run with force: not removed, but exists
        let c = clean_in(target.clone(), true, true, true).unwrap();
        assert!(c.exists);
        assert!(!c.removed);
        assert!(target.exists());

        // normal clean: removed!
        let c = clean_in(target.clone(), false, false, false).unwrap();
        assert!(c.exists);
        assert!(c.removed);
        assert!(!target.join("file.txt").exists());

        std::fs::remove_dir_all(root).unwrap();
    }
}
