//! The Python side of record, build, diff and bench: same cases, same markers, run by a
//! Python driver instead of Node.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use serde_json::Value;

use crate::bridge::Manifest;
use crate::harness::{BenchRow, CASES, DiffOutcome};

const WORK_DIR: &str = ".rust-anything";

/// Environment variable overriding the Python interpreter executable.
pub(crate) const PYTHON_ENV: &str = "RUST_ANYTHING_PYTHON";

/// Returns the validated Python interpreter configured via `RUST_ANYTHING_PYTHON`, if set.
pub(crate) fn python_override() -> Result<Option<std::ffi::OsString>> {
    let Some(raw) = std::env::var_os(PYTHON_ENV) else {
        return Ok(None);
    };
    if raw.is_empty() || raw.to_str().is_some_and(|value| value.trim().is_empty()) {
        bail!(
            "{PYTHON_ENV} is empty (configured: {:?}); set it to a valid Python executable",
            raw
        );
    }
    let resolved = resolve_override_path(&raw)?;
    validate_python_override(Path::new(&raw), Path::new(&resolved))?;
    Ok(Some(resolved))
}

/// Selects the Python interpreter from `RUST_ANYTHING_PYTHON` or implicit discovery.
pub(crate) fn python() -> Result<std::ffi::OsString> {
    if let Some(configured) = python_override()? {
        return Ok(configured);
    }
    let mut command = Command::new("python3");
    command.arg("--version");
    if crate::process::output(&mut command, crate::process::QUICK)
        .is_ok_and(|output| output.success())
    {
        Ok(std::ffi::OsString::from("python3"))
    } else {
        Ok(std::ffi::OsString::from("python"))
    }
}

fn resolve_override_path(raw: &std::ffi::OsStr) -> Result<std::ffi::OsString> {
    let path = Path::new(raw);
    if path.is_absolute() || is_bare_command(path) {
        return Ok(raw.to_os_string());
    }
    let cwd = match std::env::current_dir() {
        Ok(cwd) => cwd,
        Err(err) => bail!(
            "{PYTHON_ENV}={} could not be resolved against current directory: {err:#}",
            path.display()
        ),
    };
    Ok(cwd.join(path).into_os_string())
}

fn is_bare_command(path: &Path) -> bool {
    let mut components = path.components();
    matches!(
        (components.next(), components.next()),
        (Some(std::path::Component::Normal(name)), None) if name == path.as_os_str()
    )
}

fn validate_python_override(configured: &Path, resolved: &Path) -> Result<()> {
    let mut command = Command::new(resolved);
    command.arg("--version");
    let output = match crate::process::output(&mut command, crate::process::QUICK) {
        Ok(output) => output,
        Err(err) => {
            if err
                .downcast_ref::<crate::process::SpawnError>()
                .is_some_and(|e| e.missing)
            {
                if is_bare_command(configured) {
                    bail!("{PYTHON_ENV}={}: not found on PATH", configured.display());
                }
                bail!("{PYTHON_ENV}={}: no such file", configured.display());
            }
            bail!(
                "{PYTHON_ENV}={} failed `--version`: {err:#}",
                configured.display()
            );
        }
    };
    if output.success() {
        return Ok(());
    }
    let stderr = output.stderr_text();
    let stdout = output.stdout_text();
    match version_failure_detail(stderr.trim(), stdout.trim()) {
        Some(detail) => bail!(
            "{PYTHON_ENV}={} failed `--version` with unsuccessful exit status: {detail}",
            configured.display()
        ),
        None => bail!(
            "{PYTHON_ENV}={} failed `--version` with unsuccessful exit status",
            configured.display()
        ),
    }
}

fn version_failure_detail<'a>(stderr: &'a str, stdout: &'a str) -> Option<&'a str> {
    if !stderr.is_empty() {
        Some(stderr)
    } else if !stdout.is_empty() {
        Some(stdout)
    } else {
        None
    }
}

type Pinned = std::rc::Rc<std::cell::OnceCell<Option<std::ffi::OsString>>>;

thread_local! {
    static PYO3_SCOPE: std::cell::RefCell<Option<Pinned>> = const { std::cell::RefCell::new(None) };
}

pub(crate) struct Pyo3Scope(Option<Pinned>);

impl Drop for Pyo3Scope {
    fn drop(&mut self) {
        PYO3_SCOPE.replace(self.0.take());
    }
}

pub(crate) fn pyo3_scope() -> Pyo3Scope {
    let current = PYO3_SCOPE.with_borrow(Clone::clone).unwrap_or_default();
    Pyo3Scope(PYO3_SCOPE.replace(Some(current)))
}

pub(crate) fn pyo3_python(kind: crate::bridge::Kind) -> Result<Option<std::ffi::OsString>> {
    if kind != crate::bridge::Kind::Pyo3 {
        return Ok(None);
    }
    let scope = PYO3_SCOPE.with_borrow(Clone::clone);
    if let Some(pinned) = scope.as_ref().and_then(|s| s.get()) {
        return Ok(pinned.clone());
    }
    let pinned = pyo3_pin(
        python_override()?,
        std::env::var_os("PYO3_PYTHON").is_some(),
        || {
            let program = python().ok()?;
            crate::process::find_on_path(&program, &std::env::var_os("PATH")?, None)
        },
    );
    if let Some(scope) = scope {
        let _ = scope.set(pinned.clone());
    }
    Ok(pinned)
}

fn pyo3_pin(
    configured: Option<std::ffi::OsString>,
    user_set: bool,
    on_path: impl FnOnce() -> Option<PathBuf>,
) -> Option<std::ffi::OsString> {
    if configured.is_some() || user_set {
        return configured;
    }
    let found = on_path()?;
    if cfg!(windows) && found.extension().is_none() && !found.is_file() {
        return Some(found.with_extension("exe").into_os_string());
    }
    Some(found.into_os_string())
}

/// `driver.py`, written whole before it is put in place: another run starting Python on it at
/// the same time never reads a cut script.
fn driver(crate_dir: &Path) -> Result<PathBuf> {
    let path = crate_dir.join(WORK_DIR).join("driver.py");
    let tmp = RunFile::new(crate_dir, "driver", "py")?;
    std::fs::write(&tmp.0, DRIVER_PY)?;
    std::fs::rename(&tmp.0, &path)?;
    Ok(path)
}

/// A file under `.rust-anything/` that only this run uses, removed when dropped: two runs on
/// one crate never read each other's.
struct RunFile(PathBuf);

impl RunFile {
    fn new(crate_dir: &Path, stem: &str, extension: &str) -> Result<Self> {
        static RUN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let work = crate_dir.join(WORK_DIR);
        std::fs::create_dir_all(&work)?;
        let count = RUN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Ok(Self(work.join(format!(
            "{stem}-{:x}-{count}.{extension}",
            std::process::id()
        ))))
    }
}

impl Drop for RunFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// The unit's source files, written as a JSON list for the driver (a file, not an argument: any path
/// survives, and a large unit cannot outgrow the command line): `record` measures which of their lines
/// the cases ran, and their packages stay importable during `diff`, which gets the list in its settings.
fn source_files(crate_dir: &Path, manifest: &Manifest, stem: &str) -> Result<RunFile> {
    let path = RunFile::new(crate_dir, stem, "json")?;
    std::fs::write(&path.0, serde_json::to_string(&source_paths(manifest))?)?;
    Ok(path)
}

fn source_paths(manifest: &Manifest) -> Vec<String> {
    let files: std::collections::BTreeSet<&str> = manifest
        .exports
        .iter()
        .map(|f| f.file.as_str())
        .chain(manifest.classes.iter().map(|c| c.file.as_str()))
        .collect();
    files
        .into_iter()
        .map(|f| manifest.root.join(f).to_string_lossy().into_owned())
        .collect()
}

/// The folder the wrapper package lives in, and the package name.
pub fn package(crate_dir: &Path, manifest: &Manifest) -> (PathBuf, String) {
    (crate_dir.join("python"), manifest.lib_name())
}

/// A generated Rust batch test cannot link Python's extension ABI directly.
/// Keep the source list alive while it asks the built module to replay errors.
pub(crate) fn batch_error_driver(
    cmd: &mut Command,
    crate_dir: &Path,
    manifest: &Manifest,
) -> Result<impl Drop + use<>> {
    let dir = crate_dir.canonicalize()?;
    let sources = source_files(&dir, manifest, "batch-sources")?;
    cmd.env("RUST_ANYTHING_BATCH_PYTHON", python()?)
        .env("RUST_ANYTHING_BATCH_DRIVER", driver(&dir)?)
        .env("RUST_ANYTHING_BATCH_SOURCES", &sources.0)
        .env("RUST_ANYTHING_BATCH_MODULE", manifest.lib_name());
    crate::pin::apply(cmd, &dir)?;
    crate::enable::original_only(cmd, manifest);
    Ok(sources)
}

pub fn record(
    crate_dir: &Path,
    cases: &[Value],
    sandbox: Option<&Path>,
    reach: Option<&Path>,
) -> Result<PathBuf> {
    let driver = driver(crate_dir)?;
    if reach.is_some() {
        std::fs::write(
            driver.with_file_name(crate::reach::PY_MODULE),
            crate::reach::PY,
        )?;
    }
    let out = crate_dir.join(CASES);
    let pending = crate_dir.join(WORK_DIR).join("recording.jsonl");
    // The lines the cases run in the unit's files, for `recording::python_coverage`.
    let coverage_files = source_files(crate_dir, &Manifest::load(crate_dir)?, "coverage-sources")?;
    let coverage_dir = crate_dir.join(WORK_DIR).join(crate::harness::COVERAGE_DIR);
    crate::harness::record_cases(
        cases,
        &crate_dir.join(WORK_DIR),
        &pending,
        "python",
        sandbox,
        |inputs, part| {
            let mut cmd = Command::new(python()?);
            cmd.arg(&driver)
                .arg("record")
                .arg(inputs)
                .arg(part)
                .env("RUST_ANYTHING_COVERAGE", &coverage_dir)
                .env("RUST_ANYTHING_COVERAGE_FILES", &coverage_files.0)
                .env("PYTHONHASHSEED", "0")
                // Recording must not leave `__pycache__` folders in the source tree.
                .env("PYTHONDONTWRITEBYTECODE", "1");
            match reach {
                Some(copies) => cmd.env(crate::reach::ENV, copies),
                None => cmd.env_remove(crate::reach::ENV),
            };
            crate::pin::apply(&mut cmd, crate_dir)?;
            crate::enable::original_only(&mut cmd, &Manifest::load(crate_dir)?);
            Ok(cmd)
        },
    )?;
    std::fs::rename(&pending, &out).with_context(|| format!("publishing {}", out.display()))?;
    Ok(out)
}

pub fn build(crate_dir: &Path, manifest: &Manifest) -> Result<PathBuf> {
    let target = crate::cache::target_for(crate_dir)?.dir;
    let started = std::time::SystemTime::now();
    let cargo_path = crate_dir.join("Cargo.toml");
    let cargo = std::fs::read_to_string(&cargo_path)
        .with_context(|| format!("reading {}", cargo_path.display()))?
        .parse()
        .context("parsing Cargo.toml")?;
    let mut cmd = Command::new("cargo");
    cmd.args(["build", "--release", "--manifest-path"])
        .arg(&cargo_path)
        .env("CARGO_TARGET_DIR", &target);
    if crate::codegen::has_python_module_feature(&cargo) {
        // A workspace root may set default-members that exclude the root package.
        let name = cargo
            .get("package")
            .and_then(|p| p.get("name"))
            .and_then(|n| n.as_str())
            .context("Cargo.toml: missing package name")?;
        cmd.args([
            "--package",
            name,
            "--features",
            crate::codegen::PYTHON_MODULE,
        ]);
    }
    if let Some(python) = pyo3_python(manifest.kind)? {
        cmd.env("PYO3_PYTHON", python);
    }
    let output = cmd
        .output()
        .map_err(|e| crate::process::spawn_error(&cmd, "cargo build", e))?;
    if !output.status.success() {
        bail!(
            "cargo build failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let lib = manifest.lib_name();
    let release = target.join("release");
    let built = [
        format!("lib{lib}.so"),
        format!("lib{lib}.dylib"),
        format!("{lib}.dll"),
    ]
    .iter()
    .map(|n| release.join(n))
    .find(|p| p.exists())
    .with_context(|| format!("no extension module for `{lib}` in {}", release.display()))?;
    let (dir, name) = package(crate_dir, manifest);
    let package_dir = dir.join(&name);
    std::fs::create_dir_all(&package_dir)?;
    crate::harness::install_dated(
        &built,
        &native_file(crate_dir, manifest),
        crate_dir,
        started,
    )?;
    Ok(package_dir)
}

/// The built extension module inside the Python package.
pub(crate) fn native_file(crate_dir: &Path, manifest: &Manifest) -> PathBuf {
    let (dir, name) = package(crate_dir, manifest);
    dir.join(name).join(if cfg!(windows) {
        "_native.pyd"
    } else {
        "_native.abi3.so"
    })
}

pub fn diff(crate_dir: &Path, manifest: &Manifest, ignore_key_order: bool) -> Result<DiffOutcome> {
    crate::harness::with_recording_text(crate_dir, |text| {
        diff_from(crate_dir, manifest, ignore_key_order, text)
    })
    .map(|(result, _)| result)
}

pub(crate) fn diff_from(
    crate_dir: &Path,
    manifest: &Manifest,
    ignore_key_order: bool,
    text: Option<&str>,
) -> Result<DiffOutcome> {
    let Some(text) = text else {
        bail!(
            "no {CASES} in {} (run `rust-anything record` first)",
            crate_dir.display()
        );
    };
    let native = native_file(crate_dir, manifest);
    if !native.exists() {
        let dir = native.parent().unwrap_or(crate_dir);
        bail!(
            "no built library in {} (run `rust-anything build {}` first)",
            dir.display(),
            crate::app::cli_path(crate_dir)
        );
    }
    let driver = driver(crate_dir)?;
    let (dir, name) = package(crate_dir, manifest);
    let out = crate::harness::fresh_result(crate_dir, "diff")?;
    let key = crate::harness::result_key();
    let input = crate::harness::driver_input(
        serde_json::json!({
            "result_key": key,
            "out_path": crate::harness::utf8(&out)?,
            "package_dir": crate::harness::utf8(&dir)?,
            "name": name,
            "key_order": if ignore_key_order { "sort" } else { "keep" },
            "sources": source_paths(manifest),
            "error_text": crate::harness::error_text(crate_dir),
        }),
        text,
    );
    let mut cmd = Command::new(python()?);
    cmd.arg(&driver)
        .arg("diff")
        .env("PYTHONHASHSEED", "0")
        // Recording must not leave `__pycache__` folders in the source tree.
        .env("PYTHONDONTWRITEBYTECODE", "1");
    crate::pin::apply(&mut cmd, crate_dir)?;
    crate::enable::original_only(&mut cmd, &Manifest::load(crate_dir)?);
    let output =
        crate::harness::watched_with_input(&mut cmd, &crate_dir.join(WORK_DIR), input, text);
    crate::harness::read_sealed_result(crate_dir, &out, "python", &key, output)
}

pub fn bench(crate_dir: &Path, manifest: &Manifest, min_ms: u64) -> Result<Vec<BenchRow>> {
    let cases = crate_dir.join(CASES);
    if !cases.exists() {
        bail!(
            "no {CASES} in {} (run `rust-anything record` first)",
            crate_dir.display()
        );
    }
    let native = native_file(crate_dir, manifest);
    if !native.exists() {
        let dir = native.parent().unwrap_or(crate_dir);
        bail!(
            "no built library in {} (run `rust-anything build {}` first)",
            dir.display(),
            crate::app::cli_path(crate_dir)
        );
    }
    let driver = driver(crate_dir)?;
    let (dir, name) = package(crate_dir, manifest);
    let modules: serde_json::Map<String, Value> = manifest
        .exports
        .iter()
        .map(|f| {
            (
                f.name.clone(),
                Value::String(manifest.root.join(&f.file).to_string_lossy().into_owned()),
            )
        })
        .chain(manifest.classes.iter().map(|c| {
            (
                c.name.clone(),
                Value::String(manifest.root.join(&c.file).to_string_lossy().into_owned()),
            )
        }))
        .collect();
    let out = RunFile(crate::harness::fresh_result(crate_dir, "bench")?);
    let key = crate::harness::result_key();
    let input = crate::harness::driver_input(
        serde_json::json!({
            "result_key": key,
            "out_path": crate::harness::utf8(&out.0)?,
            "package_dir": crate::harness::utf8(&dir)?,
            "name": name,
            "sources": modules,
            "min_ms": min_ms,
        }),
        &std::fs::read_to_string(&cases).with_context(|| format!("reading {}", cases.display()))?,
    );
    let mut cmd = Command::new(python()?);
    crate::enable::original_only(&mut cmd, manifest);
    cmd.arg(&driver)
        .arg("bench")
        .env("PYTHONHASHSEED", "0")
        // Recording must not leave `__pycache__` folders in the source tree.
        .env("PYTHONDONTWRITEBYTECODE", "1");
    let rows = crate::harness::run_bench_driver(&mut cmd, "python", input, &key, &out.0)?;
    Ok(serde_json::from_str(&rows)?)
}

/// record / diff / bench for Python. Cases and markers match the Node scripts.
pub const DRIVER_PY: &str = r#"
import contextlib
import dataclasses
import enum
import hashlib
import importlib
import io
import inspect
import json
import math
import os
import pathlib
import sys
import time

BIG = 2 ** 53

# The keys `enc` writes as markers, and the object shapes the driver accepts. A dict that reads
# like one of them is written under `{"$object": ...}`, so `dec` and the bridge do not take it for
# the value the marker stands for (a MongoDB `{"$set": {...}}` update is not a set).
MARKERS = frozenset((
    "$bytes", "$codepoints", "$complex", "$cycle", "$date", "$datetime", "$decimal", "$dict",
    "$float", "$fraction", "$int", "$num", "$numpy", "$object", "$path", "$range", "$repr", "$set",
    "$time", "$timedelta", "$tuple", "$undefined", "$utf16", "$uuid",
))
MARKER_PAIRS = (frozenset(("$object", "attrs")), frozenset(("$repr", "text")))


def marker_shaped(keys):
    return (len(keys) == 1 and keys[0] in MARKERS) or frozenset(keys) in MARKER_PAIRS


def object_descriptor(v, qualify):
    # Module identity belongs inside the existing object marker only.
    # A dict whose only key is "$module" is always an ordinary value.
    cls = type(v)
    return {"$module": cls.__module__, "name": cls.__name__} if qualify else cls.__name__


def enc(v, stack=(), qualify=False, values=False):
    if v is None or isinstance(v, bool):
        return v
    # A member of an IntEnum, IntFlag or StrEnum equals its value but is not it: a caller reads its
    # name and repr, so it is kept as an object, as a member of a plain Enum is, past every shortcut
    # for a value or container type (str, int, float, path, list, tuple, set, bytes, dict). `values`
    # is for arguments that go back to the original, which takes the value.
    member = not values and isinstance(v, enum.Enum)
    if isinstance(v, str) and not member:
        return enc_str(v)
    if isinstance(v, int) and not member:
        return v if -BIG <= v <= BIG else {"$int": str(v)}
    if isinstance(v, float) and not member:
        if math.isnan(v):
            return {"$num": "NaN"}
        if math.isinf(v):
            return {"$num": "Infinity" if v > 0 else "-Infinity"}
        if v == 0 and math.copysign(1, v) < 0:
            return {"$num": "-0"}
        # 1.0 and 1 are different Python values: keep floats distinguishable. Through float.__repr__:
        # a subclass (numpy.float64 under NumPy 2) has its own repr, "np.float64(0.0)", and float()
        # would call its __float__.
        return {"$float": float.__repr__(v)} if v.is_integer() else v
    if isinstance(v, os.PathLike) and not member:
        # A path is its text: two different paths must not record as the same value. A name the
        # file system could not decode holds surrogates, which the UTF-8 cases file cannot store:
        # that one is recorded by its bytes.
        text = os.fsdecode(v)
        try:
            text.encode("utf-8")
        except UnicodeEncodeError:
            return {"$path": {"$bytes": list(os.fsencode(v))}}
        return {"$path": text}
    if any(v is s for s in stack):
        return {"$cycle": True}
    stack = stack + (v,)
    if isinstance(v, list) and not member:
        return [enc(x, stack, qualify, values) for x in v]
    if isinstance(v, tuple) and not member:
        return {"$tuple": [enc(x, stack, qualify, values) for x in v]}
    if isinstance(v, (set, frozenset)) and not member:
        return {"$set": sorted((enc(x, stack, qualify, values) for x in v), key=json.dumps)}
    if isinstance(v, (bytes, bytearray, memoryview)) and not member:
        return {"$bytes": list(bytes(v))}
    if isinstance(v, dict) and not member:
        keys = [enc(k, stack, qualify, values) for k in v]
        if all(isinstance(k, str) for k in keys):
            plain = {k: enc(x, stack, qualify, values) for k, x in zip(keys, v.values())}
            return {"$object": plain} if marker_shaped(keys) else plain
        return {"$dict": [[k, enc(x, stack, qualify, values)] for k, x in zip(keys, v.values())]}
    # A member that is also a standard value (a `Decimal` enum) stays a member too.
    by_value = None if member else standard_value(v, stack)
    if by_value is not None:
        return by_value
    if not isinstance(v, type) and dataclasses.is_dataclass(v):
        return {"$object": object_descriptor(v, qualify), "attrs": enc(instance_fields(v), stack, qualify, values)}
    if hasattr(v, "__dict__"):
        return {"$object": object_descriptor(v, qualify), "attrs": enc(vars(v), stack, qualify, values)}
    # Anything else by its `repr`, unless that holds an address (it would differ on every run).
    try:
        text = repr(v)
    except Exception:  # noqa: BLE001
        return {"$repr": type(v).__name__}
    return {"$repr": type(v).__name__} if " at 0x" in text else {"$repr": type(v).__name__, "text": text}


def enc_str(v):
    try:
        v.encode("utf-8")
    except UnicodeEncodeError:
        raw = v.encode("utf-16-le", "surrogatepass")
        if raw.decode("utf-16-le", "surrogatepass") != v:
            # A high then a low surrogate code point: their units read back as one character, so
            # "\udc00\ud800\udc00" and "\udc00\U00010000" would record alike.
            return {"$codepoints": [ord(c) for c in v]}
        return {"$utf16": [int.from_bytes(raw[i:i + 2], "little") for i in range(0, len(raw), 2)]}
    return v


def well_formed_text(v):
    # As JS's `toWellFormed`: join surrogate pairs and replace each lone surrogate with U+FFFD.
    return v.encode("utf-16", "surrogatepass").decode("utf-16", "replace")


def standard_value(v, stack):
    """Values of the standard library and NumPy that have no `__dict__`, recorded by value: two
    different `Decimal`s, dates or arrays must not record as the same thing."""
    import datetime
    import decimal
    import fractions
    import uuid
    if isinstance(v, datetime.datetime):
        return {"$datetime": v.isoformat()}
    if isinstance(v, datetime.date):
        return {"$date": v.isoformat()}
    if isinstance(v, datetime.time):
        return {"$time": v.isoformat()}
    if isinstance(v, datetime.timedelta):
        return {"$timedelta": [v.days, v.seconds, v.microseconds]}
    if isinstance(v, decimal.Decimal):
        return {"$decimal": str(v)}
    if isinstance(v, fractions.Fraction):
        return {"$fraction": [str(v.numerator), str(v.denominator)]}
    if isinstance(v, uuid.UUID):
        return {"$uuid": str(v)}
    if isinstance(v, complex):
        return {"$complex": [enc(v.real, stack), enc(v.imag, stack)]}
    if isinstance(v, range):
        return {"$range": [str(v.start), str(v.stop), str(v.step)]}
    if type(v).__module__ == "numpy" and hasattr(v, "tolist"):
        return {"$numpy": {"dtype": str(getattr(v, "dtype", "")), "shape": list(getattr(v, "shape", ())), "values": enc(v.tolist(), stack)}}
    return None


def instance_fields(instance):
    """Include inherited and private slots, preserving existing dictionary entries."""
    try:
        fields = dict(object.__getattribute__(instance, "__dict__"))
    except AttributeError:
        fields = {}
    for klass in type(instance).__mro__:
        own = klass.__dict__
        slots = own.get("__slots__", ())
        for name in (slots,) if isinstance(slots, str) else slots:
            prefix = klass.__name__.lstrip("_")
            if name.startswith("__") and not name.endswith("__") and prefix:
                name = f"_{prefix}{name}"
            slot = own.get(name)
            if name in fields or not inspect.ismemberdescriptor(slot):
                continue
            try:
                fields[name] = slot.__get__(instance, klass)
            except AttributeError:
                pass
    return fields


# Set only in the isolated native diff process. Never substitute stand-ins
# while recording the original or calling it in a benchmark.
NATIVE_REPLAY = False


class SnapshotError(Exception):
    """The recording cannot represent an argument. Never count this as a user exception."""


def check_membership(members, count, instances):
    # Only called if the live container collapsed keys. An isolated carrier
    # has no way to reproduce the original class's equality or hash rules.
    def captured(key):
        if isinstance(key, list):
            return any(captured(v) for v in key)
        if isinstance(key, dict):
            return id(key) in instances or any(captured(v) for v in key.values())
        return False

    # Keys without a snapshot still deduplicate on replay. Each isolated
    # dataclass instead has its own identity. Compare the expected size
    # without constructing or hashing those user objects a second time.
    ordinary = [key for raw, key in members if not captured(raw)]
    carriers = len(members) - len(ordinary)
    if carriers and carriers + len(set(ordinary)) != count:
        raise SnapshotError("cannot replay collapsed Python dataclass keys or set elements; "
                            "supply the final distinct keys and values in --inputs")


def dec(v, hashable=False, initialized=False, instances=None, snapshot_field=False):
    def child(value, key=False):
        return dec(value, key, initialized, instances, snapshot_field)

    if isinstance(v, list):
        return [child(x) for x in v]
    if not isinstance(v, dict):
        return v
    # A repr, array summary or cycle marker does not carry enough
    # information to rebuild its object graph. Passing a dict to PyO3
    # here would fabricate a successful input the live call never saw.
    if snapshot_field and (set(v) in ({"$repr"}, {"$repr", "text"}, {"$numpy"}, {"$cycle"})):
        raise SnapshotError("cannot replay a lossy Python attribute snapshot")
    if len(v) == 1:
        (key, inner), = v.items()
        if key == "$undefined":
            return None
        if key == "$num":
            return {"NaN": math.nan, "Infinity": math.inf, "-Infinity": -math.inf, "-0": -0.0}[inner]
        if key == "$float":
            return float(inner)
        if key == "$int":
            return int(inner)
        # These are output markers written by enc, not additional input
        # syntax. Only recover them inside an initialized instance. A live
        # PyO3 call must see the same value, even when conversion fails.
        if snapshot_field:
            if key == "$decimal":
                import decimal
                return decimal.Decimal(inner)
            if key in ("$date", "$datetime", "$time", "$timedelta"):
                import datetime
                if key == "$timedelta":
                    return datetime.timedelta(*inner)
                return getattr(datetime, key[1:]).fromisoformat(inner)
            if key == "$fraction":
                import fractions
                return fractions.Fraction(*map(int, inner))
            if key == "$uuid":
                import uuid
                return uuid.UUID(inner)
            if key == "$complex":
                return complex(*map(child, inner))
            if key == "$range":
                return range(*map(int, inner))
        if key == "$tuple":
            return tuple(child(x, hashable) for x in inner)
        if key in ("$set", "$dict"):
            members = [] if instances is not None else None

            def member(raw):
                item = child(raw, True)
                if members is not None:
                    members.append((raw, item))
                return item

            if key == "$dict":
                values = {member(k): child(x) for k, x in inner}
            else:
                items = (member(x) for x in inner)
                values = frozenset(items) if hashable else set(items)
            if instances and len(values) != len(inner):
                check_membership(members, len(values), instances)
            return values
        if key == "$bytes":
            return bytes(inner)
        if key == "$path":
            if isinstance(inner, dict):
                return pathlib.Path(os.fsdecode(bytes(inner["$bytes"])))
            return pathlib.Path(inner)
        if key == "$object" and isinstance(inner, dict):
            return {k: child(x) for k, x in inner.items()}
        if key == "$utf16" and isinstance(inner, list) and all(isinstance(u, int) and not isinstance(u, bool) and 0 <= u <= 0xFFFF for u in inner):
            return b"".join(u.to_bytes(2, "little") for u in inner).decode("utf-16-le", "surrogatepass")
        if key == "$codepoints" and isinstance(inner, list) and all(isinstance(c, int) and not isinstance(c, bool) and 0 <= c <= 0x10FFFF for c in inner):
            return "".join(chr(c) for c in inner)
    if set(v) == {"$object", "attrs"} and isinstance(v["attrs"], dict):
        # Only this two-key shape was reserved in older recordings. A third
        # key, even "$module", belongs to a literal dictionary.
        name, module = v["$object"], None
        if (isinstance(name, dict) and set(name) == {"$module", "name"}
                and isinstance(name["$module"], str)):
            name, module = name["name"], name["$module"]
        if not isinstance(name, str):
            return {k: child(x) for k, x in v.items()}
        # A saved instance has already run defaults and __post_init__.
        # Never run user initialization twice, even with the module loaded.
        cls = None if initialized and module is not None else dataclass_named(name, module)
        if cls is not None:
            hashed = set()
            hash_owner = next(owner for owner in cls.__mro__ if "__hash__" in owner.__dict__)
            params = getattr(hash_owner, "__dataclass_params__", None)
            generated_hash = (
                hash_owner is not object
                and hash_owner.__dict__["__hash__"] is not None
                and params is not None
                and (params.unsafe_hash or params.eq and params.frozen)
            )
            if hashable and generated_hash:
                # A frozen eq dataclass with a custom __hash__ is indistinguishable here.
                hashed = {
                    field.name
                    for field in dataclasses.fields(hash_owner)
                    if field.hash is True or field.hash is None and field.compare
                }
            attrs = {k: child(x, k in hashed) for k, x in v["attrs"].items()}
            # The generated signature includes InitVar parameters, unlike fields().
            init_fields = set(inspect.signature(cls).parameters)
            instance = cls(**{k: value for k, value in attrs.items() if k in init_fields})
            for k, value in attrs.items():
                if k not in init_fields:
                    object.__setattr__(instance, k, value)
            if instances is not None and module is not None:
                instances[id(v)] = instance
            return instance
        if (initialized or NATIVE_REPLAY) and module is not None:
            # The original package may be absent. Pass a plain instance so
            # PyO3 reads the same class name and fields it sees in a live
            # call. A dict here would be escaped as a literal marker.
            carrier = type(name, (), {"__module__": module})
            instance = object.__new__(carrier)
            if initialized:
                # enc escaped a marker-shaped attribute dictionary as a
                # whole. Decode that layer exactly once, including literals.
                attrs = dec(v["attrs"], initialized=True, snapshot_field=True)
            else:
                attrs = {k: child(x) for k, x in v["attrs"].items()}
            vars(instance).update(attrs)
            return instance
        # An unresolved marker stays a dictionary. Snapshotting it as such
        # lets validation reject it rather than certify an uninitialized class.
        unresolved = {**v, "attrs": {k: child(x) for k, x in v["attrs"].items()}}
        if instances is not None and module is not None:
            instances[id(v)] = unresolved
        return unresolved
    return {k: child(x) for k, x in v.items()}


def dataclass_named(name, module_name=None):
    """A dataclass the loaded modules define, for building a recorded `$object` argument."""
    if module_name is not None:
        # Never import code on the authority of a recording or substitute
        # an unrelated class when the selected module isn't loaded.
        module = sys.modules.get(module_name)
        cls = vars(module).get(name) if module is not None else None
        return cls if isinstance(cls, type) and dataclasses.is_dataclass(cls) else None
    # Older recordings carry only the class name.
    for module in list(sys.modules.values()):
        cls = getattr(module, name, None)
        if isinstance(cls, type) and dataclasses.is_dataclass(cls):
            return cls
    return None


PIN_CASE = None


def pin_clock():
    """With RUST_ANYTHING_NOW_MS set: a fixed clock and mulberry32 behind `random`, restarted
    from RUST_ANYTHING_SEED by PIN_CASE before each case (see rust-anything's `pinned.rs`)."""
    global PIN_CASE
    now = os.environ.get("RUST_ANYTHING_NOW_MS")
    if now is None:
        return
    import datetime as dt
    import random as rnd
    now_ms = int(now)
    seconds = now_ms / 1000
    seed = int(os.environ.get("RUST_ANYTHING_SEED", "0")) & 0xFFFFFFFF
    time.time = lambda: seconds
    time.time_ns = lambda: now_ms * 1_000_000
    base_datetime, base_date = dt.datetime, dt.date

    def pinned_type(base, methods):
        class Meta(type):
            def __instancecheck__(cls, obj):
                return isinstance(obj, base)

            def __subclasscheck__(cls, sub):
                return issubclass(sub, base)

        pinned = Meta(base.__name__, (base,), {k: classmethod(f) for k, f in methods.items()})
        pinned.__module__ = base.__module__
        return pinned

    dt.datetime = pinned_type(base_datetime, {
        "now": lambda cls, tz=None: base_datetime.fromtimestamp(seconds, tz),
        "utcnow": lambda cls: base_datetime.fromtimestamp(seconds, dt.timezone.utc).replace(tzinfo=None),
        "today": lambda cls: base_datetime.fromtimestamp(seconds),
    })
    dt.date = pinned_type(base_date, {"today": lambda cls: base_date.fromtimestamp(seconds)})
    state = [seed]

    def next_u32():
        s = (state[0] + 0x6D2B79F5) & 0xFFFFFFFF
        state[0] = s
        t = ((s ^ (s >> 15)) * (s | 1)) & 0xFFFFFFFF
        t ^= (t + ((t ^ (t >> 7)) * (t | 61))) & 0xFFFFFFFF
        return t ^ (t >> 14)

    class Pinned(rnd.Random):
        def seed(self, *args, **kwargs):
            self.gauss_next = None

        def random(self):
            return next_u32() / 4294967296

        def getrandbits(self, k):
            if k < 0:
                raise ValueError("number of bits must be non-negative")
            out, shift = 0, 0
            while k > 0:
                r = next_u32()
                if k < 32:
                    r >>= 32 - k
                out |= r << shift
                shift += 32
                k -= 32
            return out

    inst = Pinned()
    for name in rnd.__all__:
        if not isinstance(getattr(rnd, name, None), type) and callable(getattr(inst, name, None)):
            setattr(rnd, name, getattr(inst, name))

    def pin_case(index):
        state[0] = seed
        inst.gauss_next = None
        os.environ["RUST_ANYTHING_CASE"] = str(index)

    PIN_CASE = pin_case


def canon(v, sort):
    return json.dumps(v, sort_keys=sort, ensure_ascii=False)


def import_root(path):
    """The folder a source file is imported from, with its package context, and its module name."""
    path = os.path.abspath(path)
    directory, filename = os.path.split(path)
    parts = [os.path.splitext(filename)[0]]
    while os.path.exists(os.path.join(directory, "__init__.py")):
        directory, package = os.path.split(directory)
        parts.insert(0, package)
    if parts[-1] == "__init__":
        parts.pop()
    return directory, ".".join(parts)


def load(path):
    """Imports a source file with its package context, so relative imports work."""
    directory, module = import_root(path)
    if directory not in sys.path:
        sys.path.insert(0, directory)
    return importlib.import_module(module)


def error_text(e):
    """The recorded error: a string for an exception raised with just its message (the usual
    case), an object when the message holds a lone surrogate or the constructor got more than
    the message. The object keeps the class's `args`, so a port can raise the same
    `ValueError("negative", -2)` and `diff` can see a dropped argument."""
    message = str(e)
    encoded = enc_str(message)
    cls = type(e)
    kind = cls.__name__ if cls.__module__ == "builtins" else f"{cls.__module__}.{cls.__name__}"
    args = getattr(e, "args", ())

    def implied(value):
        # A plain message reconstructs one string. Keep ValueError(2)
        # distinct from ValueError("2") even when the text is identical.
        # Only the builtin KeyError wrapper parses its key from repr.
        if cls is not KeyError:
            return isinstance(value, str) and value == message
        try:
            return repr(value) == message
        except Exception:  # noqa: BLE001
            return False

    try:
        extra = bool(args) and (len(args) > 1 or not implied(args[0]))
    except TypeError:  # noqa: BLE001
        extra = False
    if extra:
        details = {"type": kind, "message": encoded, "args": enc(list(args))}
        if isinstance(e, OSError):
            # OSError strips the paths from args, but renders them in str(e).
            for key in ("filename", "filename2", "winerror"):
                value = getattr(e, key, None)
                if value is not None:
                    details[key] = enc(value)
        return {"$error": details}
    if isinstance(encoded, dict):
        return {"$error": {"type": kind, "message": encoded}}
    return f"{kind}: {message}"


def required_count(fn):
    """How many leading positional parameters of `fn` have no default."""
    try:
        params = inspect.signature(fn).parameters.values()
    except (TypeError, ValueError):
        return 0
    count = 0
    for p in params:
        if p.kind not in (p.POSITIONAL_ONLY, p.POSITIONAL_OR_KEYWORD) or p.default is not p.empty:
            break
        count += 1
    return count


def call_args(args, fn=None, initialized=False, instances=None):
    """Trailing `undefined` arguments are omitted, so Python defaults apply. A parameter of `fn`
    without a default always gets its argument: `undefined` there is `None`, as in
    `def find(start, stop: Path | None)`, which cannot be called without `stop`."""
    args = list(args)
    keep = required_count(fn) if fn is not None else 0
    while len(args) > keep and args[-1] == {"$undefined": True}:
        args.pop()
    return [dec(a, initialized=initialized, instances=instances) for a in args]


def binding_name(name):
    """The name the Rust bindings give a parameter: `bridge::snake_case`, without `r#`."""
    out = []
    for i, ch in enumerate(name):
        if ch.isupper():
            prev = name[i - 1] if i else ""
            nxt = name[i + 1:i + 2]
            if prev and (prev.islower() or "0" <= prev <= "9") or (prev.isupper() and nxt.islower()):
                out.append("_")
            out.append(ch.lower())
        else:
            out.append(ch if ch.isalnum() else "_")
    return "".join(out)


def initialized_values(raw, instances):
    """Replace only slots dec actually interpreted as qualified instances.

    The raw JSON tree stays live during decoding. Its object identities let
    us preserve even escaped dictionaries, set order and non-string keys
    without guessing how the decoded container corresponds to its input.
    """
    if isinstance(raw, list):
        return [initialized_values(v, instances) for v in raw]
    if isinstance(raw, dict):
        if id(raw) in instances:
            # The snapshot goes back into the original, which takes an enum member's value.
            return enc(instances[id(raw)], qualify=True, values=True)
        return {k: initialized_values(v, instances) for k, v in raw.items()}
    return raw


def positional(raw, fn, key, replay, capture):
    """Keep the scenario intact. Freeze initialized fields before the function can mutate them."""
    instances = {} if capture is not None else None
    args = call_args(replay.get(key, raw), fn, key in replay, instances)
    if instances:
        capture[key] = initialized_values(raw, instances)
    return args


def case_kwargs(c, replay, capture=None):
    raw = c.get("kwargs", {})
    instances = {} if capture is not None else None
    kwargs = {k: dec(v, initialized="kwargs" in replay, instances=instances)
              for k, v in replay.get("kwargs", raw).items()}
    if instances:
        capture["kwargs"] = initialized_values(raw, instances)
    return kwargs


def call_kwargs(kwargs, rename):
    return {rename(k): v for k, v in kwargs.items()} if rename else kwargs


def shown_args(c):
    """A case's arguments as mismatches show them: keyword arguments appended, as Ruby does."""
    if c.get("class"):
        return [c.get("ctor"), c.get("calls")]
    return c["args"] + [c["kwargs"]] if c.get("kwargs") else c["args"]


def fields_of(instance, ignore=()):
    try:
        fields = instance_fields(instance)
        for name in ignore:
            fields.pop(name, None)
        text = json.dumps(enc(fields), ensure_ascii=False)
        if len(text) <= 20000:
            return json.loads(text)
        import hashlib
        return {"$sha256": hashlib.sha256(text.encode("utf-8", "surrogatepass")).hexdigest()}
    except Exception:  # noqa: BLE001
        return None


class Capture(io.StringIO):
    """One call's standard output, and how it was written: an empty write leaves no text, so
    only counting writes tells it from a call that never wrote (`writes`), and an empty write
    made beside printed text from one that printed alone (`empty`)."""

    writes = 0
    empty = 0

    def write(self, text):
        self.writes += 1
        if not text:
            self.empty += 1
        return super().write(text)


def run_case(mod, c, rename=None, capture=None):
    # Only the native side consumes snapshots. Re-record the original
    # from the raw scenario even if the input is a previous cases file.
    replay = c.get("python_initialized", {}) if rename else {}
    if c.get("class"):
        cls = getattr(mod, c["class"])
        results = []
        snapshot = c.get("snapshot")
        state = {}
        try:
            instance = cls(*positional(c["ctor"], cls, "ctor", replay, capture))
            results.append({"ok": True})
        except (KeyboardInterrupt, SystemExit, SnapshotError):
            raise
        except BaseException as e:  # noqa: BLE001
            results.append({"error": error_text(e)})
            return {"results": results}
        calls = {} if capture is not None else None
        for i, call in enumerate(c["calls"]):
            if snapshot == i:
                state["state"] = fields_of(instance, c.get("ignore", ()))
            try:
                method = getattr(instance, call["method"])
                args = positional(call["args"], method, str(i), replay.get("calls", {}), calls)
                results.append({"ok": enc(method(*args))})
            except (KeyboardInterrupt, SystemExit, SnapshotError):
                raise
            except BaseException as e:  # noqa: BLE001
                results.append({"error": error_text(e)})
        if calls:
            capture["calls"] = calls
        if snapshot == len(c["calls"]):
            state["state"] = fields_of(instance, c.get("ignore", ()))
        return {"results": results, **state}
    args = before = buffer = None
    try:
        kwargs = case_kwargs(c, replay, capture)
        fn = getattr(mod, c["fn"])
        args = positional(c["args"], fn, "args", replay, capture)
        before = argument_state(args, kwargs)
        buffer = Capture()
        with contextlib.redirect_stdout(buffer):
            result = {"ok": enc(fn(*args, **call_kwargs(kwargs, rename)))}
    except (KeyboardInterrupt, SystemExit, SnapshotError):
        raise
    except BaseException as e:  # noqa: BLE001
        result = {"error": error_text(e)}
    if args is not None:
        result["before"] = before
        result["fx"], result["now"] = post_state(args, kwargs, before, buffer)
    return result


def argument_state(args, kwargs):
    return {"args_after": [enc(a) for a in args], "kwargs_after": {k: enc(v) for k, v in kwargs.items()}}


def post_state(args, kwargs, before, buffer):
    """What changed or was printed, plus the arguments after the call for comparison and diagnostics."""
    now = argument_state(args, kwargs)
    # The encoding distinguishes True from 1 and retains dictionary insertion order.
    fx = {key: value for key, value in now.items() if canon(value, False) != canon(before[key], False)}
    printed = well_formed_text(buffer.getvalue()) if buffer is not None else ""
    # A call that wrote only "" keeps an empty `stdout`, and any empty write is kept beside
    # the text as `stdout_empty`: a port's `stdout: &mut String` holds the text alone, so
    # `diff` names the write instead of passing it in silence.
    if printed or (buffer is not None and buffer.writes):
        fx["stdout"] = printed
    if buffer is not None and buffer.empty:
        fx["stdout_empty"] = True
    return fx, now


def code_lines(path):
    """The lines of `path` that hold code, from its code objects (`co_lines`) rather than its text,
    so blank lines and comments do not count. A docstring is left out too: a module's or a class's
    compiles to an assignment to `__doc__`, which runs on import, but it is text, not code (a line
    where another statement starts is kept). The `__annotate__` functions Python 3.14
    compiles for annotations are left out: they run only when something reads the annotations, so
    a bare class annotation or a parameter line of a signature would otherwise never be reached."""
    import ast
    import types

    try:
        with open(path, "rb") as f:
            source = f.read()
        code = compile(source, path, "exec", dont_inherit=True)
        tree = ast.parse(source, path)
    except (OSError, SyntaxError, ValueError):
        return None
    docs = set()
    for node in ast.walk(tree):
        body = getattr(node, "body", None)
        if (
            isinstance(node, (ast.Module, ast.ClassDef, ast.FunctionDef, ast.AsyncFunctionDef))
            and body
            and isinstance(body[0], ast.Expr)
            and isinstance(body[0].value, ast.Constant)
            and isinstance(body[0].value.value, str)
        ):
            docs.add(body[0])
    starts = {n.lineno for n in ast.walk(tree) if isinstance(n, ast.stmt) and n not in docs}
    doc_lines = {n for d in docs for n in range(d.lineno, d.end_lineno + 1)} - starts
    lines, todo = set(), [code]
    while todo:
        c = todo.pop()
        if c.co_name == "__annotate__":
            continue
        if hasattr(c, "co_lines"):
            lines.update(n for _, _, n in c.co_lines() if n is not None and n > 0)
        else:  # before 3.10
            import dis

            lines.update(n for _, n in dis.findlinestarts(c) if n is not None and n > 0)
        todo.extend(k for k in c.co_consts if isinstance(k, types.CodeType))
    return lines - doc_lines


def coverage_start():
    """Notes the lines the cases run in the unit's files (`RUST_ANYTHING_COVERAGE_FILES`), with
    the standard library only: `sys.monitoring` from 3.12, `sys.settrace` before. Each line is
    noted once (on 3.12+ its event is then turned off, so a long recording does not slow down).
    Returns a function that writes the report to `RUST_ANYTHING_COVERAGE` when a line was reached
    since the last write: `record` calls it after each case, so a driver killed on a case that
    timed out keeps what the cases before it reached. Under `--sandbox` that folder is read-only,
    as it is for Node's V8 coverage, and no report is written."""
    out_dir = os.environ.get("RUST_ANYTHING_COVERAGE")
    files_path = os.environ.get("RUST_ANYTHING_COVERAGE_FILES")
    if not out_dir or not files_path:
        return None
    import atexit

    files = {os.path.realpath(f) for f in json.load(open(files_path, encoding="utf-8"))}
    hit = {f: set() for f in files}
    names = {}

    def watched(filename):
        if filename not in names:
            real = os.path.realpath(filename) if filename and filename[0] != "<" else None
            names[filename] = real if real in files else None
        return names[filename]

    monitoring = getattr(sys, "monitoring", None)
    if monitoring is not None:
        free = [t for t in range(6) if monitoring.get_tool(t) is None]
        if not free:
            return None
        tool = monitoring.COVERAGE_ID if monitoring.COVERAGE_ID in free else free[0]
        monitoring.use_tool_id(tool, "rust-anything")

        def line(code, number):
            f = watched(code.co_filename)
            if f is not None:
                hit[f].add(number)
            return monitoring.DISABLE

        monitoring.register_callback(tool, monitoring.events.LINE, line)
        monitoring.set_events(tool, monitoring.events.LINE)
    else:
        import threading

        def calls(frame, event, arg):
            f = watched(frame.f_code.co_filename)
            if f is None:
                return None

            def lines(frame, event, arg):
                if event == "line":
                    hit[f].add(frame.f_lineno)
                return lines

            return lines

        sys.settrace(calls)
        threading.settrace(calls)

    known = {}
    saved = [-1]

    def save():
        count = sum(len(h) for h in hit.values())
        if count == saved[0]:
            return
        report = {}
        for f in sorted(files):
            if f not in known:
                known[f] = code_lines(f)
            lines = known[f]
            if lines is not None:
                report[f] = {"lines": sorted(lines), "reached": sorted(hit[f] & lines)}
        path = os.path.join(out_dir, "python-%d.json" % os.getpid())
        try:
            os.makedirs(out_dir, exist_ok=True)
            with open(path + ".tmp", "w", encoding="utf-8") as out:
                json.dump(report, out)
            os.replace(path + ".tmp", path)
        except OSError:
            return
        saved[0] = count

    atexit.register(save)
    return save


def record(inputs_path, out_path):
    save_coverage = coverage_start()
    reach = None
    if os.environ.get("RUST_ANYTHING_REACH"):
        reach = importlib.import_module("rust_anything_reach").start(os.environ["RUST_ANYTHING_REACH"])
    cases = json.load(open(inputs_path, encoding="utf-8"))
    modules = {}
    progress = os.environ.get("RUST_ANYTHING_PROGRESS")
    limit = int(os.environ.get("RUST_ANYTHING_CASE_MAX_BYTES") or 0)
    with open(out_path, "w", encoding="utf-8") as out:
        for index, c in enumerate(cases):
            if progress:
                with open(progress, "a", encoding="utf-8") as p:
                    p.write("%d\n" % index)
            if c["module"] not in modules:
                modules[c["module"]] = load(c["module"])
            if PIN_CASE:
                PIN_CASE(index)
            initialized = {}
            result = run_case(modules[c["module"]], c, capture=initialized)
            if initialized:
                result["python_initialized"] = initialized
            line = {k: c[k] for k in ("fn", "class", "ctor", "calls", "args", "kwargs") if k in c}
            fx = result.pop("fx", None)
            result.pop("before", None)
            result.pop("now", None)
            line.update(result)
            if fx is not None:
                # `post`: this line holds what the call changed and printed, so the port is
                # compared on both.
                line["post"] = True
                line.update(fx)
            if reach:
                line["reach"] = reach()
            text = json.dumps(line, ensure_ascii=False) + "\n"
            # A line holds at least one byte per character, so a long one is not encoded again.
            if limit and progress and (len(text) > limit or len(text.encode("utf-8", "surrogatepass")) > limit):
                with open(progress, "a", encoding="utf-8") as p:
                    p.write("%d too-large\n" % index)
                if save_coverage:
                    save_coverage()
                # The call ran, and what it changed in the module stays. End here: `record` starts
                # a new driver that runs again only the inputs it recorded, as after a timeout.
                os._exit(1)
            out.write(text)
            out.flush()
            if save_coverage:
                save_coverage()


def native(package_dir, name):
    sys.path.insert(0, package_dir)
    return importlib.import_module(name)


def batch_errors():
    # One interpreter per batch test. Do not let imports or __str__ write to
    # the response channel. As in diff, the unit may live under a src/ root.
    stream = sys.stdout.buffer
    with contextlib.redirect_stdout(sys.stderr):
        name = os.environ["RUST_ANYTHING_BATCH_MODULE"]
        mod = native(os.path.abspath("python"), name + "._native")
        with open(os.environ["RUST_ANYTHING_BATCH_SOURCES"], encoding="utf-8") as f:
            for source in json.load(f):
                directory = import_root(source)[0]
                if directory not in sys.path:
                    sys.path.insert(0, directory)
        replay = getattr(mod, "_replay_error", None)
        if not callable(replay):
            raise SystemExit("Python batch error replay unavailable. Run rust-anything refresh and rebuild.")
        stream.write(b"ready\n")
        stream.flush()
        for line in sys.stdin.buffer:
            error = replay(json.loads(line))
            stream.write(json.dumps(error_text(error)).encode("ascii") + b"\n")
            stream.flush()


def error_type(error):
    if isinstance(error, dict) and set(error) == {"$error"}:
        return error["$error"].get("type", "")
    return error.split(":", 1)[0]


def error_args(error):
    """The constructor arguments recorded with an error, when the original kept any but the
    message; None for an error recorded as plain text."""
    if isinstance(error, dict) and set(error) == {"$error"}:
        return error["$error"].get("args")
    return None


def same(expected, actual, sort, messages=False):
    """Exception types are part of a Python contract and must match, and with `record --messages`
    the whole `Type: message` text. The one allowance: the bindings refusing an argument of the
    wrong type (PyO3 raises `TypeError: argument 'x': ...`) agrees with any error of the
    original, which was handed the same wrong value."""
    if "error" in expected or "error" in actual:
        if not ("error" in expected and "error" in actual):
            return False
        if messages and canon(actual["error"], sort) == canon(expected["error"], sort):
            return True
        if not messages and error_type(actual["error"]) == error_type(expected["error"]):
            # Compare the wire representation to preserve booleans, integers and key order.
            return canon(error_args(expected["error"]), sort) == canon(error_args(actual["error"]), sort)
        return isinstance(actual["error"], str) and actual["error"].startswith("TypeError: argument '")
    return canon(expected.get("ok"), sort) == canon(actual.get("ok"), sort)


def same_effects(expected, actual, before, now, sort):
    """Compare the resulting state, even when only one side recorded a change in key order."""
    for key in ("args_after", "kwargs_after"):
        if key in expected or key in actual:
            want = expected.get(key, before.get(key))
            if canon(want, sort) != canon(now.get(key), sort):
                return False
    return expected.get("stdout", "") == actual.get("stdout", "")


def read_input():
    # Read the whole input before loading the port, including module initialization.
    settings = json.loads(sys.stdin.buffer.readline())
    recorded = sys.stdin.buffer.read(settings.pop("size"))
    return {**settings, "recorded": recorded.decode("utf-8").split("\n")}


def diff(recorded, out_path, package_dir, name, key_order, sources=(), error_text="classes", result_key=""):
    mod = native(package_dir, name)
    # The original's packages stay importable, as they are in the app: a port raises the
    # original's own exception classes by importing them (`Err("pkg.errors.Bad: ...")`).
    for source in sources:
        directory = import_root(source)[0]
        if directory not in sys.path:
            sys.path.insert(0, directory)
    sort = key_order == "sort"
    messages = error_text == "messages"
    summary = {"total": 0, "passed": 0, "failed": 0, "missing": [], "mismatches": [], "legacy_cases": 0, "empty_writes": 0}
    progress = os.environ.get("RUST_ANYTHING_PROGRESS")
    progress = os.open(progress, os.O_WRONLY | os.O_APPEND | os.O_CREAT) if progress else None
    for index, line in enumerate(recorded):
        if not line.strip():
            continue
        c = json.loads(line)
        if progress is not None:
            os.write(progress, b"%d\n" % summary["total"])
        summary["total"] += 1
        name_ = c.get("class") or c["fn"]
        if not hasattr(mod, name_):
            if name_ not in summary["missing"]:
                summary["missing"].append(name_)
            summary["failed"] += 1
            continue
        if PIN_CASE:
            PIN_CASE(index)
        got = run_case(mod, c, binding_name)
        if c.get("class"):
            want, have = c["results"], got["results"]
            ok = len(want) == len(have) and all(same(w, h, sort, messages) for w, h in zip(want, have))
            expected, actual = want, have
        else:
            expected = {"error": c["error"]} if "error" in c else {"ok": c.get("ok")}
            fx = got.pop("fx", {})
            before = got.pop("before", {})
            now = got.pop("now", {})
            ok = same(expected, got, sort, messages)
            actual = got
            if c.get("post"):
                wanted = {k: c[k] for k in ("args_after", "kwargs_after", "stdout") if k in c}
                # The recorded empty writes, counted for the verdict's note: `stdout_empty`
                # beside printed text, or an empty `stdout` alone (an older recording of the
                # same call). The flag itself is not compared: no port can show it.
                if c.get("stdout_empty") or c.get("stdout") == "":
                    summary["empty_writes"] += 1
                fx.pop("stdout_empty", None)
                expected.update(wanted)
                actual.update(fx)
                # Show both final states even when only one side changed an argument.
                for key in ("args_after", "kwargs_after"):
                    if key in wanted and key not in actual:
                        actual[key] = now.get(key)
                    if key in fx and key not in wanted:
                        expected[key] = before.get(key)
                if "stdout" in wanted and "stdout" not in actual:
                    actual["stdout"] = ""
                ok = ok and same_effects(wanted, fx, before, now, sort)
            else:
                summary["legacy_cases"] += 1
        if ok:
            summary["passed"] += 1
        else:
            summary["failed"] += 1
            if "error" in expected and "error" in actual:
                for side in (expected, actual):
                    side.setdefault("error_type", error_type(side["error"]))
            summary["mismatches"].append({"case_number": summary["total"], "fn": name_, "args": shown_args(c), "expected": expected, "actual": actual})
    if progress is not None:
        os.write(progress, b"end\n")
    report = json.dumps(summary, ensure_ascii=False)
    seal = hashlib.sha256((result_key + report + result_key).encode("utf-8")).hexdigest()
    with open(out_path, "w", encoding="utf-8", newline="") as stream:
        stream.write(f"{seal}\n{report}")


def bench(recorded, out_path, package_dir, name, sources, min_ms, result_key):
    new = native(package_dir, name)
    groups = {}
    for line in recorded:
        if line.strip():
            c = json.loads(line)
            groups.setdefault(c.get("class") or c["fn"], []).append(c)
    rows = []
    for key, cases in groups.items():
        if key not in sources or not hasattr(new, key):
            continue
        old = load(sources[key])

        def timed(mod, rename=None):
            if cases[0].get("class"):
                def once():
                    for c in cases:
                        run_case(mod, c, rename)
            else:
                # Arguments are decoded once: only the calls are timed.
                fn = getattr(mod, key)
                prepared = []
                for c in cases:
                    replay = c.get("python_initialized", {}) if rename else {}
                    args = positional(c["args"], fn, "args", replay, None)
                    prepared.append((args, call_kwargs(case_kwargs(c, replay), rename)))

                def once():
                    for args, kwargs in prepared:
                        try:
                            fn(*args, **kwargs)
                        except (KeyboardInterrupt, SystemExit, SnapshotError):
                            raise
                        except BaseException:  # noqa: BLE001
                            pass
            once()
            passes, start = 0, time.perf_counter()
            while True:
                once()
                passes += 1
                elapsed = time.perf_counter() - start
                if elapsed * 1000 >= min_ms:
                    return elapsed * 1e9 / (passes * len(cases))
        original_ns, rust_ns = timed(old), timed(new, binding_name)
        label = f"class {key}" if cases[0].get("class") else key
        rows.append({"fn": label, "cases": len(cases), "original_ns": original_ns, "rust_ns": rust_ns, "speedup": original_ns / rust_ns})
    report = json.dumps(rows)
    seal = hashlib.sha256((result_key + report + result_key).encode("utf-8")).hexdigest()
    with open(out_path, "w", encoding="utf-8", newline="") as stream:
        stream.write(f"{seal}\n{report}")


if __name__ == "__main__":
    mode, *rest = sys.argv[1:]
    pin_clock()
    if mode == "record":
        record(*rest)
    elif mode == "diff":
        NATIVE_REPLAY = True
        diff(**read_input())
    elif mode == "batch-errors":
        batch_errors()
    elif mode == "bench":
        bench(**read_input())
"#;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lang::Lang;

    #[test]
    fn two_runs_get_their_own_work_files_and_a_whole_driver() {
        let dir = crate::app::temp_dir("py-run-files").unwrap();
        let (a, b) = (
            RunFile::new(&dir, "bench-modules", "json").unwrap(),
            RunFile::new(&dir, "bench-modules", "json").unwrap(),
        );
        assert_ne!(a.0, b.0);
        std::fs::write(&a.0, "x").unwrap();
        drop(a);
        let driver = driver(&dir).unwrap();
        let text = std::fs::read_to_string(&driver).unwrap();
        let left: Vec<String> = std::fs::read_dir(dir.join(WORK_DIR))
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(text, DRIVER_PY);
        assert_eq!(left, ["driver.py"], "nothing but the driver is left");
    }

    #[test]
    fn the_diff_driver_does_not_wait_for_the_end_of_its_input() {
        if !crate::harness::test_support::runs("python3") {
            return;
        }
        let dir = crate::app::temp_dir("open-input-python").unwrap();
        let (driver, out) = (driver(&dir).unwrap(), dir.join("out.json"));
        let input = crate::harness::driver_input(
            serde_json::json!({"result_key": "k", "out_path": out, "package_dir": dir, "name": "json",
                "key_order": "keep", "sources": [], "error_text": "classes"}),
            "{\"fn\":\"dumps\",\"args\":[1],\"ok\":\"1\",\"post\":true}\n",
        );
        let ended = crate::harness::test_support::ends_with_open_input(
            Command::new("python3").arg(&driver).arg("diff"),
            &input,
        );
        let report = std::fs::read_to_string(&out);
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(ended, "the driver waited for the end of its input");
        let report = report.unwrap();
        let report = crate::harness::sealed_report(&report, "k").unwrap();
        let report: serde_json::Value = serde_json::from_str(report).unwrap();
        assert_eq!(report["total"], 1, "{report}");
    }

    fn manifest(crate_name: &str) -> Manifest {
        Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: PathBuf::new(),
            root_written: None,
            unit: "text_tools.py".into(),
            language: Lang::Python,
            kind: crate::bridge::Kind::Pyo3,
            crate_name: crate_name.into(),
            exports: Vec::new(),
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
        }
    }

    #[test]
    fn pyo3_builds_pin_the_interpreter_unless_the_user_chose_one() {
        let found = PathBuf::from("/opt/python/bin/python3");
        let configured = std::ffi::OsString::from("/venv/bin/python");
        assert_eq!(
            pyo3_pin(Some(configured.clone()), true, || unreachable!()),
            Some(configured.clone())
        );
        assert_eq!(
            pyo3_pin(Some(configured.clone()), false, || unreachable!()),
            Some(configured)
        );
        assert_eq!(pyo3_pin(None, true, || unreachable!()), None);
        assert_eq!(pyo3_pin(None, false, || None), None);
        let pinned = pyo3_pin(None, false, || Some(found.clone())).unwrap();
        if cfg!(windows) {
            assert_eq!(pinned, found.with_extension("exe").into_os_string());
        } else {
            assert_eq!(pinned, found.into_os_string());
        }
    }

    #[test]
    fn the_pinned_interpreter_lives_as_long_as_its_scope() {
        let kind = crate::bridge::Kind::Pyo3;
        assert_eq!(pyo3_python(crate::bridge::Kind::Napi).unwrap(), None);
        {
            let _outer = pyo3_scope();
            PYO3_SCOPE.with_borrow(|s| s.as_ref().unwrap().set(Some("pinned".into())).unwrap());
            assert_eq!(pyo3_python(kind).unwrap(), Some("pinned".into()));
            {
                let _inner = pyo3_scope();
                assert_eq!(pyo3_python(kind).unwrap(), Some("pinned".into()));
            }
            assert_eq!(pyo3_python(kind).unwrap(), Some("pinned".into()));
        }
        assert!(PYO3_SCOPE.with_borrow(Option::is_none));
    }

    #[test]
    fn the_package_is_named_after_the_lib_not_the_crate() {
        let crate_dir = Path::new("units").join("text-tools-rs");
        let (dir, name) = package(&crate_dir, &manifest("text-tools-rs"));
        assert_eq!(dir, crate_dir.join("python"));
        assert_eq!(name, "text_tools_rs");
    }

    #[test]
    fn the_native_file_sits_in_the_package_with_the_platform_suffix() {
        let crate_dir = Path::new("units").join("text-tools-rs");
        let file = if cfg!(windows) {
            "_native.pyd"
        } else {
            "_native.abi3.so"
        };
        assert_eq!(
            native_file(&crate_dir, &manifest("text-tools-rs")),
            crate_dir.join("python").join("text_tools_rs").join(file)
        );
    }

    /// The driver's `enc` and `same`, run by Python itself: values of the standard library are
    /// recorded by value, and an error type must match (only the bindings refusing an argument
    /// agree with any error).
    #[test]
    fn the_driver_records_values_by_value_and_compares_error_types() {
        if !Command::new(python().unwrap())
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success())
        {
            return;
        }
        let dir =
            std::env::temp_dir().join(format!("rust-anything-driver-py-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let driver = dir.join("driver.py");
        std::fs::write(&driver, DRIVER_PY).unwrap();
        let script = r#"
import sys, importlib.util, json, decimal, datetime, fractions, io, types, uuid
from dataclasses import dataclass, field
spec = importlib.util.spec_from_file_location("driver", sys.argv[1])
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)
pairs = {
    "decimal": (decimal.Decimal("1.10"), decimal.Decimal("9")),
    "datetime": (datetime.datetime(2020, 1, 1), datetime.datetime(1999, 5, 5)),
    "date": (datetime.date(2020, 1, 1), datetime.date(1999, 5, 5)),
    "fraction": (fractions.Fraction(1, 3), fractions.Fraction(2, 3)),
    "uuid": (uuid.UUID(int=1), uuid.UUID(int=2)),
    "complex": (complex(1, 2), complex(1, 3)),
    "range": (range(3), range(4)),
}
out = {k: m.enc(a) != m.enc(b) for k, (a, b) in pairs.items()}
out["same_value_same_encoding"] = m.enc(decimal.Decimal("1.10")) == m.enc(decimal.Decimal("1.10"))
@dataclass
class Meter:
    __slots__ = ("reading",)
    reading: object
for value in [a for a, _ in pairs.values()] + [datetime.time(11, 25), datetime.timedelta(days=-1)]:
    marker = m.enc(Meter({"pair": [value, m.enc(value)]}), qualify=True)
    replayed = m.dec(marker, initialized=True).reading["pair"]
    assert type(replayed[0]) is type(value) and replayed == [value, m.enc(value)], replayed
assert m.dec({"$decimal": "9"}, initialized=True) == {"$decimal": "9"}
@dataclass
class WithDict(Meter):
    label: str
mixed = WithDict(4, "four")
before = dict(vars(mixed))
assert m.enc(mixed, qualify=True)["attrs"] == {"reading": 4, "label": "four"}
assert vars(mixed) == before
@dataclass
class Priced:
    x: int
    def __post_init__(self):
        self.amount = decimal.Decimal("2.00")
        self.literal = {"$decimal": "2.00"}
price_input = {"$object": {"$module": "__main__", "name": "Priced"}, "attrs": {"x": 1}}
price_saved = {}
price = m.positional([price_input], lambda p: None, "args", {}, price_saved)[0]
replay_price = m.positional([price_input], lambda p: None, "args", price_saved, None)[0]
assert type(replay_price.amount) is decimal.Decimal and str(replay_price.amount) == "2.00"
assert replay_price.literal == price.literal == {"$decimal": "2.00"}
import enum
class Tier(enum.IntEnum):
    HIGH = 2
@dataclass
class Ranked:
    x: int
    def __post_init__(self):
        self.tier = Tier.HIGH
rank_input = {"$object": {"$module": "__main__", "name": "Ranked"}, "attrs": {"x": 1}}
rank_saved = {}
m.positional([rank_input], lambda p: None, "args", {}, rank_saved)
replay_rank = m.positional([rank_input], lambda p: None, "args", rank_saved, None)[0]
assert replay_rank.tier == 2, vars(replay_rank)
for opaque in [{"$repr": "Token"}, {"$repr": "Token", "text": "value"}, {"$numpy": {}}, {"$cycle": True}]:
    unsupported = {**price_input, "attrs": {"value": opaque}}
    try:
        m.dec(unsupported, initialized=True)
    except m.SnapshotError as e:
        assert "lossy" in str(e)
    else:
        raise AssertionError("a lossy snapshot turned into a dictionary")
    escaped = {**price_input, "attrs": {"value": {"$object": opaque}}}
    assert m.dec(escaped, initialized=True).value == opaque
out["wrong_type_rejected"] = not m.same({"error": "ValueError: x"}, {"error": "TypeError: whatever"}, False)
out["same_type_accepted"] = m.same({"error": "ValueError: x"}, {"error": "ValueError: y"}, False)
def failure(value):
    return {"error": m.error_text(ValueError("bad", value))}
DomainError = type("TypeError", (Exception,), {"__module__": "domain"})
for args in [("bad",), ("bad", 1)]:
    a, b = ({"error": m.error_text(kind(*args))} for kind in [DomainError, TypeError])
    assert not m.same(a, b, False)
    assert not m.same(a, b, False, True)
out["bool_args_differ_from_int"] = not m.same(failure(True), failure(1), False)
out["dropped_args_rejected"] = not m.same(failure(True), {"error": "ValueError: bad"}, False)
out["kept_args_accepted"] = m.same(failure(2), failure(2), False)
for kind in [ValueError, TypeError, RuntimeError]:
    number = m.error_text(kind(2))
    string = m.error_text(kind("2"))
    assert number == {"$error": {"type": kind.__name__, "message": "2", "args": [2]}}
    assert string == f"{kind.__name__}: 2"
    for compare_messages in (True, False):
        assert not m.same({"error": number}, {"error": string}, False, compare_messages)
        assert not m.same({"error": string}, {"error": number}, False, compare_messages)
out["key_error_keeps_literal_key"] = m.error_text(KeyError(b"x")) == "KeyError: b'x'"
a, b = failure({"x": 1, "y": 2}), failure({"y": 2, "x": 1})
out["args_order_policy"] = not m.same(a, b, False) and m.same(a, b, True)
out["argument_refusal_accepted"] = m.same({"error": "ValueError: x"}, {"error": "TypeError: argument 's': bad"}, False)
out["other_message_rejected_with_messages"] = not m.same({"error": "ValueError: x"}, {"error": "ValueError: y"}, False, True)
out["same_message_accepted_with_messages"] = m.same({"error": "ValueError: x"}, {"error": "ValueError: x"}, False, True)
out["other_type_rejected_with_messages"] = not m.same({"error": "ValueError: x"}, {"error": "KeyError: x"}, False, True)
out["argument_refusal_accepted_with_messages"] = m.same({"error": "ValueError: x"}, {"error": "TypeError: argument 's': bad"}, False, True)
surr = b"a\xe9\xf0\x9f\x98\x80".decode("utf-8", "surrogateescape")
encoded = m.enc(surr)
out["surrogate_encoded_as_utf16"] = encoded == {"$utf16": [97, 56553, 55357, 56832]}
out["surrogate_json_is_utf8"] = bool(json.dumps(encoded, ensure_ascii=False).encode("utf-8"))
out["surrogate_decodes"] = m.dec(encoded) == surr
out["surrogate_empty_utf16"] = m.dec({"$utf16": []}) == ""
out["surrogate_non_list_stays_dict"] = m.dec({"$utf16": "literal"}) == {"$utf16": "literal"}
surr_dict = m.enc({surr: surr})
pair = chr(0xDC00) + chr(0xD800) + chr(0xDC00)
astral = chr(0xDC00) + chr(0x10000)
out["surrogate_pair_of_code_points_differs"] = m.enc(pair) != m.enc(astral)
out["surrogate_pair_of_code_points_marker"] = m.enc(pair) == {"$codepoints": [0xDC00, 0xD800, 0xDC00]}
out["surrogate_pair_of_code_points_decodes"] = m.dec(m.enc(pair)) == pair and m.dec(m.enc(astral)) == astral
out["surrogate_codepoints_out_of_range_stays_dict"] = m.dec({"$codepoints": [0x110000]}) == {"$codepoints": [0x110000]}
out["surrogate_dict_key"] = surr_dict == {"$dict": [[encoded, encoded]]} and m.dec(surr_dict) == {surr: surr}
nested_frozen = frozenset({("k", frozenset({"a"}))})
decoded_frozen = m.dec(m.enc(nested_frozen))
out["nested_frozenset_round_trip"] = decoded_frozen == nested_frozen
out["nested_set_element_is_frozenset"] = isinstance(next(iter(decoded_frozen))[1], frozenset)
out["set_dict_key"] = m.dec({"$dict": [[{"$set": ["a"]}, "value"]]}) == {frozenset({"a"}): "value"}
out["top_level_set_is_mutable"] = type(m.dec({"$set": ["a"]})) is set
out["old_nested_set_recording"] = m.dec({"$set": [{"$set": ["a"]}]}) == {frozenset({"a"})}
@dataclass(frozen=True)
class P:
    tags: frozenset
frozen_objects = {P(frozenset({"a"}))}
out["frozen_dataclass_in_set"] = m.dec(m.enc(frozen_objects)) == frozen_objects
@dataclass(frozen=True)
class Base:
    tags: frozenset
@dataclass(frozen=True, eq=False)
class Child(Base):
    pass
inherited_objects = {Child(frozenset({"a"}))}
inherited = next(iter(m.dec(m.enc(inherited_objects))))
out["inherited_hash_dataclass_field_is_frozenset"] = type(inherited.tags) is frozenset
@dataclass(frozen=True)
class Mixed:
    key: frozenset
    tags: set = field(compare=False, hash=False)
mixed = next(iter(m.dec(m.enc({Mixed(frozenset({"a"}), {"tag"})}))))
out["hashed_dataclass_field_is_frozenset"] = type(mixed.key) is frozenset
out["hash_excluded_dataclass_field_is_mutable"] = type(mixed.tags) is set
@dataclass(eq=False)
class Identity:
    tags: set
identity = next(iter(m.dec(m.enc({Identity({"tag"})}))))
out["identity_hashed_dataclass_field_is_mutable"] = type(identity.tags) is set
@dataclass(frozen=True)
class CustomHash:
    tags: set
    def __hash__(self):
        return 0
custom_hash = next(iter(m.dec(m.enc({CustomHash({"tag"})}))))
out["custom_hash_compare_field_is_frozenset"] = type(custom_hash.tags) is frozenset
@dataclass(frozen=True)
class Guarded:
    tags: frozenset
    def __post_init__(self):
        if type(self.tags) is not frozenset:
            raise TypeError("tags must be frozenset")
guarded_objects = {Guarded(frozenset({"a"}))}
guarded_decoded = m.dec(m.enc(guarded_objects))
out["guarded_dataclass_in_set"] = guarded_decoded == guarded_objects
counted_constructions = 0
@dataclass(frozen=True)
class Counted:
    tags: frozenset
    def __post_init__(self):
        global counted_constructions
        counted_constructions += 1
counted_objects = {Counted(frozenset({"a"}))}
counted_constructions = 0
m.dec(m.enc(counted_objects))
out["dataclass_constructed_once"] = counted_constructions == 1
legacy = {"$object": "Counted", "attrs": {"tags": {"$set": ["x"]}}}
qualified = {**legacy, "$object": {"$module": "__main__", "name": "Counted"}}
out["module_key_is_literal"] = m.enc({"$module": "wire"}) == {"$module": "wire"}
out["old_marker"] = type(m.dec(legacy)) is Counted
out["qualified_marker"] = type(m.dec(qualified)) is Counted
out["qualified_literal_dict"] = m.dec(m.enc(qualified)) == qualified
unloaded = {**legacy, "$object": {"$module": "not_loaded", "name": "Counted"}}
out["no_unrelated_fallback"] = m.dec(unloaded) == {**unloaded, "attrs": {"tags": {"x"}}}
m.NATIVE_REPLAY = True
carrier = m.dec(unloaded)
out["native_keeps_module"] = type(carrier).__module__ == "not_loaded" and m.enc(carrier) == legacy
out["native_literal_dict"] = m.dec(m.enc(qualified)) == qualified
m.NATIVE_REPLAY = False
# The same raw class, nested args and kwargs may have been initialized
# differently from their wire inputs. Capture before in-place mutations.
initializations = 0
@dataclass
class Adjusted:
    x: int
    step: int = 1
    def __post_init__(self):
        global initializations
        initializations += 1
        self.x += self.step
raw = {"$object": {"$module": "__main__", "name": "Adjusted"}, "attrs": {"x": 1}}
ready = {**raw, "attrs": {"x": 2, "step": 1}}
def update(items, scale=1, *, amount):
    x = items[0].x
    items[0].x = 9
    return [x * scale, amount.x, type(amount).__module__]
class Reader:
    def __init__(self, start):
        self.x = start.x
    def total(self, item):
        return self.x + item.x
sample = types.SimpleNamespace(update=update, Reader=Reader)
scenario = {"fn": "update", "args": [[raw], {"$undefined": True}], "kwargs": {"amount": raw}}
steps = {"class": "Reader", "ctor": [raw], "calls": [{"method": "total", "args": [raw]}]}
captured, methods = {}, {}
first = m.run_case(sample, scenario, capture=captured)
second = m.run_case(sample, steps, capture=methods)
out["initialized_before_mutation"] = captured == {
    "args": [[ready], {"$undefined": True}], "kwargs": {"amount": ready}}
out["class_snapshots"] = methods == {"ctor": [ready], "calls": {"0": [ready]}}
out["raw_scenario_unchanged"] = raw["attrs"] == {"x": 1}
m.NATIVE_REPLAY = True
# A rejected argument must never match a genuine ValueError by exception type.
cycle = {**ready, "attrs": {"x": {"$cycle": True}}}
for case, saved in (
    (scenario, {**captured, "args": [[cycle], {"$undefined": True}]}),
    (scenario, {**captured, "kwargs": {"amount": cycle}}),
    (steps, {**methods, "ctor": [cycle]}),
    (steps, {**methods, "calls": {"0": [cycle]}}),
):
    try:
        m.run_case(sample, {**case, "python_initialized": saved}, m.binding_name)
    except m.SnapshotError as e:
        assert "lossy" in str(e)
    else:
        raise AssertionError("a refused snapshot became a comparable outcome")
def port_error():
    raise ValueError("bad value")
actual = m.run_case(types.SimpleNamespace(f=port_error), {"fn": "f", "args": []}, m.binding_name)
assert m.same({"error": "ValueError: different message"}, actual, False), actual
for loaded in (True, False):
    if not loaded:
        del Adjusted
    replayed = m.run_case(sample, {**scenario, "python_initialized": captured}, m.binding_name)
    replayed_steps = m.run_case(sample, {**steps, "python_initialized": methods}, m.binding_name)
    out["initialized_once_" + str(loaded)] = (
        replayed == first and first["ok"] == [2, 2, "__main__"] and initializations == 4
        and replayed_steps == second and second["results"][1] == {"ok": 4})
m.NATIVE_REPLAY = False
# A snapshot preserves the original JSON spelling of siblings, including
# values enc() would turn into $int, $float or a different container.
@dataclass(frozen=True)
class FrozenRow:
    x: int
    def __post_init__(self):
        object.__setattr__(self, "x", self.x + 1)
marker = {"$module": "__main__", "name": "FrozenRow"}
def mixed(x):
    row = {"$object": marker, "attrs": {"x": x}}
    return [row, 9007199254740993, 1.0, {"$tuple": [row, {"$int": "7"}]},
            {"$dict": [[row, 9.0], [3, row]]}, {"$set": [99, row, 1]},
            {"$object": {"$object": marker, "attrs": {"nested": row}}}]
for key in ("args", "ctor", "0"):
    saved = {}
    original = json.loads(json.dumps(mixed(1)))
    decoded, = m.positional([original], None, key, {}, saved)
    assert decoded[0].x == 2 and decoded[1] == 9007199254740993
    assert saved == {key: [mixed(2)]} and original == mixed(1)
saved = {}
m.case_kwargs({"kwargs": {"data": mixed(1)}}, {}, saved)
out["mixed_snapshot_values"] = saved == {"kwargs": {"data": mixed(2)}}
# Equal but independently constructed keys collapse before the original
# receives the argument. The native carriers cannot repeat that equality.
one = {"$object": marker, "attrs": {"x": 1}}
two = {"$object": marker, "attrs": {"x": 2}}
for keys in ([one, dict(one)], [{"$tuple": [one]}, {"$tuple": [dict(one)]}]):
    duplicate = {"$dict": [[keys[0], "old"], [keys[1], "new"]]}
    assert list(m.dec(duplicate).values()) == ["new"]
    for container in (duplicate, {"$set": keys}):
        for case in ({"args": [container]}, {"args": [], "kwargs": {"items": container}}):
            try:
                m.run_case(sample, {"fn": "update", **case}, capture={})
            except m.SnapshotError as e:
                assert "distinct keys" in str(e)
            else:
                raise AssertionError("collapsed keys cannot be replayed by identity")
unique = {"$dict": [[one, "a"], [two, "b"]]}
saved = {}
assert len(m.positional([unique], None, "args", {}, saved)[0]) == 2
assert list(m.positional([unique], None, "args", saved, None)[0].values()) == ["a", "b"]
assert m.positional([one, {"$set": [1, 1]}], None, "args", {}, {})[1] == {1}

# Scalar duplicates collapse the same way even beside a captured key.
def sizes(keys, mapping):
    return [len(keys), len(mapping), mapping[1]]
mix = {"fn": "sizes", "args": [{"$set": [one, 1, 1]},
    {"$dict": [[one, "other"], [1, "old"], [1, "new"]]}]}
saved = {}
port = types.SimpleNamespace(sizes=sizes)
assert m.run_case(port, mix, capture=saved)["ok"] == [2, 2, "new"]
assert m.run_case(port, {**mix, "python_initialized": saved}, m.binding_name)["ok"] == [2, 2, "new"]

# A scalar may also collide with a dataclass that defines custom equality.
@dataclass(frozen=True, eq=False)
class NumberKey:
    x: int
    def __eq__(self, other):
        return self.x == other
    def __hash__(self):
        return hash(self.x)
number = {"$object": {"$module": "__main__", "name": "NumberKey"}, "attrs": {"x": 1}}
for items in ([number, 1, 1], [1, 1, number]):
    try:
        m.dec({"$set": items}, instances={})
    except m.SnapshotError:
        pass
    else:
        raise AssertionError("a user-defined collision was mistaken for a scalar duplicate")

missing = {"$object": {"$module": "never_import_this", "name": "Missing"}, "attrs": {}}
saved = {}
m.positional([[missing, 9007199254740993]], None, "args", {}, saved)
out["unresolved_is_not_initialized"] = saved["args"] == [[{"$object": missing}, 9007199254740993]]
stdout, _ = m.post_state([], {}, {"args_after": [], "kwargs_after": {}}, m.Capture(chr(0xDFFF)))
out["surrogate_stdout_well_formed"] = stdout["stdout"] == "\ufffd"
literal_stdout, _ = m.post_state([], {}, {"args_after": [], "kwargs_after": {}}, m.Capture(r"\udfff"))
out["literal_stdout_unchanged"] = literal_stdout["stdout"] == r"\udfff"
stdout_cases = {
    "high": (chr(0xD800), "\ufffd"),
    "low": (chr(0xDFFF), "\ufffd"),
    "raw_and_literal": (chr(0xDFFF) + r"\udfff", "\ufffd" + r"\udfff"),
    "astral": ("\U0001f600", "\U0001f600"),
    "print_newline": ("hello\n", "hello\n"),
    "long": ("x" * 100000, "x" * 100000),
    "marker_text": (r'{"$utf16":[1]}', r'{"$utf16":[1]}'),
}
out["stdout_adversarial_encodings"] = all(
    m.post_state([], {}, {"args_after": [], "kwargs_after": {}}, m.Capture(text))[0]["stdout"] == expected
    for text, expected in stdout_cases.values()
)
pair_stream = m.Capture()
pair_stream.write(chr(0xD83D))
pair_stream.write(chr(0xDE00))
pair_stdout, _ = m.post_state([], {}, {"args_after": [], "kwargs_after": {}}, pair_stream)
out["surrogate_pair_written_separately"] = pair_stdout["stdout"] == "\U0001f600"
empty_stdout, _ = m.post_state([], {}, {"args_after": [], "kwargs_after": {}}, m.Capture())
out["empty_stdout_omitted"] = "stdout" not in empty_stdout
module = types.SimpleNamespace(both=lambda: (sys.stdout.write(chr(0xDFFF)), chr(0xD800))[1])
both = m.run_case(module, {"fn": "both", "args": []})
out["stdout_and_return_surrogates"] = both["ok"] == {"$utf16": [0xD800]} and both["fx"]["stdout"] == "\ufffd"
# The two calls display identically. Only the keyword call should be kept.
import pathlib
report = pathlib.Path(sys.argv[1]).with_name("diff.json")
calls = [{"fn":"f", "args":[{"scale":2}], "ok":0},
         {"fn":"f", "args":[], "kwargs":{"scale":2}, "ok":0}]
m.native = lambda *_: types.SimpleNamespace(f=lambda *args, **kw: int(bool(kw)))
m.diff("\n\n".join(map(json.dumps, calls)).split("\n"), report, None, "sample", "keep")
verdict = json.loads(report.read_text(encoding="utf-8").split("\n", 1)[1])
out["keyword_position"] = verdict["failed"] == 1 and verdict["mismatches"][0]["case_number"] == 2
# Both the argument and the result were plain dictionaries in earlier recordings.
literal = {"$module": "wire", "$object": "Row", "attrs": {"x": 1}}
calls = [{"fn": "ret", "args": [], "ok": literal},
         {"fn": "echo", "args": [literal], "ok": literal}]
m.native = lambda *_: types.SimpleNamespace(
    ret=lambda: literal, echo=lambda arg: arg if isinstance(arg, dict) else "other")
m.NATIVE_REPLAY = True
m.diff(list(map(json.dumps, calls)), report, None, "sample", "keep")
out["legacy_literal_replay"] = json.loads(report.read_text(encoding="utf-8").split("\n", 1)[1])["passed"] == 2
from dataclasses import InitVar
@dataclass
class Seeded:
    seed: InitVar[int]
    def __post_init__(self, seed):
        self.value = seed
seeded = m.enc(Seeded(1))
seeded["attrs"] = {"seed": 7}
out["initvar_reaches_constructor"] = m.dec(seeded).value == 7
@dataclass
class DerivedFields:
    x: int
    doubled: int = field(init=False)
    def __post_init__(self):
        self.doubled = self.x * 2
        self.extra = "kept"
derived = DerivedFields(3)
decoded_derived = m.dec(m.enc(derived))
out["init_false_and_extra_fields_round_trip"] = (
    type(decoded_derived) is DerivedFields
    and decoded_derived == derived
    and decoded_derived.doubled == 6
    and decoded_derived.extra == "kept"
)
import enum
class Level(enum.IntEnum):
    LOW = 1
    HIGH = 2
class Color(str, enum.Enum):
    RED = "red"
class Perm(enum.IntFlag):
    R = 4
    W = 2
class Ratio(float, enum.Enum):
    HALF = 0.5
# Each member equals its value, and a port that returns the value must not match it.
for label, member, value in [("int_enum", Level.HIGH, 2), ("str_enum", Color.RED, "red"),
                             ("int_flag", Perm.R | Perm.W, 6), ("float_enum", Ratio.HALF, 0.5)]:
    out[f"{label}_member_is_not_its_value"] = (
        member == value
        and m.enc(member) != m.enc(value)
        and m.enc((member, 1)) != m.enc((value, 1))
        and m.enc(member) == m.enc(member)
        and m.enc([member], values=True) == m.enc([value])
    )
out["int_enum_members_differ"] = m.enc(Level.LOW) != m.enc(Level.HIGH)
class Pair(tuple, enum.Enum):
    LOW = (0, 1)
    HIGH = (1, 2)
class Items(list, enum.Enum):
    HIGH = [1, 2]
class Unordered(frozenset, enum.Enum):
    HIGH = frozenset({1, 2})
class Raw(bytes, enum.Enum):
    HIGH = b"\x01\x02"
class Mapping(dict, enum.Enum):
    HIGH = {"a": 1}
# A container mix-in is no different: the caller reads the member, not its container value.
for label, member, value in [("tuple_enum", Pair.HIGH, (1, 2)), ("list_enum", Items.HIGH, [1, 2]),
                             ("frozenset_enum", Unordered.HIGH, frozenset({1, 2})),
                             ("bytes_enum", Raw.HIGH, b"\x01\x02"), ("dict_enum", Mapping.HIGH, {"a": 1})]:
    out[f"{label}_member_is_not_its_value"] = (
        member == value
        and m.enc(member) != m.enc(value)
        and m.enc(member).get("$object") == type(member).__name__
        and m.enc((member, 1)) != m.enc((value, 1))
        and m.enc(member) == m.enc(member)
        and m.enc([member], values=True) == m.enc([value])
    )
import pathlib
class Where(str, enum.Enum):
    TMP = "/tmp"
    def __fspath__(self):
        return self.value
out["path_like_member_is_not_a_path"] = (
    m.enc(Where.TMP) != m.enc(pathlib.Path("/tmp"))
    and m.enc(Where.TMP)["$object"] == "Where"
    and m.enc([Where.TMP], values=True) == ["/tmp"]
)
print(json.dumps(out))
"#;
        let output = Command::new(python().unwrap())
            .arg("-c")
            .arg(script)
            .arg(&driver)
            .output()
            .unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(output.status.success(), "{output:?}");
        let checks: serde_json::Map<String, Value> =
            serde_json::from_slice(&output.stdout).unwrap();
        assert!(checks.len() >= 10, "{checks:?}");
        for (name, ok) in &checks {
            assert_eq!(ok, &Value::Bool(true), "{name}: {checks:?}");
        }
    }

    #[test]
    fn a_state_snapshot_reads_storage_without_running_the_class() {
        if !Command::new(python().unwrap())
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success())
        {
            return;
        }
        let dir = std::env::temp_dir().join(format!(
            "rust-anything-driver-py-fields-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let driver = dir.join("driver.py");
        std::fs::write(&driver, DRIVER_PY).unwrap();
        let script = r#"
import sys, importlib.util, json
spec = importlib.util.spec_from_file_location("driver", sys.argv[1])
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)
class Probe:
    __slots__ = ("__value", "plain", "unset", "__dict__")
    def __init__(self):
        self.__value = 1
        self.plain = 2
        self.scratch = "x" * 30000
    def __getattribute__(self, name):
        storage = object.__getattribute__(self, "__dict__")
        storage["reads"] = storage.get("reads", 0) + 1
        return object.__getattribute__(self, name)
p = Probe()
storage = object.__getattribute__(p, "__dict__")
before = storage.get("reads", 0)
fields = m.fields_of(p, ["scratch", "reads"])
out = {
    "private_slot": fields.get("_Probe__value") == 1,
    "plain_slot": fields.get("plain") == 2,
    "unset_slot_left_out": "unset" not in fields and "_Probe__unset" not in fields,
    "ignored_before_hashing": "$sha256" not in fields and "scratch" not in fields,
    "no_attribute_lookup": storage.get("reads", 0) == before,
    "hashed_when_kept": "$sha256" in m.fields_of(p),
}
print(json.dumps(out))
"#;
        let output = Command::new(python().unwrap())
            .arg("-c")
            .arg(script)
            .arg(&driver)
            .output()
            .unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(output.status.success(), "{output:?}");
        let checks: serde_json::Map<String, Value> =
            serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(checks.len(), 6, "{checks:?}");
        for (name, ok) in &checks {
            assert_eq!(ok, &Value::Bool(true), "{name}: {checks:?}");
        }
    }

    #[test]
    fn validate_python_override_reports_missing_without_workload() {
        let missing_path = Path::new("/no/such/venv/bin/python3");
        let err = validate_python_override(missing_path, missing_path)
            .unwrap_err()
            .to_string();
        assert_eq!(
            err,
            format!("{PYTHON_ENV}={}: no such file", missing_path.display())
        );
        assert!(!err.contains("workload"), "{err}");

        let missing_cmd = Path::new("no-such-python-override-9999");
        let err = validate_python_override(missing_cmd, missing_cmd)
            .unwrap_err()
            .to_string();
        assert_eq!(
            err,
            format!("{PYTHON_ENV}={}: not found on PATH", missing_cmd.display())
        );
        assert!(!err.contains("workload"), "{err}");
    }
}
