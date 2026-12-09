use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use anyhow::{Context as _, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::bridge::Manifest;
use crate::harness::{self, RecordOptions};
use crate::lang::Lang;
use crate::ts::exports::{ExportedClass, LocalType, Param};
use crate::ts::shape::{self, Shape};

pub const SETTINGS: &str = "explore.json";
pub const SNAPSHOT: &str = "snapshot";

const STRINGS: [&str; 3] = ["a", "b", "c"];
const INTS: [i64; 3] = [0, 1, 2];
const FLOATS: [f64; 3] = [0.0, 1.0, 2.0];
const FRESH_STRINGS: [&str; 12] = [
    "a", "b", "c", "d", "x", "y", "z", "", "A", "ab", " ", "\u{e9}",
];
const FRESH_INTS: [i64; 8] = [-1, 0, 1, 2, 3, 4, 5, 7];
const FRESH_FLOATS: [f64; 8] = [-1.0, 0.0, 0.5, 1.0, 1.5, 2.0, 3.0, 4.0];
const UNION_VALUES: usize = 4;
const CALLS_PER_METHOD: usize = 6;
const CTORS: usize = 3;
const GIVEN: usize = 8;
const MAX_RUNS: usize = 30_000;
const MAX_SCENARIOS: usize = 10_000;
const CHECKED_STATES: usize = 2_000;
const SHOWN_FIELDS: usize = 96;
const UNSET: u32 = u32::MAX;
const JS_BUILT_IN_ERRORS: [&str; 8] = [
    "Error",
    "TypeError",
    "RangeError",
    "SyntaxError",
    "ReferenceError",
    "URIError",
    "EvalError",
    "AggregateError",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bounds {
    pub states: usize,
    pub depth: usize,
}

impl Default for Bounds {
    fn default() -> Self {
        Self {
            states: 100,
            depth: 8,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Compare {
    pub messages: bool,
    pub ignore_key_order: bool,
    pub float_tolerance: Option<f64>,
    pub python: bool,
}

impl Compare {
    pub fn of(manifest: &Manifest) -> Self {
        Self {
            messages: manifest.messages,
            ignore_key_order: manifest.ignore_key_order,
            float_tolerance: manifest.float_tolerance,
            python: manifest.language == Lang::Python,
        }
    }

    fn answer(&self, answer: &Value) -> Value {
        let Some(error) = answer.get("error") else {
            let value = exact(answer);
            return if self.ignore_key_order || self.float_tolerance.is_some() {
                sorted(&value)
            } else {
                value
            };
        };
        let text = error.as_str().unwrap_or_default();
        let class = if self.python {
            text.split(':').next().unwrap_or_default()
        } else {
            match answer.get("error_type").and_then(Value::as_str) {
                Some(t) if JS_BUILT_IN_ERRORS.contains(&t) => t,
                Some(_) => "Error",
                None => "",
            }
        };
        if self.messages {
            json!({ "error": class, "message": text })
        } else {
            json!({ "error": class })
        }
    }
}

fn sorted(v: &Value) -> Value {
    match v {
        Value::Array(a) => Value::Array(a.iter().map(sorted).collect()),
        Value::Object(o) => {
            let keys: BTreeMap<&String, Value> = o.iter().map(|(k, x)| (k, sorted(x))).collect();
            Value::Object(keys.into_iter().map(|(k, x)| (k.clone(), x)).collect())
        }
        other => other.clone(),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Values {
    strings: Vec<String>,
    ints: Vec<i64>,
    floats: Vec<f64>,
    seed: u64,
}

impl Default for Values {
    fn default() -> Self {
        Self {
            strings: STRINGS.iter().map(|s| (*s).to_string()).collect(),
            ints: INTS.to_vec(),
            floats: FLOATS.to_vec(),
            seed: 0x5EED,
        }
    }
}

impl Values {
    pub fn fresh(seed: u64) -> Self {
        let mut rng = harness::Rng::new(seed);
        Self {
            strings: some_of(&FRESH_STRINGS, &mut rng)
                .into_iter()
                .map(str::to_string)
                .collect(),
            ints: some_of(&FRESH_INTS, &mut rng),
            floats: some_of(&FRESH_FLOATS, &mut rng),
            seed,
        }
    }
}

fn some_of<T: Copy>(from: &[T], rng: &mut harness::Rng) -> Vec<T> {
    let mut pool = from.to_vec();
    let mut out = Vec::new();
    while out.len() < 3 && !pool.is_empty() {
        out.push(pool.remove(rng.below(pool.len())));
    }
    out
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Call {
    pub method: String,
    pub args: Vec<Value>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Domain {
    pub ctors: Vec<Vec<Value>>,
    pub calls: Vec<Call>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub ignore: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct State {
    pub id: usize,
    pub ctor: usize,
    pub path: Vec<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields: Option<Value>,
    pub answers: Vec<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failed: Option<Value>,
    #[serde(skip)]
    recorded: Vec<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Transition {
    pub from: usize,
    pub call: usize,
    pub to: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Bound {
    States,
    Depth,
    Runs,
}

#[derive(Debug, Serialize)]
pub struct Graph {
    pub class: String,
    pub bounds: Bounds,
    pub domain: Domain,
    pub states: Vec<State>,
    pub transitions: Vec<Transition>,
    pub deepest: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub stopped_by: Vec<Bound>,
    pub runs: usize,
    pub unrecorded: usize,
    #[serde(skip)]
    pub module: Option<String>,
    #[serde(skip)]
    pub compare: Compare,
    #[serde(skip)]
    plan: std::sync::OnceLock<Plan>,
}

#[derive(Debug, Default)]
struct Plan {
    runs: Vec<(usize, Vec<usize>)>,
    checked: usize,
    capped: bool,
    alike: usize,
    untaken: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Summary {
    pub class: String,
    pub states: usize,
    pub transitions: usize,
    pub scenarios: usize,
    pub deepest: usize,
    pub calls: usize,
    #[serde(default)]
    pub checked: usize,
    #[serde(default, skip_serializing_if = "is_false")]
    pub capped: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stopped_by: Vec<Bound>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub unrecorded: usize,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub alike: usize,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub untaken: usize,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub missing: usize,
    pub bounds: Bounds,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

fn is_false(b: &bool) -> bool {
    !*b
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClassSettings {
    ctor: Option<Vec<Vec<Value>>>,
    #[serde(default)]
    calls: BTreeMap<String, Vec<Vec<Value>>>,
    #[serde(default)]
    ignore: Vec<String>,
    states: Option<usize>,
    depth: Option<usize>,
}

pub fn unsupported(language: Lang) -> Option<String> {
    match language {
        Lang::Ts | Lang::Python => None,
        other => Some(format!(
            "state exploration runs for TS/JS and Python classes, and this unit is {}: its \
             classes are recorded with random call sequences only",
            other.name()
        )),
    }
}

pub fn explorable(manifest: &Manifest) -> Vec<&ExportedClass> {
    manifest
        .classes
        .iter()
        .filter(|c| c.blocker.is_none())
        .collect()
}

pub fn load_settings(
    crate_dir: &Path,
    classes: &[ExportedClass],
) -> Result<BTreeMap<String, ClassSettings>> {
    let path = crate_dir.join(SETTINGS);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(e) => return Err(e).with_context(|| format!("reading {}", path.display())),
    };
    let settings: BTreeMap<String, ClassSettings> = serde_json::from_str(&text).with_context(|| {
        format!(
            "{}: expected {{\"<Class>\": {{\"ctor\": [[..]], \"calls\": {{\"<method>\": [[..]]}}, \
             \"ignore\": [\"<field>\"], \"states\": N, \"depth\": N}}}}",
            path.display()
        )
    })?;
    for (name, s) in &settings {
        let Some(class) = classes.iter().find(|c| &c.name == name) else {
            let known: Vec<&str> = classes.iter().map(|c| c.name.as_str()).collect();
            bail!(
                "{}: `{name}` is not a class of this unit (its classes: {})",
                path.display(),
                if known.is_empty() {
                    "none".to_string()
                } else {
                    known.join(", ")
                }
            );
        };
        for method in s.calls.keys() {
            if !class.methods.iter().any(|m| &m.name == method) {
                let known: Vec<&str> = class.methods.iter().map(|m| m.name.as_str()).collect();
                bail!(
                    "{}: `{method}` is not a method of {name} (its methods: {})",
                    path.display(),
                    known.join(", ")
                );
            }
        }
        if s.states == Some(0) {
            bail!(
                "{}: \"states\" for {name} is 0; leave the class out of {SETTINGS} to use the \
                 default, or pass `--explore-states 0` to record to explore nothing",
                path.display()
            );
        }
    }
    Ok(settings)
}

fn given_calls(given: &[Value], class: &str) -> (Vec<Vec<Value>>, Vec<Call>) {
    let mut ctors = Vec::new();
    let mut calls = Vec::new();
    for case in given.iter().filter(|c| c["class"] == class) {
        if let Some(ctor) = case["ctor"].as_array()
            && !ctors.contains(ctor)
        {
            ctors.push(ctor.clone());
        }
        for call in case["calls"].as_array().into_iter().flatten() {
            let (Some(method), Some(args)) = (call["method"].as_str(), call["args"].as_array())
            else {
                continue;
            };
            let call = Call {
                method: method.to_string(),
                args: args.clone(),
            };
            if !calls.contains(&call) {
                calls.push(call);
            }
        }
    }
    (ctors, calls)
}

pub fn domain(
    class: &ExportedClass,
    types: &[LocalType],
    settings: Option<&ClassSettings>,
    given: &[Value],
    values: &Values,
) -> Domain {
    let (given_ctors, given_calls) = given_calls(given, &class.name);
    let ctors = match settings.and_then(|s| s.ctor.clone()) {
        Some(ctors) => ctors,
        None => merged(
            given_ctors.into_iter().take(GIVEN).collect(),
            tuples(&class.constructor, types, CTORS, values),
            CTORS,
        ),
    };
    let mut calls = Vec::new();
    for method in &class.methods {
        let lists = match settings.and_then(|s| s.calls.get(&method.name)) {
            Some(lists) => lists.clone(),
            None => merged(
                given_calls
                    .iter()
                    .filter(|c| c.method == method.name)
                    .map(|c| c.args.clone())
                    .take(GIVEN)
                    .collect(),
                tuples(&method.params, types, CALLS_PER_METHOD, values),
                CALLS_PER_METHOD,
            ),
        };
        for args in lists {
            let call = Call {
                method: method.name.clone(),
                args,
            };
            if !calls.contains(&call) {
                calls.push(call);
            }
        }
    }
    Domain {
        ctors,
        calls,
        ignore: settings.map(|s| s.ignore.clone()).unwrap_or_default(),
    }
}

fn merged(mut first: Vec<Vec<Value>>, generated: Vec<Vec<Value>>, cap: usize) -> Vec<Vec<Value>> {
    let room = cap.max(first.len());
    for args in generated {
        if first.len() >= room {
            break;
        }
        if !first.contains(&args) {
            first.push(args);
        }
    }
    first
}

fn tuples(params: &[Param], types: &[LocalType], cap: usize, values: &Values) -> Vec<Vec<Value>> {
    let options: Vec<Vec<Option<Value>>> = params
        .iter()
        .filter(|p| !p.keyword_only)
        .map(|p| param_values(p, types, values))
        .collect();
    if options.is_empty() || cap == 0 {
        return vec![Vec::new()];
    }
    let mut out: Vec<Vec<Value>> = Vec::new();
    let add = |picks: Vec<&Option<Value>>, out: &mut Vec<Vec<Value>>| {
        let args = arguments(&picks);
        if !out.contains(&args) {
            out.push(args);
        }
    };
    let longest = options.iter().map(Vec::len).max().unwrap_or(1);
    for i in 0..longest {
        add(options.iter().map(|o| &o[i % o.len()]).collect(), &mut out);
    }
    let mut counter = vec![0usize; options.len()];
    'product: while out.len() < cap {
        add(
            options.iter().zip(&counter).map(|(o, &i)| &o[i]).collect(),
            &mut out,
        );
        let mut k = options.len();
        loop {
            if k == 0 {
                break 'product;
            }
            k -= 1;
            counter[k] += 1;
            if counter[k] < options[k].len() {
                break;
            }
            counter[k] = 0;
        }
    }
    out.truncate(cap);
    out
}

fn arguments(picks: &[&Option<Value>]) -> Vec<Value> {
    let mut keep = picks.len();
    while keep > 0 && picks[keep - 1].is_none() {
        keep -= 1;
    }
    picks[..keep]
        .iter()
        .map(|p| {
            (*p).clone()
                .unwrap_or_else(|| json!({ "$undefined": true }))
        })
        .collect()
}

fn param_values(p: &Param, types: &[LocalType], values: &Values) -> Vec<Option<Value>> {
    let mut out: Vec<Option<Value>> = small(&shape::parse(&p.ts_type), types, 0, values)
        .into_iter()
        .map(Some)
        .collect();
    if p.optional || p.rest {
        out.push(None);
    }
    out
}

fn small(s: &Shape, types: &[LocalType], depth: usize, values: &Values) -> Vec<Value> {
    let mut out: Vec<Value> = match s {
        Shape::Str => values.strings.iter().map(|v| json!(v)).collect(),
        Shape::Num => values.floats.iter().map(|v| json!(v)).collect(),
        Shape::Int => values.ints.iter().map(|v| json!(v)).collect(),
        Shape::Bool => vec![json!(false), json!(true)],
        Shape::Null => vec![Value::Null],
        Shape::Undefined => vec![json!({ "$undefined": true })],
        Shape::LitStr(v) => vec![json!(v)],
        Shape::LitNum(v) => vec![json!(v)],
        Shape::LitBool(v) => vec![json!(v)],
        Shape::Any => values
            .strings
            .iter()
            .take(2)
            .map(|v| json!(v))
            .chain(values.ints.get(2).map(|v| json!(v)))
            .collect(),
        Shape::Union(items) => {
            let mut all = Vec::new();
            for item in items {
                for v in small(item, types, depth + 1, values) {
                    if !all.contains(&v) {
                        all.push(v);
                    }
                }
            }
            all.truncate(UNION_VALUES);
            all
        }
        Shape::Array(item) => {
            let first = small(item, types, depth + 1, values).into_iter().next();
            let mut v = vec![json!([])];
            v.extend(first.map(|x| json!([x])));
            v
        }
        Shape::Tuple(items) => {
            let each: Vec<Vec<Value>> = items
                .iter()
                .map(|i| small(i, types, depth + 1, values))
                .collect();
            let pick = |n: usize| -> Option<Value> {
                each.iter()
                    .map(|v| v.get(n.min(v.len().saturating_sub(1))).cloned())
                    .collect::<Option<Vec<Value>>>()
                    .map(Value::Array)
            };
            [pick(0), pick(1)].into_iter().flatten().collect()
        }
        Shape::Object(props, _) => {
            let candidates: Vec<(&String, bool, Vec<Value>)> = props
                .iter()
                .map(|(name, is_optional, shape)| {
                    (name, *is_optional, small(shape, types, depth + 1, values))
                })
                .collect();
            let object = |n: usize, optional: bool| -> Option<Value> {
                let mut fields = serde_json::Map::new();
                for (name, is_optional, options) in &candidates {
                    if *is_optional && !optional {
                        continue;
                    }
                    let value = options.get(n.min(options.len().saturating_sub(1)))?.clone();
                    fields.insert((*name).clone(), value);
                }
                Some(Value::Object(fields))
            };
            [object(0, false), object(1, true)]
                .into_iter()
                .flatten()
                .collect()
        }
        Shape::Ref(name, args) if depth < 6 => {
            small(&shape::resolve(name, args, types), types, depth + 1, values)
        }
        other => (0..3u64)
            .map(|i| {
                harness::shaped(
                    other,
                    types,
                    &mut harness::Rng::new(values.seed.wrapping_add(i)),
                    0,
                )
            })
            .collect(),
    };
    let mut seen = Vec::new();
    out.retain(|v| {
        let fresh = !seen.contains(v);
        if fresh {
            seen.push(v.clone());
        }
        fresh
    });
    out
}

struct Pending {
    ctor: usize,
    path: Vec<usize>,
    via: Option<(usize, usize)>,
}

pub fn case(
    class: &str,
    domain: &Domain,
    ctor: usize,
    path: &[usize],
    snapshot: Option<usize>,
) -> Value {
    let calls: Vec<Value> = path
        .iter()
        .map(|&c| json!({ "method": domain.calls[c].method, "args": domain.calls[c].args }))
        .collect();
    let mut case = json!({ "class": class, "ctor": domain.ctors[ctor], "calls": calls });
    if let Some(at) = snapshot {
        case[SNAPSHOT] = json!(at);
        if !domain.ignore.is_empty() {
            case["ignore"] = json!(domain.ignore);
        }
    }
    case
}

fn exact(v: &Value) -> Value {
    match v {
        Value::Number(n) => n
            .as_f64()
            .and_then(serde_json::Number::from_f64)
            .map_or_else(|| v.clone(), Value::Number),
        Value::Array(a) => Value::Array(a.iter().map(exact).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, x)| (k.clone(), exact(x))).collect()),
        other => other.clone(),
    }
}

fn fields_of(line: &Value, ignore: &[String]) -> Option<Value> {
    let mut fields = line.get("state").filter(|s| !s.is_null())?.clone();
    if let Some(object) = fields.as_object_mut() {
        for name in ignore {
            object.remove(name);
        }
    }
    Some(fields)
}

pub type Runner<'a> = dyn FnMut(&[Value]) -> Result<Vec<Option<Value>>> + 'a;

pub fn explore(class: &str, domain: Domain, bounds: Bounds, run: &mut Runner) -> Result<Graph> {
    let mut graph = Graph {
        class: class.to_string(),
        bounds,
        domain,
        states: Vec::new(),
        transitions: Vec::new(),
        deepest: 0,
        stopped_by: Vec::new(),
        runs: 0,
        unrecorded: 0,
        module: None,
        compare: Compare::default(),
        plan: std::sync::OnceLock::new(),
    };
    let stop = |graph: &mut Graph, bound: Bound| {
        if !graph.stopped_by.contains(&bound) {
            graph.stopped_by.push(bound);
        }
    };
    if bounds.states == 0 || graph.domain.ctors.is_empty() {
        return Ok(graph);
    }
    let n = graph.domain.calls.len();
    let width = n.max(1);
    let mut index: HashMap<String, usize> = HashMap::new();
    let mut frontier: Vec<Pending> = (0..graph.domain.ctors.len())
        .map(|ctor| Pending {
            ctor,
            path: Vec::new(),
            via: None,
        })
        .collect();
    let mut depth = 0;
    while !frontier.is_empty() {
        if crate::mcp::cancelled() {
            bail!("state exploration was stopped: the call was cancelled");
        }
        let room = MAX_RUNS.saturating_sub(graph.runs) / width;
        if frontier.len() > room {
            stop(&mut graph, Bound::Runs);
            for p in frontier.drain(room..) {
                if let Some((from, call)) = p.via {
                    graph.transitions.push(Transition {
                        from,
                        call,
                        to: None,
                    });
                }
            }
            if frontier.is_empty() {
                break;
            }
        }
        let mut cases = Vec::with_capacity(frontier.len() * width);
        for p in &frontier {
            if n == 0 {
                cases.push(case(
                    class,
                    &graph.domain,
                    p.ctor,
                    &p.path,
                    Some(p.path.len()),
                ));
                continue;
            }
            for c in 0..n {
                let mut path = p.path.clone();
                path.push(c);
                let snapshot = (c == 0).then_some(p.path.len());
                cases.push(case(class, &graph.domain, p.ctor, &path, snapshot));
            }
        }
        let lines = run(&cases)?;
        if lines.len() != cases.len() {
            bail!(
                "state exploration of {class}: {} cases run, {} results read back",
                cases.len(),
                lines.len()
            );
        }
        graph.runs += cases.len();
        let mut next = Vec::new();
        for (i, p) in frontier.into_iter().enumerate() {
            let outs = &lines[i * width..(i + 1) * width];
            let recorded: Vec<bool> = outs.iter().map(Option::is_some).collect();
            let link = |graph: &mut Graph, to: Option<usize>| {
                if let Some((from, call)) = p.via {
                    graph.transitions.push(Transition { from, call, to });
                }
            };
            if recorded.iter().all(|r| !r) {
                graph.unrecorded += width;
                link(&mut graph, None);
                continue;
            }
            graph.unrecorded += recorded.iter().filter(|r| !**r).count();
            let failed = outs
                .iter()
                .flatten()
                .find_map(|line| line["results"].get(0).filter(|r| r.get("error").is_some()))
                .cloned();
            let fields = outs
                .first()
                .and_then(Option::as_ref)
                .and_then(|line| fields_of(line, &graph.domain.ignore));
            let answers: Vec<Value> = if n == 0 {
                Vec::new()
            } else {
                outs.iter()
                    .map(|line| match line {
                        None => json!({ "$unrecorded": true }),
                        Some(line) => line["results"]
                            .get(p.path.len() + 1)
                            .cloned()
                            .unwrap_or_else(|| json!({ "$missing": true })),
                    })
                    .collect()
            };
            let key = match &failed {
                Some(error) => serde_json::to_string(&json!(["failed", exact(error)])),
                None => serde_json::to_string(&json!([
                    fields.as_ref().map(exact),
                    answers.iter().map(exact).collect::<Vec<_>>()
                ])),
            }?;
            if let Some(&known) = index.get(&key) {
                link(&mut graph, Some(known));
                continue;
            }
            if graph.states.len() >= bounds.states {
                stop(&mut graph, Bound::States);
                link(&mut graph, None);
                continue;
            }
            let id = graph.states.len();
            index.insert(key, id);
            link(&mut graph, Some(id));
            graph.deepest = graph.deepest.max(depth);
            let expand = failed.is_none() && n > 0;
            if expand && depth < bounds.depth {
                for c in (0..n).filter(|&c| recorded[c]) {
                    let mut path = p.path.clone();
                    path.push(c);
                    next.push(Pending {
                        ctor: p.ctor,
                        path,
                        via: Some((id, c)),
                    });
                }
            } else if expand {
                stop(&mut graph, Bound::Depth);
                for c in (0..n).filter(|&c| recorded[c]) {
                    graph.transitions.push(Transition {
                        from: id,
                        call: c,
                        to: None,
                    });
                }
            }
            graph.states.push(State {
                id,
                ctor: p.ctor,
                path: p.path,
                fields,
                answers,
                failed,
                recorded,
            });
        }
        frontier = next;
        depth += 1;
    }
    Ok(graph)
}

struct Machine {
    next: Vec<Vec<Option<usize>>>,
    answer: Vec<Vec<Option<(String, Value)>>>,
    tolerance: Option<f64>,
}

impl Machine {
    fn of(graph: &Graph) -> Self {
        let n = graph.domain.calls.len();
        let mut next = vec![vec![None; n]; graph.states.len()];
        for t in &graph.transitions {
            next[t.from][t.call] = t.to;
        }
        let answer = graph
            .states
            .iter()
            .map(|s| {
                (0..n)
                    .map(|c| {
                        let recorded = s.failed.is_none() && s.recorded.get(c) == Some(&true);
                        recorded.then(|| s.answers.get(c)).flatten().map(|a| {
                            let seen = graph.compare.answer(a);
                            (seen.to_string(), seen)
                        })
                    })
                    .collect()
            })
            .collect();
        Self {
            next,
            answer,
            tolerance: graph.compare.float_tolerance,
        }
    }

    fn differ(&self, a: usize, b: usize, c: usize) -> bool {
        match (&self.answer[a][c], &self.answer[b][c]) {
            (Some(p), Some(q)) if p.0 != q.0 => self
                .tolerance
                .is_none_or(|t| !crate::tolerance::values_close(&p.1, &q.1, t)),
            _ => false,
        }
    }

    fn separates(&self, a: usize, b: usize, calls: &[usize]) -> bool {
        let (mut x, mut y) = (a, b);
        for &c in calls {
            if x == y {
                return false;
            }
            if self.differ(x, y, c) {
                return true;
            }
            match (self.next[x][c], self.next[y][c]) {
                (Some(p), Some(q)) => (x, y) = (p, q),
                _ => return false,
            }
        }
        false
    }
}

struct Separations<'a> {
    machine: &'a Machine,
    size: usize,
    first: Vec<u32>,
}

impl<'a> Separations<'a> {
    fn of(machine: &'a Machine) -> Self {
        let size = machine.next.len();
        let calls = machine.next.first().map_or(0, Vec::len);
        let mut first = vec![UNSET; size * size];
        let mut before: Vec<Vec<Vec<usize>>> = vec![vec![Vec::new(); calls]; size];
        for (s, row) in machine.next.iter().enumerate() {
            for (c, to) in row.iter().enumerate() {
                if let Some(t) = to {
                    before[*t][c].push(s);
                }
            }
        }
        let mut queue = std::collections::VecDeque::new();
        for a in 0..size {
            for b in a + 1..size {
                if let Some(c) = (0..calls).find(|&c| machine.differ(a, b, c)) {
                    first[a * size + b] = c as u32;
                    queue.push_back((a, b));
                }
            }
        }
        while let Some((a, b)) = queue.pop_front() {
            for (c, left) in before[a].iter().enumerate().take(calls) {
                for &x in left {
                    for &y in &before[b][c] {
                        let (lo, hi) = (x.min(y), x.max(y));
                        if lo != hi && first[lo * size + hi] == UNSET {
                            first[lo * size + hi] = c as u32;
                            queue.push_back((lo, hi));
                        }
                    }
                }
            }
        }
        Self {
            machine,
            size,
            first,
        }
    }

    fn known(&self, a: usize, b: usize) -> bool {
        a != b && self.first[a.min(b) * self.size + a.max(b)] != UNSET
    }

    fn calls(&self, a: usize, b: usize) -> Option<Vec<usize>> {
        let (mut x, mut y) = (a, b);
        let mut calls = Vec::new();
        while calls.len() < self.size * self.size {
            if !self.known(x, y) {
                return None;
            }
            let c = self.first[x.min(y) * self.size + x.max(y)] as usize;
            calls.push(c);
            if self.machine.differ(x, y, c) {
                return Some(calls);
            }
            match (self.machine.next[x][c], self.machine.next[y][c]) {
                (Some(p), Some(q)) => (x, y) = (p, q),
                _ => return None,
            }
        }
        None
    }

    fn identify(&self, target: usize, live: &[usize]) -> Vec<Vec<usize>> {
        let mut others: Vec<(Vec<usize>, usize)> = live
            .iter()
            .filter(|&&u| u != target)
            .filter_map(|&u| self.calls(target, u).map(|calls| (calls, u)))
            .collect();
        others.sort_by(|a, b| a.0.len().cmp(&b.0.len()).then(a.1.cmp(&b.1)));
        let mut told = vec![false; others.len()];
        let mut set = Vec::new();
        for i in 0..others.len() {
            if told[i] {
                continue;
            }
            for j in i..others.len() {
                if !told[j] && self.machine.separates(target, others[j].1, &others[i].0) {
                    told[j] = true;
                }
            }
            set.push(others[i].0.clone());
        }
        set
    }
}

fn without_prefixes(mut runs: Vec<(usize, Vec<usize>)>) -> Vec<(usize, Vec<usize>)> {
    runs.sort();
    runs.dedup();
    let covered: Vec<bool> = (0..runs.len())
        .map(|i| {
            runs.get(i + 1)
                .is_some_and(|next| next.0 == runs[i].0 && next.1.starts_with(&runs[i].1))
        })
        .collect();
    runs.into_iter()
        .zip(covered)
        .filter_map(|(run, covered)| (!covered).then_some(run))
        .collect()
}

impl Graph {
    fn plan(&self) -> &Plan {
        self.plan.get_or_init(|| self.plan_within(MAX_SCENARIOS))
    }

    fn plan_within(&self, cap: usize) -> Plan {
        let n = self.domain.calls.len();
        let mut runs: Vec<(usize, Vec<usize>)> = self
            .states
            .iter()
            .filter(|s| s.failed.is_some() || n == 0)
            .map(|s| (s.ctor, s.path.clone()))
            .collect();
        let after = |t: &Transition| {
            let s = &self.states[t.from];
            let mut path = s.path.clone();
            path.push(t.call);
            (s.ctor, path)
        };
        let mut plan = Plan::default();
        let taken = self.transitions.len().min(cap.saturating_sub(runs.len()));
        if taken < self.transitions.len() {
            plan.capped = true;
            plan.untaken = self.transitions.len() - taken;
        }
        runs.extend(self.transitions[..taken].iter().map(after));
        if n == 0 || self.transitions.is_empty() {
            plan.runs = without_prefixes(runs);
            return plan;
        }
        if self.states.len() > CHECKED_STATES {
            plan.capped = true;
            plan.runs = without_prefixes(runs);
            return plan;
        }
        let machine = Machine::of(self);
        let separations = Separations::of(&machine);
        let live: Vec<usize> = self
            .states
            .iter()
            .filter(|s| s.failed.is_none())
            .map(|s| s.id)
            .collect();
        for (i, &a) in live.iter().enumerate() {
            plan.alike += live[i + 1..]
                .iter()
                .filter(|&&b| !separations.known(a, b))
                .count();
        }
        let roots = self
            .states
            .iter()
            .filter(|s| s.failed.is_none() && s.path.is_empty())
            .map(|s| (false, (s.ctor, Vec::new()), s.id));
        let reached = self
            .transitions
            .iter()
            .filter_map(|t| t.to.map(|to| (true, after(t), to)));
        let budget = cap.saturating_sub(runs.len());
        let mut added = 0;
        let mut sets: HashMap<usize, Vec<Vec<usize>>> = HashMap::new();
        for (transition, (ctor, path), target) in roots.chain(reached) {
            let set = sets
                .entry(target)
                .or_insert_with(|| separations.identify(target, &live));
            if added + set.len() > budget {
                plan.capped = true;
                break;
            }
            added += set.len();
            for calls in set.iter() {
                let mut run = path.clone();
                run.extend(calls);
                runs.push((ctor, run));
            }
            if transition && !set.is_empty() {
                plan.checked += 1;
            }
        }
        plan.runs = without_prefixes(runs);
        plan
    }

    pub fn scenarios(&self) -> Vec<Value> {
        let mut out: Vec<Value> = self
            .plan()
            .runs
            .iter()
            .map(|(ctor, path)| case(&self.class, &self.domain, *ctor, path, None))
            .collect();
        if let Some(module) = &self.module {
            for case in &mut out {
                case["module"] = Value::String(module.clone());
            }
        }
        out
    }

    pub fn summary(&self) -> Summary {
        let plan = self.plan();
        Summary {
            class: self.class.clone(),
            states: self.states.len(),
            transitions: self.transitions.len(),
            scenarios: plan.runs.len(),
            deepest: self.deepest,
            calls: self.domain.calls.len(),
            checked: plan.checked,
            capped: plan.capped,
            stopped_by: self.stopped_by.clone(),
            unrecorded: self.unrecorded,
            alike: plan.alike,
            untaken: plan.untaken,
            missing: 0,
            bounds: self.bounds,
        }
    }

    fn args_for(&self, args: &[Value]) -> String {
        if self.compare.python {
            python_args(args)
        } else {
            args_text(args)
        }
    }

    pub fn call_text(&self, call: usize) -> String {
        let c = &self.domain.calls[call];
        format!("{}({})", c.method, self.args_for(&c.args))
    }

    pub fn path_text(&self, state: &State) -> String {
        let ctor = &self.domain.ctors[state.ctor];
        let mut text = if self.compare.python {
            format!("{}({})", self.class, self.args_for(ctor))
        } else {
            format!("new {}({})", self.class, self.args_for(ctor))
        };
        for &c in &state.path {
            text.push('.');
            text.push_str(&self.call_text(c));
        }
        text
    }

    pub fn dot(&self) -> String {
        let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
        let mut out = format!("digraph \"{}\" {{\n", esc(&self.class));
        for s in &self.states {
            let mut label = format!("S{}\\n{}", s.id, esc(&self.path_text(s)));
            if let Some(fields) = &s.fields {
                let _ = write!(label, "\\n{}", esc(&shorten(&fields.to_string())));
            }
            let style = if s.path.is_empty() {
                ",style=filled"
            } else {
                ""
            };
            let _ = writeln!(out, "  S{} [label=\"{label}\"{style}];", s.id);
        }
        let mut edges: Vec<(usize, String, Vec<String>)> = Vec::new();
        let mut pairs: HashMap<(usize, usize), usize> = HashMap::new();
        for t in &self.transitions {
            let label = esc(&self.call_text(t.call));
            match t.to {
                Some(to) => match pairs.get(&(t.from, to)) {
                    Some(&i) => edges[i].2.push(label),
                    None => {
                        pairs.insert((t.from, to), edges.len());
                        edges.push((t.from, format!("S{to}"), vec![label]));
                    }
                },
                None => {
                    let target = format!("\"S{}?{}\"", t.from, t.call);
                    let _ = writeln!(out, "  {target} [label=\"?\",shape=plaintext];");
                    edges.push((t.from, target, vec![label]));
                }
            }
        }
        for (from, target, labels) in edges {
            let _ = writeln!(
                out,
                "  S{from} -> {target} [label=\"{}\"];",
                labels.join("\\n")
            );
        }
        out.push_str("}\n");
        out
    }

    pub fn coverage(&self) -> Vec<(String, usize, usize)> {
        let mut rows: Vec<(String, usize, usize)> = Vec::new();
        let row = |method: &str, rows: &mut Vec<(String, usize, usize)>| -> usize {
            match rows.iter().position(|r| r.0 == method) {
                Some(i) => i,
                None => {
                    rows.push((method.to_string(), 0, 0));
                    rows.len() - 1
                }
            }
        };
        for c in &self.domain.calls {
            row(&c.method, &mut rows);
        }
        for t in &self.transitions {
            let i = row(&self.domain.calls[t.call].method, &mut rows);
            rows[i].1 += 1;
        }
        for s in &self.states {
            if let Some(&last) = s.path.last() {
                let i = row(&self.domain.calls[last].method, &mut rows);
                rows[i].2 += 1;
            }
        }
        rows
    }

    pub fn stuck(&self) -> Vec<usize> {
        self.states
            .iter()
            .filter(|s| {
                s.failed.is_none()
                    && !s.answers.is_empty()
                    && s.answers.iter().all(|a| a.get("error").is_some())
            })
            .map(|s| s.id)
            .collect()
    }

    pub fn report(&self) -> String {
        let mut out = String::new();
        let summary = self.summary();
        let _ = writeln!(out, "{}", own_summary_line(&summary));
        let _ = writeln!(
            out,
            "  calls tried from every state: {} ({}); constructors: {}",
            self.domain.calls.len(),
            self.coverage()
                .iter()
                .map(|(m, _, _)| format!(
                    "{m} x{}",
                    self.domain.calls.iter().filter(|c| &c.method == m).count()
                ))
                .collect::<Vec<_>>()
                .join(", "),
            self.domain
                .ctors
                .iter()
                .map(|c| format!("({})", self.args_for(c)))
                .collect::<Vec<_>>()
                .join(" ")
        );
        let _ = writeln!(out, "  coverage (transitions, new states found):");
        for (method, transitions, found) in self.coverage() {
            let _ = writeln!(out, "    {method:<20} {transitions:>6} {found:>6}");
        }
        let _ = writeln!(out, "  states, each by its shortest call sequence:");
        for s in &self.states {
            let mut line = format!("    S{:<4} {}", s.id, self.path_text(s));
            if let Some(error) = &s.failed {
                let _ = write!(line, "  -> throws {}", shorten(&error.to_string()));
            } else if let Some(fields) = &s.fields {
                let _ = write!(line, "  {}", shorten(&fields.to_string()));
            }
            let _ = writeln!(out, "{line}");
        }
        let alike = self.plan().alike;
        if alike > 0 {
            let _ = writeln!(
                out,
                "  {alike} {} of states no call sequence tried here tells apart as `diff` compares \
                 answers (fields no call shows, or error messages, key order or float digits \
                 `diff` does not compare); list such fields under \"ignore\" in {SETTINGS} to \
                 merge them",
                if alike == 1 { "pair" } else { "pairs" },
            );
        }
        let stuck = self.stuck();
        if !stuck.is_empty() {
            let _ = writeln!(
                out,
                "  every call throws in: {}",
                stuck
                    .iter()
                    .map(|s| format!("S{s}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
        out
    }
}

/// The line `explore` prints, naming its own `--states` and `--depth`.
pub fn own_summary_line(s: &Summary) -> String {
    summary_line_flags(s, "--states", "--depth")
}

/// The line a recording's note prints, naming `record`'s `--explore-states` and
/// `--explore-depth`.
pub fn summary_line(s: &Summary) -> String {
    summary_line_flags(s, "--explore-states", "--explore-depth")
}

fn summary_line_flags(s: &Summary, states_flag: &str, depth_flag: &str) -> String {
    let mut text = format!(
        "{}: {} state{}, {} transition{}, reached by up to {} call{}; {} scenario{} take{} ",
        s.class,
        s.states,
        plural(s.states),
        s.transitions,
        plural(s.transitions),
        s.deepest,
        plural(s.deepest),
        s.scenarios,
        plural(s.scenarios),
        if s.scenarios == 1 { "s" } else { "" },
    );
    if s.untaken > 0 {
        let _ = write!(text, "{} of them", s.transitions - s.untaken);
    } else {
        text.push_str("every transition");
    }
    if s.transitions > 0 && s.checked == s.transitions {
        text.push_str(" and check the state each one reaches");
    } else if s.checked > 0 {
        let _ = write!(text, " and check the state {} of them reach", s.checked);
    }
    if s.alike > 0 {
        let _ = write!(
            text,
            "; {} pair{} of states no call tells apart",
            s.alike,
            plural(s.alike)
        );
    }
    for bound in &s.stopped_by {
        let _ = write!(
            text,
            "; {}",
            match bound {
                Bound::States => format!(
                    "stopped at {} state{} (`{states_flag}`): more states exist",
                    s.bounds.states,
                    plural(s.bounds.states)
                ),
                Bound::Depth => format!(
                    "stopped at {} call{} (`{depth_flag}`): deeper states were not looked for",
                    s.bounds.depth,
                    plural(s.bounds.depth)
                ),
                Bound::Runs => format!("stopped after {MAX_RUNS} runs of the original"),
            }
        );
    }
    if s.untaken > 0 {
        let _ = write!(
            text,
            "; recording the other {} would pass {MAX_SCENARIOS} scenarios",
            s.untaken
        );
    }
    if s.capped && s.states > CHECKED_STATES {
        let _ = write!(
            text,
            "; the states transitions reach are checked up to {CHECKED_STATES} states only"
        );
    } else if s.capped && s.untaken == 0 {
        let _ = write!(
            text,
            "; checking the state more transitions reach would pass {MAX_SCENARIOS} scenarios"
        );
    }
    if s.unrecorded > 0 {
        let _ = write!(
            text,
            "; {} transition{} could not be recorded",
            s.unrecorded,
            plural(s.unrecorded)
        );
    }
    if s.missing > 0 {
        let _ = write!(
            text,
            "; {} of the scenarios {} not in the recording (left out or timed out), so not \
             every transition above is checked",
            s.missing,
            if s.missing == 1 { "is" } else { "are" }
        );
    }
    text
}

fn scenario_key(case: &Value) -> String {
    json!([
        case["class"],
        crate::fuzz::norm(&case["ctor"]),
        crate::fuzz::norm(&case["calls"])
    ])
    .to_string()
}

pub fn recorded_summaries(graphs: &[Graph], recorded: &str) -> Vec<Summary> {
    let held: std::collections::HashSet<String> = recorded
        .lines()
        .filter(|line| line.contains("\"class\""))
        .filter_map(|line| harness::parse_deep(line).ok())
        .filter(|case| case.get("class").is_some())
        .map(|case| scenario_key(&case))
        .collect();
    graphs
        .iter()
        .map(|graph| {
            let mut summary = graph.summary();
            summary.missing = graph
                .scenarios()
                .iter()
                .filter(|case| !held.contains(&scenario_key(case)))
                .count();
            summary
        })
        .collect()
}

fn plural(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

fn shorten(text: &str) -> String {
    if text.chars().count() <= SHOWN_FIELDS {
        return text.to_string();
    }
    let cut: String = text.chars().take(SHOWN_FIELDS).collect();
    format!("{cut}...")
}

fn args_text(args: &[Value]) -> String {
    args.iter().map(arg_text).collect::<Vec<_>>().join(", ")
}

fn arg_text(v: &Value) -> String {
    if undefined(v) {
        return "undefined".to_string();
    }
    if let Some(n) = v.get("$num").and_then(Value::as_str)
        && v.as_object().is_some_and(|o| o.len() == 1)
    {
        return n.to_string();
    }
    v.to_string()
}

fn undefined(v: &Value) -> bool {
    v.get("$undefined").is_some() && v.as_object().is_some_and(|o| o.len() == 1)
}

/// The calls of a Python unit as Python reads them: no `new`, `None`, `True` and `False`, and no
/// `undefined` for an argument that was left out (#1935).
fn python_args(args: &[Value]) -> String {
    args.iter()
        .filter(|v| !undefined(v))
        .map(python_text)
        .collect::<Vec<_>>()
        .join(", ")
}

fn python_text(v: &Value) -> String {
    if undefined(v) {
        return "None".to_string();
    }
    if let Some(n) = v.get("$num").and_then(Value::as_str)
        && v.as_object().is_some_and(|o| o.len() == 1)
    {
        return n.to_string();
    }
    match v {
        Value::Null => "None".to_string(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => serde_json::to_string(s).unwrap_or_else(|_| "''".to_string()),
        Value::Array(a) => format!(
            "[{}]",
            a.iter().map(python_text).collect::<Vec<_>>().join(", ")
        ),
        Value::Object(o) => format!(
            "{{{}}}",
            o.iter()
                .map(|(k, x)| format!(
                    "{}: {}",
                    serde_json::to_string(k).unwrap_or_default(),
                    python_text(x)
                ))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

fn given_inputs(opts: &RecordOptions, manifest: &Manifest) -> Result<Vec<Value>> {
    let Some(path) = opts.inputs else {
        return Ok(Vec::new());
    };
    let text =
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    harness::parse_inputs(opts, manifest, &text, |n| format!("{}:{n}", path.display()))
}

fn same_case(asked: &Value, recorded: &Value) -> bool {
    asked["class"] == recorded["class"]
        && crate::fuzz::norm(&asked["ctor"]) == crate::fuzz::norm(&recorded["ctor"])
        && crate::fuzz::norm(&asked["calls"]) == crate::fuzz::norm(&recorded["calls"])
}

fn same_text(asked: &Value, recorded: &Value) -> bool {
    let text = |case: &Value, key: &str| serde_json::to_string(&case[key]).ok();
    asked["class"] == recorded["class"]
        && text(asked, "ctor") == text(recorded, "ctor")
        && text(asked, "calls") == text(recorded, "calls")
}

fn read_back(cases: &[Value], text: &str, exact: bool) -> Vec<Option<Value>> {
    let mut found: Vec<Option<Value>> = vec![None; cases.len()];
    let mut at = 0;
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let Ok(recorded) = harness::parse_deep(line) else {
            continue;
        };
        let matches = |c: &Value| {
            if exact {
                same_text(c, &recorded)
            } else {
                same_case(c, &recorded)
            }
        };
        let Some(offset) = cases[at..].iter().position(matches) else {
            continue;
        };
        at += offset;
        found[at] = Some(recorded);
        at += 1;
        if at == cases.len() {
            break;
        }
    }
    found
}

pub fn run_original(
    opts: &RecordOptions,
    manifest: &Manifest,
    bounds: Bounds,
    only: Option<&str>,
) -> Result<Vec<Graph>> {
    let classes = to_explore(manifest, bounds, only);
    if classes.is_empty() {
        return Ok(Vec::new());
    }
    let _point = crate::fuzz::RestorePoint::save(opts.crate_dir)?;
    explore_classes(opts, manifest, bounds, &classes, &Values::default())
}

pub(crate) fn run_fresh(
    opts: &RecordOptions,
    manifest: &Manifest,
    bounds: Bounds,
    values: &Values,
) -> Result<Vec<Graph>> {
    let classes = to_explore(manifest, bounds, None);
    if classes.is_empty() {
        return Ok(Vec::new());
    }
    explore_classes(opts, manifest, bounds, &classes, values)
}

fn to_explore<'a>(
    manifest: &'a Manifest,
    bounds: Bounds,
    only: Option<&str>,
) -> Vec<&'a ExportedClass> {
    if bounds.states == 0 || unsupported(manifest.language).is_some() {
        return Vec::new();
    }
    explorable(manifest)
        .into_iter()
        .filter(|c| only.is_none_or(|name| c.name == name))
        .collect()
}

fn explore_classes(
    opts: &RecordOptions,
    manifest: &Manifest,
    bounds: Bounds,
    classes: &[&ExportedClass],
    values: &Values,
) -> Result<Vec<Graph>> {
    let settings = load_settings(opts.crate_dir, &manifest.classes)?;
    let given = given_inputs(opts, manifest)?;
    let _restore = crate::fuzz::Restore::new(&crate::fuzz::round_files(opts.crate_dir));
    let _leftovers = crate::fuzz::Leftovers::of(opts.crate_dir);
    let mut graphs = Vec::new();
    for class in classes {
        let s = settings.get(&class.name);
        let text = std::fs::read_to_string(manifest.root.join(&class.file)).unwrap_or_default();
        let types = crate::bridge::types_in_scope(&manifest.root, &class.file, &text);
        let domain = domain(class, &types, s, &given, values);
        let bounds = Bounds {
            states: s.and_then(|s| s.states).unwrap_or(bounds.states),
            depth: s.and_then(|s| s.depth).unwrap_or(bounds.depth),
        };
        let module = harness::module_path(opts, manifest, &class.file)?;
        let mut run = |cases: &[Value]| -> Result<Vec<Option<Value>>> {
            let inputs: Vec<Value> = cases
                .iter()
                .map(|c| {
                    let mut c = c.clone();
                    c["module"] = Value::String(module.clone());
                    c
                })
                .collect();
            let out = harness::record_with(opts, manifest, &inputs)?;
            let text = std::fs::read_to_string(&out).unwrap_or_default();
            Ok(read_back(cases, &text, manifest.language == Lang::Python))
        };
        let mut graph = explore(&class.name, domain, bounds, &mut run)
            .with_context(|| format!("exploring the states of {}", class.name))?;
        graph.module = Some(module.clone());
        graph.compare = Compare::of(manifest);
        graphs.push(graph);
    }
    Ok(graphs)
}

pub struct Options<'a> {
    pub crate_dir: &'a Path,
    pub class: Option<&'a str>,
    pub bounds: Bounds,
    pub resolve_from: Option<&'a Path>,
    pub node_args: &'a [String],
    pub sandbox: bool,
    pub dot: Option<&'a Path>,
}

pub fn explore_crate(opts: &Options) -> Result<Vec<Graph>> {
    let crate_dir = std::path::absolute(opts.crate_dir)?;
    let manifest = Manifest::load(&crate_dir)?;
    harness::check_node_flags(None, opts.resolve_from, opts.node_args, &manifest)?;
    if let Some(why) = unsupported(manifest.language) {
        bail!("{why}");
    }
    let classes = explorable(&manifest);
    if classes.is_empty() {
        bail!(
            "{} exports no class that crosses the bridge: state exploration calls the methods of \
             the unit's classes",
            manifest.unit
        );
    }
    if let Some(name) = opts.class
        && !classes.iter().any(|c| c.name == name)
    {
        bail!(
            "`{name}` is not a class of {} (its classes: {})",
            manifest.unit,
            classes
                .iter()
                .map(|c| c.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    if opts.bounds.states == 0 {
        bail!("`--states` must be at least 1");
    }
    if let Some(path) = opts.dot {
        check_new_file(path)?;
    }
    if opts.sandbox {
        crate::process::sandbox_tool()?;
    }
    let _lock = crate::fuzz::RecordingLock::take_recovered(&crate_dir)?;
    let record_opts = RecordOptions {
        crate_dir: &crate_dir,
        count: 0,
        inputs: None,
        module: None,
        resolve_from: opts.resolve_from,
        node_args: opts.node_args,
        sandbox: opts.sandbox,
    };
    let graphs = run_original(&record_opts, &manifest, opts.bounds, opts.class)?;
    refuse_secrets(&graphs, harness::unicode_env())?;
    if let Some(path) = opts.dot {
        create_new_file(path, &graphs.iter().map(Graph::dot).collect::<String>())?;
    }
    Ok(graphs)
}

fn refuse_secrets(
    graphs: &[Graph],
    environment: impl IntoIterator<Item = (String, String)>,
) -> Result<()> {
    let mut lines = String::new();
    for graph in graphs {
        let line = json!({ "class": graph.class, "domain": graph.domain, "states": graph.states });
        let _ = writeln!(lines, "{line}");
    }
    let found = harness::recorded_secrets(&lines, environment);
    if found.is_empty() {
        return Ok(());
    }
    let listed: Vec<String> = found
        .iter()
        .map(|(name, classes)| format!("{name} (in {})", classes.join(", ")))
        .collect();
    bail!(
        "the states explored held the value of {}, which `explore` would show: nothing was \
         printed or written. Explore without those variables (`env -u NAME rust-anything explore \
         ...`), or list the fields that hold them under \"ignore\" in {SETTINGS}",
        listed.join("; ")
    )
}

fn check_new_file(path: &Path) -> Result<()> {
    if path.file_name().is_none() {
        bail!("{} names no file", path.display());
    }
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty())
        && !dir.is_dir()
    {
        bail!(
            "the folder {} does not exist: create it first, nothing is created for you",
            dir.display()
        );
    }
    if std::fs::symlink_metadata(path).is_ok() {
        bail!(
            "{} already exists: remove it or name another file",
            path.display()
        );
    }
    Ok(())
}

fn create_new_file(path: &Path, text: &str) -> Result<()> {
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::AlreadyExists {
                anyhow::anyhow!(
                    "{} already exists: remove it or name another file",
                    path.display()
                )
            } else {
                anyhow::Error::new(e).context(format!("creating {}", path.display()))
            }
        })?;
    if let Err(e) = std::io::Write::write_all(&mut file, text.as_bytes()) {
        drop(file);
        let _ = std::fs::remove_file(path);
        return Err(anyhow::Error::new(e).context(format!("writing {}", path.display())));
    }
    Ok(())
}

pub fn recorded(crate_dir: &Path) -> Option<Vec<Summary>> {
    let text = std::fs::read_to_string(crate_dir.join(crate::recording::RECORDED_FROM)).ok()?;
    let value: Value = serde_json::from_str(&text).ok()?;
    serde_json::from_value(value.get("explored")?.clone()).ok()
}

pub fn gate_notes(crate_dir: &Path, manifest: &Manifest) -> Vec<String> {
    let classes = explorable(manifest);
    if classes.is_empty() {
        return Vec::new();
    }
    if let Some(why) = unsupported(manifest.language) {
        return vec![why];
    }
    let explored = recorded(crate_dir).unwrap_or_default();
    let mut notes = Vec::new();
    for class in classes {
        match explored.iter().find(|s| s.class == class.name) {
            Some(s) => notes.push(format!("state exploration: {}", summary_line(s))),
            None => notes.push(format!(
                "state exploration: {} was recorded without it (before it existed, or with \
                 `--explore-states 0`): its methods were checked on random call sequences only; \
                 `rust-anything record {}` checks the port in every state it reaches",
                class.name,
                crate::app::cli_path(crate_dir)
            )),
        }
    }
    notes
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn a_python_report_writes_the_constructor_arguments_as_python() {
        let graph = Graph {
            class: "Toggle".into(),
            bounds: Bounds::default(),
            domain: Domain {
                ctors: vec![vec![json!(false)], vec![json!(null)]],
                calls: Vec::new(),
                ignore: Vec::new(),
            },
            states: Vec::new(),
            transitions: Vec::new(),
            deepest: 0,
            stopped_by: Vec::new(),
            runs: 0,
            unrecorded: 0,
            module: None,
            compare: Compare {
                python: true,
                ..Compare::default()
            },
            plan: std::sync::OnceLock::new(),
        };
        let report = graph.report();
        assert!(report.contains("constructors: (False) (None)"), "{report}");
    }

    #[test]
    fn a_python_call_writes_python_values() {
        // An argument that was left out is not `undefined`, and `null`, `true` and `false`
        // are the Python words (#1935).
        let args = serde_json::json!([
            { "$undefined": true },
            null,
            true,
            false,
            "a",
            2,
            [1],
            { "k": null }
        ]);
        assert_eq!(
            python_args(args.as_array().unwrap()),
            "None, True, False, \"a\", 2, [1], {\"k\": None}"
        );
    }

    fn lru_line(
        capacity: i64,
        calls: &[(String, Vec<Value>)],
        snapshot: Option<usize>,
        stale: bool,
    ) -> Value {
        let mut items: Vec<(String, Value)> = Vec::new();
        let mut results = vec![json!({ "ok": true })];
        let mut state = None;
        if capacity < 0 {
            return json!({ "results": [{ "error": "RangeError: capacity", "error_type": "RangeError" }] });
        }
        for (i, (method, args)) in calls.iter().enumerate() {
            if snapshot == Some(i) {
                state = Some(json!({ "capacity": capacity, "items": items.clone() }));
            }
            let key = args[0].as_str().unwrap_or_default().to_string();
            match method.as_str() {
                "get" => {
                    let found = items.iter().position(|(k, _)| *k == key);
                    match found {
                        Some(at) if stale => results.push(json!({ "ok": items[at].1 })),
                        Some(at) => {
                            let item = items.remove(at);
                            results.push(json!({ "ok": item.1 }));
                            items.push(item);
                        }
                        None => results.push(json!({ "ok": { "$undefined": true } })),
                    }
                }
                "set" => {
                    items.retain(|(k, _)| *k != key);
                    items.push((key, args[1].clone()));
                    if items.len() as i64 > capacity {
                        items.remove(0);
                    }
                    results.push(json!({ "ok": { "$undefined": true } }));
                }
                _ => results.push(
                    json!({ "error": "TypeError: not a function", "error_type": "TypeError" }),
                ),
            }
        }
        if snapshot == Some(calls.len()) {
            state = Some(json!({ "capacity": capacity, "items": items }));
        }
        let mut line = json!({ "results": results });
        if let Some(state) = state {
            line["state"] = state;
        }
        line
    }

    fn simulate(cases: &[Value]) -> Vec<Option<Value>> {
        simulate_as(cases, false)
    }

    fn simulate_as(cases: &[Value], stale: bool) -> Vec<Option<Value>> {
        cases
            .iter()
            .map(|c| {
                let capacity = c["ctor"][0].as_i64().unwrap_or(0);
                let calls: Vec<(String, Vec<Value>)> = c["calls"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| {
                        (
                            x["method"].as_str().unwrap().to_string(),
                            x["args"].as_array().unwrap().clone(),
                        )
                    })
                    .collect();
                let mut line = lru_line(
                    capacity,
                    &calls,
                    c[SNAPSHOT].as_u64().map(|n| n as usize),
                    stale,
                );
                line["class"] = c["class"].clone();
                line["ctor"] = c["ctor"].clone();
                line["calls"] = c["calls"].clone();
                Some(line)
            })
            .collect()
    }

    fn lru_domain(capacities: &[i64], keys: &[&str]) -> Domain {
        let mut calls = Vec::new();
        for k in keys {
            calls.push(Call {
                method: "get".into(),
                args: vec![json!(k)],
            });
        }
        for k in keys {
            calls.push(Call {
                method: "set".into(),
                args: vec![json!(k), json!(1)],
            });
        }
        Domain {
            ctors: capacities.iter().map(|c| vec![json!(c)]).collect(),
            calls,
            ignore: Vec::new(),
        }
    }

    fn explore_lru(capacities: &[i64], keys: &[&str], bounds: Bounds) -> Graph {
        let mut run = |cases: &[Value]| Ok(simulate(cases));
        explore("Lru", lru_domain(capacities, keys), bounds, &mut run).unwrap()
    }

    #[test]
    fn every_state_of_a_small_lru_is_found_by_its_shortest_call_sequence() {
        let graph = explore_lru(
            &[2],
            &["a", "b", "c"],
            Bounds {
                states: 1000,
                depth: 10,
            },
        );
        assert!(graph.stopped_by.is_empty(), "{:?}", graph.stopped_by);
        assert_eq!(graph.states.len(), 1 + 3 + 6, "{}", graph.report());
        assert_eq!(graph.deepest, 2);
        for s in &graph.states {
            let items = s.fields.as_ref().unwrap()["items"]
                .as_array()
                .unwrap()
                .len();
            assert_eq!(s.path.len(), items, "{}", graph.path_text(s));
        }
        assert_eq!(graph.transitions.len(), graph.states.len() * 6);
        assert!(graph.transitions.iter().all(|t| t.to.is_some()));
    }

    #[test]
    fn states_that_only_differ_inside_are_kept_apart_by_their_fields() {
        let graph = explore_lru(
            &[1, 2],
            &["a", "b"],
            Bounds {
                states: 1000,
                depth: 10,
            },
        );
        let roots: Vec<&State> = graph.states.iter().filter(|s| s.path.is_empty()).collect();
        assert_eq!(roots.len(), 2, "{}", graph.report());
        let a_then_b: Vec<&State> = graph
            .states
            .iter()
            .filter(|s| s.ctor == 1 && s.path.len() == 2)
            .collect();
        assert_eq!(a_then_b.len(), 2, "{}", graph.report());
    }

    #[test]
    fn without_fields_states_are_told_apart_by_what_each_call_answers() {
        let mut run = |cases: &[Value]| {
            Ok(simulate(cases)
                .into_iter()
                .map(|l| {
                    l.map(|mut l| {
                        l.as_object_mut().unwrap().remove("state");
                        l
                    })
                })
                .collect())
        };
        let graph = explore(
            "Lru",
            lru_domain(&[2], &["a", "b"]),
            Bounds {
                states: 1000,
                depth: 10,
            },
            &mut run,
        )
        .unwrap();
        assert_eq!(graph.states.len(), 4, "{}", graph.report());
    }

    #[test]
    fn scenarios_take_every_call_from_every_state_and_none_is_a_prefix_of_another() {
        let graph = explore_lru(
            &[2],
            &["a", "b", "c"],
            Bounds {
                states: 1000,
                depth: 10,
            },
        );
        let scenarios = graph.scenarios();
        let calls: Vec<Vec<Value>> = scenarios
            .iter()
            .map(|s| s["calls"].as_array().unwrap().clone())
            .collect();
        for (i, a) in calls.iter().enumerate() {
            for (j, b) in calls.iter().enumerate() {
                assert!(i == j || !b.starts_with(a), "{a:?} is a prefix of {b:?}");
            }
        }
        let mut covered: HashSet<(Vec<usize>, usize)> = HashSet::new();
        for s in &graph.states {
            for c in 0..graph.domain.calls.len() {
                let mut path: Vec<Value> = s
                    .path
                    .iter()
                    .map(|&x| json!({ "method": graph.domain.calls[x].method, "args": graph.domain.calls[x].args }))
                    .collect();
                path.push(json!({ "method": graph.domain.calls[c].method, "args": graph.domain.calls[c].args }));
                if calls.iter().any(|run| run.starts_with(&path)) {
                    covered.insert((s.path.clone(), c));
                }
            }
        }
        assert_eq!(covered.len(), graph.states.len() * graph.domain.calls.len());
        assert!(scenarios.iter().all(|s| s.get(SNAPSHOT).is_none()));
    }

    fn results(lines: &[Option<Value>]) -> Vec<Value> {
        lines
            .iter()
            .map(|l| l.as_ref().map_or(Value::Null, |l| l["results"].clone()))
            .collect()
    }

    fn cases_of(graph: &Graph, plan: &Plan) -> Vec<Value> {
        plan.runs
            .iter()
            .map(|(ctor, path)| case(&graph.class, &graph.domain, *ctor, path, None))
            .collect()
    }

    #[test]
    fn a_port_that_lands_in_the_wrong_state_fails_a_scenario() {
        let graph = explore_lru(
            &[2],
            &["a", "b", "c"],
            Bounds {
                states: 1000,
                depth: 10,
            },
        );
        let plain = cases_of(&graph, &graph.plan_within(0));
        assert_eq!(
            results(&simulate(&plain)),
            results(&simulate_as(&plain, true)),
            "taking each transition once cannot see a get that forgets to refresh the order"
        );
        let scenarios = graph.scenarios();
        let good = results(&simulate(&scenarios));
        let stale = results(&simulate_as(&scenarios, true));
        let caught: Vec<&Value> = scenarios
            .iter()
            .zip(good.iter().zip(&stale))
            .filter(|(_, (g, s))| g != s)
            .map(|(case, _)| case)
            .collect();
        assert!(!caught.is_empty(), "{}", graph.report());
        let summary = graph.summary();
        assert_eq!(summary.checked, summary.transitions);
        assert!(!summary.capped);
        assert!(
            summary_line(&summary).contains("and check the state each one reaches"),
            "{}",
            summary_line(&summary)
        );
    }

    #[test]
    fn every_transition_is_followed_by_calls_that_tell_its_target_from_every_other_state() {
        let graph = explore_lru(
            &[1, 2],
            &["a", "b"],
            Bounds {
                states: 1000,
                depth: 10,
            },
        );
        let machine = Machine::of(&graph);
        let separations = Separations::of(&machine);
        let runs = &graph.plan().runs;
        let live: Vec<usize> = graph.states.iter().map(|s| s.id).collect();
        for t in &graph.transitions {
            let target = t.to.unwrap();
            let from = &graph.states[t.from];
            let mut path = from.path.clone();
            path.push(t.call);
            let rests: Vec<&[usize]> = runs
                .iter()
                .filter(|(ctor, run)| *ctor == from.ctor && run.starts_with(&path))
                .map(|(_, run)| &run[path.len()..])
                .collect();
            assert!(!rests.is_empty());
            for &other in live.iter().filter(|&&u| separations.known(target, u)) {
                assert!(
                    rests
                        .iter()
                        .any(|rest| machine.separates(target, other, rest)),
                    "after {} nothing tells S{target} from S{other}",
                    graph.path_text(from)
                );
            }
        }
        assert_eq!(
            graph.plan().alike,
            1,
            "with two keys and room for two nothing is evicted, so the order in [a, b] and [b, a] \
             never shows"
        );
    }

    #[test]
    fn checking_reached_states_stops_at_the_scenario_cap_and_says_so() {
        let graph = explore_lru(
            &[2],
            &["a", "b", "c"],
            Bounds {
                states: 1000,
                depth: 10,
            },
        );
        let plain = graph.plan_within(0);
        assert!(plain.capped);
        assert_eq!(plain.checked, 0);
        let some = graph.plan_within(graph.transitions.len() + 40);
        assert!(some.capped);
        assert!(some.checked > 0 && some.checked < graph.transitions.len());
        let mut summary = graph.summary();
        summary.checked = some.checked;
        summary.capped = true;
        let line = summary_line(&summary);
        assert!(
            line.contains(&format!("check the state {} of them reach", some.checked)),
            "{line}"
        );
        assert!(
            line.contains(&format!("would pass {MAX_SCENARIOS} scenarios")),
            "{line}"
        );
        let base = graph.plan_within(10);
        assert!(base.capped && base.runs.len() <= 10 && base.checked == 0);
        assert_eq!(base.untaken, graph.transitions.len() - 10);
        let mut summary = graph.summary();
        summary.scenarios = base.runs.len();
        summary.checked = 0;
        summary.untaken = base.untaken;
        let line = summary_line(&summary);
        assert!(
            line.contains("take 10 of them")
                && line.contains(&format!("recording the other {} would pass", base.untaken))
                && !line.contains("every transition")
                && !line.contains("checking the state"),
            "{line}"
        );
    }

    #[test]
    fn a_scenario_missing_from_the_recording_is_reported() {
        let graph = explore_lru(
            &[1],
            &["a", "b"],
            Bounds {
                states: 100,
                depth: 10,
            },
        );
        let lines: Vec<String> = simulate(&graph.scenarios())
            .into_iter()
            .flatten()
            .map(|line| line.to_string())
            .collect();
        let all = lines.join("\n");
        assert_eq!(
            recorded_summaries(std::slice::from_ref(&graph), &all)[0].missing,
            0
        );
        let some = lines[1..].join("\n");
        let summary = recorded_summaries(std::slice::from_ref(&graph), &some).remove(0);
        assert_eq!(summary.missing, 1);
        let line = summary_line(&summary);
        assert!(
            line.contains("1 of the scenarios is not in the recording"),
            "{line}"
        );
    }

    #[test]
    fn states_no_call_tells_apart_are_counted_not_checked() {
        let mut run = |cases: &[Value]| -> Result<Vec<Option<Value>>> {
            Ok(cases
                .iter()
                .map(|c| {
                    let calls = c["calls"].as_array().unwrap();
                    let mut results = vec![json!({ "ok": true })];
                    let mut state = None;
                    let mut count = 0;
                    for (i, call) in calls.iter().enumerate() {
                        if c[SNAPSHOT].as_u64() == Some(i as u64) {
                            state = Some(json!({ "count": count }));
                        }
                        if call["method"] == "bump" {
                            count += 1;
                            results.push(json!({ "ok": { "$undefined": true } }));
                        } else {
                            results.push(json!({ "ok": "pong" }));
                        }
                    }
                    if c[SNAPSHOT].as_u64() == Some(calls.len() as u64) {
                        state = Some(json!({ "count": count }));
                    }
                    let mut line = json!({ "class": c["class"], "ctor": c["ctor"], "calls": c["calls"], "results": results });
                    if let Some(state) = state {
                        line["state"] = state;
                    }
                    Some(line)
                })
                .collect())
        };
        let domain = Domain {
            ctors: vec![Vec::new()],
            calls: vec![
                Call {
                    method: "bump".into(),
                    args: Vec::new(),
                },
                Call {
                    method: "ping".into(),
                    args: Vec::new(),
                },
            ],
            ignore: Vec::new(),
        };
        let graph = explore(
            "Counter",
            domain,
            Bounds {
                states: 4,
                depth: 10,
            },
            &mut run,
        )
        .unwrap();
        assert_eq!(graph.states.len(), 4);
        assert_eq!(graph.plan().alike, 6);
        assert!(
            graph
                .report()
                .contains("6 pairs of states no call sequence tried here tells apart"),
            "{}",
            graph.report()
        );
        let summary = graph.summary();
        assert_eq!((summary.checked, summary.alike), (0, 6));
        let line = summary_line(&summary);
        assert!(
            !line.contains("check the state")
                && line.contains("; 6 pairs of states no call tells apart;"),
            "{line}"
        );
    }

    #[test]
    fn a_call_that_differs_only_in_what_diff_does_not_compare_tells_no_states_apart() {
        let mut run = |cases: &[Value]| -> Result<Vec<Option<Value>>> {
            Ok(cases
                .iter()
                .map(|c| {
                    let calls = c["calls"].as_array().unwrap();
                    let mut results = vec![json!({ "ok": true })];
                    let mut state = None;
                    let mut high = false;
                    for (i, call) in calls.iter().enumerate() {
                        if c[SNAPSHOT].as_u64() == Some(i as u64) {
                            state = Some(json!({ "high": high }));
                        }
                        results.push(match call["method"].as_str().unwrap() {
                            "explain" if high => json!({ "error": "ValueError: high" }),
                            "explain" => json!({ "error": "ValueError: low" }),
                            "read" => json!({ "ok": high }),
                            _ => {
                                high = !high;
                                json!({ "ok": null })
                            }
                        });
                    }
                    if c[SNAPSHOT].as_u64() == Some(calls.len() as u64) {
                        state = Some(json!({ "high": high }));
                    }
                    let mut line = json!({ "class": c["class"], "ctor": c["ctor"], "calls": c["calls"], "results": results });
                    if let Some(state) = state {
                        line["state"] = state;
                    }
                    Some(line)
                })
                .collect())
        };
        let call = |method: &str| Call {
            method: method.into(),
            args: Vec::new(),
        };
        let domain = Domain {
            ctors: vec![Vec::new()],
            calls: vec![call("explain"), call("read"), call("flip")],
            ignore: Vec::new(),
        };
        let bounds = Bounds {
            states: 10,
            depth: 4,
        };
        let mut graph = explore("Toggle", domain, bounds, &mut run).unwrap();
        assert_eq!(graph.states.len(), 2, "{}", graph.report());
        let witness = |graph: &Graph| Separations::of(&Machine::of(graph)).calls(0, 1);
        graph.compare = Compare {
            python: true,
            ..Compare::default()
        };
        assert_eq!(witness(&graph), Some(vec![1]));
        graph.compare.messages = true;
        assert_eq!(witness(&graph), Some(vec![0]));
    }

    #[test]
    fn answers_are_compared_the_way_diff_compares_them() {
        let seen = |compare: &Compare, answer: &Value| compare.answer(answer).to_string();
        let thrown = |text: &str, class: &str| json!({ "error": text, "error_type": class });
        let js = Compare::default();
        assert_eq!(
            seen(&js, &thrown("x", "HighError")),
            seen(&js, &thrown("y", "LowError"))
        );
        assert_eq!(
            seen(&js, &thrown("x", "Error")),
            seen(&js, &thrown("x", "LowError"))
        );
        assert_ne!(
            seen(&js, &thrown("x", "RangeError")),
            seen(&js, &thrown("x", "TypeError"))
        );
        let messages = Compare {
            messages: true,
            ..js
        };
        assert_ne!(
            seen(&messages, &thrown("x", "HighError")),
            seen(&messages, &thrown("y", "HighError"))
        );
        let (ab, ba) = (
            json!({ "ok": { "a": 1, "b": 2 } }),
            json!({ "ok": { "b": 2, "a": 1 } }),
        );
        assert_ne!(seen(&js, &ab), seen(&js, &ba));
        let unordered = Compare {
            ignore_key_order: true,
            ..js
        };
        assert_eq!(seen(&unordered, &ab), seen(&unordered, &ba));
    }

    #[test]
    fn the_dot_graph_draws_one_edge_per_pair_of_states_with_every_call_on_it() {
        let graph = explore_lru(
            &[1],
            &["a", "b"],
            Bounds {
                states: 100,
                depth: 10,
            },
        );
        let dot = graph.dot();
        assert!(dot.starts_with("digraph \"Lru\""), "{dot}");
        let edges: Vec<&str> = dot.lines().filter(|l| l.contains(" -> ")).collect();
        let pairs: std::collections::HashSet<(usize, Option<usize>)> =
            graph.transitions.iter().map(|t| (t.from, t.to)).collect();
        assert!(pairs.len() < graph.transitions.len(), "{dot}");
        assert_eq!(edges.len(), pairs.len(), "{dot}");
        let labels: usize = edges
            .iter()
            .map(|l| l.split("label=\"").nth(1).unwrap().split("\\n").count())
            .sum();
        assert_eq!(labels, graph.transitions.len(), "{dot}");
    }

    #[test]
    fn states_that_hold_an_environment_secret_are_refused_by_its_name() {
        let secret = "s3cret-value-for-the-test";
        let mut graph = explore_lru(
            &[1],
            &["a"],
            Bounds {
                states: 10,
                depth: 2,
            },
        );
        graph.states[1].fields = Some(json!({ "token": secret }));
        let env = |value: &str| vec![("MY_API_TOKEN".to_string(), value.to_string())];
        let graphs = std::slice::from_ref(&graph);
        let err = format!("{:#}", refuse_secrets(graphs, env(secret)).unwrap_err());
        assert!(
            err.contains("MY_API_TOKEN (in Lru)") && !err.contains(secret),
            "{err}"
        );
        assert!(refuse_secrets(graphs, env("a-value-no-state-holds")).is_ok());
    }

    #[test]
    fn the_order_of_an_objects_keys_is_part_of_a_state() {
        let mut run = |cases: &[Value]| -> Result<Vec<Option<Value>>> {
            Ok(simulate(cases)
                .into_iter()
                .map(|line| {
                    line.map(|mut line| {
                        if let Some(items) = line["state"]["items"].as_array().cloned() {
                            let object: serde_json::Map<String, Value> = items
                                .iter()
                                .map(|kv| (kv[0].as_str().unwrap().to_string(), kv[1].clone()))
                                .collect();
                            line["state"]["items"] = Value::Object(object);
                        }
                        line
                    })
                })
                .collect())
        };
        let graph = explore(
            "Lru",
            lru_domain(&[2], &["a", "b", "c"]),
            Bounds {
                states: 1000,
                depth: 10,
            },
            &mut run,
        )
        .unwrap();
        assert_eq!(graph.states.len(), 10, "{}", graph.report());
    }

    #[test]
    fn a_state_bound_and_a_depth_bound_are_reported() {
        let graph = explore_lru(
            &[2],
            &["a", "b", "c"],
            Bounds {
                states: 4,
                depth: 10,
            },
        );
        assert_eq!(graph.states.len(), 4);
        assert_eq!(graph.stopped_by, vec![Bound::States]);
        assert!(graph.transitions.iter().any(|t| t.to.is_none()));
        let graph = explore_lru(
            &[2],
            &["a", "b", "c"],
            Bounds {
                states: 1000,
                depth: 1,
            },
        );
        assert_eq!(graph.deepest, 1);
        assert_eq!(graph.stopped_by, vec![Bound::Depth]);
        assert!(graph.report().contains("`--depth`"), "{}", graph.report());
        assert!(
            graph.report().contains("stopped at 1 call "),
            "{}",
            graph.report()
        );
        assert!(
            !graph.report().contains("`--explore-depth`"),
            "{}",
            graph.report()
        );
        assert!(summary_line(&graph.summary()).contains("`--explore-depth`"));
        assert!(!summary_line(&graph.summary()).contains("`--depth`"));
    }

    #[test]
    fn a_constructor_that_throws_is_one_state_with_one_scenario() {
        let graph = explore_lru(
            &[-1, 2],
            &["a"],
            Bounds {
                states: 1000,
                depth: 10,
            },
        );
        let failed: Vec<&State> = graph.states.iter().filter(|s| s.failed.is_some()).collect();
        assert_eq!(failed.len(), 1);
        let scenarios = graph.scenarios();
        assert_eq!(
            scenarios
                .iter()
                .filter(|s| s["ctor"] == json!([-1]))
                .collect::<Vec<_>>(),
            vec![&json!({ "class": "Lru", "ctor": [-1], "calls": [] })]
        );
    }

    #[test]
    fn calls_the_original_could_not_be_recorded_on_are_left_out() {
        let mut run = |cases: &[Value]| {
            Ok(simulate(cases)
                .into_iter()
                .zip(cases)
                .map(|(line, case)| {
                    let calls = case["calls"].as_array().unwrap();
                    let bad = calls
                        .last()
                        .is_some_and(|c| c["args"][0] == "b" && c["method"] == "get");
                    if bad { None } else { line }
                })
                .collect())
        };
        let graph = explore(
            "Lru",
            lru_domain(&[2], &["a", "b"]),
            Bounds {
                states: 1000,
                depth: 10,
            },
            &mut run,
        )
        .unwrap();
        assert!(graph.unrecorded > 0);
        assert!(graph.scenarios().iter().all(|s| {
            s["calls"]
                .as_array()
                .unwrap()
                .last()
                .is_none_or(|c| !(c["args"][0] == "b" && c["method"] == "get"))
        }));
    }

    #[test]
    fn domains_share_small_values_and_keep_every_literal() {
        let p = |name: &str, ts_type: &str, optional: bool| Param {
            name: name.into(),
            ts_type: ts_type.into(),
            optional,
            ..Default::default()
        };
        let class = ExportedClass {
            name: "Sorter".into(),
            file: "s.ts".into(),
            line: 1,
            constructor: vec![p("capacity", "number", false)],
            methods: vec![
                crate::ts::exports::ExportedFn {
                    name: "put".into(),
                    params: vec![
                        p("key", "string", false),
                        p("order", "'asc' | 'desc'", true),
                    ],
                    ..Default::default()
                },
                crate::ts::exports::ExportedFn {
                    name: "has".into(),
                    params: vec![p("key", "string", false)],
                    ..Default::default()
                },
            ],
            blocker: None,
        };
        let d = domain(&class, &[], None, &[], &Values::default());
        assert_eq!(
            d.ctors,
            vec![vec![json!(0.0)], vec![json!(1.0)], vec![json!(2.0)]]
        );
        let has: Vec<&Call> = d.calls.iter().filter(|c| c.method == "has").collect();
        assert_eq!(has.len(), 3);
        let put: Vec<Vec<Value>> = d
            .calls
            .iter()
            .filter(|c| c.method == "put")
            .map(|c| c.args.clone())
            .collect();
        assert_eq!(put.len(), CALLS_PER_METHOD);
        assert!(put.contains(&vec![json!("a"), json!("asc")]));
        assert!(put.iter().any(|a| a.get(1) == Some(&json!("desc"))));
        assert!(
            put.iter().any(|a| a.len() == 1),
            "the optional argument is left out: {put:?}"
        );
        let given = vec![
            json!({ "class": "Sorter", "ctor": [10], "calls": [{ "method": "has", "args": ["zebra"] }] }),
        ];
        let d = domain(&class, &[], None, &given, &Values::default());
        assert_eq!(d.ctors[0], vec![json!(10)]);
        assert_eq!(
            d.calls.iter().find(|c| c.method == "has").unwrap().args,
            vec![json!("zebra")]
        );
    }

    #[test]
    fn deeply_nested_object_arguments_take_one_pass_per_level() {
        let mut text = String::from("number");
        for _ in 0..40 {
            text = format!("{{ a: {text}; b?: string }}");
        }
        let values = small(&shape::parse(&text), &[], 0, &Values::default());
        assert_eq!(values.len(), 2, "{values:?}");
        assert!(values[1]["b"].is_string(), "{values:?}");
    }

    #[test]
    fn fresh_values_come_from_the_seed_and_change_the_domain() {
        let a = Values::fresh(1);
        assert_eq!(a, Values::fresh(1));
        assert!((2..40).any(|seed| Values::fresh(seed) != a));
        assert!((0..40).any(|seed| Values::fresh(seed).strings != Values::default().strings));
        for v in (0..40).map(Values::fresh) {
            assert_eq!((v.strings.len(), v.ints.len(), v.floats.len()), (3, 3, 3));
            assert!(
                v.strings
                    .iter()
                    .all(|s| FRESH_STRINGS.contains(&s.as_str()))
            );
            assert!(v.ints.iter().all(|i| FRESH_INTS.contains(i)));
            let mut ints = v.ints.clone();
            ints.dedup();
            ints.sort_unstable();
            ints.dedup();
            assert_eq!(ints.len(), 3, "{v:?}");
        }
        let class = ExportedClass {
            name: "Box".into(),
            file: "b.ts".into(),
            line: 1,
            constructor: vec![Param {
                name: "size".into(),
                ts_type: "number".into(),
                ..Default::default()
            }],
            methods: Vec::new(),
            blocker: None,
        };
        let fresh: Vec<Vec<Value>> = a.floats.iter().map(|f| vec![json!(f)]).collect();
        assert_eq!(domain(&class, &[], None, &[], &a).ctors, fresh);
        assert_eq!(
            domain(&class, &[], None, &[], &Values::default()).ctors,
            vec![vec![json!(0.0)], vec![json!(1.0)], vec![json!(2.0)]]
        );
    }

    #[test]
    fn settings_name_real_classes_and_methods() {
        let dir = std::env::temp_dir().join(format!(
            "rust-anything-explore-settings-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let classes = vec![ExportedClass {
            name: "Lru".into(),
            file: "s.ts".into(),
            line: 1,
            constructor: Vec::new(),
            methods: vec![crate::ts::exports::ExportedFn {
                name: "get".into(),
                ..Default::default()
            }],
            blocker: None,
        }];
        std::fs::write(
            dir.join(SETTINGS),
            r#"{"Lru": {"calls": {"get": [[]]}, "states": 5}}"#,
        )
        .unwrap();
        let s = load_settings(&dir, &classes).unwrap();
        assert_eq!(s["Lru"].states, Some(5));
        std::fs::write(dir.join(SETTINGS), r#"{"Lru": {"calls": {"put": [[]]}}}"#).unwrap();
        let e = load_settings(&dir, &classes).unwrap_err().to_string();
        assert!(e.contains("`put` is not a method of Lru"), "{e}");
        std::fs::write(dir.join(SETTINGS), r#"{"Cache": {}}"#).unwrap();
        let e = load_settings(&dir, &classes).unwrap_err().to_string();
        assert!(e.contains("`Cache` is not a class"), "{e}");
        std::fs::write(dir.join(SETTINGS), r#"{"Lru": {"depht": 3}}"#).unwrap();
        assert!(load_settings(&dir, &classes).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn read_back_pairs_lines_with_the_cases_asked_even_when_some_are_missing() {
        let cases = vec![
            json!({ "class": "A", "ctor": [1.0], "calls": [] }),
            json!({ "class": "A", "ctor": [2.0], "calls": [] }),
            json!({ "class": "A", "ctor": [3.0], "calls": [] }),
        ];
        let text = "{\"class\":\"A\",\"ctor\":[1],\"calls\":[],\"results\":[{\"ok\":true}]}\n\
                    {\"class\":\"A\",\"ctor\":[3],\"calls\":[],\"results\":[{\"ok\":true}]}\n";
        let found = read_back(&cases, text, false);
        assert!(found[0].is_some() && found[1].is_none() && found[2].is_some());
    }

    #[test]
    fn python_lines_are_paired_with_the_case_whose_numbers_they_repeat_exactly() {
        let cases = vec![
            json!({ "class": "A", "ctor": [1], "calls": [] }),
            json!({ "class": "A", "ctor": [1.0], "calls": [] }),
        ];
        let text =
            "{\"class\": \"A\", \"ctor\": [1.0], \"calls\": [], \"results\": [{\"ok\": true}]}\n";
        let found = read_back(&cases, text, true);
        assert!(found[0].is_none() && found[1].is_some(), "{found:?}");
        let found = read_back(&cases, text, false);
        assert!(found[0].is_some() && found[1].is_none(), "{found:?}");
    }
}
