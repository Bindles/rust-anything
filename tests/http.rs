//! HTTP servers end to end, on the same small server written in each of the six languages:
//! record and replay (a changed error message is caught), then the axum front door, wiring
//! every route to a Rust unit, the lift, and a replay of the pure binary with the original gone.
//! A language is skipped when its runtime is missing.

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use rust_anything::app::{self, RecordOptions, ReplayOptions};
use rust_anything::drift::{self, DriftOptions};
use rust_anything::front_door::{self, FrontDoorOptions, WireOptions};
use rust_anything::lift::{self, LiftOptions};

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap().flatten() {
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).unwrap();
        }
    }
}

fn fixture(lang: &str, phase: &str) -> PathBuf {
    let repo = std::env::temp_dir().join(format!(
        "rust-anything-http-{lang}-{phase}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&repo);
    copy_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/http")
            .join(lang),
        &repo,
    );
    repo
}

fn sh(dir: &Path, program: &str, args: &[&str]) {
    let out = Command::new(program)
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{program} {args:?}: {}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

fn words(line: &str) -> Vec<String> {
    line.split_whitespace().map(str::to_string).collect()
}

fn record(repo: &Path, run: &str, traps: bool) -> app::RecordOutcome {
    app::record(&RecordOptions {
        repo,
        run: &words(run),
        inputs: None,
        normalize: &[],
        name: None,
        traps,
        timeout_secs: None,
        http: Some(true),
        server_args: None,
        fresh: None,
        pace_ms: None,
        port: None,
        float_tolerance: None,
        float_files: &[],
        effects: None,
        ready_secs: None,
        ready_request: None,
        sandbox: false,
    })
    .unwrap()
}

fn replay(repo: &Path, build: Option<&str>) -> app::ReplayOutcome {
    app::replay(&ReplayOptions {
        case: None,
        repo,
        build,
        timeout_secs: None,
        port: None,
    })
    .unwrap()
}

/// A one-file server that never listens, or exits before listening, depending on its argument.
const EXITS_OR_WAITS: &str = r#"import os, sys, time
if sys.argv[1:] == ["exit"]:
    sys.exit(3)
time.sleep(600)
"#;

/// A server that writes its own pid, so a test can ask whether it is gone afterwards.
#[cfg(unix)]
const PID_SERVER: &str = r#"import os, sys
from http.server import BaseHTTPRequestHandler, HTTPServer

open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "server.pid"), "w").write(str(os.getpid()))


class H(BaseHTTPRequestHandler):
    def do_GET(self):
        body = b'{"ok":true}'
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *args):
        pass


HTTPServer(("127.0.0.1", int(os.environ["PORT"])), H).serve_forever()
"#;

#[cfg(unix)]
fn alive(pid: &str) -> bool {
    // `kill -0` says the pid exists, which a zombie also does until its parent reaps it. Ask `ps`
    // for the state and count only a process that can still run.
    // A missing `ps` must fail the test instead of reading as "the server is gone".
    let out = std::process::Command::new("ps")
        .args(["-o", "stat=", "-p", pid])
        .output()
        .expect("running `ps` to ask whether the server is still there");
    let stat = String::from_utf8_lossy(&out.stdout);
    let stat = stat.trim();
    // No line at all: the pid is gone.
    !stat.is_empty() && !stat.starts_with('Z')
}

#[cfg(unix)]
#[test]
fn a_server_started_for_replay_is_gone_after_it() {
    // `app replay` starts the app too. A server left behind keeps the next replay's port company and
    // answers requests meant for a fresh run, so the same check as for record applies here.
    let Some(python) = common::python() else {
        return;
    };
    let repo =
        std::env::temp_dir().join(format!("rust-anything-http-replay-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&repo);
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(repo.join("server.py"), PID_SERVER).unwrap();
    std::fs::write(
        repo.join("inputs.jsonl"),
        "{\"name\":\"ok\",\"path\":\"/\"}\n",
    )
    .unwrap();
    let pid_file = repo.join("server.pid");
    app::record(&RecordOptions {
        repo: &repo,
        run: &[python.to_string(), "server.py".to_string()],
        inputs: Some(&repo.join("inputs.jsonl")),
        normalize: &[],
        name: None,
        traps: false,
        timeout_secs: None,
        http: Some(true),
        server_args: None,
        fresh: None,
        pace_ms: None,
        port: None,
        float_tolerance: None,
        float_files: &[],
        effects: None,
        ready_secs: None,
        ready_request: None,
        sandbox: false,
    })
    .unwrap();
    let recorded = std::fs::read_to_string(&pid_file)
        .unwrap_or_default()
        .trim()
        .to_string();
    let _ = std::fs::remove_file(&pid_file);
    let out = replay(&repo, None);
    let started = std::fs::read_to_string(&pid_file)
        .unwrap_or_default()
        .trim()
        .to_string();
    let running = !started.is_empty() && alive(&started);
    if running {
        let _ = std::process::Command::new("kill")
            .args(["-9", &started])
            .status();
    }
    let _ = std::fs::remove_dir_all(&repo);
    assert_eq!(out.passed, 1, "{:?}", out.failures);
    assert!(
        !started.is_empty(),
        "the replay should have started the app"
    );
    assert_ne!(
        started, recorded,
        "the replay reused the recording's server"
    );
    assert!(
        !running,
        "the server (pid {started}) is still running after replay"
    );
}

#[cfg(unix)]
#[test]
fn the_second_recording_gets_a_fresh_server_process() {
    // Two recordings of the same crate must not share the first one's server: a reused process keeps
    // the state of the run before it, so the second recording would compare against a half-used app.
    let Some(python) = common::python() else {
        return;
    };
    let repo =
        std::env::temp_dir().join(format!("rust-anything-http-fresh-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&repo);
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(repo.join("server.py"), PID_SERVER).unwrap();
    std::fs::write(
        repo.join("inputs.jsonl"),
        "{\"name\":\"ok\",\"path\":\"/\"}\n",
    )
    .unwrap();
    let pid_file = repo.join("server.pid");
    let record = || {
        let _ = std::fs::remove_file(&pid_file);
        app::record(&RecordOptions {
            repo: &repo,
            run: &[python.to_string(), "server.py".to_string()],
            inputs: Some(&repo.join("inputs.jsonl")),
            normalize: &[],
            name: None,
            traps: false,
            timeout_secs: None,
            http: Some(true),
            server_args: None,
            fresh: None,
            pace_ms: None,
            port: None,
            float_tolerance: None,
            float_files: &[],
            effects: None,
            ready_secs: None,
            ready_request: None,
            sandbox: false,
        })
        .unwrap();
        std::fs::read_to_string(&pid_file)
            .unwrap_or_default()
            .trim()
            .to_string()
    };
    let first = record();
    let second = record();
    let first_alive = alive(&first);
    if first_alive {
        let _ = std::process::Command::new("kill")
            .args(["-9", &first])
            .status();
    }
    let _ = std::fs::remove_dir_all(&repo);
    assert!(
        !first.is_empty() && !second.is_empty(),
        "both runs wrote a pid"
    );
    assert_ne!(first, second, "the second recording reused pid {first}");
    assert!(
        !first_alive,
        "the first server (pid {first}) outlived its recording"
    );
}

#[cfg(unix)]
#[test]
fn a_server_started_through_a_shell_is_gone_after_record() {
    // `sh -c "python3 server.py"` makes the server a grandchild. Recording must stop the whole tree,
    // or a leftover process keeps answering replays and any build passes.
    let Some(python) = common::python() else {
        return;
    };
    let repo = std::env::temp_dir().join(format!("rust-anything-http-fork-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&repo);
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(repo.join("server.py"), PID_SERVER).unwrap();
    std::fs::write(
        repo.join("inputs.jsonl"),
        "{\"name\":\"ok\",\"path\":\"/\"}\n",
    )
    .unwrap();
    let out = app::record(&RecordOptions {
        repo: &repo,
        run: &[
            "sh".to_string(),
            "-c".to_string(),
            // The trailing `:` keeps `sh` a process: with a single command some shells exec it,
            // which would make the server the direct child and the test vacuous.
            format!("{python} server.py; :"),
        ],
        inputs: Some(&repo.join("inputs.jsonl")),
        normalize: &[],
        name: None,
        traps: false,
        timeout_secs: None,
        http: Some(true),
        server_args: None,
        fresh: None,
        pace_ms: None,
        port: None,
        float_tolerance: None,
        float_files: &[],
        effects: None,
        ready_secs: None,
        ready_request: None,
        sandbox: false,
    })
    .unwrap();
    let pid = std::fs::read_to_string(repo.join("server.pid")).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&repo);
    assert_eq!(out.cases, 1, "{out:?}");
    assert!(!pid.is_empty(), "the fixture should have written its pid");
    assert!(
        !alive(pid.trim()),
        "the server (pid {pid}) is still running after record"
    );
}

/// A server that opens its port, answers 503 to everything until its third `/health`, then 200.
const LATE_HEALTH: &str = r#"import os
from http.server import BaseHTTPRequestHandler, HTTPServer

STATE = {"health": 0}


class H(BaseHTTPRequestHandler):
    def do_GET(self):
        # The port is open, the routes are not: what a framework does while it migrates or warms up.
        ready = STATE["health"] >= 3
        if self.path == "/health":
            STATE["health"] += 1
        if not ready and self.path == "/health":
            # Not registered yet: a 404 must not count as ready either.
            body = b'{"error":"no route"}'
            self.send_response(404)
        elif not ready:
            body = b'{"ready":false}'
            self.send_response(503)
        elif self.path == "/health":
            body = b'{"ready":true}'
            self.send_response(200)
        else:
            body = b'{"ok":true}'
            self.send_response(200)
        if self.path != "/health":
            # What the app said to the recorded request itself, for the test to assert on.
            open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "served.txt"), "a").write(
                "%d\n" % (200 if ready else 503)
            )
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *args):
        pass


HTTPServer(("127.0.0.1", int(os.environ["PORT"])), H).serve_forever()
"#;

/// A server that counts `POST /add` and answers every request with the count.
const COUNTER_SERVER: &str = r#"const http = require("node:http");
let n = 0;
http.createServer((req, res) => {
  if (req.method === "POST" && req.url === "/add") n += 1;
  res.writeHead(200, { "content-type": "text/plain" });
  res.end(String(n));
}).listen(Number(process.env.PORT), "127.0.0.1");
"#;

#[test]
fn http_record_keeps_a_named_input_that_repeats_an_earlier_request() {
    // Requests run in name order against one server, so state carries from case to case: the
    // same request after a write is a different case, and dropping it as a duplicate loses it.
    if !common::have("node") {
        return;
    }
    let repo =
        std::env::temp_dir().join(format!("rust-anything-http-repeat-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&repo);
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(repo.join("server.js"), COUNTER_SERVER).unwrap();
    std::fs::write(
        repo.join("inputs.jsonl"),
        concat!(
            "{\"name\":\"1-count\",\"path\":\"/count\"}\n",
            "{\"name\":\"2-add\",\"method\":\"POST\",\"path\":\"/add\"}\n",
            "{\"name\":\"3-count-again\",\"path\":\"/count\"}\n",
        ),
    )
    .unwrap();
    let out = app::record(&RecordOptions {
        repo: &repo,
        run: &words("node server.js"),
        inputs: Some(&repo.join("inputs.jsonl")),
        normalize: &[],
        name: None,
        traps: false,
        timeout_secs: None,
        http: Some(true),
        server_args: None,
        fresh: None,
        pace_ms: None,
        port: None,
        float_tolerance: None,
        float_files: &[],
        effects: None,
        ready_secs: None,
        ready_request: None,
        sandbox: false,
    })
    .unwrap();
    let again = std::fs::read_to_string(out.dir.join("3-count-again.body")).ok();
    let first = std::fs::read_to_string(out.dir.join("1-count.body")).ok();
    let repeated = replay(&repo, None);
    let _ = std::fs::remove_dir_all(&repo);
    assert_eq!(out.cases, 3, "{out:?}");
    assert_eq!(first.as_deref(), Some("0"));
    assert_eq!(
        again.as_deref(),
        Some("1"),
        "the repeated request is recorded after the write"
    );
    assert_eq!(repeated.passed, 3, "{:?}", repeated.failures);
}

/// A server whose headers change with its first argument: `noetag`, `cors`, `cache`, or none.
const HEADER_SERVER: &str = r#"import os, sys
from http.server import BaseHTTPRequestHandler, HTTPServer

MODE = sys.argv[1] if len(sys.argv) > 1 else ""


class H(BaseHTTPRequestHandler):
    def do_GET(self):
        body = b'{"ok":true}'
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Cache-Control", "max-age=60" if MODE == "cache" else "no-store")
        if MODE != "noetag":
            self.send_header("ETag", '"v1"')
        if MODE == "cors":
            self.send_header("Access-Control-Allow-Origin", "*")
            self.send_header("Content-Disposition", "attachment; filename=x.exe")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *args):
        pass


HTTPServer(("127.0.0.1", int(os.environ["PORT"])), H).serve_forever()
"#;

#[test]
fn http_replay_compares_the_headers_the_original_sent_and_those_it_did_not() {
    let Some(python) = common::python() else {
        return;
    };
    let repo =
        std::env::temp_dir().join(format!("rust-anything-http-headers-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&repo);
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(repo.join("server.py"), HEADER_SERVER).unwrap();
    std::fs::write(
        repo.join("inputs.jsonl"),
        "{\"name\":\"a\",\"path\":\"/a\"}\n",
    )
    .unwrap();
    let out = app::record(&RecordOptions {
        repo: &repo,
        run: &[python.to_string(), "server.py".to_string()],
        inputs: Some(&repo.join("inputs.jsonl")),
        normalize: &[],
        name: None,
        traps: false,
        timeout_secs: None,
        http: Some(true),
        server_args: None,
        fresh: None,
        pace_ms: None,
        port: None,
        float_tolerance: None,
        float_files: &[],
        effects: None,
        ready_secs: None,
        ready_request: None,
        sandbox: false,
    })
    .unwrap();
    assert_eq!(out.cases, 1, "{out:?}");
    let build = |mode: &str| format!("{python} server.py {mode}");
    let same = replay(&repo, Some(&build("")));
    let dropped = replay(&repo, Some(&build("noetag")));
    let added = replay(&repo, Some(&build("cors")));
    let changed = replay(&repo, Some(&build("cache")));
    let _ = std::fs::remove_dir_all(&repo);
    assert_eq!(same.passed, 1, "{:?}", same.failures);
    let fields = |o: &app::ReplayOutcome| -> Vec<String> {
        o.failures
            .iter()
            .flat_map(|f| f.problems.iter().map(|p| p.field.clone()))
            .collect()
    };
    assert_eq!(fields(&dropped), ["header etag"], "{:?}", dropped.failures);
    assert_eq!(
        fields(&added),
        [
            "header access-control-allow-origin",
            "header content-disposition"
        ],
        "{:?}",
        added.failures
    );
    assert_eq!(
        fields(&changed),
        ["header cache-control"],
        "{:?}",
        changed.failures
    );
}

#[test]
fn curl_examples_the_recorder_cannot_read_are_listed() {
    let Some(python) = common::python() else {
        return;
    };
    let repo = std::env::temp_dir().join(format!("rust-anything-http-curl-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&repo);
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(repo.join("server.py"), HEADER_SERVER).unwrap();
    std::fs::write(
        repo.join("README.md"),
        "```sh\ncurl http://localhost:8080/a\ncurl --compressed -u admin:secret http://localhost:8080/admin\ncurl --frobnicate http://localhost:8080/b\n```\n",
    )
    .unwrap();
    let out = app::record(&RecordOptions {
        repo: &repo,
        run: &[python.to_string(), "server.py".to_string()],
        inputs: None,
        normalize: &[],
        name: None,
        traps: false,
        timeout_secs: None,
        http: Some(true),
        server_args: None,
        fresh: None,
        pace_ms: None,
        port: None,
        float_tolerance: None,
        float_files: &[],
        effects: None,
        ready_secs: None,
        ready_request: None,
        sandbox: false,
    })
    .unwrap();
    let _ = std::fs::remove_dir_all(&repo);
    assert_eq!(out.examples, 1, "{out:?}");
    assert!(
        out.skipped_examples
            .iter()
            .any(|l| l.contains("--frobnicate")),
        "{:?}",
        out.skipped_examples
    );
}

#[test]
fn http_replay_sends_cases_in_the_order_they_were_recorded() {
    // Recording sends requests in case-name order. Replay must too: sorted as file names,
    // `add-again.toml` comes before `add.toml`, and a server with state answers differently.
    if !common::have("node") {
        return;
    }
    let repo =
        std::env::temp_dir().join(format!("rust-anything-http-order-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&repo);
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(repo.join("server.js"), COUNTER_SERVER).unwrap();
    std::fs::write(
        repo.join("inputs.jsonl"),
        concat!(
            "{\"name\":\"add\",\"method\":\"POST\",\"path\":\"/add\"}\n",
            "{\"name\":\"add-again\",\"method\":\"POST\",\"path\":\"/add\"}\n",
        ),
    )
    .unwrap();
    let out = app::record(&RecordOptions {
        repo: &repo,
        run: &words("node server.js"),
        inputs: Some(&repo.join("inputs.jsonl")),
        normalize: &[],
        name: None,
        traps: false,
        timeout_secs: None,
        http: Some(true),
        server_args: None,
        fresh: None,
        pace_ms: None,
        port: None,
        float_tolerance: None,
        float_files: &[],
        effects: None,
        ready_secs: None,
        ready_request: None,
        sandbox: false,
    })
    .unwrap();
    let again = std::fs::read_to_string(out.dir.join("add-again.body")).ok();
    let replayed = replay(&repo, None);
    let _ = std::fs::remove_dir_all(&repo);
    assert_eq!(again.as_deref(), Some("2"), "{out:?}");
    assert_eq!(replayed.passed, 2, "{:?}", replayed.failures);
}

#[test]
fn a_ready_request_waits_until_the_routes_answer() {
    // The port accepting a connection is not the same as the app being ready: a framework answers
    // 503 until its routes are up, and a recording made then keeps half-initialised responses.
    let Some(python) = common::python() else {
        return;
    };
    let repo = std::env::temp_dir().join(format!("rust-anything-http-late-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&repo);
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(repo.join("server.py"), LATE_HEALTH).unwrap();
    std::fs::write(
        repo.join("inputs.jsonl"),
        "{\"name\":\"ok\",\"path\":\"/\"}\n",
    )
    .unwrap();
    let out = app::record(&RecordOptions {
        repo: &repo,
        run: &[python.to_string(), "server.py".to_string()],
        inputs: Some(&repo.join("inputs.jsonl")),
        normalize: &[],
        name: None,
        traps: false,
        timeout_secs: None,
        http: Some(true),
        server_args: None,
        fresh: None,
        pace_ms: None,
        port: None,
        float_tolerance: None,
        float_files: &[],
        ready_secs: None,
        ready_request: Some("GET /health"),
        effects: None,
        sandbox: false,
    })
    .unwrap();
    let saved =
        std::fs::read_to_string(repo.join("rust/app-cases/rust-anything.json")).unwrap_or_default();
    let served = std::fs::read_to_string(repo.join("served.txt")).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&repo);
    assert_eq!(out.cases, 1, "{out:?}");
    assert!(
        saved.contains("GET /health"),
        "the request is saved: {saved}"
    );
    // `all()` on an empty list is true, so the emptiness is asserted first.
    let statuses: Vec<&str> = served
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    assert!(!statuses.is_empty(), "the fixture recorded nothing");
    assert!(
        statuses.iter().all(|s| *s == "200"),
        "the case reached a not-ready app: {statuses:?}"
    );
}

/// Answers 503 to every request and writes its pid next to itself, so a test can check it is gone.
#[cfg(unix)]
const NEVER_READY: &str = r#"import os, socketserver
from http.server import BaseHTTPRequestHandler, HTTPServer

open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "server.pid"), "w").write(str(os.getpid()))


class H(BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_response(503)
        self.send_header("Content-Length", "0")
        self.end_headers()

    def log_message(self, *args):
        pass


class S(HTTPServer):
    def server_bind(self):
        socketserver.TCPServer.server_bind(self)
        self.server_name, self.server_port = "127.0.0.1", self.server_address[1]


S(("127.0.0.1", int(os.environ["PORT"])), H).serve_forever()
"#;

#[cfg(unix)]
#[test]
fn a_ready_request_that_never_answers_2xx_fails_and_stops_the_server() {
    // The failure path of `--ready`: `Server::start` returns the error from `wait_ready` and must
    // stop the server's process tree, or a failed record leaves a server holding the port.
    let Some(python) = common::python() else {
        return;
    };
    let repo = std::env::temp_dir().join(format!(
        "rust-anything-http-never-ready-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&repo);
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(repo.join("server.py"), NEVER_READY).unwrap();
    std::fs::write(
        repo.join("inputs.jsonl"),
        "{\"name\":\"ok\",\"path\":\"/\"}\n",
    )
    .unwrap();
    let started = std::time::Instant::now();
    let err = app::record(&RecordOptions {
        repo: &repo,
        run: &[python.to_string(), "server.py".to_string()],
        inputs: Some(&repo.join("inputs.jsonl")),
        normalize: &[],
        name: None,
        traps: false,
        timeout_secs: None,
        http: Some(true),
        server_args: None,
        fresh: None,
        pace_ms: None,
        port: None,
        float_tolerance: None,
        float_files: &[],
        ready_secs: Some(20),
        ready_request: Some("GET /health"),
        effects: None,
        sandbox: false,
    })
    .expect_err("a server that never answers 2xx must fail the recording");
    let waited = started.elapsed();
    let pid = std::fs::read_to_string(repo.join("server.pid"))
        .unwrap_or_default()
        .trim()
        .to_string();
    let running = !pid.is_empty() && alive(&pid);
    if running {
        let _ = std::process::Command::new("kill")
            .args(["-9", &pid])
            .status();
    }
    let _ = std::fs::remove_dir_all(&repo);
    let message = format!("{err:#}");
    assert!(message.contains("did not answer 2xx"), "{message}");
    assert!(message.contains("status 503"), "{message}");
    assert!(message.contains("GET /health"), "{message}");
    assert!(
        waited < std::time::Duration::from_secs(60),
        "waited {waited:?}"
    );
    assert!(!pid.is_empty(), "the server never started");
    assert!(
        !running,
        "the server (pid {pid}) is still running after the failed record"
    );
}

#[test]
fn a_port_that_is_taken_is_named_before_the_build_runs() {
    // Recording on a fixed port must say the port is busy, not spend the readiness timeout on it and
    // then blame the app for not listening.
    let Some(python) = common::python() else {
        return;
    };
    let repo = std::env::temp_dir().join(format!("rust-anything-http-busy-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&repo);
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(repo.join("server.py"), EXITS_OR_WAITS).unwrap();
    let taken = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = taken.local_addr().unwrap().port();
    let err = app::record(&RecordOptions {
        repo: &repo,
        run: &[python.to_string(), "server.py".to_string()],
        inputs: None,
        normalize: &[],
        name: None,
        traps: false,
        timeout_secs: None,
        http: Some(true),
        server_args: None,
        fresh: None,
        pace_ms: None,
        port: Some(port),
        float_tolerance: None,
        float_files: &[],
        effects: None,
        ready_secs: None,
        ready_request: None,
        sandbox: false,
    })
    .unwrap_err();
    let text = format!("{err:#}");
    drop(taken);
    let _ = std::fs::remove_dir_all(&repo);
    assert!(
        text.contains(&format!("port {port} is already in use")),
        "{text}"
    );
}

#[test]
fn a_ready_timeout_shortens_the_wait_for_a_server_that_never_listens() {
    // A server that never listens used to cost the full minute. `--ready-timeout` makes that
    // configurable, and the message names the wait it used.
    let Some(python) = common::python() else {
        return;
    };
    let repo =
        std::env::temp_dir().join(format!("rust-anything-http-ready-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&repo);
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(repo.join("server.py"), "import time\ntime.sleep(600)\n").unwrap();
    let started = std::time::Instant::now();
    let err = app::record(&RecordOptions {
        repo: &repo,
        run: &[python.to_string(), "server.py".to_string()],
        inputs: None,
        normalize: &[],
        name: None,
        traps: false,
        timeout_secs: None,
        http: Some(true),
        server_args: None,
        fresh: None,
        pace_ms: None,
        port: None,
        float_tolerance: None,
        float_files: &[],
        effects: None,
        ready_secs: Some(1),
        ready_request: None,
        sandbox: false,
    })
    .unwrap_err();
    let waited = started.elapsed();
    let text = format!("{err:#}");
    let saved = std::fs::read_to_string(repo.join("rust/app-cases/rust-anything.json")).ok();
    let _ = std::fs::remove_dir_all(&repo);
    assert!(text.contains("did not listen within 1s"), "{text}");
    assert!(
        waited < std::time::Duration::from_secs(30),
        "waited {waited:?}"
    );
    assert_eq!(saved, None, "a failed record writes no settings");
}

#[test]
fn a_build_that_exits_before_listening_says_so() {
    let Some(python) = common::python() else {
        return;
    };
    let repo = std::env::temp_dir().join(format!("rust-anything-http-exit-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&repo);
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(repo.join("server.py"), EXITS_OR_WAITS).unwrap();
    let err = app::record(&RecordOptions {
        repo: &repo,
        run: &[
            python.to_string(),
            "server.py".to_string(),
            "exit".to_string(),
        ],
        inputs: None,
        normalize: &[],
        name: None,
        traps: false,
        timeout_secs: None,
        http: Some(true),
        server_args: None,
        fresh: None,
        pace_ms: None,
        port: None,
        float_tolerance: None,
        float_files: &[],
        effects: None,
        ready_secs: None,
        ready_request: None,
        sandbox: false,
    })
    .unwrap_err();
    let text = format!("{err:#}");
    let _ = std::fs::remove_dir_all(&repo);
    assert!(text.contains("before listening"), "{text}");
    // The exit status is in the message, so a reader knows what the app did: the fixture exits 3.
    assert!(text.contains("exited"), "{text}");
    #[cfg(unix)]
    assert!(text.contains("exit status: 3"), "{text}");
}

#[test]
fn http_record_keeps_distinct_requests_with_the_same_name() {
    if !common::have("node") {
        return;
    }
    let repo = fixture("ts", "duplicate-inputs");
    let inputs = repo.join("inputs.jsonl");
    std::fs::write(
        &inputs,
        concat!(
            "{\"name\":\"request\",\"path\":\"/hello\"}\n",
            "{\"name\":\"request-003\",\"path\":\"/div/1/1\"}\n",
            "{\"name\":\"request\",\"path\":\"/div/2/1\"}\n",
        ),
    )
    .unwrap();
    std::fs::remove_file(repo.join("README.md")).unwrap();
    let out = app::record(&RecordOptions {
        repo: &repo,
        run: &words("node server.js"),
        inputs: Some(&inputs),
        normalize: &[],
        name: None,
        traps: false,
        timeout_secs: None,
        http: Some(true),
        server_args: None,
        fresh: None,
        pace_ms: None,
        port: None,
        float_tolerance: None,
        float_files: &[],
        effects: None,
        ready_secs: None,
        ready_request: None,
        sandbox: false,
    })
    .unwrap();
    let repeated = replay(&repo, None);
    let mut recorded = std::fs::read_dir(&out.dir)
        .unwrap()
        .map(|r| r.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".toml"))
        .collect::<Vec<_>>();
    recorded.sort();
    std::fs::remove_dir_all(repo).unwrap();
    assert_eq!(out.cases, 3);
    assert_eq!(repeated.passed, 3, "{:?}", repeated.failures);
    assert_eq!(
        recorded,
        ["request-003.toml", "request-3.toml", "request.toml"]
    );
}

#[test]
fn http_fresh_files_and_arguments_reach_every_start() {
    if !common::have("node") {
        return;
    }
    let repo = fixture("ts", "fresh-state");
    std::fs::create_dir_all(repo.join("data")).unwrap();
    std::fs::write(repo.join("data/count.txt"), "0").unwrap();
    std::fs::write(
        repo.join("counter.js"),
        concat!(
            "const http = require('http');\nconst fs = require('fs');\n",
            "const file = process.argv[2];\n",
            "http.createServer((req, res) => {\n",
            "  let n = Number(fs.readFileSync(file, 'utf8'));\n",
            "  if (req.method === 'POST') { n += 1; fs.writeFileSync(file, String(n)); }\n",
            "  setTimeout(() => res.end(String(n)), 1);\n",
            "}).listen(Number(process.env.PORT), '127.0.0.1');\n",
        ),
    )
    .unwrap();
    std::fs::remove_file(repo.join("README.md")).unwrap();
    let inputs = repo.join("inputs.jsonl");
    std::fs::write(
        &inputs,
        "{\"name\":\"a1\",\"method\":\"POST\",\"path\":\"/\"}\n{\"name\":\"a2\",\"path\":\"/\"}\n",
    )
    .unwrap();
    let out = app::record(&RecordOptions {
        repo: &repo,
        run: &words("node counter.js"),
        inputs: Some(&inputs),
        normalize: &[],
        name: None,
        traps: false,
        timeout_secs: None,
        http: None,
        port: None,
        server_args: Some(&["data/count.txt".to_string()]),
        fresh: Some(&["data".to_string()]),
        pace_ms: Some(5),
        float_tolerance: None,
        float_files: &[],
        effects: None,
        ready_secs: None,
        ready_request: None,
        sandbox: false,
    })
    .unwrap();
    let body = std::fs::read_to_string(out.dir.join("a2.body")).unwrap();
    let config = app::Config::load(&repo).unwrap().unwrap();
    let replayed = replay(&repo, None);
    let untouched = std::fs::read_to_string(repo.join("data/count.txt")).unwrap();
    std::fs::remove_dir_all(&repo).unwrap();
    assert!(out.noisy.is_empty(), "{:?}", out.noise);
    assert_eq!(body, "1");
    assert_eq!(untouched, "0");
    let http = config.http.unwrap();
    assert_eq!(
        (http.args, http.fresh, http.pace_ms),
        (
            vec!["data/count.txt".to_string()],
            vec!["data".to_string()],
            Some(5)
        )
    );
    assert_eq!(replayed.passed, 2, "{:?}", replayed.failures);
}

/// How to build and run one language's server, and a copy with a changed error message.
struct Lang {
    name: &'static str,
    runtime: (&'static str, &'static str),
    source: &'static str,
    compiled: bool,
    build: fn(&Path, &str, &str),
    run: fn(&str) -> String,
    original: &'static str,
}

fn no_build(_: &Path, _: &str, _: &str) {}

#[test]
fn http_rerecord_uses_the_existing_fixed_port() {
    if !common::have("node") {
        return;
    }
    let repo = fixture("ts", "saved-port");
    let port = common::fixed_port();
    let server = repo.join("server.js");
    let text = std::fs::read_to_string(&server).unwrap();
    let condition = format!("if (Number(process.env.PORT) !== {port}) process.exit(2);");
    std::fs::write(&server, format!("{condition}\n{text}")).unwrap();
    let run = &words("node server.js");
    let record = |port| {
        app::record(&RecordOptions {
            repo: &repo,
            run,
            inputs: None,
            normalize: &[],
            name: None,
            traps: false,
            timeout_secs: None,
            http: Some(true),
            server_args: None,
            fresh: None,
            pace_ms: None,
            port,
            float_tolerance: None,
            float_files: &[],
            effects: None,
            ready_secs: None,
            ready_request: None,
            sandbox: false,
        })
    };
    let first = record(Some(port));
    let second = record(None);
    std::fs::remove_dir_all(repo).unwrap();
    assert!(first.unwrap().cases > 0);
    assert!(second.unwrap().cases > 0);
}

/// The command that runs the server; `buggy` builds a copy whose division-by-zero message changed.
fn prepare(lang: &Lang, repo: &Path, buggy: bool) -> String {
    let mut source = lang.source.to_string();
    if buggy {
        let text = std::fs::read_to_string(repo.join(lang.source)).unwrap();
        assert!(text.contains("division by zero"));
        let text = text.replace("division by zero", "divide by zero");
        source = match lang.name {
            "go" => {
                let dir = repo.join("bug");
                std::fs::create_dir_all(&dir).unwrap();
                std::fs::copy(repo.join("go.mod"), dir.join("go.mod")).unwrap();
                std::fs::write(dir.join("main.go"), text).unwrap();
                "bug".to_string()
            }
            "java" => {
                std::fs::create_dir_all(repo.join("bug")).unwrap();
                std::fs::write(repo.join("bug/Server.java"), text).unwrap();
                "bug/Server.java".to_string()
            }
            "csharp" => {
                let dir = repo.join("bug");
                std::fs::create_dir_all(&dir).unwrap();
                std::fs::copy(repo.join("server.csproj"), dir.join("server.csproj")).unwrap();
                std::fs::write(dir.join("Program.cs"), text).unwrap();
                "bug".to_string()
            }
            _ => {
                let (stem, ext) = lang.source.rsplit_once('.').unwrap();
                let bug = format!("{stem}_bug.{ext}");
                std::fs::write(repo.join(&bug), text).unwrap();
                bug
            }
        };
    }
    if lang.compiled {
        let artifact = if buggy { "server-bug" } else { "server" };
        (lang.build)(repo, &source, artifact);
        (lang.run)(artifact)
    } else {
        (lang.run)(&source)
    }
}

const API_PORT: &str = "pub fn upper(text: &str) -> String {
    text.to_uppercase()
}

pub fn div(a: i64, b: i64) -> Option<(i64, i64)> {
    (b != 0).then(|| (a / b, a % b))
}
";

const API_GLUE: &str = "use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

use api_rs::port;
use axum::body::Body;
use axum::extract::Request;
use axum::http::{StatusCode, header};
use axum::response::Response;

const TEXT: &str = \"text/plain; charset=utf-8\";

fn reply(status: StatusCode, content_type: &str, body: String) -> Response {
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, content_type)
        .body(Body::from(body))
        .unwrap_or_default()
}

pub async fn handle(route: &str, params: HashMap<String, String>, req: Request) -> Response {
    match route {
        \"GET /hello\" => reply(
            StatusCode::OK,
            \"application/json\",
            \"{\\\"message\\\":\\\"hello\\\"}\".to_string(),
        ),
        \"POST /upper\" => {
            let body = axum::body::to_bytes(req.into_body(), usize::MAX)
                .await
                .unwrap_or_default();
            reply(
                StatusCode::OK,
                TEXT,
                port::upper(&String::from_utf8_lossy(&body)),
            )
        }
        \"GET /div/{a}/{b}\" => {
            let a = params.get(\"a\").and_then(|a| a.parse::<i64>().ok());
            let b = params.get(\"b\").and_then(|b| b.parse::<i64>().ok());
            match (a, b) {
                (Some(a), Some(b)) => match port::div(a, b) {
                    Some((q, r)) => reply(
                        StatusCode::OK,
                        TEXT,
                        format!(\"{a} / {b} = {q} remainder {r}\\n\"),
                    ),
                    None => reply(
                        StatusCode::BAD_REQUEST,
                        TEXT,
                        \"error: division by zero\\n\".to_string(),
                    ),
                },
                _ => reply(
                    StatusCode::BAD_REQUEST,
                    TEXT,
                    \"error: not a number\\n\".to_string(),
                ),
            }
        }
        \"GET /now\" => {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos());
            reply(StatusCode::OK, TEXT, format!(\"now: {nanos}\\n\"))
        }
        _ => reply(StatusCode::NOT_FOUND, TEXT, \"not found\\n\".to_string()),
    }
}
";

fn check_language(lang: &Lang) {
    let (program, arg) = lang.runtime;
    if !common::have_with(program, &[arg], "was not found") {
        return;
    }

    let repo = fixture(lang.name, "replay");
    let run = prepare(lang, &repo, false);
    let buggy = prepare(lang, &repo, true);
    let recorded = record(&repo, &run, true);
    assert_eq!(recorded.examples, 6, "{recorded:?}");
    assert!(recorded.traps > 20, "{recorded:?}");
    assert_eq!(recorded.noisy, ["example-005-get-now"], "{recorded:?}");
    assert!(
        recorded.unstable.is_empty() && recorded.timed_out.is_empty(),
        "{recorded:?}"
    );
    let dir = app::cases_dir(&repo).join("http");
    assert_eq!(
        std::fs::read_to_string(dir.join("example-005-get-now.body")).unwrap(),
        "now: [..]\n"
    );
    let upper = std::fs::read_to_string(dir.join("example-002-post-upper.toml")).unwrap();
    assert!(upper.contains("body = \"hello world\""), "{upper}");
    assert!(upper.contains("status = 200"), "{upper}");
    assert!(
        upper.contains("content-type = \"text/plain; charset=utf-8\""),
        "{upper}"
    );
    assert!(
        std::fs::read_to_string(dir.join("example-006-get-missing.toml"))
            .unwrap()
            .contains("status = 404")
    );
    let original = replay(&repo, None);
    assert_eq!(original.passed, original.total, "{:?}", original.failures);
    let bug = replay(&repo, Some(&buggy));
    assert!(!bug.failures.is_empty());
    for f in &bug.failures {
        assert!(f.args[1].starts_with("/div/"), "{f:?}");
        assert!(f.problems.iter().all(|p| p.field == "body"), "{f:?}");
        let at = f.problems[0].at.as_ref().unwrap();
        assert_eq!((at.channel.as_str(), at.kind.as_str()), ("body", "text"));
        assert_eq!((at.line, at.column), (Some(1), Some(12)), "{at:?}");
        assert!(
            at.context.as_ref().unwrap().actual.contains("divi⟨d⟩e"),
            "{at:?}"
        );
    }
    assert_eq!(bug.groups.len(), 1, "{:?}", bug.groups);
    assert_eq!(bug.groups[0].cases, bug.failures.len());
    assert_eq!(bug.groups[0].label(), "body (text)");
    let report = std::fs::read_to_string(&bug.report).unwrap();
    assert!(report.contains("## Distinct differences"), "{report}");
    assert!(
        report.contains("at body, line 1, column 12, char 11: "),
        "{report}"
    );
    let redacted = app::redacted(bug).unwrap();
    let report = std::fs::read_to_string(&redacted.report).unwrap();
    assert!(
        !report.contains("zero") && !report.contains("/div/"),
        "{report}"
    );
    assert!(
        report.contains("body (text), line 1, column 12"),
        "{report}"
    );
    std::fs::remove_dir_all(&repo).unwrap();

    if !common::have("cargo") {
        return;
    }
    let repo = fixture(lang.name, "lift");
    let run = prepare(lang, &repo, false);
    record(&repo, &run, false);
    let door = front_door::front_door(&FrontDoorOptions {
        repo: &repo,
        library: false,
        check: true,
        commands: &[],
    })
    .unwrap();
    assert!(
        door.routes.contains(&"GET /div/7/2".to_string()),
        "{door:?}"
    );
    let replayed = door.replay.unwrap();
    assert_eq!(replayed.passed, replayed.total, "{:?}", replayed.failures);
    assert_eq!(replayed.fallback.unwrap().cases, replayed.total);
    // Issue #1324: with nothing wired, lift names `app wire` with the repository and a route.
    // One language is enough: the blocker does not depend on it, and each lift builds and replays.
    if lang.name == "ts" {
        let unwired = lift::lift(&LiftOptions { repo: &repo }).unwrap();
        let route = if cfg!(windows) && std::env::var_os("MSYSTEM").is_none() {
            "\"GET /path/{param}\""
        } else {
            "'GET /path/{param}'"
        };
        let wire_hint = format!(
            "no unit is wired yet: run `rust-anything app wire {} <unit> --route {route}` first",
            rust_anything::app::cli_path(&repo)
        );
        assert!(
            unwired.blockers.iter().any(|b| b.contains(&wire_hint)),
            "{:?}",
            unwired.blockers
        );
    }

    let unit = repo.join("rust/api-rs");
    std::fs::create_dir_all(unit.join("src")).unwrap();
    std::fs::write(
        unit.join("Cargo.toml"),
        "[package]\nname = \"api-rs\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\ncrate-type = [\"cdylib\", \"rlib\"]\n",
    )
    .unwrap();
    std::fs::write(unit.join("src/lib.rs"), "pub mod port;\n").unwrap();
    std::fs::write(unit.join("src/port.rs"), API_PORT).unwrap();
    let wire = |routes: &[&str], check: bool| {
        front_door::wire(&WireOptions {
            repo: &repo,
            unit: "api",
            commands: &[],
            routes: &routes.iter().map(|r| r.to_string()).collect::<Vec<_>>(),
            skip_gate: true,
            check,
        })
        .unwrap()
    };
    let routes = ["GET /hello", "POST /upper", "GET /div/{a}/{b}", "GET /now"];
    let stub = wire(&routes, false);
    assert!(stub.glue_pending);
    std::fs::write(&stub.glue, API_GLUE).unwrap();
    let partial = wire(&[], true).replay.unwrap();
    assert_eq!(partial.passed, partial.total, "{:?}", partial.failures);
    let fallback = partial.fallback.unwrap();
    assert_eq!(fallback.names, ["example-006-get-missing"], "{fallback:?}");
    let blocked = lift::lift(&LiftOptions { repo: &repo }).unwrap();
    assert!(
        blocked
            .blockers
            .iter()
            .any(|b| b.contains("still fall back") && b.contains("example-006-get-missing")),
        "{:?}",
        blocked.blockers
    );

    let mut all = routes.to_vec();
    all.push("*");
    let full = wire(&all, true).replay.unwrap();
    assert_eq!(full.passed, full.total, "{:?}", full.failures);
    assert_eq!(full.fallback.unwrap().cases, 0);
    sh(&repo.join("rust/app"), "cargo", &["fmt"]);
    sh(&unit, "cargo", &["fmt"]);

    // The routes replay, but what the original offers is still undecided: refused for that alone.
    let undecided = lift::lift(&LiftOptions { repo: &repo }).unwrap();
    assert!(!undecided.lifted);
    assert!(
        !undecided.blockers.is_empty()
            && undecided
                .blockers
                .iter()
                .all(|b| b.contains("rust-anything obligations")),
        "{:?}",
        undecided.blockers
    );
    common::decide_obligations(&repo);

    let lifted = lift::lift(&LiftOptions { repo: &repo }).unwrap();
    assert!(lifted.lifted, "{:?}", lifted.blockers);
    assert!(
        lifted.checklist.iter().all(|i| i.mark != lift::Mark::Fail),
        "{:?}",
        lifted.checklist
    );
    let replay_in_ci = lifted
        .checklist
        .iter()
        .find(|i| i.name == "replay in CI")
        .expect("the replay-in-CI item");
    assert_eq!(replay_in_ci.mark, lift::Mark::Warn);
    assert!(
        replay_in_ci.detail.contains("--build <the binary>"),
        "{}",
        replay_in_ci.detail
    );
    let app_dir = repo.join(front_door::APP_DIR);
    assert!(!app_dir.join("src/original.rs").exists());
    let cargo = std::fs::read_to_string(app_dir.join("Cargo.toml")).unwrap();
    assert!(!cargo.contains("reqwest"), "{cargo}");
    let units = std::fs::read_to_string(app_dir.join("src/units/mod.rs")).unwrap();
    assert!(!units.contains("original"), "{units}");

    let hidden = repo.join(format!("{}.hidden", lang.original));
    std::fs::rename(repo.join(lang.original), &hidden).unwrap();
    let pure = replay(
        &repo,
        Some(&lifted.binary.as_ref().unwrap().to_string_lossy()),
    );
    assert_eq!(pure.passed, pure.total, "{:?}", pure.failures);
    assert!(pure.fallback.is_none());
    std::fs::rename(&hidden, repo.join(lang.original)).unwrap();
    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn ts_server() {
    check_language(&Lang {
        name: "ts",
        compiled: false,
        runtime: ("node", "--version"),
        source: "server.js",
        build: no_build,
        run: |s| format!("node {s}"),
        original: "server.js",
    });
}

#[test]
fn python_server() {
    check_language(&Lang {
        name: "python",
        compiled: false,
        runtime: ("python3", "--version"),
        source: "server.py",
        build: no_build,
        run: |s| format!("python3 {s}"),
        original: "server.py",
    });
}

#[test]
fn php_server() {
    check_language(&Lang {
        name: "php",
        compiled: false,
        runtime: ("php", "--version"),
        source: "server.php",
        build: no_build,
        run: |s| format!("php -S 127.0.0.1:{{port}} {s}"),
        original: "server.php",
    });
}

#[test]
fn ruby_server() {
    check_language(&Lang {
        name: "ruby",
        compiled: false,
        runtime: ("ruby", "--version"),
        source: "server.rb",
        build: no_build,
        run: |s| format!("ruby {s}"),
        original: "server.rb",
    });
}

#[test]
fn c_server() {
    check_language(&Lang {
        name: "c",
        compiled: true,
        runtime: ("cc", "--version"),
        source: "server.c",
        build: |repo, source, out| sh(repo, "cc", &["-O1", "-o", out, source]),
        run: |s| format!("./{s}"),
        original: "server",
    });
}

#[test]
fn go_server() {
    check_language(&Lang {
        name: "go",
        compiled: true,
        runtime: ("go", "version"),
        source: "main.go",
        build: |repo, source, out| {
            let dir = if source == "bug" {
                repo.join("bug")
            } else {
                repo.to_path_buf()
            };
            let out = repo.join(out);
            sh(&dir, "go", &["build", "-o", &out.to_string_lossy(), "."]);
        },
        run: |s| format!("./{s}"),
        original: "server",
    });
}

#[test]
fn java_server() {
    check_language(&Lang {
        name: "java",
        compiled: true,
        runtime: ("javac", "--version"),
        source: "Server.java",
        build: |repo, source, out| sh(repo, "javac", &["-d", out, source]),
        run: |s| format!("java -cp ./{s} Server"),
        original: "server",
    });
}

#[test]
fn csharp_server() {
    check_language(&Lang {
        name: "csharp",
        compiled: true,
        runtime: ("dotnet", "--version"),
        source: "Program.cs",
        build: |repo, source, out| {
            let dir = if source == "bug" {
                repo.join("bug")
            } else {
                repo.to_path_buf()
            };
            let out = repo.join(out);
            sh(
                &dir,
                "dotnet",
                &[
                    "build",
                    "-c",
                    "Release",
                    "--nologo",
                    "-v",
                    "q",
                    "-o",
                    &out.to_string_lossy(),
                ],
            );
        },
        run: |s| format!("dotnet {s}/server.dll --urls http://127.0.0.1:{{port}}"),
        original: "server",
    });
}

#[test]
fn http_fixed_port_rejects_existing_listener_and_early_exit() {
    if !common::have("node") {
        return;
    }
    let repo = fixture("ts", "fixed-port-guard");
    let port = common::fixed_port();
    let listener = std::net::TcpListener::bind(("127.0.0.1", port)).unwrap();

    // Recording against an already-occupied fixed port fails before spawning the server.
    let record_err = app::record(&RecordOptions {
        repo: &repo,
        run: &words("node server.js"),
        inputs: None,
        normalize: &[],
        name: None,
        traps: false,
        timeout_secs: None,
        http: Some(true),
        server_args: None,
        fresh: None,
        pace_ms: None,
        port: Some(port),
        float_tolerance: None,
        float_files: &[],
        effects: None,
        ready_secs: None,
        ready_request: None,
        sandbox: false,
    })
    .unwrap_err();
    assert!(
        record_err
            .to_string()
            .contains(&format!("port {port} is already in use")),
        "expected port-in-use error on record, got: {record_err:#}"
    );
    drop(listener);

    // Record cleanly while the fixed port is free.
    let recorded = app::record(&RecordOptions {
        repo: &repo,
        run: &words("node server.js"),
        inputs: None,
        normalize: &[],
        name: None,
        traps: false,
        timeout_secs: None,
        http: Some(true),
        server_args: None,
        fresh: None,
        pace_ms: None,
        port: Some(port),
        float_tolerance: None,
        float_files: &[],
        effects: None,
        ready_secs: None,
        ready_request: None,
        sandbox: false,
    })
    .unwrap();
    assert!(recorded.cases > 0);

    // Reoccupying the fixed port must fail replay instead of passing against the unrelated listener.
    let occupied = std::net::TcpListener::bind(("127.0.0.1", port)).unwrap();
    let replay_occupied_err = app::replay(&ReplayOptions {
        case: None,
        repo: &repo,
        build: Some("false"),
        timeout_secs: None,
        port: None,
    })
    .unwrap_err();
    assert!(
        replay_occupied_err
            .to_string()
            .contains(&format!("port {port} is already in use")),
        "expected port-in-use error on replay, got: {replay_occupied_err:#}"
    );
    drop(occupied);

    // With the port free, a build that exits immediately must fail as exited before listening.
    let early_exit_err = app::replay(&ReplayOptions {
        case: None,
        repo: &repo,
        build: Some("false"),
        timeout_secs: None,
        port: None,
    })
    .unwrap_err();
    let msg = early_exit_err.to_string();
    assert!(
        msg.contains("exited") && msg.contains("before listening"),
        "expected exited-before-listening error, got: {early_exit_err:#}"
    );

    std::fs::remove_dir_all(repo).unwrap();
}

const IPV6_ONLY: &str = r#"import http.server, os, socket
class S(http.server.HTTPServer):
    address_family = socket.AF_INET6
class H(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        body = ("hi from " + self.path).encode()
        self.send_response(200)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)
    def log_message(self, *args):
        pass
S(("::1", int(os.environ["PORT"])), H).serve_forever()
"#;

#[test]
fn a_server_listening_only_on_ipv6_loopback_is_recorded_and_replayed() {
    let Some(python) = common::python() else {
        return;
    };
    if std::net::TcpListener::bind("[::1]:0").is_err() {
        eprintln!("skipping: this machine has no IPv6 loopback");
        return;
    }
    let repo = std::env::temp_dir().join(format!("rust-anything-http-v6-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&repo);
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(repo.join("server.py"), IPV6_ONLY).unwrap();
    std::fs::write(
        repo.join("inputs.jsonl"),
        "{\"name\":\"hello\",\"path\":\"/hello\"}\n",
    )
    .unwrap();
    // Waiting on 127.0.0.1 alone, this fails with `did not listen within 60s`. No time limit is
    // asserted: a busy CI runner can take longer than any bound that fits a quiet machine.
    let out = app::record(&RecordOptions {
        repo: &repo,
        run: &[python.to_string(), "server.py".to_string()],
        inputs: Some(&repo.join("inputs.jsonl")),
        normalize: &[],
        name: None,
        traps: false,
        timeout_secs: None,
        http: Some(true),
        server_args: None,
        fresh: None,
        pace_ms: None,
        port: None,
        float_tolerance: None,
        float_files: &[],
        effects: None,
        ready_secs: None,
        ready_request: None,
        sandbox: false,
    })
    .unwrap();
    assert_eq!(out.cases, 1);
    let recorded = std::fs::read_to_string(out.dir.join("hello.body")).unwrap();
    assert_eq!(recorded, "hi from /hello");
    let again = replay(&repo, None);
    assert_eq!(again.passed, 1, "{:?}", again.failures);
    std::fs::remove_dir_all(repo).unwrap();
}

const SLOW_TO_BIND: &str = r#"import http.server, os, time
class H(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        body = b"original\n"
        self.send_response(200)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)
    def log_message(self, *args):
        pass
open("started", "w").close()
deadline = time.time() + 60
while not os.path.exists("released") and time.time() < deadline:
    time.sleep(0.05)
http.server.HTTPServer(("127.0.0.1", int(os.environ["PORT"])), H).serve_forever()
"#;

#[test]
fn a_body_another_program_answered_in_one_run_is_refused_not_recorded_as_noise() {
    use std::io::{Read, Write};
    let Some(python) = common::python() else {
        return;
    };
    let repo = std::env::temp_dir().join(format!(
        "rust-anything-http-port-taken-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&repo);
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(repo.join("server.py"), SLOW_TO_BIND).unwrap();
    let port = rust_anything::http::free_port().unwrap();
    let dir = repo.clone();
    let other = std::thread::spawn(move || {
        let started = std::time::Instant::now();
        while !dir.join("started").exists() {
            assert!(started.elapsed() < std::time::Duration::from_secs(60));
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let listener = std::net::TcpListener::bind(("127.0.0.1", port)).unwrap();
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut request = Vec::new();
            let mut buf = [0u8; 1024];
            while !request.windows(4).any(|w| w == b"\r\n\r\n") {
                match stream.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => request.extend_from_slice(&buf[..n]),
                }
            }
            if request.is_empty() {
                continue;
            }
            let body = b"another program\n";
            write!(
                stream,
                "HTTP/1.0 200 OK\r\nContent-Length: {}\r\n\r\n",
                body.len()
            )
            .unwrap();
            stream.write_all(body).unwrap();
            break;
        }
        drop(listener);
        std::fs::write(dir.join("released"), "").unwrap();
    });
    let out = app::record(&RecordOptions {
        repo: &repo,
        run: &[python.to_string(), "server.py".to_string()],
        inputs: None,
        normalize: &[],
        name: None,
        traps: false,
        timeout_secs: None,
        http: Some(true),
        server_args: None,
        fresh: None,
        pace_ms: None,
        port: Some(port),
        float_tolerance: None,
        float_files: &[],
        effects: None,
        ready_secs: None,
        ready_request: None,
        sandbox: false,
    });
    other.join().unwrap();
    let written = repo.join("rust/app-cases/http").exists();
    let _ = std::fs::remove_dir_all(&repo);
    let Err(err) = out else {
        panic!("the recording was saved");
    };
    let err = format!("{err:#}");
    assert!(err.contains("bodies that have nothing in common"), "{err}");
    assert!(!written, "cases were written: {err}");
}

const PLAIN_SERVER: &str = r#"import http.server, os
class H(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        body = b"hi"
        self.send_response(200)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)
    def log_message(self, *args):
        pass
http.server.HTTPServer(("127.0.0.1", int(os.environ["PORT"])), H).serve_forever()
"#;

#[test]
fn a_server_started_through_a_wrapper_is_stopped_with_it() {
    let Some(python) = common::python() else {
        return;
    };
    let repo = std::env::temp_dir().join(format!("rust-anything-http-tree-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&repo);
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(repo.join("server.py"), PLAIN_SERVER).unwrap();
    std::fs::write(
        repo.join("inputs.jsonl"),
        "{\"name\":\"hi\",\"path\":\"/\"}\n",
    )
    .unwrap();
    let port = common::fixed_port();
    // The interpreter itself, not a launcher or alias that hands off and exits.
    let python = String::from_utf8(
        std::process::Command::new(python)
            .args(["-c", "import sys; print(sys.executable)"])
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap()
    .trim()
    .to_string();
    // The real server is a grandchild: the wrapper keeps running after it, so it does not exec it.
    #[cfg(windows)]
    let run = {
        std::fs::write(
            repo.join("wrapper.bat"),
            format!("@\"{python}\" server.py\r\n@echo done\r\n"),
        )
        .unwrap();
        vec!["wrapper.bat".to_string()]
    };
    #[cfg(not(windows))]
    let run = {
        std::fs::write(
            repo.join("wrapper.sh"),
            format!("'{python}' server.py\necho done\n"),
        )
        .unwrap();
        vec!["sh".to_string(), "wrapper.sh".to_string()]
    };
    let out = app::record(&RecordOptions {
        repo: &repo,
        run: &run,
        inputs: Some(&repo.join("inputs.jsonl")),
        normalize: &[],
        name: None,
        traps: false,
        timeout_secs: None,
        http: Some(true),
        server_args: None,
        fresh: None,
        pace_ms: None,
        port: Some(port),
        float_tolerance: None,
        float_files: &[],
        effects: None,
        ready_secs: None,
        ready_request: None,
        sandbox: false,
    });
    let still_listening = std::net::TcpStream::connect_timeout(
        &std::net::SocketAddr::from(([127, 0, 0, 1], port)),
        std::time::Duration::from_secs(1),
    )
    .is_ok();
    // A server left running keeps the folder open (it is its working directory).
    let _ = std::fs::remove_dir_all(&repo);
    assert_eq!(out.unwrap().cases, 1);
    assert!(
        !still_listening,
        "the wrapped server still listens on port {port} after record returned"
    );
}

/// A server that takes a minute to answer `/slow`, so `app record` is still running it when the
/// test interrupts. It writes its pid, so the test can clean up a server that outlived it, and
/// `slow.started` once that request is being handled.
#[cfg(unix)]
const SLOW_SERVER: &str = r#"import http.server, os, time
open("server.pid", "w").write(str(os.getpid()))
class H(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path == "/slow":
            open("slow.started", "w").close()
            time.sleep(60)
        body = b"hi"
        self.send_response(200)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)
    def log_message(self, *args):
        pass
http.server.HTTPServer(("127.0.0.1", int(os.environ["PORT"])), H).serve_forever()
"#;

/// Ends the CLI's process group and the server, whatever the test saw, before it asserts.
#[cfg(unix)]
struct Interrupted {
    cli: std::process::Child,
    repo: std::path::PathBuf,
    marker: String,
}

#[cfg(unix)]
impl Drop for Interrupted {
    fn drop(&mut self) {
        let kill = |target: &str| {
            let _ = std::process::Command::new("kill")
                .args(["-KILL", "--", target])
                .stderr(std::process::Stdio::null())
                .status();
        };
        kill(&format!("-{}", self.cli.id()));
        if let Ok(pid) = std::fs::read_to_string(self.repo.join("server.pid")) {
            let ours = std::process::Command::new("ps")
                .args(["-o", "args=", "-p", pid.trim()])
                .output()
                .is_ok_and(|o| String::from_utf8_lossy(&o.stdout).contains(&self.marker));
            if ours {
                kill(pid.trim());
            }
        }
        let _ = self.cli.kill();
        let _ = self.cli.wait();
        let _ = std::fs::remove_dir_all(&self.repo);
    }
}

/// A terminal sends Ctrl-C to its foreground process group. The server, here started through a
/// wrapper, must be in that group, or an interrupted `app record` leaves it listening.
#[cfg(unix)]
#[test]
fn an_interrupted_record_leaves_no_server_listening() {
    use std::os::unix::process::CommandExt as _;
    use std::time::{Duration, Instant};
    let Some(python) = common::python() else {
        return;
    };
    let repo = std::env::temp_dir().join(format!(
        "rust-anything-http-interrupt-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&repo);
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(repo.join("server.py"), SLOW_SERVER).unwrap();
    let marker = format!("interrupted-record-{}", std::process::id());
    std::fs::write(
        repo.join("wrapper.sh"),
        format!("{python} server.py {marker}\necho done\n"),
    )
    .unwrap();
    std::fs::write(
        repo.join("inputs.jsonl"),
        "{\"name\":\"slow\",\"path\":\"/slow\"}\n",
    )
    .unwrap();
    let port = common::fixed_port();
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    let listening =
        || std::net::TcpStream::connect_timeout(&addr, Duration::from_millis(200)).is_ok();
    let cli = common::cli()
        .args(["app", "record"])
        .arg(&repo)
        .args(["--http", "--port", &port.to_string()])
        .args(["--inputs", "inputs.jsonl", "--", "sh", "wrapper.sh"])
        .current_dir(&repo)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        // As a shell runs a foreground job: a process group of its own.
        .process_group(0)
        .spawn()
        .unwrap();
    let mut run = Interrupted {
        cli,
        repo: repo.clone(),
        marker,
    };
    let deadline = Instant::now() + Duration::from_secs(60);
    let mut came_up = true;
    while !listening() {
        if Instant::now() > deadline {
            came_up = false;
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    // Interrupt while the request is being handled, not only once the port is open.
    let deadline = Instant::now() + Duration::from_secs(60);
    let mut handling = came_up;
    while came_up && !repo.join("slow.started").is_file() {
        if Instant::now() > deadline {
            handling = false;
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    // Ctrl-C: SIGINT to the whole foreground group.
    std::process::Command::new("kill")
        .args(["-INT", "--", &format!("-{}", run.cli.id())])
        .status()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut cli_exited = false;
    while Instant::now() < deadline {
        if run.cli.try_wait().unwrap().is_some() {
            cli_exited = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let deadline = Instant::now() + Duration::from_secs(10);
    while listening() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(100));
    }
    let still_listening = listening();
    // Everything is stopped before any assertion can fail.
    drop(run);
    assert!(came_up, "the server never listened on port {port}");
    assert!(handling, "the server never started handling /slow");
    assert!(cli_exited, "app record did not stop on SIGINT");
    assert!(
        !still_listening,
        "the server still listens on port {port} after app record was interrupted"
    );
}

#[test]
fn binary_and_multipart_uploads_record_and_replay() {
    let Some(python) = common::python() else {
        return;
    };
    let repo = std::env::temp_dir().join(format!(
        "rust-anything-http-binary-upload-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&repo);
    std::fs::create_dir_all(&repo).unwrap();

    let png = vec![
        0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0xff, 0x42,
    ];
    std::fs::write(repo.join("photo.png"), &png).unwrap();
    std::fs::write(
        repo.join("README.md"),
        "```sh\ncurl --data-binary @photo.png -H 'Content-Type: image/png' http://localhost:8080/upload\ncurl -F name=pic -F file=@photo.png http://localhost:8080/form\n```\n",
    )
    .unwrap();
    std::fs::write(
        repo.join("server.py"),
        r#"import hashlib, http.server, os

class H(http.server.BaseHTTPRequestHandler):
    def do_POST(self):
        n = int(self.headers.get("Content-Length", "0"))
        body = self.rfile.read(n)
        digest = hashlib.sha256(body).hexdigest()[:12]
        ct = self.headers.get("Content-Type", "")
        msg = f"{self.path}|{n}|{digest}|{ct.split(';')[0]}".encode()
        self.send_response(200)
        self.send_header("Content-Length", str(len(msg)))
        self.end_headers()
        self.wfile.write(msg)
    def log_message(self, *args):
        pass

port = int(os.environ["PORT"])
http.server.HTTPServer(("127.0.0.1", port), H).serve_forever()
"#,
    )
    .unwrap();
    std::fs::write(
        repo.join("inputs.jsonl"),
        "{\"name\":\"bin-input\",\"method\":\"POST\",\"path\":\"/upload\",\"headers\":{\"Content-Type\":\"application/octet-stream\"},\"body_file\":\"photo.png\"}\n",
    )
    .unwrap();

    let rec = app::record(&app::RecordOptions {
        repo: &repo,
        run: &[python.to_string(), "server.py".to_string()],
        inputs: Some(&repo.join("inputs.jsonl")),
        normalize: &[],
        name: Some("upload"),
        traps: false,
        timeout_secs: Some(15),
        http: Some(true),
        port: None,
        server_args: None,
        fresh: None,
        pace_ms: None,
        float_tolerance: None,
        float_files: &[],
        effects: None,
        ready_secs: None,
        ready_request: None,
        sandbox: false,
    })
    .unwrap();
    assert_eq!(rec.cases, 3, "{rec:?}");
    assert!(rec.unstable.is_empty(), "{rec:?}");
    let http_dir = app::cases_dir(&repo).join("http");
    let toml = std::fs::read_to_string(http_dir.join("bin-input.toml")).unwrap();
    assert!(toml.contains("body_base64 ="), "{toml}");
    let resp_body = std::fs::read_to_string(http_dir.join("bin-input.body")).unwrap();
    assert!(resp_body.starts_with("/upload|11|"), "{resp_body}");

    let rep = app::replay(&app::ReplayOptions {
        repo: &repo,
        build: None,
        timeout_secs: Some(15),
        port: None,
        case: None,
    })
    .unwrap();
    assert_eq!((rep.passed, rep.total), (3, 3), "{:?}", rep.failures);

    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn server_recording_can_clear_args_fresh_and_return_to_cli() {
    let Some(python) = common::python() else {
        return;
    };
    let repo = std::env::temp_dir().join(format!(
        "rust-anything-http-back-to-cli-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&repo);
    std::fs::create_dir_all(repo.join("data")).unwrap();
    std::fs::write(repo.join("data/msg.txt"), "hello").unwrap();
    std::fs::write(
        repo.join("server.py"),
        r#"import http.server, os, sys
arg = sys.argv[1] if len(sys.argv) > 1 else "none"
has_data = os.path.isfile("data/msg.txt")
class H(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        body = f"{arg}:{has_data}".encode()
        self.send_response(200)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)
    def log_message(self, *args):
        pass
http.server.HTTPServer(("127.0.0.1", int(os.environ["PORT"])), H).serve_forever()
"#,
    )
    .unwrap();
    std::fs::write(
        repo.join("cli.py"),
        "import os, sys\nprint('cli:' + ':'.join(sys.argv[1:]) + f':{os.path.isfile(\"data/msg.txt\")}')\n",
    )
    .unwrap();
    std::fs::write(
        repo.join("http_in.jsonl"),
        "{\"name\":\"root\",\"path\":\"/\"}\n",
    )
    .unwrap();
    std::fs::write(
        repo.join("cli_in.jsonl"),
        "{\"name\":\"greet\",\"args\":[\"hi\"]}\n",
    )
    .unwrap();

    // 1. Record as a server with --arg, --fresh, and a fixed port.
    let port = common::fixed_port();
    let rec1 = app::record(&RecordOptions {
        repo: &repo,
        run: &[python.to_string(), "server.py".to_string()],
        inputs: Some(&repo.join("http_in.jsonl")),
        normalize: &[],
        name: None,
        traps: false,
        timeout_secs: Some(15),
        http: Some(true),
        port: Some(port),
        server_args: Some(&["mode-a".to_string()]),
        fresh: Some(&["data".to_string()]),
        pace_ms: None,
        float_tolerance: None,
        float_files: &[],
        effects: None,
        ready_secs: None,
        ready_request: None,
        sandbox: false,
    })
    .unwrap();
    assert_eq!(rec1.cases, 1);
    assert_eq!(
        std::fs::read_to_string(rec1.dir.join("root.body")).unwrap(),
        "mode-a:True"
    );
    assert!(
        app::cases_dir(&repo)
            .join("http/files/data/msg.txt")
            .is_file()
    );
    let cfg1 = app::Config::load(&repo).unwrap().unwrap();
    assert_eq!(cfg1.name, "server");
    let http1 = cfg1.http.unwrap();
    assert_eq!(http1.port, Some(port));
    assert_eq!(http1.args, ["mode-a"]);
    assert_eq!(http1.fresh, ["data"]);

    // 2. Clear saved --arg, --fresh, and fixed --port on the server via CLI flags.
    let status = common::cli()
        .args(["app", "record"])
        .arg(&repo)
        .args([
            "--no-traps",
            "--no-args",
            "--no-fresh",
            "--port",
            "0",
            "--inputs",
        ])
        .arg(repo.join("http_in.jsonl"))
        .output()
        .unwrap();
    assert!(
        status.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&status.stdout),
        String::from_utf8_lossy(&status.stderr)
    );
    let cfg2 = app::Config::load(&repo).unwrap().unwrap();
    let http2 = cfg2.http.unwrap();
    assert_eq!(http2.port, None);
    assert!(http2.args.is_empty(), "{:?}", http2.args);
    assert!(http2.fresh.is_empty(), "{:?}", http2.fresh);
    assert!(!app::cases_dir(&repo).join("http/files").exists());
    assert_eq!(
        std::fs::read_to_string(app::cases_dir(&repo).join("http/root.body")).unwrap(),
        "none:True"
    );

    // 3. Switch the same repo back to a CLI with --no-http and a CLI --fresh, then clear --fresh.
    let back = common::cli()
        .args(["app", "record"])
        .arg(&repo)
        .args(["--no-http", "--no-traps", "--fresh", "data", "--inputs"])
        .arg(repo.join("cli_in.jsonl"))
        .args(["--", python, "cli.py"])
        .output()
        .unwrap();
    assert!(
        back.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&back.stdout),
        String::from_utf8_lossy(&back.stderr)
    );
    let cfg3 = app::Config::load(&repo).unwrap().unwrap();
    assert!(cfg3.http.is_none(), "{:?}", cfg3.http);
    assert_eq!(cfg3.name, "cli");
    assert_eq!(cfg3.fresh, ["data"]);
    assert!(app::cases_dir(&repo).join("files/data/msg.txt").is_file());
    assert_eq!(
        std::fs::read_to_string(app::cases_dir(&repo).join("greet.stdout"))
            .unwrap()
            .trim(),
        "cli:hi:True"
    );
    let rep3 = replay(&repo, None);
    assert_eq!((rep3.passed, rep3.total), (1, 1), "{:?}", rep3.failures);

    // 3b. A failed recording with `--no-fresh` must leave the previous snapshot replayable.
    let failed_clear = app::record(&RecordOptions {
        repo: &repo,
        run: &["nonexistent-rust-anything-binary-for-test".to_string()],
        inputs: Some(&repo.join("cli_in.jsonl")),
        normalize: &[],
        name: None,
        traps: false,
        timeout_secs: Some(15),
        http: None,
        port: None,
        server_args: None,
        fresh: Some(&[]),
        pace_ms: None,
        float_tolerance: None,
        float_files: &[],
        effects: None,
        ready_secs: None,
        ready_request: None,
        sandbox: false,
    });
    assert!(failed_clear.is_err());
    assert!(app::cases_dir(&repo).join("files/data/msg.txt").is_file());
    let rep3b = replay(&repo, None);
    assert_eq!((rep3b.passed, rep3b.total), (1, 1), "{:?}", rep3b.failures);

    // 4. Clear the CLI --fresh list and verify the snapshot folder is removed.
    let clear_cli_fresh = common::cli()
        .args(["app", "record"])
        .arg(&repo)
        .args(["--no-traps", "--no-fresh", "--inputs"])
        .arg(repo.join("cli_in.jsonl"))
        .output()
        .unwrap();
    assert!(
        clear_cli_fresh.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&clear_cli_fresh.stdout),
        String::from_utf8_lossy(&clear_cli_fresh.stderr)
    );
    let cfg4 = app::Config::load(&repo).unwrap().unwrap();
    assert!(cfg4.http.is_none());
    assert!(cfg4.fresh.is_empty(), "{:?}", cfg4.fresh);
    assert!(!app::cases_dir(&repo).join("files").exists());
    assert_eq!(
        std::fs::read_to_string(app::cases_dir(&repo).join("greet.stdout"))
            .unwrap()
            .trim(),
        "cli:hi:False"
    );
    let rep4 = replay(&repo, None);
    assert_eq!((rep4.passed, rep4.total), (1, 1), "{:?}", rep4.failures);

    // 5. A handwritten case whose `fs.base` points at `files` must keep `cases/files` intact
    // when recording without `--fresh`.
    let dir = app::cases_dir(&repo);
    std::fs::create_dir_all(dir.join("files")).unwrap();
    std::fs::write(dir.join("files/keep.txt"), "kept\n").unwrap();
    std::fs::copy(dir.join("greet.toml"), dir.join("hand.toml")).unwrap();
    let hand_toml = std::fs::read_to_string(dir.join("hand.toml")).unwrap();
    std::fs::write(
        dir.join("hand.toml"),
        hand_toml.replace(
            "fs.sandbox = true",
            "fs.sandbox = true\nfs.base = \"files\"",
        ),
    )
    .unwrap();
    std::fs::copy(dir.join("greet.stdout"), dir.join("hand.stdout")).unwrap();
    std::fs::copy(dir.join("greet.stderr"), dir.join("hand.stderr")).unwrap();
    let keep_hand = common::cli()
        .args(["app", "record"])
        .arg(&repo)
        .args(["--no-traps", "--no-fresh", "--inputs"])
        .arg(repo.join("cli_in.jsonl"))
        .output()
        .unwrap();
    assert!(
        keep_hand.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&keep_hand.stdout),
        String::from_utf8_lossy(&keep_hand.stderr)
    );
    assert!(
        dir.join("files/keep.txt").is_file(),
        "handwritten case reading `files` via fs.base lost its inputs"
    );
    let rep5 = replay(&repo, None);
    assert_eq!((rep5.passed, rep5.total), (2, 2), "{:?}", rep5.failures);

    std::fs::remove_dir_all(&repo).unwrap();
}

#[test]
fn drift_on_a_server_finds_a_port_regression_and_a_new_curl_example() {
    if !common::have("node") {
        return;
    }
    let repo = fixture("ts", "drift");
    record(&repo, "node server.js", false);
    let text = std::fs::read_to_string(repo.join("server.js")).unwrap();
    std::fs::write(
        repo.join("server_bug.js"),
        text.replace("division by zero", "divide by zero"),
    )
    .unwrap();
    let readme = std::fs::read_to_string(repo.join("README.md")).unwrap();
    std::fs::write(
        repo.join("README.md"),
        readme.replace(
            "$ curl http://localhost:8080/missing\n",
            "$ curl http://localhost:8080/missing\n$ curl http://localhost:8080/div/9/3\n",
        ),
    )
    .unwrap();
    let outcome = drift::drift(&DriftOptions {
        repo: &repo,
        build: Some("node server_bug.js"),
        timeout_secs: None,
    })
    .unwrap();
    std::fs::remove_dir_all(&repo).unwrap();
    assert!(outcome.drifted);
    assert!(outcome.changed.is_empty(), "{outcome:?}");
    assert_eq!(
        outcome
            .failing
            .iter()
            .map(|f| (f.case.as_str(), f.verdict.as_str()))
            .collect::<Vec<_>>(),
        [("example-004-get-div", "port regression")],
        "{outcome:?}"
    );
    assert_eq!(outcome.new, ["GET /div/9/3"]);
}

/// Sends one raw request to `port`, retrying while the proxy is not accepting yet, and returns
/// the whole answer.
fn ask(port: u16, raw: &str) -> String {
    use std::io::{Read, Write};
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
    loop {
        if let Ok(mut stream) = std::net::TcpStream::connect(("127.0.0.1", port)) {
            stream.write_all(raw.as_bytes()).unwrap();
            let mut out = String::new();
            stream.read_to_string(&mut out).unwrap();
            return out;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "the proxy never listened"
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

#[test]
fn shadow_answers_with_the_original_and_logs_the_build_mismatch_as_a_shape() {
    if !common::have_with("node", &["--version"], "was not found") {
        return;
    }
    let repo = fixture("ts", "shadow");
    let source = std::fs::read_to_string(repo.join("server.js")).unwrap();
    std::fs::write(
        repo.join("server_bug.js"),
        source.replace("division by zero", "divide by zero"),
    )
    .unwrap();
    record(&repo, "node server.js", false);

    let port = common::fixed_port();
    let shadow = {
        let repo = repo.clone();
        std::thread::spawn(move || {
            rust_anything::app_shadow::shadow(&rust_anything::app_shadow::ShadowOptions {
                repo: &repo,
                build: "node server_bug.js",
                listen: Some(port),
                upstream: None,
                requests: Some(3),
                timeout_secs: None,
                keep: true,
                progress: None,
            })
            .unwrap()
        })
    };
    let hello = ask(
        port,
        "GET /hello HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    );
    assert!(hello.contains("{\"message\":\"hello\"}"), "{hello}");
    let upper = ask(
        port,
        "POST /upper HTTP/1.1\r\nHost: localhost\r\nContent-Length: 11\r\nConnection: close\r\n\r\nhello world",
    );
    assert!(upper.contains("HELLO WORLD"), "{upper}");
    let div = ask(
        port,
        "GET /div/5/0 HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    );
    assert!(div.starts_with("HTTP/1.1 400"), "{div}");
    assert!(div.contains("error: division by zero"), "{div}");

    let outcome = shadow.join().unwrap();
    assert_eq!((outcome.requests, outcome.matched), (3, 2), "{outcome:?}");
    assert_eq!(outcome.mismatches.len(), 1, "{outcome:?}");
    let fields: Vec<&str> = outcome.mismatches[0]
        .problems
        .iter()
        .map(|p| p.field.as_str())
        .collect();
    assert_eq!(fields, ["body"]);
    let at = outcome.mismatches[0].problems[0].at.as_ref().unwrap();
    assert_eq!((at.channel.as_str(), at.kind.as_str()), ("body", "text"));
    assert!(at.context.is_none(), "{at:?}");
    assert_eq!(outcome.groups.len(), 1, "{outcome:?}");
    let outcome_text = format!("{outcome:?}");
    assert!(!outcome_text.contains("zero"), "{outcome_text}");
    assert!(!outcome_text.contains("/div"), "{outcome_text}");

    let log = std::fs::read_to_string(&outcome.log).unwrap();
    assert_eq!(log.lines().count(), 1, "{log}");
    assert!(log.contains("\"body\""), "{log}");
    assert!(log.contains("\"kind\":\"text\""), "{log}");
    assert!(log.starts_with("{\"case\":\"GET "), "{log}");
    assert!(!log.contains("zero") && !log.contains("/div"), "{log}");

    let kept = outcome.inputs.clone().unwrap();
    let inputs = std::fs::read_to_string(&kept).unwrap();
    assert_eq!(inputs.lines().count(), 1, "{inputs}");
    assert!(inputs.contains("\"path\":\"/div/5/0\""), "{inputs}");
    let rerecorded = app::record(&RecordOptions {
        repo: &repo,
        run: &[],
        inputs: Some(&kept),
        normalize: &[],
        name: None,
        traps: false,
        timeout_secs: None,
        http: None,
        server_args: None,
        fresh: None,
        pace_ms: None,
        port: None,
        float_tolerance: None,
        float_files: &[],
        effects: None,
        ready_secs: None,
        ready_request: None,
        sandbox: false,
    })
    .unwrap();
    assert_eq!(rerecorded.inputs, 1, "{rerecorded:?}");
    let bug = replay(&repo, Some("node server_bug.js"));
    assert!(
        bug.failures.iter().any(|f| f.case.starts_with("input-")),
        "{:?}",
        bug.failures
    );
    std::fs::remove_dir_all(&repo).unwrap();
}

/// Answers `<path> <data.txt> <MY_RA_TEST_TOKEN>`; with `break` in data.txt, `/b` leaves a
/// `stop` file that makes the `--db-dump` below fail.
const DATA_SERVER: &str = r#"import os, http.server
class H(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        data = open("data.txt").read().strip()
        if self.path == "/b" and "break" in data:
            open("stop", "w").close()
        body = f"{self.path} {data} {os.environ.get('MY_RA_TEST_TOKEN', '')}\n".encode()
        self.send_response(200)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)
    def log_message(self, *a):
        pass
http.server.HTTPServer(("127.0.0.1", int(os.environ["PORT"])), H).serve_forever()
"#;

fn data_server_repo(tag: &str) -> Option<(PathBuf, &'static str)> {
    let python = common::python()?;
    let repo = std::env::temp_dir().join(format!(
        "rust-anything-http-data-{tag}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&repo);
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(repo.join("server.py"), DATA_SERVER).unwrap();
    std::fs::write(repo.join("data.txt"), "v1\n").unwrap();
    std::fs::write(
        repo.join("inputs.jsonl"),
        "{\"name\":\"a\",\"path\":\"/a\"}\n{\"name\":\"b\",\"path\":\"/b\"}\n",
    )
    .unwrap();
    Some((repo, python))
}

fn ra(repo: &Path, token: Option<&str>, args: &[&str]) -> std::process::Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_rust-anything"));
    cmd.args(["app", "record"])
        .arg(repo)
        .args(args)
        .current_dir(repo);
    match token {
        Some(token) => cmd.env("MY_RA_TEST_TOKEN", token),
        None => cmd.env_remove("MY_RA_TEST_TOKEN"),
    };
    cmd.output().unwrap()
}

#[test]
fn a_record_that_fails_on_a_later_case_keeps_the_last_recording_and_snapshot() {
    let Some((repo, python)) = data_server_repo("db-dump") else {
        return;
    };
    let first = ra(
        &repo,
        None,
        &[
            "--http",
            "--no-traps",
            "--fresh",
            "data.txt",
            "--inputs",
            "inputs.jsonl",
            "--db-reset",
            "rm -f stop",
            "--db-dump",
            "test ! -e stop && echo ok",
            "--",
            python,
            "server.py",
        ],
    );
    std::fs::write(repo.join("data.txt"), "v2 break\n").unwrap();
    let second = ra(&repo, None, &["--inputs", "inputs.jsonl"]);
    let cases = repo.join("rust/app-cases/http");
    let body = std::fs::read_to_string(cases.join("a.body")).unwrap_or_default();
    let snapshot = std::fs::read_to_string(cases.join("files/data.txt")).unwrap_or_default();
    let pending = cases.join("files.pending").exists();
    let _ = std::fs::remove_dir_all(&repo);
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let stderr = String::from_utf8_lossy(&second.stderr);
    assert!(
        !second.status.success() && stderr.contains("--db-dump failed"),
        "{stderr}"
    );
    assert_eq!(
        body, "/a v1 \n",
        "case a was rewritten by the failed record"
    );
    assert_eq!(
        snapshot, "v1\n",
        "the --fresh snapshot was replaced by the failed record"
    );
    assert!(!pending, "the failed record left its snapshot behind");
}

#[test]
fn an_http_recording_that_would_hold_a_secret_is_refused() {
    let Some((repo, python)) = data_server_repo("secret") else {
        return;
    };
    let out = ra(
        &repo,
        Some("supersecret123"),
        &["--http", "--no-traps", "--", python, "server.py"],
    );
    let mut leaked = Vec::new();
    let mut stack = vec![repo.join("rust")];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if std::fs::read_to_string(&path).is_ok_and(|t| t.contains("supersecret123")) {
                leaked.push(path);
            }
        }
    }
    let _ = std::fs::remove_dir_all(&repo);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "{stderr}");
    assert!(stderr.contains("MY_RA_TEST_TOKEN"), "{stderr}");
    assert!(!stderr.contains("supersecret123"), "{stderr}");
    assert!(leaked.is_empty(), "the secret was written to {leaked:?}");
}

#[test]
fn shadow_names_a_request_the_original_did_not_answer() {
    let Some((repo, python)) = data_server_repo("shadow-down") else {
        return;
    };
    let recorded = ra(
        &repo,
        None,
        &["--http", "--no-traps", "--", python, "server.py"],
    );
    assert!(
        recorded.status.success(),
        "{}",
        String::from_utf8_lossy(&recorded.stderr)
    );
    // A fixed port stays this test's: one from port 0 can go to another test's server, which then
    // answers for the original that should be down.
    let upstream = format!("127.0.0.1:{}", common::fixed_port());
    let port = common::fixed_port();
    let build = format!("{python} server.py");
    let shadow = {
        let repo = repo.clone();
        std::thread::spawn(move || {
            rust_anything::app_shadow::shadow(&rust_anything::app_shadow::ShadowOptions {
                repo: &repo,
                build: &build,
                listen: Some(port),
                upstream: Some(&upstream),
                requests: Some(1),
                timeout_secs: Some(5),
                keep: false,
                progress: None,
            })
        })
    };
    let answer = ask(
        port,
        "GET /a HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    );
    let outcome = shadow.join().unwrap();
    let _ = std::fs::remove_dir_all(&repo);
    let outcome = outcome.unwrap();
    assert!(answer.starts_with("HTTP/1.1 502"), "{answer}");
    assert_eq!((outcome.requests, outcome.matched), (1, 0), "{outcome:?}");
    assert_eq!(outcome.mismatches.len(), 1, "{outcome:?}");
    let problem = &outcome.mismatches[0].problems[0];
    assert_eq!(problem.field, "original", "{outcome:?}");
    assert!(problem.detail.contains("not sent"), "{}", problem.detail);
}

const FLOW_INPUTS: &str = r#"{"name":"01-create","method":"POST","path":"/items","flow":{"expect_status":201,"capture":{"item":"/id"}}}
{"name":"02-read","path":"/items/{{item}}","flow":{"expect_status":200,"response_refs":{"/id":"item"}}}
{"name":"03-close","method":"POST","path":"/items/{{item}}/close","flow":{"expect_status":200}}
{"name":"04-confirm","path":"/items/{{item}}","flow":{"expect_status":200,"response_refs":{"/id":"item"}}}
{"name":"05-delete","method":"POST","path":"/items/{{item}}/delete","flow":{"expect_status":200}}
"#;

fn flow_repo(tag: &str) -> Option<(common::Scratch, &'static str)> {
    let python = common::python()?;
    let repo = common::Scratch::new(std::env::temp_dir().join(format!(
        "rust-anything-http-flow-{tag}-{}",
        std::process::id()
    )));
    std::fs::write(
        repo.join("server.py"),
        include_str!("fixtures/http/flow.py"),
    )
    .unwrap();
    std::fs::write(repo.join("inputs.jsonl"), FLOW_INPUTS).unwrap();
    Some((repo, python))
}

fn flow_record(repo: &Path, python: &str) -> std::process::Output {
    ra(
        repo,
        None,
        &[
            "--http",
            "--no-traps",
            "--inputs",
            "inputs.jsonl",
            "--",
            python,
            "server.py",
        ],
    )
}

fn flow_replay(repo: &Path, python: &str, mode: &str, case: Option<&str>) -> std::process::Output {
    let mut cmd = common::cli();
    cmd.args(["app", "replay"])
        .arg(repo)
        .args(["--build", &format!("{python} server.py {mode}"), "--json"])
        .current_dir(repo);
    if let Some(case) = case {
        cmd.args(["--case", case]);
    }
    cmd.output().unwrap()
}

fn flow_success(out: &std::process::Output) -> serde_json::Value {
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}

#[test]
fn http_flow_reuses_new_ids_and_checks_the_mutating_prefix() {
    let Some((repo, python)) = flow_repo("prefix") else {
        return;
    };
    let recorded = flow_record(&repo, python);
    assert!(
        recorded.status.success(),
        "{}",
        String::from_utf8_lossy(&recorded.stderr)
    );
    for _ in 0..2 {
        assert_eq!(
            flow_success(&flow_replay(&repo, python, "correct", None))["passed"],
            5
        );
    }
    std::fs::remove_file(repo.join("deleted")).unwrap();
    let partial = flow_success(&flow_replay(&repo, python, "correct", Some("04-confirm")));
    assert_eq!(partial["passed"], 4);
    assert_eq!(partial["total"], 4);
    assert!(
        !repo.join("deleted").exists(),
        "prefix replay sent a later write"
    );
    let broken = flow_replay(&repo, python, "broken_close", Some("04-confirm"));
    assert_eq!(broken.status.code(), Some(1));
    let report: serde_json::Value = serde_json::from_slice(&broken.stdout).unwrap();
    assert_eq!(report["passed"], 3);
    assert_eq!(report["failures"][0]["case"], "04-confirm");
    assert_eq!(
        report["failures"][0]["problems"][0]["at"]["path"],
        "$.state"
    );
}

#[test]
fn http_flow_rejects_wrong_references_and_statuses_before_later_writes() {
    let Some((repo, python)) = flow_repo("abort") else {
        return;
    };
    let recorded = flow_record(&repo, python);
    assert!(
        recorded.status.success(),
        "{}",
        String::from_utf8_lossy(&recorded.stderr)
    );
    std::fs::remove_file(repo.join("deleted")).unwrap();
    for (mode, error) in [
        ("wrong_ref", "does not match binding"),
        ("bad_status", "expected flow status 200, got 500"),
    ] {
        let out = flow_replay(&repo, python, mode, None);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success() && stderr.contains(error), "{stderr}");
        assert!(
            !repo.join("deleted").exists(),
            "replay continued after {mode}"
        );
    }
}

#[test]
fn http_flow_invalid_dependencies_do_not_start_a_server_or_replace_cases() {
    let Some((repo, python)) = flow_repo("invalid") else {
        return;
    };
    let recorded = flow_record(&repo, python);
    assert!(
        recorded.status.success(),
        "{}",
        String::from_utf8_lossy(&recorded.stderr)
    );
    let case = repo.join("rust/app-cases/http/01-create.toml");
    let before = std::fs::read(&case).unwrap();
    std::fs::remove_file(repo.join("started")).unwrap();
    std::fs::write(
        repo.join("inputs.jsonl"),
        FLOW_INPUTS.replace("{{item}}", "{{missing}}"),
    )
    .unwrap();
    let out = flow_record(&repo, python);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        !out.status.success() && stderr.contains("no earlier capture"),
        "{stderr}"
    );
    assert!(!repo.join("started").exists());
    assert_eq!(std::fs::read(case).unwrap(), before);
}

/// A server whose two routes answer the same JSON, unless its first argument is `wrong`.
const TWO_ROUTES: &str = r#"import os, sys
from http.server import BaseHTTPRequestHandler, HTTPServer

MODE = sys.argv[1] if len(sys.argv) > 1 else ""


class H(BaseHTTPRequestHandler):
    def do_GET(self):
        body = ('{"route":"%s","state":"%s"}' % (self.path, "wrong" if MODE else "ok")).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *args):
        pass


HTTPServer(("127.0.0.1", int(os.environ["PORT"])), H).serve_forever()
"#;

#[test]
fn a_recorded_http_case_whose_files_are_gone_is_not_a_case_that_passed() {
    let Some(python) = common::python() else {
        return;
    };
    let repo = std::env::temp_dir().join(format!("rust-anything-http-gone-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&repo);
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::write(repo.join("server.py"), TWO_ROUTES).unwrap();
    std::fs::write(
        repo.join("inputs.jsonl"),
        "{\"name\":\"a\",\"path\":\"/a\"}\n{\"name\":\"b\",\"path\":\"/b\"}\n",
    )
    .unwrap();
    let recorded = app::record(&RecordOptions {
        repo: &repo,
        run: &[python.to_string(), "server.py".to_string()],
        inputs: Some(&repo.join("inputs.jsonl")),
        normalize: &[],
        name: None,
        traps: false,
        timeout_secs: None,
        http: Some(true),
        server_args: None,
        fresh: None,
        pace_ms: None,
        port: None,
        float_tolerance: None,
        float_files: &[],
        effects: None,
        ready_secs: None,
        ready_request: None,
        sandbox: false,
    })
    .unwrap();
    assert_eq!(recorded.cases, 2, "{recorded:?}");
    let dir = repo.join("rust/app-cases/http");
    let wrong = format!("{python} server.py wrong");
    let build = Some(wrong.as_str());
    // Both answers differ, so both cases fail while their files are there.
    let whole = replay(&repo, build);
    assert_eq!((whole.passed, whole.total), (0, 2), "{:?}", whole.failures);
    // A case file the recording wrote and someone deleted used to leave both counts, so a build
    // that only failed there read as `1/1 passed`; the expected body alone left the body of a
    // case it still ran out of the comparison.
    std::fs::remove_file(dir.join("b.toml")).unwrap();
    std::fs::remove_file(dir.join("a.body")).unwrap();
    let gone = replay(&repo, build);
    let _ = std::fs::remove_dir_all(&repo);
    assert_eq!((gone.passed, gone.total), (0, 2), "{:?}", gone.failures);
    let fields: Vec<(String, String)> = gone
        .failures
        .iter()
        .flat_map(|f| f.problems.iter().map(|p| (f.case.clone(), p.field.clone())))
        .collect();
    assert!(
        fields.contains(&("a".to_string(), "recording".to_string())),
        "{fields:?}"
    );
    assert!(
        fields.contains(&("b".to_string(), "recording".to_string())),
        "{fields:?}"
    );
    let aside = gone
        .failures
        .iter()
        .find(|f| f.case == "b")
        .expect("b is counted");
    assert!(
        aside.problems[0].detail.contains("http/b.toml"),
        "{}",
        aside.problems[0].detail
    );
}
