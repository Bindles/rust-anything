//! What the CLI last found for a crate, kept where any tool can read it.
//!
//! `gate`, `diff` and `report` each save their last result under `<crate>/.rust-anything/`
//! (`last-gate.json`, `last-diff.json`) or next to the card (`report.json`), stamped with the
//! time and the port version they ran on. The port version is a hash of what decides the port's
//! behavior: `src/`, `Cargo.toml`, `cases.jsonl`, `known-diffs.jsonl` and `rust-anything.json`. A
//! saved result whose `port` differs from [`port_version`] now was made on another version of
//! the port.

use std::path::Path;

use serde::Serialize;
use serde::de::DeserializeOwned;
use sha2::{Digest, Sha256};

/// The version of the JSON each command prints, `rust-anything/<command>@1` as `report` already
/// says. It goes up only when a field is removed or changes meaning; new fields keep it.
pub fn schema(command: &str) -> String {
    match command {
        "analyze" => crate::analyze::SCHEMA,
        "profile" => crate::profile::SCHEMA,
        "obligations" => crate::obligations::SCHEMA,
        "evidence" => crate::obligations::evidence::EVIDENCE_SCHEMA,
        "standing" => crate::obligations::standing::STANDING_SCHEMA,
        "fallbacks" => crate::obligations::standing::FALLBACKS_SCHEMA,
        _ => return format!("rust-anything/{command}@1"),
    }
    .to_string()
}

/// The commands whose JSON carries a `schema`, for `--version --json`.
pub const SCHEMAS: [&str; 16] = [
    "map",
    "gate",
    "diff",
    "report",
    "enable",
    "disable",
    "selftest",
    "error",
    "spec-check",
    "spec-approved",
    "analyze",
    "profile",
    "obligations",
    "evidence",
    "standing",
    "fallbacks",
];

pub const LAST_GATE: &str = ".rust-anything/last-gate.json";
pub const LAST_DIFF: &str = ".rust-anything/last-diff.json";

const INPUTS: [&str; 4] = [
    "Cargo.toml",
    "cases.jsonl",
    "known-diffs.jsonl",
    crate::bridge::MANIFEST,
];

/// The files under `dir`, symbolic links followed (cargo compiles what they point at), each
/// folder once. A linked folder, and a folder already read through a link, is listed too, so
/// its name counts when its files are not read under it. Whether `dir` was read.
fn files_under(
    dir: &Path,
    seen: &mut std::collections::HashSet<std::path::PathBuf>,
    out: &mut Vec<std::path::PathBuf>,
) -> bool {
    if !dir.canonicalize().is_ok_and(|real| seen.insert(real)) {
        return false;
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return true;
    };
    let mut entries: Vec<_> = rd.filter_map(Result::ok).collect();
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for e in entries {
        if e.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        match std::fs::metadata(e.path()) {
            Ok(t) if t.is_dir() => {
                let linked = e.file_type().is_ok_and(|t| t.is_symlink());
                if !files_under(&e.path(), seen, out) || linked {
                    out.push(e.path());
                }
            }
            Ok(t) if t.is_file() => out.push(e.path()),
            _ => {}
        }
    }
    true
}

/// 16 hex digits of a SHA-256 over the port's inputs, their paths relative to the crate
/// included, so a renamed file is another version.
pub fn port_version(crate_dir: &Path) -> String {
    let mut files = Vec::new();
    let _ = files_under(
        &crate_dir.join("src"),
        &mut std::collections::HashSet::new(),
        &mut files,
    );
    files.extend(
        INPUTS
            .iter()
            .map(|f| crate_dir.join(f))
            .filter(|p| p.is_file()),
    );
    let mut h = Sha256::new();
    for f in files {
        let rel = f.strip_prefix(crate_dir).unwrap_or(&f);
        h.update(rel.to_string_lossy().replace('\\', "/").as_bytes());
        h.update([0]);
        h.update(std::fs::read(&f).unwrap_or_default());
        h.update([0]);
    }
    let digest = h.finalize();
    digest[..8].iter().map(|b| format!("{b:02x}")).collect()
}

/// Now, in UTC to the second: `2026-11-28T10:15:03Z`.
pub fn now() -> String {
    crate::audit::utc(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs()),
    )
}

/// The time, schema and port version every saved and printed result carries.
#[derive(Debug, Clone, Default, Serialize, serde::Deserialize, PartialEq)]
pub struct Stamp {
    pub schema: String,
    /// When the command ran, UTC.
    pub at: String,
    /// [`port_version`] of the crate it ran on.
    pub port: String,
}

impl Stamp {
    pub fn new(crate_dir: &Path, command: &str) -> Stamp {
        Stamp::of(port_version(crate_dir), command)
    }

    /// A stamp for a run that read the port at version `port`: taken before the run, so an edit
    /// made while it ran does not pass for the code it checked.
    pub fn of(port: String, command: &str) -> Stamp {
        Stamp {
            schema: schema(command),
            at: now(),
            port,
        }
    }
}

/// Writes `value` to `crate_dir/rel`. The result was already printed, so a file that cannot
/// be written is a warning.
pub fn save<T: Serialize>(crate_dir: &Path, rel: &str, value: &T) {
    let path = crate_dir.join(rel);
    let written = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .map_err(anyhow::Error::from)
        .and_then(|()| Ok(serde_json::to_string_pretty(value)? + "\n"))
        .and_then(|text| Ok(std::fs::write(&path, text)?));
    if let Err(e) = written {
        eprintln!("warning: {} was not written: {e:#}", path.display());
    }
}

pub fn load<T: DeserializeOwned>(crate_dir: &Path, rel: &str) -> Option<T> {
    serde_json::from_str(&std::fs::read_to_string(crate_dir.join(rel)).ok()?).ok()
}

/// `text` with the repository's absolute path taken out, so `built /home/me/app/rust/x/x.node`
/// reads `built rust/x/x.node`.
pub fn relative_to_repo(text: &str, repo: &Path) -> String {
    let mut roots: Vec<String> = Vec::new();
    for root in [Some(repo.to_path_buf()), repo.canonicalize().ok()]
        .into_iter()
        .flatten()
    {
        let root = root
            .to_string_lossy()
            .trim_end_matches(['/', '\\'])
            .to_string();
        if let Some(short) = root.strip_prefix("/private") {
            roots.push(short.to_string());
        } else if root.starts_with("/var/") || root.starts_with("/tmp/") {
            roots.push(format!("/private{root}"));
        }
        roots.push(root);
    }
    roots.sort_by_key(|r| std::cmp::Reverse(r.len()));
    let mut out = text.to_string();
    for root in roots.iter().filter(|r| r.len() > 1) {
        out = out
            .replace(&format!("{root}/"), "")
            .replace(&format!("{root}\\"), "");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn port_version_follows_the_port_and_its_cases_only() {
        let dir = std::env::temp_dir().join(format!("ra-port-version-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let c = dir.as_path();
        std::fs::create_dir_all(c.join("src")).unwrap();
        std::fs::write(c.join("src/port.rs"), "pub fn f() {}\n").unwrap();
        std::fs::write(c.join("cases.jsonl"), "{\"fn\":\"f\"}\n").unwrap();
        let first = port_version(c);
        assert_eq!(first.len(), 16);
        std::fs::create_dir_all(c.join(".rust-anything")).unwrap();
        std::fs::write(c.join(LAST_GATE), "{}").unwrap();
        std::fs::create_dir_all(c.join("target")).unwrap();
        assert_eq!(
            port_version(c),
            first,
            "results and build output are not the port"
        );
        std::fs::write(c.join("src/port.rs"), "pub fn f() { }\n").unwrap();
        let second = port_version(c);
        assert_ne!(second, first);
        std::fs::write(c.join("cases.jsonl"), "{\"fn\":\"g\"}\n").unwrap();
        assert_ne!(port_version(c), second);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn renaming_a_module_folder_a_link_points_at_is_another_version() {
        let dir = crate::app::temp_dir("port-linked-dir").unwrap();
        std::fs::create_dir_all(dir.join("src/z")).unwrap();
        std::fs::write(dir.join("src/lib.rs"), "mod z;\n").unwrap();
        std::fs::write(dir.join("src/z/mod.rs"), "pub fn f() {}\n").unwrap();
        std::os::unix::fs::symlink("z", dir.join("src/a")).unwrap();
        let before = port_version(&dir);
        std::fs::rename(dir.join("src/z"), dir.join("src/y")).unwrap();
        std::fs::remove_file(dir.join("src/a")).unwrap();
        std::os::unix::fs::symlink("y", dir.join("src/a")).unwrap();
        let after = port_version(&dir);
        let _ = std::fs::remove_dir_all(&dir);
        assert_ne!(before, after);
    }

    #[cfg(unix)]
    #[test]
    fn port_version_follows_a_symlinked_source() {
        let dir = std::env::temp_dir().join(format!("ra-port-symlink-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::create_dir_all(dir.join("shared")).unwrap();
        std::fs::write(dir.join("shared/port.rs"), "pub fn f() {}\n").unwrap();
        std::os::unix::fs::symlink(dir.join("shared/port.rs"), dir.join("src/port.rs")).unwrap();
        std::os::unix::fs::symlink(dir.join("src"), dir.join("src/again")).unwrap();
        let before = port_version(&dir);
        std::fs::write(dir.join("shared/port.rs"), "pub fn f() { panic!() }\n").unwrap();
        let after = port_version(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_ne!(before, after, "the port changed through its symlink");
    }

    #[test]
    fn repository_paths_become_relative() {
        let repo = Path::new("/home/me/app");
        assert_eq!(
            relative_to_repo("built /home/me/app/rust/x-rs/x.node", repo),
            "built rust/x-rs/x.node"
        );
        assert_eq!(
            relative_to_repo("built /tmp/other/x.node", repo),
            "built /tmp/other/x.node"
        );
        assert_eq!(
            relative_to_repo(
                "built /private/var/f/T/app/rust/x.node",
                Path::new("/var/f/T/app")
            ),
            "built rust/x.node",
            "macOS writes the same folder with and without /private"
        );
    }
}
