//! The Python side of record, build, diff and bench: same cases, same markers, run by a
//! Python driver instead of Node.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use serde_json::Value;

use crate::bridge::Manifest;
use crate::harness::{BenchRow, CASES, DiffOutcome};

const WORK_DIR: &str = ".rust-anything";

pub(crate) fn python() -> &'static str {
    if Command::new("python3")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success())
    {
        "python3"
    } else {
        "python"
    }
}

fn run(cmd: &mut Command) -> Result<()> {
    let _scratch = crate::harness::scratch_cwd(cmd)?;
    let output = cmd.output().context("running python")?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let tail: Vec<&str> = stderr.lines().rev().take(25).collect();
        bail!(
            "python failed ({}):\n{}",
            output.status,
            tail.into_iter().rev().collect::<Vec<_>>().join("\n")
        );
    }
    Ok(())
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
/// survives, and a large unit cannot outgrow the command line): their packages stay importable during
/// `diff`, and `record` measures which of their lines the cases ran.
fn source_files(crate_dir: &Path, manifest: &Manifest, stem: &str) -> Result<RunFile> {
    let files: std::collections::BTreeSet<&str> = manifest
        .exports
        .iter()
        .map(|f| f.file.as_str())
        .chain(manifest.classes.iter().map(|c| c.file.as_str()))
        .collect();
    let paths: Vec<String> = files
        .into_iter()
        .map(|f| manifest.root.join(f).to_string_lossy().into_owned())
        .collect();
    let path = RunFile::new(crate_dir, stem, "json")?;
    std::fs::write(&path.0, serde_json::to_string(&paths)?)?;
    Ok(path)
}

/// The folder the wrapper package lives in, and the package name.
pub fn package(crate_dir: &Path, manifest: &Manifest) -> (PathBuf, String) {
    (crate_dir.join("python"), manifest.lib_name())
}

pub fn record(crate_dir: &Path, cases: &[Value], sandbox: Option<&Path>) -> Result<PathBuf> {
    let driver = driver(crate_dir)?;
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
            let mut cmd = Command::new(python());
            cmd.arg(&driver)
                .arg("record")
                .arg(inputs)
                .arg(part)
                .env("RUST_ANYTHING_COVERAGE", &coverage_dir)
                .env("RUST_ANYTHING_COVERAGE_FILES", &coverage_files.0)
                .env("PYTHONHASHSEED", "0")
                // Recording must not leave `__pycache__` folders in the source tree.
                .env("PYTHONDONTWRITEBYTECODE", "1");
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
    let mut cmd = Command::new("cargo");
    cmd.args(["build", "--release", "--manifest-path"])
        .arg(crate_dir.join("Cargo.toml"))
        .env("CARGO_TARGET_DIR", &target);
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
    let out = crate::harness::fresh_result(crate_dir, "diff")?;
    let sources = source_files(crate_dir, manifest, "diff-sources")?;
    let mut cmd = Command::new(python());
    cmd.arg(&driver)
        .arg("diff")
        .arg(&cases)
        .arg(&out)
        .arg(dir)
        .arg(name)
        .arg(if ignore_key_order { "sort" } else { "keep" })
        .arg(&sources.0)
        .arg(crate::harness::error_text(crate_dir))
        .env("PYTHONHASHSEED", "0")
        // Recording must not leave `__pycache__` folders in the source tree.
        .env("PYTHONDONTWRITEBYTECODE", "1");
    crate::pin::apply(&mut cmd, crate_dir)?;
    crate::enable::original_only(&mut cmd, &Manifest::load(crate_dir)?);
    run(&mut cmd)?;
    crate::harness::read_result(crate_dir, &out, "python")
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
    let modules_path = RunFile::new(crate_dir, "bench-modules", "json")?;
    std::fs::write(&modules_path.0, serde_json::to_string(&modules)?)?;
    let out = RunFile(crate::harness::fresh_result(crate_dir, "bench")?);
    let mut cmd = Command::new(python());
    crate::enable::original_only(&mut cmd, manifest);
    run(cmd
        .arg(&driver)
        .arg("bench")
        .arg(&cases)
        .arg(&out.0)
        .arg(dir)
        .arg(name)
        .arg(&modules_path.0)
        .arg(min_ms.to_string())
        .env("PYTHONHASHSEED", "0")
        // Recording must not leave `__pycache__` folders in the source tree.
        .env("PYTHONDONTWRITEBYTECODE", "1"))?;
    Ok(serde_json::from_str(&std::fs::read_to_string(&out.0)?)?)
}

/// record / diff / bench for Python. Cases and markers match the Node scripts.
pub const DRIVER_PY: &str = r#"
import contextlib
import dataclasses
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

# The values `dec` reads as markers. A dict whose one key is named like one is escaped under
# `$dict`, so a MongoDB update document `{"$set": {...}}` records and replays as the dict it is.
# The `{"$object": ..., "attrs": ...}` pair is left alone: it is how a class instance records, and
# a port has no class to build, so a port that means an instance writes that same pair.
MARKERS = {"$undefined", "$num", "$float", "$int", "$tuple", "$set", "$bytes", "$path", "$dict", "$utf16", "$codepoints"}
# What `enc` can write: `dec` reads `$undefined` for a caller, but None records as None.
RECORDED = MARKERS - {"$undefined"}


def marker_shaped(v):
    return len(v) == 1 and next(iter(v)) in MARKERS


def float_text(text):
    """The spellings `float.__repr__` writes: a decimal with an optional sign, point and exponent,
    and no space or underscore. The port reads the same grammar (`fits`), so both sides read the
    same text as the same number; `float(" 1.5")` and `float("1_0.5")` are not the marker."""
    body = text[1:] if text[:1] in ("+", "-") else text
    if "e" in body:
        mantissa, exponent = body.split("e", 1)
    elif "E" in body:
        mantissa, exponent = body.split("E", 1)
    else:
        mantissa, exponent = body, None
    if exponent is not None:
        digits = exponent[1:] if exponent[:1] in ("+", "-") else exponent
        if not digits.isascii() or not digits.isdigit():
            return False
    if "." in mantissa:
        whole, fraction = mantissa.split(".", 1)
    else:
        whole, fraction = mantissa, ""
    if not (whole or fraction):
        return False
    return (not whole or (whole.isascii() and whole.isdigit())) and (not fraction or (fraction.isascii() and fraction.isdigit()))


def marker_value(key, inner):
    """Whether `inner` is a value the marker of `key` reads. A dict shaped like a marker whose
    value is not is the dict: `{"$set": {"name": "x"}}` is a MongoDB update, not a set, and an
    older recording holds that dict in this spelling, where a new one holds `$dict`."""
    if key == "$undefined":
        return True
    if key in ("$tuple", "$set"):
        return isinstance(inner, list)
    if key == "$bytes":
        return isinstance(inner, list) and all(isinstance(b, int) and not isinstance(b, bool) and 0 <= b <= 255 for b in inner)
    if key == "$dict":
        return isinstance(inner, list) and all(isinstance(pair, list) and len(pair) == 2 for pair in inner)
    if key == "$int":
        if not isinstance(inner, str):
            return False
        digits = inner[1:] if inner[:1] in ("+", "-") else inner
        return digits.isascii() and digits.isdigit()
    if key == "$float":
        return isinstance(inner, str) and float_text(inner)
    if key == "$num":
        return inner in ("NaN", "Infinity", "-Infinity", "-0")
    if key == "$path":
        return isinstance(inner, str) or (
            isinstance(inner, dict)
            and isinstance(inner.get("$bytes"), list)
            and all(isinstance(b, int) and not isinstance(b, bool) and 0 <= b <= 255 for b in inner["$bytes"])
        )
    if key == "$utf16":
        return isinstance(inner, list) and all(isinstance(u, int) and not isinstance(u, bool) and 0 <= u <= 0xFFFF for u in inner)
    if key == "$codepoints":
        return isinstance(inner, list) and all(isinstance(c, int) and not isinstance(c, bool) and 0 <= c <= 0x10FFFF for c in inner)
    return False


def enc(v, stack=()):
    if v is None or isinstance(v, bool):
        return v
    if isinstance(v, str):
        return enc_str(v)
    if isinstance(v, int):
        return v if -BIG <= v <= BIG else {"$int": str(v)}
    if isinstance(v, float):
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
    if isinstance(v, os.PathLike):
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
    if isinstance(v, list):
        return [enc(x, stack) for x in v]
    if isinstance(v, tuple):
        return {"$tuple": [enc(x, stack) for x in v]}
    if isinstance(v, (set, frozenset)):
        return {"$set": sorted((enc(x, stack) for x in v), key=json.dumps)}
    if isinstance(v, (bytes, bytearray, memoryview)):
        return {"$bytes": list(bytes(v))}
    if isinstance(v, dict):
        keys = [enc(k, stack) for k in v]
        if all(isinstance(k, str) for k in keys) and not marker_shaped(v):
            return {k: enc(x, stack) for k, x in zip(keys, v.values())}
        return {"$dict": [[k, enc(x, stack)] for k, x in zip(keys, v.values())]}
    by_value = standard_value(v, stack)
    if by_value is not None:
        return by_value
    if hasattr(v, "__dict__"):
        return {"$object": type(v).__name__, "attrs": enc(vars(v), stack)}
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


def dec(v):
    if isinstance(v, list):
        return [dec(x) for x in v]
    if not isinstance(v, dict):
        return v
    if len(v) == 1:
        (key, inner), = v.items()
        if key in MARKERS and not marker_value(key, inner):
            return {key: dec(inner)}
        if key == "$undefined":
            return None
        if key == "$num":
            return {"NaN": math.nan, "Infinity": math.inf, "-Infinity": -math.inf, "-0": -0.0}[inner]
        if key == "$float":
            return float(inner)
        if key == "$int":
            return int(inner)
        if key == "$tuple":
            return tuple(dec(x) for x in inner)
        if key == "$set":
            return {dec(x) for x in inner}
        if key == "$bytes":
            return bytes(inner)
        if key == "$path":
            if isinstance(inner, dict):
                return pathlib.Path(os.fsdecode(bytes(inner["$bytes"])))
            return pathlib.Path(inner)
        if key == "$dict":
            return {dec(k): dec(x) for k, x in inner}
        if key == "$utf16":
            return b"".join(u.to_bytes(2, "little") for u in inner).decode("utf-16-le", "surrogatepass")
        if key == "$codepoints":
            return "".join(chr(c) for c in inner)
    if set(v) == {"$object", "attrs"} and isinstance(v["attrs"], dict):
        cls = dataclass_named(v["$object"])
        if cls is not None:
            return cls(**{k: dec(x) for k, x in v["attrs"].items()})
    return {k: dec(x) for k, x in v.items()}


def spoken(v):
    """The dict a bare marker-shaped dict means when the marker's own value has another shape:
    an older recording holds `{"$set": {...}}` where a new one holds `{"$dict": ...}`, and both
    are the dict the original returned. A value the marker reads is left as the marker."""
    if isinstance(v, list):
        return [spoken(x) for x in v]
    if isinstance(v, dict):
        if len(v) == 1:
            (key, inner), = v.items()
            # `$undefined` is read for a caller but never recorded: a recording that holds it in
            # this spelling holds the dict, not the marker.
            if key in MARKERS and (key == "$undefined" or not marker_value(key, inner)):
                return {"$dict": [[key, spoken(inner)]]}
        return {k: spoken(x) for k, x in v.items()}
    return v


def old_marker_pair(expected, actual):
    """The recording holds the bare marker where the port wrote the escaped dict, and both say
    the same thing: it was made before a dict shaped like a marker was escaped, so it cannot say
    whether the original returned that dict or the marker."""
    if not isinstance(expected, dict) or len(expected) != 1 or not isinstance(actual, dict):
        return False
    (key, inner), = expected.items()
    if key not in RECORDED or not marker_value(key, inner):
        return False
    return actual == {"$dict": [[key, inner]]}


def old_marker_in(expected, actual):
    """Whether `expected` holds, anywhere, a dict in the bare marker spelling that the matching
    part of `actual` holds escaped as the same dict, so a mismatch may be the recording's age
    rather than the port's."""
    if old_marker_pair(expected, actual):
        return True
    if isinstance(expected, dict) and isinstance(actual, dict):
        return any(old_marker_in(x, actual[k]) for k, x in expected.items() if k in actual)
    if isinstance(expected, list) and isinstance(actual, list):
        return any(old_marker_in(e, a) for e, a in zip(expected, actual))
    return False


def dataclass_named(name):
    """A dataclass the loaded modules define, for building a recorded `$object` argument."""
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
    return f"{type(e).__name__}: {e}"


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


def call_args(args, fn=None):
    """Trailing `undefined` arguments are omitted, so Python defaults apply. A parameter of `fn`
    without a default always gets its argument: `undefined` there is `None`, as in
    `def find(start, stop: Path | None)`, which cannot be called without `stop`."""
    args = list(args)
    keep = required_count(fn) if fn is not None else 0
    while len(args) > keep and args[-1] == {"$undefined": True}:
        args.pop()
    return [dec(a) for a in args]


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


def case_kwargs(c):
    return {k: dec(v) for k, v in c.get("kwargs", {}).items()}


def call_kwargs(kwargs, rename):
    return {rename(k): v for k, v in kwargs.items()} if rename else kwargs


def shown_args(c):
    """A case's arguments as mismatches show them: keyword arguments appended, as Ruby does."""
    if c.get("class"):
        return [c.get("ctor"), c.get("calls")]
    return c["args"] + [c["kwargs"]] if c.get("kwargs") else c["args"]


def fields_of(instance, ignore=()):
    try:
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
    """Standard output of one call, and the empty writes in it: `sys.stdout.write("")` leaves no
    text, so a stream that observes the call sees it and a port's `stdout` (a string, or the
    escape of text JSON cannot hold) does not. `empty` tells a call that printed nothing from one
    that never wrote."""

    empty = 0

    def write(self, text):
        if not text:
            self.empty += 1
        return super().write(text)


def run_case(mod, c, rename=None):
    if c.get("class"):
        cls = getattr(mod, c["class"])
        results = []
        snapshot = c.get("snapshot")
        state = {}
        try:
            instance = cls(*call_args(c["ctor"], cls))
            results.append({"ok": True})
        except (KeyboardInterrupt, SystemExit):
            raise
        except BaseException as e:  # noqa: BLE001
            results.append({"error": error_text(e)})
            return {"results": results}
        for i, call in enumerate(c["calls"]):
            if snapshot == i:
                state["state"] = fields_of(instance, c.get("ignore", ()))
            try:
                method = getattr(instance, call["method"])
                results.append({"ok": enc(method(*call_args(call["args"], method)))})
            except (KeyboardInterrupt, SystemExit):
                raise
            except BaseException as e:  # noqa: BLE001
                results.append({"error": error_text(e)})
        if snapshot == len(c["calls"]):
            state["state"] = fields_of(instance, c.get("ignore", ()))
        return {"results": results, **state}
    kwargs = case_kwargs(c)
    args = before = buffer = None
    try:
        fn = getattr(mod, c["fn"])
        args = call_args(c["args"], fn)
        before = argument_state(args, kwargs)
        buffer = Capture()
        with contextlib.redirect_stdout(buffer):
            result = {"ok": enc(fn(*args, **call_kwargs(kwargs, rename)))}
    except (KeyboardInterrupt, SystemExit):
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
    printed = buffer.getvalue() if buffer is not None else ""
    # An empty write is kept aside (`stdout_empty`) and, when it printed nothing, as an empty
    # `stdout`: a port's `stdout: &mut String` cannot show that the call happened, and `diff`
    # says so rather than passing it silently. A lone surrogate has no UTF-8 form, so the text
    # goes through the same escape as a value (the JSONL write is UTF-8), and `diff` compares the
    # two texts by it.
    if printed or (buffer is not None and buffer.empty):
        fx["stdout"] = enc_str(printed)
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
    cases = json.load(open(inputs_path, encoding="utf-8"))
    modules = {}
    progress = os.environ.get("RUST_ANYTHING_PROGRESS")
    with open(out_path, "w", encoding="utf-8") as out:
        for index, c in enumerate(cases):
            if progress:
                with open(progress, "a", encoding="utf-8") as p:
                    p.write("%d\n" % index)
            if c["module"] not in modules:
                modules[c["module"]] = load(c["module"])
            if PIN_CASE:
                PIN_CASE(index)
            result = run_case(modules[c["module"]], c)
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
            out.write(json.dumps(line, ensure_ascii=False) + "\n")
            out.flush()
            if save_coverage:
                save_coverage()


def native(package_dir, name):
    sys.path.insert(0, package_dir)
    return importlib.import_module(name)


def error_type(text):
    return text.split(":", 1)[0]


def same(expected, actual, sort, messages=False):
    """Exception types are part of a Python contract and must match, and with `record --messages`
    the whole `Type: message` text. The one allowance: the bindings refusing an argument of the
    wrong type (PyO3 raises `TypeError: argument 'x': ...`) agrees with any error of the
    original, which was handed the same wrong value."""
    if "error" in expected or "error" in actual:
        if not ("error" in expected and "error" in actual):
            return False
        if messages and actual["error"] == expected["error"]:
            return True
        if not messages and error_type(actual["error"]) == error_type(expected["error"]):
            return True
        return actual["error"].startswith("TypeError: argument '")
    return canon(spoken(expected.get("ok")), sort) == canon(spoken(actual.get("ok")), sort)


def same_effects(expected, actual, before, now, sort):
    """Compare the resulting state, even when only one side recorded a change in key order.
    `stdout` is text or, when a lone surrogate is in it, the `$utf16`/`$codepoints` escape."""
    for key in ("args_after", "kwargs_after"):
        if key in expected or key in actual:
            want = expected.get(key, before.get(key))
            if canon(spoken(want), sort) != canon(spoken(now.get(key)), sort):
                return False
    return expected.get("stdout", "") == actual.get("stdout", "")


def diff(cases_path, out_path, package_dir, name, key_order, sources_path=None, error_text="classes"):
    mod = native(package_dir, name)
    # The original's packages stay importable, as they are in the app: a port raises the
    # original's own exception classes by importing them (`Err("pkg.errors.Bad: ...")`).
    sources = json.load(open(sources_path, encoding="utf-8")) if sources_path else []
    for source in sources:
        directory = import_root(source)[0]
        if directory not in sys.path:
            sys.path.insert(0, directory)
    sort = key_order == "sort"
    messages = error_text == "messages"
    summary = {"total": 0, "passed": 0, "failed": 0, "missing": [], "mismatches": [], "legacy_cases": 0}
    empty_writes = 0
    ambiguous = 0
    for index, line in enumerate(open(cases_path, encoding="utf-8")):
        if not line.strip():
            continue
        c = json.loads(line)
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
        stale = False
        if c.get("class"):
            want, have = c["results"], got["results"]
            ok = len(want) == len(have) and all(same(w, h, sort, messages) for w, h in zip(want, have))
            stale = any(old_marker_in(w.get("ok"), h.get("ok")) for w, h in zip(want, have))
            expected, actual = want, have
        else:
            expected = {"error": c["error"]} if "error" in c else {"ok": c.get("ok")}
            fx = got.pop("fx", {})
            before = got.pop("before", {})
            now = got.pop("now", {})
            ok = same(expected, got, sort, messages)
            actual = got
            stale = old_marker_in(c.get("ok"), got.get("ok"))
            if c.get("post"):
                wanted = {k: c[k] for k in ("args_after", "kwargs_after", "stdout") if k in c}
                expected.update(wanted)
                # `stdout_empty` is the recording's word for a write a port cannot show, not an
                # effect of the port: it stays out of what the mismatch shows as the port's.
                actual.update({k: v for k, v in fx.items() if k != "stdout_empty"})
                # Show both final states even when only one side changed an argument.
                for key in ("args_after", "kwargs_after"):
                    if key in wanted and key not in actual:
                        actual[key] = now.get(key)
                    if key in fx and key not in wanted:
                        expected[key] = before.get(key)
                if "stdout" in wanted and "stdout" not in actual:
                    actual["stdout"] = ""
                if c.get("stdout_empty") or wanted.get("stdout") == "":
                    empty_writes += 1
                ok = ok and same_effects(wanted, fx, before, now, sort)
                stale = stale or any(
                    old_marker_in(wanted.get(key), fx.get(key)) for key in ("args_after", "kwargs_after")
                )
            else:
                summary["legacy_cases"] += 1
        if ok:
            summary["passed"] += 1
        else:
            summary["failed"] += 1
            if stale:
                ambiguous += 1
            summary["mismatches"].append({"fn": name_, "args": shown_args(c), "expected": expected, "actual": actual})
    notes = []
    if empty_writes:
        plural = "" if empty_writes == 1 else "s"
        notes.append(
            f'{empty_writes} case{plural} wrote an empty string (`sys.stdout.write("")`): a port\'s `stdout` string holds text, not the calls that wrote it, so the empty write leaves nothing to compare, and the wrapper does not perform it for a caller whose replaced stream would see the write'
        )
    if ambiguous:
        plural = "" if ambiguous == 1 else "s"
        verb = "holds" if ambiguous == 1 else "hold"
        notes.append(
            f'{ambiguous} case{plural} {verb} a bare marker where the port wrote the escaped dict: a recording made before marker-shaped dicts were escaped stores the dict in that spelling and cannot say which it was, so record the cases again; a new recording stores the marker, and says the port wrote the dict where the original did not'
        )
    if notes:
        summary["notes"] = notes
    json.dump(summary, open(out_path, "w", encoding="utf-8"), ensure_ascii=False)


def bench(cases_path, out_path, package_dir, name, modules_path, min_ms):
    new = native(package_dir, name)
    sources = json.load(open(modules_path, encoding="utf-8"))
    groups = {}
    for line in open(cases_path, encoding="utf-8"):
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
                prepared = [(call_args(c["args"], fn), call_kwargs(case_kwargs(c), rename)) for c in cases]

                def once():
                    for args, kwargs in prepared:
                        try:
                            fn(*args, **kwargs)
                        except (KeyboardInterrupt, SystemExit):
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
    json.dump(rows, open(out_path, "w", encoding="utf-8"))


if __name__ == "__main__":
    mode, *rest = sys.argv[1:]
    pin_clock()
    if mode == "record":
        record(*rest)
    elif mode == "diff":
        diff(*rest)
    elif mode == "bench":
        bench(rest[0], rest[1], rest[2], rest[3], rest[4], int(rest[5]))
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

    fn manifest(crate_name: &str) -> Manifest {
        Manifest {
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
            end_state: None,
        }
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

    /// The driver reads a marker only when its value has the marker's shape, and a bare marker in
    /// an older recording is the dict when the recording cannot say: at the top, inside a list, a
    /// class result or an effect.
    #[test]
    fn the_driver_reads_a_marker_only_when_its_value_fits() {
        if !Command::new(python())
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success())
        {
            return;
        }
        let dir =
            std::env::temp_dir().join(format!("rust-anything-driver-shape-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let driver = dir.join("driver.py");
        std::fs::write(&driver, DRIVER_PY).unwrap();
        let script = r#"
import sys, importlib.util, json
spec = importlib.util.spec_from_file_location("driver", sys.argv[1])
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)
out = {}
out["set_marker"] = m.dec({"$set": [1]}) == {1}
out["set_with_object_is_dict"] = m.dec({"$set": {"name": "x"}}) == {"$set": {"name": "x"}}
out["other_key_is_dict"] = m.dec({"$setup": {"a": 1}}) == {"$setup": {"a": 1}}
out["float_repr_is_marker"] = m.dec({"$float": "1.5"}) == 1.5
out["float_spaced_is_dict"] = m.dec({"$float": " 1.5"}) == {"$float": " 1.5"}
out["float_underscore_is_dict"] = m.dec({"$float": "1_0.5"}) == {"$float": "1_0.5"}
out["float_word_is_dict"] = m.dec({"$float": "inf"}) == {"$float": "inf"}
out["int_digits_is_marker"] = m.dec({"$int": "-12"}) == -12
out["int_word_is_dict"] = m.dec({"$int": "twelve"}) == {"$int": "twelve"}
out["int_spaced_is_dict"] = m.dec({"$int": " 12"}) == {"$int": " 12"}
out["int_control_space_is_dict"] = m.dec({"$int": "\u001c12"}) == {"$int": "\u001c12"}
out["bytes_bad_is_dict"] = m.dec({"$bytes": ["x"]}) == {"$bytes": ["x"]}
out["path_bad_bytes_is_dict"] = m.dec({"$path": {"$bytes": ["x"]}}) == {"$path": {"$bytes": ["x"]}}
out["undefined_is_not_an_old_marker"] = not m.old_marker_in({"$undefined": 5}, {"$dict": [["$undefined", 5]]})
out["old_set_agrees"] = m.same({"ok": {"$set": {"name": "x"}}}, {"ok": {"$dict": [["$set", {"name": "x"}]]}}, False)
out["old_undefined_dict_agrees"] = m.same({"ok": {"$undefined": 5}}, {"ok": {"$dict": [["$undefined", 5]]}}, False)
out["old_nested_set_agrees"] = m.same({"ok": [{"$set": {"a": 1}}]}, {"ok": [{"$dict": [["$set", {"a": 1}]]}]}, False)
out["old_top_marker_is_ambiguous"] = m.old_marker_in({"$tuple": [1, 2]}, {"$dict": [["$tuple", [1, 2]]]})
out["old_nested_marker_is_ambiguous"] = m.old_marker_in({"ok": [{"$tuple": [1, 2]}]}, {"ok": [{"$dict": [["$tuple", [1, 2]]]}]})
out["same_marker_is_not_ambiguous"] = not m.old_marker_in({"$tuple": [1, 2]}, {"$tuple": [1, 2]})
print(json.dumps(out))
"#;
        let output = Command::new(python())
            .arg("-c")
            .arg(script)
            .arg(&driver)
            .output()
            .unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(output.status.success(), "{output:?}");
        let checks: serde_json::Map<String, Value> =
            serde_json::from_slice(&output.stdout).unwrap();
        for (name, ok) in &checks {
            assert_eq!(ok, &Value::Bool(true), "{name}: {checks:?}");
        }
    }

    /// The driver's `enc` and `same`, run by Python itself: values of the standard library are
    /// recorded by value, and an error type must match (only the bindings refusing an argument
    /// agree with any error).
    #[test]
    fn the_driver_records_values_by_value_and_compares_error_types() {
        if !Command::new(python())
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
import sys, importlib.util, json, decimal, datetime, fractions, uuid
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
out["wrong_type_rejected"] = not m.same({"error": "ValueError: x"}, {"error": "TypeError: whatever"}, False)
out["same_type_accepted"] = m.same({"error": "ValueError: x"}, {"error": "ValueError: y"}, False)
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
class Toy:
    def emit(self, kind):
        text = {"raw": chr(0xdfff), "literal": r"\udfff", "empty": ""}[kind]
        sys.stdout.write(text)
        return kind
raw = m.run_case(Toy(), {"fn": "emit", "args": ["raw"]})
out["surrogate_stdout_is_encoded"] = raw["fx"]["stdout"] == {"$utf16": [0xdfff]}
out["surrogate_stdout_json_is_utf8"] = bool(
    json.dumps(raw, ensure_ascii=False).encode("utf-8")
)
out["literal_stdout_stays_text"] = (
    m.run_case(Toy(), {"fn": "emit", "args": ["literal"]})["fx"]["stdout"] == r"\udfff"
)
empty = m.run_case(Toy(), {"fn": "emit", "args": ["empty"]})
out["empty_stdout_is_empty"] = (
    empty["fx"]["stdout"] == "" and empty["fx"]["stdout_empty"] is True
)
out["surrogate_stdout_diff_matches"] = m.same_effects(
    {"stdout": {"$utf16": [0xdfff]}}, raw["fx"], {}, raw["now"], False
)
out["surrogate_stdout_diff_differs"] = not m.same_effects(
    {"stdout": {"$utf16": [0xdffe]}}, raw["fx"], {}, raw["now"], False
)
surr_dict = m.enc({surr: surr})
pair = chr(0xDC00) + chr(0xD800) + chr(0xDC00)
astral = chr(0xDC00) + chr(0x10000)
out["surrogate_pair_of_code_points_differs"] = m.enc(pair) != m.enc(astral)
out["surrogate_pair_of_code_points_marker"] = m.enc(pair) == {"$codepoints": [0xDC00, 0xD800, 0xDC00]}
out["surrogate_pair_of_code_points_decodes"] = m.dec(m.enc(pair)) == pair and m.dec(m.enc(astral)) == astral
out["surrogate_codepoints_out_of_range_stays_dict"] = m.dec({"$codepoints": [0x110000]}) == {"$codepoints": [0x110000]}
out["surrogate_dict_key"] = surr_dict == {"$dict": [[encoded, encoded]]} and m.dec(surr_dict) == {surr: surr}
out["marker_shaped_dict_is_escaped"] = m.enc({"$set": {"name": "x"}}) == {"$dict": [["$set", {"name": "x"}]]}
out["marker_shaped_dict_round_trips"] = m.dec(m.enc({"$tuple": [1, 2]})) == {"$tuple": [1, 2]}
out["marker_shaped_object_round_trips"] = m.dec(m.enc({"$object": "Store", "attrs": {"n": 1}})) == {"$object": "Store", "attrs": {"n": 1}}
out["nested_marker_shaped_dict_is_escaped"] = m.enc({"a": {"$set": [1]}}) == {"a": {"$dict": [["$set", [1]]]}}
out["plain_dict_stays_plain"] = m.enc({"a": 1}) == {"a": 1}
out["a_set_still_encodes_as_itself"] = m.enc({1, 2}) == {"$set": [1, 2]}
print(json.dumps(out))
"#;
        let output = Command::new(python())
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
        if !Command::new(python())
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
        let output = Command::new(python())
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
}
