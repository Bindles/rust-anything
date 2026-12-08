//! MCP server over stdio: every step as a tool, for any agent.
//!
//! Newline-delimited JSON-RPC 2.0, as the MCP stdio transport specifies. The protocol surface
//! is small (initialize, server/discover, tools/list, tools/call, prompts/list, prompts/get, ping,
//! progress and cancellation), so it is implemented directly on serde_json instead of pulling in
//! an SDK. Clients of 2026-07-28 send no `initialize`: each request carries its version in
//! `_meta`, and its result says `resultType` and names the server.
//!
//! Each tools/call runs on its own thread, so ping and notifications/cancelled are answered
//! while a long call runs; one writer thread owns stdout and writes whole lines. A cancelled
//! call has the processes it started killed, and the end of input waits a little for cancelled
//! calls to stop.

use std::collections::HashMap;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use serde_json::{Value, json};

use crate::{analyze, app, bridge, delivery, front_door, gate, harness, lift, obligations, shadow};

const PROTOCOL_VERSION: &str = "2025-06-18";
const SUPPORTED_PROTOCOL_VERSIONS: &[&str] = &[PROTOCOL_VERSION, "2025-03-26", "2024-11-05"];
/// The revision without `initialize`, whose requests carry the version in `_meta`.
const STATELESS_PROTOCOL_VERSION: &str = "2026-07-28";
const VERSION_KEY: &str = "io.modelcontextprotocol/protocolVersion";
const CAPABILITIES_KEY: &str = "io.modelcontextprotocol/clientCapabilities";
const SERVER_INFO_KEY: &str = "io.modelcontextprotocol/serverInfo";
const INSTRUCTIONS: &str = "Rewrite TypeScript/JavaScript, Python, C, Go, Ruby, Java, Kotlin, PHP, C#, \
    PowerShell or Swift apps in Rust, one verified piece at a time. Loop per unit: analyze -> bridge -> \
    record -> (port src/port.rs) -> build -> diff -> shadow (skip for PHP, C#, PowerShell, \
    and Swift) -> gate. Never mark a port done before gate passes. Read rust/RULES.md (`rules`) \
    before porting; when the user corrects behavior, add it with `rules`.";

pub fn serve() -> Result<()> {
    serve_io(std::io::stdin().lock(), std::io::stdout())
}

/// In-flight tools/call requests by id, each with its cancellation.
type Running = Arc<Mutex<HashMap<String, Arc<Cancel>>>>;

/// How long the server, at the end of its input, waits for cancelled calls to stop before it
/// exits.
const CANCELLED_GRACE: Duration = Duration::from_secs(5);

/// One tools/call's cancellation: the flag `notifications/cancelled` sets, and the process
/// groups the call started, which a cancellation kills.
#[derive(Default)]
struct Cancel {
    flag: AtomicBool,
    groups: Mutex<Vec<u32>>,
}

impl Cancel {
    fn cancel(&self) {
        self.flag.store(true, Ordering::SeqCst);
        for &pid in lock(&self.groups).iter() {
            crate::process::kill_group(pid);
        }
    }

    fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::SeqCst)
    }
}

thread_local! {
    static CURRENT: std::cell::RefCell<Option<Arc<Cancel>>> = const { std::cell::RefCell::new(None) };
}

fn current() -> Option<Arc<Cancel>> {
    CURRENT.with(|c| c.borrow().clone())
}

/// The tools/call this thread runs, to hand to the threads it starts.
#[derive(Clone)]
pub(crate) struct Call(Option<Arc<Cancel>>);

pub(crate) fn this_call() -> Call {
    Call(current())
}

impl Call {
    /// Runs `f` on this thread as part of the call: [`cancelled`] and [`track`] see it.
    pub(crate) fn enter<R>(&self, f: impl FnOnce() -> R) -> R {
        let before = CURRENT.with(|c| c.replace(self.0.clone()));
        let out = f();
        CURRENT.with(|c| *c.borrow_mut() = before);
        out
    }
}

/// Whether the tools/call this thread runs was cancelled: long work checks it and stops.
pub fn cancelled() -> bool {
    current().is_some_and(|c| c.is_cancelled())
}

/// Kills the process group `pid` leads (a child started with `process_group(0)`) when the
/// tools/call this thread runs is cancelled, at once when it already is, until the guard drops
/// (after the child was waited for).
pub fn track(pid: u32) -> Tracked {
    let Some(cancel) = current() else {
        return Tracked(None);
    };
    lock(&cancel.groups).push(pid);
    if cancel.is_cancelled() {
        crate::process::kill_group(pid);
    }
    Tracked(Some((cancel, pid)))
}

/// See [`track`].
pub struct Tracked(Option<(Arc<Cancel>, u32)>);

impl Drop for Tracked {
    fn drop(&mut self) {
        if let Some((cancel, pid)) = &self.0 {
            lock(&cancel.groups).retain(|p| p != pid);
        }
    }
}

#[cfg(test)]
pub(crate) fn as_call() -> TestCall {
    let cancel = Arc::new(Cancel::default());
    CURRENT.with(|c| *c.borrow_mut() = Some(cancel.clone()));
    TestCall(cancel)
}

#[cfg(test)]
pub(crate) struct TestCall(Arc<Cancel>);

#[cfg(test)]
impl TestCall {
    pub(crate) fn canceller(&self) -> impl FnOnce() + Send + 'static {
        let cancel = self.0.clone();
        move || cancel.cancel()
    }
}

#[cfg(test)]
impl Drop for TestCall {
    fn drop(&mut self) {
        CURRENT.with(|c| *c.borrow_mut() = None);
    }
}

fn serve_io(input: impl BufRead, output: impl Write + Send + 'static) -> Result<()> {
    let (tx, rx) = std::sync::mpsc::channel::<Value>();
    let writer = std::thread::spawn(move || -> std::io::Result<()> {
        let mut output = output;
        for message in rx {
            if message.is_null() {
                break;
            }
            let mut line = message.to_string();
            line.push('\n');
            output.write_all(line.as_bytes())?;
            output.flush()?;
        }
        Ok(())
    });
    let running = Running::default();
    let mut workers: Vec<(Arc<Cancel>, JoinHandle<()>)> = Vec::new();
    for line in input.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let request = match serde_json::from_str::<Value>(&line) {
            Ok(request) => request,
            Err(e) => {
                let _ = tx.send(error(Value::Null, -32700, &format!("parse error: {e}")));
                continue;
            }
        };
        match request["method"].as_str() {
            Some("tools/call") if request.get("id").is_some() => {
                workers.retain(|(_, worker)| !worker.is_finished());
                workers.push(spawn_call(request, tx.clone(), running.clone()));
            }
            Some("notifications/cancelled") => {
                let key = request["params"]["requestId"].to_string();
                if let Some(cancel) = lock(&running).get(&key) {
                    cancel.cancel();
                }
            }
            _ => {
                if let Some(response) = handle(&request) {
                    let _ = tx.send(response);
                }
            }
        }
    }
    let (cancelled, live): (Vec<_>, Vec<_>) =
        workers.into_iter().partition(|(c, _)| c.is_cancelled());
    for (_, worker) in live {
        let _ = worker.join();
    }
    let deadline = Instant::now() + CANCELLED_GRACE;
    for (cancel, worker) in cancelled {
        while !worker.is_finished() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
        if worker.is_finished() {
            let _ = worker.join();
        } else {
            cancel.cancel();
        }
    }
    let _ = tx.send(Value::Null);
    writer
        .join()
        .map_err(|_| anyhow::anyhow!("the MCP writer thread panicked"))??;
    Ok(())
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Runs one tools/call on its own thread. A cancelled request gets no response and no further
/// progress; the check and the send happen under the `running` lock, so a cancellation lands
/// either before the response (nothing is sent) or after it (the request is already gone).
fn spawn_call(
    request: Value,
    tx: Sender<Value>,
    running: Running,
) -> (Arc<Cancel>, JoinHandle<()>) {
    let key = request["id"].to_string();
    let cancelled = Arc::new(Cancel::default());
    lock(&running).insert(key.clone(), cancelled.clone());
    let flag = cancelled.clone();
    let worker = std::thread::spawn(move || {
        CURRENT.with(|c| *c.borrow_mut() = Some(flag.clone()));
        let token = progress_token(&request);
        let name = request["params"]["name"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        if let Some(token) = &token {
            let _ = tx.send(progress(token, 0, &format!("running {name}")));
        }
        let response = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| handle(&request)))
            .unwrap_or_else(|_| {
                Some(error(
                    request["id"].clone(),
                    -32603,
                    &format!("tool `{name}` panicked"),
                ))
            });
        let mut running = lock(&running);
        if running.get(&key).is_some_and(|f| Arc::ptr_eq(f, &flag)) {
            running.remove(&key);
        }
        if flag.is_cancelled() {
            return;
        }
        if let Some(token) = &token {
            let failed = response
                .as_ref()
                .is_none_or(|r| r["result"]["isError"] != false);
            let done = if failed { "failed" } else { "finished" };
            let _ = tx.send(progress(token, 1, &format!("{name} {done}")));
        }
        if let Some(response) = response {
            let _ = tx.send(response);
        }
    });
    (cancelled, worker)
}

/// The result of a tool that ran. A verdict that says no is a failed call, not a successful one
/// with `passed: false` inside: clients that read `isError` see it, and `verdict` and `ok` say it
/// in the structured result for the tools that have one.
fn tool_result(name: &str, mut value: Value) -> Value {
    let failed = verdict_failed(name, &value);
    if let (Some(failed), Some(object)) = (failed, value.as_object_mut()) {
        object.insert(
            "verdict".into(),
            json!(if failed {
                "fail"
            } else if name == "go"
                && object.get("stage").and_then(Value::as_str) == Some("waiting_for_port")
            {
                // Nothing was checked yet: the port is still to be written.
                "pending"
            } else {
                "pass"
            }),
        );
        object.insert("ok".into(), json!(!failed));
    }
    // A tool held to the delivery budget sends the text the budget measured: compact JSON.
    let text = if delivery::has_summary(name) || name == "result" {
        serde_json::to_string(&value)
    } else {
        serde_json::to_string_pretty(&value)
    };
    json!({
        "content": [{ "type": "text", "text": text.unwrap_or_default() }],
        "structuredContent": value,
        "isError": failed == Some(true),
    })
}

/// Whether a tool that gives a verdict said no: `Some(true)` for a failed gate, a diff with
/// failing cases or an untrustworthy recording, a replay with failures, a refused lift, drift, a
/// `go` that stopped short of switching on; `None` for a tool with no verdict.
fn verdict_failed(name: &str, value: &Value) -> Option<bool> {
    Some(match name {
        "gate" => value["passed"] == false,
        "diff" => {
            value["failed"].as_u64().is_some_and(|n| n > 0)
                || value["batches"].as_array().is_some_and(|batches| {
                    batches.iter().any(|b| {
                        b["error"].is_string()
                            || b["failed"].as_u64().is_some_and(|n| n > 0)
                            || b["rank_failed"].as_u64().is_some_and(|n| n > 0)
                    })
                })
                || value["recording"]["problems"]
                    .as_array()
                    .is_some_and(|p| !p.is_empty())
        }
        "app_replay" => value["failures"].as_array().is_some_and(|f| !f.is_empty()),
        "app_lift" => value["lifted"] == false,
        "app_drift" => value["drifted"] == true,
        "go" => matches!(
            value["stage"].as_str(),
            Some("mismatch" | "gate_failed" | "slower" | "thin")
        ),
        _ => return None,
    })
}

/// `params._meta.progressToken` when it is a string or an integer, as the spec requires.
fn progress_token(request: &Value) -> Option<Value> {
    let token = &request["params"]["_meta"]["progressToken"];
    (token.is_string() || token.is_i64() || token.is_u64()).then(|| token.clone())
}

fn progress(token: &Value, done: u64, message: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "method": "notifications/progress",
        "params": { "progressToken": token, "progress": done, "total": 1, "message": message },
    })
}

/// The response to one JSON-RPC message; `None` for notifications.
pub fn handle(request: &Value) -> Option<Value> {
    let id = request.get("id").cloned();
    let method = request["method"].as_str().unwrap_or_default();
    let id = id?;
    let meta = &request["params"]["_meta"];
    let stateless =
        method != "initialize" && (method == "server/discover" || meta.get(VERSION_KEY).is_some());
    if stateless && let Some(refusal) = stateless_refusal(&id, meta) {
        return Some(refusal);
    }
    let result = match method {
        "initialize" => json!({
            "protocolVersion": request["params"]["protocolVersion"]
                .as_str()
                .filter(|v| SUPPORTED_PROTOCOL_VERSIONS.contains(v))
                .unwrap_or(PROTOCOL_VERSION),
            "capabilities": capabilities(),
            "serverInfo": server_info(),
            "instructions": INSTRUCTIONS,
        }),
        "server/discover" => fresh(json!({
            "supportedVersions": supported_versions(),
            "capabilities": capabilities(),
            "instructions": INSTRUCTIONS,
        })),
        "ping" => json!({}),
        "tools/list" => json!({ "tools": tools() }),
        "tools/call" => {
            let name = request["params"]["name"].as_str().unwrap_or_default();
            let args = &request["params"]["arguments"];
            match call(name, args) {
                Ok(value) => tool_result(name, value),
                Err(e) => {
                    let text = format!("{e:#}");
                    json!({
                        "content": [{ "type": "text", "text": text }],
                        "structuredContent": failure(&text, args),
                        "isError": true,
                    })
                }
            }
        }
        "prompts/list" => crate::mcp_prompts::list(),
        "prompts/get" => {
            let params = &request["params"];
            match crate::mcp_prompts::get(
                params["name"].as_str().unwrap_or_default(),
                &params["arguments"],
            ) {
                Ok(prompt) => prompt,
                Err(message) => return Some(error(id, -32602, &message)),
            }
        }
        "skills/list" => fresh(json!({ "skills": [skill_entry()] })),
        "skills/get" => {
            let uri = request["params"]["uri"].as_str().unwrap_or_default();
            if uri != format!("{SKILL_ROOT}SKILL.md") {
                return Some(error(id, -32602, &format!("no skill at `{uri}`")));
            }
            fresh(json!({ "skill": skill_entry() }))
        }
        "resources/list" => {
            json!({ "resources": crate::setup::SKILL_FILES.iter().map(|(file, _)| json!({
            "uri": format!("{SKILL_ROOT}{file}"),
            "name": format!("rust-anything/{file}"),
            "mimeType": "text/markdown",
        })).collect::<Vec<_>>() })
        }
        "resources/read" => {
            let uri = request["params"]["uri"].as_str().unwrap_or_default();
            let Some((_, text)) = uri
                .strip_prefix(SKILL_ROOT)
                .and_then(|file| crate::setup::SKILL_FILES.iter().find(|(f, _)| *f == file))
            else {
                let code = if stateless { -32602 } else { -32002 };
                return Some(error(id, code, &format!("resource not found: `{uri}`")));
            };
            fresh(
                json!({ "contents": [{ "uri": uri, "mimeType": "text/markdown", "text": text }] }),
            )
        }
        _ => return Some(error(id, -32601, &format!("unknown method `{method}`"))),
    };
    let result = if stateless {
        stateless_result(method, result)
    } else {
        result
    };
    Some(json!({ "jsonrpc": "2.0", "id": id, "result": result }))
}

fn capabilities() -> Value {
    json!({
        "tools": {},
        "prompts": {},
        "resources": {},
        "extensions": { "io.modelcontextprotocol/skills": {} },
    })
}

fn server_info() -> Value {
    json!({ "name": "rust-anything", "version": env!("CARGO_PKG_VERSION") })
}

/// Every version this server speaks, the stateless one first.
fn supported_versions() -> Vec<&'static str> {
    std::iter::once(STATELESS_PROTOCOL_VERSION)
        .chain(SUPPORTED_PROTOCOL_VERSIONS.iter().copied())
        .collect()
}

/// The error for a stateless request whose `_meta` lacks a field 2026-07-28 requires (`-32602`)
/// or names a version this server does not speak (`-32022`, with the versions it does).
fn stateless_refusal(id: &Value, meta: &Value) -> Option<Value> {
    let Some(version) = meta[VERSION_KEY].as_str() else {
        return Some(error(
            id.clone(),
            -32602,
            &format!("`params._meta` has no `{VERSION_KEY}` string"),
        ));
    };
    if !meta[CAPABILITIES_KEY].is_object() {
        return Some(error(
            id.clone(),
            -32602,
            &format!("`params._meta` has no `{CAPABILITIES_KEY}` object"),
        ));
    }
    let supported = supported_versions();
    if supported.contains(&version) {
        return None;
    }
    Some(json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {
            "code": -32022,
            "message": "Unsupported protocol version",
            "data": { "supported": supported, "requested": version },
        },
    }))
}

/// A stateless request's result: `resultType`, the server's name in `_meta`, and the cache
/// fields on the results 2026-07-28 lets a client cache.
fn stateless_result(method: &str, mut result: Value) -> Value {
    if matches!(
        method,
        "tools/list" | "prompts/list" | "resources/list" | "resources/read"
    ) {
        result = fresh(result);
    }
    result["resultType"] = json!("complete");
    result["_meta"][SERVER_INFO_KEY] = server_info();
    result
}

/// Where the workflow skill's files live for the MCP skills extension.
const SKILL_ROOT: &str = "skill://rust-anything/";

/// A result with the cache fields the skills extension and 2026-07-28 require.
fn fresh(mut result: Value) -> Value {
    result["resultType"] = json!("complete");
    result["ttlMs"] = json!(300_000);
    result["cacheScope"] = json!("public");
    result
}

fn skill_digest(text: &str) -> String {
    use sha2::{Digest, Sha256};
    let hash = Sha256::digest(text.as_bytes());
    let hex: String = hash.iter().map(|b| format!("{b:02x}")).collect();
    format!("sha256:{hex}")
}

/// The skill's `skills/list` entry: its frontmatter and every file with digest and size.
fn skill_entry() -> Value {
    let mut frontmatter = serde_json::Map::new();
    let header = crate::setup::SKILL
        .strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---").map(|(h, _)| h))
        .unwrap_or_default();
    for line in header.lines() {
        if let Some((key, value)) = line.split_once(':') {
            frontmatter.insert(key.trim().into(), json!(value.trim()));
        }
    }
    json!({
        "uri": format!("{SKILL_ROOT}SKILL.md"),
        "frontmatter": frontmatter,
        "resources": crate::setup::SKILL_FILES.iter().map(|(file, text)| json!({
            "uri": format!("{SKILL_ROOT}{file}"),
            "digest": skill_digest(text),
            "size": text.len(),
        })).collect::<Vec<_>>(),
    })
}

fn error(id: Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

/// One kind of tool failure: a stable code, whether the same call may succeed when retried,
/// and the next step, where `{path}` is the call's crate, repo or root and `{app}` the
/// `rust/app` folder inside a `repo`.
struct FailureKind {
    code: &'static str,
    retryable: bool,
    matches: fn(&str) -> bool,
    next: Option<&'static str>,
    /// The next step when the path came from `repo`: the app tools build `{app}`, which
    /// `rust-anything build {path}` cannot build.
    next_for_repo: Option<&'static str>,
}

/// Checked in order; the first match wins, `failed` otherwise.
const FAILURES: &[FailureKind] = &[
    // An argument of the wrong type (`opt_string`, `req_string`, `opt_u64`): checked first, since the
    // value it quotes may contain text another rule matches, such as "still running after".
    FailureKind {
        code: "invalid_arguments",
        retryable: false,
        // A combination the server refuses itself (`partial` with `force`, `device` without
        // `profile`) is the same kind of mistake as a value of the wrong type: the call needs its
        // arguments fixed, not a retry (issue #1471).
        matches: |t| {
            // A timeout is its own kind even when the command it quotes holds these words
            // (review of #1516).
            t.starts_with('`')
                && !t.contains('\n')
                // Only after the quoted command, so a value that merely reads like a timeout
                // inside the arguments still classifies as what it is (review of #1516).
                && !t.split('`').nth(2).is_some_and(|rest| {
                    rest.trim_start().starts_with("is still running after")
                })
                && (t.contains("` must be ")
                    || t.contains("` needs `")
                    || t.contains("cannot be combined with")
                    || t.contains("` does not combine with `")
                    || t.contains("` covers ")
                    || t.contains("` is not available for ")
                    || t.contains("` only applies to ")
                    || t.contains("needs profile")
                    || t.contains("need profile"))
        },
        next: None,
        next_for_repo: None,
    },
    // A folder with crates under `rust/` (the repository root): `Manifest::missing` names them
    // and the command to rerun, so `next` is not `bridge`, which would make a second crate
    // (issue #1590). Ahead of the rules that match free text, since the crate names it lists
    // could contain their words ("no recorded cases", "still running after").
    FailureKind {
        code: "not_bridged",
        retryable: false,
        matches: |t| {
            t.starts_with("no rust-anything.json in ") && t.contains(crate::bridge::PASS_THE_CRATE)
        },
        next: None,
        next_for_repo: None,
    },
    // Before the other substantive rules: a refusal of `app_lift` also lists other blockers
    // (replay, gate) whose text could look like another entry; this one is recognised by the very
    // sentences `lift` writes for the registry, not by a copy. It comes after `invalid_arguments`,
    // which reads a single line and quotes the refused value as is.
    FailureKind {
        code: "obligations_open",
        retryable: false,
        matches: |t| t.lines().any(lift::is_obligation_blocker),
        next: Some("rust-anything obligations {path} --check"),
        next_for_repo: None,
    },
    // `diff`'s watchdog stopped the port on one case: the same call loops on it again, and the
    // limit is the case's, not the command's (review of the Maskito port). Ahead of `timed_out`,
    // whose words the message also holds.
    FailureKind {
        code: "case_timed_out",
        retryable: false,
        matches: |t| t.contains(crate::harness::DIFF_STOPPED),
        next: Some(
            "fix the port on the case the message names; if it is only slow there, set RUST_ANYTHING_CASE_TIMEOUT (seconds) higher",
        ),
        next_for_repo: None,
    },
    FailureKind {
        code: "timed_out",
        retryable: true,
        matches: |t| t.contains("still running after"),
        next: Some(
            "retry; if it times out again, restart the MCP server with RUST_ANYTHING_COMMAND_TIMEOUT set higher",
        ),
        next_for_repo: None,
    },
    FailureKind {
        code: "no_recording",
        retryable: false,
        matches: |t| {
            ((t.contains("no recorded cases") || t.contains("no cases in"))
                && t.contains("app record` first"))
                || (t.contains("rust-anything app record ") && t.contains(" -- <command>` first"))
        },
        next: Some("rust-anything app record {path} -- <command that runs the original>"),
        next_for_repo: None,
    },
    FailureKind {
        code: "no_recording",
        retryable: false,
        // The sentence in front of the hint differs per site and the hint does not: `bench`, `diff`
        // and `enable --partial` say "no cases.jsonl in ... (run `rust-anything record` first)"
        // while the rest say "no recorded cases", and this rule listed only the second, so MCP
        // `diff` on a crate that has a manifest and no recording answered `failed` with no next
        // step where the CLI has said `not_recorded` all along. Matching the hint covers every site
        // that writes it, the three above included.
        matches: |t| {
            // The hint ends the message, so a crate path that happens to read like it is not
            // mistaken for it (reviews of #1645 and #1766).
            t.contains("no recorded cases")
                || t.trim_end().ends_with("(run `rust-anything record` first)")
        },
        next: Some("rust-anything record {path}"),
        next_for_repo: None,
    },
    FailureKind {
        code: "stale_recording",
        retryable: false,
        matches: crate::recording::is_stale_problem,
        next: Some("rust-anything record {path}"),
        next_for_repo: None,
    },
    FailureKind {
        code: "stale_build",
        retryable: false,
        matches: |t| t.contains("is older than the crate's sources"),
        next: Some("rust-anything build {path}"),
        next_for_repo: None,
    },
    FailureKind {
        code: "not_built",
        retryable: false,
        matches: |t| t.contains("no built library in") && t.contains("run `rust-anything build"),
        next: Some("rust-anything build {path}"),
        next_for_repo: None,
    },
    FailureKind {
        code: "missing_tool",
        retryable: false,
        matches: |t| t.contains("` not found") && t.contains("`rust-anything doctor`"),
        next: Some("rust-anything doctor"),
        next_for_repo: None,
    },
    FailureKind {
        code: "build_failed",
        retryable: false,
        matches: |t| t.contains("cargo build") && t.contains("failed"),
        next: Some("fix the compiler errors in the message, then rust-anything build {path}"),
        next_for_repo: Some("fix the compiler errors in the message; they are in {app}"),
    },
    FailureKind {
        code: "invalid_arguments",
        retryable: false,
        matches: |t| t.starts_with("missing `") && !t.contains('\n') && !t.contains(": "),
        next: None,
        next_for_repo: None,
    },
    FailureKind {
        code: "unknown_tool",
        retryable: false,
        matches: |t| t.starts_with("unknown tool `"),
        next: Some("call tools/list for the tool names"),
        next_for_repo: None,
    },
    FailureKind {
        code: "cases_mismatch",
        retryable: false,
        // `enable` inserts ` (custom batch index differs)` before the `;`, so the two halves are
        // matched separately (review of #1513).
        matches: |t| {
            t.contains("recorded cases match") && t.contains("switch it on once they all do")
        },
        next: Some("rust-anything diff {path}"),
        next_for_repo: None,
    },
    // `Manifest::missing` ends both of its sentences with this hint, and `error_code` names them
    // `not_bridged` before it looks at `not_found`; `bench`, `report` and `refresh` reach them with
    // a crate that was never bridged, so `not_found` below must not take them first.
    FailureKind {
        code: "not_bridged",
        retryable: false,
        // `Manifest::load` appends the same hint to a read error, which is a different problem
        // (the manifest is there and cannot be parsed), so only the two "missing" sentences count
        // (review of #1561).
        matches: |t| {
            t.contains("run `rust-anything bridge` first")
                && (t.contains("no rust-anything.json in") || t.contains("no folder "))
        },
        // `bridge` takes the repository and a unit id; the hint names both (review of #1561).
        next: Some("rust-anything bridge <root> <unit>"),
        next_for_repo: None,
    },
    // Last: "no folder" and "No such file or directory" are what is left when nothing more
    // specific recognised the message, so this entry goes after all of them (issue #1470).
    // A kept result that expired, was removed or changed: the tool that gave it runs again.
    FailureKind {
        code: "result_not_kept",
        retryable: false,
        matches: |t| t.starts_with("no kept result") || t.starts_with("the kept result"),
        next: Some(
            "Run the tool that gave the result id again, or call it with `detail: \"complete\"` for everything at once.",
        ),
        next_for_repo: None,
    },
    FailureKind {
        code: "not_found",
        retryable: false,
        matches: |t| t.starts_with("no folder") || t.contains("No such file or directory"),
        next: None,
        next_for_repo: None,
    },
];

/// The structuredContent of a failed tool call.
fn failure(text: &str, args: &Value) -> Value {
    let kind = FAILURES.iter().find(|k| (k.matches)(text));
    // The call's path, from the first of the arguments that carry one.
    let source = ["crate", "repo", "root"]
        .iter()
        .find_map(|key| args[*key].as_str().map(|value| (*key, value)));
    let path = source.map_or_else(
        || "<crate>".to_string(),
        |(_, value)| crate::app::cli_path(value),
    );
    // The app tools build the front door in `rust/app` of the repository they were given, so a
    // hint that names `{app}` fits them where one naming the unit crate does not.
    let app_dir = source
        .filter(|(key, _)| *key == "repo")
        .map_or_else(String::new, |(_, repo)| {
            crate::app::cli_path(Path::new(repo).join("rust").join("app"))
        });
    let next = kind.and_then(|k| match source {
        Some(("repo", _)) => k.next_for_repo.or(k.next),
        _ => k.next,
    });
    json!({
        "code": kind.map_or("failed", |k| k.code),
        "message": text,
        "retryable": kind.is_some_and(|k| k.retryable),
        "next": next.map(|hint| {
            // `{app}` only appears in the app tools' hint, so its replacement stays inside the
            // `repo` branch: a crate path that happens to contain `{app}` keeps its text (review
            // of #1552).
            let hint = hint.replace("{path}", &path);
            if app_dir.is_empty() {
                hint
            } else {
                hint.replace("{app}", &app_dir)
            }
        }),
    })
}

/// How a tool behaves, for the MCP tool annotations.
struct ToolMeta {
    name: &'static str,
    title: &'static str,
    read_only: bool,
    destructive: bool,
    idempotent: bool,
    open_world: bool,
    open_world_note: &'static str,
}

const fn meta(
    name: &'static str,
    title: &'static str,
    [read_only, destructive, idempotent, open_world]: [bool; 4],
) -> ToolMeta {
    ToolMeta {
        name,
        title,
        read_only,
        destructive,
        idempotent,
        open_world,
        open_world_note: "Runs the original's code or commands",
    }
}

impl ToolMeta {
    const fn note(mut self, note: &'static str) -> Self {
        self.open_world_note = note;
        self
    }
}

/// `[readOnly, destructive, idempotent, openWorld]` per tool. Tools that run the original's
/// code, test commands, cargo, the built port or formatters are open-world; app_lift, enable,
/// disable and go rewrite files the user wrote (enable puts a block in the original sources,
/// go enables), so a client that approves non-destructive tools by itself still asks.
///
/// "Runs cargo, the built port or formatters" is the test, not the tool's kind: `bridge` and
/// `refresh` format what they write with `rustfmt`, and with `gofmt` when the crate has a Go
/// module, and `enable` builds with cargo and loads the built module before it edits a source
/// file (the `shadow` gofmt, `build`'s cargo and `diff`'s port are open-world for the same
/// reasons), so a client that approves non-destructive tools by itself asks for these three too.
const TOOL_META: &[ToolMeta] = &[
    meta("analyze", "Analyze repository", [true, false, true, false]),
    meta("bridge", "Scaffold unit crate", [false, false, false, true])
        .note("Runs rustfmt and gofmt on the generated code"),
    meta("refresh", "Regenerate bindings", [false, false, true, true])
        .note("Runs rustfmt and gofmt on the generated code"),
    meta(
        "record",
        "Record original behavior",
        [false, false, false, true],
    ),
    meta(
        "explore",
        "Explore a class's states",
        [false, false, true, true],
    ),
    meta("build", "Build crate", [false, false, true, true]).note("Runs cargo"),
    meta(
        "diff",
        "Diff port against recording",
        [false, false, true, true],
    )
    .note("Runs the built port against recorded cases"),
    meta("profile", "Profile workload", [false, false, true, true]),
    meta(
        "go",
        "Port the hot path end to end",
        [false, true, false, true],
    ),
    meta("enable", "Switch a unit on", [false, true, true, true])
        .note("Runs cargo and the built module"),
    meta("disable", "Switch a unit off", [false, true, true, false]),
    meta("report", "Write a report card", [false, false, true, true]),
    meta("bench", "Benchmark port", [false, false, true, true]),
    meta(
        "fuzz",
        "Fuzz port against original",
        [false, false, false, true],
    ),
    meta(
        "shadow",
        "Generate shadow module",
        [false, false, false, true],
    )
    .note("Runs gofmt for generated Go modules"),
    meta(
        "gate",
        "Check definition of done",
        [false, false, true, true],
    ),
    meta(
        "selftest",
        "Check that diff and gate catch planted bugs",
        [false, false, true, true],
    ),
    meta("map", "Map the port", [true, false, true, false]),
    meta("rules", "Port rules", [false, false, true, false]),
    meta("log", "Read the audit log", [true, false, true, false]),
    meta("package", "Lay out packages", [false, false, true, false]),
    meta(
        "app_record",
        "Record whole app",
        [false, false, false, true],
    ),
    meta("app_replay", "Replay app cases", [false, false, true, true]),
    meta(
        "app_front_door",
        "Scaffold Rust front door",
        [false, false, false, true],
    ),
    meta("app_wire", "Wire unit into app", [false, false, true, true]),
    // Reads the kept result (and renews its age in the user cache); never the user's files.
    meta("result", "Read a kept result", [true, false, true, false]),
    meta(
        "obligations",
        "List what the original offers",
        [true, false, true, false],
    ),
    meta(
        "obligations_check",
        "Check what blocks the lift",
        [true, false, true, false],
    ),
    // Writes only with `write` or `inputs` (a file is created, never overwritten): not read-only,
    // nor idempotent (the second call with `inputs` refuses the file that is already there).
    meta(
        "obligations_fallbacks",
        "Sort the front door's fallbacks",
        [false, false, false, false],
    ),
    meta(
        "app_lift",
        "Lift to pure Rust app",
        [false, true, false, true],
    ),
    meta("app_drift", "Check app drift", [false, false, true, true]),
    meta("new", "Start a new app", [false, false, false, false]),
    meta(
        "spec_check",
        "Check app against spec",
        [false, false, true, true],
    )
    .note("Runs cargo and the built app against spec cases"),
];

fn tools() -> Value {
    let mut tools = tool_schemas();
    for tool in tools.as_array_mut().into_iter().flatten() {
        let name = tool["name"].as_str().unwrap_or_default();
        if let Some(m) = TOOL_META.iter().find(|m| m.name == name) {
            tool["title"] = json!(m.title);
            tool["annotations"] = json!({
                "title": m.title,
                "readOnlyHint": m.read_only,
                "destructiveHint": m.destructive,
                "idempotentHint": m.idempotent,
                "openWorldHint": m.open_world,
            });
            if m.open_world {
                tool["annotations"]["openWorldNote"] = json!(m.open_world_note);
            }
        }
    }
    tools
}

fn tool_schemas() -> Value {
    let crate_dir = json!({ "type": "string", "description": "Folder of the generated crate (holds rust-anything.json)." });
    json!([
        {
            "name": "analyze",
            "description": "Map a repository (TypeScript/JavaScript, Python, C, Go, Ruby, Java, Kotlin, PHP, C#, PowerShell or Swift): units, port order (waves), risks with file:line, bridge per unit, dependency-to-crate fit, and `start_here`: the best first ports.",
            "inputSchema": { "type": "object", "properties": {
                "root": { "type": "string", "description": "Repository root." },
                "lang": { "type": "string", "enum": ["ts", "python", "c", "go", "ruby", "java", "kotlin", "php", "csharp", "powershell", "swift"], "description": "Source language; detected from the repository when omitted." },
                "whole_app": { "type": "boolean", "description": "Plan a whole-app port: entry points and shape (cli, server, library), every dependency imported or declared with its crate and fit, pieces in port order (units that import each other together), and numbered decisions with a recommended answer for the grilling round." },
                "detail": { "type": "string", "enum": ["auto", "summary", "complete"], "description": "How much to give. `auto` (the default): the complete result when its JSON fits the delivery budget (32,768 bytes, about 11,000 tokens; RUST_ANYTHING_RESULT_BUDGET_BYTES sets it), otherwise its summary view with `delivery` facts, the complete result being kept for the `result` tool. `summary`: the summary view whatever the size. `complete`: everything in one answer whatever the size." },
            }, "required": ["root"] },
        },
        {
            "name": "bridge",
            "description": "Scaffold a Rust crate with stubs to port in src/port.rs. Generates napi-rs or wasm-bindgen bindings for TS/JS (with UTF-16 helpers for string offsets), PyO3 for Python, the C ABI for C, cgo for Go, a magnus extension for Ruby, JNI for Java and Kotlin, and a JSON dispatcher with wrappers for PHP, C#, PowerShell, and Swift. Never overwrites an existing folder. `kept` lists the exports that stay in the original, each with its file, line and reason: tell the user which stayed and why. Read the repository's port rules (`rules`) before writing the port.",
            "inputSchema": { "type": "object", "properties": {
                "root": { "type": "string", "description": "Repository root." },
                "unit": { "type": "string", "description": "Unit id from analyze, or a source file inside a unit to bridge on its own." },
                "kind": { "type": "string", "enum": ["napi", "wasm"], "description": "TS/JS units only; defaults to the plan's bridge. Other languages have their own bridge." },
                "out": { "type": "string", "description": "Crate folder; defaults to `<root>/rust/<name>`." },
                "name": { "type": "string", "description": "Crate name; defaults to `<unit>-rs`." },
                "force": { "type": "boolean", "description": "Bridge a unit the plan marks blocked or keep." },
                "keep": { "type": "array", "items": { "type": "string" }, "description": "Exports to keep in the source language: `name` or `name: reason`." },
                "batch": { "type": "array", "items": { "type": "string" }, "description": "Batch classes, `function:param`: the function runs over many `param` values kept in Rust, on all cores, in one call. A `<Function>Index` struct in port.rs replaces the default per-item loop." },
                "as_json": { "type": "array", "items": { "type": "string" }, "description": "TS/JS units: bridge type parameters the app only fills with data (`T` in `paginate<T>(items: T[])`) as JSON values instead of keeping the export in TS." },
                "allocator": { "type": "string", "enum": ["mimalloc", "rusty_alloc"], "description": "Global allocator for crates with batches. mimalloc (default) is C and leaves wasm alone; rusty_alloc is pure Rust (no C compiler) and also serves wasm." },
                "end_state": { "type": "string", "enum": ["replace", "bindings", "scaffold"], "description": "What the bindings are for once the port is done; ask the user before bridging. replace: the original is deleted after cut-over. bindings: callers keep importing it for good, so the bindings are public API. scaffold: the bindings are deleted at cut-over." },
            }, "required": ["root", "unit"] },
        },
        {
            "name": "refresh",
            "description": "Regenerate a crate's bindings and its language wrapper (the JS loader, the Python package or the generated wrapper file) from the signatures in src/port.rs, after changing them, adding any new batch classes. Never touches port.rs.",
            "inputSchema": { "type": "object", "properties": {
                "crate": crate_dir,
                "batch": { "type": "array", "items": { "type": "string" }, "description": "Batch classes to add, `function:param`: the function runs over many `param` values kept in Rust, on all cores, in one call. A `<Function>Index` struct in port.rs replaces the default per-item loop." },
            }, "required": ["crate"] },
        },
        {
            "name": "record",
            "description": "Run the original functions on generated edge-case inputs (non-ASCII, emoji, -0, NaN, ...) plus optional extra inputs, and save the results as cases.jsonl: the behavior the port must match.",
            "inputSchema": { "type": "object", "properties": {
                "crate": crate_dir,
                "count": { "type": "integer", "description": "Generated cases per function (default 200)." },
                "inputs": { "type": "string", "description": "JSONL file of extra cases: {\"fn\": name, \"args\": [...]}, plus \"kwargs\": {...} for Python and Ruby arguments passed by keyword." },
                "module": { "type": "string", "description": "JS only: import the original from this JS module instead of the TS source." },
                "resolve_from": { "type": "string", "description": "Resolve npm packages from this folder's node_modules." },
                "float_tolerance": { "type": "number", "description": "Numeric code: floats match when they differ by at most this times the larger magnitude (absolute below 1), e.g. 1e-9. Saved with the crate for diff and gate; 0 removes it. Above 1e-6 needs allow_large_tolerance: it forgives differences that are not rounding." },
                "allow_large_tolerance": { "type": "boolean", "description": "Allow a float_tolerance above 1e-6." },
                "ignore_key_order": { "type": "boolean", "description": "Compare objects regardless of key order, now and in every later diff, gate, enable and report; false saves the opposite." },
                "messages": { "type": "boolean", "description": "Compare error messages as well as error classes, now and in every later diff and gate. Off by default: a thrown error matches on its class only. false saves the opposite." },
                "node_args": { "type": "array", "items": { "type": "string" }, "description": "Extra arguments for node, e.g. [\"--import=tsx\"]." },
                "test_command": { "type": "array", "items": { "type": "string" }, "description": "TS/JS or Python: also record every call the original's own test suite makes to the unit's functions, e.g. [\"npx\", \"jest\"] or [\"pytest\"]. Runs in the original's folder." },
                "profile": { "type": "string", "enum": ["host", "android"], "description": "Record on this machine (default) or on a connected Android device (JVM crates)." },
                "device": { "type": "string", "description": "Android device serial; picked automatically when only one is connected." },
                "pin_clock": { "type": "boolean", "description": "TS/JS (napi) and Python: true pins the clock and random numbers while recording and diffing (`Date.now()`, `new Date()`, `Math.random`; `time.time`, `datetime.now`, `random`) to the values in pinned.json, and writes src/port/pinned.rs for the port to read them (`mod pinned;` in port.rs). Kept for later runs; false stops pinning." },
                "sandbox": { "type": "boolean", "description": "Run the original with no network, its repository read-only and a CPU limit and, on Linux only, a memory limit: bubblewrap on Linux, sandbox-exec on macOS. Fails when the tool is missing rather than recording unsandboxed. Not with test_command or profile android." },
                "allow_dropped": { "type": "integer", "description": "Let record leave out up to this many generated inputs it could not record (the original's result could not be encoded, or it ended the run). Default 0: record fails and keeps the old recording. gate then needs accept_dropped for the ones left out." },
                "explore_states": { "type": "integer", "description": "TS/JS and Python classes: explore up to this many distinct states of each class (default 100; 0 explores nothing). Every method is called in every state reached, and each transition is recorded followed by the calls that tell the state it reaches from every other state, so a port that answers right but lands in the wrong state fails diff. The result's `explored` lists states, transitions and scenarios per class." },
                "explore_depth": { "type": "integer", "description": "The longest call sequence state exploration follows (default 8)." },
            }, "required": ["crate"] },
        },
        {
            "name": "explore",
            "description": "Explore every state a class of the original reaches (TS/JS and Python), breadth first: from the constructor, call every method on small shared arguments in every state found. A state is the instance's own fields and what each call answers there. Returns each class's states (by the shortest call sequence that reaches them, with their fields), transitions, per-method coverage and which bound stopped the search, and the number of scenarios `record` adds for them. Reads `explore.json` in the crate for chosen arguments and bounds; leaves the recording as it was.",
            "inputSchema": { "type": "object", "properties": {
                "crate": crate_dir,
                "class": { "type": "string", "description": "Only this class." },
                "states": { "type": "integer", "description": "Stop after this many distinct states of a class (default 100)." },
                "depth": { "type": "integer", "description": "The longest call sequence to follow (default 8)." },
                "dot": { "type": "string", "description": "Also write the state graph as Graphviz DOT to this new file, in a folder that exists (an existing file is refused)." },
                "resolve_from": { "type": "string", "description": "Resolve npm packages the original imports from this folder's node_modules." },
                "sandbox": { "type": "boolean", "description": "Run the original as record's sandbox does: no network, its repository read-only and a CPU limit and, on Linux only, a memory limit." },
                "node_args": { "type": "array", "items": { "type": "string" }, "description": "Extra arguments for node, e.g. [\"--import=tsx\"]." },
            }, "required": ["crate"] },
        },
        {
            "name": "build",
            "description": "Build the crate: the napi-rs .node, wasm-bindgen output, Python extension or shared library. With `profile: \"android\"`, build the JNI library for Android ABIs into `jniLibs/` (needs the NDK and the Rust Android targets; returned as {ndk, api, libraries} instead of {artifact}).",
            "inputSchema": { "type": "object", "properties": {
                "crate": crate_dir,
                "profile": { "type": "string", "enum": ["host", "android"], "description": "Build for this machine (default) or for Android." },
                "abi": { "type": "array", "items": { "type": "string", "enum": ["arm64-v8a", "armeabi-v7a", "x86_64", "x86"] }, "description": "Android ABIs; defaults to arm64-v8a, armeabi-v7a and x86_64." },
                "api": { "type": "integer", "description": "Android API level (at least 26; default 26)." },
                "ndk": { "type": "string", "description": "Android NDK root; found from ANDROID_NDK_HOME or the SDK when omitted." },
                "jni_libs": { "type": "string", "description": "Where to install the Android libraries; defaults to `<crate>/jniLibs`." },
            }, "required": ["crate"] },
        },
        {
            "name": "diff",
            "description": "Replay cases.jsonl against the built Rust module and list mismatches. `comparison` says what was loosened (float tolerance, key order, known differences) and `recording` whether the recording can be trusted (changed original, edited cases, no fingerprint, dropped cases); a failed verdict sets isError and `verdict: \"fail\"`. With `profile: \"android\"`, replay on the device against the .so built for its ABI.",
            "inputSchema": { "type": "object", "properties": {
                "crate": crate_dir,
                "profile": { "type": "string", "enum": ["host", "android"], "description": "Diff on this machine (default) or on a connected Android device (JVM crates)." },
                "device": { "type": "string", "description": "Android device serial; picked automatically when only one is connected." },
                "jni_libs": { "type": "string", "description": "Android libraries folder to diff; defaults to `<crate>/jniLibs`." },
                "ignore_key_order": { "type": "boolean", "description": "Compare objects regardless of key order." },
                "module": { "type": "string", "description": "Test this JS module instead of the crate's `index.cjs`." },
                "node_args": { "type": "array", "items": { "type": "string" }, "description": "Extra arguments for node, e.g. [\"--import=tsx\"]." },
                "float_tolerance": { "type": "number", "description": "Floats match within this tolerance for this run (the one saved by record otherwise). Above 1e-6 needs allow_large_tolerance." },
                "allow_large_tolerance": { "type": "boolean", "description": "Allow a float_tolerance above 1e-6." },
                "redact": { "type": "boolean", "description": "Mismatches as shapes only: where they differ, types, lengths and hashes, never values or arguments; safe to paste into an issue or hand to another agent." },
            }, "required": ["crate"] },
        },
        {
            "name": "profile",
            "description": "Run a real workload (a command: node or python3 script, `go test -bench`, java, ruby) under the language's profiler and rank the repository's hot functions by inclusive time, with their callers, call counts and advice: what to port together, and which loops to batch (`bridge` with `batch`). Compiled JavaScript whose script names a source map (`//# sourceMappingURL=`, tsc's `sourceMap`) is reported at the TypeScript source and line the map gives; `source_maps` lists each such script with its sources, why one could not be used, and sources edited since the build. Profile before porting: leaf functions called one at a time are slower in Rust.",
            "inputSchema": { "type": "object", "properties": {
                "root": { "type": "string", "description": "Repository root." },
                "command": { "type": "array", "items": { "type": "string" }, "description": "The workload, run in root: [\"node\", \"bench.mjs\"]." },
                "lang": { "type": "string", "enum": ["ts", "python", "go", "java", "ruby"], "description": "Detected from the repository when omitted." },
            }, "required": ["root", "command"] },
        },
        {
            "name": "go",
            "description": "The hot-path loop in one call: profile the workload, pick the top portable function (the outermost loop; batched where profile says so), bridge it into `rust/<function>-rs`, record generated cases plus the calls the workload makes, write TASK.md, hand the port to `agent` (claude, codex, or a command reading the prompt on stdin), then build, diff and gate, and switch the unit on with `enable` only when every case matches, gate passes and `bench` shows it is not slower as its callers call it. Without `agent` it stops at `waiting_for_port`: port src/port.rs as TASK.md says and call go again; finished steps are kept. Returns the stage (waiting_for_port, thin, mismatch, gate_failed, slower, on, passed): `thin` means too few recorded cases to trust a port against; cases accepted through known-diffs.jsonl stop it at `mismatch`; `slower` means it matches but `bench` times it slower than the original as its callers call it, so it stays off; `on` means everything passed and the unit is switched on; `passed` means everything passed, but the caller still has to switch the unit with the shadow module (`next` says how) because this language is switched that way rather than by `enable`. Also returns the speedup, the pick, the steps and what to do next. TASK.md includes the repository's port rules (`rules`).",
            "inputSchema": { "type": "object", "properties": {
                "root": { "type": "string", "description": "Repository root." },
                "command": { "type": "array", "items": { "type": "string" }, "description": "The workload, run in root: [\"python3\", \"app.py\"]." },
                "agent": { "type": "string", "description": "claude, codex, or a command that reads a prompt on stdin. Omit to port it yourself." },
                "function": { "type": "string", "description": "Port this hot function instead of the profile's pick." },
                "lang": { "type": "string", "enum": ["ts", "python", "go", "java", "ruby"], "description": "Detected from the repository when omitted." },
                "count": { "type": "integer", "description": "Generated cases per function (default 200); fewer come out for untyped parameters, and the outcome says how many were generated and how many captured." },
                "rounds": { "type": "integer", "description": "Agent turns: the port, then one per failing diff or gate (default 3)." },
                "min_cases": { "type": "integer", "description": "Recorded cases that did not throw in the original, at least, before the port goes to the agent or is switched on (default 20); the stage is `thin` below it." },
            }, "required": ["root", "command"] },
        },
        {
            "name": "enable",
            "description": "Switch a ported TS/JS, Python or PowerShell unit on: one marked block in each original source file rebinds the unit's functions to the built Rust module, for every caller, with no import changed. `RUST_ANYTHING_MODE=old` or `RUST_ANYTHING_UNIT_<NAME>=original` runs the original for one run. Refuses while recorded cases differ unless `force`, `partial`, or `only` names functions that match, and, as `gate` does, while the recording is stale, edited, empty or missing cases for an export, or the port runs the original or holds recorded values; `force` goes past those too and says so in the result `notes` and the audit log.",
            "inputSchema": { "type": "object", "properties": {
                "crate": crate_dir,
                "only": { "type": "array", "items": { "type": "string" }, "description": "Switch on only these exported functions." },
                "partial": { "type": "boolean", "description": "Switch on only the functions whose recorded cases all match; leave the rest in the original." },
                "force": { "type": "boolean", "description": "Switch it on even when recorded cases differ." },
            }, "required": ["crate"] },
        },
        {
            "name": "disable",
            "description": "Switch a unit off: removes exactly the lines enable added, leaving the source files byte for byte as they were.",
            "inputSchema": { "type": "object", "properties": { "crate": crate_dir }, "required": ["crate"] },
        },
        {
            "name": "report",
            "description": "Write `<crate>/report/REPORT.md` and `card.svg` for a pull request or README: the unit, recorded cases matched (diff), speedup call included (bench), fallback rate, on or off, and the machine with its core count. Builds first; every number comes from this run.",
            "inputSchema": { "type": "object", "properties": {
                "crate": crate_dir,
                "out": { "type": "string", "description": "Output folder; defaults to `<crate>/report`." },
                "min_ms": { "type": "integer", "description": "Minimum measured time per function and side, in milliseconds (default 200)." },
                "node_args": { "type": "array", "items": { "type": "string" }, "description": "Extra arguments for node, e.g. [\"--import=tsx\"]." },
                "resolve_from": { "type": "string", "description": "Resolve npm packages the original imports from this folder's node_modules." },
            }, "required": ["crate"] },
        },
        {
            "name": "bench",
            "description": "Time the recorded cases on the original and on the built Rust module, bridge included; speedup below 1 means the port is slower as its callers call it. Returns the rows and a verdict with advice: ship, keep the slower functions, or port a bigger unit.",
            "inputSchema": { "type": "object", "properties": {
                "crate": crate_dir,
                "resolve_from": { "type": "string", "description": "Resolve npm packages the original imports from this folder's node_modules." },
                "min_ms": { "type": "integer", "description": "Minimum measured time per function and side, in milliseconds (default 200)." },
                "node_args": { "type": "array", "items": { "type": "string" }, "description": "Extra arguments for node, e.g. [\"--import=tsx\"]." },
            }, "required": ["crate"] },
        },
        {
            "name": "fuzz",
            "description": "Live differential test: generate fresh inputs from a new seed (the record generator, without the cases already recorded), run them through the original and the built port, and report mismatches the recording missed. Returns the seed to replay, counts and the first mismatches; `keep` appends mismatching (or all) fresh cases to cases.jsonl so the next diff and gate check them. Works wherever record and diff do on this machine (TS/JS, Python, C, Go, Ruby, Java, Kotlin, PHP, C#, PowerShell, Swift).",
            "inputSchema": { "type": "object", "properties": {
                "crate": crate_dir,
                "cases": { "type": "integer", "description": "Fresh cases per function (and scenarios per class) in each round (default 200)." },
                "seed": { "type": "integer", "description": "Seed of the first round; random when omitted (returned as `seed`). Later rounds count up from it." },
                "time": { "type": "number", "description": "Keep running new rounds until this many seconds have passed; one round when omitted." },
                "keep": { "type": "string", "enum": ["mismatches", "all"], "description": "Append the mismatching fresh cases, or all of them, to cases.jsonl." },
                "resolve_from": { "type": "string", "description": "Resolve npm packages the original imports from this folder's node_modules." },
                "sandbox": { "type": "boolean", "description": "Run the original in every round as record's sandbox does: no network, its repository read-only and a CPU limit and, on Linux only, a memory limit. Fails when bubblewrap (Linux) or sandbox-exec (macOS) is missing rather than fuzzing unsandboxed." },
                "generator": { "type": "string", "description": "Command that prints each round's inputs in record's --inputs format ({\"fn\": .., \"args\": [..]}, kwargs and class lines), in place of the built-in generator; it runs with RUST_ANYTHING_SEED and RUST_ANYTHING_CASES set, so a seed replays it. A non-zero exit or a bad line fails the run." },
                "explore_states": { "type": "integer", "description": "TS/JS and Python classes: in every round, explore up to this many distinct states of each class as record does, with argument values drawn from the round's seed (default 100; 0 explores nothing). Every transition is run followed by the calls that tell the state it reaches from every other state. The result's `explored` counts the fresh cases that came from it." },
                "explore_depth": { "type": "integer", "description": "The longest call sequence state exploration follows (default 8)." },
                "node_args": { "type": "array", "items": { "type": "string" }, "description": "Extra arguments for node, e.g. [\"--import=tsx\"]." },
            }, "required": ["crate"] },
        },
        {
            "name": "shadow",
            "description": "Generate a drop-in shadow (a TS or Python module, Go package, Ruby file, Java classes or C file) that runs the original and the Rust port side by side and reports mismatches. TS, Python, Go and Ruby read RUST_ANYTHING_MODE=old|shadow|new at runtime; Java and Kotlin read the JVM property -Drust-anything.mode=old|shadow|new; a C shadow has no switch and always returns the original's result. RUST_ANYTHING_UNIT_<NAME>=original sends one unit to the original, in every shadow but C.",
            "inputSchema": { "type": "object", "properties": { "crate": crate_dir, "out": { "type": "string", "description": "Where to write the module. The default depends on the language: `<crate>/shadow/<name>.shadow.ts` (TypeScript), `<crate>/shadow/<name>_shadow.py` (Python), `<crate>/shadow/<name>_shadow.c` (C), `<crate>/go/shadow/<pkg>.go` (Go), `<crate>/ruby/<lib>_shadow.rb` (Ruby), and a folder, `<crate>/java/`, for Java and Kotlin. PHP, C#, PowerShell and Swift have no shadow module yet and stop with an error." } }, "required": ["crate"] },
        },
        {
            "name": "map",
            "description": "Port map of a repository: each unit of the original with the crate that ports it, its functions in Rust and kept in the original, its cases and last diff, the whole app's glue (Rust only, or still handing cases to the original), the units not ported yet in the order analyze suggests, every port whose original changed since it was recorded (`changed_upstream`: re-record it and diff), and each port's last switch from the audit log (`last_change`). Read-only; the CLI's `map --write` saves it as rust/PORT_MAP.md.",
            "inputSchema": { "type": "object", "properties": {
                "repo": { "type": "string", "description": "Repository root, or a crate folder made by `bridge`." },
                "crates": { "type": "array", "items": { "type": "string" }, "description": "Folders with crates kept outside the repository." }
            }, "required": ["repo"] },
        },
        {
            "name": "log",
            "description": "The audit log of a repository (rust/audit.jsonl, append-only, committed with the port): every enable, disable, app_wire and app_lift, and each gate result, oldest first. Each entry has the UTC time, the command, the unit and crate, what changed (functions switched on or off, `forced: true` when switched on without matching cases, routes wired, units lifted), gate pass or fail with check and case counts, the rust-anything version and the repository's git commit. Read it to see what changed what runs in production, and when; it holds no user names or emails.",
            "inputSchema": { "type": "object", "properties": {
                "repo": { "type": "string", "description": "Repository root, or a crate folder made by `bridge`." }
            }, "required": ["repo"] },
        },
        {
            "name": "rules",
            "description": "Show the port rules every agent prompt includes (rust/RULES.md, committed with the port), or add one: behavior the port must keep exactly, learned from a correction. Read them before porting; when the user corrects how the port behaves, add the correction as a rule so every later unit and agent keeps it. An exact duplicate is skipped.",
            "inputSchema": { "type": "object", "properties": {
                "root": { "type": "string", "description": "Repository root, or a crate folder made by `bridge`." },
                "add": { "type": "array", "items": { "type": "string" }, "description": "Rules to append." }
            }, "required": ["root"] },
        },
        {
            "name": "package",
            "description": "Lay out installable packages for a gated port; writes files only, never builds other platforms or publishes. PyO3: a maturin project (abi3 wheel importable under the original module's name). CLI front door (`rust/app` of a Node CLI): a main npm package whose command runs `<name>-<platform>`'s front door binary, with the original pinned to its exact version as a dependency for every case the port hands back. napi: a main npm package whose loader picks `<name>-<platform>` from optionalDependencies and falls back to the original JS, one package per platform (this machine's binary copied in when built). wasm: one npm package with the built pkg/. PyO3 and napi also get a GitHub Actions workflow building macOS (arm64, x86_64), Linux (x86_64, aarch64) and Windows.",
            "inputSchema": { "type": "object", "properties": {
                "crate": crate_dir,
                "name": { "type": "string", "description": "Package name on npm or PyPI; defaults to the crate name." },
                "version": { "type": "string", "description": "Package version; defaults to the original package's." },
                "out": { "type": "string", "description": "Output folder; defaults to `<crate>/package`." },
                "fallback": { "type": "string", "description": "napi: module to load where no binary fits; defaults to the original file when it is plain JS that imports nothing." },
                "bin": { "type": "array", "items": { "type": "string" }, "description": "CLI front door: the commands the package installs; defaults to the package name without its scope." },
                "original": { "type": "string", "description": "CLI front door: the original npm package it falls back to, as `<name>@<version>`; defaults to the one in the repository's node_modules." },
                "dry_run": { "type": "boolean", "description": "List the files, write nothing." },
            }, "required": ["crate"] },
        },
        {
            "name": "gate",
            "description": "Definition of done: fmt, clippy -D warnings, cargo test, unsafe with SAFETY comments only, no unimplemented functions, build, API present, recorded behavior matches, held-out inputs (fresh ones from a new seed, recorded ones with one change, and each TS/JS or Python class explored again with values drawn from the seed) match the original (TypeScript/JavaScript napi and Python PyO3 ports; other languages skip the check with a note, and `held_out_cases: 0` turns it off), no recorded values hard-coded in the port, the port neither runs the original, starts any other program nor reads the recording, no tests or assertions removed since the last passing gate, and a recording that is the one `record` wrote (fingerprint present, original unchanged, no case edited, removed, dropped or missing for an export). `comparison` and `notes` say what the verdict leaned on (float tolerance, key order, known differences, accept_* flags, escape-hatch comments). A failed gate sets isError and `verdict: \"fail\"`.",
            "inputSchema": { "type": "object", "properties": {
                "crate": crate_dir,
                "node_args": { "type": "array", "items": { "type": "string" }, "description": "Extra arguments for node, e.g. [\"--import=tsx\"]." },
                "accept_known_diffs": { "type": "integer", "description": "Number of entries added to known-diffs.jsonl since the last passing gate, or, when the entries accept more than a tenth of the cases, the number of cases they accept. Without it, those fail the gate." },
                "accept_smaller_recording": { "type": "boolean", "description": "The recording has fewer cases than at the last passing gate, and that is meant." },
                "accept_dropped": { "type": "integer", "description": "record could not record this many generated cases and you have looked at them." },
                "held_out_cases": { "type": "integer", "minimum": 0, "description": "Fresh inputs per function (and as many perturbed recorded ones) the held-out check runs after behavior passes (default 50); 0 turns it off." },
                "held_out_seed": { "type": "integer", "minimum": 0, "description": "Draw the held-out inputs from this seed to replay a failing run (the failure prints it); the clock otherwise, on every run." },
            }, "required": ["crate"] },
        },
        {
            "name": "selftest",
            "description": "Check the checking: bridge and record a tiny built-in original in a scratch folder (TS/JS and Python, each when node or python is on PATH; other languages are listed as `not_run`), then plant deliberately wrong ports and tamper with the recording, and require `diff` or `gate` to refuse each one: a no-op port, an always-throws port, the wrong error type, a hard-coded table of the recorded results (also with every line marked `// recorded-literal:`), a port that exits the process, shells out to the original, includes cases.jsonl or prints extra output, a port that differs only outside the recording, deleted recorded-from.json or cases (also under a `legacy_recording` mark), added known-diffs entries and a raised float tolerance; one correct port must pass. Returns one row per planted bug (`caught`, `not-caught`, `known-gap`, `passed`, `failed` or `unexpected`, with the check that refused it) and `passed`; a documented known gap is reported but only fails the run with `strict`. Takes minutes: it builds real ports.",
            "inputSchema": { "type": "object", "properties": {
                "lang": { "type": "array", "items": { "type": "string" }, "description": "Languages to test (`ts`, `python`); every supported one whose toolchain is on PATH when omitted." },
                "keep": { "type": "boolean", "description": "Leave the scratch folder in place and return where it is." },
                "strict": { "type": "boolean", "description": "Fail on a documented known gap too, not only on a bug that should have been caught." },
                "only": { "type": "array", "items": { "type": "string" }, "description": "Run only the planted bugs with these ids (`hard-coded-table`, `delete-cases`, ...); all of them when omitted." },
            } },
        },
        {
            "name": "app_record",
            "description": "Record a whole CLI or server's behavior (with optional HTTP, SMTP and database effects): run the original on its own documented examples, an inputs file and semantic traps (non-ASCII and emoji, negative division, overflow, float extremes, map order), twice each. What differs between runs is reported by kind in `noise`: values (now [..] wildcards), order (lines compared in any order) and lines (a ... that matches anything): show every one to the user. Cases are trycmd files in `<repo>/rust/app-cases/` for CLIs (argv, stdin, env, files in; stdout, stderr, exit code, files out) or HTTP cases in `<repo>/rust/app-cases/http/`, with recorded effects alongside.",
            "inputSchema": { "type": "object", "properties": {
                "repo": { "type": "string", "description": "Repository root." },
                "run": { "type": "array", "items": { "type": "string" }, "description": "Command that runs the original, paths relative to repo: [\"python3\", \"cli.py\"]. Optional after the first record." },
                "inputs": { "type": "string", "description": "JSONL of extra cases: {\"name\", \"args\": [...], \"stdin\", \"env\": {...}, \"files\": {path: text}, \"remove\": [paths]}; `remove` deletes paths from the `fresh` copy before the case runs." },
                "normalize": { "type": "array", "items": { "type": "string" }, "description": "Normalizers: timestamps, uuids, key-order, or name=regex." },
                "name": { "type": "string", "description": "Name the app is invoked by in its docs." },
                "timeout": { "type": "integer", "description": "Seconds before a run is killed. Saved with the cases and used by replay; a later record keeps the saved one (30 seconds unless it was changed)." },
                "traps": { "type": "boolean", "description": "Add semantic-trap cases (default true)." },
                "http": { "type": "boolean", "description": "The app is a server: `run` starts it (it takes its port from PORT or {port}); cases are requests from curl lines in its docs, `inputs` ({\"name\", \"method\", \"path\", \"headers\", \"body\" | \"body_base64\" | \"body_file\"}) and traps. Inputs may include flow settings (expect_status, capture, response_refs) to use response IDs in later path segments. Pass `false` to drop a saved server recording and record as a CLI again." },
                "port": { "type": "integer", "description": "A port the server always listens on (implies http); 0 removes a saved fixed port." },
                "effects": { "type": "array", "items": { "type": "string" }, "description": "Record what leaves the process: \"http\" (a local sink set as HTTP_PROXY, http_proxy and RUST_ANYTHING_HTTP_SINK), \"smtp\" (a local mail server, SMTP_HOST and SMTP_PORT, recording decoded headers and MIME parts) and \"smtp-raw\" (raw MIME DATA). Each case stores what reached them, in order, and replay compares it." },
                "effect_env": { "type": "array", "items": { "type": "string" }, "description": "Point the app's own settings at a sink: VAR=http-url, VAR=smtp-host, VAR=smtp-port or VAR=smtp-url." },
                "effect_response": { "type": "array", "items": { "type": "string" }, "description": "Canned responses for the HTTP effect sink: \"METHOD /path=STATUS [BODY|@FILE]\" (e.g. \"POST /v1/charges=201 @fixtures/charge.json\", \"POST /hooks/*=500\"). Matched in order with `*` wildcards, falling back to `200 {}`. Enables the outbound HTTP effect (`effects: [\"http\"]`, not server mode); saved for replay." },
                "db_reset": { "type": "string", "description": "Shell command that resets the database before each case (each start for servers), run in the folder the case runs in; a script it names by a relative path with a script extension (.py, .sh, .js, .ts, .rb, .php, .pl, .ps1, .bat, .cmd, .sql and similar) is the repository's, while other relative paths, extensionless scripts included, are the case folder's. Cases then run one at a time." },
                "db_dump": { "type": "string", "description": "Shell command that prints the database's state (e.g. `sqlite3 app.db .dump`), run after each case or request in the folder the case runs in, and recorded with the effects." },
                "args": { "type": "array", "items": { "type": "string" }, "description": "Servers: arguments every start gets after its command, the original's and every build's ([\"db.json\"]). Non-empty implies http; saved. Pass `[]` to clear saved args." },
                "fresh": { "type": "array", "items": { "type": "string" }, "description": "Repository files or folders the app reads or writes (a project tree, a database file), snapshotted and copied into a fresh working directory before every case (CLIs) or start (servers); a CLI's removed files are compared too. Saved. Pass `[]` to clear saved paths." },
                "pace": { "type": "integer", "description": "Servers: milliseconds to wait after each response, for work the server does after answering (a file watcher). Implies http; saved and used by replay; 0 removes it." },
                "ready_timeout": { "type": "integer", "description": "Servers: seconds to wait for the port before giving up (default 60). Implies http; saved with the cases and used by replay and the front door; 0 restores the default." },
                "ready": { "type": "string", "description": "Servers: a request that says the app is ready once it answers 2xx, e.g. \"GET /health\", for a framework that opens its port before its routes work. Implies http; saved with the cases and used by replay and the front door." },
                "float_tolerance": { "type": "number", "description": "Numeric output: numbers match when they differ by at most this times the larger magnitude (absolute below 1), e.g. 1e-9. Saved with the cases; 0 removes it. Above 1e-6 needs allow_large_tolerance: it forgives differences that are not rounding." },
                "allow_large_tolerance": { "type": "boolean", "description": "Allow a float_tolerance above 1e-6." },
                "float_file": { "type": "array", "items": { "type": "string" }, "description": "Written files of raw floats, compared value by value within float_tolerance: `PATH=f32le` or `PATH=f64le`. Saved with the cases." },
                "sandbox": { "type": "boolean", "description": "Run the original with no network, the repository read-only and a CPU limit and, on Linux only, a memory limit: bubblewrap on Linux, sandbox-exec on macOS. Fails when the tool is missing rather than recording unsandboxed. On macOS loopback stays open for http and effects; on Linux they do not combine with it." },
            }, "required": ["repo"] },
        },
        {
            "name": "app_replay",
            "description": "Replay `<repo>/rust/app-cases/` against a build (the original, the front door, the final Rust binary): passed/total, fallback rate when the build reports it, and a report with a diff per failing case (rust/app-cases/replay-report.md).",
            "inputSchema": { "type": "object", "properties": {
                "repo": { "type": "string", "description": "Repository root." },
                "build": { "type": "string", "description": "Command line of the build to test; the original when omitted." },
                "port": { "type": "integer", "description": "Servers: the port the build always listens on; otherwise it gets a free one through PORT and {port}." },
                "timeout": { "type": "integer", "description": "Seconds before a run is killed (default: the one saved by `app record`, 30 seconds unless it was changed)." },
                "case": { "type": "string", "description": "Replay this case by name (a library: only this unit). HTTP flow cases also execute and check all earlier cases to restore their state." },
                "redact": { "type": "boolean", "description": "Write the report and return mismatches as shapes only (no outputs, arguments or request paths)." },
            }, "required": ["repo"] },
        },
        {
            "name": "app_front_door",
            "description": "Scaffold `<repo>/rust/app`, the Rust entry point for a CLI, server or library (wiring recorded effects too): for a CLI, a clap parser for the recorded commands and flags, every command running the original with the same argv, stdin and env (each fallback counted); for a server, an axum app that starts the original on a port of its own and proxies every route no unit answers; for a library, a Rust crate re-exporting each wired unit's port. Builds it and replays the cases: 100% passed at 100% fallback. A CLI or server needs app_record first; a library does not. Never overwrites rust/app.",
            "inputSchema": { "type": "object", "properties": {
                "repo": { "type": "string", "description": "Repository root." },
                "check": { "type": "boolean", "description": "Build and replay (default true)." },
                "library": { "type": "boolean", "description": "Treat the repository as a library even if it has a main: the front door is a Rust crate with the public API, re-exporting each wired unit's port. Found by default when there is no main and no server." },
                "commands": { "type": "array", "items": { "type": "string" }, "description": "Explicit CLI subcommands (skips command inference from recorded cases)." },
            }, "required": ["repo"] },
        },
        {
            "name": "app_wire",
            "description": "After a unit passes gate, hand its commands to its port.rs: adds the unit crate to rust/app as a library, writes a glue stub (`src/units/<unit>.rs`, yours to write: parse args, call `<crate>::port`, print what the original prints), regenerates the routing with a kill switch `RUST_ANYTHING_UNIT_<NAME>=original`, then builds and replays. Run it again after writing the glue: 100% passed and a lower fallback rate.",
            "inputSchema": { "type": "object", "properties": {
                "repo": { "type": "string", "description": "Repository root." },
                "unit": { "type": "string", "description": "Unit crate folder, its name under rust/, or the unit id it was bridged from." },
                "commands": { "type": "array", "items": { "type": "string" }, "description": "Commands the unit answers; kept from the last wire when omitted." },
                "routes": { "type": "array", "items": { "type": "string" }, "description": "Servers: routes the unit answers, axum syntax: \"GET /users/{id}\", \"/path\" for any method, \"*\" for everything else; kept from the last wire when omitted." },
                "skip_gate": { "type": "boolean", "description": "Do not run gate on the unit first." },
                "check": { "type": "boolean", "description": "Build and replay (default true)." },
            }, "required": ["repo", "unit"] },
        },
        {
            "name": "result",
            "description": "Read a part of a complete result that was too large to give whole. A tool whose answer is over the delivery budget (`analyze`, `obligations`, `obligations_check`) gives its summary view and `delivery.result_id`; this tool reads the complete result it kept (for 7 days, in the user cache): `pointer` selects a part by JSON pointer (every item of a summary list has its own `at`), `match` keeps the items of a list whose fields have the given values, `offset` and `limit` page the list (`next_offset` is null on the last page). A list gives the items that fit the budget, each with its `at`; an object too large to give gives the outline of its keys. Read-only.",
            "inputSchema": { "type": "object", "properties": {
                "id": { "type": "string", "description": "The 64 hexadecimal digits of `delivery.result_id`." },
                "pointer": { "type": "string", "description": "JSON pointer (RFC 6901) into the result, such as `/units/12` or `/obligations`; empty or omitted for the whole result." },
                "match": { "type": "object", "additionalProperties": { "type": ["string", "number", "boolean", "null"] }, "description": "Keep the items of the selected list whose fields equal these values, such as `{\"family\": \"flag\"}`." },
                "offset": { "type": "integer", "minimum": 0, "description": "The first item of the list to give (after `match`); the previous answer's `next_offset`." },
                "limit": { "type": "integer", "minimum": 1, "description": "At most this many items, fewer when the budget is reached first." },
            }, "required": ["id"] },
        },
        {
            "name": "obligations",
            "description": "List what the original offers, read from its source: exports, commands, flags, routes, environment variables and the places where it fails on purpose (schema rust-anything/obligations@1); with `evidence`, the recorded cases linked to each obligation and the ones no case exercises, each with a candidate input (rust-anything/evidence@1). Read-only: nothing is written and nothing runs. Do not conclude that the original is listed in full: only exports can be `complete`; commands, flags, routes and environment variables are what the detectors recognised, and only a person can attest them. Do not conclude that a listed obligation is ported, or that one with a case is right: the list says what to exercise, not that it was. Waiving, attesting and binding cases to an obligation by hand (rust/obligations-bindings.toml) are decisions for the user, never yours.",
            "inputSchema": { "type": "object", "properties": {
                "repo": { "type": "string", "description": "Repository root." },
                "lang": { "type": "string", "enum": ["ts", "python", "c", "go", "ruby", "java", "kotlin", "php", "csharp", "powershell", "swift"], "description": "Source language; detected from the repository when omitted." },
                "evidence": { "type": "boolean", "description": "Return the evidence (rust-anything/evidence@1) instead of the ledger." },
                "detail": { "type": "string", "enum": ["auto", "summary", "complete"], "description": "How much to give. `auto` (the default): the complete result when its JSON fits the delivery budget (32,768 bytes, about 11,000 tokens; RUST_ANYTHING_RESULT_BUDGET_BYTES sets it), otherwise its summary view with `delivery` facts, the complete result being kept for the `result` tool. `summary`: the summary view whatever the size. `complete`: everything in one answer whatever the size." },
            }, "required": ["repo"] },
        },
        {
            "name": "obligations_check",
            "description": "Say what blocks app_lift in a repository: obligations no recorded case exercises, families that are not complete and that nobody attested, expected-output files with a `...` line, and fallbacks no case or registry entry explains. Returns the standing (rust-anything/standing@1) plus `clear`, `lift_blockers` (one sentence per group, with the command that unblocks it) and `closed_by_binding`: the obligations a person closed by hand in rust/obligations-bindings.toml, with no ADR and whatever case they named (report them next to `waived` and `attested`). An open registry is the normal answer, not an error; a decisions or bindings file that cannot be read is an error, and so is a folder with no source of a supported language, nothing listed and nothing recorded (no case, no stored fallback and no bindings file). Read-only. `clear: true` means no listed blocker is left, not that the original was listed in full (an attestation is a person's word) nor that the port is right. Waiving an obligation, attesting a family and binding cases to an obligation by hand are decisions for a person, so there is no tool for them: ask the user, and never run `rust-anything obligations waive` or `attest`, or write a binding, on your own to make this clear.",
            "inputSchema": { "type": "object", "properties": {
                "repo": { "type": "string", "description": "Repository root." },
                "detail": { "type": "string", "enum": ["auto", "summary", "complete"], "description": "How much to give. `auto` (the default): the complete result when its JSON fits the delivery budget (32,768 bytes, about 11,000 tokens; RUST_ANYTHING_RESULT_BUDGET_BYTES sets it), otherwise its summary view with `delivery` facts, the complete result being kept for the `result` tool. `summary`: the summary view whatever the size. `complete`: everything in one answer whatever the size." },
            }, "required": ["repo"] },
        },
        {
            "name": "obligations_fallbacks",
            "description": "Read the fallback journals a generated front door wrote (set RUST_ANYTHING_FALLBACK_JOURNAL to a file when running it) and sort each distinct command line or request: refused by the original, already recorded, explained by the registry, or outside the registry (rust-anything/fallbacks@1). With `write`, the entries outside the registry are stored in rust/obligations-fallbacks.jsonl, where app_lift stops on them until a case is recorded; that file holds command lines as typed, so the user should review it before committing. With `inputs`, a new file of app_record `inputs` lines is created (never overwritten), wherever the caller names it, outside the repository included, as the CLI does. Without `write` and `inputs` the tool only reads. A journal with a bad line is refused whole. Do not conclude from an empty report that nothing is missing: a journal holds only what the runs it came from did, and a stdin or a body is never in it.",
            "inputSchema": { "type": "object", "properties": {
                "repo": { "type": "string", "description": "Repository root." },
                "journals": { "type": "array", "items": { "type": "string" }, "minItems": 1, "description": "Journal files (JSON lines), as the CLI takes them: absolute, or relative to the server's working directory." },
                "write": { "type": "boolean", "description": "Store the entries outside the registry in rust/obligations-fallbacks.jsonl." },
                "inputs": { "type": "string", "description": "File to create with the `app_record` inputs lines for the entries outside the registry and the ones a case would cover: absolute, or relative to the server's working directory; the folder must exist and the file must not." },
            }, "required": ["repo", "journals"] },
        },
        {
            "name": "app_lift",
            "description": "Make rust/app a pure Rust app. Refuses (and lists the blockers it found) unless replay passes with fallback rate 0, every unit passes gate and the obligations are settled: a refusal that includes the obligations is an error with code `obligations_open`, and `obligations_check` says what to do about each one. A failure before the checks (no front door, crate not found, a gate error) is a plain `failed` error that says nothing of the obligations: call `obligations_check` to see them. Then, on a copy first: removes the fallback and kill switches, turns each unit into a plain library (no cdylib, bindings or generated wrappers), adds a trycmd test running rust/app-cases on cargo test, checks fmt/clippy/tests, DECISIONS.md targets and assets, and replays the pure binary. Never touches the original.",
            "inputSchema": { "type": "object", "properties": {
                "repo": { "type": "string", "description": "Repository root." },
            }, "required": ["repo"] },
        },
        {
            "name": "app_drift",
            "description": "Check that the recording still describes the original and the port still matches: replays the original against rust/app-cases (cases it no longer matches changed upstream, listed in `changed`; cases whose recording was edited, skipped or removed are listed apart in `recording`), lists examples in its docs that no case records (`new`), and replays the build (`failing`, each with a verdict: \"original changed, port still old\" or \"port regression\"). Writes rust/app-cases/drift-report.md and leaves replay-report.md as it was. For CLIs and servers; for units, `map` lists every port whose original changed (`changed_upstream`).",
            "inputSchema": { "type": "object", "properties": {
                "repo": { "type": "string", "description": "Repository root." },
                "build": { "type": "string", "description": "Build to check; defaults to rust/app, built with cargo, when it exists." },
                "timeout": { "type": "integer", "description": "Seconds before a run is killed (default: the one saved by `app record`, 30 seconds unless it was changed)." },
            }, "required": ["repo"] },
        },
        {
            "name": "new",
            "description": "Start a new app in Rust, spec first: makes a binary crate in an empty or missing folder with spec/SPEC.md (what it does, out of scope, open questions), spec/RULES.md, spec/cases/ (trycmd cases: <name>.toml with args, stdin and exit code, <name>.stdout and <name>.stderr beside it; `hello` is an example to replace) and a main that fails every case until the app is written. Write SPEC.md and the cases with the user, then ask the user to approve them in a terminal with `rust-anything spec approve <dir>`: there is no tool for that step.",
            "inputSchema": { "type": "object", "properties": {
                "dir": { "type": "string", "description": "Folder for the app: empty or not there yet." },
                "name": { "type": "string", "description": "Package and binary name; defaults to the folder's name." }
            }, "required": ["dir"] },
        },
        {
            "name": "spec_check",
            "description": "The verdict for an app made by `new`: builds it, runs every case in spec/cases against the binary, runs fmt, clippy -D warnings, cargo test, the unsafe audit and a todo!/unimplemented! scan, and says whether it is done (`done`): every case approved by the user and passing, none changed or removed since its approval, no open question (`- [ ]`) in spec/SPEC.md. Otherwise `next` names the step. A failing approved case means the code is wrong: never edit an approved case to make it pass. `trend.stalled` means the last changes to src/ gained nothing: stop and ask the user.",
            "inputSchema": { "type": "object", "properties": {
                "dir": { "type": "string", "description": "The app's folder." },
                "case": { "type": "string", "description": "Run only this case." }
            }, "required": ["dir"] },
        },
    ])
}

/// `lang`: `None` when omitted or null, an error naming the argument for a value that is not a
/// language (so it is an `invalid_arguments` failure like the other wrong-type arguments).
fn lang_arg(args: &Value) -> Result<Option<crate::lang::Lang>> {
    match args.get("lang") {
        None | Some(Value::Null) => Ok(None),
        Some(v) => serde_json::from_value(v.clone())
            .map(Some)
            .map_err(|e| anyhow::anyhow!("`lang` must be a language name, not {v}: {e}")),
    }
}

/// `bridge`'s `kind`: `None` (the plan's choice) when omitted or null, an error for any other
/// value than `"napi"` or `"wasm"`, so a mistyped argument never bridges with a different kind.
fn kind_arg(args: &Value) -> Result<Option<bridge::Kind>> {
    Ok(match args.get("kind") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) if s == "napi" => Some(bridge::Kind::Napi),
        Some(Value::String(s)) if s == "wasm" => Some(bridge::Kind::Wasm),
        Some(other) => anyhow::bail!("`kind` must be \"napi\" or \"wasm\", not {other}"),
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Profile {
    Host,
    Android,
}

/// `record`/`build`/`diff`'s `profile`: `Host` when omitted or null, an error for any other
/// value than `"host"` or `"android"`.
fn profile_arg(args: &Value) -> Result<Profile> {
    Ok(match args.get("profile") {
        None | Some(Value::Null) => Profile::Host,
        Some(Value::String(s)) if s == "host" => Profile::Host,
        Some(Value::String(s)) if s == "android" => Profile::Android,
        Some(other) => anyhow::bail!("`profile` must be \"host\" or \"android\", not {other}"),
    })
}

/// `fuzz`'s `keep`: `None` when omitted or null, an error for any other value than `"mismatches"`
/// or `"all"`.
fn keep_arg(args: &Value) -> Result<Option<crate::fuzz::Keep>> {
    Ok(match args.get("keep") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) if s == "mismatches" => Some(crate::fuzz::Keep::Mismatches),
        Some(Value::String(s)) if s == "all" => Some(crate::fuzz::Keep::All),
        Some(other) => anyhow::bail!("`keep` must be \"mismatches\" or \"all\", not {other}"),
    })
}

/// `bridge`'s `allocator`: the default when omitted (or null), an error for any other value
/// than the two names, so a mistyped argument never bridges with an allocator nobody chose.
fn allocator_arg(args: &Value) -> Result<bridge::Allocator> {
    Ok(match args.get("allocator") {
        None | Some(Value::Null) => bridge::Allocator::default(),
        Some(Value::String(s)) if s == "mimalloc" => bridge::Allocator::Mimalloc,
        Some(Value::String(s)) if s == "rusty_alloc" => bridge::Allocator::RustyAlloc,
        Some(other) => {
            anyhow::bail!("`allocator` must be \"mimalloc\" or \"rusty_alloc\", not {other}")
        }
    })
}

/// `bridge`'s `end_state`: none when omitted (or null), an error for any other value than the
/// three names.
fn end_state_arg(args: &Value) -> Result<Option<bridge::EndState>> {
    Ok(match args.get("end_state") {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) if s == "replace" => Some(bridge::EndState::Replace),
        Some(Value::String(s)) if s == "bindings" => Some(bridge::EndState::Bindings),
        Some(Value::String(s)) if s == "scaffold" => Some(bridge::EndState::Scaffold),
        Some(other) => {
            anyhow::bail!(
                "`end_state` must be \"replace\", \"bindings\" or \"scaffold\", not {other}"
            )
        }
    })
}

fn opt_string_list(args: &Value, key: &str) -> Result<Option<Vec<String>>> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Array(items)) => items
            .iter()
            .map(|v| {
                v.as_str()
                    .map(ToString::to_string)
                    .ok_or_else(|| anyhow::anyhow!("`{key}` must be an array of strings"))
            })
            .collect::<Result<Vec<_>>>()
            .map(Some),
        Some(_) => anyhow::bail!("`{key}` must be an array of strings"),
    }
}

/// A string argument, refused when it is there and not a string: `as_str()` alone drops a number or
/// an object without a word, so the tool runs with the argument silently missing.
fn opt_string(args: &Value, key: &str) -> Result<Option<String>> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        Some(v) => anyhow::bail!("`{key}` must be a string, not {v}"),
    }
}

/// A string argument the tool cannot run without: absent or `null` is "missing", any other type is
/// refused by name, so `"unit": 5` is not reported as if `unit` had not been sent.
fn req_string(args: &Value, key: &str) -> Result<String> {
    opt_string(args, key)?.with_context(|| format!("missing `{key}`"))
}

fn opt_u64(args: &Value, key: &str) -> Result<Option<u64>> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v
            .as_u64()
            .map(Some)
            .with_context(|| format!("`{key}` must be a non-negative integer, not {v}")),
    }
}

/// `detail`: how much of a result with a summary view to give; `auto` when absent.
fn detail_arg(args: &Value) -> Result<delivery::Detail> {
    opt_string(args, "detail")?.map_or(Ok(delivery::Detail::Auto), |d| delivery::Detail::parse(&d))
}

fn opt_usize(args: &Value, key: &str) -> Result<Option<usize>> {
    match opt_u64(args, key)? {
        None => Ok(None),
        Some(n) => Ok(Some(
            usize::try_from(n).with_context(|| format!("`{key}` is too large"))?,
        )),
    }
}

fn positive_u64(args: &Value, key: &str) -> Result<Option<u64>> {
    let value = opt_u64(args, key)?;
    anyhow::ensure!(value != Some(0), "`{key}` must be at least 1, not 0");
    Ok(value)
}

fn positive_usize(args: &Value, key: &str) -> Result<Option<usize>> {
    let value = opt_usize(args, key)?;
    anyhow::ensure!(value != Some(0), "`{key}` must be at least 1, not 0");
    Ok(value)
}

fn opt_u16(args: &Value, key: &str) -> Result<Option<u16>> {
    match opt_u64(args, key)? {
        None => Ok(None),
        Some(n) => {
            Ok(Some(u16::try_from(n).with_context(|| {
                format!("`{key}` must be at most {}", u16::MAX)
            })?))
        }
    }
}

fn opt_f64(args: &Value, key: &str) -> Result<Option<f64>> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v
            .as_f64()
            .map(Some)
            .with_context(|| format!("`{key}` must be a number, not {v}")),
    }
}

fn opt_bool(args: &Value, key: &str) -> Result<Option<bool>> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v
            .as_bool()
            .map(Some)
            .with_context(|| format!("`{key}` must be a boolean, not {v}")),
    }
}

/// The result of `app_lift`. A refusal (`lifted: false`) stays a result, except when a sentence
/// of the obligation registry is part of it: it is then an error, so that the agent receives the
/// code `obligations_open` and the command that says what to do, instead of a `lifted: false`
/// that it can read as one more step. All the blockers stay in the text of the error.
fn lift_result(outcome: lift::LiftOutcome) -> Result<Value> {
    if !outcome.lifted
        && outcome
            .blockers
            .iter()
            .any(|b| lift::is_obligation_blocker(b))
    {
        anyhow::bail!(
            "app lift is refused, the obligations are not settled; every blocker:\n{}",
            outcome.blockers.join("\n")
        );
    }
    Ok(serde_json::to_value(outcome)?)
}

/// The only place that decides `clear`: true only when the standing blocks nothing AND
/// `lift_blockers` writes no line. Either one is enough to refuse.
fn is_clear(standing: &obligations::standing::Standing, lines: &[String]) -> bool {
    !standing.blocks() && lines.is_empty()
}

/// `obligations_check`: the standing (`rust-anything/standing@1`) with `clear` and
/// `lift_blockers`. A standing that cannot be computed is an error, never a `clear`; an open
/// registry is not an error.
fn check_standing(repo: &Path, shown: &str) -> Result<Value> {
    let (standing, closed_by_binding) = obligations::standing::check_and_bound(repo)?;
    let lines = obligations::standing::lift_blockers(&standing, shown);
    let clear = is_clear(&standing, &lines);
    let mut out = serde_json::to_value(&standing)?;
    let object = out
        .as_object_mut()
        .context("the standing is not a JSON object")?;
    object.insert("clear".into(), json!(clear));
    object.insert("lift_blockers".into(), json!(lines));
    object.insert("closed_by_binding".into(), json!(closed_by_binding));
    Ok(out)
}

fn call(name: &str, args: &Value) -> Result<Value> {
    let path = |key: &str| -> Result<PathBuf> {
        opt_string(args, key)?
            .map(PathBuf::from)
            .with_context(|| format!("missing `{key}`"))
    };
    let opt_path =
        |key: &str| -> Result<Option<PathBuf>> { Ok(opt_string(args, key)?.map(PathBuf::from)) };
    // A list argument, empty when absent, refused when it is not an array of strings: a plain
    // string or a number among the items used to be dropped, so the tool ran without it.
    let strings =
        |key: &str| -> Result<Vec<String>> { Ok(opt_string_list(args, key)?.unwrap_or_default()) };
    let opt_timeout = || -> Result<Option<u64>> {
        match args.get("timeout") {
            None | Some(Value::Null) => Ok(None),
            Some(v) => {
                // A whole number of at least 1; a string or a fraction is the wrong type, not
                // "too small".
                match v.as_u64() {
                    Some(secs) if secs > 0 => Ok(Some(secs)),
                    _ if v.as_i64().is_some() => {
                        anyhow::bail!("`timeout` must be at least 1 second, not {v}")
                    }
                    _ => anyhow::bail!("`timeout` must be a whole number of seconds, not {v}"),
                }
            }
        }
    };
    Ok(match name {
        "analyze" => {
            // The folder `analyze` plans: a crate folder stands for its repository, as it does
            // for the plan itself, the CLI title and `map` (#1743).
            let root = crate::rules::repo_of(&path("root")?);
            let lang = lang_arg(args)?;
            let whole_app = opt_bool(args, "whole_app")?.unwrap_or(false);
            let detail = detail_arg(args)?;
            let mut report = analyze::analyze_opts(&root, lang)?;
            if whole_app {
                report.whole_app = Some(crate::whole_app::whole_app(&root, &report));
            }
            delivery::deliver(
                name,
                serde_json::to_value(report)?,
                detail,
                &delivery::Budget::from_env(),
            )
        }
        "bridge" => {
            let kind = kind_arg(args)?;
            let root = path("root")?;
            let allocator = allocator_arg(args)?;
            let end_state = end_state_arg(args)?;
            let force = opt_bool(args, "force")?.unwrap_or(false);
            let options = bridge::Options {
                root: &root,
                unit: &req_string(args, "unit")?,
                kind,
                out: opt_path("out")?,
                name: opt_string(args, "name")?,
                force,
                keep: strings("keep")?,
                lang: None,
                batch: strings("batch")?,
                as_json: strings("as_json")?,
                allocator,
            };
            let outcome = bridge::bridge_as(&options, "batch")?;
            if let Some(end_state) = end_state {
                bridge::set_end_state(&outcome.crate_dir, end_state)?;
            }
            serde_json::to_value(outcome)?
        }
        "record" => {
            let crate_dir = path("crate")?;
            let profile = profile_arg(args)?;
            if profile == Profile::Host && !args["device"].is_null() {
                anyhow::bail!("`device` needs profile `android`");
            }
            let allow_large = opt_bool(args, "allow_large_tolerance")?.unwrap_or(false);
            let float_tolerance = opt_f64(args, "float_tolerance")?
                .map(|t| crate::tolerance::check_bounded(t, allow_large))
                .transpose()?;
            let ignore_key_order = opt_bool(args, "ignore_key_order")?;
            let messages = opt_bool(args, "messages")?;
            let pin_clock = opt_bool(args, "pin_clock")?;
            let sandbox = opt_bool(args, "sandbox")?.unwrap_or(false);
            let allow_dropped = opt_usize(args, "allow_dropped")?.unwrap_or(0);
            let explore = crate::explore::Bounds {
                states: opt_usize(args, "explore_states")?.unwrap_or(100),
                depth: opt_usize(args, "explore_depth")?.unwrap_or(8),
            };
            let count = opt_usize(args, "count")?.unwrap_or(200);
            let mut inputs = opt_path("inputs")?;
            // Read before the test capture below, which runs the test command and writes files.
            let module = opt_path("module")?;
            let resolve_from = opt_path("resolve_from")?;
            let node_args = strings("node_args")?;
            let device = opt_string(args, "device")?;
            let test_command = strings("test_command")?;
            anyhow::ensure!(
                count != 0 || inputs.is_some() || !test_command.is_empty(),
                "`count` must be at least 1 unless `inputs` or `test_command` gives the cases, not 0"
            );
            anyhow::ensure!(
                !sandbox || test_command.is_empty(),
                crate::from_tests::not_sandboxed("sandbox", "test_command")
            );
            let mut _run_inputs = crate::from_tests::RunInputsGuard::new(&crate_dir);
            let mut captured_inputs = None;
            let captured = if test_command.is_empty() {
                None
            } else {
                if (module.is_some() || resolve_from.is_some() || !node_args.is_empty())
                    && let Ok(manifest) = bridge::Manifest::load(&crate_dir)
                {
                    harness::check_node_flags(
                        module.as_deref(),
                        resolve_from.as_deref(),
                        &node_args,
                        &manifest,
                    )?;
                }
                let c = crate::from_tests::capture(&crate_dir, &test_command)?;
                _run_inputs.track(&c.inputs);
                let combined =
                    crate::from_tests::with_own_inputs(&crate_dir, inputs.as_deref(), &c.inputs)?;
                _run_inputs.track(&combined);
                captured_inputs = Some(c.inputs.clone());
                inputs = Some(combined);
                let mut summary = serde_json::json!({
                    "per_function": c.per_function,
                    "not_captured": c.skipped,
                    "tests_passed": c.tests_passed,
                });
                if let Some(bytes) = c.stopped_at_bytes {
                    summary["stopped_at_bytes"] = serde_json::json!(bytes);
                    summary["warning"] = serde_json::json!(c.capped_notice());
                }
                Some(summary)
            };
            let _lock = crate::fuzz::RecordingLock::take_recovered(&crate_dir)?;
            if let Some(captured_path) = &captured_inputs {
                crate::from_tests::publish_test_inputs(&crate_dir, captured_path)?;
            }
            let settings = crate::recording::Settings::save(&crate_dir)?;
            let recorded = (|| {
                if let Some(t) = float_tolerance {
                    let mut manifest = bridge::Manifest::load(&crate_dir)?;
                    manifest.float_tolerance = (t > 0.0).then_some(t);
                    manifest.save(&crate_dir)?;
                }
                if let Some(on) = ignore_key_order {
                    let mut manifest = bridge::Manifest::load(&crate_dir)?;
                    manifest.ignore_key_order = on;
                    manifest.save(&crate_dir)?;
                }
                if let Some(on) = messages {
                    let mut manifest = bridge::Manifest::load(&crate_dir)?;
                    manifest.messages = on;
                    manifest.save(&crate_dir)?;
                }
                let helper = match pin_clock {
                    Some(on) => crate::pin::set_as(&crate_dir, on, "pin_clock")?,
                    None => None,
                };
                let opts = harness::RecordOptions {
                    crate_dir: &crate_dir,
                    count,
                    inputs: inputs.as_deref(),
                    module: module.as_deref(),
                    resolve_from: resolve_from.as_deref(),
                    node_args: &node_args,
                    sandbox,
                };
                let recorded = match profile {
                    Profile::Host => harness::record_exploring(&opts, allow_dropped, explore)?,
                    Profile::Android => harness::record_android(&opts, device.as_deref())?,
                };
                anyhow::Ok((helper, recorded))
            })();
            let (helper, recorded) = match recorded {
                Ok(done) => done,
                Err(error) => {
                    return Err(settings.put_back_after(error));
                }
            };
            let warning = recorded.mostly_threw();
            let mut out = serde_json::to_value(recorded)?;
            if let Some(warning) = warning {
                out["warning"] = json!(warning);
            }
            if let Some(c) = captured {
                out["from_tests"] = c;
            }
            if let Some(helper) = helper {
                out["pinned_helper"] = json!(helper);
            }
            out
        }
        "refresh" => {
            let batch = strings("batch")?;
            let crate_dir = path("crate")?;
            serde_json::to_value(if batch.is_empty() {
                bridge::refresh(&crate_dir)?
            } else {
                bridge::add_batches_as(&crate_dir, &batch, "batch")?
            })?
        }
        "profile" => {
            let command = strings("command")?;
            anyhow::ensure!(!command.is_empty(), "missing `command`");
            let lang = lang_arg(args)?;
            serde_json::to_value(crate::profile::profile(&path("root")?, &command, lang)?)?
        }
        "build" => {
            let crate_dir = path("crate")?;
            match profile_arg(args)? {
                Profile::Android => {
                    if !args["abi"].is_null() && !args["abi"].is_array() {
                        anyhow::bail!("`abi` must be an array of Android ABI names");
                    }
                    let api = if args["api"].is_null() {
                        crate::android::DEFAULT_API
                    } else {
                        let v = args["api"]
                            .as_u64()
                            .context("`api` must be a non-negative integer")?;
                        u32::try_from(v).context("`api` is too large")?
                    };
                    serde_json::to_value(harness::build_android(
                        &crate_dir,
                        &crate::android::Options {
                            abis: strings("abi")?,
                            api,
                            ndk: opt_path("ndk")?,
                            out: opt_path("jni_libs")?,
                        },
                    )?)?
                }
                Profile::Host => {
                    if !args["abi"].is_null()
                        || !args["api"].is_null()
                        || !args["ndk"].is_null()
                        || !args["jni_libs"].is_null()
                    {
                        anyhow::bail!("`abi`, `api`, `ndk` and `jni_libs` need profile `android`");
                    }
                    json!({ "artifact": harness::build(&crate_dir)? })
                }
            }
        }
        "diff" => {
            let crate_dir = path("crate")?;
            let module = opt_path("module")?;
            let allow_large = opt_bool(args, "allow_large_tolerance")?.unwrap_or(false);
            let opts = harness::DiffOptions {
                crate_dir: &crate_dir,
                module: module.as_deref(),
                ignore_key_order: opt_bool(args, "ignore_key_order")?.unwrap_or(false),
                node_args: &strings("node_args")?,
                // Refused here, as `record` and the CLI do, not after the build check and the replay.
                float_tolerance: opt_f64(args, "float_tolerance")?
                    .map(|t| crate::tolerance::check_bounded(t, allow_large))
                    .transpose()?,
            };
            let redact = opt_bool(args, "redact")?.unwrap_or(false);
            let profile = profile_arg(args)?;
            // The profile's arguments before the folder is read: a value of the wrong type is an
            // argument error whatever the folder holds.
            let device = opt_string(args, "device")?;
            let jni_libs = opt_string(args, "jni_libs")?;
            if profile == Profile::Host && (device.is_some() || jni_libs.is_some()) {
                anyhow::bail!("`device` and `jni_libs` need profile `android`");
            }
            // Before the harness, which would otherwise say "run record first" for a crate that is
            // not there: the CLI's `diff` loads the manifest first for exactly this reason, and
            // `bench`, `report` and `refresh` reach the same decision through their own load.
            crate::bridge::Manifest::load(&crate_dir)?;
            let mut d = match profile {
                Profile::Host => harness::diff(&opts)?,
                Profile::Android => harness::diff_android(
                    &opts,
                    device.as_deref(),
                    jni_libs.as_deref().map(Path::new),
                )?,
            };
            if redact {
                crate::mismatch::redact_diff(&mut d);
            }
            // What the CLI's `diff` says: the recording can be trusted, and what was loosened.
            let verified = bridge::Manifest::load(&crate_dir)
                .ok()
                .map(|m| {
                    crate::recording::verify(
                        &crate_dir,
                        &m,
                        crate::recording::VerifyOptions {
                            runtime: true,
                            ..Default::default()
                        },
                    )
                })
                .unwrap_or_default();
            let mut comparison = crate::recording::Loosening::read(&crate_dir);
            if let Some(t) = opts.float_tolerance {
                comparison.float_tolerance = (t > 0.0).then_some(t);
            }
            comparison.ignore_key_order |= opts.ignore_key_order;
            let mut value = serde_json::to_value(d)?;
            value["comparison"] = serde_json::to_value(&comparison)?;
            value["comparison_line"] = json!(comparison.line());
            if let Some(line) = comparison.messages_line() {
                value["messages_line"] = json!(line);
            }
            value["recording"] = serde_json::to_value(&verified)?;
            value
        }
        "bench" => {
            let min_ms = positive_u64(args, "min_ms")?.unwrap_or(200);
            let crate_dir = path("crate")?;
            let resolve_from = opt_path("resolve_from")?;
            let rows = harness::bench(&harness::BenchOptions {
                crate_dir: &crate_dir,
                min_ms,
                resolve_from: resolve_from.as_deref(),
                node_args: &strings("node_args")?,
            })?;
            let lang = bridge::Manifest::load(&crate_dir)
                .map(|m| m.language)
                .unwrap_or_default();
            let verdict = harness::verdict(&rows, lang, &crate_dir);
            serde_json::json!({ "rows": rows, "verdict": verdict })
        }
        "explore" => {
            let crate_dir = path("crate")?;
            let class = opt_string(args, "class")?;
            let resolve_from = opt_path("resolve_from")?;
            let dot = opt_path("dot")?;
            let graphs = crate::explore::explore_crate(&crate::explore::Options {
                crate_dir: &crate_dir,
                class: class.as_deref(),
                bounds: crate::explore::Bounds {
                    states: opt_usize(args, "states")?.unwrap_or(100),
                    depth: opt_usize(args, "depth")?.unwrap_or(8),
                },
                resolve_from: resolve_from.as_deref(),
                node_args: &strings("node_args")?,
                sandbox: opt_bool(args, "sandbox")?.unwrap_or(false),
                dot: dot.as_deref(),
            })?;
            json!({
                "schema": crate::state::schema("explore"),
                "classes": graphs,
                "summaries": graphs.iter().map(crate::explore::Graph::summary).collect::<Vec<_>>(),
                "lines": graphs.iter().map(|g| crate::explore::own_summary_line(&g.summary())).collect::<Vec<_>>(),
            })
        }
        "fuzz" => {
            let cases = positive_usize(args, "cases")?.unwrap_or(200);
            let crate_dir = path("crate")?;
            let resolve_from = opt_path("resolve_from")?;
            let keep = keep_arg(args)?;
            let generator = opt_string(args, "generator")?;
            let time = match opt_f64(args, "time")? {
                Some(0.0) => Some(std::time::Duration::ZERO),
                Some(t) if t.is_finite() && t > 0.0 => {
                    Some(crate::process::seconds(t).context("`time` is too large")?)
                }
                Some(t) => {
                    anyhow::bail!("`time` must be 0 or more seconds (0 runs one round), not {t}")
                }
                None => None,
            };
            serde_json::to_value(crate::fuzz::fuzz(&crate::fuzz::FuzzOptions {
                crate_dir: &crate_dir,
                cases,
                seed: opt_u64(args, "seed")?,
                time,
                keep,
                resolve_from: resolve_from.as_deref(),
                node_args: &strings("node_args")?,
                sandbox: opt_bool(args, "sandbox")?.unwrap_or(false),
                generator: generator.as_deref(),
                explore: crate::explore::Bounds {
                    states: opt_usize(args, "explore_states")?.unwrap_or(100),
                    depth: opt_usize(args, "explore_depth")?.unwrap_or(8),
                },
            })?)?
        }
        "shadow" => {
            let out = opt_path("out")?;
            serde_json::to_value(shadow::shadow(&path("crate")?, out.as_deref())?)?
        }
        "map" => {
            let crates: Vec<std::path::PathBuf> =
                strings("crates")?.into_iter().map(Into::into).collect();
            serde_json::to_value(crate::port_map::map(&path("repo")?, &crates)?)?
        }
        "rules" => serde_json::to_value(crate::rules::add(&path("root")?, &strings("add")?)?)?,
        "log" => serde_json::to_value(crate::audit::read(&path("repo")?)?)?,
        "package" => {
            let crate_dir = path("crate")?;
            serde_json::to_value(crate::package::package(&crate::package::Options {
                crate_dir: &crate_dir,
                name: opt_string(args, "name")?,
                version: opt_string(args, "version")?,
                out: opt_path("out")?,
                dry_run: opt_bool(args, "dry_run")?.unwrap_or(false),
                fallback: opt_string(args, "fallback")?,
                bin: strings("bin")?,
                original: opt_string(args, "original")?,
            })?)?
        }
        "go" => {
            let rounds = positive_usize(args, "rounds")?;
            let agent = opt_string(args, "agent")?;
            if rounds.is_some() && agent.as_deref().is_none_or(|a| a.trim().is_empty()) {
                anyhow::bail!("`rounds` needs `agent`");
            }
            let command = strings("command")?;
            anyhow::ensure!(!command.is_empty(), "missing `command`");
            let lang = lang_arg(args)?;
            let root = path("root")?;
            let count = opt_usize(args, "count")?.unwrap_or(200);
            let min_cases = opt_usize(args, "min_cases")?.unwrap_or(crate::go::DEFAULT_MIN_CASES);
            let function = opt_string(args, "function")?;
            serde_json::to_value(crate::go::go(&crate::go::Options {
                root: &root,
                command: &command,
                lang,
                agent: agent.as_deref().filter(|a| !a.trim().is_empty()),
                function: function.as_deref(),
                count,
                rounds,
                min_cases,
            })?)?
        }
        "enable" => {
            let crate_dir = std::path::absolute(path("crate")?)?;
            let only = strings("only")?;
            let partial = opt_bool(args, "partial")?.unwrap_or(false);
            let force = opt_bool(args, "force")?.unwrap_or(false);
            anyhow::ensure!(
                !(partial && (!only.is_empty() || force)),
                "`partial` cannot be combined with `only` or `force`"
            );
            let manifest = bridge::Manifest::load(&crate_dir)?;
            crate::enable::supported_in(&crate_dir, &manifest)?;
            let _lock = crate::fuzz::RecordingLock::take_recovered(&crate_dir)?;
            let manifest = bridge::Manifest::load(&crate_dir)?;
            // The recording and the cheat guard first, as `gate` reads them.
            let mut notes = crate::enable::guard_as(
                &crate_dir,
                &manifest,
                force,
                !partial && only.is_empty(),
                "force",
            )?;
            let diff_opts = harness::DiffOptions {
                crate_dir: &crate_dir,
                module: None,
                ignore_key_order: false,
                node_args: &[],
                float_tolerance: None,
            };
            let mut on = if partial || (!only.is_empty() && !force) {
                harness::build(&crate_dir)?;
                let (d, counts) = harness::diff_full_with_counts(&diff_opts)?;
                crate::enable::guard_cases(&crate_dir, d.accepted, d.total, force, &mut notes)?;
                let manifest = bridge::Manifest::load(&crate_dir)?;
                let (selected, skipped) =
                    crate::enable::select_matching(&manifest, &d, &counts, &only)?;
                crate::enable::enable_only(&crate_dir, Some(&selected), &skipped)?
            } else if !only.is_empty() {
                notes.push("forced: the recorded cases were not diffed first".into());
                crate::enable::enable_only(&crate_dir, Some(&only), &[])?
            } else {
                if force {
                    notes.push("forced: the recorded cases were not diffed first".into());
                } else {
                    harness::build(&crate_dir)?;
                    let d = harness::diff(&diff_opts)?;
                    anyhow::ensure!(
                        d.failed == 0
                            && d.batches.iter().all(crate::batch_check::BatchDiff::ok)
                            && d.missing.is_empty(),
                        "{}/{} recorded cases match{}; switch it on once they all do, or pass partial, only, or force",
                        d.passed,
                        d.total,
                        crate::batch_check::failure_summary_suffix(&d.batches)
                    );
                    crate::enable::guard_cases(&crate_dir, d.accepted, d.total, force, &mut notes)?;
                }
                crate::enable::enable(&crate_dir)?
            };
            on.notes = notes;
            let selection = if partial {
                Some("partial")
            } else if only.is_empty() {
                None
            } else {
                Some("only")
            };
            crate::audit::switched(&crate_dir, "enable", &on, selection, force, &on.notes);
            serde_json::to_value(on)?
        }
        "disable" => {
            let crate_dir = std::path::absolute(path("crate")?)?;
            let off = crate::enable::disable(&crate_dir)?;
            crate::audit::switched(&crate_dir, "disable", &off, None, false, &[]);
            serde_json::to_value(off)?
        }
        "report" => {
            let min_ms = positive_u64(args, "min_ms")?.unwrap_or(200);
            let crate_dir = std::path::absolute(path("crate")?)?;
            let out = opt_path("out")?.map(std::path::absolute).transpose()?;
            serde_json::to_value(crate::card::report(&crate::card::Options {
                crate_dir: &crate_dir,
                out: out.as_deref(),
                min_ms,
                node_args: &strings("node_args")?,
                resolve_from: opt_path("resolve_from")?.as_deref(),
            })?)?
        }
        "selftest" => {
            let langs = strings("lang")?
                .iter()
                .map(|l| serde_json::from_value(json!(l)))
                .collect::<Result<Vec<crate::lang::Lang>, _>>()
                .map_err(|e| anyhow::anyhow!("`lang` must be language names: {e}"))?;
            serde_json::to_value(crate::selftest::selftest(&crate::selftest::Options {
                langs: &langs,
                keep: opt_bool(args, "keep")?.unwrap_or(false),
                strict: opt_bool(args, "strict")?.unwrap_or(false),
                only: &strings("only")?,
                progress: None,
            })?)?
        }
        "gate" => serde_json::to_value(gate::gate_with(
            Path::new(&path("crate")?),
            &strings("node_args")?,
            &gate::GateOptions {
                accept_known_diffs: opt_usize(args, "accept_known_diffs")?,
                accept_smaller_recording: opt_bool(args, "accept_smaller_recording")?
                    .unwrap_or(false),
                accept_dropped: opt_u64(args, "accept_dropped")?,
                held_out_cases: opt_usize(args, "held_out_cases")?.unwrap_or(gate::HELD_OUT_CASES),
                held_out_seed: opt_u64(args, "held_out_seed")?,
            },
        )?)?,
        "app_record" => {
            let repo = path("repo")?;
            let timeout_secs = opt_timeout()?;
            let inputs = opt_path("inputs")?;
            let effect_response = strings("effect_response")?;
            let db_reset = opt_string(args, "db_reset")?;
            let db_dump = opt_string(args, "db_dump")?;
            let name = opt_string(args, "name")?;
            let ready = opt_string(args, "ready")?;
            let effects = crate::effects::EffectsConfig::from_args_with_responses(
                &strings("effects")?,
                &strings("effect_env")?,
                &effect_response,
                &repo,
                db_reset.as_deref(),
                db_dump.as_deref(),
            )?;
            let server_args = opt_string_list(args, "args")?;
            let fresh = opt_string_list(args, "fresh")?;
            let allow_large = opt_bool(args, "allow_large_tolerance")?.unwrap_or(false);
            let float_tolerance = opt_f64(args, "float_tolerance")?
                .map(|t| crate::tolerance::check_bounded(t, allow_large))
                .transpose()?;
            let outcome = app::record(&app::RecordOptions {
                repo: &repo,
                run: &strings("run")?,
                inputs: inputs.as_deref(),
                normalize: &strings("normalize")?,
                name: name.as_deref(),
                traps: opt_bool(args, "traps")?.unwrap_or(true),
                timeout_secs,
                http: opt_bool(args, "http")?,
                port: opt_u16(args, "port")?,
                server_args: server_args.as_deref(),
                fresh: fresh.as_deref(),
                pace_ms: opt_u64(args, "pace")?,
                float_tolerance,
                float_files: &strings("float_file")?,
                ready_secs: opt_u64(args, "ready_timeout")?,
                ready_request: ready.as_deref(),
                effects,
                sandbox: opt_bool(args, "sandbox")?.unwrap_or(false),
            })?;
            serde_json::to_value(outcome)?
        }
        "app_replay" => {
            let repo = path("repo")?;
            let timeout_secs = opt_timeout()?;
            let redact = opt_bool(args, "redact")?.unwrap_or(false);
            let build = opt_string(args, "build")?;
            let case = opt_string(args, "case")?;
            let opts = app::ReplayOptions {
                repo: &repo,
                build: build.as_deref(),
                timeout_secs,
                port: opt_u16(args, "port")?,
                case: case.as_deref(),
            };
            serde_json::to_value(if redact {
                app::replay_redacted(&opts)?
            } else {
                app::replay(&opts)?
            })?
        }
        "app_front_door" => {
            let repo = path("repo")?;
            let commands = strings("commands")?;
            serde_json::to_value(front_door::front_door_as(
                &front_door::FrontDoorOptions {
                    repo: &repo,
                    library: opt_bool(args, "library")?.unwrap_or(false),
                    check: opt_bool(args, "check")?.unwrap_or(true),
                    commands: &commands,
                },
                "commands",
            )?)?
        }
        "app_wire" => {
            let repo = path("repo")?;
            serde_json::to_value(front_door::wire(&front_door::WireOptions {
                repo: &repo,
                unit: &req_string(args, "unit")?,
                commands: &strings("commands")?,
                routes: &strings("routes")?,
                skip_gate: opt_bool(args, "skip_gate")?.unwrap_or(false),
                check: opt_bool(args, "check")?.unwrap_or(true),
            })?)?
        }
        "obligations" => {
            let repo = path("repo")?;
            let lang = lang_arg(args)?;
            let with_evidence = opt_bool(args, "evidence")?.unwrap_or(false);
            let detail = detail_arg(args)?;
            let ledger = obligations::ledger(&repo, lang)?;
            let complete = if with_evidence {
                serde_json::to_value(obligations::evidence::evidence(&repo, &ledger)?)?
            } else {
                serde_json::to_value(ledger)?
            };
            delivery::deliver(name, complete, detail, &delivery::Budget::from_env())
        }
        "obligations_check" => {
            let repo = path("repo")?;
            let detail = detail_arg(args)?;
            let complete = check_standing(&repo, &crate::app::cli_path(&repo))?;
            delivery::deliver(name, complete, detail, &delivery::Budget::from_env())
        }
        "result" => {
            let matches = match args.get("match") {
                None | Some(Value::Null) => Vec::new(),
                Some(Value::Object(fields)) => fields
                    .iter()
                    .map(|(key, value)| {
                        anyhow::ensure!(
                            !value.is_object() && !value.is_array(),
                            "`match` must map each field to a string, a number, a boolean or null, \
                             not {value} for `{key}`"
                        );
                        Ok((key.clone(), value.clone()))
                    })
                    .collect::<Result<_>>()?,
                Some(other) => {
                    anyhow::bail!("`match` must be an object of field values, not {other}")
                }
            };
            let limit = opt_usize(args, "limit")?;
            anyhow::ensure!(limit != Some(0), "`limit` must be at least 1, not 0");
            let select = delivery::Select {
                id: req_string(args, "id")?,
                pointer: opt_string(args, "pointer")?.unwrap_or_default(),
                matches,
                offset: opt_usize(args, "offset")?.unwrap_or(0),
                limit,
            };
            delivery::select(&select, &delivery::Budget::from_env())?
        }
        "obligations_fallbacks" => {
            let repo = path("repo")?;
            // `strings` refuses anything that is not an array of strings: an element that is not
            // a file name does not vanish in silence.
            let journals: Vec<PathBuf> = strings("journals")?
                .into_iter()
                .map(PathBuf::from)
                .collect();
            if journals.is_empty() {
                anyhow::bail!("missing `journals` (at least one file)");
            }
            let inputs = opt_path("inputs")?;
            let write = opt_bool(args, "write")?.unwrap_or(false);
            serde_json::to_value(obligations::standing::run_fallbacks(
                &obligations::standing::FallbacksOptions {
                    repo: &repo,
                    journals: &journals,
                    write,
                    inputs: inputs.as_deref(),
                },
            )?)?
        }
        "app_lift" => lift_result(lift::lift(&lift::LiftOptions {
            repo: &path("repo")?,
        })?)?,
        "app_drift" => {
            let repo = path("repo")?;
            let timeout_secs = opt_timeout()?;
            let build = opt_string(args, "build")?;
            serde_json::to_value(crate::drift::drift(&crate::drift::DriftOptions {
                repo: &repo,
                build: build.as_deref(),
                timeout_secs,
            })?)?
        }
        "new" => {
            let name = opt_string(args, "name")?;
            serde_json::to_value(crate::spec::new_app(&path("dir")?, name.as_deref())?)?
        }
        "spec_check" => {
            let case = opt_string(args, "case")?;
            serde_json::to_value(crate::spec::check(&path("dir")?, case.as_deref())?)?
        }
        #[cfg(test)]
        "test_sleep" => {
            let until = Instant::now() + Duration::from_millis(args["ms"].as_u64().unwrap_or(0));
            while Instant::now() < until && !cancelled() {
                std::thread::sleep(Duration::from_millis(5));
            }
            json!({ "slept": true })
        }
        #[cfg(test)]
        "test_child" => {
            let _lock = match args["lock"].as_str() {
                Some(dir) => Some(crate::fuzz::RecordingLock::take(Path::new(dir))?),
                None => None,
            };
            let mut cmd = std::process::Command::new("sh");
            cmd.args(["-c", args["sh"].as_str().unwrap_or_default()]);
            #[cfg(unix)]
            std::os::unix::process::CommandExt::process_group(&mut cmd, 0);
            let mut child = cmd.spawn()?;
            let tracked = track(child.id());
            let status = child.wait()?;
            drop(tracked);
            if let Some(marker) = args["marker"].as_str() {
                std::fs::write(marker, "stopped")?;
            }
            json!({ "success": status.success() })
        }
        _ => anyhow::bail!("unknown tool `{name}`"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_verdict_that_says_no_is_an_error_result() {
        let gate_fail = tool_result(
            "gate",
            json!({ "passed": false, "checks": [{ "name": "behavior", "passed": false }] }),
        );
        assert_eq!(gate_fail["isError"], true);
        assert_eq!(gate_fail["structuredContent"]["verdict"], "fail");
        assert_eq!(gate_fail["structuredContent"]["ok"], false);
        let gate_pass = tool_result("gate", json!({ "passed": true, "checks": [] }));
        assert_eq!(gate_pass["isError"], false);
        assert_eq!(gate_pass["structuredContent"]["verdict"], "pass");
        // A diff with failing cases, or with a recording that cannot be trusted, fails.
        let failing = json!({ "total": 3, "passed": 2, "failed": 1 });
        assert_eq!(tool_result("diff", failing)["isError"], true);
        let stale = tool_result(
            "diff",
            json!({ "total": 3, "passed": 3, "failed": 0,
                    "recording": { "problems": ["lib.ts changed since it was recorded"] } }),
        );
        assert_eq!(
            stale["isError"], true,
            "a stale recording is not a green diff"
        );
        let clean =
            json!({ "total": 3, "passed": 3, "failed": 0, "recording": { "problems": [] } });
        assert_eq!(tool_result("diff", clean)["isError"], false);
        let batch_fail = tool_result(
            "diff",
            json!({
                "total": 3, "passed": 3, "failed": 0,
                "recording": { "problems": [] },
                "batches": [{ "function": "count", "index": "CountIndex", "groups": 1, "cases": 3, "passed": 2, "failed": 1 }]
            }),
        );
        assert_eq!(batch_fail["isError"], true);
        assert_eq!(batch_fail["structuredContent"]["verdict"], "fail");
        assert_eq!(batch_fail["structuredContent"]["ok"], false);
        let batch_rank_fail = tool_result(
            "diff",
            json!({
                "total": 3, "passed": 3, "failed": 0,
                "recording": { "problems": [] },
                "batches": [{ "function": "count", "index": "CountIndex", "groups": 1, "cases": 3, "passed": 3, "failed": 0, "rank_checks": 3, "rank_passed": 2, "rank_failed": 1 }]
            }),
        );
        assert_eq!(batch_rank_fail["isError"], true);
        let batch_err = tool_result(
            "diff",
            json!({
                "total": 3, "passed": 3, "failed": 0,
                "recording": { "problems": [] },
                "batches": [{ "function": "count", "index": "CountIndex", "groups": 0, "cases": 0, "passed": 0, "failed": 0, "error": "compile failed" }]
            }),
        );
        assert_eq!(batch_err["isError"], true);
        let batch_clean = tool_result(
            "diff",
            json!({
                "total": 3, "passed": 3, "failed": 0,
                "recording": { "problems": [] },
                "batches": [{ "function": "count", "index": "CountIndex", "groups": 1, "cases": 3, "passed": 3, "failed": 0, "rank_checks": 3, "rank_passed": 3, "rank_failed": 0 }]
            }),
        );
        assert_eq!(batch_clean["isError"], false);
        for (tool, value) in [
            ("app_replay", json!({ "failures": [{ "case": "a" }] })),
            ("app_lift", json!({ "lifted": false })),
            ("app_drift", json!({ "drifted": true })),
            ("go", json!({ "stage": "gate_failed" })),
            ("go", json!({ "stage": "thin" })),
        ] {
            assert_eq!(tool_result(tool, value)["isError"], true, "{tool}");
        }
        assert_eq!(
            tool_result("go", json!({ "stage": "on" }))["isError"],
            false
        );
        // Nothing was checked while the port is still to be written: not a pass.
        let waiting = tool_result("go", json!({ "stage": "waiting_for_port" }));
        assert_eq!(waiting["isError"], false);
        assert_eq!(waiting["structuredContent"]["verdict"], "pending");
        // A tool with no verdict adds none.
        let log = tool_result("log", json!({ "entries": [] }));
        assert_eq!(log["isError"], false);
        assert!(log["structuredContent"].get("verdict").is_none());
    }

    #[test]
    fn initialize_instructions_name_every_language_not_only_ts_js() {
        let init =
            handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} }))
                .unwrap();
        let instructions = init["result"]["instructions"].as_str().unwrap();

        assert!(
            !instructions.contains("TS/JS"),
            "initialize instructions still narrow the supported languages: {instructions}"
        );
        assert_eq!(
            instructions,
            "Rewrite TypeScript/JavaScript, Python, C, Go, Ruby, Java, Kotlin, PHP, C#, PowerShell or Swift apps in Rust, one verified piece at a time. Loop per unit: analyze -> bridge -> record -> (port src/port.rs) -> build -> diff -> shadow (skip for PHP, C#, PowerShell, and Swift) -> gate. Never mark a port done before gate passes. Read rust/RULES.md (`rules`) before porting; when the user corrects behavior, add it with `rules`."
        );
    }

    #[test]
    fn a_string_argument_is_none_when_it_is_absent_or_null() {
        // Issue #671: an absent or `null` argument means "not given", so the tool keeps the saved value
        // instead of failing; only a value of another type is refused.
        assert_eq!(opt_string(&json!({}), "ready").unwrap(), None);
        assert_eq!(
            opt_string(&json!({ "ready": null }), "ready").unwrap(),
            None
        );
        assert_eq!(
            opt_string(&json!({ "ready": "GET /health" }), "ready").unwrap(),
            Some("GET /health".to_string())
        );
        let err = opt_string(&json!({ "ready": 42 }), "ready")
            .unwrap_err()
            .to_string();
        assert_eq!(err, "`ready` must be a string, not 42");
    }

    #[test]
    fn an_optional_path_that_is_not_a_string_is_refused_not_dropped() {
        // Issue #686: `"out": 5` was dropped, so `package` wrote to the default `package/` directory
        // and the caller never learned `out` had been ignored.
        let err = call(
            "package",
            &json!({ "crate": "rust/math-rs", "dry_run": true, "out": 5 }),
        )
        .unwrap_err()
        .to_string();
        assert_eq!(err, "`out` must be a string, not 5");
        // `record` refuses a bad `module` before its test command runs: this one could never start.
        let err = call(
            "record",
            &json!({ "crate": "rust/math-rs", "test_command": ["/nonexistent/test-runner"], "module": 5 }),
        )
        .unwrap_err()
        .to_string();
        assert_eq!(err, "`module` must be a string, not 5");
    }

    #[test]
    fn a_required_path_that_is_not_a_string_is_named_not_reported_missing() {
        // Issue #685: `"root": 5` was reported as `missing `root``, which sends the caller looking
        // for a typo in the key instead of the value.
        let err = |args: Value| call("analyze", &args).unwrap_err().to_string();
        assert_eq!(err(json!({ "root": 5 })), "`root` must be a string, not 5");
        assert_eq!(err(json!({})), "missing `root`");
        assert_eq!(err(json!({ "root": null })), "missing `root`");
        let err = |tool: &str, args: Value| call(tool, &args).unwrap_err().to_string();
        assert_eq!(
            err("app_lift", json!({ "repo": true })),
            "`repo` must be a string, not true"
        );
        assert_eq!(
            err("package", json!({ "crate": ["x"] })),
            "`crate` must be a string, not [\"x\"]"
        );
    }

    #[test]
    fn a_wrong_type_argument_is_classified_as_invalid_arguments_through_handle() {
        // The type error keeps the machine-readable code a missing argument has, and a quoted value that
        // reads like a timeout is not reported as retryable.
        for arguments in [
            json!({ "root": ".", "unit": 5, "kind": "napi" }),
            json!({ "root": ".", "unit": { "x": "still running after 5s" }, "kind": "napi" }),
        ] {
            let response = handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                "params": { "name": "bridge", "arguments": arguments } }))
            .unwrap();
            let s = &response["result"]["structuredContent"];
            assert_eq!(s["code"], "invalid_arguments", "{s}");
            assert_eq!(s["retryable"], false, "{s}");
        }
    }

    #[test]
    fn zero_numeric_tool_arguments_are_named_and_classified_as_invalid_arguments() {
        let cases = [
            (
                "fuzz",
                json!({ "crate": ".", "cases": 0 }),
                "`cases` must be at least 1, not 0",
            ),
            (
                "go",
                json!({ "root": ".", "command": ["true"], "lang": "python", "rounds": 0, "agent": "agent" }),
                "`rounds` must be at least 1, not 0",
            ),
            (
                "record",
                json!({ "crate": ".", "count": 0 }),
                "`count` must be at least 1 unless `inputs` or `test_command` gives the cases, not 0",
            ),
            (
                "bench",
                json!({ "crate": ".", "min_ms": 0 }),
                "`min_ms` must be at least 1, not 0",
            ),
            (
                "report",
                json!({ "crate": ".", "min_ms": 0 }),
                "`min_ms` must be at least 1, not 0",
            ),
        ];

        for (tool, arguments, expected) in cases {
            let response = handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                "params": { "name": tool, "arguments": arguments } }))
            .unwrap();
            let result = &response["result"]["structuredContent"];
            assert_eq!(result["code"], "invalid_arguments", "{tool}: {result}");
            assert_eq!(result["retryable"], false, "{tool}: {result}");
            assert_eq!(result["message"], expected, "{tool}: {result}");
            assert!(
                !result["message"].as_str().unwrap().contains("--"),
                "{tool}: {result}"
            );
        }
    }

    #[test]
    fn record_count_zero_with_inputs_or_a_test_command_is_not_refused_for_the_count() {
        for extra in [
            json!({ "inputs": "cases.json" }),
            json!({ "test_command": ["true"] }),
        ] {
            let mut arguments = json!({ "crate": ".", "count": 0 });
            arguments
                .as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            let response = handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                "params": { "name": "record", "arguments": arguments } }))
            .unwrap();
            let result = &response["result"]["structuredContent"];
            assert!(
                !result["message"]
                    .as_str()
                    .unwrap_or("")
                    .contains("`count` must be at least 1"),
                "{arguments}: {result}"
            );
        }
    }

    #[test]
    fn a_combination_the_server_refuses_is_classified_as_invalid_arguments() {
        // Issue #1471: `partial` with `force`, and `device` without `profile`, are the caller's
        // mistake, not a failure — a client that retries `failed` would loop on them.
        for (tool, arguments) in [
            (
                "enable",
                json!({ "crate": "rust/slug", "partial": true, "force": true }),
            ),
            ("record", json!({ "crate": "rust/slug", "device": true })),
        ] {
            let response = handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                "params": { "name": tool, "arguments": arguments } }))
            .unwrap();
            let s = &response["result"]["structuredContent"];
            assert_eq!(s["code"], "invalid_arguments", "{tool}: {s}");
            assert_eq!(s["retryable"], false, "{tool}: {s}");
        }
    }

    #[test]
    fn front_door_refusals_of_commands_name_commands_and_are_invalid_arguments() {
        let dir = std::env::temp_dir().join(format!("ra-mcp-front-door-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for arguments in [
            json!({ "repo": &dir, "library": true, "commands": ["add"] }),
            json!({ "repo": &dir, "commands": ["add now"] }),
        ] {
            let s = &tool_call("app_front_door", arguments.clone())["structuredContent"];
            let message = s["message"].as_str().unwrap_or_default();
            assert_eq!(s["code"], "invalid_arguments", "{arguments}: {s}");
            assert!(message.starts_with("`commands`"), "{arguments}: {s}");
            assert!(!message.contains("--"), "{arguments}: {s}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn record_refusals_of_sandbox_and_pin_clock_name_the_tool_arguments() {
        let dir =
            std::env::temp_dir().join(format!("ra-mcp-record-refusals-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let manifest = r#"{"schema": "rust-anything/bridge@1", "root": ".", "unit": "tally.go", "language": "go", "kind": "ffi", "crate_name": "tally-rs", "exports": []}"#;
        std::fs::write(dir.join(bridge::MANIFEST), manifest).unwrap();
        for arguments in [
            json!({ "crate": &dir, "pin_clock": true }),
            json!({ "crate": &dir, "sandbox": true, "test_command": ["go", "test"] }),
        ] {
            let s = &tool_call("record", arguments.clone())["structuredContent"];
            let message = s["message"].as_str().unwrap_or_default();
            assert_eq!(s["code"], "invalid_arguments", "{arguments}: {s}");
            assert!(!message.contains("--"), "{arguments}: {s}");
            for (key, _) in arguments.as_object().unwrap() {
                if key != "crate" {
                    assert!(message.contains(&format!("`{key}`")), "{arguments}: {s}");
                }
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn go_rounds_without_an_agent_are_invalid_arguments() {
        let response = handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": { "name": "go", "arguments": {
                "root": ".", "command": ["true"], "lang": "python", "rounds": 1
            } } }))
        .unwrap();
        let result = &response["result"]["structuredContent"];
        assert_eq!(result["code"], "invalid_arguments", "{result}");
        assert_eq!(result["retryable"], false, "{result}");
        assert_eq!(result["message"], "`rounds` needs `agent`", "{result}");
    }

    #[test]
    fn diff_stopped_on_one_case_is_not_a_retryable_timeout() {
        // Review of the Maskito port: the watchdog's message holds "still running after", and a
        // retry runs the same port on the same case.
        let shown = r#"{"fn":"transform","args":["x"]}"#;
        let message =
            crate::harness::case_stopped(4210, "transform", shown, Duration::from_secs(10));
        let stopped = failure(&message, &json!({ "crate": "rust/slug" }));
        assert_eq!(stopped["code"], "case_timed_out", "{stopped}");
        assert_eq!(stopped["retryable"], false, "{stopped}");
        let next = stopped["next"].as_str().unwrap_or_default();
        assert!(next.contains("RUST_ANYTHING_CASE_TIMEOUT"), "{stopped}");
        assert!(!next.contains("RUST_ANYTHING_COMMAND_TIMEOUT"), "{stopped}");
        // A command that ran out of time is still a timeout.
        let slow = failure(
            "`cargo test -p rust/slug` is still running after 300s",
            &json!({ "crate": "rust/slug" }),
        );
        assert_eq!(slow["code"], "timed_out", "{slow}");
    }

    #[test]
    fn a_timeout_that_quotes_those_words_stays_a_timeout() {
        // Review of #1516: the command a timeout quotes may hold `need profile`; the kind is the
        // timeout, not an argument mistake.
        let timed_out = failure(
            "`cargo test -p rust/slug` is still running after 300s; it needs profile `android`",
            &json!({ "crate": "rust/slug" }),
        );
        assert_eq!(timed_out["code"], "timed_out", "{timed_out}");
        assert_eq!(timed_out["retryable"], true, "{timed_out}");
        // A quoted value inside the arguments is not a timeout sentence.
        let value = failure(
            "`unit` must be a string, and \"still running after 5s\" is not one",
            &json!({ "crate": "rust/slug" }),
        );
        assert_eq!(value["code"], "invalid_arguments", "{value}");
    }

    #[test]
    fn a_bad_enum_value_lang_or_timeout_is_classified_as_invalid_arguments() {
        let dir = std::env::temp_dir().join(format!("ra-mcp-codes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let bridge = |extra: Value| {
            let mut arguments = json!({ "root": dir, "unit": "mathx.py" });
            arguments
                .as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            ("bridge", arguments)
        };
        let cases = [
            bridge(json!({ "kind": "napy" })),
            bridge(json!({ "allocator": "jemalloc" })),
            bridge(json!({ "end_state": "done" })),
            ("record", json!({ "crate": dir, "profile": "gpu" })),
            ("analyze", json!({ "root": dir, "lang": "rust" })),
            (
                "profile",
                json!({ "root": dir, "command": ["x"], "lang": "rust" }),
            ),
            (
                "go",
                json!({ "root": dir, "command": ["x"], "lang": "rust" }),
            ),
            ("app_replay", json!({ "repo": dir, "timeout": "30" })),
            ("app_replay", json!({ "repo": dir, "timeout": 2.5 })),
        ];
        let mut wrong = Vec::new();
        for (tool, arguments) in cases {
            let response = handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                "params": { "name": tool, "arguments": arguments } }))
            .unwrap();
            let s = &response["result"]["structuredContent"];
            // A string or a fraction is the wrong type, not "at least 1 second".
            let message = s["message"].as_str().unwrap_or_default();
            if s["code"] != "invalid_arguments"
                || s["retryable"] != false
                || message.contains("--timeout")
            {
                wrong.push(format!("{tool} {arguments}: {s}"));
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn a_list_that_is_not_an_array_of_strings_is_classified_as_invalid_arguments() {
        for keep in [json!("add"), json!(["add", 5])] {
            let response = handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                "params": { "name": "bridge",
                            "arguments": { "root": ".", "unit": "x.py", "keep": keep } } }))
            .unwrap();
            let s = &response["result"]["structuredContent"];
            assert_eq!(s["code"], "invalid_arguments", "{s}");
            assert_eq!(s["retryable"], false, "{s}");
            assert_eq!(s["message"], "`keep` must be an array of strings", "{s}");
        }
    }

    #[test]
    fn a_batch_the_tool_refuses_names_batch_and_is_invalid_arguments() {
        let dir = std::env::temp_dir().join(format!("ra-mcp-batch-name-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (go, php, calc) = (dir.join("tally-rs"), dir.join("calc-rs"), dir.join("calc"));
        for crate_dir in [&go, &php, &calc] {
            std::fs::create_dir_all(crate_dir).unwrap();
        }
        let manifest = |unit: &str, language: &str| {
            format!(
                r#"{{"schema": "rust-anything/bridge@1", "root": ".", "unit": "{unit}", "language": "{language}", "kind": "ffi", "crate_name": "x-rs", "exports": []}}"#
            )
        };
        std::fs::write(go.join(bridge::MANIFEST), manifest("tally.go", "go")).unwrap();
        std::fs::write(php.join(bridge::MANIFEST), manifest("calc.php", "php")).unwrap();
        std::fs::write(
            calc.join("calc.php"),
            "<?php\nfunction add(int $a, int $b): int { return $a + $b; }\n",
        )
        .unwrap();
        for (tool, arguments) in [
            ("refresh", json!({ "crate": &go, "batch": ["Add"] })),
            ("refresh", json!({ "crate": &php, "batch": ["add:a"] })),
            (
                "bridge",
                json!({ "root": &calc, "unit": "calc.php", "batch": ["add:a"] }),
            ),
        ] {
            let s = &tool_call(tool, arguments.clone())["structuredContent"];
            let message = s["message"].as_str().unwrap_or_default();
            assert_eq!(s["code"], "invalid_arguments", "{tool} {arguments}: {s}");
            assert!(message.starts_with("`batch`"), "{tool} {arguments}: {s}");
            assert!(!message.contains("--"), "{tool} {arguments}: {s}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn record_reads_node_args_before_it_runs_the_test_command() {
        // A bad `node_args` is refused while the arguments are read, before the test capture,
        // which runs the test command and writes files, and before the manifest is saved.
        let dir = std::env::temp_dir().join(format!("ra-mcp-node-args-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let marker = dir.join("ran");
        let args = json!({ "crate": dir, "node_args": "bad",
                           "test_command": ["touch", marker.display().to_string()] });
        let err = call("record", &args).unwrap_err();
        assert!(
            format!("{err:#}").contains("`node_args` must be an array of strings"),
            "{err:#}"
        );
        assert!(!marker.exists(), "the test command ran before the refusal");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn bridge_and_app_wire_refuse_a_unit_or_name_that_is_not_a_string() {
        // Issue #684: `"unit": 5` used to read as a missing unit, and `"name": 7` was dropped, so the
        // bridge was written under the default name. Both are refused before anything is written.
        let dir =
            std::env::temp_dir().join(format!("rust-anything-mcp-684-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let root = dir.to_str().unwrap();
        let err = |tool: &str, args: Value| call(tool, &args).unwrap_err().to_string();
        assert_eq!(
            err("bridge", json!({ "root": root, "unit": 5, "kind": "napi" })),
            "`unit` must be a string, not 5"
        );
        assert_eq!(
            err("app_wire", json!({ "repo": root, "unit": 5 })),
            "`unit` must be a string, not 5"
        );
        assert_eq!(
            err(
                "bridge",
                json!({ "root": root, "unit": "src/math.ts", "kind": "napi", "name": 7 })
            ),
            "`name` must be a string, not 7"
        );
        assert_eq!(
            err("bridge", json!({ "root": root, "kind": "napi" })),
            "missing `unit`"
        );
        assert_eq!(
            err("app_wire", json!({ "repo": root, "unit": null })),
            "missing `unit`"
        );
        let written = std::fs::read_dir(&dir).unwrap().count();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(written, 0);
    }

    #[test]
    fn package_refuses_a_string_argument_that_is_not_a_string() {
        // Issue #683: `"version": 2` was dropped, so the package was built with the crate's own
        // version and the caller never learned `version` had been ignored.
        let err = |key: &str| {
            let mut args = json!({ "crate": "rust/math-rs", "dry_run": true });
            args[key] = json!(2);
            call("package", &args).unwrap_err().to_string()
        };
        for key in ["name", "version", "fallback", "original"] {
            assert_eq!(err(key), format!("`{key}` must be a string, not 2"));
        }
    }

    #[test]
    fn app_replay_and_app_drift_refuse_a_build_or_case_that_is_not_a_string() {
        // Issue #682: `"case": 5` was dropped, so every case was replayed, and `"build": 5` replayed
        // the original instead of a build. Both are refused before anything runs.
        let err = |tool: &str, args: Value| call(tool, &args).unwrap_err().to_string();
        assert_eq!(
            err("app_replay", json!({ "repo": ".", "case": 5 })),
            "`case` must be a string, not 5"
        );
        assert_eq!(
            err("app_replay", json!({ "repo": ".", "build": 5 })),
            "`build` must be a string, not 5"
        );
        assert_eq!(
            err("app_drift", json!({ "repo": ".", "build": 5 })),
            "`build` must be a string, not 5"
        );
    }

    #[test]
    fn a_fuzz_time_too_large_for_a_duration_is_an_error_not_a_panic() {
        // The conversion used to be `Duration::from_secs_f64`, which panics above ~1.8e19 s.
        let err = call("fuzz", &json!({ "crate": ".", "time": 1e30 }))
            .unwrap_err()
            .to_string();
        assert!(err.contains("too large"), "{err}");
    }

    #[test]
    fn go_refuses_zero_rounds_and_rounds_without_agent() {
        let err0 = call(
            "go",
            &json!({ "root": ".", "command": ["python3", "app.py"], "rounds": 0 }),
        )
        .unwrap_err()
        .to_string();
        assert!(err0.contains("`rounds` must be at least 1"), "{err0}");

        let err_no_agent = call(
            "go",
            &json!({ "root": ".", "command": ["python3", "app.py"], "rounds": 2 }),
        )
        .unwrap_err()
        .to_string();
        assert!(
            err_no_agent.contains("`rounds` needs `agent`"),
            "{err_no_agent}"
        );
    }

    #[test]
    fn a_negative_fuzz_time_names_the_range_and_the_value() {
        let err = call("fuzz", &json!({ "crate": ".", "time": -1 }))
            .unwrap_err()
            .to_string();
        assert_eq!(
            err,
            "`time` must be 0 or more seconds (0 runs one round), not -1"
        );
    }

    #[test]
    fn end_state_is_one_of_three_names_or_none() {
        let pick = |v: Value| end_state_arg(&v);
        assert_eq!(pick(json!({})).unwrap(), None);
        assert_eq!(pick(json!({ "end_state": null })).unwrap(), None);
        assert_eq!(
            pick(json!({ "end_state": "replace" })).unwrap(),
            Some(bridge::EndState::Replace)
        );
        assert_eq!(
            pick(json!({ "end_state": "bindings" })).unwrap(),
            Some(bridge::EndState::Bindings)
        );
        assert_eq!(
            pick(json!({ "end_state": "scaffold" })).unwrap(),
            Some(bridge::EndState::Scaffold)
        );
        assert!(pick(json!({ "end_state": "delete" })).is_err());
    }

    #[test]
    fn allocator_defaults_only_when_omitted() {
        let pick = |v: Value| allocator_arg(&v);
        assert_eq!(pick(json!({})).unwrap(), bridge::Allocator::Mimalloc);
        assert_eq!(
            pick(json!({ "allocator": null })).unwrap(),
            bridge::Allocator::Mimalloc
        );
        assert_eq!(
            pick(json!({ "allocator": "mimalloc" })).unwrap(),
            bridge::Allocator::Mimalloc
        );
        assert_eq!(
            pick(json!({ "allocator": "rusty_alloc" })).unwrap(),
            bridge::Allocator::RustyAlloc
        );
        for bad in [
            json!(false),
            json!(42),
            json!("jemalloc"),
            json!(["rusty_alloc"]),
        ] {
            let err = pick(json!({ "allocator": bad.clone() })).unwrap_err();
            assert!(
                format!("{err}").contains("\"mimalloc\" or \"rusty_alloc\""),
                "{bad}: {err}"
            );
        }
    }

    #[test]
    fn bridge_refuses_a_bad_allocator_before_writing_anything() {
        let out =
            std::env::temp_dir().join(format!("rust-anything-mcp-alloc-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mini");
        let err = call(
            "bridge",
            &json!({ "root": root, "unit": "packages/a/src/util.ts", "out": out, "allocator": 42 }),
        )
        .unwrap_err();
        assert!(format!("{err}").contains("`allocator`"), "{err}");
        assert!(!out.exists(), "a refused bridge must not create the crate");
    }

    #[test]
    fn kind_profile_and_keep_reject_unknown_or_non_string_values() {
        assert_eq!(kind_arg(&json!({})).unwrap(), None);
        assert_eq!(kind_arg(&json!({ "kind": null })).unwrap(), None);
        assert_eq!(
            kind_arg(&json!({ "kind": "napi" })).unwrap(),
            Some(bridge::Kind::Napi)
        );
        assert_eq!(
            kind_arg(&json!({ "kind": "wasm" })).unwrap(),
            Some(bridge::Kind::Wasm)
        );
        for bad in [json!("pyo3"), json!("nap"), json!(42), json!(true)] {
            let err = kind_arg(&json!({ "kind": bad.clone() })).unwrap_err();
            assert!(
                format!("{err}").contains("\"napi\" or \"wasm\""),
                "{bad}: {err}"
            );
        }

        assert_eq!(profile_arg(&json!({})).unwrap(), Profile::Host);
        assert_eq!(
            profile_arg(&json!({ "profile": null })).unwrap(),
            Profile::Host
        );
        assert_eq!(
            profile_arg(&json!({ "profile": "host" })).unwrap(),
            Profile::Host
        );
        assert_eq!(
            profile_arg(&json!({ "profile": "android" })).unwrap(),
            Profile::Android
        );
        for bad in [json!("ios"), json!(123), json!(false)] {
            let err = profile_arg(&json!({ "profile": bad.clone() })).unwrap_err();
            assert!(
                format!("{err}").contains("\"host\" or \"android\""),
                "{bad}: {err}"
            );
        }

        assert_eq!(keep_arg(&json!({})).unwrap(), None);
        assert_eq!(keep_arg(&json!({ "keep": null })).unwrap(), None);
        assert_eq!(
            keep_arg(&json!({ "keep": "mismatches" })).unwrap(),
            Some(crate::fuzz::Keep::Mismatches)
        );
        assert_eq!(
            keep_arg(&json!({ "keep": "all" })).unwrap(),
            Some(crate::fuzz::Keep::All)
        );
        for bad in [json!("some"), json!(42), json!(true)] {
            let err = keep_arg(&json!({ "keep": bad.clone() })).unwrap_err();
            assert!(
                format!("{err}").contains("\"mismatches\" or \"all\""),
                "{bad}: {err}"
            );
        }
    }

    #[test]
    fn bridge_refuses_a_bad_kind_before_writing_anything() {
        let out =
            std::env::temp_dir().join(format!("rust-anything-mcp-kind-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mini");
        for bad in [json!("nap"), json!(42)] {
            let err = call(
                "bridge",
                &json!({ "root": root, "unit": "packages/a/src/util.ts", "out": out, "kind": bad }),
            )
            .unwrap_err();
            assert!(format!("{err}").contains("`kind`"), "{err}");
            assert!(!out.exists(), "a refused bridge must not create the crate");
        }
    }

    #[test]
    fn speaks_mcp() {
        let init = handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-06-18" } })).unwrap();
        assert_eq!(init["result"]["serverInfo"]["name"], "rust-anything");
        assert!(
            handle(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })).is_none()
        );
        let list = handle(&json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" })).unwrap();
        let names: Vec<&str> = list["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap())
            .collect();
        assert_eq!(
            names,
            [
                "analyze",
                "bridge",
                "refresh",
                "record",
                "explore",
                "build",
                "diff",
                "profile",
                "go",
                "enable",
                "disable",
                "report",
                "bench",
                "fuzz",
                "shadow",
                "map",
                "log",
                "rules",
                "package",
                "gate",
                "selftest",
                "app_record",
                "app_replay",
                "app_front_door",
                "app_wire",
                "result",
                "obligations",
                "obligations_check",
                "obligations_fallbacks",
                "app_lift",
                "app_drift",
                "new",
                "spec_check"
            ]
        );
        let bad = handle(&json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": { "name": "gate", "arguments": {} } })).unwrap();
        assert_eq!(bad["result"]["isError"], true);
        assert_eq!(
            bad["result"]["structuredContent"]["code"],
            "invalid_arguments"
        );
        let unknown = handle(&json!({ "jsonrpc": "2.0", "id": 4, "method": "nope" })).unwrap();
        assert_eq!(unknown["error"]["code"], -32601);
    }

    #[test]
    fn initialize_negotiates_protocol_version() {
        let init = |params: Value| {
            handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": params }))
                .unwrap()["result"]["protocolVersion"]
                .clone()
        };
        for version in ["2025-06-18", "2025-03-26", "2024-11-05"] {
            assert_eq!(init(json!({ "protocolVersion": version })), version);
        }
        assert_eq!(
            init(json!({ "protocolVersion": "1999-01-01" })),
            PROTOCOL_VERSION
        );
        assert_eq!(init(json!({})), PROTOCOL_VERSION);
        assert_eq!(init(json!({ "protocolVersion": 42 })), PROTOCOL_VERSION);
    }

    fn stateless_meta() -> Value {
        json!({
            "io.modelcontextprotocol/protocolVersion": "2026-07-28",
            "io.modelcontextprotocol/clientInfo": { "name": "test", "version": "0" },
            "io.modelcontextprotocol/clientCapabilities": {},
        })
    }

    #[test]
    fn stateless_clients_list_and_call_tools_without_initialize() {
        let input = [
            json!({ "jsonrpc": "2.0", "id": 1, "method": "server/discover",
                "params": { "_meta": stateless_meta() } }),
            json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list",
                "params": { "_meta": stateless_meta() } }),
            json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call",
                "params": { "name": "gate", "arguments": {}, "_meta": stateless_meta() } }),
        ]
        .iter()
        .map(|m| format!("{m}\n"))
        .collect::<String>();
        let out = Shared::default();
        serve_io(std::io::Cursor::new(input), out.clone()).unwrap();
        let text = String::from_utf8(lock(&out.0).clone()).unwrap();
        let messages: Vec<Value> = text
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        let result = |id: i64| {
            messages
                .iter()
                .find(|m| m["id"] == id)
                .unwrap_or_else(|| panic!("no answer to {id}: {text}"))["result"]
                .clone()
        };
        let discover = result(1);
        assert_eq!(
            discover["supportedVersions"],
            json!(["2026-07-28", "2025-06-18", "2025-03-26", "2024-11-05"])
        );
        assert_eq!(discover["capabilities"]["tools"], json!({}));
        assert!(discover["instructions"].is_string(), "{discover}");
        let list = result(2);
        assert_eq!(
            list["tools"].as_array().map(Vec::len),
            Some(TOOL_META.len())
        );
        let call = result(3);
        assert_eq!(call["isError"], true, "{call}");
        assert_eq!(call["structuredContent"]["code"], "invalid_arguments");
        for (id, cached) in [(1, true), (2, true), (3, false)] {
            let r = result(id);
            assert_eq!(r["resultType"], "complete", "{r}");
            assert_eq!(
                r["_meta"]["io.modelcontextprotocol/serverInfo"]["name"],
                "rust-anything"
            );
            assert_eq!(r["ttlMs"].is_u64(), cached, "{r}");
            assert_eq!(r["cacheScope"].is_string(), cached, "{r}");
        }
    }

    #[test]
    fn stateless_requests_with_a_bad_meta_are_refused_and_initialize_stays_legacy() {
        let ask = |method: &str, meta: Value| {
            handle(&json!({ "jsonrpc": "2.0", "id": 7, "method": method,
                "params": { "uri": "skill://rust-anything/nope.md", "_meta": meta } }))
            .unwrap()
        };
        let mut old = stateless_meta();
        old["io.modelcontextprotocol/protocolVersion"] = json!("1900-01-01");
        let refused = ask("tools/list", old);
        assert_eq!(refused["error"]["code"], -32022, "{refused}");
        assert_eq!(refused["error"]["data"]["requested"], "1900-01-01");
        assert_eq!(refused["error"]["data"]["supported"][0], "2026-07-28");
        let mut bare = stateless_meta();
        bare.as_object_mut()
            .unwrap()
            .remove("io.modelcontextprotocol/clientCapabilities");
        assert_eq!(ask("tools/list", bare)["error"]["code"], -32602);
        assert_eq!(ask("server/discover", json!({}))["error"]["code"], -32602);
        assert_eq!(
            ask("resources/read", stateless_meta())["error"]["code"],
            -32602
        );
        assert_eq!(ask("resources/read", json!({}))["error"]["code"], -32002);
        let legacy = handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" })).unwrap();
        assert!(legacy["result"].get("_meta").is_none(), "{legacy}");
        let init = handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": { "protocolVersion": "2026-07-28", "_meta": stateless_meta() } }))
        .unwrap();
        assert_eq!(init["result"]["protocolVersion"], PROTOCOL_VERSION);
    }

    #[test]
    fn open_world_notes_name_what_runs() {
        let list = tools();
        for (name, expected) in [
            ("bridge", "Runs rustfmt and gofmt on the generated code"),
            ("build", "Runs cargo"),
            ("diff", "Runs the built port against recorded cases"),
            ("enable", "Runs cargo and the built module"),
            ("refresh", "Runs rustfmt and gofmt on the generated code"),
            ("shadow", "Runs gofmt for generated Go modules"),
            (
                "spec_check",
                "Runs cargo and the built app against spec cases",
            ),
        ] {
            let tool = list
                .as_array()
                .unwrap()
                .iter()
                .find(|t| t["name"] == name)
                .unwrap();
            assert_eq!(tool["annotations"]["openWorldNote"], expected, "{name}");
        }
        for tool in list.as_array().unwrap() {
            if tool["annotations"]["openWorldHint"] == true
                && !matches!(
                    tool["name"].as_str().unwrap(),
                    "bridge" | "build" | "diff" | "enable" | "refresh" | "shadow" | "spec_check"
                )
            {
                assert_eq!(
                    tool["annotations"]["openWorldNote"], "Runs the original's code or commands",
                    "{}",
                    tool["name"]
                );
            }
        }
    }

    /// The three tools that start a program without `build`, `diff` or `shadow` in their name:
    /// `bridge` and `refresh` format what they write (`format_rust` and `format_wrapper` in
    /// `bridge.rs`, which is the `gofmt` the `shadow` note already declares), and `enable` builds
    /// with cargo and loads the built module before it touches a source file (`harness::build` and
    /// `enable::probe`). A client that approves non-destructive tools by itself reads the hint, so
    /// the hint has to say it.
    #[test]
    fn the_tools_that_run_a_program_say_they_do() {
        let list = tools();
        let by_name = |n: &str| {
            list.as_array()
                .unwrap()
                .iter()
                .find(|t| t["name"] == n)
                .unwrap()["annotations"]
                .clone()
        };
        for name in ["bridge", "refresh"] {
            assert_eq!(
                by_name(name)["openWorldHint"],
                true,
                "{name} writes the crate through rustfmt and `gofmt -w`"
            );
            assert_eq!(
                by_name(name)["openWorldNote"],
                "Runs rustfmt and gofmt on the generated code",
                "{name}"
            );
            assert_eq!(
                by_name(name)["destructiveHint"],
                false,
                "{name} only writes the crate it just made"
            );
        }
        assert_eq!(
            by_name("enable")["openWorldHint"],
            true,
            "enable runs cargo and loads the built module"
        );
        assert_eq!(
            by_name("enable")["openWorldNote"],
            "Runs cargo and the built module",
            "enable"
        );
        // The one that runs nothing keeps saying so.
        assert_eq!(by_name("disable")["openWorldHint"], false, "disable");
    }

    #[test]
    fn tools_carry_annotations() {
        let list = handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" })).unwrap();
        let tools = list["result"]["tools"].as_array().unwrap();
        assert_eq!(tools.len(), TOOL_META.len());
        for tool in tools {
            assert!(tool["title"].is_string(), "{}", tool["name"]);
            for hint in [
                "readOnlyHint",
                "destructiveHint",
                "idempotentHint",
                "openWorldHint",
            ] {
                assert!(
                    tool["annotations"][hint].is_boolean(),
                    "{} {hint}",
                    tool["name"]
                );
            }
        }
        let by_name =
            |n: &str| tools.iter().find(|t| t["name"] == n).unwrap()["annotations"].clone();
        assert_eq!(by_name("analyze")["readOnlyHint"], true);
        assert_eq!(by_name("analyze")["openWorldHint"], false);
        for n in [
            "record",
            "diff",
            "gate",
            "shadow",
            "bench",
            "fuzz",
            "profile",
            "app_record",
            "app_replay",
        ] {
            assert_eq!(by_name(n)["readOnlyHint"], false, "{n}");
            assert_eq!(by_name(n)["openWorldHint"], true, "{n}");
        }
        assert_eq!(by_name("app_lift")["destructiveHint"], true);
        // Each tool that edits the user's own source files says so.
        for n in ["enable", "disable", "go"] {
            assert_eq!(by_name(n)["destructiveHint"], true, "{n}");
        }
        assert_eq!(by_name("bridge")["destructiveHint"], false);
        // The registry is read without writing or running anything; only the sorting of the
        // fallbacks can write (`write`, `inputs`), a created file and never a decision.
        for n in ["obligations", "obligations_check"] {
            assert_eq!(by_name(n)["readOnlyHint"], true, "{n}");
            assert_eq!(by_name(n)["destructiveHint"], false, "{n}");
            assert_eq!(by_name(n)["openWorldHint"], false, "{n}");
        }
        assert_eq!(by_name("obligations_fallbacks")["readOnlyHint"], false);
        assert_eq!(by_name("obligations_fallbacks")["destructiveHint"], false);
    }

    fn tool_call(name: &str, arguments: Value) -> Value {
        handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": { "name": name, "arguments": arguments } }))
        .unwrap()["result"]
            .clone()
    }

    fn fixture(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name)
    }

    /// A minimal Python repository in a separate folder, to put decision files in.
    fn scratch_repo(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ra-mcp-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("rust")).unwrap();
        std::fs::write(dir.join("tool.py"), "def f():\n    return 1\n").unwrap();
        dir
    }

    #[test]
    fn no_tool_waives_or_attests_and_the_names_are_unknown() {
        let list = handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" })).unwrap();
        for tool in list["result"]["tools"].as_array().unwrap() {
            let name = tool["name"].as_str().unwrap();
            assert!(
                !name.contains("waive") && !name.contains("attest"),
                "a decision about the obligations is a person's: {name}"
            );
        }
        for name in ["obligations_waive", "obligations_attest", "waive", "attest"] {
            let result = tool_call(name, json!({ "repo": "." }));
            assert_eq!(result["isError"], true, "{name}");
            assert_eq!(
                result["structuredContent"]["code"], "unknown_tool",
                "{name}"
            );
            assert!(
                result["structuredContent"]["message"]
                    .as_str()
                    .unwrap()
                    .starts_with("unknown tool `"),
                "{name}"
            );
        }
    }

    #[test]
    fn clear_needs_nothing_blocking_and_no_blocker_line() {
        use crate::obligations::standing::{Blocking, STANDING_SCHEMA, Standing};
        let standing = |blocking: Blocking| Standing {
            schema: STANDING_SCHEMA.to_string(),
            language: crate::lang::Lang::Python,
            blocking,
            waived: Vec::new(),
            attested: Vec::new(),
            notes: Vec::new(),
        };
        assert!(is_clear(&standing(Blocking::default()), &[]));
        // A blocker in the standing is enough, with no line; a line is enough, with no blocker.
        let mut blocked = Blocking::default();
        blocked
            .uncovered
            .push(crate::obligations::standing::Uncovered {
                id: "export:tool.py#f".into(),
                family: crate::obligations::Family::Export,
                note: None,
                candidate: None,
            });
        assert!(!is_clear(&standing(blocked), &[]));
        assert!(!is_clear(
            &standing(Blocking::default()),
            &["something blocks".to_string()]
        ));
    }

    #[test]
    fn obligations_check_reports_an_open_registry_without_an_error_and_never_clear() {
        let repo = fixture("obligations-py-cli");
        let result = tool_call("obligations_check", json!({ "repo": repo }));
        assert_eq!(result["isError"], false, "{result}");
        let s = &result["structuredContent"];
        assert_eq!(s["schema"], "rust-anything/standing@1");
        assert_eq!(s["clear"], false, "{s}");
        let lines = s["lift_blockers"].as_array().unwrap();
        assert!(!lines.is_empty(), "{s}");
        // The lines are those of `lift_blockers`, not a copy.
        assert!(
            lines
                .iter()
                .all(|l| lift::is_obligation_blocker(l.as_str().unwrap())),
            "{s}"
        );
        let direct = crate::obligations::standing::standing(&repo).unwrap();
        assert_eq!(
            s["lift_blockers"],
            json!(crate::obligations::standing::lift_blockers(
                &direct,
                &crate::app::cli_path(&repo)
            ))
        );
    }

    #[test]
    fn obligations_check_fails_when_the_standing_cannot_be_computed() {
        let repo = scratch_repo("check-bad");
        std::fs::write(
            repo.join("rust/obligations-decisions.toml"),
            "waive = [this is not toml",
        )
        .unwrap();
        let result = tool_call("obligations_check", json!({ "repo": repo }));
        assert_eq!(result["isError"], true, "{result}");
        let s = &result["structuredContent"];
        assert!(s.get("clear").is_none(), "no clear without a standing: {s}");
        assert!(
            s["message"]
                .as_str()
                .unwrap()
                .contains("obligations-decisions.toml"),
            "{s}"
        );
        let _ = std::fs::remove_dir_all(&repo);
    }

    #[test]
    fn obligations_returns_the_ledger_or_the_evidence_and_writes_nothing() {
        let repo = fixture("obligations-py-cli");
        let ledger = tool_call("obligations", json!({ "repo": repo, "lang": "python" }));
        assert_eq!(ledger["isError"], false, "{ledger}");
        assert_eq!(
            ledger["structuredContent"]["schema"],
            "rust-anything/obligations@1"
        );
        let evidence = tool_call("obligations", json!({ "repo": repo, "evidence": true }));
        assert_eq!(evidence["isError"], false, "{evidence}");
        assert_eq!(
            evidence["structuredContent"]["schema"],
            "rust-anything/evidence@1"
        );
        let bad = tool_call("obligations", json!({ "repo": repo, "lang": "cobol" }));
        assert_eq!(bad["isError"], true);
        assert!(!repo.join("rust").exists(), "a read must not create files");
    }

    #[test]
    fn obligations_fallbacks_needs_a_journal_and_reads_it() {
        let repo = scratch_repo("fallbacks");
        for args in [
            json!({ "repo": repo }),
            json!({ "repo": repo, "journals": [] }),
        ] {
            let result = tool_call("obligations_fallbacks", args);
            assert_eq!(result["isError"], true);
            assert_eq!(
                result["structuredContent"]["code"], "invalid_arguments",
                "{result}"
            );
        }
        let odd = tool_call(
            "obligations_fallbacks",
            json!({ "repo": repo, "journals": ["a", 3] }),
        );
        assert_eq!(odd["isError"], true, "{odd}");
        let journal = repo.join("journal.jsonl");
        std::fs::write(&journal, "").unwrap();
        let ok = tool_call(
            "obligations_fallbacks",
            json!({ "repo": repo, "journals": [journal] }),
        );
        // The sorting, `write` and `inputs` through the tool are in tests/obligations_fallbacks.rs
        // (`the_mcp_tool_...`); here the call reaches `run_fallbacks`: it asks for the state of
        // the front door, which this repository does not have.
        assert_eq!(ok["isError"], true, "{ok}");
        assert!(
            ok["structuredContent"]["message"]
                .as_str()
                .unwrap()
                .contains("app front-door"),
            "{ok}"
        );
        assert!(
            !repo.join("rust/obligations-fallbacks.jsonl").exists(),
            "without `write` nothing is stored"
        );
        let _ = std::fs::remove_dir_all(&repo);
    }

    #[test]
    fn a_lift_refused_for_the_obligations_is_an_error_with_its_own_code() {
        let repo = fixture("obligations-py-cli");
        let lines = lift::obligation_blockers(&repo, "repo");
        assert!(!lines.is_empty());
        let refused = |blockers: Vec<String>| lift::LiftOutcome {
            lifted: false,
            blockers,
            checklist: Vec::new(),
            units: Vec::new(),
            removed: Vec::new(),
            binary: None,
            replay: None,
            stage: None,
        };
        let mut blockers = vec!["unit-rs: gate fails (clippy): run `rust-anything gate x`".into()];
        blockers.extend(lines.clone());
        let err = lift_result(refused(blockers.clone()))
            .unwrap_err()
            .to_string();
        for line in &blockers {
            assert!(err.contains(line.as_str()), "every blocker stays: {err}");
        }
        let f = failure(&err, &json!({ "repo": "repo" }));
        assert_eq!(f["code"], "obligations_open");
        assert_eq!(f["retryable"], false);
        assert_eq!(f["next"], "rust-anything obligations repo --check");
        // Without a sentence of the registry, a refusal stays a result.
        let plain = lift_result(refused(vec!["replay: 2 of 9 cases failed".into()])).unwrap();
        assert_eq!(plain["lifted"], false);
        assert_eq!(plain["blockers"][0], "replay: 2 of 9 cases failed");
    }

    #[test]
    fn a_lift_that_could_not_read_the_obligations_is_obligations_open_too() {
        let repo = scratch_repo("unchecked");
        std::fs::write(repo.join("rust/obligations-bindings.toml"), "[[bind").unwrap();
        let lines = lift::obligation_blockers(&repo, "repo");
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert!(
            lines[0].starts_with(lift::OBLIGATIONS_UNCHECKED),
            "{lines:?}"
        );
        assert_eq!(
            failure(&lines[0], &json!({ "repo": "r" }))["code"],
            "obligations_open"
        );
        let _ = std::fs::remove_dir_all(&repo);
    }

    #[test]
    fn failures_are_structured() {
        let dir = std::env::temp_dir().join(format!("ra-mcp-missing-{}", std::process::id()));
        let response = handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": { "name": "gate", "arguments": { "crate": dir } } }))
        .unwrap();
        let result = &response["result"];
        assert_eq!(result["isError"], true);
        let s = &result["structuredContent"];
        assert_eq!(s["message"], result["content"][0]["text"]);
        assert!(s["code"].is_string() && s["retryable"].is_boolean());

        let args = json!({ "crate": "rust/slug" });
        let cases = [
            // Issue #1470: an agent reading `code` could not tell a missing folder from a crash.
            ("no folder repo/nope", "not_found", false, None),
            (
                "13/22 recorded cases match; switch it on once they all do, or pass partial, only, or force",
                "cases_mismatch",
                false,
                Some("rust-anything diff rust/slug"),
            ),
            // `enable` says the batch index differs in between, which is still a mismatch.
            (
                "13/22 recorded cases match (custom batch index differs); switch it on once they all do, or pass partial, only, or force",
                "cases_mismatch",
                false,
                Some("rust-anything diff rust/slug"),
            ),
            (
                "no recorded cases to compare; run `rust-anything record` first",
                "no_recording",
                false,
                Some("rust-anything record rust/slug"),
            ),
            // `bench`, `diff` and `enable --partial` name `cases.jsonl` instead of saying "no
            // recorded cases", which is the same condition and the same next step.
            (
                "no cases.jsonl in rust/slug (run `rust-anything record` first)",
                "no_recording",
                false,
                Some("rust-anything record rust/slug"),
            ),
            (
                "no cases in rust/app-cases: run `rust-anything app record` first",
                "no_recording",
                false,
                Some("rust-anything app record rust/slug -- <command that runs the original>"),
            ),
            (
                "no recorded cases in app/rust/app-cases: run `rust-anything app record app -- <command>` first",
                "no_recording",
                false,
                Some("rust-anything app record rust/slug -- <command that runs the original>"),
            ),
            (
                "no rust-anything.json in app/rust/app-cases: run `rust-anything app record app -- <command>` first, or pass --build",
                "no_recording",
                false,
                Some("rust-anything app record rust/slug -- <command that runs the original>"),
            ),
            (
                "slug changed since it was recorded: re-run `rust-anything record rust/slug`",
                "stale_recording",
                false,
                Some("rust-anything record rust/slug"),
            ),
            (
                "`cargo` not found on PATH; run `rust-anything doctor`",
                "missing_tool",
                false,
                Some("rust-anything doctor"),
            ),
            (
                "running cargo: `cargo` not found on PATH; install it with `rustup`, or run `rust-anything doctor`",
                "missing_tool",
                false,
                Some("rust-anything doctor"),
            ),
            (
                "no built library in rust/slug/target/release (run `rust-anything build rust/slug` first)",
                "not_built",
                false,
                Some("rust-anything build rust/slug"),
            ),
            (
                "cargo build failed (exit status: 101):\nerror[E0308]",
                "build_failed",
                false,
                Some("fix the compiler errors in the message, then rust-anything build rust/slug"),
            ),
            (
                "`node x.mjs` was still running after 600s and was stopped",
                "timed_out",
                true,
                None,
            ),
            ("missing `crate`", "invalid_arguments", false, None),
            (
                "`unit` must be a string, not 5",
                "invalid_arguments",
                false,
                None,
            ),
            (
                "`ready` must be a string, not {\"x\":\"still running after 5s\"}",
                "invalid_arguments",
                false,
                None,
            ),
            (
                "`port` must be a non-negative integer, not \"8080\"",
                "invalid_arguments",
                false,
                None,
            ),
            (
                "`sandbox` does not combine with `test_command`: the project's own test suite would run outside the sandbox (and TS/JS capture edits the unit's files for the run). Use one or the other",
                "invalid_arguments",
                false,
                None,
            ),
            (
                "`pin_clock` covers TS/JS units with the napi bridge and Python units; this crate is Go with a JSON dispatcher bridge",
                "invalid_arguments",
                false,
                None,
            ),
            ("something else broke", "failed", false, None),
        ];
        for (text, code, retryable, next) in cases {
            let f = failure(text, &args);
            assert_eq!(f["code"], code, "{text}");
            assert_eq!(f["retryable"], retryable, "{text}");
            if let Some(next) = next {
                assert_eq!(f["next"], next, "{text}");
            }
        }
        assert!(failure("something else broke", &args)["next"].is_null());

        // A call whose path is a repository builds the app in `rust/app`, which
        // `rust-anything build` cannot build: the hint names the folder and the call instead.
        let repo = json!({ "repo": "repo" });
        let app = failure("cargo build in repo/rust/app failed:\nerror[E0308]", &repo);
        assert_eq!(app["code"], "build_failed");
        // The folder is spelled the way `cli_path` spells it, separators and quotes included, so
        // the assertion holds on every platform (review of #1552).
        let spelled = crate::app::cli_path(Path::new("repo").join("rust").join("app"));
        assert_eq!(
            app["next"],
            format!("fix the compiler errors in the message; they are in {spelled}")
        );
        assert!(
            !app["next"]
                .as_str()
                .unwrap()
                .contains("rust-anything build")
        );
        // The folder is quoted with the repository it sits in, so a spaced path stays one word.
        let spaced = failure(
            "cargo build in /tmp/my app/rust/app failed:\nerror[E0308]",
            &json!({ "repo": "/tmp/my app" }),
        );
        let spaced_dir = crate::app::cli_path(Path::new("/tmp/my app").join("rust").join("app"));
        assert!(
            spaced["next"].as_str().unwrap().contains(&spaced_dir),
            "{spaced}"
        );
        assert!(
            spaced_dir.contains("my app"),
            "the folder stays one argument: {spaced_dir}"
        );

        // The open registry: recognised by the texts `lift` writes (the read that fails, a
        // sentence of `lift_blockers`), not by copies; any other blocker stays `failed`.
        let unchecked = format!(
            "{}invalid rust/obligations-decisions.toml",
            lift::OBLIGATIONS_UNCHECKED
        );
        let fixture =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/obligations-py-cli");
        let written = lift::obligation_blockers(&fixture, "rust/slug");
        assert!(!written.is_empty());
        let mut texts = vec![unchecked, written.join("\n")];
        texts.push(format!("replay failed\n{}", written[0]));
        for text in &texts {
            let f = failure(text, &args);
            assert_eq!(f["code"], "obligations_open", "{text}");
            assert_eq!(f["retryable"], false, "{text}");
            assert_eq!(
                f["next"], "rust-anything obligations rust/slug --check",
                "{text}"
            );
        }
        assert_eq!(
            failure(
                "rust/slug: gate fails (clippy): run `rust-anything gate x`",
                &args
            )["code"],
            "failed"
        );
        let spaced = json!({ "crate": "my app/rust/slug" });
        assert_eq!(
            failure("no recorded cases to compare", &spaced)["next"],
            if cfg!(windows) && std::env::var_os("MSYSTEM").is_none() {
                "rust-anything record \"my app/rust/slug\""
            } else {
                "rust-anything record 'my app/rust/slug'"
            }
        );
        assert_eq!(
            failure("no recorded cases to compare", &json!({}))["next"],
            "rust-anything record <crate>"
        );
    }

    #[test]
    fn app_replay_and_drift_on_an_unrecorded_folder_say_no_recording() {
        let repo = std::env::temp_dir().join(format!("ra-mcp-norec-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&repo);
        std::fs::create_dir_all(&repo).unwrap();
        for tool in ["app_replay", "app_drift"] {
            let response = handle(&json!({
                "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                "params": { "name": tool, "arguments": { "repo": repo } },
            }))
            .unwrap();
            let s = &response["result"]["structuredContent"];
            assert_eq!(s["code"], "no_recording", "{tool}: {s}");
            assert_eq!(
                s["next"],
                format!(
                    "rust-anything app record {} -- <command that runs the original>",
                    crate::app::cli_path(&repo)
                ),
                "{tool}: {s}"
            );
        }
        std::fs::remove_dir_all(&repo).unwrap();
    }

    #[test]
    fn a_crate_path_that_reads_like_a_hint_is_not_one() {
        // Review of #1645: `Manifest::missing` puts the path in the message, so a path holding the
        // hint would otherwise classify as a missing recording.
        let odd = failure(
            "no folder /tmp/run `rust-anything record` first (run `rust-anything bridge` first)",
            &json!({ "crate": "rust/slug" }),
        );
        assert_ne!(odd["code"], "no_recording", "{odd}");
        // A path that reads like the hint inside its own parentheses is the harder shape: the
        // message ends with the bridge hint there (review of #1766).
        let harder = failure(
            "no folder /tmp/(run `rust-anything record` first (run `rust-anything bridge` first)",
            &json!({ "crate": "rust/slug" }),
        );
        assert_ne!(harder["code"], "no_recording", "{harder}");
        let plain = failure(
            "no cases.jsonl in rust/slug (run `rust-anything record` first)",
            &json!({ "crate": "rust/slug" }),
        );
        assert_eq!(plain["code"], "no_recording", "{plain}");
    }

    #[test]
    fn a_manifest_that_cannot_be_read_is_not_reported_as_unbridged() {
        // Review of #1561: `Manifest::load` adds the bridge hint to read errors too, and those are
        // not a missing manifest.
        let unreadable = failure(
            "reading rust/slug/rust-anything.json (run `rust-anything bridge` first)",
            &json!({ "crate": "rust/slug" }),
        );
        assert_ne!(unreadable["code"], "not_bridged", "{unreadable}");
    }

    #[test]
    fn a_crate_that_was_never_bridged_is_not_bridged_here_too() {
        // `error_code` in main.rs names these two sentences `not_bridged`, before it looks at
        // `not_found`; `bench`, `report` and `refresh` reach them through MCP as well, so an agent
        // that reads `code` and `next` is told the same thing by both front ends.
        let dir = std::env::temp_dir().join(format!("ra-mcp-unbridged-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let call = |tool: &str, path: &Path| {
            handle(&json!({
                "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                "params": { "name": tool, "arguments": { "crate": path } },
            }))
            .unwrap()["result"]["structuredContent"]
                .clone()
        };

        let missing = dir.join("not-bridged");
        let gone = call("bench", &missing);
        assert_eq!(
            gone["message"],
            format!(
                "no folder {} (run `rust-anything bridge` first)",
                missing.display()
            )
        );
        assert_eq!(gone["code"], "not_bridged", "{gone}");
        assert_eq!(gone["retryable"], false, "{gone}");
        assert_eq!(gone["next"], "rust-anything bridge <root> <unit>", "{gone}");

        // A folder that is there but holds no manifest takes the same decision, not `failed`.
        let empty = call("report", &dir);
        assert_eq!(
            empty["message"],
            format!(
                "no {} in {} (run `rust-anything bridge` first)",
                bridge::MANIFEST,
                dir.display()
            )
        );
        assert_eq!(empty["code"], "not_bridged", "{empty}");
        assert_eq!(empty["retryable"], false, "{empty}");

        // With a crate under `rust/` (issue #1590) it is still `not_bridged`, but `next` is not
        // `bridge`, which would make a second crate: the message names the crate to pass.
        let tally = dir.join("rust").join("tally-rs");
        std::fs::create_dir_all(&tally).unwrap();
        std::fs::write(tally.join(bridge::MANIFEST), "{}").unwrap();
        let root = call("report", &dir);
        let message = root["message"].as_str().unwrap();
        assert!(message.contains(bridge::PASS_THE_CRATE), "{root}");
        assert!(message.contains("tally-rs"), "{root}");
        assert_eq!(root["code"], "not_bridged", "{root}");
        assert!(root["next"].is_null(), "{root}");
        // A crate name that reads like another rule's text does not change the decision.
        let odd = dir.join("rust").join("no recorded cases");
        std::fs::create_dir_all(&odd).unwrap();
        std::fs::write(odd.join(bridge::MANIFEST), "{}").unwrap();
        let odd_root = call("report", &dir);
        assert_eq!(odd_root["code"], "not_bridged", "{odd_root}");
        assert!(odd_root["next"].is_null(), "{odd_root}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_crate_with_nothing_recorded_is_told_to_record_through_mcp_too() {
        // `error_code` in main.rs names "no cases.jsonl in <crate> (run `rust-anything record`
        // first)" `not_recorded`, and the MCP classifier knew only the "no recorded cases" wording
        // of the same condition, so `diff` answered `failed` with no next step. A crate the bridge
        // never made keeps saying `not_bridged`: `diff` loads the manifest first, as the CLI does.
        let dir = std::env::temp_dir().join(format!("ra-mcp-unrecorded-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let manifest = r#"{"schema": "rust-anything/bridge@1", "root": ".", "unit": "src/x.ts", "kind": "napi", "crate_name": "x-rs", "exports": []}"#;
        std::fs::write(dir.join(bridge::MANIFEST), manifest).unwrap();
        let call = |tool: &str, path: &Path| {
            handle(&json!({
                "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                "params": { "name": tool, "arguments": { "crate": path } },
            }))
            .unwrap()["result"]["structuredContent"]
                .clone()
        };

        let unrecorded = call("diff", &dir);
        assert_eq!(
            unrecorded["message"],
            format!(
                "no cases.jsonl in {} (run `rust-anything record` first)",
                dir.display()
            )
        );
        assert_eq!(unrecorded["code"], "no_recording", "{unrecorded}");
        assert_eq!(unrecorded["retryable"], false, "{unrecorded}");
        let next = unrecorded["next"].as_str().unwrap_or_default();
        assert!(next.starts_with("rust-anything record "), "{unrecorded}");
        assert!(next.contains(&dir.display().to_string()), "{unrecorded}");

        let missing = dir.join("not-bridged");
        let gone = call("diff", &missing);
        assert_eq!(
            gone["message"],
            format!(
                "no folder {} (run `rust-anything bridge` first)",
                missing.display()
            )
        );
        assert_eq!(gone["code"], "not_bridged", "{gone}");
        assert_eq!(gone["next"], "rust-anything bridge <root> <unit>", "{gone}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_enable_refused_for_a_failing_check_names_force_not_the_flag() {
        // `enable::guard` is the CLI's too and said "`--force` switches it on anyway"; the tool's
        // argument is `force`, as in the other `enable` refusal here.
        let dir = std::env::temp_dir().join(format!("ra-mcp-force-name-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let manifest = r#"{"schema": "rust-anything/bridge@1", "root": ".", "unit": "src/x.ts", "kind": "napi", "crate_name": "x-rs", "exports": []}"#;
        std::fs::write(dir.join(bridge::MANIFEST), manifest).unwrap();
        std::fs::write(dir.join("cases.jsonl"), "{\"a\":1}\n").unwrap();
        // The recording had two lines; one was removed.
        std::fs::write(
            dir.join(crate::recording::RECORDED_FROM),
            r#"{"fingerprint": "0", "cases": 2, "cases_hash": "0"}"#,
        )
        .unwrap();
        let out = tool_call("enable", json!({ "crate": &dir }));
        let message = out["structuredContent"]["message"]
            .as_str()
            .unwrap_or_default();
        assert!(message.contains("edited or removed"), "{out}");
        assert!(message.contains("`force` switches it on anyway"), "{out}");
        assert!(!message.contains("--force"), "{out}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn serves_the_skill_over_the_skills_extension() {
        let init =
            handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} }))
                .unwrap();
        let caps = &init["result"]["capabilities"];
        assert!(caps["resources"].is_object(), "{caps}");
        assert!(
            caps["extensions"]["io.modelcontextprotocol/skills"].is_object(),
            "{caps}"
        );

        let list =
            handle(&json!({ "jsonrpc": "2.0", "id": 2, "method": "skills/list", "params": {} }))
                .unwrap();
        let result = &list["result"];
        assert_eq!(result["resultType"], "complete");
        assert!(
            result["ttlMs"].is_u64() && result["cacheScope"].is_string(),
            "{result}"
        );
        let skill = &result["skills"][0];
        assert_eq!(skill["uri"], "skill://rust-anything/SKILL.md");
        assert_eq!(skill["frontmatter"]["name"], "rust-anything");
        assert!(
            skill["frontmatter"]["description"]
                .as_str()
                .unwrap()
                .starts_with("Port or migrate")
        );
        let files = skill["resources"].as_array().unwrap();
        let python = files
            .iter()
            .find(|f| f["uri"] == "skill://rust-anything/languages/python.md")
            .expect("languages/python.md in the manifest");
        let text = include_str!("../skills/rust-anything/languages/python.md");
        assert_eq!(python["size"], text.len());
        let digest = python["digest"].as_str().unwrap();
        assert!(
            digest.starts_with("sha256:") && digest.len() == 7 + 64,
            "{digest}"
        );

        let get = handle(&json!({ "jsonrpc": "2.0", "id": 3, "method": "skills/get",
            "params": { "uri": "skill://rust-anything/SKILL.md" } }))
        .unwrap();
        assert_eq!(
            get["result"]["skill"]["uri"],
            "skill://rust-anything/SKILL.md"
        );
        assert_eq!(get["result"]["resultType"], "complete");

        let read = handle(
            &json!({ "jsonrpc": "2.0", "id": 4, "method": "resources/read",
            "params": { "uri": "skill://rust-anything/languages/python.md" } }),
        )
        .unwrap();
        let content = &read["result"]["contents"][0];
        assert_eq!(content["text"], text);
        assert_eq!(content["mimeType"], "text/markdown");

        let missing = handle(
            &json!({ "jsonrpc": "2.0", "id": 5, "method": "resources/read",
            "params": { "uri": "skill://rust-anything/nope.md" } }),
        )
        .unwrap();
        assert_eq!(missing["error"]["code"], -32002);
    }

    #[test]
    fn skill_digests_are_sha256() {
        assert_eq!(
            skill_digest(""),
            "sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            skill_digest("abc"),
            "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn serves_prompts() {
        let init =
            handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} }))
                .unwrap();
        assert!(init["result"]["capabilities"]["prompts"].is_object());
        let list = handle(&json!({ "jsonrpc": "2.0", "id": 2, "method": "prompts/list" })).unwrap();
        let names: Vec<&str> = list["result"]["prompts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["name"].as_str().unwrap())
            .collect();
        assert_eq!(names, ["port_unit", "port_whole_app"]);
        let get = |id: i64, name: &str, arguments: Value| {
            handle(
                &json!({ "jsonrpc": "2.0", "id": id, "method": "prompts/get",
                "params": { "name": name, "arguments": arguments } }),
            )
            .unwrap()
        };
        let unit = get(
            3,
            "port_unit",
            json!({ "path": "/repo", "unit": "src/slug.ts" }),
        );
        let text = unit["result"]["messages"][0]["content"]["text"]
            .as_str()
            .unwrap();
        assert!(text.contains("`src/slug.ts`") && text.contains("/repo"));
        assert!(text.contains("# Migration to Rust with rust-anything"));
        assert!(!text.starts_with("---"));
        let whole = get(4, "port_whole_app", json!({ "path": "/repo" }));
        let text = whole["result"]["messages"][0]["content"]["text"]
            .as_str()
            .unwrap();
        assert!(text.contains("/repo") && text.contains("# Whole app to a pure Rust app"));
        // The opening instruction: the port is done only with an empty registry and a passed
        // lift.
        let opening = text.split("Follow this guide").next().unwrap();
        assert!(
            opening.contains("rust-anything obligations /repo --check")
                && opening.contains("lists nothing")
                && opening.contains("Waiving an obligation, attesting a family or binding")
                && opening.contains("`app lift` has passed"),
            "{opening}"
        );
        assert!(opening.contains("the user's decision"), "{opening}");
        assert_eq!(get(5, "port_unit", json!({}))["error"]["code"], -32602);
        assert_eq!(
            get(6, "nope", json!({ "path": "/repo" }))["error"]["code"],
            -32602
        );
    }

    #[derive(Clone, Default)]
    struct Shared(Arc<Mutex<Vec<u8>>>);

    impl Write for Shared {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            lock(&self.0).extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    /// Input lines, each sent once the file it waits for (if any) exists.
    #[cfg(unix)]
    struct Gated(std::collections::VecDeque<(Option<PathBuf>, Vec<u8>)>);

    #[cfg(unix)]
    impl std::io::Read for Gated {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            let Some((gate, line)) = self.0.front_mut() else {
                return Ok(0);
            };
            if let Some(gate) = gate.take() {
                let until = Instant::now() + Duration::from_secs(20);
                while !gate.exists() && Instant::now() < until {
                    std::thread::sleep(Duration::from_millis(5));
                }
            }
            let n = buf.len().min(line.len());
            buf[..n].copy_from_slice(&line[..n]);
            line.drain(..n);
            if line.is_empty() {
                self.0.pop_front();
            }
            Ok(n)
        }
    }

    #[cfg(unix)]
    fn serve_lines(lines: &[(Option<&Path>, Value)]) -> (Vec<Value>, Duration) {
        let input = Gated(
            lines
                .iter()
                .map(|(gate, m)| (gate.map(Path::to_path_buf), format!("{m}\n").into_bytes()))
                .collect(),
        );
        let out = Shared::default();
        let start = Instant::now();
        serve_io(std::io::BufReader::new(input), out.clone()).unwrap();
        let elapsed = start.elapsed();
        let text = String::from_utf8(lock(&out.0).clone()).unwrap();
        let messages = text
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        (messages, elapsed)
    }

    #[cfg(unix)]
    #[test]
    fn a_cancelled_call_has_its_child_killed_and_is_waited_for_at_the_end_of_input() {
        let dir = std::env::temp_dir().join(format!("ra-mcp-cancel-kill-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let marker = dir.join("stopped");
        let (messages, elapsed) = serve_lines(&[
            (
                None,
                json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                "params": { "name": "test_child", "arguments": { "sh": "sleep 30", "marker": marker } } }),
            ),
            (
                None,
                json!({ "jsonrpc": "2.0", "method": "notifications/cancelled", "params": { "requestId": 1 } }),
            ),
        ]);
        assert!(elapsed < CANCELLED_GRACE, "{elapsed:?}");
        assert!(
            marker.exists(),
            "the server exited while the cancelled call ran"
        );
        assert!(messages.iter().all(|m| m["id"] != 1), "{messages:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_record_waits_for_the_recording_before_it_changes_the_settings() {
        let dir = crate::app::temp_dir("mcp-record-lock").unwrap();
        let manifest = r#"{"schema": "rust-anything/bridge@1", "root": ".", "unit": "src/x.ts", "kind": "napi", "crate_name": "x-rs", "exports": []}"#;
        let path = dir.join(crate::bridge::MANIFEST);
        std::fs::write(&path, manifest).unwrap();
        let held = crate::fuzz::RecordingLock::take(&dir).unwrap();
        let d = dir.clone();
        let record = std::thread::spawn(move || {
            let _ = call("record", &json!({ "crate": d, "float_tolerance": 1e-9 }));
        });
        std::thread::sleep(Duration::from_millis(200));
        let during = std::fs::read_to_string(&path).unwrap();
        drop(held);
        record.join().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(during, manifest);
    }

    #[cfg(unix)]
    #[test]
    fn a_cancelled_call_lets_go_of_the_recording_lock() {
        let dir = std::env::temp_dir().join(format!("ra-mcp-cancel-lock-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(crate::bridge::MANIFEST), "{}").unwrap();
        let started = dir.join("started");
        let sh = format!("touch '{}'; sleep 30", started.display());
        let (messages, elapsed) = serve_lines(&[
            (
                None,
                json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                "params": { "name": "test_child", "arguments": { "sh": sh, "lock": dir } } }),
            ),
            (
                Some(&started),
                json!({ "jsonrpc": "2.0", "method": "notifications/cancelled", "params": { "requestId": 1 } }),
            ),
            (
                None,
                json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/call",
                "params": { "name": "test_child", "arguments": { "sh": "true", "lock": dir } } }),
            ),
        ]);
        assert!(elapsed < CANCELLED_GRACE, "{elapsed:?}");
        let second = messages
            .iter()
            .find(|m| m["id"] == 2)
            .expect("call 2 answered");
        assert_eq!(
            second["result"]["structuredContent"]["success"], true,
            "{second}"
        );
        assert!(messages.iter().all(|m| m["id"] != 1), "{messages:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_bad_timeout_effect_response_or_selftest_lang_is_invalid_arguments() {
        let cases = [
            ("app_record", json!({ "repo": ".", "timeout": 0 })),
            ("app_replay", json!({ "repo": ".", "timeout": -1 })),
            ("app_drift", json!({ "repo": ".", "timeout": 0 })),
            (
                "app_record",
                json!({ "repo": ".", "effect_response": "GET /x=201" }),
            ),
            (
                "app_record",
                json!({ "repo": ".", "effect_response": ["GET /x=201", 42] }),
            ),
            ("selftest", json!({ "lang": ["klingon"] })),
            ("selftest", json!({ "lang": "python" })),
        ];
        let mut wrong = Vec::new();
        for (tool, arguments) in cases {
            let response = handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                "params": { "name": tool, "arguments": arguments } }))
            .unwrap();
            let s = &response["result"]["structuredContent"];
            if s["code"] != "invalid_arguments" || s["retryable"] != false {
                wrong.push(format!("{tool} {arguments}: {s}"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn answers_ping_during_a_slow_call_and_honors_cancel() {
        let input = [
            json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                "params": { "name": "test_sleep", "arguments": { "ms": 400 }, "_meta": { "progressToken": "p1" } } }),
            json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/call",
                "params": { "name": "test_sleep", "arguments": { "ms": 5000 }, "_meta": { "progressToken": null } } }),
            json!({ "jsonrpc": "2.0", "method": "notifications/cancelled", "params": { "requestId": 2 } }),
            json!({ "jsonrpc": "2.0", "id": 3, "method": "ping" }),
        ]
        .iter()
        .map(|m| format!("{m}\n"))
        .collect::<String>();
        let out = Shared::default();
        let start = std::time::Instant::now();
        serve_io(std::io::Cursor::new(input), out.clone()).unwrap();
        assert!(start.elapsed() < std::time::Duration::from_secs(3));
        let text = String::from_utf8(lock(&out.0).clone()).unwrap();
        let messages: Vec<Value> = text
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        let position = |id: i64| messages.iter().position(|m| m["id"] == id);
        assert!(position(3).unwrap() < position(1).unwrap(), "{text}");
        assert_eq!(
            messages[position(1).unwrap()]["result"]["structuredContent"]["slept"],
            true
        );
        assert_eq!(position(2), None, "{text}");
        let progress: Vec<&Value> = messages
            .iter()
            .filter(|m| m["method"] == "notifications/progress")
            .collect();
        assert_eq!(progress.len(), 2, "{text}");
        assert!(
            progress
                .iter()
                .all(|p| p["params"]["progressToken"] == "p1")
        );
        assert_eq!(progress[0]["params"]["progress"], 0);
        assert_eq!(progress[1]["params"]["progress"], 1);
        assert_eq!(progress[1]["params"]["total"], 1);
        assert!(progress[1]["params"]["message"].is_string());
    }

    #[test]
    fn app_record_rejects_non_string_array_effect_response() {
        let bad_str = call(
            "app_record",
            &json!({ "repo": ".", "effect_response": "GET /x=201" }),
        );
        assert!(bad_str.is_err());
        let bad_mixed = call(
            "app_record",
            &json!({ "repo": ".", "effect_response": ["GET /x=201", 42] }),
        );
        assert!(bad_mixed.is_err());
    }

    #[test]
    fn app_record_rejects_non_string_array_args_and_fresh() {
        assert_eq!(opt_string_list(&json!({}), "fresh").unwrap(), None);
        assert_eq!(
            opt_string_list(&json!({ "fresh": null }), "fresh").unwrap(),
            None
        );
        assert_eq!(
            opt_string_list(&json!({ "fresh": [] }), "fresh").unwrap(),
            Some(Vec::new())
        );
        assert_eq!(
            opt_string_list(&json!({ "args": ["db.json"] }), "args").unwrap(),
            Some(vec!["db.json".to_string()])
        );
        assert!(call("app_record", &json!({ "repo": ".", "fresh": [42] })).is_err());
        assert!(call("app_record", &json!({ "repo": ".", "fresh": "data" })).is_err());
        assert!(call("app_record", &json!({ "repo": ".", "args": [42] })).is_err());
        assert!(call("app_record", &json!({ "repo": ".", "args": "db.json" })).is_err());
    }

    #[test]
    fn record_reads_device_before_it_runs_the_test_command() {
        // Refused while the arguments are read, before the test capture, which runs the test
        // command and writes files, and before the manifest is saved.
        let dir = std::env::temp_dir().join(format!("ra-mcp-device-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let marker = dir.join("ran");
        let args = json!({ "crate": dir, "profile": "android", "device": 5,
                           "test_command": ["touch", marker.display().to_string()] });
        let err = call("record", &args).unwrap_err();
        assert!(
            format!("{err:#}").contains("`device` must be a string"),
            "{err:#}"
        );
        assert!(!marker.exists(), "the test command ran before the refusal");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_string_argument_of_the_wrong_type_is_refused_by_go_record_and_diff() {
        let dir = std::env::temp_dir().join(format!("ra-mcp-strings-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("app.py"), "print(1)\n").unwrap();
        // `go` used to run without an `agent` or `function` it was given as a number, and
        // write a crate under `rust/`.
        for (key, value) in [("agent", json!(5)), ("function", json!(7))] {
            let args = json!({ "root": dir, "command": ["python3", "app.py"], key: value });
            let err = call("go", &args).unwrap_err();
            assert!(
                format!("{err:#}").contains(&format!("`{key}` must be a string")),
                "go with {key}={value}: {err:#}"
            );
        }
        assert!(!dir.join("rust").exists());
        // `record` and `diff` read `device` (and `diff` `jni_libs`) on the android profile.
        for (tool, key) in [
            ("record", "device"),
            ("diff", "device"),
            ("diff", "jni_libs"),
        ] {
            let args = json!({ "crate": dir, "profile": "android", key: 5 });
            let err = call(tool, &args).unwrap_err();
            assert!(
                format!("{err:#}").contains(&format!("`{key}` must be a string")),
                "{tool} with {key}=5: {err:#}"
            );
        }
    }

    #[test]
    fn a_list_argument_that_is_not_an_array_of_strings_is_refused_not_dropped() {
        let dir = std::env::temp_dir().join(format!("ra-mcp-lists-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // `keep: "add"` used to bridge with nothing kept, and `["add", 5]` with `add` only.
        for (tool, key, value) in [
            ("bridge", "keep", json!("add")),
            ("bridge", "keep", json!(["add", 5])),
            ("bridge", "batch", json!("add")),
            ("rules", "add", json!(5)),
            ("rules", "add", json!(["a", null])),
        ] {
            let args = json!({ "root": dir, "unit": "x.py", key: value });
            let err = call(tool, &args).unwrap_err();
            assert!(
                format!("{err:#}").contains(&format!("`{key}` must be an array of strings")),
                "{tool} with {key}={value}: {err:#}"
            );
        }
        // Nothing was written before the refusal.
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn app_record_and_app_replay_reject_zero_or_negative_timeout() {
        let dir = std::env::temp_dir().join(format!("ra-mcp-timeout-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for tool in ["app_record", "app_replay"] {
            for timeout in [json!(0), json!(-1)] {
                let err = call(tool, &json!({ "repo": dir, "timeout": timeout })).unwrap_err();
                let msg = format!("{err:#}");
                assert!(
                    msg.contains("`timeout`") && msg.contains("1 second"),
                    "{tool} with {timeout}: {msg}"
                );
            }
        }
        assert!(
            !dir.join("rust").exists(),
            "rejected timeout must not create rust/app-cases"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn numeric_args_reject_wrong_types_negatives_and_overflow() {
        assert_eq!(opt_u64(&json!({}), "min_ms").unwrap(), None);
        assert_eq!(opt_u64(&json!({ "min_ms": null }), "min_ms").unwrap(), None);
        assert_eq!(
            opt_u64(&json!({ "min_ms": 250 }), "min_ms").unwrap(),
            Some(250)
        );
        for bad in [json!(-1), json!("250"), json!(1.5), json!(true)] {
            let err = opt_u64(&json!({ "min_ms": bad.clone() }), "min_ms").unwrap_err();
            assert!(format!("{err}").contains("`min_ms`"), "{bad}: {err}");
        }

        assert_eq!(
            opt_u16(&json!({ "port": 8080 }), "port").unwrap(),
            Some(8080)
        );
        assert!(opt_u16(&json!({ "port": 70_000 }), "port").is_err());
        assert!(opt_u16(&json!({ "port": -1 }), "port").is_err());
        assert!(opt_u16(&json!({ "port": "8080" }), "port").is_err());

        assert_eq!(opt_f64(&json!({}), "time").unwrap(), None);
        assert_eq!(opt_f64(&json!({ "time": 2.5 }), "time").unwrap(), Some(2.5));
        assert_eq!(opt_f64(&json!({ "time": 2 }), "time").unwrap(), Some(2.0));
        for bad in [json!("2.5"), json!(true), json!([])] {
            let err = opt_f64(&json!({ "time": bad.clone() }), "time").unwrap_err();
            assert!(format!("{err}").contains("`time`"), "{bad}: {err}");
        }

        assert!(call("fuzz", &json!({ "crate": ".", "time": "10" })).is_err());
        assert!(call("fuzz", &json!({ "crate": ".", "seed": "42" })).is_err());
        assert!(call("fuzz", &json!({ "crate": ".", "cases": -1 })).is_err());
        // `selftest` checks its arguments before it builds anything.
        let refused = |args: Value| call("selftest", &args).unwrap_err().to_string();
        assert!(refused(json!({ "only": ["nope"] })).contains("no planted bug named `nope`"));
        assert!(refused(json!({ "only": "no-op-port" })).contains("only"));
        assert!(refused(json!({ "keep": "yes" })).contains("keep"));
        assert!(refused(json!({ "strict": 1 })).contains("strict"));
        assert!(refused(json!({ "lang": ["klingon"] })).contains("`lang` must be language names"));
        // The wording depends on whether `go` is on PATH; both say Go has no built-in original.
        let go = refused(json!({ "lang": ["go"] }));
        assert!(
            go.contains("Go") && go.contains("no built-in original"),
            "{go}"
        );
        assert!(call("bench", &json!({ "crate": ".", "min_ms": -5 })).is_err());
        assert!(call("report", &json!({ "crate": ".", "min_ms": "100" })).is_err());
        assert!(call("diff", &json!({ "crate": ".", "float_tolerance": "1e-9" })).is_err());
        assert!(call("record", &json!({ "crate": ".", "count": -1 })).is_err());
        let bad_tol = call(
            "record",
            &json!({ "crate": ".", "float_tolerance": -1.0, "test_command": ["nonexistent-test-cmd"] }),
        )
        .unwrap_err();
        assert!(
            format!("{bad_tol:#}").contains("--float-tolerance"),
            "{bad_tol:#}"
        );
        // `diff` refuses it before it builds or replays anything, with the words the CLI uses; the
        // crate folder does not exist, so a late check would fail on that instead.
        for bad in [json!(-1), json!(1), json!(2.5)] {
            let err = call(
                "diff",
                &json!({ "crate": "/nonexistent-ra-crate", "float_tolerance": bad }),
            )
            .unwrap_err();
            assert!(
                format!("{err:#}").contains("--float-tolerance must be at least 0 and below 1"),
                "float_tolerance {bad}: {err:#}"
            );
        }
        assert!(call("app_replay", &json!({ "repo": ".", "port": 70_000 })).is_err());
        assert!(call("app_record", &json!({ "repo": ".", "pace": -10 })).is_err());
        assert!(call("app_record", &json!({ "repo": ".", "ready_timeout": "30" })).is_err());
    }

    #[test]
    fn boolean_args_reject_non_boolean_values() {
        assert_eq!(opt_bool(&json!({}), "force").unwrap(), None);
        assert_eq!(opt_bool(&json!({ "force": null }), "force").unwrap(), None);
        assert_eq!(
            opt_bool(&json!({ "force": true }), "force").unwrap(),
            Some(true)
        );
        assert_eq!(
            opt_bool(&json!({ "force": false }), "force").unwrap(),
            Some(false)
        );
        for bad in [json!("true"), json!("false"), json!(1), json!(0), json!([])] {
            let err = opt_bool(&json!({ "force": bad.clone() }), "force").unwrap_err();
            assert!(format!("{err}").contains("`force`"), "{bad}: {err}");
        }

        for (tool, args) in [
            ("analyze", json!({ "root": ".", "whole_app": "true" })),
            (
                "bridge",
                json!({ "root": ".", "unit": "src/a.ts", "force": "true" }),
            ),
            (
                "record",
                json!({ "crate": ".", "ignore_key_order": "true", "test_command": ["nonexistent"] }),
            ),
            (
                "record",
                json!({ "crate": ".", "pin_clock": 1, "test_command": ["nonexistent"] }),
            ),
            (
                "record",
                json!({ "crate": ".", "messages": "true", "test_command": ["nonexistent"] }),
            ),
            ("diff", json!({ "crate": ".", "ignore_key_order": "false" })),
            ("package", json!({ "crate": ".", "dry_run": "true" })),
            ("enable", json!({ "crate": ".", "partial": "true" })),
            ("enable", json!({ "crate": ".", "force": 1 })),
            ("app_record", json!({ "repo": ".", "http": "false" })),
            ("app_record", json!({ "repo": ".", "traps": "false" })),
            ("app_front_door", json!({ "repo": ".", "check": "false" })),
            ("app_front_door", json!({ "repo": ".", "library": 1 })),
            (
                "app_wire",
                json!({ "repo": ".", "unit": "a", "skip_gate": "true" }),
            ),
            (
                "app_wire",
                json!({ "repo": ".", "unit": "a", "check": "false" }),
            ),
        ] {
            let err = call(tool, &args).unwrap_err();
            assert!(
                format!("{err:#}").contains("must be a boolean"),
                "{tool} {args}: {err:#}"
            );
        }
    }
}
