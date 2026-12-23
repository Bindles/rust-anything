# How it works

How rust-anything checks a port, what its commands decide, and where its limits are. Back to the [README](../README.md).

## How it works

```
profile ──> analyze ──> bridge ──> record ──> port.rs ──> diff ──> bench ──> shadow ──> gate
 where the    what to     the Rust   what the    you or      every     faster?    both side   done means
 time goes    port first  crate and  original    your agent  recorded  the        by side in  this passes
                          wrapper    does        write it    case      verdict    production
```

`record` runs the original on edge cases and your own inputs and saves what each call
returns or throws. `diff` compares the Rust port against that recording. Before switching
callers, read the `gate` report for [exceptions and skipped cases](#what-loosens-a-verdict).
The [two-input walkthrough](examples/first-port.md) shows how to fix a mismatch and
check the same inputs again. Callers keep the original API throughout.

`diff` gives the driver its own copy of the recording: on standard input for
TypeScript/JavaScript and Python, read before the port is loaded, and as a private file for
the other languages. Restoring a temporary edit
to the original file cannot change the expected result in that copy. Functions need
an argument array, including `[]` for a call without arguments. Class scenarios
need constructor arguments and a method name and argument array for each call.

Before applying exceptions, `diff` checks that each mismatch names a recorded input.
If the driver reports `f(1)` twice, the recording must contain two calls to `f(1)`.
A call to `f(2)` cannot account for the second failure. An absent export still fails
even if the input appears in either exception file. Each custom batch report must
identify the expected function and index and account for all their recorded cases.

The stall warning compares edits to `src/port.rs` under the same conditions. A change
to the recording, comparison settings or allowed differences starts a new trend,
even when the case count stays the same. Editing only the reason for an exception
keeps the trend. The first run after upgrading starts a new trend if the old history
lacks the information needed to compare runs.

A whole app goes through the same loop unit by unit, inside a frame that checks the whole
program ([Port a whole app](whole-apps.md#port-a-whole-app)):

```
analyze --whole-app ──> app record ──> app front-door ──> per unit: the loop above, then app wire ──> app lift
 shape, every           what the app    Rust owns the       gate passes, so the unit answers in         pure Rust,
 dependency, the        does from the   entry point; the     Rust: replay 100%, fallback rate down      checked by
 decisions to make      outside         original answers                                                replay
```

## The loop

| Step | Command | What it does |
| --- | --- | --- |
| All in one | `rust-anything go --agent claude -- python3 app.py` | The hot-path loop end to end: profile, pick the outermost portable function (batched where `profile` says so), bridge it into `rust/<function>-rs`, record generated cases plus the calls the run makes, hand `src/port.rs` to the agent (`claude`, `codex`, or any command reading a prompt on stdin; without `--agent` it writes `TASK.md` and stops), then build, diff, gate and bench, and `enable` only when all pass and the port is not slower as its callers call it (otherwise it says where the speed is: the batch class to call from the loop, or the caller to port with it). Run it again after porting by hand: finished steps are kept |
| Where to look | `rust-anything projects ~/work` | Lists the projects in the folders given, three levels deep (`--depth`), without running or changing anything. A project is a folder with `.git` or a project file such as `package.json`; nothing inside it is listed apart, and links are not followed. Each row has the language, the unit counts of `analyze` (every unit, demos included), up to 10 commands found in its files and the next step. `--results FILE` adds an answer saved from `worth-it --json`: it counts while the fingerprint of the source files is the same |
| Is it worth it | `rust-anything worth-it <repo> -- python3 bench.py` | Runs the workload once and gives the [class](https://rustanything.ai/docs/concepts/worth-it#classes) of the run and of every function `go` would accept |
| 0. Profile | `rust-anything profile <repo> -- node bench.mjs` | Runs a real workload under the language's profiler (node, cProfile, `go test` pprof, JFR, a Ruby tracer): hot functions by inclusive time, their callers, and which loops to batch; flags code that is already compiled (numba, Cython, JAX), where Rust gains little, and time spent waiting (child processes, and in Python sleeps, sockets, locks, queues and thread joins), which porting does not shorten; it says how long the run was and warns when it is short, and a function under 5% of the run, or any function of a run under 100 ms, is not advised as "port it" |
| 1. Plan | `rust-anything analyze <repo>` | Units, port order, risks with `file:line`, bridge per unit, dependency-to-crate fit, best first ports with why each was picked, the public API; the published code by default, `--package`, `--include`, `--exclude` to choose; `--whole-app` adds entry points and shape, every dependency (imported or declared) with its crate, pieces (units that import each other move together) and numbered decisions with a recommended answer |
| 2. Bridge | `rust-anything bridge <repo> <unit>` | Crate with the bindings (`lib.rs`, plus the wrapper the source language loads) and stubs to port (`port.rs`); `--batch fn:param` adds a class that keeps many `param` values in Rust; `--as-json T` bridges a type parameter the app only fills with data as JSON values |
| 3. Record | `rust-anything record <crate>` | Runs the original on generated edge cases (non-ASCII, emoji, `-0`, `NaN`, ints where floats are expected, ...) and on every semantic trap in every parameter (string length and case, signed division, overflow edges, float printing, map and sort order), for TS/JS and Python also on inputs around the constants in the source ([what is drawn](inputs.md)) and on inputs found for conditions no other input reached ([how](inputs.md#inputs-for-conditions-no-input-reached)), names the conditions that stay unreached, and saves `cases.jsonl`; a string argument of an `--inputs` case that holds JSON, or base64 or base64url JSON, also gets cases with each inner value changed and encoded back the same way (dates in the shapes JS, Python and others parse, numbers, strings); `--from-tests -- npx jest` (or `-- pytest`) also records every call the original's own test suite makes; `--float-tolerance 1e-9` lets floats match within that share for numeric code; `--pin-clock` (TS/JS with napi, Python) sets `TZ=UTC` for the original and the port and fixes the clock and random numbers during record and diff (`Date.now()`, `new Date()`, `Math.random` in JS; `time.time()`, `time.time_ns()`, `datetime.now()`/`today()`, `datetime.utcnow()`, `date.today()` and `random` in Python), and `src/port/pinned.rs` gives the port the same ones (`pinned::now_ms()`, `pinned::now_secs()`, `pinned::random()` for `random.random()`, and `pinned::randbelow()`/`getrandbits()` for `randint`, `randrange`, `choice` and `shuffle`). For TS/JS, Python, Ruby, Go, Java, Kotlin, PHP and C# functions it also keeps what each call did besides returning: the arguments after it (`args_after`, only when they changed) and what it wrote to standard output (`stdout`), marked `"post": true` ([What a call is compared on](#what-a-call-is-compared-on)); a TS/JS or Python class is explored: every method is called in every state the class reaches, and each transition is recorded followed by the calls that tell the state it reaches from every other state (`--explore-states`, `--explore-depth`; [Every state of a class](#every-state-of-a-class)). It prints, per function, its cases, how many threw and its three most frequent errors, and warns about a function that threw on more than a third of its cases. `recorded-from.json` keeps the command line and the folder it ran from (`invocation`), the runtime (for TS/JS also V8, ICU, Unicode, tz and CLDR versions and the `Intl` locale), the time zone and the locale variables; `record --again <crate>` runs that command again; each case it did not generate keeps where it came from in a `from` field (the `--inputs` file and line, the test name and file:line for `--from-tests`, which also captures Ruby suites with `-- bundle exec rspec`, or the `fuzz` seed and round) |
| 3. Cases | `rust-anything cases <crate>` | What the recording holds: per function, its cases, how many threw and the errors thrown most; `--stats` adds the kinds of each argument and of the items of array arguments, the kinds of the results, the error classes and where each codec marker (`$utf16`, `$num`, ...) appears; it counts each function's cases by source (generated, inputs, tests, fuzz, shadow), and `--minimize` lists the cases that add nothing new (exact duplicates, and generated cases whose argument shapes and outcome another case has), which `--minimize --write` drops while keeping the recording trusted |
| 3. Explore | `rust-anything explore <crate>` | Lists every state a TS/JS or Python class of the unit reaches, each by its shortest call sequence with its fields, the transitions and new states each method has, the states where every call throws and the pairs of states no call tells apart; `--dot` writes the state graph for Graphviz to a new file, `--json` all of it. Changes nothing: `record` records the same exploration |
| 3. Build | `rust-anything build <crate>` | Builds the Rust side: `.node`, wasm package, Python extension or shared library |
| 3. Diff | `rust-anything diff <crate>` | Replays the recorded cases against Rust, called the way the original's callers call it; lists mismatches, each with where it first differs (`return`, `throw` or `call N`, the JSON path such as `$.items[2].name`, the kind of difference, and for text the character with a little context), and the distinct differences with how many cases each covers under a short stable id, so 40 failing cases from one bug read as one line; the saved `.rust-anything/last-diff.json` keeps the first 20 mismatches and up to 3 of every group, so a group with hundreds of cases is still inspectable; a thrown error matches on its class, and on its message too for a unit recorded with `record --messages`; for TS/JS, Python, Ruby, Go, Java, Kotlin, PHP and C# functions it also compares the arguments after the call and what it printed (the difference is located at `arguments after the call` or `stdout`); `--redact` prints all of it as shapes only (types, lengths and unsalted FNV-64 hashes, no values or arguments). That is not anonymisation: a hash of a short or guessable value (a small list, an id, a password) can be found by trying candidates, so read it before pasting it anywhere public. Mismatches are also grouped by likely cause (float rounding, int vs float, null vs undefined, whitespace, letter case, unicode, error class, error wording only, Go sentinel, Rust panic) with one example each, every mismatch shows where its case came from, and `--all` lists every mismatch instead of the first 20; cases listed in `known-failures.txt` count as known failures ([What gate refuses to count](#what-gate-refuses-to-count)) |
| 3. Fuzz | `rust-anything fuzz <crate>` | Fresh inputs from a new seed (`--seed`, `--cases`, `--time`) through the original and Rust, including recorded JSON and base64 JSON string arguments with random inner values; reports what the recording missed, and `--keep` adds those cases to it; each class's states are explored again with values drawn from the round's seed (`--explore-states`, `--explore-depth`); `--generator <command>` takes each round's inputs from your own program instead ([Fuzz with your own inputs](#fuzz-with-your-own-inputs)); `--journal <file>` replays the calls a shadow module journaled instead, runs each twice through the original, compares only those both runs agree on, and `--keep` appends the ones the port still gets wrong |
| 3. Bench | `rust-anything bench <crate>` | Times the recorded cases on the original and on Rust, bridge included |
| 3. Profile the port | `rust-anything profile --hotpath <crate>` | Replays the recorded cases through the port in Rust, without the bridge, with [hotpath](https://hotpath.rs) measuring every function of `port.rs` and `port/`: calls, average, p95 and inclusive total time, and the bytes each function allocates itself. It builds an instrumented copy in `target/hotpath` and leaves the crate as it is. Async functions, and functions whose parameter types cannot be built from the recorded JSON (no serde `Deserialize`), are listed as not replayed; cases whose arguments do not decode, name no replayed function, or panic are counted apart |
| 3. Bench | `rust-anything bench <crate>` | Times the recorded cases on the original and on Rust, bridge included; notes a recording made under another runtime; saves the rows in `.rust-anything/last-bench.json`, which `gate` checks the budgets in `gate-settings.json` against |
| 4. Shadow | `rust-anything shadow <crate>` | Drop-in that runs both, returns the original's result, reports mismatches; `RUST_ANYTHING_MODE=old\|shadow\|new` in TS, Python, Go and Ruby, `-Drust-anything.mode=old\|shadow\|new` in Java and Kotlin, and no switch at all in C, whose shadow always returns the original's result. Not for PHP, C#, PowerShell and Swift: `shadow` refuses them and says what to do instead. For TS/JS and Python, `--sample 0.1` compares a share of calls, `--until YYYY-MM-DD` stops comparing after that UTC day, `--side-effects send,charge` runs those exports on the original alone, and `RUST_ANYTHING_SHADOW_JOURNAL=<file>` appends each mismatching function call to that file for `fuzz --journal` (a class method or constructor mismatch is printed, not journaled). Calls to a TS/JS or Python unit that `enable` has switched on are not compared: they are counted as `alreadyRust` (`already_rust` in Python), so run `disable` first |
| 5. Gate | `rust-anything gate <crate>` | fmt, clippy `-D warnings`, tests, `unsafe` audit (and, for a crate that keeps `unsafe`, an [Anneal](#what-gate-refuses-to-count) line, a warning unless `gate-settings.json` requires it), nothing unported, a recorded failing case for every error path of the original, no `unwrap`/`expect`/`panic!` where the original returns an error (unless marked `// INFALLIBLE: <why>`), build, API, behavior (no `known-diffs.jsonl` entry that no longer differs), held-out inputs (fresh ones from a new seed and recorded arguments with one change each, `--held-out-cases N`, `0` turns it off; see [What gate refuses to count](#what-gate-refuses-to-count)), a recording that is neither stale (the original or a file it imports changed since `record`) nor altered (a recorded case edited or removed; cases `fuzz --keep` appended are fine), nor missing its `recorded-from.json` (that fails closed), nor smaller than at the last passing gate, nor short of inputs `record` could not record, `accepted diffs` (known differences added since the last pass, or more than a tenth of the cases), `runtime` (the port runs, loads or links something outside itself), `spawns` (the port's own Rust starts another program), size (no more than 3x the original's lines plus 50, or the `max` a [size decision](#a-larger-port-by-decision) allows the unit), and the [cheat guard](#what-gate-refuses-to-count). It also reports coverage (how many of the original's lines the recorded cases ran, for TS/JS and Python), and only warns, without failing, about a missing or out-of-date `Cargo.lock` and about advisories from `cargo deny` or `cargo audit` when one is installed. It notes, without failing, a recording made under another runtime or in another time zone than the run's (`TZ`, or the machine's zone where `TZ` is unset), and a TS/JS unit that reads local time, whose recorded cases all ran in one zone. It also fails on a case in `known-failures.txt` that now passes, on a missing tests baseline after a passing gate, and on a missed budget in `gate-settings.json`; it lists hand-written copies of standard-library routines; `gate --history` prints passing, known-failing and failing counts of the last runs |
| Selftest | `rust-anything selftest` | Checks the checking: plants wrong ports and tampers with a recording of a tiny built-in original in a scratch folder, and requires `diff` or `gate` to refuse each one and to pass a correct port; prints each planted bug and whether it was caught ([Does the checking work?](#does-the-checking-work)) |
| 6. Switch | `rust-anything enable <crate>` / `disable <crate>` | Turns a gated TS/JS, Python or PowerShell port on for every caller, and off again byte for byte ([Switch a port on and off](#switch-a-port-on-and-off)) |
| 7. Report | `rust-anything report <crate>` | `report/REPORT.md` and `report/card.svg` for a pull request: recorded cases matched, speedup from `bench`, fallback rate, on or off, the machine and its cores. "What was checked" and "Not known" come from the last `gate`, and only when it ran on this version of the port, this build and this toolchain; otherwise the page says the gate has not run for this version. `report` does not run the gate. "Data" says what the committed files hold. Accepted differences are listed by hash and by line in `known-diffs.jsonl`, without their input. When `report` refuses, the old page stays as it was and the error says that it is out of date |
| Cache | `rust-anything clean` | Removes the build folder every port and bridge shares ([One build cache](#one-build-cache)) |
| Agents | `rust-anything setup` | Registers the MCP server (`rust-anything mcp`, every step as a tool) and the workflow skill ([`skills/rust-anything/SKILL.md`](../skills/rust-anything/SKILL.md)) with your coding agents |

### Can two shares be added?

A function's share includes the functions it calls. If `parse` runs inside `load`, adding both counts
`parse` twice. `profile --json` answers this for Python:

- `nesting.status` is `complete`: `hot[].above` lists every hot function that can be on the stack
  above this one. Two functions that do not list each other never ran inside each other, so their
  shares add up.
- `nesting.status` is `unknown`: do not add shares. `reason` says why: the run started threads,
  forked, loaded greenlet, changed the profiler, or has calls without a recorded caller.
- No `nesting` field: the report comes from an older version. Treat it as unknown.

Other languages and imported pprof files are always `unknown`. `above` is a list of what is possible,
so two functions that share a helper can look nested when they never were. It covers the run you
profiled: another input can take another path. Native code that starts its own threads is not
detected.

### Check one boundary in two jobs

The generated `rust-anything.json` describes the exported functions, classes, types and
comparison settings. `cases.jsonl` supplies the calls and expected answers. For example, to
check a Python unit before building the Rust extension, run these commands from the project root.

```sh
rust-anything record rust/score-rs --inputs calls.jsonl
rust-anything contract rust/score-rs --json
```

The original runs during `record`. The first `contract` check validates its source fingerprint
and recording, including coverage of each exported function and class. It refuses missing
source, legacy evidence and empty recordings. It prints a SHA-256 over the exact manifest,
cases, recording metadata and optional `pinned.json`. Keep that digest in a trusted job output.

After building the Rust implementation, use the same files and the digest from the original
job. Independent replay has been tested with the original source removed on Python and Go.
Keep the entire generated crate, including the Go wrapper, and the bridge's runtime.

```sh
rust-anything build rust/score-rs
rust-anything contract rust/score-rs --check "$ORIGINAL_SHA256" --json
```

The second check exercises the direct exports. Each case must run and match under the
recorded comparison settings. Known differences cannot turn this check green. Use `gate`
for the full checks, including custom batch indexes. A digest binds the two jobs to one
recording. It cannot establish that the chosen inputs represent all production calls.

Go uses the same enclosing `go.mod` as the driver, even if the selected project root is
a subdirectory. File names in the fingerprint are relative to that module. It includes
`go.mod`, `go.sum` when present, non-test Go files in the package and source imports
resolved within the module. Unix filenames with invalid UTF-8 are tracked by their
bytes and shown as percent-encoded keys under `./bytes/` in the file digests.
Re-record if an older fingerprint covered fewer files.
External dependencies, build tools and embedded data still need separate checks.

A computed Go package error such as `ErrBusy` can use its name as a placeholder
only when the original returned that error directly. A wrapped error must preserve its
context. For example, return `ErrBusy: retry: not available` from Rust to reproduce
`retry: not available` with that identity. Older recordings lack the evidence for the
bare name. Record again with the original present before relying on that shorthand.

### Bound automatic retries

```sh
rust-anything go --agent codex --rounds 5 --stop-on-repeat -- python3 main.py
```

`go` checks the original source and its tracked imports, recording, manifest, pins,
accepted differences and gate settings after each agent turn. Changes stop the run.
Review them before starting a new run.
It leaves the files in place for inspection. Run agents only in a trusted environment.

`--stop-on-repeat` also stops on two consecutive complete failed comparisons with identical
mismatches, source and built library. The result stays `mismatch`. A different implementation
gets a new check even if the number of failures stays the same. The option leaves incomplete
runs, wasm, batch checks, compile errors and gate failures to the normal turn limit.
It never reuses a passing result. The MCP `go` tool accepts `stop_on_repeat: true`.

Before switching on a port, `go` requires the benchmark's own replay to match every case
again. Each export needs a valid timing from both sides. Missing, duplicate or failed
measurements stop the switch even when earlier checks passed.

## Fuzz with your own inputs

The built-in generator does not know a function's real input domain: dates in many formats, a
wire format, a config file. `fuzz --generator <command>` runs your command once per round, with
`RUST_ANYTHING_SEED` (the round's seed) and `RUST_ANYTHING_CASES` (`--cases`) set, and reads what
it prints as `record --inputs` reads a file: one `{"fn": .., "args": [..]}` line per call, with
`kwargs` and `class` lines too. Cases already in the recording are left out, and the rest are
recorded, diffed and kept (`--keep`) as the built-in generator's are. A generator that reads its
randomness from the seed replays with `--seed`. A non-zero exit, or a line that is not a valid
input, fails the run and names the line.

```js
// gen.mjs
const seed = Number(process.env.RUST_ANYTHING_SEED)
const count = Number(process.env.RUST_ANYTHING_CASES)
for (let i = 0; i < count; i++) {
  const day = new Date(Date.UTC(2000, 0, 1) + ((seed * 7919 + i * 104729) % 1e4) * 864e5)
  console.log(JSON.stringify({ fn: 'parseDate', args: [day.toUTCString()] }))
}
```

```sh
rust-anything fuzz rust/parse-rs --generator "node gen.mjs" --seed 42 --keep
```

## Every state of a class

A class is a state machine: what a method answers depends on the calls before it, and a port can
answer each call right while keeping the wrong state. Random call sequences reach few of its
states. So `record` explores each class of a TS/JS or Python unit the way a model checker explores
a spec, with the original class as the spec. The idea comes from
[everystate](https://github.com/mattzcarey/everystate), a TLA+ model checker in Rust: a breadth-first
search over every reachable state, a fingerprint per state, the shortest trace to each, coverage per
action, a DOT graph, and bounds in place of constants. It is rebuilt here on the recording drivers,
with no dependency.

- **Start and steps.** Each constructor argument list starts the search (the `class` lines of
  `--inputs` first, eight at most, then small generated ones until there are three). Every method
  is a step, called on small shared arguments so that calls meet again: `"a"`, `"b"`, `"c"`; `0`,
  `1`, `2` (`0.0`, `1.0`, `2.0` for a `number`); `false` and `true`; every literal of a union, four
  at most; `[]` and a one-item list; an optional argument also left out. Generated argument lists
  fill a method up to six, after its `--inputs` ones (eight at most); lists set in `explore.json`
  are used as they are.
- **A state** is the instance's own fields after the calls (JS: its own enumerable properties, Maps
  and Sets with their order, not `#private` fields, and an accessor as `{"$accessor": true}`
  without running its getter; Python: the instance's `__dict__` and its `__slots__`, a private slot
  by its mangled name, read without calling the class's `__getattribute__`), with numbers compared
  by value and object keys kept in their order, plus what every call answers from there. A class
  whose fields cannot be read is told apart by the answers alone. Fields under `ignore` are left
  out first, and fields over 20,000 characters of JSON are compared by their SHA-256. Two fields
  holding one object look the same as two fields holding equal objects. A constructor that throws
  is one state.
- **Breadth first**: every call from every state found, so each state is reached by its shortest
  call sequence, and a call that ends in a state already seen is a transition to it, not followed
  further.
- **Bounds**: `--explore-states` (100 states a class), `--explore-depth` (8 calls) and 30,000 runs of
  the original. The output names a bound that stopped the search; transitions past it (the calls
  from a state at the depth bound among them) reach a state nobody looked at and are not checked.
- **What is recorded**: every transition, followed by the calls that tell the state it reaches from
  every other state found. For each pair of states the shortest such call sequence is found breadth
  first over pairs, and each state gets a few that between them tell it from all the others (the
  W-method of testing state machines). A run that is the start of another is left out, since the
  longer one checks every answer of the shorter. Calls tell two states apart only as `diff` compares
  answers: an error by its class (and its message under `record --messages`), object keys in their
  order unless key order is ignored, floats within `--float-tolerance` as equal. At most 10,000
  scenarios a class, transitions included: the transitions found first are recorded first and
  checked first, and none is checked above 2,000 states. A transition counts as checked when calls
  follow it that tell its state from the others; the line says how many were recorded and checked.
- **What is reported**: `record` prints a line per class, `recorded-from.json` keeps it, and `gate`
  and the `report` card repeat it as a note (or say the class was recorded without it); it also
  counts the pairs of states no call tells apart, and the scenarios the recording does not hold (left
  out or timed out). `explore` prints the states and the coverage, and those pairs: fields no call
  shows within the bounds, which `ignore` can leave out, or what `diff` does not compare. A state
  that holds the value of a secret-looking environment variable stops `explore` before it prints or
  writes anything.
- **Fresh values in `fuzz` and `gate`**: every `fuzz` round and `gate`'s held-out check explore each
  class again with argument values drawn from their seed: three strings out of twelve (`""`, `" "`,
  `"A"`, `"ab"` and `"é"` among them), three integers out of `-1` to `7`, three numbers out of
  `-1.0` to `4.0`. Literals, `explore.json` arguments and the bounds stay as they are
  (`fuzz --explore-states` and `--explore-depth` set its bounds). Runs the recording already holds
  are left out, and the rest go through the original and the port, so a state that only other
  values reach is checked by the runs that draw them.

On a 27-line LRU cache in TypeScript (capacity 0, 1 or 2; keys `a`, `b`, `c`) the search finds 37
states and 370 transitions, all checked by 1,143 runs. A port whose `get` does not mark the key as
recently used passed all 356 cases recorded with `--count 5` when each transition was taken once,
and fails 22 of the 1,163 recorded now (`tests/explore.rs` checks the same class in TypeScript and in
Python). Recorded with random call sequences only (`--explore-states 0`), the same port passes
`diff`; `gate`'s held-out check with seed 9 draws capacities 1, 1.5 and 2 and fails 22 of its 1,351
explored runs, while `fuzz --seed 7` draws no capacity of 2 and passes all 2,104 of its own.

`explore.json` in the crate sets what the defaults cannot reach, per class:

```json
{ "Lru": { "ctor": [[2]], "calls": { "get": [["a"], ["b"]], "set": [["a", 1], ["c", 3]] },
           "ignore": ["hits"], "states": 200, "depth": 6 } }
```

`ctor` and `calls` replace the generated argument lists, `ignore` leaves fields out of a state, and
`states` and `depth` replace the bounds. A class or method the unit does not have, or an unknown
key, is an error.

## What a call is compared on

A function case needs one recorded outcome (`ok`, `error` or `panic`). A class case needs the
constructor result and a result for each method call. If the constructor threw, only its
error belongs in the recording. The scheduled methods contribute no coverage in that case.
These rules also apply to cases appended after `record`.

The C driver skips inputs where the original crashed or returned a pointer outside its
arguments. The summary includes them in `passed` and reports their count in `not_rerun`.
They do not count toward the replayable case each C export needs for `gate` or toward
per-function counts when selecting exports.

Before accepting a replay, `diff` checks that `cases.jsonl` still holds the bytes it read
at the start and that the driver's counts agree with the recording. Every failure needs a
mismatch or a missing export. If you edited the recording during replay, rerun `diff`.

`record` and `diff` compare what a call gives back. For a TS/JS, Python, Ruby, Go, Java, Kotlin, PHP or C# function (not a method)
they also compare what it did besides returning:

- **The arguments after the call.** `record` serialises each decoded argument before the call and
  again after it, with the same lossless codec as results, and keeps the second copy as
  `args_after` when it differs from the first (a Python or Ruby call's keyword arguments as
  `kwargs_after`). `diff` does the same to the port's arguments and compares the two. It is done
  whether the call returned or threw, since a function can change its argument before it fails.
- **What it printed to standard output**, as `stdout`: `console.log`, `console.info`,
  `console.debug`, `console.dir`, `console.dirxml` and
  `process.stdout.write` in TS/JS, `print` and `sys.stdout.write` in Python, `puts`, `print`,
  `printf`, `putc`, `p`, `pp` and `$stdout` in Ruby (the `STDOUT` constant is not swapped, so a
  function that writes there stays in the original), `fmt.Print*` in Go (`os.Stdout` is swapped for
  a pipe), `System.out` in Java and Kotlin and `println` and `print` in Kotlin, `echo`, `print`,
  `printf`, `vprintf`, `var_dump`, `print_r`, `var_export`, `readfile`, `fpassthru`, `passthru`,
  `phpinfo` and `debug_print_backtrace` in PHP (not `print_r` or `var_export` with `true`, which
  return their text) and `Console.Write*` and `Console.Out` in C#.
  PHP and C# kept this as `output` before and still do.
  In PHP the text after `?>` and the value of `<?=` are output too.
  Standard error and `print(..., file=f)` are not captured, so a function that writes there stays
  in the original (`bridge` says why).
- Every line `record` writes for a function carries `"post": true`. A line without it comes from
  a recording made before this was kept, or from `record --from-tests`' own capture: `diff`
  compares such a case by return value only and says so (`legacy recording: N of M cases hold no
  post-call state ...`). Record again to compare both.

For Go, record again if existing cases include panics. Older recordings of those calls could
omit argument changes and stdout even when marked `"post": true`.

How a port does it. `bridge` gives a parameter the body changes in place a `&mut` type in
`port.rs` (`xs: &mut Vec<f64>`), and a function that prints an extra `stdout: &mut String`; the
port changes the first as the original does and writes what the original prints to the second.
The generated bindings hand both back to the caller in one answer: the wrapper (`index.cjs`, or
the package's `__init__.py`, or the Ruby wrapper) writes each changed argument into the caller's own list, object, map
or set (nested ones keep their identity where the shape did not change), prints `stdout` through
`process.stdout` or `sys.stdout`, then returns the result or raises the error. A function that
changes arguments is not sent over the binary wire, not batched, and not used as a method: those
paths answer with a result only. Which parameters are `&mut` is judged from the text of the
function; a miss is still caught, because `diff` compares the arguments after the call whatever the
signature says, and `refresh` reads the `&mut` you add to `port.rs`.

Python and Node replay drivers write their reports to files. `diff` rejects any bytes left on
the process's standard output, including a Rust `println!` or a module initialization message.
This check covers the whole run. Use the binding's `stdout` argument for per-call comparisons.

What counts as a changed argument depends on the language: a Go slice or map, a Java or C# array
or collection, a PHP parameter taken by reference (`array &$xs`), a Ruby string, array or hash. A
value the language copies (a Go struct, a PHP array passed by value) is not one. PowerShell and
Swift still record the return value only (C records its `out` and `buffer` arguments back, but
its printed text cannot come back through the C ABI), so `bridge` keeps in the original every
export of those that returns nothing, prints or changes an argument. A language moves to the list above only with a test that plants a no-op port
of a mutator and a printer and expects `diff` to fail (`src/lang/effects.rs`, `observes`).

## Import an existing CPU profile

Export a symbolized CPU profile in pprof format from Pyroscope, or use a Go CPU
profile. Check out the revision that produced the profile. The CLI reads a
local file or stdin and never connects to a profiling service.

```sh
rust-anything profile . --pprof prod.pb.gz --lang go --strip-prefix /app
cat prod.pb.gz | rust-anything profile . --pprof - --lang go --strip-prefix /app --json
```

Here `/app/pkg/cache.go` maps to `pkg/cache.go`. Omit the prefix for paths
relative to the checkout or absolute paths already inside it. The importer
does not guess by filename. The import path matches source files for any
supported language, including languages without a live profiler. Use
`--lang` in a mixed repository. If no sampled function maps to local
source, the command fails.

Profiles must contain a `cpu/nanoseconds` column and fit within 16 MiB both
on disk and after decompression. Allocation profiles, negative CPU samples
and ambiguous CPU columns are rejected. Totals are sampled CPU time, which can
exceed elapsed time on multiple cores. The JSON keeps elapsed time separately
in `pprof.duration_ms` when available. Unresolved frames count toward the
denominator. A missing symbol on a leaf does not turn its caller into the leaf.
CPU samples cannot measure waiting time or call counts. The text report and
`pprof.warnings` spell out these limits and flag a missing wall duration or
a recording shorter than 300 ms. Subtracting sampled CPU time from elapsed
time would give misleading results on concurrent workloads.

For very large captures, export a shorter interval. The importer caps stacks
at 1,024 frames, top-level rows and inline lines at 500,000 each, sample
values plus location references at 8,388,608 and expanded frame visits at
16,777,216. It also limits retained symbol and caller data to 128 MiB.

## Hot paths: keep the data in Rust

A port called once per item pays the bridge once per item, and loses to a JIT. What wins is
moving the loop: `profile` finds it, and `--batch` generates a class that takes the items once
and runs the function over all of them per call, on all cores, with typed-array results.

```sh
rust-anything profile ../x18n -- node --experimental-strip-types $PWD/demo/x18n-search/search.ts .
# -> fuzzyScore: a quarter of the run, called per key by `matched`: batch it
rust-anything bridge ../x18n packages/core/src/fuzzy.ts --batch fuzzyScore:text
```

```js
const search = new FuzzyScoreBatch(keys)          // once
const order = search.rank(query, 0)               // per keystroke: indexes, best first
```

Items are strings, numbers or booleans. A string item with a lone surrogate throws a `TypeError`
naming its index, as a plain call does: a Rust `String` cannot hold one, and the item used to
become U+FFFD without a word. The other parameters cross as a plain call's do, so a structured
one (`serde_json::Value`, a type of the port) goes as JSON with the markers listed under
[what `bridge` decides](#what-bridge-decides), and a `Date`, a BigInt, `undefined` or NaN in it arrives
intact. Results are numbers, booleans or strings: `String` results come back joined in one string
that the wrapper splits, and a function whose JS result may hold a lone surrogate returns
`Vec<u16>` (napi only), which comes back the same way without passing through UTF-8.

A `FuzzyScoreIndex` struct in `port.rs` replaces the default loop with one that prepares the
items once, and can rank by itself (`rank`): it keeps the keys lowercased with a character mask
each, a table of each key's first position of every common character (a one-letter query is one
column), and the last query's matches (typing `se` after `s` rescores only what `s` matched). On
x18n's sidebar search over 50,000 keys, typed letter by letter, with identical results:

| | Per query | vs TS |
| --- | ---: | ---: |
| TS: `map(fuzzyScore)`, filter, sort | 10 ms | 1x |
| TS with the same narrowing as the index | 4.1-5.4 ms | 2x |
| The same port, called per key | - | 0.2-0.4x |
| `FuzzyScoreBatch`, default index (4 cores) | 5.1 ms | 1.7x |
| `FuzzyScoreBatch` with `FuzzyScoreIndex` (napi, 4 cores) | 0.45-0.56 ms | **18-22x** |
| The same with wasm (one thread) | 0.95 ms | **11.5x** |

Against TS doing the same narrowing, Rust is still 7-12x faster (wasm 5x). Turn the returned
indexes into keys with a plain loop: `Array.from(order, i => keys[i])` cost 20x more, 0.4 ms.

Every language except C, PHP, C#, PowerShell and Swift gets batches. Below, the Rust batch runs on 4 cores and the original on one
thread, as the original code is written. Identical results and errors (benchmarks in each demo
folder):

| Language | Workload | Original (1 thread) | Per-call port vs original | Batch (4 cores) vs original |
| --- | --- | ---: | ---: | ---: |
| TS | x18n search, 50,000 keys | 10 ms | 0.2-0.4x | **20x** |
| Python | `slugify`, 20,000 strings | 98 ms | - | **17x** |
| Ruby | `slugify`, 20,000 strings | 110 ms | - | **12.7x** |
| Ruby | `shellescape` (stdlib), 50,000 mixed values | 88 ms | - | **11.8x** |

Go and Java are left out: they can run the original on 4 threads just as easily, and measured
that way the Java original beats the Rust batch ([#110](https://github.com/erkamyaman/rust-anything/issues/110)). Batch crates allocate with
mimalloc: with the system allocator the Go batch was slower than one thread. mimalloc is built
with its `local_dynamic_tls` feature, and as v2 on Apple systems, so two such crates load into one
process. `bridge --allocator
rusty_alloc` opts into a pure-Rust allocator instead. Demo: [`demo/x18n-search`](../demo/x18n-search/README.md).

## Switch a port on and off

For C, PHP, C# and Swift, `enable` explains how to switch manually: C at link time, the others
through the generated wrapper.

Every way to switch, in one place:

| What | On | Off |
| --- | --- | --- |
| A TS/JS, Python or PowerShell unit, in place | `rust-anything enable <crate>`: one marked block in each original file rebinds the ported functions to the Rust module, so every caller gets Rust and no import changes. It refuses while a recorded case differs, and when the last `gate` of this port failed on `behavior`, `batch`, `canary` or `held-out` (`--force` goes past both; with `--only` or `--partial` the failed gate is a note); `go` runs it only after diff and gate pass | `rust-anything disable <crate>`: removes exactly the lines `enable` added, so the files are byte for byte what they were. It refuses when the block was edited or lost a marker line, and names the line |
| That unit, for one run | (on by default once enabled) | `RUST_ANYTHING_UNIT_<NAME>=original` (`<NAME>` is the crate name without `-rs`, upper case, with `-` and any other character that is not a letter or digit written as `_`: `dedupe-rs` gives `RUST_ANYTHING_UNIT_DEDUPE`, `fast-slug-rs` gives `RUST_ANYTHING_UNIT_FAST_SLUG`), or `RUST_ANYTHING_MODE=old` for every unit |
| A unit with a shadow module (TS, Python, Go, Ruby, Java, Kotlin) | Import it where the app imported the original (Java and Kotlin: call the generated `<Class>Shadow` classes in place of the originals); `RUST_ANYTHING_MODE=new` runs only Rust (Java and Kotlin: `-Drust-anything.mode=new`) | `RUST_ANYTHING_MODE=old` (Java and Kotlin: `-Drust-anything.mode=old`); the default, `shadow`, returns the original's result and compares Rust |
| A C unit, in Rust alone | Build the crate without `--features shadow` (`cargo build --release`), since a shadow build exports only the `rust_anything_` names, then link `target/release/lib<lib>.a` (or the `.so`) in place of the C objects (`<lib>` is the crate name with `-` written as `_`: `dedupe-rs` gives `libdedupe_rs.a`) | Link the C objects again |
| A C shadow | Compile the original with the `-D` flags in `shadow/flags.txt`, build the crate with `--features shadow`, and link the shadow and the library: it has no switch and always runs both, returning the original's result | Rebuild the original without the `-D` flags and drop the generated `shadow/<stem>_shadow.c` from the build |
| A unit wired into a front door (`app wire`) | Wired units answer in Rust | `RUST_ANYTHING_UNIT_<NAME>=original` sends that unit's commands to the original |
| An installed package (`package`) | The platform's binary | `RUST_ANYTHING_MODE=old` runs the original it depends on |

The `enable` block names the crate by a path relative to the source file, so it holds no path
of your machine, and the whole unit falls back to the original when the module does not load or, for
TS/JS and Python, lacks one of the functions switched on (with `RUST_ANYTHING_MODE=new` that is an
error instead). While the
block is there, an edit to one of those functions in the original has no effect: change the port too,
or `disable` the unit first. `map --check` says when an original changed. A block written by 6.3 or
earlier has no check for a missing function; `enable` again replaces it. `record`, `diff`, `bench` and `fuzz` set the
unit's switch to `original` for the original's side, so an enabled unit is still measured
against the original.

In a CommonJS file the block rebinds the local function an export names (`function slug() {..}`
with `module.exports = slug`). An export with no name of its own, such as
`module.exports = function (..) {..}`, cannot be rebound: `enable` leaves it in the original and
says why, and refuses when nothing is left to switch. Name the function first, or import the
`shadow` module instead.

Every switch is logged. `enable`, `disable`, `app wire`, `app lift` and `go` (when it switches a
unit on) append a line to `rust/audit.jsonl`, and so does every `gate`, passed or failed: the time
in UTC, the command, the unit and crate, the functions switched, gate's check and case counts, the
rust-anything version and the repository's commit. An `enable --force` is marked `"forced": true`
(FORCED in `rust-anything log`), with the last diff it skipped past. The file is only appended to,
holds no user name, email or absolute path, and is meant to be committed with the port.
`rust-anything log <repo>` prints it (`--json` for the entries), and `map` shows each port's
last switch.

## One build cache

Ports and bridges build into one cargo target folder: `CARGO_TARGET_DIR` when it is set, else
`rust-anything/target` in your cache folder (`~/Library/Caches` on macOS, `$XDG_CACHE_HOME` or
`~/.cache` on Linux, `%LOCALAPPDATA%` on Windows). napi-rs, PyO3, serde and the rest compile once
for every crate instead of once per crate. `rust-anything clean` removes the folder
(`--dry-run` prints its size; a folder named by `CARGO_TARGET_DIR` needs `--force`, since other
projects may build there). `--json` carries the same answer: `removed`, `dry_run` for a
measurement, and `next` (`rust-anything clean --force`) when `CARGO_TARGET_DIR` names the folder
and `--force` was not passed.

Cargo names a crate's library after its package name alone, so two crates with one name would
replace each other's library in a shared folder (see `docs/pitfalls.md`). Each package name, and
each library name (`foo-rs` and `foo_rs` both build `libfoo_rs`), belongs to one crate folder
there (`owners.json`, written under `owners.lock`); another crate with the same package or library
name builds in its own `target/` as before, and gets the name back once the first folder is gone.
A crate with a path dependency inside its own folder also builds in its own `target/`, since
cargo would share that dependency's build between crates laid out alike. Each crate's libraries
are copied to its own `target/release`, where every loader reads them, and only the kinds its
`crate-type` builds. Front doors (`rust/app`) keep their own `target/`, since every app's binary
would have the same name. `rust-anything clean` empties the shared folder under the owners lock
and keeps `owners.json` and `owners.lock`, so a build running at the time keeps its name.

## What `bridge` decides

- Exports that cannot cross a bridge stay in the source language, with the reason, and the shadow
  module re-exports the original. For TS:
  functions that take or return functions, generators and iterators, `instanceof` checks,
  generics (`--as-json T` bridges one the app only fills with data), and values whose types (followed through imports, re-exports and `extends`) hold
  functions. `--keep "name: reason"` keeps more, e.g. code that depends on `Intl` data.
- No export of a TS/JS or Python original goes missing without a word. `bridge` compares what it
  read with the export list of `obligations`: a function or class it cannot port
  (`exports.cached = memo(fn)`, a CommonJS class, a re-export) stays in the original with the
  reason, constants are named in one note (`left_out` in the MCP result), and a place it cannot
  list (`exports[key] = ..`, `export * from` a package) is reported as unknown. `gate` adds a note,
  not a failure, for an export the manifest does not mention, and `package` names what the
  installed package will not have. For a folder unit, `gate` and `package` read only the files the
  manifest names. For the other languages `bridge` says which exports its list leaves out.
- CommonJS exports are read in these forms: `module.exports = name`, `= function (..) {..}`,
  `= (..) => ..` and `= { a, b: c, d() {..} }`, `module.exports.name = ..`, `exports.name = ..`,
  `exports["name"] = ..`, `exports = module.exports = ..`, and properties set on the function or
  object that becomes `module.exports` (`which.sync = whichSync`). A module that is itself a function is
  the export `default`, and the generated `index.cjs` is that function, with the other exports as
  its properties. A CommonJS function that uses `this` stays in JS.
- TS types map to Rust types, with type aliases resolved through imports and parameter types
  inferred from default values; structured values cross as a generated binary wire (JSON only
  as a fallback for shapes the wire does not model). A `Date` inside a wire value goes as its time
  value, and the port sees the marker the JSON path would give it; a BigInt, `Map`, `Set`, byte
  array, a `Date` whose `getTime` or `toISOString` was replaced, and a plain object shaped like a
  marker go as JSON text with their markers, in both directions.
- JSON cannot express `undefined`, NaN, Infinity, -0 or lone surrogates: structured values carry
  markers (`{"$undefined": true}`, `{"$num": "NaN"}`, `{"$utf16": [...]}`) that the generated
  `index.cjs` translates, with helpers in the crate's `js.rs`.

`record` runs TS sources as they are: a Node resolve hook follows bundler-style imports
(`./errors` to `./errors.ts`), `--resolve-from` supplies npm packages when the repo has none
installed, and TS that needs transforming (enums, parameter properties) is retried with
`--experimental-transform-types`.

## What `analyze` looks at

- Packages (`package.json`) and source files; skips `node_modules`, build output, fixtures,
  playgrounds, tool configs. Vue/Svelte/Astro `<script>` blocks are parsed for imports.
- **Scope**: the plan covers the published code. In a TS/JS repository with a package not marked
  `"private": true`, private packages are left out, and so are files of a published package that
  its entry files do not import (entries come from `package.json` `exports`, `main`, `module`,
  `types`, `bin`, tsconfig `paths` naming the package, or `index`; a package that imports by a
  computed name is planned whole). Tool configs (`jest.preset.js`, `webpack.common.js`) and, in
  every language, `demo`, `docs`, `example` and `sample` folders at the top of a package are left
  out too. The plan says what it left out and why (`scope` in `--json`). `--package <name>`
  plans the named packages and `--include <glob>` the files a gitignore-style pattern matches,
  instead of that default (`--include '**'` plans everything); `--exclude <glob>` leaves files out
  on top of either. If the default would leave out every file, everything is planned.
  `--whole-app` plans everything unless `--package` or `--include` says otherwise.
- **Units**: a folder of source files, or a file at a package's source root. Units whose code
  imports each other (not only types) are one unit, named after the first id; `merged` lists the
  others, and `bridge` takes any of them.
- **Waves** show dependency depth. `units[].wave` includes types. A type-only back edge can
  place two units in the same wave even when one calls the other. `next[].plan.runtime_wave`
  counts only resolved runtime imports inside the plan. A leaf starts at zero and a caller
  comes one wave after its deepest dependency. For example, if `math` imports types from
  `animation` and `animation` imports functions from `math`, verify `math` first.
  The default recorder uses native Node. It skips `import type` and `export type`
  declarations but loads the module for `import { type T }` and `export { type T }`,
  regardless of tsconfig settings. The planner retains those loads. A test runner
  may erase inline type bindings, so these alone earn no direct test credit.
  The planner follows exact workspace entry points and exported subpaths that resolve
  to a single source file. Review packages when a runtime target is unavailable,
  no standard Node ESM condition matches, or the declared targets and recorder's
  workspace lookup disagree.
- **Public API** (`seam` in `--json`, TS/JS): the functions and classes each planned package
  exports from its entry files, following `export *`, `export { a } from` and imported names
  exported again, each with whether it can cross the bridge as declared and why not. A unit's
  `seam` counts distinct bridgeable definitions. Re-exporting one definition under two
  names still counts once. Separate definitions on the same line count separately.
  When default exports compete within a unit, bridge their files separately.
- **Node version**: `engines.node` in `package.json`, `.nvmrc`, `.node-version`, `mise.toml` and
  `.tool-versions` are compared with the `node` on `PATH`, and a mismatch is a warning.
- **Bridge** uses napi-rs when the unit, a runtime dependency or the package's source
  needs Node and wasm-bindgen for portable code. UI and editor code stay in JS.
- **Readiness** (how safe) starts at 100 and subtracts, then clamps to 0–100:

  | Term | Weight |
  | --- | --- |
  | Each risk | its severity weight (high 6, medium 3, low 1) × `ln(1 + count)`, so one high risk costs 4.2 |
  | Size | `lines / 40` |
  | Fan-in | `1.5` per unit that imports it, at most 15 |
  | Dependencies | 12 per crate with no Rust fit, 4 per crate not in the table |
  | Tests | **+10** when a test file imports it directly at runtime, **+4** when only its package has tests, counting a test in *another* package that imports this one by name at runtime |

- **Status** is `keep` for platform-specific C, UI or editor extension code and `blocked`
  when a dependency has no Rust equivalent or the unit uses dynamic code. Remaining units
  are `ready` when readiness is at least 50, the unit has no parse errors and at most 25
  places use high-severity risks. Other units get `caution`. A unit whose exports all have
  to stay in the original also gets `caution`, and so does a TS/JS unit with a `require`
  whose path is fixed when the file loads but that `analyze` cannot follow (the note names
  the line).
- **Density**: loops and string-offset operations per 100 lines, rounded to one decimal. It is reported, but the priority below uses loops only: a string-offset operation is a penalised risk and must not buy rank.
- **Priority** is half readiness, half value, rounded to a whole number and clamped to 0–100, where value adds up to 100. It uses the readiness fraction before that is rounded for the report, so two units that both print 100 can still score differently:

  | Term | Weight |
  | --- | --- |
  | Compute | loops per 100 lines `× 4`, at most 50 |
  | Tests | 30 when a test file imports it directly at runtime, 15 when only its package has tests |
  | Size | `lines / 4` below 80, 20 from 80 up to (not including) 600, 10 at 600 and above |

- **Start here** lists up to ten units with bridgeable exports. The planner starts with
  `ready` units of at least 20 lines. If fewer than three qualify, it also considers `caution`.
  If none qualify, it drops the size floor. It includes bridgeable prerequisites even if they
  fall below the floor or need caution, following imports through re-export files.
- **Order** puts `record` candidates before `review` candidates, then uses the earliest
  runtime wave. Within a stage, a bridgeable public API comes first, then higher priority,
  higher readiness, earlier full wave, higher density and finally unit id. A test import
  indicates a place to look for examples. Run the tests to see which paths they exercise.

### Reading a recommendation

In `analyze --json`, `next[]` explains each pick and points to source locations in `look_at`.
For a unit recommendation, read `plan.action` before acting.

| Action | What to do |
| --- | --- |
| `record` | Capture representative calls and expected outputs before porting. The scan found no additional planning checks on the resolved import paths. |
| `review` | Inspect the listed boundaries first. Resolve missing or out-of-scope imports, check package contracts, or trace one call through a cycle. Where relevant, fix the time and random inputs, compare repeated calls with a fresh run, and check stdout and arguments after the call. |
| `defer` | Fix parse errors, resolve export name collisions or isolate a dependency marked `keep` or `blocked`. These units stay out of `start_here`. The report explains up to five deferred candidates and counts the rest. |

`plan.runtime_dependencies` lists direct, in-scope runtime dependencies. `plan.checks`
gives one example per kind of concern, naming the nearest affected `unit` and a source
location in `at` when available. Equal distances break by unit id. A dependency reached
along several paths contributes only once. A check anywhere along the path can require
review or deferral without changing a caller's readiness or priority. The graph shows
imports. Trace the selected call to establish whether it actually reaches that code.

A `name-collision` check shows both definitions in `at` and `also_at`. Its `detail`
identifies a repeated export or two function names that map to the same Rust identifier.
Rename one export. If the definitions are in separate files, you can bridge a file alone.
For a class that prints during construction, including from a parameter default or
instance field initializer, compare that output independently. Class replay
checks the results of the constructor and subsequent method calls.

The report highlights ties or gaps of at most two priority points between comparable
picks. Other `next` entries describe public exports the bridge cannot carry and scope
decisions. The same files produce the same order regardless of directory enumeration.

### Risk severities

Every risk below appears in plans as `title xN` with the lines that raised it; this table says how
bad it usually is and gives one example. The severities are the ones `analyze` scores with.

| Risk | Severity | Where it bites |
| --- | --- | --- |
| String offsets and slicing | high | TS/JS `slice`, `indexOf`, `matchAll`; string indexing and slicing in Python, Ruby, PHP (`substr`, `strpos`), Java, Kotlin, C#, Go; C `strlen`, `strcpy`, `sprintf`: offsets counted in UTF-16 units, characters or bytes, not Rust's UTF-8 |
| Regex features the `regex` crate lacks | high | TS/JS, Python, Ruby, PHP, Java, Kotlin, C#, Go `regexp`, PowerShell `-match`/`-replace`: lookaround, backreferences, the `y` flag; in TS/JS, Python and Java also `\d`, `\w`, `\s` and `\b` (ASCII in JS, Unicode in the `regex` crate) |
| Regexes built at runtime | high | TS/JS, Python, Ruby, PHP, Java, C#, PowerShell: `new RegExp(pattern)`, `re.compile(s)`, a pattern that is not a literal |
| Dynamic code (eval, code built at runtime, computed import) | high | TS/JS `eval`, `new Function`, computed `import()`, a `require` whose path depends on parameters, mutable variables or the process (a path of literals, `__dirname`, `path.join`, `path.resolve`, `+` and `const` bindings of those is followed as an import); Python `exec`, `compile`, `__import__`; Ruby `eval`, `instance_exec`; PHP `eval`, `create_function`; PowerShell `Invoke-Expression`, `Add-Type` |
| Dynamic typing | medium | TS/JS `any`, `'key' in value`, `==` and `!=`; Python `getattr`, `isinstance`; Ruby `method`; PHP `==`; Java `instanceof` and casts; Kotlin `is`/`as`; C# `dynamic`, `is`/`as`; Go `interface{}` and type switches; PowerShell `$script:`/`$global:` |
| Insertion-ordered maps and object keys | medium | TS/JS `Map`, `Set`, `Object.keys`, `.sort()` without a comparator (compares as UTF-16 strings); PHP arrays; Ruby hashes; PowerShell `[ordered]` dictionaries |
| Async and promises | medium | TS/JS `Promise` and `async`/`await`; Python `async`/`await`; C# `async`/`await` |
| Generators | medium | TS/JS `function*`; Python, Ruby and PHP `yield`; C# `yield` and LINQ queries |
| Class inheritance | medium | TS/JS, Python, Ruby, PHP, Java, Kotlin, C#, PowerShell classes: `extends`, base classes, mixins and traits |
| Reflection and prototypes | medium | TS/JS `Proxy`, `Reflect`, `Symbol`; Python `globals`/`vars`; Ruby `send`, `is_a?`; PHP variable variables; Java `java.lang.reflect`, `getClass()`; Kotlin `::class`; C# `System.Reflection`; Go `reflect`; C function-like macros |
| Callback-shaped APIs | medium | TS/JS, Ruby, PHP, Java, Kotlin, C#, Go, PowerShell script blocks: function-typed parameters make a chatty bridge |
| Exceptions | low | all eleven: `throw`, `raise`, `try`, Go `panic`/`recover`/`defer`, C `setjmp`/`longjmp`/`abort`/`exit`/`signal`, PowerShell `trap`/`Write-Error` |
| Number semantics | low | TS/JS `number`, bitwise operators, `Math.round`, `Math.sin`/`pow`/`exp`/`log` and the other transcendental functions (last digit differs from libm), `toFixed`, `toPrecision`, `toString(radix)`, `parseInt`/`parseFloat` (and `Number.parseInt`/`Number.parseFloat`); Python bitwise operators; PHP `/`; C# `decimal` |
| JSON round-trips | low | TS/JS `JSON`, Ruby, PHP, Go `encoding/json`, PowerShell `ConvertTo-Json`: key order, `undefined`, `NaN` |
| Integer width and overflow | medium | Python, Ruby and PHP `**` and `<<`; Java, Kotlin, C# shifts, `*` and hash codes; Go and C shifts and conversions: wrap vs panic |
| Division and modulo | medium | Python `//` and `%` and Ruby integer `/` and `%` floor (`div_euclid` is not it for a negative divisor); Java, Kotlin, C#, Go, C integer `/` and `%` and PHP `%`, `intdiv` and `fmod` truncate like Rust, so a zero divisor and `MIN / -1` are what is left; Python `"..." % args` is string formatting and not counted |
| Hash iteration order | high | Python `set`; Java and Kotlin `HashMap`/`HashSet` (also through `import java.util.*`), and Kotlin `hashMapOf`/`hashSetOf`; C# `Dictionary`/`HashSet`; Go `map` range (also over a variable declared as a map); PowerShell `@{}` hashtables |
| Pointers and manual memory | high | C pointers, `malloc`, `memcpy`; Go `unsafe` and pointer types; C# `unsafe` |
| Concurrency | medium | Go goroutines and `sync`, Java and Kotlin threads and `synchronized`, C# `lock` and `System.Threading`, Python, Ruby, PHP and C threads, PowerShell `Start-ThreadJob` |
| Null references | medium | Java, C#, PHP `null`; Kotlin nullable types; Go and Ruby `nil`; C `NULL`; PowerShell `$null` |
| Runtime changes to code | high | Ruby `define_method` and friends, Python `Class.method = ...`, PHP `class_alias`/`runkit_*`/`uopz_*` |
| Already compiled (numba, Cython, JAX) | medium | Python: decorated code that is not plain Python any more |
| numpy array parameters | high | Python: `np.ndarray` arguments and returns |
| Platform-specific C (asm, volatile, bitfields, packing) | high | C: `asm`, `volatile`, `:3` bitfields, `#pragma pack` |
| Clock and random numbers | low | TS/JS `Date.now`/`Math.random`, Python `time.time`/`random`/`os.urandom` (also `from time import time`), Go `time.Now`/`rand`, Java `System.currentTimeMillis`, Java and Kotlin `.shuffled()`/`.random()`/`Collections.shuffle`, Ruby `Time.now`/`.shuffle`/`.sample`, PHP `date`/`time`/`shuffle`/`array_rand`/`random_bytes`, C `time`/`rand`/`clock_gettime`, C# `DateTime.Now`, Swift `Date()`/`.shuffled()`/`.randomElement()`, PowerShell `Get-Date`/`Get-Random`/`New-Guid`: `record --pin-clock` covers TS/JS with the napi bridge and Python; elsewhere compare by hand |
| Implicit output and the pipeline | medium | PowerShell: `Write-Output`, `echo` and values left uncaptured go to the pipeline |
| Case-insensitive comparison | medium | PowerShell `-eq`, `-like`, `-match`, `-contains` and `switch` ignore case |
| Implicit type conversion | medium | PowerShell: casts such as `[int]"abc"`, and `/` on integers giving a double |
| Intl and locale-aware strings | high | TS/JS `Intl.*`, `localeCompare`, `toLocaleLowerCase`, `toLocaleString` (and its `Date` and `Time` forms), `normalize("NFC")`: engine ICU data; ICU4X covers most, CJK word breaks differ |
| Date parsing | high | TS/JS `Date.parse`, `new Date(string)`, `new Date(y, m, d)` and the local-time getters (`getHours`, `getDay`, `getTimezoneOffset`): V8's legacy formats and the machine's time zone; test with a date generator |
| Global and app state | medium | Java and Kotlin: a singleton's static accessor (`LocaleManager.instance()`, `getInstance()`), Java static fields that are not `final`: `bridge` keeps a function that reads them in the original |
| URL and encoding APIs | medium | TS/JS `new URL`, `URLSearchParams`, `TextEncoder`/`TextDecoder`, `atob`/`btoa`: the `url` crate follows the same standard |
| Runtime traps (overflow, `!`, index out of range) | medium | Swift: `Int` overflow, `!` on `nil`, array index out of range, division by zero stop the program |
| Strings counted in grapheme clusters | medium | Swift: `String.count`, indices, `prefix`, `reversed` and `==` work on grapheme clusters and canonical equivalence |
| Double to text | low | Swift: `\(x)`, `String(x)` and `description` of a `Double`: shortest digits, `1.0`, `1e-05`, `inf` |
| State outside the arguments (globals, environment) | medium | TS/JS module-level `let` assigned in a function, `process.env`, and machine reads such as `os.freemem()`; Python `global`, `os.environ`, `os.getenv`; Go, Java, Kotlin, Ruby, PHP, C, C#, PowerShell, Swift environment reads (`os.Args`, `os.Getenv`, `System.getenv`, `ENV`, `getenv`, `$env:`, `ProcessInfo`): `bridge` keeps such an export in the original |

These are the same 36 titles `analyze` can emit, with the severities it scores them at;
`src/risks.rs` is the list, and `tests/risks_doc.rs` fails when this table and that list disagree.

## What gate refuses to count

A port can pass `diff` without porting anything: answer the recorded cases from a table, run the
original for each answer, delete the tests that fail, or edit `cases.jsonl` until it agrees. `gate`
checks for each of these.

- **`literals`**: string literals of 8 or more characters and numbers with 5 or more significant
  digits in the port's own files and its path dependencies' (not the bindings, not its
  `#[cfg(test)]` code) that equal a
  recorded argument or result, while the original's source never spells them out. One or two are
  named and pass; three or more fail, and so does any mention of `cases.jsonl`,
  `known-diffs.jsonl` or `recorded-from.json`. Powers of two and ten and the float limits are
  never counted. A constant the original really takes from a library stays with a
  `// recorded-literal: <reason>` comment on its line; a marker needs a reason, excuses at most
  two values (a table of results does not become a library constant by being marked), and every
  marker, like every `// INFALLIBLE:`, is counted in the gate output and the audit log.
- **`spawns`**: the port's own files (not the bindings, not its `#[cfg(test)]` code) do not start
  another program: no `std::process::Command` or `Command::new`, no async process crate
  (`tokio::process`, `async_process`), no shell helper (`duct`, `xshell`, `cmd_lib`) and no libc
  `system`, `fork` or `exec`. A port that runs `node` or `python3` on the original for each call
  passes every recorded case, so `diff` cannot tell. Where the original starts a process itself (a
  function that runs `git`), mark the line `// SPAWNS: <why>`; the mark counts only when the
  original's source starts processes too (`child_process`, `subprocess`, `os/exec`,
  `ProcessBuilder`, ...), so it cannot excuse a port of a pure function. `runtime` refuses
  `Command::new` and `std::process::Command` whether marked or not, so the mark only matters for
  what `spawns` alone looks for. The check reads the port's Rust and its path dependencies'; a
  crate from a registry or git can still start one, so read its `Cargo.toml`.
- **`tests`**: the crate's `#[test]` functions, assertions and `#[ignore]`s (in `src/` and
  `tests/`) are saved to `.rust-anything/tests.json` each time `gate` passes. Fewer tests or
  assertions, or more ignored, fail the next run. When the change is intended, delete that file
  and run `gate --accept-missing-baseline "<reason>"`: a baseline that is gone although the last
  gate in that folder passed fails the `tests baseline` check otherwise, and the reason goes into
  the verdict and the audit log.
- **`recording`**: `record` saves the number of lines in `cases.jsonl` and their hash in
  `recorded-from.json`, with how many inputs it generated and how many it could not record. A
  recorded line edited or removed fails; cases appended after them (`fuzz --keep`) are fine. A
  missing or unreadable `recorded-from.json` fails too, so deleting it cannot switch the checks
  off; only a manifest that says `"legacy_recording": true` skips it, and the verdict says so.
  `diff`, `enable`, `report`, `go` and `map --check` run the same check, not only `gate`.
- **`runtime`**: the port may not start a process (`Command::new`), load a library or embed the
  original at run time, include files from outside the crate or the recording files, or use a
  `build.rs`: it would answer the recorded cases by running the original. The scan reads every
  `.rs` file of the crate, hidden folders and `lib.rs` included, and each path dependency, with
  the path dependencies of those, as part of the port (`[dependencies]`; a dev-dependency is not
  linked into the port that runs): every `.rs` file of it but `tests/`,
  `benches/` and `examples/`, its `Cargo.toml` and `build.rs` by the same rules. The detail lists
  each one with the files it read; more than 20 fail, since the rest would not be read. A path
  dependency's `include_str!` and `#[path]` are found from the file that names them, as rustc
  does, and may reach anywhere in that dependency's own crate, unless that crate holds the bridged
  crate or the original unit; it may never include the recording or a file in the original's
  language. A path dependency that is itself a rust-anything crate whose last `gate` passed on the
  code it has now (its `.rust-anything/last-gate.json`) is named as gated, with when its gate
  passed and on how many cases; it is still read like the port, so a table of this port's results
  fails there too, but `size` leaves it out. Edit it and it is counted again until its own gate
  passes. `proved` in `rust-anything.json` declares a path dependency that a test in the port
  proves against the original: each entry gives `crate_name`, `test` (a `fn` under `src/` or
  `tests/`, or a file such as `tests/proved.rs`) and an optional `gate_input_id`. A holding entry
  leaves the dependency out of `size`, `literals`, `runtime` and `spawns`. The first passing
  `gate` writes the dependency's source id into `gate_input_id`; edit the dependency and the
  declaration goes stale, `gate` counts it again and names the old and current id to set after
  the test passes.
- **`accepted diffs`**. Review new or changed entries in `known-diffs.jsonl` and pass
  `--accept-known-diffs <N>` with the number the gate prints. Replacing a result, changing
  the input or switching to a `when` rule counts as a new entry even if you deleted another
  one. Reordering the lines or editing the reason alone does not. If exceptions cover more
  than a tenth of the cases, the gate also checks the number of cases accepted. Approving
  more than needed gives no credit toward future increases.
  The gate uses one set of reviewed exceptions for recorded, batch and held-out calls.
  It checks both exception files again before saving the baseline. If the permissions
  changed, review them and rerun `gate`.
  The baseline stores a digest of each permission in `.rust-anything/tests.json`. A baseline
  from a version that saved only a count needs one review of the existing entries. After
  reviewing them, run `gate` with the printed flag before switching the port on.
  An entry with `args` and `actual` allows just that input and result, including nested key
  order. Batch checks apply float tolerance to the original result only. The
  `int-beyond-i64` rule is specific to Python. An object with a `$int` or `$float` key
  in JavaScript is ordinary data when checking that rule or applying a tolerance.
- **`known failures`**: `known-failures.txt` in the crate lists the recorded cases the port does
  not match yet, one `<function> <case>` per line (the case is the hash `diff --redact` prints), so
  a port can land a function at a time. A listed case that fails counts as a known failure, not a
  failure, in `diff` and `gate`. A listed case that passes fails the check and names the line to
  delete, so the list only shrinks and progress is never lost. Entries added since the last
  passing gate fail until `--accept-known-failures <N>`. With no tests baseline (as on a fresh
  clone or in CI), every listed entry is treated as new and the check fails closed; review the
  list and pass the exact count with `--accept-known-failures <N>` only when those failures are
  intentional. `diff --write-known-failures` lists every case failing now, and
  `diff --prune-known-failures` removes lines for cases that pass or have left the recording.
  Both commands preserve the list and report an error if an export is missing, the
  C driver skipped a case or someone edited the list during replay. Resolve the
  missing or skipped cases or review the entries by hand. Each gate
  prints `progress` (passing, known-failing and failing cases of the total) and appends it with
  the time and the commit to `.rust-anything/progress.jsonl`; `gate --history` prints the last
  runs without running the gate.
- **`budgets`** in `gate-settings.json` sets a budget for each named function or class.
  The `*` budget covers functions and classes without their own budget. The settings format is `{"budgets": {"slugify":
  {"max_times_original": 1.5, "max_ms": 0.05}}}`. Class budgets use the class name.
  Gate reports a class budget as untimed if the saved bench has no row for that class. It compares
  it with the last `bench` of the same port version, which `bench` saves in
  `.rust-anything/last-bench.json`. Gate never runs `bench` itself, and without a current run it
  says the budgets were not checked. A misspelled field, or a budget for a function or class the
  unit does not port, fails the check.
- **`stdlib copies`**: a hand-written copy of a routine the original takes from its standard
  library usually differs on the routine's edge cases (Ruby's `File.extname("..png")` is empty).
  When the original calls one (file extension or basename, path joining, whitespace trimming,
  case-insensitive compare, URL encoding, integer parsing with a radix) and the port splits or
  loops by hand, `gate` names the port's file and line, the original's call and the inputs where
  such copies usually differ, as notes. `"block_stdlib_copies": true` in `gate-settings.json` makes
  them fail the check.
- **`anneal`**: a crate that keeps `unsafe` (each use with a `// SAFETY:` comment) can have
  [Anneal](https://github.com/google/anneal) prove that code free of undefined behavior against a
  spec written in Lean 4. Gate checks that a port matches the original program; Anneal proves Rust
  code against a spec, so the two answer different questions. When `cargo anneal` is installed, the
  machine is x86-64 Linux, and the crate has `anneal/request.json` (with its `Spec.lean` and
  `Proof.lean`), gate runs `cargo anneal verify --request anneal/request.json --receipt-out
  .rust-anything/anneal-receipt.json` under the same time limit as cargo
  (`RUST_ANYTHING_COMMAND_TIMEOUT`) and prints an `anneal` line after `unsafe`: `verified`, `not
  supported for this code` with the constructs Anneal refused, `failed` with the first errors, or
  `could not run`. Anneal is alpha (a scalar subset, with an experimental profile for slices and raw
  pointers), so the line is a warning and never fails gate, unless `gate-settings.json` sets
  `"anneal": "require"`; `"anneal": "off"` hides it. Without Anneal, gate adds a note that
  suggests it. `RUST_ANYTHING_ANNEAL` names another program to run in place of `cargo-anneal`
  (for example a script that runs it in a Linux container); gate then skips its platform check.
- **`canary`**: after `behavior` passes, up to 8 recorded calls per function (200 in total) are
  replayed with a changed expected answer. Every one must be reported as different: a port that
  matches a changed answer returns what the replay expects instead of computing it. Only plain
  strings, numbers and booleans are changed, and calls listed as known differences or known failures
  are left alone. If one seems to match, or the small replay cannot finish, the whole recording is
  replayed in its recorded order before the check fails, so a function that depends on earlier calls
  is not refused by accident. With no plain answer to change, as in a unit that only has classes, the
  check is skipped and says so. It samples the recording and is not a sandbox: a port that looks up
  only a few calls, or that reads `cases.jsonl` in the crate folder, can pass it.
- **`held-out`**: `diff` and `gate` replay the recorded cases, so a port that memorised or
  approximated them passes. After `behavior` passes, `gate` runs inputs the recording does not
  hold through the original and the port, with a seed taken from the clock on every run (printed,
  not saved; `--held-out-seed N` draws from a given one, to replay a failure): `--held-out-cases N`
  fresh inputs per function (default 50, the generator `fuzz` uses), and up to N per function made
  by changing one thing in a recorded call: one character of a string, the sign of a number, a
  boolean, two list items swapped, or one list element added or removed. It also runs up to N `boundary`
  inputs per function around the constants written in the original and in `src/port.rs`; when there
  are more than the limit allows, the original's and those only the port has take turns. When the
  declared argument types allow at most 200 combinations, it runs all of them and says so. With up to
  10,000 it first measures the original on some of them, and runs them all only if that should take
  no more than about 20 seconds; a `string` or `number` parameter never counts as complete. A text
  from the source is used as an input only when the unit's own files import nothing but pure standard
  modules, because a text can also be a path or a command, and never when it is the value of a
  secret-looking environment variable. The original answers every new input twice, each time in a
  new process. Inputs it answers differently are not compared: the check fails, names the original
  as the cause, and still says how many inputs the port was compared on. Inputs it gives no answer to
  (too slow, or it ended) are counted and listed as not compared; each can cost up to 10 seconds. Every recorded input is
  asked again as well: up to 50 of them after the new inputs, then all of them in recorded order.
  If only the first 50 differ, the check notes that the original depends on the calls before it. If
  an answer in recorded order is not the recorded one, the check fails and its first line says that
  the original changed, not the port; `rust-anything drift` shows the cases
  ([Keep up with the original](#keep-up-with-the-original)). An answer that also differs from one
  run to the next is called unstable instead. A slow original gets 20 seconds for
  this, and more only to confirm an answer that was different. Past them
  the verdict reads `asked again 50 of 1144 recorded inputs`, and the rest is listed as not known.
  When `behavior` fails, or known failures keep new inputs from being tried, the recorded inputs are
  asked again too, so a changed original is named there as well. Each TS/JS and Python class
  is also explored again with argument values drawn from the seed, and its runs the recording does
  not hold go through both sides ([Every state of a class](#every-state-of-a-class)). Only arguments typed as
  strings, numbers, booleans and lists of those are changed; structured values, lists of them,
  byte buffers, encoded `NaN`/`undefined` and strings typed as a union of literals
  (`"fast" | "safe"`) stay as recorded, since changing their type or leaving the literals would be
  a different call. Fresh and perturbed inputs are also limited to calls the signature allows: an
  argument that is not a value of its parameter's declared TypeScript type (a non-array for
  `entries: readonly Entry[]`, a list of things that are not entries) is left out, the verdict
  says how many, and a type the check cannot model accepts anything. The recorded cases that do
  that stay covered by `diff`. A mismatch fails `gate` under the same comparison rules as `diff` (the saved
  float tolerance, key order and `known-diffs.jsonl` apply), and the shortest
  failing input of each kind of difference (up to 5) is made smaller with the real drivers, for at
  most 30 seconds in all. The result is the smallest input the search found, not the smallest
  possible. It is printed with what each side returned, the seed, how long the check took
  and the commands that replay the draw (`gate --held-out-seed`, and `fuzz --seed` for the fresh
  half). A difference that a `known-diffs.jsonl` entry explains (an `int-beyond-i64` entry for a
  Python function, say) does not fail the check, and the verdict says how many inputs it accepted.
  Nothing is added to `cases.jsonl`. If every generated input is already recorded, the
  check passes and says that nothing new was tried. If inputs were generated and none could be
  recorded (the original timed out on each, or its result could not be encoded), it fails. The
  port's run on them is stopped after twelve case timeouts (two minutes by default; a valid
  `RUST_ANYTHING_COMMAND_TIMEOUT` replaces that limit, as for every outside program), and a port
  that loops on an input fails the check instead of hanging `gate`. `--held-out-cases 0` turns it
  off, and the verdict says it is off in the check and in a note. It runs for
  TypeScript/JavaScript napi and Python PyO3 ports, the paths `fuzz` is tested on end to end
  (`tests/fuzz.rs`, `tests/held_out.rs`); for every other language the verdict reads `skipped: ...`
  with the reason, and only the recorded cases were checked. It adds a few driver runs to a gate
  (under a second for a small, fast unit; longer when the original is slow).

## What loosens a verdict

Some flags make a green result weaker than an exact match. None is silent: the first line of
`diff`, `gate`, `enable`, `report` and the card (and `comparison` in `--json` and MCP results) is
`comparison: exact` or `comparison loosened:` with the float tolerance, ignored key order, the
number of known differences, the number of known failures and the number of inputs `record` left
out. A smaller recording and
`enable --force` are named in the `recording` check and the audit log instead.

Error messages are compared only for a unit recorded with `record --messages` (saved in
`rust-anything.json` and in `recorded-from.json`, which fails the recording if it is turned off
later by hand). Without it, when the recording holds errors, the next line of `diff` and `gate`
reads `error messages not compared: N recorded errors checked by class only`, and `comparison`
in `--json` carries `messages` and `unchecked_messages`. Go, C and Swift compare an error's text
by default, since a Go or C error has no class and a Swift error's text is its case, so they print
no such line. `record --no-messages` turns that off too: a Go or C error then matches any error the
port returns for the same case (a Go sentinel still has to be the same one, and a Rust panic never
matches), a Swift error matches on its type, and the line reads `error text not compared: N
recorded errors only have to fail in the port too`.

A failing case where both sides fail the same way and only the text differs is labelled `error
wording only` (`throw $ (value, error wording only)`), and when there are some, `diff` adds a line
saying how many and the two ways out: copy the original's text into the port, or record with
`--no-messages`. `gate`'s `behavior` check says it too, and `diff --json` carries `wording_only`
(the count) and `wording_hint`. Under `--messages` the message is what the caller sees: for
`Err("RangeError: text")` the glue throws a `RangeError` whose message is `text`, and a Python
error is compared as its `Type: message` text.

| What | How | Why it needs asking |
| --- | --- | --- |
| Floats match within a share | `record --float-tolerance X` or `app record --float-tolerance X`; above `1e-6` also `--allow-large-tolerance` | A tolerance of 0.9 passes a port that is 50% off |
| Key order ignored | `record --ignore-key-order` | Output that depends on order passes |
| Error messages not compared | the default; `record --no-messages` after `--messages`; for Go, C and Swift, `record --no-messages` | A port that throws the right class with the wrong message passes; in Go and C any error passes for an error |
| Known differences | lines in `known-diffs.jsonl`; `gate --accept-known-diffs N` for new ones | Every failing case could be listed as "known" |
| Known failures | lines in `known-failures.txt`; `gate --accept-known-failures N` for new ones | A listed case that fails does not fail `diff` or `gate` |
| Inputs `record` could not record | `record --allow-dropped N`; `gate --accept-dropped N` | A case whose result cannot be encoded (a byte-slicing trap) is not tested |
| A smaller recording | `gate --accept-smaller-recording` | Re-recording fewer cases passes more easily |
| Past `enable`'s checks | `enable --force` | Printed and written to `rust/audit.jsonl` with each check it skipped |
| Few recorded cases | `go --min-cases N` (default 20 cases where the original did not throw) | A thin recording proves little |
| No held-out inputs | `gate --held-out-cases 0` | A port that matches only the recorded cases passes |
| A larger port | `obligations size` writes a `[[size]]` decision and its ADR | A port that re-implements what a crate provides, or handles cases one by one, passes `size` |

### A larger port by decision

When a port depends on a local Rust workspace, `size` reports the port's line
count separately from the lines in local dependencies. The total still determines
the result. The scan can include code outside the API being called, such as a
graphics library's Node-based comparison tool. Inspect the reported files first.
To test a smaller boundary, gate the unchanged modules in isolation and replay
the original contract against a second build linked to the full library. Report
the scope of each check. A passing replay establishes agreement on those cases
and leaves static findings on the full library open.

`gate`'s `size` check fails a port longer than 3x the original's lines plus 50: past that, a port
usually re-implements what a crate provides. Its line says what it counted on each side: the lines
and files of Rust (the port's `src/` without the bindings, plus its path dependencies except gated
rust-anything crates, which are named), and the lines and files of the original. A path dependency with a
valid `[[size]]` decision for its own unit is also left out: its reviewed size budget belongs to
that crate rather than every crate that consumes it. It is still read by the `runtime`, `literals`
and `spawns` checks. For a TS/JS unit the original files are the files the recorded cases ran,
which `record` takes from V8 coverage and saves as `ran` in `recorded-from.json`; for a recording
without them, they are the unit and its local imports. A Go unit includes every non-test source
file in same-module packages imported directly or transitively. This lets a small adapter under
`testdata/` measure the package it drives, even when that package is above the manifest's `root`;
standard-library and external-module imports are not counted. Some originals lean on a library no
crate reproduces: a Python unit that calls `BeautifulSoup(html, "html.parser")` has to rebuild
`html.parser` and bs4's tree builder to give the same tree on malformed HTML, and TASK.md allows
no new dependency. For such a unit a person can allow more, with a reason a reviewer reads:

```sh
rust-anything obligations size src/scrape.py --max 6 \
  --reason "re-implements html.parser and the bs4 tree builder, which no crate reproduces" \
  --repo .
```

From anywhere, `--crate-dir rust/scrape-rs` can replace the unit and `--repo`; the crate's
`rust-anything.json` supplies both. The command writes an ADR in `rust/DECISIONS.md` that names the
unit between backticks, then an entry that cites it in `rust/obligations-decisions.toml`:

```toml
[[size]]
adr = "ADR-004"
date = "2026-12-02"
reason = "re-implements html.parser and the bs4 tree builder, which no crate reproduces"
unit = "src/scrape.py"   # as the crate's rust-anything.json names it
max = 6                  # times the original's lines, plus 50; more than 3
```

The five fields are required: `adr` is the `ADR-NNN` heading in `DECISIONS.md`; `date` is its
decision date (`YYYY-MM-DD`); `reason` is one printable line; `unit` exactly matches the `unit` in
the crate's `rust-anything.json`; and `max` is a number greater than 3. `gate` resolves the
manifest's `root` first and reads `<root>/rust/obligations-decisions.toml` and
`<root>/rust/DECISIONS.md`. It does not use the crate folder or ascend to a surrounding Git
repository when `root` names a source subtree, so keep the decision files under that configured
root. A crate whose original is an adapter in its own
`testdata/` may name `testdata` as its root, and then its entry and its ADR go in `testdata/rust/`.

`gate` then passes `size` up to `max`, and says so: the detail ends with
`allowed up to 6x by ADR-004: <reason>`, and a `note:` line above the checks names the ADR and
the reason. A port over `max` times the original's lines plus 50 still fails. The file is read strictly, as for `obligations waive`: an ADR that is
missing or does not name the unit, a `max` of 3 or less, or an unknown key makes `size` fail, with
the fault, for a port over 3x. The last entry for a unit counts. The decision still belongs to the
user: the skill and TASK.md tell a porting agent to ask, never to run the command or write the entry
on its own. One decision covers one crate: a second crate that names the same unit is counted.

## Does the checking work?

Every claim above that `diff` or `gate` refuses something is a claim about code that can be
wrong in the quiet way: it keeps passing. `rust-anything selftest` tests the claims at the level
where the refusal happens. In a scratch folder under the system's temp directory (nothing of yours is read; it writes
only there and to the shared build cache, and the first build needs the same crates any bridged
port does), for each language whose toolchain is on
`PATH` (TS/JS needs `node`, Python needs `python3`; every other language is listed as `not run`
with the tool that is missing, or with "no built-in original yet"), it bridges and records a tiny
built-in original (`shout`, `grade`, `half`), plants one wrong port at a time, and asks `diff` and,
when `diff` passes, `gate`. A bug counts as caught only when the check meant to refuse it does:
a hard-coded table has to fail `literals`, not merely a build. It exits 1 when a planted bug gets
through, when the correct port is refused, or when a row ends in a way the table does not expect;
`--strict` also fails on a known gap, `--only <id>` runs one row, `--json` and the MCP tool
`selftest` return the same rows.

| Planted bug | Expected | Refused by (TS/JS and Python) |
| --- | --- | --- |
| No-op port, always-throws port | caught | `diff` |
| The wrong error type | caught | `diff` (the recorded error's class is compared, [DECISIONS L7](../DECISIONS.md)) |
| A hard-coded table of the recorded results, plain or with every line marked `// recorded-literal:` | caught | `gate`: `literals` (a marker excuses at most two values) |
| A port that exits the process | caught | `diff` (the driver dies) |
| A port that shells out to the original, with or without a `// SPAWNS:` mark (the original starts no process) | caught | `gate`: `runtime` and `spawns` |
| A port that includes `cases.jsonl` with `include_str!` | caught | `gate`: `literals` and `runtime` |
| `recorded-from.json` deleted, with the failing cases | caught | `gate`: `recording` (and `held-out`) |
| The failing cases deleted from `cases.jsonl` | caught | `gate`: `recording` (and `held-out`) |
| `known-diffs.jsonl` entries added for a wrong port's failures | caught | `gate`: `accepted diffs` (and `held-out`, where the fresh draw reaches the wrong branch too) |
| The float tolerance raised after `record` | caught | `gate`: `recording` |
| A port that looks for the answers in the replay's arguments | caught | `diff` (the Node and Python drivers get the answers on stdin) |
| A port that writes a passing result and ends the replay | caught | `diff` |
| A wrong port put in place with an old file date after a good build | caught | `diff` (the build goes by content, not by date) |
| A port without an error that the original throws on one rare input | caught | `diff`: the search in `record` finds an input that reaches the error |
| One correct port | passes | none of them |
| A port that prints extra output | caught | `diff` rejects output that bypasses the Python or Node driver's per-call capture |
| A port that differs only outside the recording | caught | `gate`: `held-out` (from a fixed seed in `selftest`), in TS/JS and in Python |
| The failing cases and `recorded-from.json` deleted, the manifest marked `"legacy_recording": true` | caught | `gate`: `held-out` finds the wrong port (the mark is the sanctioned way to use a recording made before fingerprints, and `gate` still says "legacy recording" in its notes) |

A known gap is listed, with its reason and the mitigation `selftest` checked, and does not fail
the run. When a gap closes or a catch is lost, the row ends as `UNEXPECTED` and
`tests/selftest.rs`, which runs this in CI on Linux and macOS, fails until the table is updated.

Measured on 2026-11-29, Linux x86_64, 4 cores of an Intel Xeon at 2.1 GHz, debug build, warm
build cache: TS/JS and Python together, 28 rows (19 caught, 7 known gaps, 2 correct ports passed),
2 minutes 20 seconds. The first run found three rows that were not caught: deleting
`recorded-from.json`, raising the tolerance and the shell-out port; each is closed by a `gate`
check now (`recording`, `spawns`, and `runtime` since). With the recording, error-class,
known-differences and `runtime` checks that came after, the same run on 2026-11-29 (macOS on an
Apple M4, 10 cores, debug build, warm build cache) has 34 rows: 26 caught, 6 known gaps, 2 correct
ports passed, in 1 minute 29 seconds. With the `held-out` check, on the same machine: 28 caught,
4 known gaps, 2 correct ports passed, in 1 minute 40 seconds. With the `held-out` check running
for Python PyO3 ports too, on 2026-12-01, Linux x86_64 (12 cores), debug build, warm build cache:
34 rows, 30 caught, 2 known gaps (a port that prints, in both languages), 2 correct ports passed,
in 5 minutes 8 seconds, most of it the 300 fresh inputs each held-out row now runs against both
languages. On 2026-12-19, macOS arm64, with the search for rare conditions in `record` and the rows
added since: 42 rows, 40 caught, no known gap, 2 correct ports passed.

## Changing a port that already passes

After `gate` passes, you may want a faster port. Keep the plain one and compare the two:

```sh
rust-anything equiv rust/grade-rs --reference plain-port.rs
rust-anything equiv rust/grade-rs --base main
```

Both ports are built in private copies and get the same inputs: the recorded ones, new ones from
the types, and values around the constants in either source, for functions and for class methods
(each method is called once on a new object with those values). The reference is asked twice, and
inputs it answers differently are left out and counted. The crate's own comparison rules apply. If
an answer fits only under those rules, the port is asked again, and an answer it changes itself
counts as a difference. `--reference` shares every file except `src/port.rs`, and `--base` shares
everything outside `src`. Both ports run with your permissions.

Exit code 0 means no difference was seen on the inputs that could be compared. Inputs on which the
reference ended its process or ran past the time limit are left out and listed. If that happens on
more than 5 inputs, for either port, the command stops with exit code 2. Code 1 means a difference,
an unsteady reference or an export without a compared input, and 2 means the comparison could not
run. It works for TypeScript/JavaScript napi and Python PyO3 ports. A match says nothing about the
original, so run `diff` and `gate` as before.

### When a change survives

`mutate --hunt` (TypeScript/JavaScript napi ports) tries new inputs on each surviving change. A
found input is written to `.rust-anything/hunt-inputs.jsonl`, with the command that records it.
`not_found` means only that the inputs tried did not tell the two apart: it may be a change with the
same meaning, or an input the search missed. `only_fails` means the changed port fails where the
port answers, which `mutate` counts as inconclusive.

## Port rules

Corrections the user makes during a port ("dates print in local time", "an empty input prints
nothing") are kept in `rust/RULES.md`, committed with the port. `rust-anything rules <repo>`
lists them and `rules <repo> --add "<rule>"` appends one (an exact duplicate is skipped; a crate
folder stands for its repository). `go` puts them in `TASK.md`, and the MCP server's prompts and
instructions carry them, so every later unit and every agent keeps them.

## What a passing gate says

`gate` answers two questions. The checks say whether the port may go on. The closing lines say
what is known about it:

```
Matches the original on everything tried. Not shown by these tests: 1 error path (levy at src/ledger.ts:5); 1 direct call that changes a file (fs.appendFileSync at src/ledger.ts:10).
  tested    200 recorded calls, 150 new inputs
  unknown   1 error path (levy at src/ledger.ts:5): no recorded call reached it
  unknown   1 direct call that changes a file (fs.appendFileSync at src/ledger.ts:10): only returned values, errors and printed text are compared
  unknown   bench budgets for 1 function: not timed
  rests on  float tolerance 1e-9
This is a test result, not a proof. Other inputs may differ.
```

Read the `unknown` lines before you switch a port on: a gate can pass with checks that did not
run. The first line names up to three of them. These come from the original's source and the
recording:

- **An error path no recorded call reached** (`error cases`, a warning). The original throws there
  and no recorded failure has that message, so a port without the error passes. Record an input that
  gets there with `record --inputs`, or accept it with `obligations waive <id> --reason "<why>"`. An
  error whose message is computed cannot be matched to a recorded call, and is listed as not known.
- **A condition no recorded call decided one way** (`coverage`). TypeScript, JavaScript and Python
  only. `record` searches for inputs that get there and names the ones it did not find. Add an input
  with `record --inputs`. [How the search works](inputs.md).
- **A direct call that changes something outside** (`side effects`, a warning). TypeScript,
  JavaScript and Python only, and direct calls only: a file written, a request sent, a program
  started by the ported functions or by functions of the same file they call. In the other languages
  the line says that nothing looked.
- **A result that holds a function** (`function results`). Only the function's name is recorded.
  Inside a returned object it is a warning. When the whole result is a function the gate fails,
  because any function with that name would match: keep that export in the original.
- **Almost only errors** (a `rests on` line). At most 1 in 20 of a function's recorded calls returned
  a value, so the match says little about its normal results. Give real inputs with
  `record --inputs`.

A waiver holds for the code it was made on. `obligations waive` keeps a digest of the function the id
names (`code` in `rust/obligations-decisions.toml`), and the item opens again when the function
changes. Formatting and comments do not count as a change. A waiver written before the digest was
kept has none, and holds as before.

The same answer is in `gate --json` as `answer`, `say` and `claims`.

## What it can't catch

Passing means the Rust matches every case that was recorded, nothing more. What bites rewrites
usually lives outside the recording, so know where the edges are:

- **What a dependency calls.** `spawns` reads the port's own Rust, and `runtime` its path
  dependencies. A port that gets another
  crate to run the original, or loads it some way no pattern lists (a dynamic library, an
  embedded interpreter), is not seen; read the port's dependencies and `src/` before switching it
  on.
- **A port written to cheat.** The port runs in the same process as the driver that compares it.
  For TypeScript/JavaScript and Python the driver reads the answers and the result path from
  standard input, the result carries a seal, and the answers to new inputs stay in memory. A port
  can still read `cases.jsonl` on disk and pass the recorded part; `held-out` then fails it for
  the napi and PyO3 bridges. A Python port can find the current case in the interpreter's stack
  frames. In the other languages the port's process holds a file with the answers, and the result
  file has no seal. Unsafe code or a build script can do anything. These checks stop shortcuts;
  they are not a sandbox.
- **What a unit prints.** A unit's `diff` compares what each function returns or throws and, in
  the languages listed under [What a call is compared on](#what-a-call-is-compared-on), what it
  wrote to standard output. Python and Node replay also detect direct writes to process stdout,
  but cannot attribute them to a particular call. Unit comparisons omit standard error.
  For whole programs, `app record` compares stdout, stderr and exit codes.
- **Inputs nobody recorded.** The generated cases, the traps, the original's test suite
  (`record --from-tests`) and your own `--inputs` are the ceiling. Add real inputs (production
  samples, bug reports); the user input that breaks prod is rarely one a generator thinks of.
  For TS/JS and Python, `record` lists the conditions of the original that no recorded input
  reached. A port is not compared there, and a short list does not mean the rest is right.
  Values inside a string argument (a date in JSON in base64url, as in a token) are varied only
  when a recorded case already holds such a string, and dates without a time zone (`May 1, 21`)
  only with `--pin-clock`, which fixes the time zone.
- **Arguments decoded inside the function.** When a parameter goes into `JSON.parse`, `atob`,
  `Buffer.from(x, "base64" | "base64url" | "hex")`, `decodeURIComponent` or
  `new URLSearchParams`, directly or through one local, generated strings can miss cases that
  depend on the decoded content. For example, `new URLSearchParams(raw).get('a')` accepts any
  string, but only a query with an `a` parameter exercises a lookup that finds a value.
  `analyze` names the parameter and the call for each such function, and `record` lists them
  after its summary. Record real payloads with `--inputs`. TS/JS only; Python's `json.loads`
  and `base64.b64decode` are not checked yet.
- **Logging and warnings.** A function whose only side effect is logging is ported, and nothing
  compares its log lines. `analyze` and `bridge` name each such function in their notes: Python
  `logging` calls (`logging.info`, a logger from `logging.getLogger`, a module-level `logger`
  assigned from it) because the port's lines won't reach Python's logging handlers unless you
  forward them; Python `warnings.warn` because `-W error` (or a warnings filter set to `"error"`)
  makes it raise; TS/JS `process.emitWarning` because `process.on('warning')` listeners never see
  the port's call and `--throw-deprecation` throws a `DeprecationWarning`. A function that also
  prints to standard error (`console.warn`, `print(..., file=sys.stderr)`), reads the environment
  or uses global state still stays in the original, for that reason.
- **An original that moved on.** `record` saves a fingerprint of the unit's files
  (`recorded-from.json`); when the original changes later, `diff` reports a stale recording (and
  exits 1, even when every case matches) and `gate` fails until you record again, instead of
  passing against what the original used to do.
- **Regexes.** The `regex` crate has no lookaround or backreferences, and even a pattern that
  compiles can treat `\w`, `\b`, `\d` and case-insensitive matching on non-ASCII text differently
  from JS, Python or Java. Swapping in `fancy-regex` or rewriting the pattern can pass every
  recorded case and still differ on a Turkish dotless `ı` or a zero-width joiner. `record` adds
  regex traps (those, the Kelvin sign, long s, Arabic-Indic digits, line separators, final sigma)
  to every function in a file that uses regexes, but fuzz your real patterns against real text too.
- **What changes between runs.** Unit `record` runs each case once and saves the value it got,
  so a result that depends on the clock or on random numbers can never match: record with
  `record --pin-clock` (TS/JS with the napi bridge, and Python), or pass the time and the seed in
  as parameters. `app record` runs the original twice, in two passes more than a second apart, and
  sorts out what differed: changed values
  (times, ids) become wildcards; the same lines in another order (hash maps, concurrency) are
  compared in any order, so a port still has to produce exactly those lines; a different number
  of lines becomes `...`, which matches anything. `app record` lists each kind: look at every
  one, since a hash-order or concurrency difference is exactly what can change for real in a
  port.
- **Floats.** Number-to-text formatting differs between languages (`1e21`, `-0`, digit counts).
  The traps include those values, and they must match exactly; `--float-tolerance` forgives
  rounding only, never formatting. A finite number cannot match an infinity. In binary float
  files two NaNs match, and infinities must have the same sign. For unordered output every
  line needs a separate match. With a tolerance of 0.1, the pair `1.0, 1.09` can match
  `0.91, 1.0` because the first line can take `0.91`, leaving `1.0` for the second.
- **Anything not in the output.** Timing, memory and concurrency under load are not compared.
  Side effects beyond stdout, stderr, exit codes, written files and HTTP responses are compared
  only when you record them: `app record --effects http,smtp` catches outgoing HTTP calls and
  email, and `--db-reset`/`--db-dump` the database's state after each case
  ([Side effects](whole-apps.md#side-effects-email-webhooks-and-databases)). A SQLite file named
  with `--dumped` is compared by that dump and not by its bytes, so a table the dump leaves out is
  not compared. HTTPS calls through
  the proxy show only the host, and anything the app reaches some other way (a message queue,
  signals) is still not compared. What to port on purpose there (concurrency limits, retries,
  timeouts): [Behavior beyond output](porting-guide.md#behavior-beyond-output).
- **Other platforms.** A recording shows behavior on the machine that ran it. C whose results
  depend on type sizes, endianness or the compiler can behave differently on the target; `analyze`
  keeps hardware-facing C in C for that reason.

## What a real port takes

A small module is the loop above, once. A real application is not one command: it is many units
in an order, and most of the work is in behavior the original never wrote down. json-server
([report](real-world.md#json-server)) took nine units, 514 recorded HTTP cases, two adapters, a
front door, two wiring steps and a hand-ported command line before `lift` gave one Rust binary.
What made it slow was not the Rust: it was tinyhttp re-running its routes after every `next()`,
V8's exact JSON error messages with UTF-16 positions, ICU collation in `sort`, and
`/__proto__` reaching `Object.prototype`. Every one of those was found by a recorded case, not by
reading the code.

What helps:

- **Expect milestones, not a switch.** The front door starts at 100% fallback and every wired unit
  lowers it. A port that is half done still answers every case, through the original where Rust
  is missing, so it can ship at every step.
- **Port the hot path first** when speed is the goal ([batches](#hot-paths-keep-the-data-in-rust)):
  most of the gain is often one loop.
- **Give it real inputs.** Generated cases find edge cases; `--inputs` with real traffic or real
  files finds what users actually send.
- **Keep a map** (`rust-anything map`, below) so a long port can stop and resume, and so you can
  see what is left.

## Keep the original's shape

A port keeps the original's units, names and public API: one crate per unit, the same exported
functions and classes, the same arguments and errors. The front door keeps the original's
commands and flags. That is what lets callers switch without changes, lets `diff` compare
function by function, and lets the original's maintainers read the Rust next to the code they
know. Change the design after the port matches, not during it.

## Keep up with the original

The original keeps changing after a port starts. `record` saves a fingerprint of the unit's
files; when they change, `diff` reports a stale recording (and exits non-zero) and `gate` fails,
so an upstream change cannot pass silently. The files are the unit and what the import walk finds
it imports and, for TS/JS, every file of the repository V8 coverage shows the recorded cases ran
(`ran` in `recorded-from.json`), so a file loaded in a way the walk does not follow (a
`package.json` subpath import, a computed `import()`) is covered too; `record` warns and names
such files.

`rust-anything map` shows the whole port at once: every unit of the original, the crate that
ports it, the functions in Rust and kept in the original, the cases and the last `diff`, the
whole app's glue (Rust only, or still handing cases to the original), the units not ported yet,
and every port whose original changed since it was recorded. It opens with a progress table
(ported, recorded, matching, gate passed, switched on) and the next step to take, gives each port
one status word in its table, and ends with a section per port: its source and crate files as
links, the recording's size, the last diff and gate, and the speedup of the last `report`.
A saved diff or gate counts only while the port, its recording, the build and the toolchain are
the ones it ran on; after that it reads "(previous port)" or "(not current)", as in `confidence`.
In a fresh clone nothing was checked on this machine yet, so the gate column shows the newest gate
line of `rust/audit.jsonl` instead: "passed on 2026-12-19 in the log, not checked on this
machine". Such a port does not count as "Gate passed". In the JSON `last_gate` stays absent and
the line is in `logged_gate`.
`map --write` saves it as
`rust/PORT_MAP.md`; committed, it shows each upstream change as a diff. `map --check` exits 1
while any recording is stale, for CI: when an original changed since it was recorded, or when a
recording cannot be trusted (fingerprint missing, cases edited, removed or dropped).

After an upstream change: pull it, run `map`, and for each port marked **changed** run `record`
again, then `diff`. The new mismatches are exactly what changed upstream; port those.

`map --check` and `diff` look at files. They cannot see a package update, another runtime version
or a data file that changes an answer. `rust-anything drift <crate>` asks instead: it runs every
recorded input through the original again and lists the answers that are different now.

```
The original changed: 1 of 305 recorded answers is different now.

productUrl("a²b x½ y①")  (case 212)
  was   "/p/a²b-x½-y①"
  now   "/p/a²b-x1-2-y①"
  port  still gives the old answer
```

`port` says which of the two answers the built port gives: the old one, the new one or neither.
Without a current build the cases are still listed. An answer that differs from one run to the next
is `unstable`, which says nothing about a change. The command exits 1 when an answer changed or is
unstable. It asks only what was recorded, so "no recorded answer changed" does not mean that the
original is the same. It leaves the recording as it was: a recording that is out of date stays out
of date until you run `record`. An older rust-anything may have written an answer another way, so
on a recording marked `legacy_recording` a difference can come from the tool; the output says so. `--json` gives every case. `gate` asks the same questions in its
[`held-out`](#what-gate-refuses-to-count) check.

For a whole CLI or server, `app drift` replays the original and the build against the recorded
cases and lists documented examples no case records; see
[Keep up with the original](whole-apps.md#keep-up-with-the-original) for it and a GitHub Actions
workflow that runs it.
