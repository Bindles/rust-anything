mod common;

use std::path::{Path, PathBuf};

use rust_anything::bridge::{self, Kind};
use rust_anything::explore::{self, Bounds};
use rust_anything::fuzz::{self, FuzzOptions, HeldOutOptions};
use rust_anything::harness::{self, DiffOptions, DiffOutcome, RecordOptions};
use rust_anything::lang::Lang;

const TS_LRU: &str = "\
export class Lru {
  private items: Map<string, number>
  private capacity: number
  constructor(capacity: number) {
    if (capacity < 0) throw new RangeError('capacity')
    this.capacity = capacity
    this.items = new Map()
  }
  get(key: string): number | undefined {
    const value = this.items.get(key)
    if (value === undefined) return undefined
    this.items.delete(key)
    this.items.set(key, value)
    return value
  }
  set(key: string, value: number): void {
    this.items.delete(key)
    this.items.set(key, value)
    if (this.items.size > this.capacity) {
      const oldest = this.items.keys().next().value as string
      this.items.delete(oldest)
    }
  }
  size(): number {
    return this.items.size
  }
}
";

const TS_GOOD: &str = "\
class Lru {
  constructor(capacity) { if (capacity < 0) throw new RangeError('capacity'); this.capacity = capacity; this.items = new Map() }
  get(key) { const v = this.items.get(key); if (v === undefined) return undefined; this.items.delete(key); this.items.set(key, v); return v }
  set(key, value) { this.items.delete(key); this.items.set(key, value); if (this.items.size > this.capacity) this.items.delete(this.items.keys().next().value) }
  size() { return this.items.size }
}
exports.Lru = Lru
";

const TS_STALE: &str = "\
class Lru {
  constructor(capacity) { if (capacity < 0) throw new RangeError('capacity'); this.capacity = capacity; this.items = new Map() }
  get(key) { return this.items.get(key) }
  set(key, value) { this.items.delete(key); this.items.set(key, value); if (this.items.size > this.capacity) this.items.delete(this.items.keys().next().value) }
  size() { return this.items.size }
}
exports.Lru = Lru
";

const PY_LRU: &str = "\
from typing import Optional


class Lru:
    def __init__(self, capacity: int) -> None:
        if capacity < 0:
            raise ValueError('capacity')
        self._capacity = capacity
        self._items: dict[str, int] = {}

    def get(self, key: str) -> Optional[int]:
        if key not in self._items:
            return None
        value = self._items.pop(key)
        self._items[key] = value
        return value

    def set(self, key: str, value: int) -> None:
        self._items.pop(key, None)
        self._items[key] = value
        if len(self._items) > self._capacity:
            del self._items[next(iter(self._items))]

    def size(self) -> int:
        return len(self._items)
";

const PY_STALE: &str = "\
class Lru:
    def __init__(self, capacity):
        if capacity < 0:
            raise ValueError('capacity')
        self._capacity = capacity
        self._items = {}

    def get(self, key):
        return self._items.get(key)

    def set(self, key, value):
        self._items.pop(key, None)
        self._items[key] = value
        if len(self._items) > self._capacity:
            del self._items[next(iter(self._items))]

    def size(self):
        return len(self._items)
";

struct Project {
    root: PathBuf,
    crate_dir: PathBuf,
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn project(name: &str, file: &str, source: &str, kind: Option<Kind>, lang: Lang) -> Project {
    let root = std::env::temp_dir().join(format!(
        "rust-anything-explore-{name}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join(file), source).unwrap();
    let crate_dir = root.join("port");
    let outcome = bridge::bridge(&bridge::Options {
        root: &root,
        unit: file,
        kind,
        out: Some(crate_dir.clone()),
        name: Some("lru-rs".into()),
        force: false,
        keep: Vec::new(),
        lang: Some(lang),
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    })
    .unwrap();
    let manifest = bridge::Manifest::load(&outcome.crate_dir).unwrap();
    assert_eq!(manifest.classes.len(), 1, "{:?}", manifest.classes);
    common::mark_built(&crate_dir);
    Project { root, crate_dir }
}

fn record(p: &Project, states: usize) -> harness::RecordOutcome {
    harness::record_exploring(
        &RecordOptions {
            crate_dir: &p.crate_dir,
            count: 5,
            inputs: None,
            module: None,
            resolve_from: None,
            node_args: &[],
            sandbox: false,
        },
        0,
        Bounds { states, depth: 8 },
    )
    .unwrap()
}

fn diff(p: &Project, module: Option<&Path>) -> DiffOutcome {
    harness::diff(&DiffOptions {
        crate_dir: &p.crate_dir,
        module,
        ignore_key_order: false,
        float_tolerance: None,
        node_args: &[],
    })
    .unwrap()
}

fn fuzz_once(p: &Project, seed: u64, explore: Bounds) -> fuzz::FuzzOutcome {
    fuzz::fuzz(&FuzzOptions {
        crate_dir: &p.crate_dir,
        cases: 5,
        seed: Some(seed),
        time: None,
        keep: None,
        resolve_from: None,
        node_args: &[],
        sandbox: false,
        generator: None,
        explore,
    })
    .unwrap()
}

fn held_out(p: &Project, seed: u64) -> fuzz::HeldOutOutcome {
    fuzz::held_out(&HeldOutOptions {
        crate_dir: &p.crate_dir,
        cases: 5,
        seed: Some(seed),
        node_args: &[],
        explore: Bounds::default(),
    })
    .unwrap()
}

fn lines(p: &Project) -> Vec<serde_json::Value> {
    std::fs::read_to_string(p.crate_dir.join(harness::CASES))
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

#[test]
fn a_ts_class_port_that_keeps_the_wrong_state_fails_diff() {
    let p = project("ts", "lru.ts", TS_LRU, Some(Kind::Napi), Lang::Ts);
    let recorded = record(&p, 100);
    let [summary] = recorded.explored.as_slice() else {
        panic!("one class explored: {:?}", recorded.explored);
    };
    assert_eq!(summary.class, "Lru");
    assert_eq!(
        summary.states, 37,
        "capacity 0: 1 state, 1: 7, 2: 29 (every order of up to two of three keys, by value)"
    );
    assert!(summary.stopped_by.is_empty(), "{summary:?}");
    assert_eq!(summary.transitions, 370, "{summary:?}");
    assert_eq!(summary.checked, summary.transitions, "{summary:?}");
    assert_eq!(
        summary.scenarios, 1143,
        "the number docs/how-it-works.md gives"
    );
    let longest = lines(&p)
        .iter()
        .filter(|c| c["class"] == "Lru")
        .map(|c| c["calls"].as_array().unwrap().len())
        .max()
        .unwrap();
    assert!(
        longest > summary.deepest + 1,
        "checks follow the transitions: {longest}"
    );

    let good = p.root.join("good.cjs");
    std::fs::write(&good, TS_GOOD).unwrap();
    let outcome = diff(&p, Some(&good));
    assert_eq!(outcome.failed, 0, "{:?}", outcome.mismatches);
    assert!(outcome.total > summary.scenarios, "{}", outcome.total);

    let stale = p.root.join("stale.cjs");
    std::fs::write(&stale, TS_STALE).unwrap();
    let outcome = diff(&p, Some(&stale));
    assert!(
        outcome.failed > 0,
        "a get that keeps the old order passed every case"
    );
    assert_eq!(
        (outcome.failed, outcome.total),
        (22, 1163),
        "the numbers docs/how-it-works.md gives"
    );
    assert!(
        outcome
            .mismatches
            .iter()
            .all(|m| m.to_string().contains("\"get\"")),
        "{:?}",
        outcome.mismatches
    );

    let manifest = bridge::Manifest::load(&p.crate_dir).unwrap();
    let notes = explore::gate_notes(&p.crate_dir, &manifest);
    assert_eq!(
        notes,
        vec![format!(
            "state exploration: {}",
            explore::summary_line(summary)
        )]
    );
}

#[test]
fn without_exploration_the_recording_says_so_and_gate_notes_it() {
    let p = project("off", "lru.ts", TS_LRU, Some(Kind::Napi), Lang::Ts);
    let recorded = record(&p, 0);
    assert!(recorded.explored.is_empty());
    assert!(recorded.explore_skipped.is_none());
    let manifest = bridge::Manifest::load(&p.crate_dir).unwrap();
    let notes = explore::gate_notes(&p.crate_dir, &manifest);
    assert!(
        notes.len() == 1 && notes[0].contains("Lru was recorded without it"),
        "{notes:?}"
    );
}

#[test]
fn a_python_class_keeps_its_dict_order_as_state_and_fails_a_stale_port() {
    let p = project("py", "lru.py", PY_LRU, None, Lang::Python);
    let recorded = record(&p, 100);
    // The report and the DOT labels read as Python, not JavaScript (#1935).
    let dot = p.root.join("python-states.dot");
    let out = common::cli()
        .arg("explore")
        .arg(&p.crate_dir)
        .args(["--states", "6", "--dot"])
        .arg(&dot)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("Lru("), "{text}");
    assert!(!text.contains("new Lru"), "{text}");
    assert!(!text.contains("undefined"), "{text}");
    let graph = std::fs::read_to_string(&dot).unwrap();
    assert!(graph.contains("Lru("), "{graph}");
    assert!(!graph.contains("new Lru"), "{graph}");
    let [summary] = recorded.explored.as_slice() else {
        panic!("one class explored: {:?}", recorded.explored);
    };
    assert_eq!(summary.states, 37, "{summary:?}");
    assert_eq!(summary.checked, summary.transitions, "{summary:?}");

    let lib = bridge::Manifest::load(&p.crate_dir).unwrap().lib_name();
    let package = p.crate_dir.join("python").join(lib).join("__init__.py");
    std::fs::write(&package, PY_LRU).unwrap();
    let outcome = diff(&p, None);
    assert_eq!(outcome.failed, 0, "{:?}", outcome.mismatches);

    std::fs::write(&package, PY_STALE).unwrap();
    let outcome = diff(&p, None);
    assert!(
        outcome.failed > 0,
        "a get that keeps the old order passed every case"
    );
    let h = held_out(&p, 7);
    assert!(h.explored > 0 && h.explored_failed > 0, "{h:?}");
}

#[test]
fn fuzz_and_the_held_out_check_explore_a_class_the_recording_did_not() {
    let p = project("fuzz", "lru.ts", TS_LRU, Some(Kind::Napi), Lang::Ts);
    record(&p, 0);
    let recording = p.crate_dir.join(harness::CASES);
    let before = std::fs::read_to_string(&recording).unwrap();
    let port = p.crate_dir.join("index.cjs");
    std::fs::write(&port, TS_STALE).unwrap();
    let outcome = diff(&p, None);
    assert_eq!(
        outcome.failed, 0,
        "random call sequences missed the stale order: {:?}",
        outcome.mismatches
    );

    let off = fuzz_once(
        &p,
        7,
        Bounds {
            states: 0,
            depth: 8,
        },
    );
    assert_eq!(off.explored, 0, "{off:?}");
    let on = fuzz_once(&p, 9, Bounds::default());
    assert!(on.explored > 0 && on.failed > 0, "{on:?}");
    let h = held_out(&p, 9);
    assert!(h.explored > 0 && h.explored_failed > 0, "{h:?}");
    assert_eq!(
        (h.explored, h.explored_failed, on.explored, on.failed),
        (1351, 22, 1351, 22),
        "the numbers docs/how-it-works.md gives"
    );
    let unlucky = fuzz_once(&p, 7, Bounds::default());
    assert_eq!(
        (unlucky.explored, unlucky.failed),
        (2104, 0),
        "no capacity of 2 drawn: the numbers docs/how-it-works.md gives"
    );
    assert_eq!(h.total(), h.fresh + h.explored + h.perturbed);
    assert_eq!(std::fs::read_to_string(&recording).unwrap(), before);
    assert!(!p.crate_dir.join(".rust-anything/fuzz-restore").exists());

    std::fs::write(&port, TS_GOOD).unwrap();
    let on = fuzz_once(&p, 9, Bounds::default());
    assert_eq!(on.failed, 0, "{:?}", on.mismatches);
    let h = held_out(&p, 9);
    assert!(h.explored > 0, "{h:?}");
    assert_eq!(h.failed(), 0, "{:?}", h.mismatches);
}

#[test]
fn the_held_out_check_explores_with_values_the_recording_did_not_use() {
    let p = project("fresh", "lru.ts", TS_LRU, Some(Kind::Napi), Lang::Ts);
    record(&p, 100);
    std::fs::write(p.crate_dir.join("index.cjs"), TS_GOOD).unwrap();
    let h = held_out(&p, 11);
    assert!(
        h.explored > 0,
        "every explored case was already recorded: {h:?}"
    );
    assert_eq!(h.failed(), 0, "{:?}", h.mismatches);
}

#[test]
fn explore_lists_the_states_as_text_json_and_dot_and_leaves_the_recording() {
    let p = project("cli", "lru.ts", TS_LRU, Some(Kind::Napi), Lang::Ts);
    record(&p, 100);
    let before = std::fs::read_to_string(p.crate_dir.join(harness::CASES)).unwrap();
    let dot = p.root.join("states.dot");
    let out = common::cli()
        .arg("explore")
        .arg(&p.crate_dir)
        .args(["--states", "10", "--json", "--dot"])
        .arg(&dot)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["schema"], rust_anything::state::schema("explore"));
    assert_eq!(json["summaries"][0]["states"], 10);
    assert_eq!(
        json["summaries"][0]["stopped_by"],
        serde_json::json!(["states"])
    );
    assert_eq!(
        json["classes"][0]["states"][0]["path"],
        serde_json::json!([])
    );
    let graph = std::fs::read_to_string(&dot).unwrap();
    assert!(graph.starts_with("digraph \"Lru\""), "{graph}");
    assert!(graph.contains("S0 -> S"), "{graph}");
    assert_eq!(
        std::fs::read_to_string(p.crate_dir.join(harness::CASES)).unwrap(),
        before
    );
    for (target, why) in [
        (dot.clone(), "already exists"),
        (p.crate_dir.join(harness::CASES), "already exists"),
        (p.root.join("missing").join("states.dot"), "does not exist"),
    ] {
        let out = common::cli()
            .arg("explore")
            .arg(&p.crate_dir)
            .arg("--dot")
            .arg(&target)
            .output()
            .unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success() && err.contains(why), "{err}");
    }
    assert_eq!(std::fs::read_to_string(&dot).unwrap(), graph);
    assert_eq!(
        std::fs::read_to_string(p.crate_dir.join(harness::CASES)).unwrap(),
        before
    );

    let out = common::cli()
        .arg("explore")
        .arg(&p.crate_dir)
        .args(["--class", "Nope"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("`Nope` is not a class") && err.contains("Lru"),
        "{err}"
    );

    let out = common::cli()
        .arg("explore")
        .arg(&p.crate_dir)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("Lru: 37 states") && text.contains("new Lru(2.0).set(\"a\", 0.0)"),
        "{text}"
    );
}
