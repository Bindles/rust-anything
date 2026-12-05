# Tools

Generated from the MCP server's tool list by `tests/tools.rs`; do not edit by hand (`UPDATE_TOOLS_DOC=1 cargo test --test tools` rewrites it). Every tool is also a CLI command with the same options.

## Analyze repository

Tool `analyze` · CLI `rust-anything analyze`

Map a repository (TypeScript/JavaScript, Python, C, Go, Ruby, Java, Kotlin, PHP, C#, PowerShell or Swift): units, port order (waves), risks with file:line, bridge per unit, dependency-to-crate fit, and `start_here`: the best first ports.

Read-only.

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `root` | string | yes | Repository root. |
| `lang` | string |  | Source language; detected from the repository when omitted. |
| `whole_app` | boolean |  | Plan a whole-app port: entry points and shape (cli, server, library), every dependency imported or declared with its crate and fit, pieces in port order (units that import each other together), and numbered decisions with a recommended answer for the grilling round. |

## Scaffold unit crate

Tool `bridge` · CLI `rust-anything bridge`

Scaffold a Rust crate with stubs to port in src/port.rs. Generates napi-rs or wasm-bindgen bindings for TS/JS (with UTF-16 helpers for string offsets), PyO3 for Python, the C ABI for C, cgo for Go, a magnus extension for Ruby, JNI for Java and Kotlin, and a JSON dispatcher with wrappers for PHP, C#, PowerShell, and Swift. Never overwrites an existing folder. Read the repository's port rules (`rules`) before writing the port.

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `root` | string | yes | Repository root. |
| `unit` | string | yes | Unit id from analyze, or a source file inside a unit to bridge on its own. |
| `kind` | string |  | TS/JS units only; defaults to the plan's bridge. Other languages have their own bridge. |
| `out` | string |  | Crate folder; defaults to `<root>/rust/<name>`. |
| `name` | string |  | Crate name; defaults to `<unit>-rs`. |
| `force` | boolean |  | Bridge a unit the plan marks blocked or keep. |
| `keep` | string[] |  | Exports to keep in the source language: `name` or `name: reason`. |
| `batch` | string[] |  | Batch classes, `function:param`: the function runs over many `param` values kept in Rust, on all cores, in one call. A `<Function>Index` struct in port.rs replaces the default per-item loop. |
| `as_json` | string[] |  | TS/JS units: bridge type parameters the app only fills with data (`T` in `paginate<T>(items: T[])`) as JSON values instead of keeping the export in TS. |
| `allocator` | string |  | Global allocator for crates with batches. mimalloc (default) is C and leaves wasm alone; rusty_alloc is pure Rust (no C compiler) and also serves wasm. |
| `end_state` | string |  | What the bindings are for once the port is done; ask the user before bridging. replace: the original is deleted after cut-over. bindings: callers keep importing it for good, so the bindings are public API. scaffold: the bindings are deleted at cut-over. |

## Regenerate bindings

Tool `refresh` · CLI `rust-anything refresh`

Regenerate a crate's bindings and its language wrapper (the JS loader, the Python package or the generated wrapper file) from the signatures in src/port.rs, after changing them, adding any new batch classes. Never touches port.rs.

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `crate` | string | yes | Folder of the generated crate (holds rust-anything.json). |
| `batch` | string[] |  | Batch classes to add, `function:param`: the function runs over many `param` values kept in Rust, on all cores, in one call. A `<Function>Index` struct in port.rs replaces the default per-item loop. |

## Record original behavior

Tool `record` · CLI `rust-anything record`

Run the original functions on generated edge-case inputs (non-ASCII, emoji, -0, NaN, ...) plus optional extra inputs, and save the results as cases.jsonl: the behavior the port must match.

Runs the original's code or commands.

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `crate` | string | yes | Folder of the generated crate (holds rust-anything.json). |
| `count` | integer |  | Generated cases per function (default 200). |
| `inputs` | string |  | JSONL file of extra cases: {"fn": name, "args": [...]}, plus "kwargs": {...} for Python and Ruby arguments passed by keyword. |
| `module` | string |  | JS only: import the original from this JS module instead of the TS source. |
| `resolve_from` | string |  | Resolve npm packages from this folder's node_modules. |
| `float_tolerance` | number |  | Numeric code: floats match when they differ by at most this times the larger magnitude (absolute below 1), e.g. 1e-9. Saved with the crate for diff and gate; 0 removes it. Above 1e-6 needs allow_large_tolerance: it forgives differences that are not rounding. |
| `allow_large_tolerance` | boolean |  | Allow a float_tolerance above 1e-6. |
| `ignore_key_order` | boolean |  | Compare objects regardless of key order, now and in every later diff, gate, enable and report; false saves the opposite. |
| `messages` | boolean |  | Compare error messages as well as error classes, now and in every later diff and gate. Off by default: a thrown error matches on its class only. false saves the opposite. |
| `node_args` | string[] |  | Extra arguments for node, e.g. ["--import=tsx"]. |
| `test_command` | string[] |  | TS/JS or Python: also record every call the original's own test suite makes to the unit's functions, e.g. ["npx", "jest"] or ["pytest"]. Runs in the original's folder. |
| `profile` | string |  | Record on this machine (default) or on a connected Android device (JVM crates). |
| `device` | string |  | Android device serial; picked automatically when only one is connected. |
| `pin_clock` | boolean |  | TS/JS (napi) and Python: true pins the clock and random numbers while recording and diffing (`Date.now()`, `new Date()`, `Math.random`; `time.time`, `datetime.now`, `random`) to the values in pinned.json, and writes src/port/pinned.rs for the port to read them (`mod pinned;` in port.rs). Kept for later runs; false stops pinning. |
| `sandbox` | boolean |  | Run the original with no network, its repository read-only and a CPU limit and, on Linux only, a memory limit: bubblewrap on Linux, sandbox-exec on macOS. Fails when the tool is missing rather than recording unsandboxed. Not with test_command or profile android. |
| `allow_dropped` | integer |  | Let record leave out up to this many generated inputs it could not record (the original's result could not be encoded, or it ended the run). Default 0: record fails and keeps the old recording. gate then needs accept_dropped for the ones left out. |

## Build crate

Tool `build` · CLI `rust-anything build`

Build the crate: the napi-rs .node, wasm-bindgen output, Python extension or shared library. With `profile: "android"`, build the JNI library for Android ABIs into `jniLibs/` (needs the NDK and the Rust Android targets; returned as {ndk, api, libraries} instead of {artifact}).

Runs the original's code or commands.

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `crate` | string | yes | Folder of the generated crate (holds rust-anything.json). |
| `profile` | string |  | Build for this machine (default) or for Android. |
| `abi` | string[] |  | Android ABIs; defaults to arm64-v8a, armeabi-v7a and x86_64. |
| `api` | integer |  | Android API level (at least 26; default 26). |
| `ndk` | string |  | Android NDK root; found from ANDROID_NDK_HOME or the SDK when omitted. |
| `jni_libs` | string |  | Where to install the Android libraries; defaults to `<crate>/jniLibs`. |

## Diff port against recording

Tool `diff` · CLI `rust-anything diff`

Replay cases.jsonl against the built Rust module and list mismatches. `comparison` says what was loosened (float tolerance, key order, known differences) and `recording` whether the recording can be trusted (changed original, edited cases, no fingerprint, dropped cases); a failed verdict sets isError and `verdict: "fail"`. With `profile: "android"`, replay on the device against the .so built for its ABI.

Runs the original's code or commands.

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `crate` | string | yes | Folder of the generated crate (holds rust-anything.json). |
| `profile` | string |  | Diff on this machine (default) or on a connected Android device (JVM crates). |
| `device` | string |  | Android device serial; picked automatically when only one is connected. |
| `jni_libs` | string |  | Android libraries folder to diff; defaults to `<crate>/jniLibs`. |
| `ignore_key_order` | boolean |  | Compare objects regardless of key order. |
| `module` | string |  | Test this JS module instead of the crate's `index.cjs`. |
| `node_args` | string[] |  | Extra arguments for node, e.g. ["--import=tsx"]. |
| `float_tolerance` | number |  | Floats match within this tolerance for this run (the one saved by record otherwise). Above 1e-6 needs allow_large_tolerance. |
| `allow_large_tolerance` | boolean |  | Allow a float_tolerance above 1e-6. |
| `redact` | boolean |  | Mismatches as shapes only: where they differ, types, lengths and hashes, never values or arguments; safe to paste into an issue or hand to another agent. |

## Profile workload

Tool `profile` · CLI `rust-anything profile`

Run a real workload (a command: node or python3 script, `go test -bench`, java, ruby) under the language's profiler and rank the repository's hot functions by inclusive time, with their callers, call counts and advice: what to port together, and which loops to batch (`bridge` with `batch`). Profile before porting: leaf functions called one at a time are slower in Rust.

Runs the original's code or commands.

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `root` | string | yes | Repository root. |
| `command` | string[] | yes | The workload, run in root: ["node", "bench.mjs"]. |
| `lang` | string |  | Detected from the repository when omitted. |

## Port the hot path end to end

Tool `go` · CLI `rust-anything go`

The hot-path loop in one call: profile the workload, pick the top portable function (the outermost loop; batched where profile says so), bridge it into `rust/<function>-rs`, record generated cases plus the calls the workload makes, write TASK.md, hand the port to `agent` (claude, codex, or a command reading the prompt on stdin), then build, diff and gate, and switch the unit on with `enable` only when every case matches, gate passes and `bench` shows it is not slower as its callers call it. Without `agent` it stops at `waiting_for_port`: port src/port.rs as TASK.md says and call go again; finished steps are kept. Returns the stage (waiting_for_port, thin, mismatch, gate_failed, slower, on, passed), where `thin` means too few recorded cases to trust a port against and cases accepted through known-diffs.jsonl stop it at gate_failed;, the speedup, the pick, the steps and what to do next. TASK.md includes the repository's port rules (`rules`).

May overwrite files, runs the original's code or commands.

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `root` | string | yes | Repository root. |
| `command` | string[] | yes | The workload, run in root: ["python3", "app.py"]. |
| `agent` | string |  | claude, codex, or a command that reads a prompt on stdin. Omit to port it yourself. |
| `function` | string |  | Port this hot function instead of the profile's pick. |
| `lang` | string |  | Detected from the repository when omitted. |
| `count` | integer |  | Generated cases per function (default 200); fewer come out for untyped parameters, and the outcome says how many were generated and how many captured. |
| `rounds` | integer |  | Agent turns: the port, then one per failing diff or gate (default 3). |
| `min_cases` | integer |  | Recorded cases that did not throw in the original, at least, before the port goes to the agent or is switched on (default 20); the stage is `thin` below it. |

## Switch a unit on

Tool `enable` · CLI `rust-anything enable`

Switch a ported TS/JS, Python or PowerShell unit on: one marked block in each original source file rebinds the unit's functions to the built Rust module, for every caller, with no import changed. `RUST_ANYTHING_MODE=old` or `RUST_ANYTHING_UNIT_<NAME>=original` runs the original for one run. Refuses while recorded cases differ unless `force`, `partial`, or `only` names functions that match, and, as `gate` does, while the recording is stale, edited, empty or missing cases for an export, or the port runs the original or holds recorded values; `force` goes past those too and says so in the result `notes` and the audit log.

May overwrite files.

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `crate` | string | yes | Folder of the generated crate (holds rust-anything.json). |
| `only` | string[] |  | Switch on only these exported functions. |
| `partial` | boolean |  | Switch on only the functions whose recorded cases all match; leave the rest in the original. |
| `force` | boolean |  | Switch it on even when recorded cases differ. |

## Switch a unit off

Tool `disable` · CLI `rust-anything disable`

Switch a unit off: removes exactly the lines enable added, leaving the source files byte for byte as they were.

May overwrite files.

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `crate` | string | yes | Folder of the generated crate (holds rust-anything.json). |

## Write a report card

Tool `report` · CLI `rust-anything report`

Write `<crate>/report/REPORT.md` and `card.svg` for a pull request or README: the unit, recorded cases matched (diff), speedup call included (bench), fallback rate, on or off, and the machine with its core count. Builds first; every number comes from this run.

Runs the original's code or commands.

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `crate` | string | yes | Folder of the generated crate (holds rust-anything.json). |
| `out` | string |  | Output folder; defaults to `<crate>/report`. |
| `min_ms` | integer |  | Minimum measured time per function and side, in milliseconds (default 200). |
| `node_args` | string[] |  | Extra arguments for node, e.g. ["--import=tsx"]. |
| `resolve_from` | string |  | Resolve npm packages the original imports from this folder's node_modules. |

## Benchmark port

Tool `bench` · CLI `rust-anything bench`

Time the recorded cases on the original and on the built Rust module, bridge included; speedup below 1 means the port is slower as its callers call it. Returns the rows and a verdict with advice: ship, keep the slower functions, or port a bigger unit.

Runs the original's code or commands.

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `crate` | string | yes | Folder of the generated crate (holds rust-anything.json). |
| `resolve_from` | string |  | Resolve npm packages the original imports from this folder's node_modules. |
| `min_ms` | integer |  | Minimum measured time per function and side, in milliseconds (default 200). |
| `node_args` | string[] |  | Extra arguments for node, e.g. ["--import=tsx"]. |

## Fuzz port against original

Tool `fuzz` · CLI `rust-anything fuzz`

Live differential test: generate fresh inputs from a new seed (the record generator, without the cases already recorded), run them through the original and the built port, and report mismatches the recording missed. Returns the seed to replay, counts and the first mismatches; `keep` appends mismatching (or all) fresh cases to cases.jsonl so the next diff and gate check them. Works wherever record and diff do on this machine (TS/JS, Python, C, Go, Ruby, Java, Kotlin, PHP, C#, PowerShell, Swift).

Runs the original's code or commands.

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `crate` | string | yes | Folder of the generated crate (holds rust-anything.json). |
| `cases` | integer |  | Fresh cases per function (and scenarios per class) in each round (default 200). |
| `seed` | integer |  | Seed of the first round; random when omitted (returned as `seed`). Later rounds count up from it. |
| `time` | number |  | Keep running new rounds until this many seconds have passed; one round when omitted. |
| `keep` | string |  | Append the mismatching fresh cases, or all of them, to cases.jsonl. |
| `resolve_from` | string |  | Resolve npm packages the original imports from this folder's node_modules. |
| `sandbox` | boolean |  | Run the original in every round as record's sandbox does: no network, its repository read-only and a CPU limit and, on Linux only, a memory limit. Fails when bubblewrap (Linux) or sandbox-exec (macOS) is missing rather than fuzzing unsandboxed. |
| `generator` | string |  | Command that prints each round's inputs in record's --inputs format ({"fn": .., "args": [..]}, kwargs and class lines), in place of the built-in generator; it runs with RUST_ANYTHING_SEED and RUST_ANYTHING_CASES set, so a seed replays it. A non-zero exit or a bad line fails the run. |
| `node_args` | string[] |  | Extra arguments for node, e.g. ["--import=tsx"]. |

## Generate shadow module

Tool `shadow` · CLI `rust-anything shadow`

Generate a drop-in shadow (a TS or Python module, Go package, Ruby file, Java classes or C file) that runs the original and the Rust port side by side and reports mismatches. TS, Python, Go and Ruby read RUST_ANYTHING_MODE=old|shadow|new at runtime; Java and Kotlin read the JVM property -Drust-anything.mode=old|shadow|new; a C shadow has no switch and always returns the original's result. RUST_ANYTHING_UNIT_<NAME>=original sends one unit to the original, in every shadow but C.

Runs the original's code or commands.

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `crate` | string | yes | Folder of the generated crate (holds rust-anything.json). |
| `out` | string |  | Where to write the module; defaults per target: `<crate>/shadow/` (TS, Python, C), `<crate>/ruby/` (Ruby), `<crate>/go/shadow/` (Go), `<crate>/java/` (Java, Kotlin). |

## Map the port

Tool `map` · CLI `rust-anything map`

Port map of a repository: each unit of the original with the crate that ports it, its functions in Rust and kept in the original, its cases and last diff, the whole app's glue (Rust only, or still handing cases to the original), the units not ported yet in the order analyze suggests, every port whose original changed since it was recorded (`changed_upstream`: re-record it and diff), and each port's last switch from the audit log (`last_change`). Read-only; the CLI's `map --write` saves it as rust/PORT_MAP.md.

Read-only.

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `repo` | string | yes | Repository root. |
| `crates` | string[] |  | Folders with crates kept outside the repository. |

## Read the audit log

Tool `log` · CLI `rust-anything log`

The audit log of a repository (rust/audit.jsonl, append-only, committed with the port): every enable, disable, app_wire and app_lift, and each gate result, oldest first. Each entry has the UTC time, the command, the unit and crate, what changed (functions switched on or off, `forced: true` when switched on without matching cases, routes wired, units lifted), gate pass or fail with check and case counts, the rust-anything version and the repository's git commit. Read it to see what changed what runs in production, and when; it holds no user names or emails.

Read-only.

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `repo` | string | yes | Repository root, or a crate folder made by `bridge`. |

## Port rules

Tool `rules` · CLI `rust-anything rules`

Show the port rules every agent prompt includes (rust/RULES.md, committed with the port), or add one: behavior the port must keep exactly, learned from a correction. Read them before porting; when the user corrects how the port behaves, add the correction as a rule so every later unit and agent keeps it. An exact duplicate is skipped.

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `root` | string | yes | Repository root, or a crate folder made by `bridge`. |
| `add` | string[] |  | Rules to append. |

## Lay out packages

Tool `package` · CLI `rust-anything package`

Lay out installable packages for a gated port; writes files only, never builds other platforms or publishes. PyO3: a maturin project (abi3 wheel importable under the original module's name). CLI front door (`rust/app` of a Node CLI): a main npm package whose command runs `<name>-<platform>`'s front door binary, with the original pinned to its exact version as a dependency for every case the port hands back. napi: a main npm package whose loader picks `<name>-<platform>` from optionalDependencies and falls back to the original JS, one package per platform (this machine's binary copied in when built). wasm: one npm package with the built pkg/. PyO3 and napi also get a GitHub Actions workflow building macOS (arm64, x86_64), Linux (x86_64, aarch64) and Windows.

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `crate` | string | yes | Folder of the generated crate (holds rust-anything.json). |
| `name` | string |  | Package name on npm or PyPI; defaults to the crate name. |
| `version` | string |  | Package version; defaults to the original package's. |
| `out` | string |  | Output folder; defaults to `<crate>/package`. |
| `fallback` | string |  | napi: module to load where no binary fits; defaults to the original file when it is plain JS that imports nothing. |
| `bin` | string[] |  | CLI front door: the commands the package installs; defaults to the package name without its scope. |
| `original` | string |  | CLI front door: the original npm package it falls back to, as `<name>@<version>`; defaults to the one in the repository's node_modules. |
| `dry_run` | boolean |  | List the files, write nothing. |

## Check definition of done

Tool `gate` · CLI `rust-anything gate`

Definition of done: fmt, clippy -D warnings, cargo test, unsafe with SAFETY comments only, no unimplemented functions, build, API present, recorded behavior matches, held-out inputs (fresh ones from a new seed and recorded ones with one change) match the original (TypeScript/JavaScript napi and Python PyO3 ports; other languages skip the check with a note, and `held_out_cases: 0` turns it off), no recorded values hard-coded in the port, the port neither runs the original, starts any other program nor reads the recording, no tests or assertions removed since the last passing gate, and a recording that is the one `record` wrote (fingerprint present, original unchanged, no case edited, removed, dropped or missing for an export). `comparison` and `notes` say what the verdict leaned on (float tolerance, key order, known differences, accept_* flags, escape-hatch comments). A failed gate sets isError and `verdict: "fail"`.

Runs the original's code or commands.

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `crate` | string | yes | Folder of the generated crate (holds rust-anything.json). |
| `node_args` | string[] |  | Extra arguments for node, e.g. ["--import=tsx"]. |
| `accept_known_diffs` | integer |  | Number of entries added to known-diffs.jsonl since the last passing gate, or, when the entries accept more than a tenth of the cases, the number of cases they accept. Without it, those fail the gate. |
| `accept_smaller_recording` | boolean |  | The recording has fewer cases than at the last passing gate, and that is meant. |
| `accept_dropped` | integer |  | record could not record this many generated cases and you have looked at them. |
| `held_out_cases` | integer |  | Fresh inputs per function (and as many perturbed recorded ones) the held-out check runs after behavior passes (default 50); 0 turns it off. |
| `held_out_seed` | integer |  | Draw the held-out inputs from this seed to replay a failing run (the failure prints it); the clock otherwise, on every run. |

## Check that diff and gate catch planted bugs

Tool `selftest` · CLI `rust-anything selftest`

Check the checking: bridge and record a tiny built-in original in a scratch folder (TS/JS and Python, each when node or python is on PATH; other languages are listed as `not_run`), then plant deliberately wrong ports and tamper with the recording, and require `diff` or `gate` to refuse each one: a no-op port, an always-throws port, the wrong error type, a hard-coded table of the recorded results (also with every line marked `// recorded-literal:`), a port that exits the process, shells out to the original, includes cases.jsonl or prints extra output, a port that differs only outside the recording, deleted recorded-from.json or cases (also under a `legacy_recording` mark), added known-diffs entries and a raised float tolerance; one correct port must pass. Returns one row per planted bug (`caught`, `not-caught`, `known-gap`, `passed`, `failed` or `unexpected`, with the check that refused it) and `passed`; a documented known gap is reported but only fails the run with `strict`. Takes minutes: it builds real ports.

Runs the original's code or commands.

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `lang` | string[] |  | Languages to test (`ts`, `python`); every supported one whose toolchain is on PATH when omitted. |
| `keep` | boolean |  | Leave the scratch folder in place and return where it is. |
| `strict` | boolean |  | Fail on a documented known gap too, not only on a bug that should have been caught. |
| `only` | string[] |  | Run only the planted bugs with these ids (`hard-coded-table`, `delete-cases`, ...); all of them when omitted. |

## Record whole app

Tool `app_record` · CLI `rust-anything app record`

Record a whole CLI or server's behavior (with optional HTTP, SMTP and database effects): run the original on its own documented examples, an inputs file and semantic traps (non-ASCII and emoji, negative division, overflow, float extremes, map order), twice each. What differs between runs is reported by kind in `noise`: values (now [..] wildcards), order (lines compared in any order) and lines (a ... that matches anything): show every one to the user. Cases are trycmd files in `<repo>/rust/app-cases/` for CLIs (argv, stdin, env, files in; stdout, stderr, exit code, files out) or HTTP cases in `<repo>/rust/app-cases/http/`, with recorded effects alongside.

Runs the original's code or commands.

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `repo` | string | yes | Repository root. |
| `run` | string[] |  | Command that runs the original, paths relative to repo: ["python3", "cli.py"]. Optional after the first record. |
| `inputs` | string |  | JSONL of extra cases: {"name", "args": [...], "stdin", "env": {...}, "files": {path: text}, "remove": [paths]}; `remove` deletes paths from the `fresh` copy before the case runs. |
| `normalize` | string[] |  | Normalizers: timestamps, uuids, key-order, or name=regex. |
| `name` | string |  | Name the app is invoked by in its docs. |
| `timeout` | integer |  | Seconds before a run is killed. Saved with the cases and used by replay; a later record keeps the saved one (30 seconds unless it was changed). |
| `traps` | boolean |  | Add semantic-trap cases (default true). |
| `http` | boolean |  | The app is a server: `run` starts it (it takes its port from PORT or {port}); cases are requests from curl lines in its docs, `inputs` ({"name", "method", "path", "headers", "body" \| "body_base64" \| "body_file"}) and traps. Pass `false` to drop a saved server recording and record as a CLI again. |
| `port` | integer |  | A port the server always listens on (implies http); 0 removes a saved fixed port. |
| `effects` | string[] |  | Record what leaves the process: "http" (a local sink set as HTTP_PROXY, http_proxy and RUST_ANYTHING_HTTP_SINK), "smtp" (a local mail server, SMTP_HOST and SMTP_PORT, recording decoded headers and MIME parts) and "smtp-raw" (raw MIME DATA). Each case stores what reached them, in order, and replay compares it. |
| `effect_env` | string[] |  | Point the app's own settings at a sink: VAR=http-url, VAR=smtp-host, VAR=smtp-port or VAR=smtp-url. |
| `effect_response` | string[] |  | Canned responses for the HTTP effect sink: "METHOD /path=STATUS [BODY\|@FILE]" (e.g. "POST /v1/charges=201 @fixtures/charge.json", "POST /hooks/*=500"). Matched in order with `*` wildcards, falling back to `200 {}`. Enables the outbound HTTP effect (`effects: ["http"]`, not server mode); saved for replay. |
| `db_reset` | string |  | Shell command that resets the database before each case (each start for servers), run in the folder the case runs in; a script it names by a relative path with a script extension (.py, .sh, .js, .ts, .rb, .php, .pl, .ps1, .bat, .cmd, .sql and similar) is the repository's, while other relative paths, extensionless scripts included, are the case folder's. Cases then run one at a time. |
| `db_dump` | string |  | Shell command that prints the database's state (e.g. `sqlite3 app.db .dump`), run after each case or request in the folder the case runs in, and recorded with the effects. |
| `args` | string[] |  | Servers: arguments every start gets after its command, the original's and every build's (["db.json"]). Non-empty implies http; saved. Pass `[]` to clear saved args. |
| `fresh` | string[] |  | Repository files or folders the app reads or writes (a project tree, a database file), snapshotted and copied into a fresh working directory before every case (CLIs) or start (servers); a CLI's removed files are compared too. Saved. Pass `[]` to clear saved paths. |
| `pace` | integer |  | Servers: milliseconds to wait after each response, for work the server does after answering (a file watcher). Implies http; saved and used by replay; 0 removes it. |
| `ready_timeout` | integer |  | Servers: seconds to wait for the port before giving up (default 60). Implies http; saved with the cases and used by replay and the front door; 0 restores the default. |
| `ready` | string |  | Servers: a request that says the app is ready once it answers 2xx, e.g. "GET /health", for a framework that opens its port before its routes work. Implies http; saved with the cases and used by replay and the front door. |
| `float_tolerance` | number |  | Numeric output: numbers match when they differ by at most this times the larger magnitude (absolute below 1), e.g. 1e-9. Saved with the cases; 0 removes it. Above 1e-6 needs allow_large_tolerance: it forgives differences that are not rounding. |
| `allow_large_tolerance` | boolean |  | Allow a float_tolerance above 1e-6. |
| `float_file` | string[] |  | Written files of raw floats, compared value by value within float_tolerance: `PATH=f32le` or `PATH=f64le`. Saved with the cases. |
| `sandbox` | boolean |  | Run the original with no network, the repository read-only and a CPU limit and, on Linux only, a memory limit: bubblewrap on Linux, sandbox-exec on macOS. Fails when the tool is missing rather than recording unsandboxed. On macOS loopback stays open for http and effects; on Linux they do not combine with it. |

## Replay app cases

Tool `app_replay` · CLI `rust-anything app replay`

Replay `<repo>/rust/app-cases/` against a build (the original, the front door, the final Rust binary): passed/total, fallback rate when the build reports it, and a report with a diff per failing case (rust/app-cases/replay-report.md).

Runs the original's code or commands.

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `repo` | string | yes | Repository root. |
| `build` | string |  | Command line of the build to test; the original when omitted. |
| `port` | integer |  | Servers: the port the build always listens on; otherwise it gets a free one through PORT and {port}. |
| `timeout` | integer |  | Seconds before a run is killed (default: the one saved by `app record`, 30 seconds unless it was changed). |
| `case` | string |  | Replay only this case, by the name the report gives it (a library: only this unit): the fast loop for fixing one mismatch. |
| `redact` | boolean |  | Write the report and return mismatches as shapes only (no outputs, arguments or request paths). |

## Scaffold Rust front door

Tool `app_front_door` · CLI `rust-anything app front-door`

Scaffold `<repo>/rust/app`, the Rust entry point for a CLI, server or library (wiring recorded effects too): for a CLI, a clap parser for the recorded commands and flags, every command running the original with the same argv, stdin and env (each fallback counted); for a server, an axum app that starts the original on a port of its own and proxies every route no unit answers; for a library, a Rust crate re-exporting each wired unit's port. Builds it and replays the cases: 100% passed at 100% fallback. Needs app_record first; never overwrites rust/app.

Runs the original's code or commands.

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `repo` | string | yes | Repository root. |
| `check` | boolean |  | Build and replay (default true). |
| `library` | boolean |  | Treat the repository as a library even if it has a main: the front door is a Rust crate with the public API, re-exporting each wired unit's port. Found by default when there is no main and no server. |
| `commands` | string[] |  | Explicit CLI subcommands (skips command inference from recorded cases). |

## Wire unit into app

Tool `app_wire` · CLI `rust-anything app wire`

After a unit passes gate, hand its commands to its port.rs: adds the unit crate to rust/app as a library, writes a glue stub (`src/units/<unit>.rs`, yours to write: parse args, call `<crate>::port`, print what the original prints), regenerates the routing with a kill switch `RUST_ANYTHING_UNIT_<NAME>=original`, then builds and replays. Run it again after writing the glue: 100% passed and a lower fallback rate.

Runs the original's code or commands.

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `repo` | string | yes | Repository root. |
| `unit` | string | yes | Unit crate folder, its name under rust/, or the unit id it was bridged from. |
| `commands` | string[] |  | Commands the unit answers; kept from the last wire when omitted. |
| `routes` | string[] |  | Servers: routes the unit answers, axum syntax: "GET /users/{id}", "/path" for any method, "*" for everything else; kept from the last wire when omitted. |
| `skip_gate` | boolean |  | Do not run gate on the unit first. |
| `check` | boolean |  | Build and replay (default true). |

## List what the original offers

Tool `obligations` · CLI `rust-anything obligations`

List what the original offers, read from its source: exports, commands, flags, routes, environment variables and the places where it fails on purpose (schema rust-anything/obligations@1); with `evidence`, the recorded cases linked to each obligation and the ones no case exercises, each with a candidate input (rust-anything/evidence@1). Read-only: nothing is written and nothing runs. Do not conclude that the original is listed in full: only exports can be `complete`; commands, flags, routes and environment variables are what the detectors recognised, and only a person can attest them. Do not conclude that a listed obligation is ported, or that one with a case is right: the list says what to exercise, not that it was. Waiving, attesting and binding cases to an obligation by hand (rust/obligations-bindings.toml) are decisions for the user, never yours.

Read-only.

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `repo` | string | yes | Repository root. |
| `lang` | string |  | Source language; detected from the repository when omitted. |
| `evidence` | boolean |  | Return the evidence (rust-anything/evidence@1) instead of the ledger. |

## Check what blocks the lift

Tool `obligations_check` · CLI `rust-anything obligations`

Say what blocks app_lift in a repository: obligations no recorded case exercises, families that are not complete and that nobody attested, expected-output files with a `...` line, and fallbacks no case or registry entry explains. Returns the standing (rust-anything/standing@1) plus `clear`, `lift_blockers` (one sentence per group, with the command that unblocks it) and `closed_by_binding`: the obligations a person closed by hand in rust/obligations-bindings.toml, with no ADR and whatever case they named (report them next to `waived` and `attested`). An open registry is the normal answer, not an error; a decisions or bindings file that cannot be read is an error. Read-only. `clear: true` means no listed blocker is left, not that the original was listed in full (an attestation is a person's word) nor that the port is right. Waiving an obligation, attesting a family and binding cases to an obligation by hand are decisions for a person, so there is no tool for them: ask the user, and never run `rust-anything obligations waive` or `attest`, or write a binding, on your own to make this clear.

Read-only.

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `repo` | string | yes | Repository root. |

## Sort the front door's fallbacks

Tool `obligations_fallbacks` · CLI `rust-anything obligations fallbacks`

Read the fallback journals a generated front door wrote (set RUST_ANYTHING_FALLBACK_JOURNAL to a file when running it) and sort each distinct command line or request: refused by the original, already recorded, explained by the registry, or outside the registry (rust-anything/fallbacks@1). With `write`, the entries outside the registry are stored in rust/obligations-fallbacks.jsonl, where app_lift stops on them until a case is recorded; that file holds command lines as typed, so the user should review it before committing. With `inputs`, a new file of app_record `inputs` lines is created (never overwritten), wherever the caller names it, outside the repository included, as the CLI does. Without `write` and `inputs` the tool only reads. A journal with a bad line is refused whole. Do not conclude from an empty report that nothing is missing: a journal holds only what the runs it came from did, and a stdin or a body is never in it.

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `repo` | string | yes | Repository root. |
| `journals` | string[] | yes | Journal files (JSON lines), as the CLI takes them: absolute, or relative to the server's working directory. |
| `write` | boolean |  | Store the entries outside the registry in rust/obligations-fallbacks.jsonl. |
| `inputs` | string |  | File to create with the `app_record` inputs lines for the entries outside the registry and the ones a case would cover: absolute, or relative to the server's working directory; the folder must exist and the file must not. |

## Lift to pure Rust app

Tool `app_lift` · CLI `rust-anything app lift`

Make rust/app a pure Rust app. Refuses (and lists the blockers it found) unless replay passes with fallback rate 0, every unit passes gate and the obligations are settled: a refusal that includes the obligations is an error with code `obligations_open`, and `obligations_check` says what to do about each one. A failure before the checks (no front door, crate not found, a gate error) is a plain `failed` error that says nothing of the obligations: call `obligations_check` to see them. Then, on a copy first: removes the fallback and kill switches, turns each unit into a plain library (no cdylib, bindings or generated wrappers), adds a trycmd test running rust/app-cases on cargo test, checks fmt/clippy/tests, DECISIONS.md targets and assets, and replays the pure binary. Never touches the original.

May overwrite files, runs the original's code or commands.

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `repo` | string | yes | Repository root. |

## Check app drift

Tool `app_drift` · CLI `rust-anything app drift`

Check that the recording still describes the original and the port still matches: replays the original against rust/app-cases (cases it no longer matches changed upstream, listed in `changed`; cases whose recording was edited, skipped or removed are listed apart in `recording`), lists examples in its docs that no case records (`new`), and replays the build (`failing`, each with a verdict: "original changed, port still old" or "port regression"). Writes rust/app-cases/drift-report.md and leaves replay-report.md as it was. For CLIs and servers; for units, `map` lists every port whose original changed (`changed_upstream`).

Runs the original's code or commands.

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `repo` | string | yes | Repository root. |
| `build` | string |  | Build to check; defaults to rust/app, built with cargo, when it exists. |
| `timeout` | integer |  | Seconds before a run is killed (default: the one saved by `app record`, 30 seconds unless it was changed). |

## Start a new app

Tool `new` · CLI `rust-anything new`

Start a new app in Rust, spec first: makes a binary crate in an empty or missing folder with spec/SPEC.md (what it does, out of scope, open questions), spec/RULES.md, spec/cases/ (trycmd cases: <name>.toml with args, stdin and exit code, <name>.stdout and <name>.stderr beside it; `hello` is an example to replace) and a main that fails every case until the app is written. Write SPEC.md and the cases with the user, then ask the user to approve them in a terminal with `rust-anything spec approve <dir>`: there is no tool for that step.

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `dir` | string | yes | Folder for the app: empty or not there yet. |
| `name` | string |  | Package and binary name; defaults to the folder's name. |

## Check app against spec

Tool `spec_check` · CLI `rust-anything spec check`

The verdict for an app made by `new`: builds it, runs every case in spec/cases against the binary, runs fmt, clippy -D warnings, cargo test, the unsafe audit and a todo!/unimplemented! scan, and says whether it is done (`done`): every case approved by the user and passing, none changed or removed since its approval, no open question (`- [ ]`) in spec/SPEC.md. Otherwise `next` names the step. A failing approved case means the code is wrong: never edit an approved case to make it pass. `trend.stalled` means the last changes to src/ gained nothing: stop and ask the user.

Runs the original's code or commands.

| Parameter | Type | Required | Description |
| --- | --- | --- | --- |
| `dir` | string | yes | The app's folder. |
| `case` | string |  | Run only this case. |
