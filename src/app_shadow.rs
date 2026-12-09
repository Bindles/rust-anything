//! `app shadow`: a proxy in front of a server and a build. Every request is answered by the
//! original; the build gets the same request afterwards and its answer is compared. The build's
//! outbound HTTP and mail go to local sinks and its files to a fresh copy, so no side effect
//! happens twice. Mismatches are logged as shapes, never values.

use std::collections::BTreeSet;
use std::io::Write;
use std::net::{SocketAddr, TcpListener, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};
use serde::Serialize;

use crate::app::{self, Config, Failure, Normalizers, Problem};
use crate::effects::EffectsConfig;
use crate::http::{self, Launch, Req, Resp, Server};
use crate::mismatch::{At, Group, redact_path, text_at};

pub const SHADOW_DIR: &str = "shadow";
pub const MISMATCHES_FILE: &str = "mismatches.jsonl";
pub const INPUTS_FILE: &str = "inputs.jsonl";

/// What a running shadow reports as it goes.
pub enum Event<'a> {
    /// The proxy accepts requests at this address.
    Listening(SocketAddr),
    /// The build answered a request differently.
    Mismatch(&'a Failure),
}

pub struct ShadowOptions<'a> {
    pub repo: &'a Path,
    /// Command line of the build to compare.
    pub build: &'a str,
    /// The port the proxy listens on; a free one when `None`.
    pub listen: Option<u16>,
    /// `HOST:PORT` of an original that is already running; the saved command starts one when
    /// `None`.
    pub upstream: Option<&'a str>,
    /// Stop after this many requests; run until stopped when `None`.
    pub requests: Option<usize>,
    pub timeout_secs: Option<u64>,
    /// Append each mismatching request to `shadow/inputs.jsonl`.
    pub keep: bool,
    pub progress: Option<&'a dyn Fn(Event)>,
}

#[derive(Debug, Serialize)]
pub struct ShadowOutcome {
    pub requests: usize,
    pub matched: usize,
    /// One per mismatching request, as shapes: the path is hashed and no value is kept.
    pub mismatches: Vec<Failure>,
    /// The distinct differences among the mismatches, most requests first.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<Group>,
    pub log: PathBuf,
    /// The kept requests (`--keep`), in `app record --inputs` format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inputs: Option<PathBuf>,
}

/// FNV-1a, 64 bits, as hex.
fn hash(text: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.bytes() {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// The effects the build runs with: the saved ones, with both sinks on and no database
/// commands, which would reach the original's database.
fn sinks_for(saved: Option<&EffectsConfig>) -> EffectsConfig {
    let mut config = saved.cloned().unwrap_or_default();
    if !config.smtp {
        config.smtp_parts = true;
    }
    config.http = true;
    config.smtp = true;
    config.db_reset = None;
    config.db_dump = None;
    config
}

/// A problem as its shape: where the answers part, with no value kept.
fn shape(field: impl Into<String>, mut at: At) -> Problem {
    at.context = None;
    at.path = at.path.as_deref().map(redact_path);
    let mut problem = Problem::new(field, String::new()).at(at);
    problem.detail = problem
        .at
        .as_ref()
        .map(|at| format!("{}\n", at.shape()))
        .unwrap_or_default();
    problem
}

/// What differs between the original's answer and the build's, as shapes: status codes, header
/// names, where the body first differs and its size.
fn compare(
    norm: &Normalizers,
    noisy: &BTreeSet<String>,
    original: &Resp,
    build: &Resp,
) -> Vec<Problem> {
    let mut problems = Vec::new();
    if original.status != build.status {
        problems.push(shape(
            "status",
            At::new(&format!("{}→{}", original.status, build.status)),
        ));
    }
    for (k, expected) in &original.headers {
        if http::is_skipped_header(k) {
            continue;
        }
        let at = match build.headers.get(k) {
            None => At::new("missing key"),
            Some(_) if noisy.contains(k) => continue,
            Some(actual) => {
                let (e, a) = (norm.apply(expected), norm.apply(actual));
                if app::line_matches(&e, &a) {
                    continue;
                }
                text_at("text", e.split("[..]").next().unwrap_or_default(), &a)
            }
        };
        problems.push(shape(format!("header {k}"), at));
    }
    if app::compare(norm, &original.body, &build.body, false, false).is_some() {
        let at = app::locate(norm, &original.body, &build.body, false, false);
        problems.push(shape("body", at));
    }
    problems
}

fn append(path: &Path, line: &str) -> Result<()> {
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .with_context(|| format!("opening {}", path.display()))?;
    writeln!(file, "{line}").with_context(|| format!("writing {}", path.display()))
}

fn upstream_addr(text: &str) -> Result<SocketAddr> {
    text.to_socket_addrs()
        .with_context(|| format!("--upstream `{text}`: give HOST:PORT"))?
        .next()
        .with_context(|| format!("--upstream `{text}`: no address"))
}

pub fn shadow(opts: &ShadowOptions) -> Result<ShadowOutcome> {
    app::check_timeout(opts.timeout_secs)?;
    ensure!(opts.requests != Some(0), "--requests must be at least 1");
    let repo = crate::walk::resolve_root(opts.repo)?;
    let dir = app::cases_dir(&repo);
    let Some(config) = Config::load(&repo)? else {
        bail!(
            "no {} in {}: record the server first (`rust-anything app record {} --http -- <command>`)",
            app::CONFIG_FILE,
            dir.display(),
            app::cli_path(opts.repo)
        );
    };
    let Some(http_config) = config.http.clone() else {
        bail!(
            "the recording in {} is a CLI's: `app shadow` covers servers only",
            dir.display()
        );
    };
    let command = app::shell_split(opts.build)?;
    ensure!(!command.is_empty(), "the build command is empty");
    let norm = Normalizers::new(&config)?;
    let timeout_secs = opts.timeout_secs.unwrap_or(config.timeout_secs);
    ensure!(
        timeout_secs >= 1,
        "--timeout must be at least 1 second (saved timeout_secs in {} is 0)",
        app::CONFIG_FILE
    );
    let timeout = Duration::from_secs(timeout_secs);
    let noisy = http::noisy_headers(&repo);
    let ready = http::ready_timeout(&http_config);

    let listener = TcpListener::bind(("127.0.0.1", opts.listen.unwrap_or(0)))
        .with_context(|| format!("listening on port {}", opts.listen.unwrap_or(0)))?;
    let original = match opts.upstream {
        Some(text) => (None, upstream_addr(text)?),
        None => {
            let launch = Launch {
                args: &http_config.args,
                files: None,
                pace: None,
                effects: None,
                ready,
                ready_request: http_config.ready_request.as_deref(),
                sandbox: false,
            };
            let server = match http_config.port {
                Some(port) => Server::start(&config.run, &launch, &repo, port),
                None => http::start_ephemeral(&config.run, &launch, &repo, http::free_port),
            }
            .context("starting the original (--upstream uses one that is already running)")?;
            let addr = server.addr;
            (Some(server), addr)
        }
    };
    let (_original_server, upstream) = original;
    app::sweep_temp_dirs("shadow");
    let scratch = Scratch(app::temp_dir("shadow")?);
    let files = http::snapshot_to(&repo, &http_config.fresh, &scratch.0.join("files"))?;
    let sinks = sinks_for(config.effects.as_ref());
    let launch = Launch {
        args: &http_config.args,
        files: files.as_deref(),
        pace: None,
        effects: Some(&sinks),
        ready,
        ready_request: http_config.ready_request.as_deref(),
        sandbox: false,
    };
    let build = http::start_ephemeral(&command, &launch, &repo, http::free_port)
        .context("starting the build")?;

    let shadow_dir = dir.join(SHADOW_DIR);
    std::fs::create_dir_all(&shadow_dir)
        .with_context(|| format!("creating {}", shadow_dir.display()))?;
    let mut outcome = ShadowOutcome {
        requests: 0,
        matched: 0,
        mismatches: Vec::new(),
        groups: Vec::new(),
        log: shadow_dir.join(MISMATCHES_FILE),
        inputs: opts.keep.then(|| shadow_dir.join(INPUTS_FILE)),
    };
    if let Some(progress) = opts.progress {
        progress(Event::Listening(listener.local_addr()?));
    }
    for client in listener.incoming() {
        let Ok(mut client) = client else {
            continue;
        };
        client.set_read_timeout(Some(timeout))?;
        client.set_write_timeout(Some(timeout))?;
        let Ok(req) = http::read_request(&mut client) else {
            let _ = client.write_all(
                b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            );
            continue;
        };
        outcome.requests += 1;
        match http::exchange(upstream, &req, timeout) {
            Err(_) => {
                let _ = client.write_all(
                    b"HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                );
                let failure = mismatch(&req, vec![unsent()]);
                record(&outcome, &failure, &req)?;
                if let Some(progress) = opts.progress {
                    progress(Event::Mismatch(&failure));
                }
                outcome.mismatches.push(failure);
            }
            Ok((answer, raw)) => {
                let _ = client.write_all(&raw);
                drop(client);
                let problems = match http::exchange(build.addr, &req, timeout) {
                    Ok((built, _)) => compare(&norm, &noisy, &answer, &built),
                    Err(_) => vec![shape("response", At::new("no response"))],
                };
                build.drain_effects(&repo);
                if problems.is_empty() {
                    outcome.matched += 1;
                } else {
                    let failure = mismatch(&req, problems);
                    record(&outcome, &failure, &req)?;
                    if let Some(progress) = opts.progress {
                        progress(Event::Mismatch(&failure));
                    }
                    outcome.mismatches.push(failure);
                }
            }
        }
        if opts.requests.is_some_and(|n| outcome.requests >= n) {
            break;
        }
    }
    drop(build);
    drop(scratch);
    outcome.groups = crate::mismatch::replay_groups(&outcome.mismatches);
    Ok(outcome)
}

/// The shadow's own folder, removed when the shadow ends.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A request the original did not answer, so the build was not sent it either.
fn unsent() -> Problem {
    let mut problem = shape("original", At::new("no response"));
    problem.detail =
        "original (no response): the build was not sent this request, so its later answers can start from another state\n"
            .to_string();
    problem
}

fn mismatch(req: &Req, problems: Vec<Problem>) -> Failure {
    let path = hash(&req.path);
    Failure {
        case: format!("{} {path}", req.method),
        args: vec![req.method.clone(), path],
        problems,
    }
}

/// A header the kept inputs leave out: the host (the replay sets its own) and everything that
/// names who made the request. The inputs file is meant to be committed or handed to an agent.
fn is_credential(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    matches!(
        name.as_str(),
        "host" | "authorization" | "proxy-authorization" | "cookie" | "set-cookie"
    ) || [
        "token", "secret", "api-key", "apikey", "session", "csrf", "password",
    ]
    .iter()
    .any(|word| name.contains(word))
}

/// Appends the mismatch's shape to the log and, with `--keep`, the request to the inputs.
fn record(outcome: &ShadowOutcome, failure: &Failure, req: &Req) -> Result<()> {
    append(&outcome.log, &serde_json::to_string(failure)?)?;
    if let Some(inputs) = &outcome.inputs {
        let mut kept = req.clone();
        kept.headers.retain(|k, _| !is_credential(k));
        append(inputs, &serde_json::to_string(&kept)?)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn config(normalize: &[&str]) -> Config {
        serde_json::from_value(serde_json::json!({
            "schema": "rust-anything/app-cases@1",
            "name": "server",
            "run": ["node", "server.js"],
            "normalize": normalize,
        }))
        .unwrap()
    }

    fn resp(status: u16, headers: &[(&str, &str)], body: &str) -> Resp {
        Resp {
            status,
            headers: headers
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect::<BTreeMap<_, _>>(),
            body: body.as_bytes().to_vec(),
        }
    }

    fn fields(problems: &[Problem]) -> Vec<&str> {
        problems.iter().map(|p| p.field.as_str()).collect()
    }

    #[test]
    fn answers_compare_by_status_headers_and_body_as_shapes() {
        let norm = Normalizers::new(&config(&["timestamps"])).unwrap();
        let none = BTreeSet::new();
        let a = resp(
            200,
            &[
                ("content-type", "text/plain"),
                ("date", "x"),
                ("x-at", "2024-01-02T03:04:05Z"),
            ],
            "at 2024-01-02T03:04:05Z: secret\n",
        );
        let same = resp(
            200,
            &[
                ("content-type", "text/plain"),
                ("x-at", "2025-06-07T08:09:10Z"),
            ],
            "at 2025-06-07T08:09:10Z: secret\n",
        );
        assert!(compare(&norm, &none, &a, &same).is_empty());
        let other = resp(500, &[("x-at", "2025-06-07T08:09:10Z")], "at 2025: oops\n");
        let problems = compare(&norm, &none, &a, &other);
        assert_eq!(fields(&problems), ["status", "header content-type", "body"]);
        let text = format!("{problems:?}");
        assert!(!text.contains("secret") && !text.contains("oops"), "{text}");
        assert_eq!(problems[0].detail, "status (200→500)\n");
        assert_eq!(problems[1].detail, "header content-type (missing key)\n");
        assert_eq!(
            problems[2].detail,
            "body (text), line 1, column 4, char 3, length 16 expected, 14 got\n"
        );
    }

    #[test]
    fn json_body_mismatch_hashes_quoted_keys_in_path_detail_and_groups() {
        let norm = Normalizers::new(&config(&[])).unwrap();
        let none = BTreeSet::new();
        let original = resp(
            200,
            &[("content-type", "application/json")],
            r#"{"alice@example.com":{"plan":"pro"}}"#,
        );
        let build = resp(
            200,
            &[("content-type", "application/json")],
            r#"{"alice@example.com":{"plan":"free"}}"#,
        );
        let problems = compare(&norm, &none, &original, &build);
        assert_eq!(fields(&problems), ["body"]);
        let at = problems[0].at.as_ref().unwrap();
        let expected_path = format!(
            r##"$["#{}"].plan"##,
            crate::mismatch::hash(&serde_json::Value::String("alice@example.com".into()))
        );
        assert_eq!(at.path.as_deref(), Some(expected_path.as_str()));
        assert!(
            problems[0].detail.contains(&expected_path),
            "{}",
            problems[0].detail
        );
        assert!(!format!("{problems:?}").contains("alice"), "{problems:?}");

        let req = Req {
            method: "GET".to_string(),
            path: "/users".to_string(),
            headers: BTreeMap::new(),
            body: None,
            body_base64: None,
            body_file: None,
        };
        let groups = crate::mismatch::replay_groups(&[mismatch(&req, problems)]);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].path.as_deref(), Some(expected_path.as_str()));
        assert!(!format!("{groups:?}").contains("alice"), "{groups:?}");
    }

    #[test]
    fn a_header_the_original_varied_on_is_checked_for_presence_only() {
        let norm = Normalizers::new(&config(&[])).unwrap();
        let noisy: BTreeSet<String> = ["set-cookie".to_string()].into();
        let a = resp(200, &[("set-cookie", "id=1")], "");
        assert!(compare(&norm, &noisy, &a, &resp(200, &[("set-cookie", "id=2")], "")).is_empty());
        assert_eq!(
            fields(&compare(&norm, &noisy, &a, &resp(200, &[], ""))),
            ["header set-cookie"]
        );
    }

    #[test]
    fn the_build_gets_both_sinks_and_no_database_commands() {
        let saved = EffectsConfig::from_args(
            &["smtp-raw".into()],
            &["HOOK=http-url".into()],
            Some("reset"),
            Some("dump"),
        )
        .unwrap()
        .unwrap();
        let sinks = sinks_for(Some(&saved));
        assert!(sinks.http && sinks.smtp && !sinks.smtp_parts);
        assert_eq!(sinks.env["HOOK"], "http-url");
        assert!(sinks.db_reset.is_none() && sinks.db_dump.is_none());
        let fresh = sinks_for(None);
        assert!(fresh.http && fresh.smtp && fresh.smtp_parts);
    }

    #[test]
    fn kept_inputs_carry_no_credentials() {
        // `--keep` wrote every header but `host`, `Authorization` and cookies included, into a
        // file the workflow says to commit.
        let dir = crate::app::temp_dir("shadow-keep").unwrap();
        let inputs = dir.join(INPUTS_FILE);
        let headers: BTreeMap<String, String> = [
            ("Host", "example.test"),
            ("Authorization", "Bearer hunter2"),
            ("Cookie", "sid=abc"),
            ("X-Api-Key", "k-123"),
            ("x-csrf-token", "t"),
            ("Accept", "application/json"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
        let req = Req {
            method: "GET".to_string(),
            path: "/users".to_string(),
            headers,
            body: None,
            body_base64: None,
            body_file: None,
        };
        let outcome = ShadowOutcome {
            requests: 1,
            matched: 0,
            mismatches: Vec::new(),
            groups: Vec::new(),
            log: dir.join("log.jsonl"),
            inputs: Some(inputs.clone()),
        };
        record(&outcome, &mismatch(&req, Vec::new()), &req).unwrap();
        let written = std::fs::read_to_string(&inputs).unwrap();
        for secret in ["hunter2", "sid=abc", "k-123", "example.test"] {
            assert!(!written.contains(secret), "{secret} in {written}");
        }
        assert!(written.contains("application/json"), "{written}");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_missing_recording_names_the_repository_and_the_server_command() {
        let repo = crate::app::temp_dir("shadow-missing").unwrap();
        let name = repo.file_name().unwrap().to_string_lossy().into_owned();
        let err = shadow(&ShadowOptions {
            repo: &repo,
            build: "true",
            listen: None,
            upstream: None,
            requests: Some(1),
            timeout_secs: Some(1),
            keep: false,
            progress: None,
        })
        .err()
        .map(|e| format!("{e:#}"));
        let _ = std::fs::remove_dir_all(&repo);
        let err = err.expect("an empty folder has no recording");
        assert!(err.contains(&name), "{err}");
        assert!(err.contains("--http -- <command>"), "{err}");
    }

    #[test]
    fn a_build_that_does_not_start_leaves_no_scratch_folder() {
        let repo = crate::app::temp_dir("shadow-start").unwrap();
        let dir = crate::app::cases_dir(&repo);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join(crate::app::CONFIG_FILE),
            serde_json::json!({
                "schema": "rust-anything/app-cases@1",
                "name": "server",
                "run": ["node", "server.js"],
                "http": {},
            })
            .to_string(),
        )
        .unwrap();
        let scratch = |pid: u32| {
            let prefix = format!("rust-anything-app-shadow-{pid}-");
            std::fs::read_dir(std::env::temp_dir())
                .unwrap()
                .flatten()
                .filter(|e| e.file_name().to_string_lossy().starts_with(&prefix))
                .count()
        };
        let err = shadow(&ShadowOptions {
            repo: &repo,
            build: "sh -c 'exit 3'",
            listen: None,
            upstream: Some("127.0.0.1:1"),
            requests: Some(1),
            timeout_secs: Some(1),
            keep: false,
            progress: None,
        })
        .err()
        .map(|e| format!("{e:#}"));
        let left = scratch(std::process::id());
        let _ = std::fs::remove_dir_all(&repo);
        assert!(
            err.as_deref()
                .is_some_and(|e| e.contains("starting the build")),
            "{err:?}"
        );
        assert_eq!(left, 0, "the shadow's scratch folder was left behind");
    }

    #[test]
    fn a_mismatch_names_the_request_by_method_and_path_hash() {
        let req = Req {
            method: "GET".to_string(),
            path: "/users/alice".to_string(),
            headers: BTreeMap::new(),
            body: None,
            body_base64: None,
            body_file: None,
        };
        let failure = mismatch(&req, Vec::new());
        assert_eq!(failure.case, format!("GET {}", hash("/users/alice")));
        assert_eq!(failure.case.len(), "GET ".len() + 16);
        assert!(!format!("{failure:?}").contains("alice"));
        assert_ne!(hash("/users/alice"), hash("/users/bob"));
    }
}
