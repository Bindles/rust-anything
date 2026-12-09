# Changelog

## Unreleased

- `bridge` reads the machine's state through every call the effects scan knows: C's `getppid`,
  `getgid`, `geteuid` and `getegid`; C#'s `Dns.GetHostName`, `Process.GetCurrentProcess` and
  `Path.GetFullPath` (also written `System.Net.Dns.GetHostName`); PowerShell's `Get-Culture`,
  `Get-UICulture`, `Get-TimeZone`, `$PSCulture` and `$PSUICulture`; and PHP's `$GLOBALS`, whose
  lines `analyze` also lists as state outside the arguments (#1925, #1926, #1928, #1929).
- A PowerShell cmdlet or function name matches only where it ends: `Get-DateFormat` is not
  `Get-Date` and `Get-LocationLabel` is not `Get-Location`, so both functions bridge (#1924).
- Ruby and PHP read a literal default with `_` or a radix prefix (`1_000`, `0xff`, `-0b11`,
  `0o17`) as an integer, and a float with `_` (`1_000.5`) as a number (#1927).
- Java and Kotlin see a print through a method reference (`System.out::println`,
  `System.err::println`, `Throwable::printStackTrace`), so `bridge` keeps that function;
  standard-output references are recorded and compared by `diff` (#1998).
- Swift reads a raw string (`#"..."#`, `##"..."##`, `#"""..."""#`) by its own rules: a quote
  closes only with the same number of `#`, only `\#(` is code, and block comments nest. A print
  after a raw string is no longer hidden (#1996).
- `app shadow` on a folder with no recording names the repository and the command:
  `rust-anything app record <repo> --http -- <command>` (#1931).
- `app lift` says to run `rust-anything app replay <repo> --build <the binary>` in CI for the
  cases whose line order varied, whose file names were normalized, and for the key-order
  normalizer; without `--build`, `app replay` runs the original (#1933).
- `app drift` on a server recording whose `http/` folder is gone says to run
  `rust-anything app record <repo> --http` first, with no OS error, and `--json` reports
  `code: failed` rather than `not_found` (#1934).
- `explore` writes a Python class's call sequences as Python: `Toggle(False)`, `name(None)` and
  no `undefined`, in the report and in `--dot` labels (#1935).
- `analyze` reads the same environment calls `bridge` keeps: Python's `os.getpid`,
  `getpass.getuser`, `tempfile.gettempdir`, `os.getlogin`, `os.getuid`, `os.getgid`,
  `os.cpu_count`, `multiprocessing.cpu_count`, `platform.node`, `os.path.abspath` and
  `uuid.uuid1()`, and TS/JS's `os.cpus()`, `os.availableParallelism()`, `process.pid` and
  `process.ppid`, are a risk instead of a unit that looks ready (#1921, #1922).
- Go's `slog.InfoContext(`, `slog.WarnContext(`, `slog.ErrorContext(`, `slog.DebugContext(` and
  `slog.LogAttrs(` count as printing, so `bridge` keeps those functions in Go as it does with
  `slog.Info(` (#1923).
- `explore`'s report names the flags `explore` takes (`--states`, `--depth`); the note a recording
  prints keeps `record`'s `--explore-states`/`--explore-depth`, and a depth bound of one says
  "1 call" (#1930).
- `app drift`'s report says to pass the same `--inputs` file when the recording used one: without
  it, recording again removes every case that came from it (#1932).
- Python `record` keeps a call that writes a lone surrogate to stdout. The text crosses as
  `$utf16`/`$codepoints`, as a value does, so the JSONL write stays UTF-8 and `diff` compares the
  two texts (#1906).
- `map` shows the last gate outcome for every port in its Markdown report and marks
  results from an earlier port version (#1893 by @jakezwang).
- `spec check` and the MCP `spec_check` tool report the path when `spec/SPEC.md`
  cannot be read, including invalid UTF-8. The CLI exits with status 2 (#1875 by @tridev-tej).
- `analyze` names source of another language that ignore rules exclude, such as an ignored
  `tool.py` in a folder analyzed as TypeScript: "no TypeScript/JavaScript source file was
  analyzed, and 1 file of Python under . is excluded by ignore rules (...)". Before, it said the
  folder had no source of a supported language, and `obligations attest`, `waive`, `--check` and
  `--write`, the MCP `obligations_check` and `map --write` refused it; now they decide or write as
  for any folder with source. Ignored source is what a language's own discovery finds once ignore
  rules are off, still skipping dependencies and build output, so an ignored `venv/`, C# `obj/` or
  Go `_tools/` holds none. This also applies to the analyzed language. C's discovery skips
  `CMakeFiles/`, whose compiler probe `CMakeCCompilerId.c` counted as C source. A folder with
  ignored source of another language no longer gets the warning for a compiled app as well
  (#1758, #1874 by @Plastic-time).
- `obligations` on a Python repository is 11 to 20% faster, with the same ledger: each file is
  parsed once and the facts, the surface and the imports read from that tree, instead of four
  times, and the tree walks no longer allocate a list per node. django 6.1.4 and sympy 1.14.0 give
  byte-identical `obligations --json` and `--evidence` output (#1878 by @kolinabir).
- `record` saves the time zone the original ran in (`time_zone` in `recorded-from.json`): `TZ` as
  the environment held it (unset, empty or a value), `UTC` for a crate whose clock is pinned, and,
  where `TZ` is unset, the zone `/etc/localtime` sets. `diff`, `gate`, `enable` and `report` say,
  without failing, when they replay a recording in another zone, naming both and the `TZ` to
  compare like with like (`TZ=UTC` and a machine set to `Etc/UTC` are one zone), and when a
  recording does not say (one made before this, or on an Android device). `gate` also says when a
  TS/JS unit reads local time, since every recorded case then ran in one zone and a port that
  ignores the zone matches them all.
- Crates with batches build mimalloc with its `local_dynamic_tls` feature, and `refresh` adds it to
  a crate bridged before. mimalloc's C code took the initial-exec TLS model, so each napi or PyO3
  module needed static TLS, of which glibc sets aside little for libraries loaded at run time: a
  second such module in one process failed to load ("cannot allocate memory in static TLS block"),
  and the block `enable` writes ran the original in its place without a word. In the Maskito port,
  timed against the build without the feature in one process, the batch and single-call rows took
  0.99x to 1.16x the time, 1.045x at the median. On Apple systems they build mimalloc v2 (its `v2`
  feature, from the mimalloc crate 0.1.49), and `refresh` adds that too: v3 keeps a thread's heap in
  two thread slots that every copy in the process shares, and on macOS a Node process that loaded
  two such modules printed nothing, not even an error.
- The binary wire of JS crates carries a `Date` as its time value, both ways, and the port sees the
  marker the JSON path gives it (`{"$date": "2024-01-01T00:00:00.000Z"}`, or `"Invalid"`); a `Date`
  whose `getTime` or `toISOString` was replaced still goes as JSON text. Before, every `Date` went as
  JSON text through `enc` and `revive`. In the Maskito port, built both ways and timed in one
  process, a call that moves one `Date` takes 0.55 to 0.83 µs less, and `parseDate` with `min` and
  `max`, which moves three, 3.32 to 3.41 µs instead of 5.29 to 5.53 µs. Go, Java and Kotlin crates
  keep the wire as it was.
- Maskito case study: the port follows the local time zone as V8 does, with ICU's zone data and
  rules and the host's zone found as ICU finds it, where it read local time as UTC and matched
  Maskito only with `TZ=UTC`. Checked against Node 24.22.3 on Linux x86_64: V8's offsets and local
  times for the 639 zone IDs ICU knows and 13 other `TZ` values, 1,193,600 probes with 0
  differences, 13 setups of `/etc/localtime`, Maskito recorded and replayed in 28 `TZ` settings with
  inputs at each change of offset (617,128 of 617,157 cases the same; the 29 others are V8's offset
  cache in Noronha's week of summer time of 2000, not copied), and the dates Maskito makes when its
  module loads kept in that zone after `process.env.TZ` changes (56,480 calls).
- `analyze` no longer runs files in languages other than TypeScript through the TypeScript type
  scanner, and on a Python project it reads each unit's exports on up to 8 threads. The output is
  byte-identical. Median of 5 runs: on django `analyze` went from 1.27 s to 0.85 s, on sympy from
  3.15 s to 1.60 s (#1871 by @kolinabir).
- `analyze`, `obligations` and `bridge` are faster on large C repositories, with the same output.
  The typedefs and structs of the project were read by parsing every `.c` and `.h` file one after
  the other before the scan; they are now parsed on up to 8 threads and applied in the same order.
  Median of 3 runs on redis: `obligations` 5.4 s to 3.5 s, `analyze --whole-app` 3.3 s to 1.6 s
  (#1870 by @kolinabir).
- The MCP tools `analyze`, `obligations` and `obligations_check` answer with their summary view
  when the complete result's compact JSON is over 32,768 bytes, with `delivery` facts: the sizes,
  what each list left out (`omitted`, every listed item carrying `at`, its JSON pointer), the
  `result_id` and `next`, the call that reads the rest. The complete result is kept in the user
  cache for 7 days, and the new `result` tool and `rust-anything result <id>` read any part of it
  (`pointer`, `match`, `offset`, `limit`). `detail: "complete"` (CLI `--detail complete`, the CLI's
  default) gives everything at once; `RUST_ANYTHING_RESULT_BUDGET_BYTES` sets the budget, `0` turns
  it off. Before, on REA's repository (310 units, 25,148 obligations) they answered with 792,878,
  7,556,188 and 7,379,362 bytes, which an agent's client moves out of the model's context; now with
  23,431, 27,038 and 29,123.
- `profile` reports compiled JavaScript at the source its source map names: a `tsc` build run as
  `node dist/main.js` shows `scoreAll` at `src/score.ts:11`, in unit `src/score.ts`, with "port
  it". A source in the map's `ignoreList` counts as a library; a map that cannot be used (missing,
  on the network, an index map) leaves the frame at the compiled file, and `source_maps` in the
  JSON says why; a source edited since the build is named, since the lines shown are those that
  ran. Before, the time sat in `dist/`, outside every unit, and nothing was "port it".
- `go` on a workload that runs compiled JavaScript says why it captured no calls (they are captured
  in the TypeScript source, which the workload never loads) and how to capture them, and when Node
  cannot load the source as a module it suggests `record --module` with the compiled script.
  Before, it went on with generated cases only and said nothing.
- A stale recording names its files: "src/a.ts changed since it was recorded (changed: util.ts
  (imported); added: src/c.ts; removed: src/b.ts)". `recorded-from.json` keeps the SHA-256 of each
  file next to the fingerprint, and a change the 64-bit fingerprint misses is still stale.
  Recordings made before keep working, judged by their fingerprint. Before, it said only that the
  unit changed.
- `doctor` grades a runtime that runs but prints no version it can read as `unknown`, quoting what
  it printed; for `cargo`, which is required, the report fails with `rustup update stable` as the
  fix. Before, it was `ok`, past the minimum-version check it could not make.
- `doctor` reads Java's version from the JVM's own banner when `JAVA_TOOL_OPTIONS`,
  `_JAVA_OPTIONS` or `JDK_JAVA_OPTIONS` is set. Before, it read the first number of the JVM's
  "Picked up JAVA_TOOL_OPTIONS: ..." line, so behind a proxy (`-Dhttps.proxyHost=127.0.0.1`) every
  Java was version 127 and passed the minimum of 17.
- `record` saves the runtime it ran the original under (`node` and its version, `python3`, `java`,
  the C compiler, ...) in `recorded-from.json`, and `diff` and `gate` add a note when they run under
  another one: "the recording was made under `node` (v22.11.0) and this run uses `node` (v24.1.0):
  a mismatch may come from the runtime rather than the port". It is a note, not a failure.
- The MCP `bridge` answer lists the exports kept in the original as `kept`, each with its file,
  line and reason. Before, the reasons were only in `notes`, as sentences.
- `docs/research/rea-comparison.md` compares rust-anything with REA area by area, lists what was
  taken from it and why, and ranks thirteen follow-ups with the REA files they come from.
- `record` explores the states of every TS/JS and Python class it records, as a model checker explores a spec
  (after [everystate](https://github.com/mattzcarey/everystate), rebuilt here): from each constructor it calls
  every method on small shared arguments in every state found, breadth first, so each state is reached by its
  shortest call sequence. A state is the instance's own fields plus what every call answers there. Every
  transition is recorded, followed by the calls that tell the state it reaches from every other state, so a port
  that answers each call right but keeps the wrong state fails `diff`: an LRU cache whose `get` forgot to mark the
  key as recently used passed all 356 cases recorded when each transition was taken once, and fails 22 of the
  1,163 recorded now. `--explore-states N` (default 100, 0 turns it off) and `--explore-depth N` (default 8) bound the search, the
  output names the bound that stopped it, and `explore.json` in the crate sets the arguments, fields to ignore and
  bounds per class. `record` prints a line per class, `recorded-from.json` keeps it, and `gate` and the
  `report` card repeat it as a note. The new `explore` command (and MCP tool) lists each state by its shortest call sequence with its fields,
  transitions per method, states where every call throws and states no call tells apart, and writes the
  graph as Graphviz DOT to a new file with `--dot`. Every `fuzz` round and `gate`'s held-out check explore each class again
  with argument values drawn from their seed and run what the recording does not hold through the original and
  the port, so a class recorded without exploration, or a state only other values reach, is checked too
  (`fuzz --explore-states`, `--explore-depth`) (#1228).
- Case study: [Maskito](https://github.com/taiga-family/maskito)'s `@maskito/core` and
  `@maskito/kit` behind a plain-data adapter, with a JS regular expression engine written for the
  port: 16,256/16,256 recorded cases, the batch's index 3,347/3,347, gate passes; the number mask 8x
  faster per call and 30x in batches on 4 cores, a phone pattern and `parseDate` slower per call
  (0.54x and 0.59x) (`demo/real-world/maskito-rs`, `docs/real-world.md#maskito`). The engine's
  differential test against V8, 657,180 generated cases with 0 differences, is in
  `demo/real-world/maskito-rs-regex-oracle`, a crate whose library is the port's copy of the engine.
- The batch check compares every recorded result of a `--batch` whose function returns `Vec<u16>`
  (a TS recording holds the result as a string, or as `{"$utf16": [...]}`), and counts the recorded
  cases whose values the batch's Rust types cannot hold: the verdict names the count, and more than
  a tenth of the cases left out fails the check. Before, such a case was skipped without a word, so
  Maskito's `TransformIndex` compared its 80 error cases of 3,347 and said "80/80 cases match"; it
  now compares 3,347 of 3,347.
- `gate`'s `literals` line names each `// recorded-literal:` comment that sits on a line with no
  code: "1 `// recorded-literal:` comment sits on a line with no code and exempts nothing, as a
  marker exempts only the line it is on: src/port/jnum.rs:41". Before, a mark written above its
  literal, or moved below a `{` by rustfmt, exempted nothing and the check failed as if there were
  no mark.
- `gate`'s `size`, the recording's fingerprint and coverage walk a TS/JS unit's imports the way
  `record` resolves them: through the tsconfig `paths` it applies to every import (those nearest the
  unit's files), the repository's workspace packages by name, and the files its resolve hook tries
  (`./x.js` for `x.mts` or `x.tsx`, `./x.mjs` for `x.mts`, `./dir` for `dir/index.mts`, an absolute
  path inside the repository), and list each file once by its real path. Before, they
  followed relative imports only and kept each as spelled: two folders that import each other gave
  809 entries for three files, so `size` counted their lines hundreds of times, and an adapter that
  imports its library through `paths` (maskito's `@maskito/kit`) counted 462 lines against the
  9,829 of its port, with the library outside the fingerprint. `recorded-from.json` now says which
  walk made the fingerprint (`closure`); a recording made by 5.2 or earlier is checked with the walk
  that made it, so it stands while what it covered is unchanged, and asks for `record`, naming the
  files, when the unit imports files that walk never covered.
- TS/JS `diff` stops a port that is still running one case after `RUST_ANYTHING_CASE_TIMEOUT`
  seconds (10 by default) and names the case: "case 4211 of cases.jsonl (`name`) was still running
  after 10s and diff was stopped", with the case's arguments. Before, `diff` waited for ever on a
  port that looped on one case, with nothing to say which. The MCP server answers such a stop with
  `case_timed_out`, which is not retryable, since a retry runs the same port on the same case. The
  other languages' `diff` drivers have no such limit yet.
- The binary wire of JS crates carries BigInt, `Date`, `Map`, `Set`, `Buffer` and `Uint8Array`
  values both ways, as JSON text with the markers the JSON path uses, and an object shaped like a
  marker (`{ $date: 'x' }`) crosses escaped, also in a crate where no export needs the JSON path,
  and a typed result shaped like one (a map whose one key is `$date`) arrives as the plain object
  the JSON path gives.
  Before, a port's `{"$date": ...}` result reached JS as a plain object with a `$date` key, and the
  app's `{ $date: 'x' }` was read in Rust as a date. Go,
  Java and Kotlin crates keep the wire as it was.
- `--batch` parameters other than the items cross as a plain call's do, and are read as a plain call
  reads them (a typed one with `from_plain_json`, so `undefined` for an `Option<Opts>` is `None` and
  an `$object` escape is unwrapped). Before, napi converted a `serde_json::Value` parameter itself:
  a `Date` became `{}` and a BigInt threw "Unknown JS variables cannot be represented".
- A `--batch` with `String` items refuses an item that holds a lone surrogate with a `TypeError`
  naming its index, as a plain call refuses one, and so do the `String` parameters of `run`, `rank`
  and `runJoined` (naming the method and the argument); a batch function that returns `Vec<u16>`
  crosses as UTF-16, so a result with a lone surrogate (maskito's masks can cut an emoji in half)
  arrives as JS made it (napi). Before, items and results went through UTF-8 and a lone surrogate
  became U+FFFD without a word. `bridge --batch` says which Rust types items and results take.
- `record` and `shadow` keep an error message that holds a lone surrogate (V8 quoting half an
  emoji from `new RegExp(s)`) with U+FFFD in its place, and `record` and `diff` keep what a function
  prints the same way, as Node prints it. Before, the text was written as `"\ud83d"` and every
  reader of `cases.jsonl` failed with "unexpected end of hex escape".
- `app wire` and `app lift` in a folder with nothing recorded name its cases folder and the command
  a first recording needs, as `app replay` and `app drift` do: "no recorded cases in
  /work/hello/rust/app-cases: run `rust-anything app record hello -- <command>` first". Before,
  `app lift` said "run `app record` first", with no folder, and `app wire` said to run
  `app front-door`, which then sent you back to `app record`. A folder that reads as a library
  still names `app front-door`, which builds a library's front door without a recording.
- Python: a dict whose one key is named like a recording marker (`{"$set": {"name": "x"}}`, a
  MongoDB update, or `{"$tuple": [1, 2]}`) is kept as the dict, where the recorder, the generated
  package and the PyO3 conversion read it back as the set or tuple the marker stands for. It
  crosses as `{"$dict": [[key, value]]}`, which a port reads and writes the same way, so the value
  a caller passes, a case records and a port returns are the same dict. A marker is read only when
  its value has the marker's shape, so `{"$set": {...}}` is the dict even bare and a port written
  against an older recording still agrees with a new one; `{"$set": [...]}` stays a set. A dict
  that could be the marker it looks like (`{"$tuple": [1, 2]}`) cannot be told apart in a recording
  made before the escape, and `diff` says to record the cases again. A dict that is exactly the
  `{"$object": ..., "attrs": ...}` pair a class instance records as is left alone, since a port
  has no class to build and writes that pair (#1910).
- Python `record` keeps a call that writes an empty string (`sys.stdout.write("")`) with
  `stdout_empty`, and with an empty `stdout` when it printed nothing: `diff` notes that a port's
  `stdout` holds text, not the calls that wrote it, so the write leaves nothing to compare and the
  wrapper does not perform it for a caller whose replaced stream would see it. `gate` prints that
  note with its verdict, and the generated shadow counts the writes it could not compare in
  `stats["uncompared_empty_writes"]` (#1907).

## 5.2.0 (2026-12-06)

- `app replay` and `app drift` on a folder that was never recorded name it and the command a
  first recording needs: "run `rust-anything app record norec -- <command>` first", and the MCP
  `app_replay` and `app_drift` tools answer `no_recording` with its next step. `app record` ends with
  "run `rust-anything obligations cli --evidence` for candidates". Before, they said "run
  `rust-anything app record` first" and "run `rust-anything obligations --evidence`", which ran on
  the current folder, and the MCP tools answered `failed` with no next step (#1315).
- `app drift` writes commands that run on the repository into `drift-report.md`: `rust-anything app
  record cli`, `rust-anything app front-door cli` and `rust-anything app drift cli`, with the
  repository as it was given (quoted when it has a space). Before, the report said `rust-anything app
  record`, `app front-door` and `app drift`, which ran on the current folder, so copying them from
  anywhere but the repository failed (#1322).
- `bridge --batch` and `refresh --batch` on a Python unit refuse a batch that names a missing
  function or parameter, with "`add` has no parameter `zz` (parameters: a, b)", as they do for
  TS/JS, Go and Java: `bridge` writes nothing and `refresh` leaves `rust-anything.json` as it was.
  Before, they said "Created" and "Regenerated", kept the batch in the manifest and wrote a
  `compile_error!` into `src/lib.rs`, so the mistake only showed up in `cargo build` (#1611).
- `record` on Swift sends values above `i64::MAX` (`2^63`, `2^63 + 1`, `u64::MAX` and others) to
  each `UInt` and `UInt64` parameter, one parameter at a time and then all of them at once, so the
  recording holds the upper half of their range and a port that works in `i64` inside fails
  `diff`. Before, record drew only `i64` values, and a port that turned its `u64` arguments into
  `i64` matched every case (#1045).
- `bridge` on Kotlin bridges a function that takes or returns `ArrayList`, `HashMap` (string keys)
  or `LinkedHashSet`, as Java does, and the generated Java wrapper keeps the concrete types
  (`ArrayList<Integer>`, `HashMap<String, Integer>`, `LinkedHashSet<String>`). The binary wire's
  reader now hands back an `ArrayList` and a `LinkedHashMap`, so a Java or Kotlin function that
  returns `ArrayList` or `HashMap` gets a native class that compiles. `HashSet` and `MutableSet`
  still stay in Kotlin as unordered collections. Before, `total(xs: ArrayList<Int>)` stayed in
  Kotlin with "uses the class `ArrayList`", and a Java `HashMap<String, Integer>` result failed
  `javac` with "incompatible types" (#1318).
- `bridge` on Swift keeps a function whose default is not a literal in Swift, with the reason "has
  a default that names `defaultWidth`, which the wrapper cannot see" (or "has a default
  (`Double.pi * 2`) that is not a literal, which the wrapper cannot copy"), as C# does. Numbers,
  strings without interpolation, `true`, `false`, `nil`, `[]` and `[:]` are still bridged. Before,
  `pad(_ s: String, width: Int = defaultWidth)` was bridged and the wrapper, which copies the
  prototype in place of the original file, failed with "cannot find 'defaultWidth' in scope" (#1628).
- `shadow` on Ruby names its own locals `ra_copies`, `ra_printed`, `ra_raised`, `ra_expected` and
  `ra_actual`, so a method with a parameter named `expected`, `actual`, `printed`, `raised` or
  `copies` runs the original and the port on the arguments the caller passed. Before, a printing
  `Check.report(expected, actual)` had its `expected` set to `nil` before the bare `super`, so with
  the shadow loaded it printed "want , got 1" and returned `false`, even under
  `RUST_ANYTHING_MODE=old`, and a method without output passed its own result to the port in
  place of an `expected` argument (#1624).
- `shadow` on Go names each function's parameters `raArg0`, `raArg1`, ... as the wrapper does,
  so a parameter named `port`, `orig` or `mode` no longer hides the shadow's own names. Before,
  `Join(host string, port int)` gave a shadow package that did not build ("port.Join undefined"),
  and `Label(mode string, ...)` built but read its argument as the switch, so `Label("new", x)` ran
  only the port whatever `RUST_ANYTHING_MODE` said (#1626).
- `app record` publishes a recording in one step: it writes the case files, `rust-anything.json`,
  the `--fresh` snapshot and the case metadata into a copy of the cases folder, then swaps that copy
  in. A failure on the way (a full disk, a file it cannot write) leaves the previous recording as it
  was, a failed refresh of the lifted app's test puts the previous recording back, and if that fails
  too the error names the folder that holds each recording. Before, each part was published on its
  own, so a failure between them left a recording that mixed two runs (#1118, #1290, #1637 by
  @XiaoBinGan).
- Tests: the Python import resolver's speed test counts the paths it scans instead of timing
  itself, at 250 and 1,000 files, so a loaded machine cannot fail it and a resolver that scans every
  path per import still does. Before, it failed whenever 10,000 imports took more than 5 s (#1058).
- `record` on TS/JS passes only dates, sets and maps to a parameter typed `Date`, `Set` or `Map`
  (or one of them or `null`): `year(d: Date)` records its 5 dates and no case throws. Before, one
  generated value in seven was random JSON, and once the 5 dates were used up the rest of the
  recording was too, so 9 of 14 cases were "d.getUTCFullYear is not a function" and a `Set`
  parameter got arrays whose `.size` is `undefined` (#1735, #1736).
- Docs: the website has Kotlin, PowerShell and Swift pages under Languages (unit, bridge, what
  works today and status, then what `analyze` and the bridge do), listed after C# in the sidebar
  and linked from the overview's status table, the C# page and the Bridge page's per-language
  table, which now has a row for every bridged language. Before, the C# page said these pages
  existed when the site had none (#1604).
- Docs: the example on the website's Diff page (in every language) shows what `diff` prints, in
  its order: the `comparison:` line, the count, the distinct differences with a count and a short
  id each, and the mismatch with its `at` line, and a sentence says what the last two are. Before,
  it showed only the count and the mismatch (#1601).
- Docs: the website's Doctor page names every runtime `doctor` checks, with the same minimums as
  the install guide: `kotlinc` for Kotlin, PHP 8+ with the FFI extension, the .NET SDK (`dotnet`)
  for C#, PowerShell 7.4+ (`pwsh`) and Swift 5.9+ (`swiftc`), and gives the install guide's
  `profile` wording for Node. The translated Doctor pages list the five runtimes too. Before, it
  stopped at the first six languages. A test keeps the page's paragraph equal to the install
  guide's (#1332).
- Docs: the Record page (in every language) and the limits list in how-it-works say unit `record`
  runs each case once, so a result that depends on the clock or on random numbers is pinned with
  `record --pin-clock` (TS/JS with the napi bridge, and Python) or passed in as a parameter, and
  that running each case twice and turning what differs into wildcards is `app record`. Before,
  they said `record` runs the original twice and turns changed values into wildcards (#1330).
- Docs: the website's Lift page (in every language) says `app lift` also refuses while an
  obligation of the original is undecided, what an obligation is, and the commands that decide
  one: `obligations waive`, `obligations attest`, and `obligations <repo> --check` to list what is
  left. Before, it listed only the cases falling back, glue still a stub and units failing gate,
  while the obligation lines are the first a fresh recording meets (#1331).
- Docs: the website's "Record and replay" page (in every language) lists the `<case>.removed`
  (paths the case deleted) and `<case>.effects` (what reached the `--effects` sinks) case files,
  names the `"remove"` field of an `--inputs` line, and says `app record` works for an app in any
  language. Before, it left out the two files and the field and spoke of "six languages" (#1377).
- Docs: the install guide (and the website's Install page) names `new-app.md` with `SKILL.md`,
  `whole-app.md` and the `languages/` files, both where it says what the skill is made of and
  among what the MCP server's `resources/read` returns, and the agents page says the skill follows
  `new-app.md` for a new app. Before, both left out the file `setup` has copied since #1153. A test
  checks that the install guide names every top-level file of the skill (#1598).
- Docs: the translated Diff, Record, Limits and "The loop" pages say `diff` reports a stale
  recording and exits 1, even when every case matches, as the English pages do since #1801.
  Before, they said `diff` only warns. A test runs `diff` after the original changed and checks
  the exit code and the `Recording problem:` line (#1599).
- Docs: the types guide, the website's PHP page and the skill's PHP notes say a PHP parameter
  taken by reference (`int &$n`) is bridged, and the port takes it as `&mut`. Before, they said a
  function with one stays in PHP, which `bridge` has not done since #1079 (#1600).
- Docs: the Batches page (in every language) and the skill say a batch is built with
  `new FnBatch(items)` in TS and Java and with `FnBatch(items)` in Python and Kotlin. Before, they
  gave `new FnBatch(items)` for Python, a syntax error, and left Kotlin out (#1602).
- `analyze` on PHP, Ruby and PowerShell words "Insertion-ordered maps and object keys" for the
  language's own ordered type and remove: PHP arrays and `unset($a[$k])`, a Ruby `Hash` and
  `Hash#delete`, a PowerShell `[ordered]` table and `.Remove(key)`, each with `shift_remove`.
  Before, it spoke of JS `Map`, JS `delete`, `js::sort` and V8's sort (#1346).
- `analyze` on Go, Ruby, Java, Kotlin, C, C#, PHP, PowerShell and Swift gives "Clock and random
  numbers" its own text: `bridge` keeps a function that takes nothing and reads the clock or
  randomness in the source language, and the fix is to pass the time and the seed in as
  parameters. Before, it told every language to record with `record --pin-clock`, which refuses
  anything but TS/JS with the napi bridge and Python, and named `Date.now()` and `time.time`
  (#1345).
- Source: the doc comment of `observes` in `src/lang/effects.rs` names both places a no-op port
  of a mutator and of a printer is planted: `tests/post_call_state.rs` for TS, Python and Ruby,
  and the `*_changes_the_callers_*` tests in `tests/native.rs` for Go, Java, PHP, C# and Kotlin.
  Before, it named `tests/post_call_state.rs` only, which has no test for the native bridges
  (#1445).
- Docs: the switch table in how-it-works (and the website's "Switch on and off" page) says the
  `<NAME>` of `RUST_ANYTHING_UNIT_<NAME>` writes `-` and any other character that is not a letter
  or digit as `_`, so `fast-slug-rs` gives `RUST_ANYTHING_UNIT_FAST_SLUG`. Before, it said only
  "the crate name without `-rs`, upper case", which gave a name no shell can set (#1603).
- The MCP `shadow` tool describes `out` as the module's file, with each language's default file
  name (`<crate>/shadow/<name>_shadow.py` for Python), and a folder only for Java and Kotlin, as
  `shadow --help` does; `docs/tools.md` says the same. Before, it called `out` a folder for every
  language, so a client that passed one got "No such file or directory" or a module with no file
  extension (#1328).
- The MCP `app_front_door` tool description says a CLI or server needs `app_record` first and a
  library does not, and `docs/tools.md` says the same. Before, it said every front door needs
  `app_record` first, so a client porting a library recorded something with no command to run
  (#1620).
- The MCP `app_front_door` tool names its own argument when it refuses `commands`: "`commands`
  `add now` must be a word" and "`commands` only applies to CLI front doors, not libraries" (or
  "not HTTP servers"), and `commands` with a library or a server recording is `code:
  invalid_arguments`. Before, all three named `--command`, a flag the tool does not have, and the
  last two came back as `code: failed`. The CLI keeps `--command` (#1618).
- The MCP `bridge` and `refresh` tools refuse a `batch` they cannot take as `code:
  invalid_arguments`, naming their own argument: "`batch` `Add` must be written as
  function:param" and "`batch` is not available for PHP units yet". Before, both came back as
  `code: failed` and named `--batch`, a flag the tools do not have. The CLI keeps `--batch`, and
  says "`--batch` `Add` must be written as function:param" where it said "`--batch Add`: write it
  as function:param" (#1619).
- The MCP `record` tool refuses `sandbox` with `test_command`, and `pin_clock` on a crate it
  does not cover, as `code: invalid_arguments`, naming its own arguments: "`sandbox` does not
  combine with `test_command`" and "`pin_clock` covers TS/JS units with the napi bridge and Python
  units". Before, both came back as `code: failed` and named the CLI flags `--sandbox`,
  `--from-tests` and `--pin-clock`, which the tool does not have. The CLI keeps its flag names
  (#1587).
- The MCP `diff`, `fuzz` and `bench` tools on a crate that was never built answer `code:
  not_built` with `next: "rust-anything build <crate>"`, as they do for a build older than the
  sources. Before, they answered `code: failed` with no next step (#1616).
- `diff --json` on a build older than the crate's sources reports `"code": "stale_build"`, the
  code the MCP `diff` tool gives the same failure, so a script can tell "rebuild and run again"
  from a real failure. Before, it reported `"code": "failed"` (#1607).
- `analyze` on PowerShell lists a time-only `[datetime]::Parse(` or `ParseExact(` whose string is
  on a later line under "Clock and random numbers", on the line of `[datetime]`, as `bridge`
  already kept the function. Before, `analyze` read one line at a time and missed it (#1450).
- `bridge` on Ruby gives a function that calls `printf`, `putc` or `p` a `stdout` parameter, as it
  does for `puts`, with or without parentheses. `p` counts only as a call (`p x`, `p(x)`): a local
  named `p` (`p = 1`, `p.name`, `p == q`, `for p in ps`) is not a print. Before, the port of such a
  function had nowhere to write what the original printed (#1568).
- `bridge` and `analyze` on Swift keep a function that reads `TimeZone.current`,
  `Locale.current` or `Calendar.current` (or their `autoupdatingCurrent` forms) in Swift, as
  Java's `TimeZone.getDefault(` and `Locale.getDefault(` are. Before, such a function was bridged
  and its recording held this machine's UTC offset, locale or first weekday (#1746, #1781 by
  @jakalijey).
- Python bridge: float defaults written without a leading zero (`.5`, `-.5`) now become
  `0.5` and `-0.5` in PyO3 signatures, so the generated crate compiles (#1622, #1793 by
  @RubenPanero).
- `enable` on a Java or Kotlin crate says to run `rust-anything shadow` and call the generated
  `<Class>Shadow` classes in place of the originals, switching with
  `-Drust-anything.mode=old|shadow|new`, and on a Ruby crate says to run the command and require the
  shadow file after the original files. Before, one sentence told every language it cannot switch in
  place to set `RUST_ANYTHING_MODE`, which neither the Java nor the Kotlin shadow reads and which is
  not how a Ruby shadow is installed (#1714, #1784 by @Bindles).
- `spec check` reads a SPEC.md question written `* [ ]` or `+ [ ]` as open, as it reads `- [ ]`:
  Markdown writes an unchecked task item with any of the three. Before, an app with a question
  written `* [ ]` was reported done and `spec check` exited 0 (#1764, #1783 by @jakalijey).
- `bridge` and `analyze` on Ruby read `rand` without parentheses as randomness: `rand 1..6`,
  `rand < 0.5`, `rand * 10` and a bare `rand`, as `rand(1..6)` was. A longer name (`brand`,
  `rand_seed`), another receiver (`x.rand`, `Foo.rand 6`), a `rand:` keyword, a `:rand` symbol and
  `def rand` are still not it. Before, a function that called `rand 1..6` was bridged and its
  recording held one roll (#1748, #1782 by @jakalijey).
- `bridge` and `analyze` on C# keep a function that reads `TimeZoneInfo.Local`,
  `CultureInfo.CurrentCulture` or `CultureInfo.CurrentUICulture` in C#, also written in full
  (`System.Globalization.CultureInfo.CurrentCulture`), as Java's `TimeZone.getDefault(` and
  `Locale.getDefault(` are. Before, such a function was bridged and its recording held this
  machine's UTC offset, currency format or UI language (#1747, #1780 by @jakalijey).
- `bridge` and `analyze` on C# no longer read a name that starts with `Random` (`RandomSeed`,
  `Randomized`, `RandomPick`) as a random number read. The list now has `Random(`, `Random.` and
  `RandomNumberGenerator.`, so `new Random()`, `new System.Random()`, `Random.Shared` and
  `RandomNumberGenerator.GetInt32` are still found. Before, a method that took nothing and read
  `RandomSeed` stayed in C# for "reads the clock or randomness" (#1759, #1779 by @jakalijey).
- `bridge` on Java and Kotlin keeps a function that calls `e.printStackTrace()` with no argument
  in the original: it prints to standard error, as `System.err.println(e)` does. Before, a `catch`
  that printed this way was bridged, and a port that printed nothing passed `diff`.
  `e.printStackTrace(new PrintWriter(sw))` still prints nothing (#1755, #1778 by @jakalijey).
- `record`, `gate`, `diff` and the other crate commands, run in a folder with crates under
  `rust/` (the repository root, where `bridge` ran), name those crates and the command to rerun:
  "no rust-anything.json in .../tally; the crate here is rust/tally-rs: pass the crate folder, as
  in `rust-anything gate rust/tally-rs`". Before, they said "run `rust-anything bridge` first",
  which would make a second crate. The error keeps the `not_bridged` code; over MCP its `next` is
  left empty rather than `bridge` (#1590, #1852 by @ifaizk5).
- Without cargo on PATH, `spec check`, `app front-door`, `app wire`, `app lift` and `app drift`
  say "`cargo` not found on PATH" with how to install it, like the other commands, and `spec
  check`'s next step is to install cargo or run `rust-anything doctor` rather than "fix the
  build". Before, the build said only "running cargo: No such file or directory (os error 2)".
  The front door's build also gets the same time limit as other builds (#1585, #1849 by @ifaizk5).
- The website's Gate page lists the `batch` check (a custom `<Fn>Index` must match the recorded
  cases through `run` and `rank`) and the `lifted` check (after `app lift`, gate skips `build`,
  `api` and `behavior`). The Batches page says gate runs the index against the recording (#1588,
  #1838 by @ifaizk5).
- `bridge` names the language's bridge for Go, Ruby, Java and Kotlin in its `Created ...` line and
  in the generated crate README (`cgo`, `magnus`, `JNI`) instead of only "a JSON dispatcher"
  (#1311, #1834 by @StatTark).
- `record` generates BigInt arguments for TypeScript `bigint` parameters, including zero,
  negative values and integers beyond 53 and 64 bits. Before, every call to a function such as
  `double(x: bigint) { return x * 2n }` threw because its generated arguments were ordinary JSON
  values (#1734, #1829 by @Erfouni).
- `bridge` on TS/JS sees `console.dir` and `console.dirxml` as printing to standard output, so
  the port gets the `stdout` parameter, and `console.count`, `console.group`,
  `console.groupCollapsed`, `console.timeEnd`, `console.timeLog`, `console.trace` and
  `console.assert` as printing a port cannot repeat (a counter, an indentation, a timing, standard
  error), so the function stays in TypeScript. Before, a function that called one was bridged as if
  it printed nothing, with neither the parameter nor a reason (#1566, #1827 by @luciertanner).
- `app wire` and `app lift` in a folder where `app front-door` has not run say "no front door in
  hello/rust/app: run `rust-anything app front-door hello` first", and `--json` gives `code: failed`.
  Before, the line ended in "No such file or directory (os error 2)", `--json` gave `not_found`,
  and the hint left out the folder, so it scaffolded the wrong one (#1721, #1826 by @luciertanner).
- MCP `record` with `count: 0` and neither `inputs` nor `test_command` is refused as
  `invalid_arguments` before anything runs, with a message that names `count`, `inputs` and
  `test_command`. Before, it came back as `failed` and told the client to pass `--count`,
  `--inputs` or `--from-tests`, which an MCP client does not have (#1615, #1825 by @luciertanner).
- `app replay` writes each failing case's arguments in `replay-report.md` as one code span that a
  backtick in an argument cannot close, as `app drift` does in `drift-report.md`, and both reports
  say "Arguments: none" for a case with no arguments. Before, `replay-report.md` ended the span at
  the backtick, and both reports printed an empty "``" (#1609, #1824 by @luciertanner).
- `bridge` on PHP keeps a function that calls `strftime()`, `gmstrftime()`,
  `openssl_random_pseudo_bytes()` or `new \Random\Randomizer()` in PHP when it takes nothing,
  as it does for `date()` and `random_bytes()`. Before, such a function was bridged and its one
  recorded case was one moment (#1572, #1823 by @luciertanner).
- `spec check` names a failing stdout or stderr by where it first differs ("at stdout, line 2
  (lines missing), ..."), on the failing line and in `Next:`. Before, it showed the first line of
  the diff, which could be a line the app printed right, so the reader could not tell what was
  wrong (#1718, #1821 by @luciertanner).
- `obligations waive` and `obligations attest` write the ADR in the singular for one item and in the
  plural for two or more: "no longer stops on it ... make it block again", "this family", and "the
  families as they are listed today ... the ledger of any of them". Before, a waive of one
  obligation said "them" and an attest of one family said "these families", while an attest of two
  or more said "the family" (#1724, #1820 by @luciertanner).
- `shadow` on a Java or Kotlin crate tells you to compile the shadow classes with the originals and
  `<crate>/java/rustanything`, the folder `bridge` wrote. Before, it said `java/rust-anything`,
  which does not exist (#1715, #1819 by @luciertanner).
- `spec check` speaks of one case when one is removed or not approved: "the approved case `bye` was
  removed. Put it back, or ask the user to approve the spec without it" and "`bye` is not approved:
  ..., or delete it if they reject it". Before, it said "approved cases were removed: bye. Put them
  back" and "delete the ones they reject" for a single case (#1722, #1818 by @luciertanner).
- The MCP `enable` tool names its own argument when a failing check stops it: "`force` switches
  it on anyway". Before, it was told about `--force`, a flag the tool does not have. The CLI
  keeps `--force` (#1617, #1817 by @luciertanner).
- `obligations` counts the files it does not read with the right verb: "1 .pyx file is not read" and
  "2 .pyx files are not read", the same for symlinked, UI, other-language and `testing/` files, and
  "holds 1 file" for a folder skipped by name. Before, it said "1 .pyx file(s) are not read" and
  "1 files are not read". The attestation of a family is tied to this text, so a family attested
  over a site whose text changed (a count of one, or an old "file(s)") needs `obligations attest`
  again (#1654, #1816 by @luciertanner).
- `bridge` on Java and Kotlin keeps a method that reads `Year.now()`, `YearMonth.now()`,
  `MonthDay.now()`, `OffsetTime.now()`, `Clock.systemDefaultZone()` or `Clock.system(zone)` in
  Java or Kotlin, with the reason "reads the clock", as it does for `LocalDate.now()`. Before, a
  method with a parameter that read one of them was bridged, and a port that hard-coded the year
  passed `diff` until New Year (#1580, #1815 by @luciertanner).
- `record` names the full command when it refuses inputs it could not record, as in `rust-anything
  record rust/calc-rs --allow-dropped 14`, and says "The previous cases.jsonl was kept." only when
  there was one; on a first recording it says no `cases.jsonl` was written. With `--allow-dropped`
  the refusal text is no longer printed, since the "Left out ..." list says what was dropped.
  Before, it always said "run `record --allow-dropped N`" and "The previous cases.jsonl was kept",
  even on a first recording and right before "Recorded 11 cases" (#1717, #1814 by @luciertanner).
- `bridge` on PHP gives a function that calls `vprintf(` a `stdout` parameter, and keeps in PHP one that
  writes with `fwrite(STDOUT, ...)`, `fputs(STDERR, ...)` or `fprintf(STDOUT, ...)`, since the recording
  does not see those streams. A write to a file handle such as `fwrite($fh, ...)` is not a print.
  Before, none of them was seen as printing, so the port had no `stdout` and `diff` failed
  (#1570, #1813 by @luciertanner).
- `gate` says "1 known difference" for a single accepted case on the `behavior` row, the
  `accepted diffs` row and the `--accept-known-diffs` note, as the `comparison loosened` line does.
  Before, those three lines said "1 more accepted as known differences", "1 of 215 cases accepted
  as known differences" and "1 known differences accepted" (#1710, #1812 by @luciertanner).
- Comparison notes say whether object key order is ignored by this run's `--ignore-key-order`
  or the choice saved by `record --ignore-key-order` (#1606, #1862 by @tridev-tej).
- `go` says "1 of 225 cases is accepted as a known difference" and "1 accepted as a known
  difference" for one case, and its stop message gives the crate folder in the commands to run:
  `rust-anything gate rust/score-rs --accept-known-diffs 1` and
  `rust-anything enable rust/score-rs`. Before, both lines kept the plural, and the commands had
  no folder, so copied from the repository root they failed with "run `rust-anything bridge`
  first" (#1711, #1811 by @luciertanner).
- `go` names the caller in its advice when the port matches but is slower as its caller calls it:
  "run the same `rust-anything go` with `--function BenchmarkScore`". Before, it said
  `rust-anything go --function <name>`, with a placeholder for a name it already had and no
  workload, which is a usage error as written (#1723, #1810 by @luciertanner).
- `profile` ends its advice for a hot exported function with `rust-anything bench <repo>/rust/<crate>`,
  the folder `bridge` creates for that unit (also the `advice` of `profile --json`). Before, it
  said a bare `rust-anything bench`, which looks for a crate in the current folder and fails with
  `no rust-anything.json` (#1610, #1809 by @luciertanner).
- `diff` says "1 more accepted as a known difference" for one accepted case and keeps "2 more
  accepted as known differences" for two. Before, it said "1 more accepted as known differences"
  (#1709, #1808 by @luciertanner).
- `enable` notes "1 of 215 cases accepted as a known difference" when one case is accepted
  through `known-diffs.jsonl`, and keeps "known differences" for two or more. Before, it said
  "known differences" for one case on the terminal, in `enable --json`'s `notes` and in
  `rust/audit.jsonl` (#1712, #1805 by @Alkhanizi-hashem).
- `record`'s message for generated inputs missing from the recording reads "so no port is ever
  checked against them:" with one space. Before, ten spaces sat in the middle of the sentence, in
  the error and in the `--allow-dropped` warning (#1716, #1804 by @Alkhanizi-hashem).
- PowerShell: `$HOME`, `$PWD` and `$PSHOME` match whole variable names, so longer names such
  as `$homeScore`, `$pwdLength` and `$pshomeBackup` no longer count as reading the environment.
  Pure functions using these parameters can be bridged, and `analyze` no longer reports a
  false state risk for them (#1745, #1803 by @alexgdemier).
- `shadow` names the folder it could not create and the file it could not write, as
  `analyze -o` does: `--out notes.txt/shout_shadow.py` under a file now says
  `creating notes.txt: File exists (os error 17)`. Before, it printed the OS error alone, which
  read as if the shadow module were already there (#1749, #1802 by @Alkhanizi-hashem).
- `bridge` on C keeps an export that prints through a non-`static` helper of the same file in C
  (``prints through helper `<name>` ``), as it already did for `static` helpers (#1727, #1797 by
  @GGGODLIN).
- `record`, `diff`, `fuzz`, `bench`, `report` and `gate` now refuse `--node-arg` on non-TS/JS
  crates before running, and `record`, `fuzz`, `bench` and `report` refuse `--resolve-from` the
  same way, matching `--module` (#1661, #1796 by @GGGODLIN).
- `analyze` on a mixed folder counts only the files of another language that that language's own
  discovery finds, so it no longer points to `--lang` for Go files under a `_` folder, C# files
  under `obj/` or Kotlin files under `build/`. Before, it counted every file with the extension,
  and `--lang` then found no source (#1771).
- The Port and Diff pages, the FAQ and the skill say that in a Swift crate a panic is a trap and
  matches a recorded trap, and only a trap. Before, they said a Rust panic never matches a
  recorded error, which is not what Swift crates do (#1655).
- `bridge` on PHP keeps a function whose default names a constant of its file (`$max = LIMIT`)
  or an imported one in PHP, and names the constant in the reason. Before, it was bridged and the
  wrapper threw "Undefined constant" when the argument was left out (#1657).
- `record` on Swift counts inputs that do not fit a `UInt8`, `Int8`, `Int16` or `UInt32`
  parameter as not applicable, as Go, Java and C# do. Before, it counted them as dropped and
  `record` failed (#1662).
- `record` on Swift reads a left-out item inside an `[Int?]` as `nil`. Before, the item did not
  decode and `record` failed with dropped inputs (#1726).
- `record` on C# reads a left-out item inside a `List<int?>` as `null`. Before, every generated
  list with one was skipped as "do not fit", so a null item was never recorded (#1733).
- `record` on Ruby passes `nil` to a required parameter typed `[Integer, nil]` where the input
  leaves it out, and leaves out only optional ones. Before, it left the argument out and recorded
  an `ArgumentError` (#1731).
- `record` on PHP passes `null` to a required nullable parameter (`?int $x`) where the input
  leaves it out, and leaves out only optional ones. Before, it left the argument out and recorded
  an `ArgumentCountError` (#1729).
- `enable` on a crate with no `cases.jsonl` refuses with "no cases.jsonl: nothing was recorded",
  and `enable --force` logs that as the check it went past. Before, a crate that was never
  recorded said only "the recorded cases were not diffed first" (#1720).
- `bridge` on Kotlin keeps a function with a `vararg` parameter in Kotlin, as the types guide says.
  Before, it read the modifier from the wrong node and bridged `vararg tags: String` as a single
  value (#1652).
- `bridge` on TS/JS keeps a function or arrow function with a rest parameter (`...xs`) in
  TypeScript/JavaScript with the reason "takes a rest parameter", as it does for a class method.
  Before, it was bridged, `record` passed whole arrays as single items, and the built port threw on
  `total(1, 2, 3)` (#1653).
- `bridge` on TS/JS maps a template literal type such as `` `user-${number}` `` to `String`, as it
  does for a quoted string literal. Before, the port took a `serde_json::Value` and `record` passed
  it objects and arrays, never a string (#1739).
- `record` on TS/JS passes a `Set` to a parameter typed `Set`/`ReadonlySet` and a `Map` to one
  typed `Map`/`ReadonlyMap`, without duplicate items or keys. Before, a `Set<string>` got arrays
  and a `Map<string, number>` got plain objects (#1735).
- `record` on TS/JS passes a `Date` to a parameter typed `Date`: the epoch, 1969-07-20, a leap
  day, a time with milliseconds and an invalid date. Before, it passed random JSON, so the
  recorded cases were "d.getUTCFullYear is not a function" (#1736).
- `record` on TS/JS passes the literals of a parameter typed as a union of string literals
  (`'kb' | 'mb'`) most of the time, and an ordinary string the rest, so the error path is still
  recorded. Before, it drew random strings and almost never passed `'kb'` or `'mb'` (#1737).
- `diff` on a crate with batch indexes writes its generated batch test as one function per group
  of cases instead of one function for all of them. Before, a large recording (8,832 cases) gave a
  17 MB test with two giant functions, and rustc stalled on it for more than 11 minutes.
- `bridge` on Swift keeps a function that takes no arguments in Swift when it reads the clock
  through `Date(timeIntervalSinceNow:)`, `Date.timeIntervalSinceReferenceDate`,
  `ContinuousClock.now` (also written `ContinuousClock().now`), `SuspendingClock.now` (also
  written `SuspendingClock().now`) or `time(nil)`. Before, only `Date()` and a few other calls
  counted, so these were bridged with one recorded moment (#1578, #1828 by @luciertanner).
- `enable` prints a loosened comparison once in its text output. The same line is still kept in
  the notes `--json`, `rust/audit.jsonl` and `log` report (#1713, #1799 by @sanketpatel32).
- `setup --remove` says `rust-anything is not set up for <agents>` when every removal result is
  `absent`, including a dry run, instead of `Removed rust-anything from <agents>`; a run that
  removes at least one file still says `Removed ...` (#1659, #1772 by @sanketpatel32).
- PowerShell: `bridge` keeps parameterless functions that generate a GUID, create an unseeded
  `System.Random`, or read a `Stopwatch` timestamp in PowerShell. `analyze` flags those same .NET
  calls as clock or randomness reads (#1577, #1794 by @zy19940510).
- `bridge` on Ruby gives `bool` to a parameter or return typed the YARD way as `[true, false]` or
  `[TrueClass, FalseClass]`, as it does for `[Boolean]`, and `record` calls it with `true` and
  `false` only. Before, the parts mapped to `boolean | boolean`, the port took a
  `serde_json::Value`, and the recording called it with values such as `0` and `{"a":"b"}`
  (#1732, #1760 by @Sinfinal).
- `bridge` on Kotlin names the reason a function that takes or returns `CharArray` stays in
  Kotlin: "uses `CharArray`, UTF-16 code units", as it does for `Char` and `Array<Char>`. Before,
  it said "uses the class `CharArray`", which read as a user class to port first (#1742, #1757 by
  @Sinfinal).
- `bridge` on Go names the reason a function that takes or returns `complex64` or `complex128`
  stays in Go: "uses the complex number type `complex128`, which JSON cannot carry". Before, it
  said "uses the unexported type `complex128`", which sent the reader looking for a type
  declaration to export (#1728, #1754 by @Sinfinal).
- `app shadow` hashes the JSON keys in the path of each mismatch, as `app replay --redact`
  does. Before, a key such as an email address (`$["alice@example.com"].plan`) was written in
  plain text to `rust/app-cases/shadow/mismatches.jsonl`, printed for each request and listed in
  the distinct differences, though the log says it keeps shapes only (#1741, #1751 by
  @Sinfinal).
- `app record` with no command after `--` names the reason: `no rust-anything.json in <folder>`
  for a folder with no recording, or that `spec/cases/rust-anything.json` holds no `run` for an
  app started with `new`. Its example names the folder that was asked for. Before, it said to
  give the command with an example that used `.`, which recorded into the current folder, and a
  new app ended at "empty command" (#1744 by @XiaoBinGan).
- `map`, `rules` and `log` given a crate folder whose `rust-anything.json` no longer loads (a hand
  edit that drops a required field) still use the repository its `root` names, as they do for a
  manifest that loads. Before, `map` mapped the generated crate, listed its `index.cjs` wrapper as
  a unit not ported yet, and `--write` put a `rust/PORT_MAP.md` inside the crate (#1743 by
  @XiaoBinGan).
- The Port page no longer tells Java ports to use the generated `src/utf16.rs`: only a TS/JS unit
  with string offsets gets one, and a Java port indexes through `encode_utf16()`. A test checks
  that a Java crate gets no `src/utf16.rs` (#1660, #1706 by @iyazici00).
- `app shadow --keep` names the repository in the `app record` command it prints for the kept
  requests. Before, it printed `app record --inputs <file>`, which reads `.`, so run from any
  folder but the repository root it was refused with "give the command that runs the original
  after `--`" (#1702 by @XiaoBinGan).
- `app replay --redact` hides the path of each distinct difference too, as `diff --redact` does.
  Before, `groups[].path` in `--json` and the distinct differences in `replay-report.md` kept a
  key such as an email address that the failures already hid (#1703 by @XiaoBinGan).
- PowerShell: `[System.Console]::` counts as printing, like `[Console]::`, so `bridge` keeps a
  function that writes through the full type name in PowerShell (#1694 by @XiaoBinGan).
- `selftest --lang`: `--help` lists only `ts` and `python`, the languages with a built-in
  original; the other values still fail with "no built-in original for ..." (#1304, #1704 by
  @StatTark).
- PowerShell: `[System.Environment]::`, `$PID`, `[System.IO.Path]::GetTempPath(`,
  `[IO.Path]::GetTempPath(` and `$PSHOME` count as reading the environment, like `$env:` and
  `[Environment]::`, so `bridge` keeps a function that uses one in PowerShell. `$PID` is read as
  a whole variable, so `$PidFile` does not count (#1576, #1685 by @breachato).
- TS/JS: `record` and `fuzz` generate byte arrays for a `Uint8Array` parameter. Before, they
  passed general JSON values, so most cases only recorded the original throwing. A type of your own
  named `Uint8Array` (a Python dataclass, say) keeps its own shape. For a `Uint8Array | null`
  return, an effectful port, or one returning a native `Option` such as `Option<String>`, now gives
  `null`, not `undefined` (#1663, #1701, #1708 by @AyhamJo7).
- CLI: `-V --json` and `--json -V` now print the same version and schemas as `--version --json`
  (#1664, #1682 by @GGGODLIN).
- `map --crates` names a missing folder and the flag that supplied it. JSON errors still use
  `not_found` (#1750, #1789 by @jakezwang).
- `map --write` (also with `--check`) refuses a folder with nothing to map (no source of a
  supported language and nothing else to list) and exits 2, instead of creating
  `rust/PORT_MAP.md` that holds only the "Nothing to map" line. A map written before is left as
  it was, and the error says so (#1707 by @Plastic-time).
- `--float-tolerance` compares a float with a whole value, which Python records as
  `{"$float": "1.0"}`, like any other float. Before, `1.0` against `0.9999999999999999` failed
  while `0.6000000000000001` against `0.6` passed (#1669, #1673 by @AyhamJo7).
- `record --inputs` and `fuzz --generator` refuse a line with an integer that neither `i64` nor
  `u64` holds, naming `{"$int": "digits"}` for Python and Ruby. Before, it was read as the nearest
  float without a word, and the original's answer to that float was recorded (#1666, #1672 by
  @AyhamJo7).
- Go: `record` keeps argument mutations and stdout from calls that panic, and `diff` checks
  both even when the port also panics. Re-record older Go cases that include panics to capture
  these effects (#1698, #1699 by @l1ve709).
- Go: the built-in `print(` and `log/slog`'s top-level `slog.Info(`, `slog.Warn(`,
  `slog.Error(`, `slog.Debug(` and `slog.Log(` count as printing, like `println(` and
  `log.Print`, so `bridge` keeps a function that writes to standard error in Go (#1564, #1689 by
  @sanketpatel32).
- TS/JS: `process.pid`, `process.ppid`, `os.cpus(` and `os.availableParallelism(` count as
  reading the environment, like `os.hostname(`, so `bridge` keeps a function that uses one in
  TypeScript. `process.pid` is read as a whole member, so `process.pidfd` does not count (#1565,
  #1684 by @breachato).
- Ruby: `Kernel.rand(` and `Kernel.puts` count as the global calls, as `Kernel::rand(` and
  `Kernel::puts` already did, so `bridge` keeps a function that rolls `Kernel.rand` in Ruby and
  gives one that prints with `Kernel.puts` a `stdout` parameter. `x.rand(`, `Foo.rand(` and
  `MyKernel.rand(` still do not count (#1569, #1683 by @breachato).
- Java: a method that takes or returns `java.math.BigDecimal` or `BigInteger` still stays in Java,
  but its reason now calls it an immutable JDK value, suggests a `public static` seam that takes and
  returns its `toString()` text, and is no longer passed to its callers, so such a seam over money
  code can be bridged. A method that also reads a singleton, a static field, the clock or the
  default locale, or also takes or returns a project class, keeps that reason, and callers inherit
  it as before; so does a `BigDecimal` imported from the project's own package (#1674, #1677 by
  @bhesaniaaarish).
- `obligations --write` (also with `--evidence`) refuses a folder where `analyze` finds no
  source of a supported language and nothing is listed (no obligation, no open site), and exits
  2, instead of creating `rust/OBLIGATIONS.json` with empty families in a docs folder or a
  mistyped path. A ledger written before is left as it was, and the error says so. A language
  given with `--lang` or in `rust/obligations-source.toml` is listed as before (#1740 by
  @Plastic-time).
- `obligations attest`, `obligations waive` and `obligations --check` refuse a folder where
  `analyze` finds no source of a supported language, nothing is listed and nothing is recorded
  (no case, no stored fallback and no bindings file), such as an empty folder or a mistyped
  `--repo`, and exit 2; the MCP `obligations_check` returns an error. Before, `attest` signed an
  ADR for code that does not exist and `--check` printed the command that attests every family;
  `waive` refused every id there, but created `rust/.rust-anything/obligations.lock`. Now nothing
  is written. The one exception is `attest` and `waive` where `rust/.rust-anything/` is already
  there: they refuse under the lock and leave its empty file. An original with recorded cases and
  no source, such as a binary, is decided as before. `attest` and `waive` read the source once
  they hold the lock, so one that waited for it records the source as it is then (#1321, #1758,
  #1768 by @Plastic-time).
- `spec approve --json` includes the `rust-anything/spec-approve@1` schema, also listed by
  `--version --json`. The saved `spec/approved.json` still uses `spec-approved@1` (#1614, #1791 by
  @jakezwang).
- `spec check`: an approved case that was edited since its approval but still passes counts as
  passing in "approved cases: N of M pass". Before, it counted in the total only, so the line named
  a failure that no `failing` line showed (#1671 by @XiaoBinGan).
- `report`: REPORT.md, `card.svg` and its `aria-label` all say "1 accepted as known difference"
  for one accepted case, and REPORT.md notes "error messages not compared: N checked by class only"
  when errors were matched on their class, as `diff` and `gate` already say (#1675 by @XiaoBinGan).
- `profile`: a Python workload that ends with a non-zero `sys.exit` (a failed self-check, an
  `argparse` error) stops with "the workload failed", like the other runners. `python -m cProfile`
  swallowed the `SystemExit`, so the run was profiled as a success. `python3 -m module` workloads
  still work (#1656, #1681 by @Sinfinal).
- TS/JS: an unannotated parameter whose default is a signed number (`by = -1`, `delta = -0.5`,
  `bias = +2`) is typed `number`, like `by = 1`. Before, it fell to `unknown`, the port took an
  `Option<serde_json::Value>`, and `record` passed it strings, arrays and objects (#1658, #1700 by
  @Sinfinal).
- HTTP recordings can opt into response bindings: capture a generated resource ID and use it
  in later request paths. Response references check that later requests reached the same resource;
  replaying one flow case includes its preceding state changes. Existing recordings are unchanged
  (#1299 by @shiroha777777).
- MCP: `bridge`, `refresh` and `enable` are marked open-world (`openWorldHint: true`) with a note
  saying what they run: `bridge` and `refresh` run rustfmt (and gofmt for a Go crate) on the
  generated code, and `enable` runs cargo and loads the built module. A client that approves
  closed-world or non-destructive tools on its own now asks before `bridge` and `refresh` too, as it
  already did for `build` and `shadow`. The `go` description now says accepted known differences
  stop it at `mismatch`, and that a parenthesised "(run `rust-anything record` first)" is what marks
  a missing recording. `docs/tools.md` says the same (#1645 by @XiaoBinGan).
- C bridge: the link note goes on with the crate folder's own separator, so an `--out` given as
  `rust\add` or an extended-length `\\?\C:\...` path names files Windows can open (follow-up to
  #1643, #1651 by @ifaizk5).
- `map` given a crate folder made by `bridge` maps the crate's repository, as `log` and `rules` do:
  before, it mapped the generated crate, listed its `python/<name>_rs/` wrapper as a unit not
  ported yet, and `--write` put a `rust/PORT_MAP.md` inside the crate. The MCP `map` tool does the
  same (#1667, #1695 by @SPD-RYUK).
- Docs: the Bench page says `bench` prints a slower port as "N.Nx slower" (each row and the overall
  line) and that only `--json` keeps the raw ratio below 1 in `speedup`. The Bench table, the C, Go,
  Java and TS/JS pages and the real-world results they quote use the same wording (#1668, #1696 by
  @SPD-RYUK).
- TS/JS shadow: the shadow module re-exports what it does not wrap (`export * from` each original
  file), so an app importing an exported constant, type or interface through it keeps working. A
  default export is re-exported too when one file of the unit has it; with several, none is, since
  two would not load (#1629, #1697 by @cosmic399).
- Skill: the Java notes (`languages/java.md`) add traps a port met: `Long.parseLong`,
  `Character.digit` and `new BigDecimal(String)` take Unicode digits up to U+FFFF, `String.trim()`
  and `Character.isWhitespace` leave out U+00A0, `split` drops trailing empty strings,
  `Math.abs(Integer.MIN_VALUE)` stays negative, and `gate` has no held-out step for Java (#1678 by
  @bhesaniaaarish).
- PHP: `realpath(`, `posix_getpid(`, `posix_getppid(`, `posix_getuid(`, `posix_geteuid(`,
  `posix_getgid(`, `posix_getlogin(`, `posix_uname(`, `getmygid(` and `date_default_timezone_get(`
  count as reading the environment, like `getmypid(` and `php_uname(`, so `bridge` keeps a function
  that uses one in PHP. `$path->realpath(` and `Foo::realpath(` still do not count (#1571, #1649 by
  @breachato).
- C#: `Environment.ExpandEnvironmentVariables`, `Environment.CommandLine`,
  `Environment.SystemDirectory`, `Environment.Is64BitProcess` and `Environment.GetLogicalDrives`
  count as reading the environment, like `Environment.GetEnvironmentVariable` and
  `Environment.GetCommandLineArgs`, so `bridge` keeps a method that uses one in C# (#1574, #1648 by
  @breachato).
- Java and Kotlin: `Runtime.getRuntime(` and `ProcessHandle.current(` count as reading the
  environment, like `System.getenv(`, so `bridge` keeps a method that asks for the core count,
  memory or process id in the source language. Before, it was bridged and the recording held this
  machine's values (#1579, #1647 by @breachato).
- Go: `user.Current(`, `user.LookupId(` (`os/user`), `runtime.NumCPU(` and `runtime.GOMAXPROCS(`
  count as reading the environment, like `os.Getpid(` and `os.Hostname(`, so `bridge` keeps a
  function that uses one in Go. Before, it was bridged and the recording held this machine's user
  or core count (#1563, #1646 by @breachato).
- Docs: the risk table in how-it-works (and the website's Analyze page) names C in "Clock and
  random numbers" (`time`, `rand`, `clock_gettime`) and among the environment reads of "State
  outside the arguments", which `analyze` already reports for C (#1584, #1644 by @ifaizk5).
- C bridge: the note after `bridge` names the library and header under the crate folder
  (`rust/add/target/release/libadd_rs.a`, `rust/add/include/add_rs.h`) instead of paths
  relative to a folder the user is not in, and names the shared library this platform builds:
  `.so`, `.dylib`, or `.dll` with its `.dll.lib` on Windows, where the static library is
  `add_rs.lib` (#1586, #1643 by @ifaizk5).
- C: `write(1, ...)`, `write(STDOUT_FILENO, ...)` (and `2` / `STDERR_FILENO`) and the
  `<wchar.h>` prints (`wprintf`, `fwprintf`, `vwprintf`, `vfwprintf`, `putwchar`, `putwc`,
  `fputwc`, `fputws`) are seen as printing, so a function that calls them stays in C instead of
  being bridged. `write` to any other descriptor is not a print (#1582, #1642 by @ifaizk5).
- C exports that reach printing through same-file static helpers stay in C. The recording cannot
  compare their output (#1640, #1650 by @l1ve709).
- Python: `os.getlogin(`, `os.getuid(`, `os.getgid(`, `os.cpu_count(`,
  `multiprocessing.cpu_count(` and `platform.node(` count as reading the environment, like
  `getpass.getuser(`, `os.getpid(` and `socket.gethostname(`, so `bridge` keeps a function that
  uses one in Python. Before, it was bridged and the recording held this machine's login name,
  user id, core count or host name (#1567, #1639 by @breachato).
- C# bridge: captures `Console.Out.Write` and `Console.Out.WriteLine` in recorded cases just
  like `Console.WriteLine`. Functions that use `Console.OpenStandardOutput` stay in C# because
  the raw stream bypasses the recorder's writer (#1573, #1632 by @zy19940510).
- C: when every export of a unit stays in C, `analyze` names the first one and the reason
  `bridge` gives, as for the other languages, if its signature crosses the C ABI fine: `int
  home_len(int x)` that reads `getenv` is told to pass what it reads in as a parameter, not to
  bridge a wrapper with plain arguments. The C ABI note stays for exports that take a function
  pointer, a pointer or a struct by value (#1583, #1630 by @ifaizk5).
- `obligations` is faster on large repositories, with the same ledger. For Python and TypeScript it
  reads the files of the inventory on up to 8 threads and applies them in the same order. For the
  languages with a line-based error-path reader, the error paths of all the functions of a file
  are read from one reading of the file instead of one per function; a language with no error
  paths (C) no longer opens its files for them; and a language without a tree reader no longer
  scans for risks just to count syntax errors. Median of 3 runs: on django 5.9 s to 3.8 s, on
  redis 11.4 s to 5.2 s (#1634 by @kolinabir).
- Ruby: `record` gives a file's string parameters the Unicode regex traps when the file holds a
  regex literal anywhere: a `case` pattern (`when /\A[a-z]+\z/`), a `%r` with any delimiter
  (`%r[…]`, `%r!…!`), and a literal passed where the text check did not look (`s.grep(/re/)`,
  `s.gsub( /re/, " ")`). The file is now parsed for the literal, as `lang::ruby::scan` already
  parses it for the regexes that need `fancy-regex`, instead of the text being searched for the
  shapes a file might use. Before, `/\w/` in a `case` pattern left the port's `\w` untested
  (ASCII in Ruby, Unicode in Rust), so such a port could pass `diff` and `gate` while answering
  differently on `ſ` or `K` (#1636 by @XiaoBinGan).
- Obligations: a Python class that a package's `__init__.py` re-exports under its own name is
  listed once, at the file that defines it (`export:src/textkit/stack.py#Stack`), the id `gate`'s
  coverage check prints, so `obligations waive` accepts that id. Waivers and case bindings saved
  with the old `__init__.py` id still count (#1317, #1594 by @athrvd77).
- MCP: `diff` and `bench` on a bridged crate with no `cases.jsonl` answer `no_recording` with
  `rust-anything record <crate>` as the next step, as the CLI's `not_recorded` does, instead of
  `failed` with no next step. `diff` on a folder that was never bridged says to run
  `rust-anything bridge` first (`not_bridged`), as the CLI does, instead of telling the agent to
  record a crate that is not there (#1326, #1327, #1631 by @XiaoBinGan).
- `enable` on a C crate gives the C steps instead of the shadow-module sentence written for
  TS/JS, Python and the others: link `target/release/lib<name>.a` in place of the C objects to
  switch to Rust, or run `rust-anything shadow`, compile the original C sources with the `-D`
  flags in `shadow/flags.txt` and link the shadow to compare both. A C shadow is linked, not
  imported, and never reads `RUST_ANYTHING_MODE` (#1410, #1418 by @jay23606).
- MCP: a `build_failed` from a call whose path is a repository (`app_front_door`, `app_wire`,
  `app_drift`, `app_lift`) says the compiler errors to fix are in `<repo>/rust/app`, instead of
  `rust-anything build <repo>`, which builds unit crates and failed on the folder it named. Calls
  that pass `crate` keep the `rust-anything build <crate>` hint (#1469, #1552 by @XiaoBinGan).
- TS/JS bridge: an export named `run`, `panicMessage` or `wireIo`, or `area` next to `areaWire`
  (napi) or `areaInner` (wasm), no longer makes `lib.rs` define the same function or `js_name`
  twice. `lib.rs` has helpers and `<name>_wire` or `<name>_inner` functions of its own, so a
  binding that would repeat one of those names is written with a trailing `_` in Rust (`run_`),
  and a wire function whose `<name>Wire` is an export's name is registered as `<name>Wire_`.
  Each export keeps its `js_name` (#1496, #1512 by @kolinabir).
- TS/JS bridge: a wire function's `js_name` also stays clear of a class's: with exports `area` and
  `areaWire` and a class `areaWire_`, the wire function of `area` is registered as `areaWire__`
  (#1496, #1595 by @kolinabir).
- TS/JS bridge: a class named `Box`, `String`, `Result`, `Vec`, `Option`, `JsError` or `JsValue`
  gives a crate that builds. The Rust struct would hide the standard or wasm-bindgen type for the
  rest of `port.rs` and `lib.rs`, so it is written as `BoxClass` and so on. JavaScript still sees
  `Box` through `js_name`, and the doc comment still says ``Port of class `Box` `` (#1495, #1511 by
  @kolinabir).
- Python: a function with no return annotation that returns a `lambda` or a `def` of its own
  (`return add`, `return (lambda x: x * k)`) stays in Python with "returns a function", as it
  does with `-> Callable[...]`. Before, every case recorded the same `{"$object": "function"}`
  and a port returning that constant passed `diff` and `gate`. A function that only calls a
  `lambda` (`return sorted(xs, key=lambda x: -x)`) is still bridged (#1484, #1536 by @SPD-RYUK).
- `app record` and `app drift` recognize documented invocations of the configured script,
  such as `python3 cli.py hello` or `node cli.js hello` (#1325, #1558 by @l1ve709).
- The commands printed by `obligations <repo> --check` now target the repository you checked,
  including when its path contains spaces. Rust callers must now pass that path to
  `standing_text(&standing, repo)`. Use `standing_text(&standing, ".")` for the current directory
  (#1305, #1638 by @gezerui888).
- Python bridge: a top-level `async def` stays in Python (`async: calling it returns a coroutine,
  not its result`, or the async-generator form) instead of being scaffolded into a crate that
  cannot build; a unit whose exports are all async is refused, and the TypeScript async note no
  longer appears for Python units (#1481, #1540 by @sanketpatel32).
- Python: a class constructor or method parameter the binding renamed to snake_case (`maxLen`
  -> `max_len`) is accepted under the original's keyword name in the generated package, whether
  the class otherwise uses the plain native alias or the wrapper written for structured values.
  Giving one parameter under both names still raises `TypeError` (#1443, #1547 by @sanketpatel32).
- Python: `analyze` lists "State outside the arguments" for any use of `os.environ`, and for
  `Path.home`, `Path.cwd`, `os.path.expanduser` and `socket.gethostname`, however they were
  imported. `bridge` already kept such functions in Python, while `analyze` could call the unit
  ready with readiness 100 (#1453, #1550 by @AyhamJo7).
- Swift: `analyze` no longer counts a string join (`"a" + name`, `dir + "/" + file`) or
  arithmetic with a float literal (`x / 2.0`) as a runtime trap, since neither can trap, so such
  a unit's readiness no longer drops for them (#1454, #1549 by @AyhamJo7).
- C#: `analyze` flags target-typed collection construction (`HashSet<string> seen = new();` and
  field declarations such as `private readonly Dictionary<string, int> counts = new();`) under
  hash iteration order, as it already does for `new HashSet<string>()` and
  `new Dictionary<string, int>()` (#1301, #1562 by @sanketpatel32).
- `new` rejects the Cargo-reserved binary names `deps`, `examples`, `build` and `incremental` (as
  the folder name or `--name`) before writing a scaffold (#1537, #1538 by @isnaenihidayat).
- `app replay` tells you to record cases first when the case directory is missing or empty.
  It suggests `--build` when cases exist without a saved command (#1589, #1591 by @zy19940510).
- `app wire` now identifies unsupported PHP, C#, PowerShell and Swift library units before running
  the gate and explains how to use the wrapper (#1467, #1543 by @gezerui888).
- Ruby: `DateTime.now`, `Time.current` and `Process.clock_gettime` count as clock reads, also
  written from the root (`::DateTime.now`), so `bridge` keeps a function that uses one in Ruby and
  `analyze` lists it. Longer names (`Time.current_offset`, `DateTime.now?`) and calls on another
  owner (`Foo::DateTime.now`, `MyTime.current`) do not count (#1307, #1546 by @brixtonpham).
- C#: `DateTime.Parse("09:00")`, `DateTimeOffset.Parse` and a `ParseExact` whose format has a time
  and no date (`"HHmm"`) count as clock reads, since .NET fills in today's date, so `bridge` keeps
  such a function in C# and `analyze` lists it. A string or format with a date, and
  `DateTimeStyles.NoCurrentDateDefault`, still compute from their arguments, as in PowerShell
  (#1560 by @XiaoBinGan).
- C#: `TimeProvider.System` counts as reading the clock, so `bridge` keeps a function that takes
  nothing and calls `GetUtcNow`, `GetLocalNow`, `GetTimestamp` or `LocalTimeZone` on it, and
  `analyze` lists it. A `TimeProvider` passed in as a parameter still does not count (#1575, #1670
  by @Ilhan-separ).
- `gate`'s `error cases` line says what it counts and names it: "the 1 function that raises an
  error on purpose (`chunk`) has a recorded failing case", and up to three names, then "and N
  more", when there are several. It no longer reads as if only one function can fail next to a
  `panics` line that lists the others (#1460, #1548 by @MannXo).
- TS/JS napi bridge: an export or method named like a Rust keyword, such as `move`, `match` or
  `loop`, gives a crate that builds. napi-derive builds helper names from the binding's Rust name,
  and `r#move_c_callback` is not an identifier, so the binding is now written as `move_` in Rust.
  JavaScript still calls `move`, through the unchanged `#[napi(js_name = "move")]`, and the
  binding still calls `port::r#move` (#1483, #1505 by @ifaizk5).
- `analyze`, `map` and `obligations` scan the files of a repository on up to 8 threads instead of
  one, and the results come back in the same order. On django, `analyze` went from 2.3 s to 1.0 s
  and `obligations` from 5.9 s to 4.6 s; on redis, `analyze` went from 3.7 s to 2.3 s, and
  `analyze` on typeorm is 14 to 17% faster.
  Each thread gets the stack `obligations` gives the biggest file. `app` shares the same helper
  for its parallel runs (#1514 by @kolinabir).
- Python bridge: a class method or constructor helper can no longer clash with a top-level function
  or another class (`Square.area` next to `square_area`, `Square.__init__` next to `square_new`,
  `Grid.cell_count` next to `GridCell.count`, or `Box.area` next to `box_area`). Class helpers now
  live as associated functions inside an `impl <Class>` block instead of top-level functions; Python
  callers stay unchanged (#1502, #1517 by @brixtonpham).
- The website's `go` page says `go` runs `enable` only for TS/JS and Python ports. For Go, Java
  and Ruby it stops once every case matches and the gate passes, and names `rust-anything shadow`
  to switch the port in. Its `report` example names the report inside the crate,
  `rust/dedupe-rs/report/REPORT.md`. The Tamil copy matches (#1378, #1559 by @NginxL).
- `analyze`'s note for a unit whose exports all stay in the original writes the reason as
  `bridge` does (`` `walk` stays in Python: generator: returns a lazy iterator ``), and says "Pass
  what it reads in as a parameter" only when the export is kept for what it reads: the clock, the
  environment, app state. One kept for its shape, such as a generator or a function that calls its
  parameter, is told that porting it means adding a data-only function (#1461, #1554 by @ifaizk5).
- Python: `diff` compares a mutated keyword argument under its original name. A port that
  sorts the same list passed as `itemList` now matches even when the binding calls it `item_list`
  (#1556 by @l1ve709).
- Python recording and replay detect mutations that replace an integer with an equal boolean,
  such as changing a list element from `1` to `True`. Re-record Python cases that may have missed
  this change before comparing them with a port (#1557 by @l1ve709).
- PowerShell: `[datetime]::Parse('9 AM')` (an hour with AM or PM and no colon) and a `ParseExact`
  whose format has a time field but no date field (`'mm:ss'`, `'ss.fff'`) count as clock reads,
  since both take today's date, so `bridge` keeps such a function in PowerShell and `analyze` lists
  it (#1456, #1555 by @XiaoBinGan).
- Python: `record` adds the Unicode regex traps to a file that imports `re` or `regex` in any
  form: with CRLF line endings, in a list (`import os, re`), under an alias (`import re as rx`),
  on the last line with no newline, or inside parentheses. `import requests`, `import result`,
  `from re_utils import x` and imports written in comments or strings still do not count (#1306,
  #1545 by @brixtonpham).
- MCP `fuzz`, `go`, `bench` and `report` now validate zero numeric arguments before resolving paths,
  and report the tool argument name and value (for example, `` `cases` must be at least 1, not 0 ``)
  instead of CLI flags. `go` also reports a missing `agent` for `rounds` as `invalid_arguments`
  (#1310, #1520 by @jwalith4418-Mj).
- The tools reference no longer says `build`, `diff`, `shadow` and `spec_check` run the
  original's code: each open-world tool now names what it actually runs. `build` runs
  cargo, `diff` replays recorded cases against the built port, `shadow` runs `gofmt` for
  generated Go modules, and `spec_check` runs cargo and the built app against spec cases
  (#1353, #1528 by @zichen0116).
- `docs/faq.md`, `docs/STATUS.md`, `docs/languages.md`, their Tamil copies and the skill's Swift
  notes (`languages/swift.md`) no longer list `bench` among what Swift lacks: `bench` has timed
  Swift crates since #1052. The Swift row of `docs/STATUS.md` names `bench` among what was tested in
  `tests/swift.rs` (#1462, #1518 by @Plastic-time).
- Shadow: the MCP `shadow` tool, `docs/tools.md`, the Shadow page and the two `how-it-works`
  tables now name the switch each language reads: `RUST_ANYTHING_MODE=old|shadow|new` for TS,
  Python, Go and Ruby, `-Drust-anything.mode=old|shadow|new` (a JVM property) for Java and Kotlin,
  and no switch for C, whose shadow always returns the original's result. The per-unit
  `RUST_ANYTHING_UNIT_<NAME>=original` is documented for every shadow but C (#1465, #1542 by
  @Bindles).
- Ruby: `Dir.getwd`, `File.expand_path(`, `File.absolute_path(` and `$$` count as reading the
  environment, like `Dir.pwd` and `Process.pid`, so `bridge` keeps a function that uses one in
  Ruby and `analyze` lists it under "State outside the arguments". Before, such a function was
  bridged and the recording held this machine's directory or process id (#1447, #1519 by
  @breachato).
- A mutator written with a space before its parenthesis (`Collections.sort (xs)`,
  `xs.sort (null)`, C# `xs.Sort ()`) counts as changing its argument, as the same
  spacing already counts for `getenv ('HOME')` and `time (NULL)` (#1503), so `bridge` keeps such a
  function instead of bridging a port whose recording never compares the argument (#1499, #1541 by
  @Bindles).
- `app wire` and `app lift` say that a CLI unit is reached through whole commands: `app wire`
  refuses a `rust/app/src/main.rs` that never calls `units::dispatch` (a command answered in Rust
  before it would never reach the unit), its "name the commands" error and lift's "no unit is
  wired" blocker explain that a unit's helpers are called from the glue of a wired command, and
  `docs/whole-apps.md` describes moving that Rust code into the glue (#1477, reported by
  @alfa-reza).
- Python: a `str` where a high surrogate code point comes right before a low one
  (`chr(0xDC00) + chr(0xD800) + chr(0xDC00)`) now crosses the PyO3 bindings and the recordings as
  `{"$codepoints": [...]}`, so it no longer becomes the same `{"$utf16": [...]}` as
  `"\udc00\U00010000"` and a replay that confuses the two fails. Other strings with lone
  surrogates keep `$utf16`, so existing recordings stay valid. A `record --inputs` line that fails
  to parse (a JSON escape of a lone surrogate) names both markers (#1477, reported by @alfa-reza).
- CONTRIBUTING's test list names `tests/obligations_source.rs`, so
  `contributing_lists_every_integration_test_suite` passes again (#1526 by @Plastic-time).
- `obligations` reads `rust/obligations-source.toml` when the repository does not show the
  original: `lang` forces the language, `entry` names its executables (read even when ignored or
  without an extension, so the app counts as a CLI and its error paths count, but not its
  functions as exports), and `commands` and `flags` list what no detector can see (a dispatch
  table, `getattr`). `obligations --check` and `app lift` read the same file; `--check --lang`
  is accepted when it matches the file and otherwise says to write it there, instead of being
  refused. An entry where no command or flag was detected is reported as a site on that family,
  never as a library (#1477, reported by @alfa-reza).
- `go` and `profile`, given a workload they cannot run for Python or Go, suggest the command with
  the subcommand that was run and the repository as it was given (`` `rust-anything go app --
  python3 bench.py` ``), as their unsupported-language errors already name the subcommand. Before,
  both said `rust-anything profile . -- ...`, which under `go` profiles the current folder and ports
  nothing. A Node too old for `--cpu-prof` in `NODE_OPTIONS`, given a wrapper such as `npx`, also
  says `go` cannot reach the node, not `profile` (#1309, #1521 by @Plastic-time).
- C: `putc`, `fputc`, `dprintf`, `vprintf` and `vfprintf` count as printing, as `printf` does,
  so `bridge` keeps a function that calls one in C with the reason ``prints (`putc`)``. Before, a
  port that dropped the output passed `diff`. A member call such as `ops->putc(c)` is still not a
  print (#1500, #1501 by @iyazici00).
- C#: `Environment.ProcessId`, `Environment.ProcessorCount`, `Environment.OSVersion`,
  `Environment.UserDomainName`, `Environment.GetCommandLineArgs` and `AppContext.BaseDirectory`
  count as reading the environment, as `Environment.CurrentDirectory` does, so `bridge` keeps a
  method that reads one in C# and `analyze` lists it under "State outside the arguments" (#1449,
  #1492 by @Alkhanizi-hashem).
- `app front-door`, when it reads a folder as a library and finds no export, gives the full server
  command, `` `rust-anything app record <repo> --http -- <command>` ``, and says that requests its
  docs do not show go in `--inputs <requests.jsonl>` before `--`. Before, it said to add `--http
  <requests.jsonl>`, but `--http` takes no value: the file was refused as an extra argument, or
  taken for the repository (#1458, #1522 by @Plastic-time).
- `docs/STATUS.md` and its Tamil copy no longer list a CLI front door under Python's `package`
  cell: `package` lays out npm packages only for the front door of a Node CLI (run as
  `node node_modules/<package>/<file>`) and refuses any other, such as `python3 tool.py`. The test
  of that refusal now checks its message (#1472, #1494 by @iyazici00).
- A missing argument under `--json` names every missing argument in the error's message, as in
  `the following required arguments were not provided: <REPO>, <UNIT>`, where it stopped at the
  colon. Other usage errors keep their message (#1459, #1493 by @P-r-e-m-i-u-m).
- `app lift`, when no unit is wired yet, gives the `app wire` command `app front-door` printed, with
  the repository as it was given: `` `rust-anything app wire <repo> <unit> --command <name>` `` for
  a CLI (the app's own name when only its root command was recorded), `--route` for a server and
  `<unit crate>` for a library. Before, it said only `rust-anything app wire`, which fails on its
  missing arguments. Both commands now come from one place, and on native Windows the server's route
  is double-quoted, so cmd also reads it as one argument (#1324, #1523 by @Plastic-time).
- A test runs `app lift` on a relative folder, so the `app wire` command in its "no unit is wired
  yet" blocker is checked to keep the folder as it was given on every system, not only where the
  temporary folder's path differs from its canonical form (#1705 by @Plastic-time).
- `enable`'s refusal when recorded cases differ names the crate in the command it points at
  (`` `rust-anything diff <crate>` shows them ``), and `gate`'s fix for a failed `ported` check
  names the crate's `src/port.rs` and `rust-anything gate <crate>`. Before, both left the crate
  out, so the command failed when run from the repository root (#1485, #1487 by @badrisatyam1-ctrl).
- `map` no longer counts "0 of 0 units have a Rust port.", which reads like a finished, empty port.
  In a folder with no source file of a supported language and nothing else to list, it says
  ``Nothing to map under `<repo>`: no source files of a supported language (...)`` and leaves out
  the `map --write` hint; `map --json` carries `analyze`'s warning as `no_source`. When `analyze`
  finds source but no unit (every file ignored, compiled files only), it says so and points at
  `rust-anything analyze <repo>` for why, keeping the rest of the map (#1444, #1524 by
  @Plastic-time).
- Python bridge: a function named `error`, `port`, `native_module` or `unpickled_error`, or two
  named `area` and `area_inner`, gives a PyO3 crate that builds. Each `#[pyfunction]` wrapper and
  method is written as `<name>_py` in Rust, so it no longer clashes with the crate's own items;
  Python still calls `shapes.error(3)`, through the unchanged `#[pyo3(name = "error")]` (#1482,
  #1489 by @badrisatyam1-ctrl).
- `analyze` maps `laravel/framework` to Laravel Rust (`laravel-rust`, beta), with fit `partial`.
  Units that import `Illuminate\...` are no longer Blocked with "`laravel/framework` has no Rust
  equivalent". `analyze --whole-app` on an app whose `composer.json` requires `laravel/framework`
  asks whether to port to Laravel Rust or to a plain axum app, and recommends Laravel Rust, pinned
  to an exact 0.x version, with every route recorded first. Slim, Symfony, Laminas, CakePHP and Yii
  still map to axum with fit `none` (#1486, #1488 by @boracomet).
- PHP: `sys_get_temp_dir()`, `getmypid()`, `getmyuid()`, `get_current_user()` and `php_uname()`
  count as reading the environment, as `getcwd()` and `gethostname()` do, so `bridge` keeps a
  function that calls one in PHP and `analyze` lists it under "State outside the arguments" (#1448,
  #1478 by @Alkhanizi-hashem).
- Go: `os.Getpid()`, `os.Getppid()`, `os.Getuid()` and `os.Getgid()` count as reading the
  environment, and `time.Until()` as reading the clock, the mirror of `time.Since()`, so `bridge`
  keeps a function that calls one in Go and `analyze` counts it (#1455, #1479 by @Alkhanizi-hashem).
- On Windows, usage lines and errors name `rust-anything`, not `rust-anything.exe`, so
  `website_cli_help_matches_the_binary` passes there and `UPDATE_CLI_HELP=1` or `npm run cli-help`
  no longer writes `.exe` into `website/content/cli-help.json`. `npm run cli-help` finds the built
  `rust-anything.exe` and the Windows CI job runs `tests/cli_help.rs` (#1527 by @Plastic-time).
- Swift: `FileManager.default.temporaryDirectory`, `NSUserName()` and `NSFullUserName()` count as
  reading the environment, as `NSTemporaryDirectory()` and `NSHomeDirectory()` do, so `bridge` keeps
  a function that calls one in Swift and `analyze` lists it under "State outside the arguments"
  (#1457, #1491 by @Alkhanizi-hashem).
- npm: `rust-anything` no longer bundles the binaries of all five platforms (210 MB unpacked). Each
  platform's binary is its own package (`rust-anything-darwin-arm64`, `-darwin-x64`, `-linux-arm64`,
  `-linux-x64`, `-win32-x64`), listed as an optional dependency, so `npm install` and `npx` fetch only
  the one for the machine (about 35 MB unpacked, 9 MB download). The `rust-anything` command is
  unchanged; when the platform package is missing (installed with `--omit=optional`) it says so.
- Install with Homebrew (`brew install erkamyaman/tap/rust-anything`), Scoop (the
  `erkamyaman/scoop-bucket` bucket), a `.deb` for x86_64 and arm64 Linux attached to each release,
  or Nix (`nix run github:erkamyaman/rust-anything`). The release workflow builds the `.deb` files
  with cargo-deb and updates the Homebrew formula; the Scoop manifest updates itself (#1285).
- `app replay`'s note about cases missing from `rust-anything.cases.json` says `1 case is not` and
  `its` for one case, and names the cases (up to five, then `and N more`), where it said
  `1 cases are not` and gave nothing to find them by (#1312, #1442 by @Alkhanizi-hashem).
- `gate`'s `coverage` check says `1 of the unit's exports has no recorded case` when a single
  export has none, instead of `have`; two or more keep `have` (#1302, #1441 by @MannXo).
- `bridge` on a C function named like a Rust keyword (`mod`, `match`, `where`) writes `r#mod` in
  `port.rs`, in the `port::` calls and for the exported function in `lib.rs`, so the crate builds
  and still exports the symbol `mod`; it used to write `fn mod` and fail to compile (#1333, #1427 by
  @nmnhut0208).
- The MCP `port_unit` prompt takes `"language": "ts"`, the name `analyze --json` reports and every
  tool's `lang` takes, and adds the TypeScript notes; `typescript` still works. Its argument
  description and its error list `ts`. Before, `ts` was refused as an invalid parameter (#1329,
  #1426 by @nmnhut0208).
- PowerShell keeps functions with `[char]`, `[System.Char]`, or character array parameters in
  PowerShell. Bridging those parameters as strings produced inputs that failed to bind (#1342, #1440
  by @athrvd77).
- Recorded SMTP attachments preserve literal percent escapes in plain pieces of a split filename
  (#1314, #1439 by @athrvd77).
- C# wrapper headers, generated `README.md`, and `shadow` refusals now name the unit's actual
  `<namespace>.Rust` namespace(s) and first real class alias instead of `<namespace>.Rust` and
  `Acme.Text.Rust.Slug` (#1381, #1434 by @m3lonxd).
- `gate`'s `accepted diffs` check now prints a single `--accept-known-diffs <N>` command when both
  rules fail (naming the count that clears both), and updates `fix:`, `gate --help`, and MCP tool
  documentation to clarify entries vs. accepted cases (#1349, #1432 by @m3lonxd).
- `profile` and `go` on a C repository say they do not run C workloads yet and name Instruments'
  Time Profiler on macOS alongside `perf record -g` on Linux, matching other unsupported languages
  (#1398, #1430 by @m3lonxd).
- Python: `time.localtime()`, `time.gmtime()`, `time.strftime()`, `time.ctime()`,
  `time.asctime()` and `datetime.today()` count as reading the clock in `bridge` and `analyze`.
  `analyze` also counts `datetime.today()` after `from datetime import datetime`, which resolves to
  `datetime.datetime.today`. Before, a function that called them was bridged as pure (#1403, #1420
  by @Alkhanizi-hashem).
- PHP: `gmdate()`, `idate()`, `getdate()`, `localtime()`, `mktime()`, `gmmktime()`, `strtotime()`
  and `gettimeofday()` count as reading the clock, as `date()` and `time()` do. Before, a function
  that called them was bridged as pure, and `analyze` left them out of "Clock and random numbers"
  (#1407, #1419 by @Alkhanizi-hashem).
- CONTRIBUTING's "Set up" table has a Kotlin row (`kotlinc` and a JDK 17+), and its C row says
  the C tests also need Python 3.9+, which calls the library through ctypes. A test checks that
  the table has a row for every language (#1352, #1395 by @iyazici00).
- `bench` mixed verdicts now recommend `rust-anything enable <crate> --only <faster>` for TS/JS and
  Python units, the ones `enable` can switch on in part, and tell other languages to keep calling
  the original for the slower functions, instead of `bridge --keep`, which refuses an existing
  crate. Its `diff` hints name the crate: `rust-anything diff <crate>` (#1356, #1431 by @m3lonxd).
- `obligations --evidence` ends with `1 of 3 obligations has no recorded case` for a single
  one. With no obligations at all, it and `app record` say that none were listed and point to
  `rust-anything obligations` for the families it could not enumerate, instead of `0 of 0`, which
  read like a pass; the extra blank line before that line is gone (#1374, #1394 by
  @Alkhanizi-hashem).
- The `Arguments:` line of `drift-report.md` stays one code span when an argument holds a
  backtick: it opens and closes with more backticks than any run inside, as CommonMark asks, where
  a single backtick used to end the span early (#1323, #1393 by @Alkhanizi-hashem).
- `setup --dry-run` and `setup --remove --dry-run` list each file as `would add`, `would update` or
  `would remove`, instead of `added`, `updated` or `removed` as if it had been written; the real
  run and `--json` are unchanged (#1371, #1392 by @Alkhanizi-hashem).
- Every command that takes a crate folder (`diff`, `gate`, `record`, `build`, `fuzz`, `bench`,
  `report`, `shadow`, `enable`, `disable`, `refresh` and `package`) says ``no folder <path> (run
  `rust-anything bridge` first)`` for a folder that is not there and ``no rust-anything.json in
  <path> (run `rust-anything bridge` first)`` for one with no manifest, on one line with no
  operating system error. A manifest that exists but cannot be read keeps its error. Before, they
  said ``reading <path>/rust-anything.json (run `rust-anything bridge` first): No such file or
  directory (os error 2)`` or ``resolving <path> (...): No such file or directory (os error 2)``
  (#1355, #1361 by @kolinabir).
- PHP: `shuffle()`, `str_shuffle()`, `array_rand()`, `random_bytes()` and `lcg_value()` count as
  randomness, as `rand()` does. Before, a function that picked or shuffled with them was bridged as
  pure, and each recorded case was one draw no port could repeat (#1340, #1360 by
  @Alkhanizi-hashem).
- A usage error under `--json` (a bad flag value, an unknown option, a missing argument) prints
  the error JSON on stdout with code `usage` and clap's first line as the message, like every other
  failure. Before, clap exited before `run()` and stdout stayed empty. `--help`, `--version` and
  runs without `--json` print what they did before (#1351, #1369 by @zichen0116).
- `--version --json` lists the schemas for `analyze`, `profile`, `obligations`, and the
  evidence, standing and fallbacks reports (#1350, #1386 by @stack-rishi).
- Picking at random from a collection counts as randomness: Swift `.shuffled()` and
  `.randomElement()` (the entries never matched, since a name after `.` is skipped), Ruby `.shuffle`
  and `.sample`, and Java and Kotlin `.shuffled()`, `.random()` and `Collections.shuffle(`. Before,
  such a function was bridged with one recorded case the port could never match again (#1257, #1276
  by @jakalijey).
- The website home page lists Swift: in the language grid (Tested), the hero animation's "also"
  line, the page description and the languages without batches, and the stat says 11 languages
  (#1265, #1275 by @jakalijey).
- `map --help` and `docs/how-it-works.md` say that `map --check` also exits 1 when a recording
  cannot be trusted (fingerprint missing, cases edited, removed or dropped), not only when an
  original changed (#1252, #1273 by @jakalijey).
- `fuzz` ends its list of mismatches with `- ... and N more` when more cases failed than it shows,
  as `app replay` does. Before, the first 20 read as all of them (#1261, #1272 by @jakalijey).
- Go: a `range` is a hash iteration order risk only over a map literal, a `maps.` call or a name
  declared as a map. Before, any operand with `map` in its text counted, so ranging over a slice
  named `bitmap`, `roadmap` or `mapping` was reported as a high-severity risk (#1255, #1271 by
  @jakalijey).
- C#: `DateTimeOffset.Now` and `DateTimeOffset.UtcNow` count as reading the clock, as `DateTime.Now`
  does. Before, a function that read the clock through `DateTimeOffset` was bridged as pure, and its
  one recorded case was one moment that `diff` never matched again (#1256, #1270 by @jakalijey).
- `bridge -o` and `package -o` name the output directory when it cannot be read or created.
  The error also includes the underlying filesystem error (#1756, #1790 by @jakezwang).
- `package` takes `-o` for `--out`, as `analyze` and `bridge` do. Before, `package -o dir` was
  refused as an unknown argument (#1249, #1269 by @jakalijey).
- PHP, Swift and C: when a unit has functions that stay in the original language (a variadic one,
  one with a pointer parameter, one named with `--keep`), the cut-over advice names them and says
  to move them out of the original file first: in the crate's README and the wrapper's header for
  PHP and Swift, in the `shadow` refusal, and in what `bridge` prints for C. Before, the advice
  was to load the wrapper (or link the library) in place of the original, which also removed the
  kept functions from the app: PHP failed with `Call to undefined function`, Swift did not compile
  and C did not link (#1198, #1240 by @boracomet).
- On Linux, checking whether a port is free no longer opens a listener. While another thread was
  starting a process, such a listener could stay open after the check, so the server then started
  on that port failed with `Address already in use`, or a client got `Connection reset by peer`
  (#1239, #1241 by @AyhamJo7).
- `analyze` no longer reports "Hash iteration order" for a Python set that is tested where it
  is written (`c in {'a', 'b'}`, `c not in set(x)`): no code can see its order. A set held by a
  name is reported as before (part of #1235, #1236 by @AyhamJo7).
- `bridge --as-json` explains its TS/JS scope when used on another language. The CLI and MCP help
  name that scope as well (#1201, #1226 by @Plastic-time).
- `app drift` lists a case whose recording was edited, marked skipped or removed under "Recording
  changed" (verdict `recording edited`, `recording skipped` or `recording removed`, and `recording`
  in `--json`), not as "original changed": it says to record again or restore the files, and
  `drifted` stays true (#1258, #1289 by @jakalijey).
- When cases do not answer, `app record` says "The 1 that did is written" for one case, and says
  "the cases recorded before were kept" only when the folder had a recording before this run
  (#1259, #1284 by @jakalijey).
- `app record --timeout` help and the MCP `app_record` tool say the timeout is saved with the cases
  and kept by a later record, 30 seconds unless it was changed, instead of "default 30" (#1251,
  #1283 by @jakalijey).
- `doctor --json` has a top-level `"ok"` that matches the exit code, and the text verdict names the
  required checks that failed (`Something required is missing: Claude Code mcp, Claude Code skill.`)
  instead of listing cargo, the MCP server and agent setup whichever one failed (#1262, #1281 by
  @jakalijey).
- `gate` refuses `--held-out-seed` together with `--held-out-cases 0` before running any check
  (the MCP `gate` tool too), instead of passing and ignoring the seed, and `--held-out-cases 0`
  says the check is off once, in its `held-out` row, not also in a note above the table (#1250,
  #1282 by @jakalijey).
- The website's Coverage and Gate pages say `record` measures lines for Python too, and that gate's
  `coverage` check fails for an export with no recorded case unless it is waived; the line count
  stays information only (#1263, #1286 by @jakalijey).
- The website's agent setup and quick start pages name OpenCode with the other four agents, the
  "Works with" table has an OpenCode row, and the MCP server paragraph names every tool
  `rust-anything mcp` lists, which `tests/skill.rs` now checks (#1264, #1288 by @jakalijey).
- `llms.txt` and the "What is rust-anything" page name all eleven languages, split into Verified
  and Tested as the README does, with no "preview", and the page lists OpenCode with the other
  agents (#1266, #1294 by @jakalijey).
- Java `record`, `diff` and the other commands that compile the driver pass javac the source
  files in an argument file instead of on the command line, so a project with hundreds of
  sources no longer fails on Windows with `os error 206` (#1292, #1295 by @jakalijey).
- Java and Kotlin bridges use positional parameter names inside generated JNI glue, and the
  wrapper and `<Class>Shadow` methods name their own locals `raFx`, `raAfter`, `raExpected`,
  `raActual` and `raErr`. Source parameters such as `env`, `e`, `slot`, `fx` or `expected` no
  longer collide with generated bindings, so the crate builds and javac compiles the Java (#1334,
  #1593 by @athrvd77).
- `diff` no longer calls a library stale on a file system that keeps only whole seconds (a crate
  on a Windows drive under WSL): a library dated on a whole second is compared with the sources
  by seconds, so the `Cargo.lock` its build wrote earlier in that second is not newer (#1293, #1296
  by @jakalijey).
- Java: a string with a lone UTF-16 surrogate (such as `substring` cutting an emoji in half) is
  now written as `{"$utf16": [code units]}`, as the other languages do, and the driver accepts
  that marker as a `String` argument. Before, the driver wrote `\ud83d` on its own, which a strict
  JSON reader refuses, so `record` ended with `unexpected end of hex escape` and `diff` and
  `gate` could not read the recording back. This covers a `String`, a `char`, and values inside
  lists and maps (Kotlin and Android use the same driver). An exception message and a map key
  stay text, with a lone surrogate replaced by U+FFFD. A recording made before this change still
  holds the old escapes: record it again (#1291, #1298 by @alex00010).
- `app record` on a server refuses a case whose body the two runs share nothing of, and names
  it. Another program can take the port after the check and before the server listens, so one
  run talks to it; the two answers then differed everywhere and the case was saved as `[..]`,
  which accepts any one-line body. A body that is random by design records with
  `--normalize name=regex` for the part that changes (#1268, reported by @AyhamJo7).
- The MCP server (`rust-anything mcp`) speaks protocol revision 2026-07-28 alongside the
  `initialize` handshake. It answers `server/discover` with the versions it supports, and a
  request that carries `io.modelcontextprotocol/protocolVersion` in `_meta` is served without
  `initialize`: its result has `resultType`, the server's name in `_meta`, and `ttlMs` and
  `cacheScope` on lists. A version it does not speak gets error `-32022` with the supported
  versions, and a missing `_meta` field gets `-32602`. Clients that send `initialize` still
  negotiate 2025-06-18, 2025-03-26 or 2024-11-05 as before (#1247, reported by @bbudiono).
- Ruby: a crate bridged without `--batch` passes `gate`'s clippy check. The generated `src/lib.rs`
  imported magnus's `Object` and `method`, which only the batch classes use, so clippy with
  `-D warnings` failed on `unused imports: Object and method` in generated code the port's author
  cannot edit. They are now imported only when the crate has a batch class (found porting the
  `text` gem's `soundex.rb` and `levenshtein.rb`, #1246 by @cfreyes7).
- Ruby: `bridge` no longer stops with "`soundex` is defined twice" on a module that declares
  `module_function :soundex` and then `module_function :soundex_str`. A `module_function` call
  now matches the symbols it names exactly, `?`, `!` and `=` suffixes and operator names
  included (`:save!` names `save!`, not `save`; `:+` and `:[]=` stay listed); before,
  `:soundex_str` also matched `soundex` as a substring, so the export was listed twice (found
  porting the `text` gem's `soundex.rb`, #1245 by @cfreyes7).
- `app record --http` says "nothing checks what it shows" for one README `curl` line it cannot read,
  not "what it show" (#1260, #1280 by @jakalijey).
- Kotlin: a call of `HashMap(...)`, `HashSet(...)`, `hashMapOf(...)` or `hashSetOf(...)` is a hash
  iteration order risk, with no import needed, and only `java.util.HashMap`/`HashSet` and
  `kotlin.collections.HashMap`/`HashSet` imports count. Before, only an import line was read, so
  `hashSetOf()` went unseen while `import java.util.LinkedHashMap` was reported (#1254, #1274 by
  @jakalijey).
- The website's Shadow page names Kotlin with Java and says what PHP, C#, PowerShell and Swift do
  instead of a shadow module, and the Analyze page says which languages `profile` runs and the
  profiler to use for the others. `tests/skill.rs` checks both pages (#1267, #1277 by @jakalijey).
- Every `app` subcommand, `spec`, `map` and the `obligations` commands say `no folder <path>` for a
  folder that does not exist, with no operating system error after it, as `analyze` does. They
  check through `walk::resolve_root`, so a folder that exists but cannot be read is no longer
  called missing (#1248, #1279 by @jakalijey).
- Java: the wrapper and shadow classes import `ArrayList`, `LinkedList`, `HashMap`, `LinkedHashMap`,
  `TreeMap`, `OptionalInt`, `OptionalLong` and `OptionalDouble` when a signature uses them. Before,
  `bridge` accepted those types and generated a wrapper `javac` refused (#1253, #1278 by
  @jakalijey).
- The Claude directory copy of the plugin (`directory/`) no longer tells Claude to add the local MCP
  server (`rust-anything mcp`, `rust-anything setup`), which the directory refuses for plugins
  that are not from a Verified organization. It uses the CLI only; the plugin in `plugin/` keeps
  the MCP server. A test keeps the two skills the same apart from that paragraph.
- `app record --normalize name=regex` refuses, before it runs the app, a pattern that matches the
  empty string (`id=`, as from an unset `$PATTERN`, or `id=\d*`), an empty name (`=abc`) and the
  name of a built-in normalizer (`timestamps=x`). Before, the pattern was saved as given and
  matched at every position, so every output was recorded with `[..]` between its characters and
  the original failed its own recording (#1205, #1220 by @Alkhanizi-hashem).
- `enable` points to the generated wrapper for PHP, C# and Swift and gives the same manual switching
  advice as `shadow` (#1195, #1227 by @Plastic-time).
- `rules` and every agent prompt now read a rule in `RULES.md` whole when it was written by hand:
  an indented line under a bullet continues it, `* ` bullets count like `- `, and whitespace is
  collapsed as `--add` collapses it. Before, a wrapped rule was cut at its first line, a `* `
  rule was dropped, and `--add` of a rule written with two spaces added it a second time
  (#1192, #1225 by @ifaizk5).
- `analyze --lang` for a language the folder lacks says so once and ends with the fix, such as
  `drop --lang, or pass --lang ts`, with the `--lang` value of the language it found. Before, it
  repeated the mixed-folder warning, whose advice was to pass `--lang` (#1206, #1229 by
  @XiaoBinGan).
- `app front-door` names the folder it read as a library when it finds no exports. It shows how to
  record a CLI or server first and asks library users to check the root folder (#1194, #1222 by
  @Plastic-time).
- The English language overview lists all eleven supported languages. The PHP and C# pages
  describe unit bridges and the overview lists the verified runs for both (#1196, #1230 by
  @Plastic-time).
- A `known-diffs.jsonl` that is not UTF-8, such as the UTF-16 file Windows PowerShell 5's `>` and
  `Out-File` write, now stops `diff`, `gate`, `enable`, `card` and `report` with an error that
  names the file. Before, it read as an empty list, so its entries were dropped without a word
  (#1202, #1221 by @ifaizk5).
- The MCP `bridge` tool describes the generated bindings for every supported language. Its `unit`
  description and `bridge --help` also mention bridging a single source file (#1199, #1223 by
  @Plastic-time).
- `refresh` prints a line for each `pub fn` in `port.rs` that matches no export of the original,
  since it is now part of the bridged API: "`helper_extra` is not an export of `mathx.py` and is
  now part of the bridged API; make it private (`fn`) if it is a helper". The MCP `refresh` result
  lists them in `not_exports`. In a Python or Ruby crate such a function keeps its Rust name,
  `helper_extra`. Before, it was bound as `helperExtra`, a name no Python or Ruby caller writes,
  and showed up only in the "Regenerated ... for ..." list (#1200, #1232 by @o-gojayev).
- `docs/STATUS.md`, `CONTRIBUTING.md` and the site's PHP and C# pages say the macOS CI job
  installs and requires PHP, .NET and Kotlin, so their tests run in CI there and skip on Linux and
  Windows. Before, they said no CI job installed them (#1209, #1219 by @Alkhanizi-hashem).
- The risk guide under `analyze` words "Division and modulo" and "Number semantics" for the
  language analyzed: the floor fix is for Python and Ruby only, and C# `decimal`, PHP `/` and
  Python bitwise operators get their own advice. Before, every language read Python's `//` advice
  and the JS number advice, so a Go user who followed it broke a port that was right (#1197, #1234
  by @o-gojayev).
- The contributor guide lists every integration suite. A test checks the list for missing entries
  (#1193, #1224 by @Plastic-time).
- `gate`'s `size` check can allow one unit more than 3x the original's lines, with a reason a
  reviewer reads: a `[[size]]` entry in `rust/obligations-decisions.toml` names the unit, a `max`
  and an ADR in `rust/DECISIONS.md`. `gate` passes the port up to `max` times the original's
  lines plus 50 and prints the ADR and the reason in the detail and a note; over that it still
  fails. Before, a Python unit built on `BeautifulSoup(html, "html.parser")`, which no crate
  reproduces, could only meet the cap by dropping behavior. The skill and TASK.md tell the agent
  to ask the user instead of writing one (#1189 by @sungkilhan221).
- Java: `Set.of`, `Set.copyOf`, `Map.of`, `Map.ofEntries`, `Map.copyOf`, `Collectors.toSet`,
  `Collectors.toMap` and `Collectors.groupingBy` (with or without their package) are a hash
  iteration order risk, as `new HashSet` already was. `Set.of` and `Map.of` order their elements
  differently from one JVM start to the next. `List.of`, `Collectors.toList`, and a `toMap` or
  `groupingBy` given a `TreeMap` or `LinkedHashMap` supplier are not (#1343, #1367 by @jakalijey).
- Swift: `NSHomeDirectory()`, `NSTemporaryDirectory()`, `getenv()` and
  `FileManager.default.homeDirectoryForCurrentUser` count as reading the environment, so `bridge`
  keeps a function that reads one in Swift and `analyze` lists it. Before, only `ProcessInfo` and
  the current directory were seen, and the recording held this machine's folders and variables
  (#1348, #1365 by @jakalijey).
- C#: `Directory.GetCurrentDirectory()` and `Path.GetTempPath()` count as reading the environment,
  as `Environment.CurrentDirectory` already did, so `bridge` keeps a function that builds a path
  from one in C# and `analyze` lists it. Before, its recording held this machine's folders (#1347,
  #1364 by @jakalijey).
- Java and Kotlin: `ThreadLocalRandom.` and `SecureRandom(`, with or without their package, and a
  full `new java.util.Random(` count as randomness, so `bridge` keeps a function that rolls with one
  of them and `analyze` lists it as a clock and random risk. Before, only `new Random(` and
  `Random.` were seen (#1339, #1363 by @jakalijey).
- Ruby: `Time.new` counts as reading the clock only with no arguments or a zone alone (`Time.new`,
  `Time.new()`, `Time.new.year`, `Time.new(in: "+09:00")`). `Time.new(2000, 1, 1)` builds a fixed
  date, so a function that calls it is bridged, and `analyze` no longer counts it as a clock risk
  (#1337, #1366 by @jakalijey).
- C#: a clock or environment call written with its `System` namespace in full
  (`System.DateTime.Now`, `System.Environment.GetEnvironmentVariable`,
  `System.IO.Directory.GetCurrentDirectory()`, `global::System.IO.Path.GetTempPath()`) is found
  like the short spelling, in `analyze` and `bridge` (#1373, #1391 by @jakalijey).
- TS/JS: `process.hrtime()`, `process.hrtime.bigint()` and `crypto.randomInt()` count as reading
  the clock or randomness in `analyze` and `bridge`, and `analyze` now counts `crypto.randomBytes()`
  too, which only `bridge` did (#1376, #1390 by @jakalijey).
- C: `random`, `arc4random`, `arc4random_uniform`, `arc4random_buf`, `drand48`, `erand48`,
  `lrand48`, `nrand48`, `mrand48`, `jrand48` and `rand_r` count as reading randomness, as `rand`
  already did, in `analyze` and `bridge` (#1372, #1389 by @jakalijey).
- C#: a method whose parameter default is not a literal (`int width = Width`, `Pad.Width`,
  `Width * 2`) stays in C# with the reason, as PHP does for a class constant: the wrapper is another
  class, so the name did not compile there. Numbers, strings, chars, `true`, `false`, `null` and
  `default` are still copied (#1335, #1387 by @jakalijey).
- Swift: `Set<String>`, `Dictionary<String, Int>` and `Swift.Set<Int>`, and a set or dictionary
  built by a call (`Set(words)`, `Set<String>(...)`, `Dictionary(grouping:by:)`), are a hash
  iteration order risk, as a bare `Set`, `Dictionary` or `[K: V]` already were (#1344, #1382 by
  @jakalijey).
- PowerShell: only `[datetime]::Now`, `UtcNow` and `Today`, and `[datetimeoffset]::Now` and
  `UtcNow` (with or without `System.`), count as reading the clock. `[datetime]::IsLeapYear`,
  `DaysInMonth`, `Parse` and the other static members compute from their arguments, so a function
  that calls one is bridged and `analyze` no longer counts it (#1338, #1383 by @jakalijey).
- `app front-door` on a CLI whose recorded cases name no command says which name answers the
  root (`commands: none (the root command is `cli`)`) and ends with the `app wire ... --command cli`
  that works, where it said `--command <name>` and `app wire` refused every name but that one.
  With recorded commands, and under `--json`, nothing changes (#1357, #1388 by @jakalijey).
- `new` ends with a `spec approve` command that names the app's folder, quoted when it needs to
  be, and with the paths of `spec/SPEC.md` and `spec/cases` in that folder, so the printed command
  works from where `new` was run (#1358, #1375 by @jakalijey).
- PowerShell: a parameter typed `[decimal]`, `[uint64]` or `[ulong]` keeps its function in
  PowerShell, with the reasons C# gives for the same types, instead of bridging it as `f64` or
  `i64`. `[uint32]`, `[double]` and `[single]` bridge as before (#1341, #1370 by @jakalijey).
- PowerShell: `[datetime]::Parse('09:00')`, `ParseExact` and a `[datetime]'17:30'` cast of a string
  with a time and no date count as clock reads, since they take today's date, and `[datetime]:: Now`
  with a space after `::` is matched like `[datetime]::Now`, in `analyze` and `bridge`
  (#1404, #1428 by @jakalijey).
- PHP and C: a method reached through `->` or `::` (`$request->date()`, `$config->getenv()`,
  `Calendar::time()`, `ops->time(0)`) is no longer taken for the global function of that name in
  `analyze` and `bridge` (#1397, #1429 by @jakalijey).
- `analyze` counts a Swift or PowerShell clock call once: `Date()`, `.random`, `Get-Date`,
  `Get-Random` and `New-Guid` were counted by both the syntax scan and the text list, which made
  one call read "Clock and random numbers (2)" (#1401, #1425 by @jakalijey).
- TS/JS: `bridge` keeps a function that calls `os.tmpdir()` or `os.userInfo()`, and `analyze` flags
  `process.cwd()`, `os.homedir()`, `os.hostname()`, `os.tmpdir()` and `os.userInfo()` as state
  outside the arguments, as it did `process.env` (#1408, #1424 by @jakalijey).
- Kotlin: a function that calls `Locale.getDefault`, `TimeZone.getDefault`, `ZoneId.systemDefault`
  or `Charset.defaultCharset` stays in Kotlin with the reason Java gives, and `analyze` flags those
  calls as state outside the arguments in Java and Kotlin (#1409, #1423 by @jakalijey).
- Swift: `arc4random`, `arc4random_uniform`, `arc4random_buf`, `drand48`,
  `CFAbsoluteTimeGetCurrent`, `DispatchTime.now` and `mach_absolute_time` count as clock and
  randomness reads in `analyze` and `bridge`, as `Date()` and `.random` already did
  (#1400, #1421 by @jakalijey).
- C: `clock_gettime`, `gettimeofday` and `timespec_get` count as clock reads in `analyze` and
  `bridge`, as `time` and `clock` already did (#1319, #1437 by @jakalijey).
- `analyze` no longer calls a Python, Go, Java or other non-JS unit "JS-shaped" when every export
  stays in its language for another reason: the note gives the reason `bridge` gives for the first
  kept export (`stamp` reads the clock, ...), and "Start here" no longer says such units expose
  nothing a port could call (#1402, #1436 by @jakalijey).
- Ruby: `Dir.tmpdir`, `Dir.mktmpdir`, `Socket.gethostname`, `Process.pid`, `Process.uid` and
  `Gem.user_home` count as reading the environment, as `Dir.home` already did, in `analyze` and
  `bridge` (#1411, #1417 by @jakalijey).
- Go: `os.ExpandEnv`, `os.TempDir`, `os.UserConfigDir`, `os.UserCacheDir` and `os.Executable`
  count as reading the environment, as `os.Getenv` and `os.UserHomeDir` already did, in `analyze`
  and `bridge` (#1405, #1416 by @jakalijey).
- C#: `Environment.TickCount`, `Environment.TickCount64`, `Stopwatch.GetTimestamp()`,
  `Stopwatch.StartNew()` and `Stopwatch.GetElapsedTime()` count as reading the clock, also written
  with `System.Diagnostics.` in full (#1399, #1415 by @jakalijey).
- C: `secure_getenv`, `gethostname`, `getlogin`, `getlogin_r`, `getpid`, `getuid` and `uname`
  count as reading the machine or the process, as `getenv` and `getcwd` already did, in `analyze`
  and `bridge` (#1406, #1413 by @jakalijey).
- Python: a port takes each keyword argument under its name in the original. The package maps
  `maxLen=5` and `N=2` to the binding's `max_len` and `n` before calling the native function,
  where it raised `TypeError` in `shadow` and `new` mode. Parameters already in snake_case
  generate the same code (#1379, #1412 by @jakalijey).
- Ruby: a method whose default names a constant (`sep = SEP`, `Core::SEP`, `DEFAULTS[:sep]`)
  stays in Ruby with the reason, as PHP does: the wrapper and the shadow define the method outside
  the original's module, where the constant raised `NameError`. Literal defaults are bridged as
  before (#1380, #1396 by @jakalijey).
- TS/JS: `bridge` keeps a function that takes nothing and calls `Date()` without `new`, and `bridge`
  and `analyze` count `process.uptime()` as reading the clock (#1451, #1532 by @jakalijey).
- Kotlin functions that read the clock stay in Kotlin, even when they take parameters. The bridge
  reports the clock call, as it does for Java (#1581, #1592 by @athrvd77).
- Java and Kotlin: `bridge` and `analyze` count `new Date()`, `new java.util.Date()` and Kotlin's
  `Date()` as reading the clock, so a method that takes nothing and calls one stays in the original
  (#1446, #1530 by @jakalijey).
- PHP: `bridge` and `analyze` count `new DateTime()`, `new DateTimeImmutable()` (also with a leading
  `\`), `date_create()`, `date_create_immutable()` and `hrtime()` as reading the clock (#1308, #1533
  by @jakalijey).
- Python: `bridge` counts `time.time_ns`, `time.monotonic_ns`, `time.perf_counter`,
  `time.perf_counter_ns` and `os.urandom` as clock or randomness reads, and `analyze` counts
  `time.monotonic`, `time.monotonic_ns`, `time.perf_counter` and `time.perf_counter_ns`, so both now
  name these `time` and `os` calls (#1320, #1534 by @jakalijey).
- Python: `bridge` treats `os.path.expanduser`, `os.path.abspath`, `os.getpid`, `getpass.getuser`
  and `tempfile.gettempdir` as reads of the environment, so a function that calls one stays in
  Python (#1452, #1529 by @jakalijey).
- Swift: a function that writes through `FileHandle.standardOutput` or `FileHandle.standardError`
  counts as printing, like `print(` and `fputs(`, so `bridge` keeps it in Swift: the recording
  holds only the return value, and a port that writes nothing passed (#1507, #1509 by @lnuxe).
- C, PHP and the other languages read by name: a call written with spaces or tabs before its `(`
  (`getenv ('HOME')`, `time (NULL)`, `printf ("%d", x)`) counts as the call, in `bridge` and
  `analyze`, and a Python `print (x, file=sys.stderr)` still counts as writing elsewhere (#1499,
  #1503 by @iyazici00).
- Python replay observes changes to dictionary insertion order in arguments. Re-record Python
  cases that only changed key order. `--ignore-key-order` still permits a different order (#1641 by
  @l1ve709).
- A Python bridge raises a port's `Err("KeyError: 'D'")` as `KeyError('D')`, so its message is
  `'D'`, as the original's is. Before, the bridge passed the quoted text on and Python quoted it
  again, so after `record --messages` every recorded `KeyError` failed `diff` with `"'D'"`
  (#1859).
- A Python bridge raises a port's `Err("KeyError: 5")` with the key the text is the repr of
  (`5`, `(1, 'a')`, `None`, `b'x'`), and `Err("KeyError: ")` as a bare `KeyError()`, so `args`
  and the message are the original's. Before, only a str key's repr was read back, and any other
  key was quoted again (`'5'`) (#1861).
- A Python bridge raises a port's `Err("KeyError: Point(1, 2)")`, whose text is not a literal,
  with a str key that prints as that text, so `str(e)` is `Point(1, 2)` as the original's is.
  Before, the text was quoted again (`'Point(1, 2)'`).
- The website's install and agent pages, in every language, give the Claude Code plugin commands
  that work: `/plugin marketplace add erkamyaman/rust-anything`, then `/plugin install
  rust-anything@rust-anything`. Before, they said `/plugin install rust-anything --marketplace
  erkamyaman/rust-anything`, which is not a valid command. A test checks every page (#1303, #1316 by
  @iyazici00).
- The website's Gate page lists every check `gate` runs, adding `held-out`, `literals`, `spawns`,
  `runtime`, `tests` and the `lockfile` and `advisories` warnings. A test checks that the page names
  each one (#1313, #1359 by @iyazici00).
- `docs/how-it-works.md` says `diff` compares the arguments after the call and what a call printed
  in all eight languages `record` keeps them for (TS/JS, Python, Ruby, Go, Java, Kotlin, PHP and
  C#), not only TS/JS and Python (#1468, #1474 by @attilayener).
- `spec check` with every approved case removed from `spec/cases` says `approved cases: none yet`
  and tells you to put them back, or write new cases and ask the user to approve them. Before, it
  said `0 of 0 pass` and advised `spec approve`, which refuses an empty folder (#1490, #1506 by
  @XiaoBinGan).
- `enable --json` refused because not every recorded case matches reports `cases_mismatch` also when
  the message holds the note about a custom batch index. Before, the note hid the code and it said
  `failed` (#1497, #1510 by @lnuxe).
- The MCP server answers a folder that does not exist with `not_found`, and a port whose recording
  no longer matches with `cases_mismatch` and a `next` of `rust-anything diff <crate>`. Before, both
  came back as `failed`, the code a crash gets (#1470, #1513 by @XiaoBinGan).
- The MCP server answers an argument combination it refuses (`partial` with `only` or `force`, the
  device flags without the `android` profile) with `invalid_arguments`, which is not retryable.
  Before, it said `failed`, so a client that retries failed calls looped on it (#1471, #1516 by
  @XiaoBinGan).
- `spec check` words its next step for one case in the singular: "the approved case `x` changed
  since the user approved it", "the approved case fails" and "1 of 3 approved cases fails". Before,
  it read `1 of 1 approved cases fail` (#1498, #1535 by @SPD-RYUK).
- The whole-app overview and the FAQ say `app lift` removes the front door's fallback to the
  original, not the original, whose source stays. The FAQ also says when error messages are
  compared: after `record --messages`, always in Go, where the error is the string, and in Swift
  unless the error is a trap. Before, it said the message was never compared (#1463, #1466, #1551 by
  @XiaoBinGan).
- The MCP `bench`, `report` and `refresh` tools answer `not_bridged` for a crate that was never
  bridged, as the CLI's `--json` does. Before, they said `not_found` or `failed` with no next step
  (#1561 by @XiaoBinGan).
- The MCP `go` tool's description no longer has a broken sentence (`stop it at gate_failed;, the
  speedup`), and it and `docs/tools.md` say what each stage means, `passed` and `slower` included
  (#1621, #1633 by @omkar31official-stack).
- `new --name 2fast`, `package --name Calc` and `package --version 2.0` say "`--name 2fast` is not a
  crate name: ..." without telling you to pass the flag you just passed. A name `new` took from the
  folder still ends with "(pass --name)" (#1612, #1635 by @omkar31official-stack).
- `log` on an audit log whose lines all fail to parse says "No entry in <file> could be read: 1 line
  was skipped." Before, it printed "No changes logged yet" above the skipped-line notice (#1753,
  #1761 by @brixtonpham).
- `gate`'s `error cases` check reads a TS/JS original without the block `enable` adds, so an enabled
  unit no longer fails it on that block's `throw e`, and a throwing export keeps its line (#1719,
  #1762 by @brixtonpham).
- TS/JS: `bridge` keeps a function that takes or returns a `symbol` (also `unique symbol`, `Symbol`
  and `symbol[]`) in the original, since its identity does not survive the bridge. Before, it was
  bridged and the recording held `{"$symbol": ...}` markers no port could return. A property named
  `symbol` is still bridged (#1738, #1765 by @Sinfinal).
- `analyze` on a crate folder (`rust/util-rs`) plans the repository its manifest names, as `map`,
  `rules` and `log` do. Before, it planned the generated wrapper (#1766 by @XiaoBinGan).
- `app lift` with nothing recorded says "no recorded cases: run `app record` first". Before, it said
  to run `app front-door`, which then sent you back to `app record` (#1767 by @XiaoBinGan).
- The TS/JS shadow module loads when the original exports a function named `enc`, `same`, `check` or
  another name the shadow uses for itself: its codec and helpers now live inside one `raShadow`
  object. Before, the module declared the name twice (#1725, #1770 by @jay23606).
- `obligations --check` and the MCP `obligations_check` tool count a family whose attestation no
  longer matches among the families the ledger cannot prove complete, not among those nobody
  attested (#1773 by @XiaoBinGan).
- C#: `bridge` writes a wrapper that compiles when a method with effects has a parameter named `fx`,
  `after` or `error` (#1775 by @XiaoBinGan).
- `obligations` with no front door names the folder and the repository: "no front door in
  <repo>/rust/app: run `rust-anything app front-door <repo>` first" (#1752, #1776 by @Ryuto-dev).
- `doctor` says "Something required is not in place" when a required check is `outdated` or
  `foreign`. Before, it called them missing, which sent you to install what you had (#1785 by
  @XiaoBinGan).
- `bridge` on a language that uses the shared FFI dispatcher (all but Ruby, C and TS/JS) gives a
  crate that builds when a parameter is named `args`, `arg`, `num`, `num_vec` or `opt_num` (#1786 by
  @XiaoBinGan).
- Ruby: `bridge` gives a crate that builds when a parameter is named `ruby`, `result`, `guard`,
  `caught`, `error` or `stdout`, and a parameter named `after` no longer makes the call raise
  `SystemStackError` (#1788 by @XiaoBinGan).
- Ruby: a changed argument named `after` is written back to the caller. Before, the wrapper wrote it
  into its own local, so `diff` failed on the arguments after the call (#1795 by @XiaoBinGan).
- `bridge --batch` gives a crate that builds when a batched function has a parameter named `index`,
  `total`, `slot` or `rb_self` (#1798 by @XiaoBinGan).
- `bridge --batch` gives a crate that builds in every language when a parameter is named `min`: the
  `rank` threshold is then named `min_` (#1806 by @XiaoBinGan).
- `spec approve` quotes each argument it prints, so `["a b"]` shows as `'a b'` and `[""]` as `''`,
  and a case with no arguments says `(no arguments)`. Before, `["a b"]` and `["a", "b"]` both showed
  as `a b` (#1763, #1800 by @openagents-bot).
- The docs say only Python and Ruby take an untyped parameter used as a number for one, and list the
  uses that count. Python skips `x * 2`, since `"ab" * 2` repeats a string. Before, they said every
  language did (#1665, #1792 by @openagents-bot).
- The README says when error messages are compared: by default only the error type, the message too
  once cases are recorded with `--messages`, and always in Go and in Swift, except for a Swift trap
  (#1605, #1807 by @hunkyukang).
- PHP: `record` finds the project's other classes, as `diff` already did. Before, without a Composer
  autoloader, the first call to another class threw `Class "..." not found` and was recorded as the
  original's behavior (#1822 by @XiaoBinGan).
- Swift: a function that takes or returns `ContiguousArray` gets a wrapper and driver that compile,
  so `record` and `diff` run on it (#1830 by @XiaoBinGan).
- TS/JS: `bridge` gives a crate that compiles when a parameter is named `r` or `w`, which the wire
  function binds as `r_` or `w_` (#1831 by @XiaoBinGan).
- `refresh` refuses a `rust-anything.json` whose crate name would write outside the crate folder
  (`../../../OUTSIDE`), as `bridge --name` does. Before, it wrote `include/<name>.h` or
  `python/<name>/__init__.py` above the crate (#1832 by @XiaoBinGan).
- `gate`'s `tests` check fails when more tests are marked `#[should_panic]` than at the last passing
  gate, as it does for more ignored tests. Before, marking a failing test `should_panic` made it
  pass (#1833 by @XiaoBinGan).
- TS/JS: `record` leaves out a case whose result it cannot encode (a getter that throws, a tree too
  deep), as the other languages do. Before, it recorded the original as throwing, so a port that
  threw there matched (#1835 by @XiaoBinGan).
- `analyze`'s note about files with parse errors says units that hold one have partial results and
  are marked caution unless they were already blocked or kept. Before, it said every such unit was
  marked caution (#1836 by @XiaoBinGan).
- `map` says "1 of these units has no port on purpose", not "1 of these unit has" (#1839 by
  @XiaoBinGan).
- `analyze --whole-app` on a repository with no entry point, dependency or unit to order says
  "Nothing to port" instead of an empty table, a heading with nothing under it and a sentence with
  an empty slot (#1840 by @XiaoBinGan).
- A command stopped at its time limit names the limit that was applied (`0.05s`, `1.5s`), not its
  whole seconds (`0s`, `1s`) (#1842 by @XiaoBinGan).
- `log` reads an audit log whose last line was cut inside a character: it skips that line and says
  so. Before, the whole log failed with "stream did not contain valid UTF-8", and `map` dropped the
  port's last change (#1844 by @XiaoBinGan).
- `obligations --evidence` names a unit manifest it cannot read under "Not read", and in
  `sources.refused` under `--json`. Before, the unit was left out without a word (#1845 by
  @XiaoBinGan).
- TS/JS: a port that takes a float through an untyped parameter can be called with `NaN`,
  `Infinity`, `-Infinity` and `-0`. Before, the call failed with "invalid type: map, expected f64"
  (#1846 by @XiaoBinGan).
- `analyze`'s warning about a file that is not UTF-8 says "units that hold one have partial
  results", not "results for their units are partial", which read wrong for one file (#1847 by
  @XiaoBinGan).
- `app replay` counts a recorded HTTP case whose `.toml` or `.body` file is gone as removed, and
  fails. Before, a missing case dropped out of the count and a missing body was not compared, so the
  run passed (#1848 by @XiaoBinGan).
- `record --pin-clock` writes `pinned.json` and `src/port/pinned.rs` whole, so a stopped run leaves
  them as they were. Before, it could leave an empty `pinned.json` that made every later command
  fail (#1850 by @XiaoBinGan).
- `clean --json` has `dry_run`, and a refusal to remove a `CARGO_TARGET_DIR` folder has `next:
  "rust-anything clean --force"`. Before, a refusal and a `--dry-run` gave the same document (#1851
  by @XiaoBinGan).
- `gate` and `diff` write `last-gate.json` and `last-diff.json` whole, so a stopped run keeps the
  previous record. Before, it could leave an empty file, and `map --json` dropped `last_gate`
  without a word (#1853 by @XiaoBinGan).
- Java: a method that takes or returns `java.util.Optional` written with its package gets a wrapper
  that compiles. Before, `javac` refused it with "incompatible types" (#1854 by @XiaoBinGan).
- Ruby: `record`, `diff` and `bench` stop early with "needs Ruby 3.0+" and the fix when the `ruby`
  on `PATH` is older, as `build` does, and keep the existing recording. Before, macOS's Ruby 2.6
  recorded every call as an `ArgumentError` (#1730, #1855 by @brixtonpham).
- `diff` writes `.rust-anything/diff-history.jsonl` whole, so a stopped run keeps the history and
  the stall warning still fires (#1856 by @XiaoBinGan).
- PHP: `diff` compares what a call printed only for a case that recorded it. Before, a recording
  made before post-call state failed on printing, which the legacy-recording note says is not
  compared (#1857 by @XiaoBinGan).
- PowerShell: `record` fails, naming the function, when the unit calls one the recording did not
  load, and keeps the previous recording. Before, every case recorded a `CommandNotFoundException`
  as the function's behavior (#1858 by @XiaoBinGan).
- C: the shadow wrapper compiles when a parameter is named `differ`, `expected`, `actual`, `len_<p>`
  or `copy_<p>` (#1860 by @XiaoBinGan).
- Kotlin: `record`, `diff` and `bench` read `CLASSPATH` for the classes a unit imports from outside
  its tree, as Java does, and a failed compile says to set it (#1865 by @XiaoBinGan).
- Python: `bridge` gives a crate that builds when a parameter is named `py`, `inner` or `error`. The
  Python signature is unchanged (#1866 by @XiaoBinGan).
- `diff` and `bench` on a C# or Swift crate whose wrapper file is missing name the file and the
  crate ("the C# wrapper cs/CalcRs.cs is missing (run `rust-anything refresh <crate>`)") without the
  OS error, and `--json` says `failed`, not `not_found` (#1608, #1867 by @jay23606).

## 5.1.1 (2026-12-02)

- `fuzz --generator` fails, naming the command and the seed, when the generator prints no input
  in a round. Before, a generator that exited 0 with no output was reported as "No fresh cases:
  every case it generated is already in the recording" and the run passed; with `--time` it ran
  the empty generator again every round (#1218 by @P-r-e-m-i-u-m).
- The site's CLI reference is regenerated for 5.1.0: it was missing 13 options (`gate`'s
  `--held-out-cases`, `--held-out-seed`, `--accept-known-diffs`, `--accept-smaller-recording`,
  `--accept-dropped` and `--json-events`, `record`'s `--allow-dropped`, `--allow-large-tolerance`
  on `record` and `diff`, `fuzz`'s `--sandbox` and `--generator`, `go`'s `--min-cases`,
  `app front-door`'s `--command`) and the `selftest`, `new`, `spec` and `obligations` commands. A
  new test, `tests/cli_help.rs`, fails with the command's name when
  `website/content/cli-help.json` differs from the binary's `--help` (#1217 by @alex00010).
- `app record --float-tolerance` above `1e-6` now needs `--allow-large-tolerance`, like
  `record`, and the MCP `app_record` tool takes `allow_large_tolerance`. Before, `app record`
  saved any tolerance below 1, so a recording made with `0.5` let `app replay` pass a build
  whose numbers were a third off. A recording that already holds a large tolerance still loads
  (#1213 by @og-orca).
- `profile --help` and `go --help` list only the languages they run (`ts`, `python`, `go`, `java`,
  `ruby`) for `--lang`, not all eleven. `--lang php` and the other five still stop with the profiler
  to use instead, and `go` names itself in that message, not `profile` (#1216 by @bala-zx).
- The MCP `prompts/list` description of `port_unit`'s `language` argument now names every
  language file the skill ships (Swift was missing), and `prompts/get` with a misspelled prompt
  name says so and lists the two prompts, instead of reporting a missing `path` argument first
  (#1214 by @qwist1233-cpu).
- The MCP server's `initialize` answers with the client's `protocolVersion` only when it speaks
  it (`2025-06-18`, `2025-03-26` or `2024-11-05`), and with `2025-06-18` otherwise. Before, it
  echoed any string, so a client asking for `1999-01-01` or a newer revision was told the server
  spoke it (#1215 by @brixtonpham).
- `rust-anything obligations <repo>` lists what the original offers (exports, commands, flags,
  routes, environment variables, error paths) and the places it could not enumerate, and writes
  `rust/OBLIGATIONS.json` with `--write`. `--evidence` links each item to the recorded cases that
  exercise it, and `--check` says what still blocks `app lift`, which now refuses while an item has
  no case, a family is not attested, an expected file holds a `...` line or the front door took a
  fallback no case explains (#1122). `obligations waive` and `obligations attest` record a
  person's decision with an ADR, and `obligations fallbacks` reads the journal a front door writes
  when `RUST_ANYTHING_FALLBACK_JOURNAL` is set. `gate`'s `coverage` check names the exports no case
  exercises (#1123 by @devrhonadis).
- The MCP server has three tools for the obligation registry. `obligations` (what the original
  offers, and with `evidence` the cases linked to it) and `obligations_check` (what blocks
  `app_lift`, with `clear`, one sentence per group and `closed_by_binding`) only read.
  `obligations_fallbacks` writes only when asked: `write` stores `rust/obligations-fallbacks.jsonl`
  and `inputs` creates the file it names, outside the repository included, as the CLI does. None
  waives, attests or binds: those are the user's decisions. `app_lift` refused for the obligations
  is an error with the code `obligations_open` and the command
  `rust-anything obligations <repo> --check`; the `port_whole_app` prompt and the skill say the port
  is not done until that list is empty, and the skill forbids running `waive` or `attest`, or
  writing a binding, unasked (#1123 by @devrhonadis).
- `gate` no longer calls a `known-diffs.jsonl` entry unused when only its `held-out` draws need
  it. An `int-beyond-i64` entry for a function whose recording holds no overflowing int failed
  `known diffs` ("no longer differs: remove"), and removing it failed `held-out`; an entry that
  explains a held-out input now counts as in use.
- `app lift` skips a case from `cargo test` only when a normalizer that spans lines folded a line
  break in it. `app record` saves those cases (and the output: `stdout`, `stderr` or a written
  file) as `across_lines` in `rust-anything.json`, and the lifted `app_cases.rs` skips just them.
  Before, one saved normalizer such as `--normalize 'session=sess-[^ ]+'` sent every case whose
  output held a `[..]` to `app replay`, including a timestamp, a uuid, two-run noise and a match
  that stayed inside one line, so on a CLI that prints a time per command most of the recording
  left `cargo test`. A recording made before this keeps no list and skips every case with a `[..]`
  as it did, and the "replay in CI" note says so until you record again (#1212 by @og-orca).
- A `known-diffs.jsonl` entry can cover a class of inputs, not one argument list:
  `{"fn": "add", "when": "int-beyond-i64", "reason": "..."}` explains every mismatch of `add`
  whose original result holds a Python int outside `i64` (a `{"$int": "..."}` that does not fit),
  and one whose result fits still fails. Before, a Python port that keeps `int` as `i64` could not
  say so once: `i64::MAX` is in the pool of every `int` parameter, so `gate`'s `held-out` check
  drew an overflowing input on nearly every run, and an entry only matched one exact argument
  list. The held-out line now counts the inputs such an entry accepted (#1162, #1190 by
  @og-orca).
- A Python port that raises a class of the original's with its own `__str__` and a constructor
  taking more than the message (`FieldError(field, reason)`) builds the subclass that prints the
  message once per class, not on every raise, so two raises give the same type. The error now
  pickles (it raised `PicklingError`, so a `ProcessPoolExecutor` worker handed the caller a
  pickling error instead of the error) and copies, and keeps the attributes set on it. `isinstance`
  and `except` worked before; `type(e) is FieldError` is still false for such a class, and the
  Python guide says so (#1166, #1188 by @og-orca).
- PyO3 bindings convert large structured values faster (#1072). A result is turned into Python
  objects while it is taken apart, so it is freed as it goes instead of in a second pass over
  the whole tree, and tuples are filled in place. Arguments no longer copy each value twice:
  `json!` re-serialized every list, tuple, set and instance's fields put into a marker, and a
  dict cloned each value to keep a `$dict` fallback. A tokenizer returning 1.09M tuples from a
  3.9 MB string: converting the result went from 205 ms to 142 ms and the call from 374 ms to
  275 ms (the original takes 413 ms on Python 3.9); passing those tuples back as an argument went
  from 290 ms to 195 ms, and a 200k-entry nested dict from 455 ms to 140 ms. Ports and what
  `diff` compares are unchanged; the rest of the cost is the port building `serde_json::Value`s
  and Python creating its objects.
- `record --messages` holds a unit's errors to their message as well as their class: saved with
  the crate (`rust-anything.json`, and `recorded-from.json`, so turning it off by hand fails the
  recording), and `diff` and `gate` follow it in every driver (TS/JS, Python, Java and Kotlin,
  Ruby, PHP, C#, PowerShell, and `--batch` index checks). Off by default; then, when the
  recording holds errors, the verdict says `error messages not compared: N recorded errors
  checked by class only`, and `comparison` in `--json` carries `messages` and
  `unchecked_messages`. `--no-messages` saves the opposite; also a `messages` parameter of the
  MCP `record` tool. Before, a port that threw the right class with the wrong message passed
  (#1073).
- A Python `str` holding a lone surrogate (from `errors="surrogateescape"`) where the port takes a
  Rust `String` is refused by name: `TypeError: argument 'a': str holds a lone surrogate, which a
  Rust String cannot hold`, for a top-level `str`, `str | None` and `list[str]` parameter, a
  string inside a structured value and a dict key alike. Before, PyO3 raised a bare
  `UnicodeEncodeError` that named no parameter, and strings inside containers a misleading
  `TypeError: unsupported argument type str`. `diff` shows such a case as a mismatch where the
  original returned; the Python guide says how to carry the string instead (an untyped parameter
  or `serde_json::Value`, which receive `{"$utf16": [...]}`). `refresh` regenerates the bindings
  (#1074).
- On Unix, a descendant that leaves its process group and keeps a command's stdout or stderr
  open without writing no longer leaves the capture reader blocked after the command is taken or
  dropped: the read polls the stream together with a shutdown pipe. Capture still runs to the end
  of a stream that closes normally, and a stream still open at the command deadline makes the run
  time out rather than return success with partial output (on Windows too, where a blocked reader
  is still let go only at its next read). The crate stays free of `unsafe` (#1120, #1185 by
  @sanketpatel32).
- A Python parameter whose default is neither `None` nor a literal (`def to_az_el(dec, ha,
  lat=LAT)`) tells an explicit `None` from an argument left out: the PyO3 binding reads it with
  `from_py_with`, so `to_az_el(1, 0, None)` reaches `port.rs` as `Some(Value::Null)` and
  `to_az_el(1, 0)` as `None`. Before, both arrived as `None`, and a recorded case where the
  original raises on the explicit `None` could not match. `refresh` regenerates the bindings
  (#1157).
- `gate`'s `runtime` check judges a path dependency's `include_str!` and `#[path]` against that
  dependency's own crate: a library the port moved into after a hand lift (`core-lib = { path =
  "../core/lib" }`) can keep `#[path = "port/doors.rs"] mod doors;` and include its own
  `sum.wgsl`, which failed as "outside the crate" before. The dependency still may not reach
  outside its crate, include the recording or a file in the original's language, and one whose
  folder holds the bridged crate or the original unit is judged against the bridged crate as
  before (#1158).
- `setup` installs `new-app.md`, which `SKILL.md` links to for a new CLI app, and the MCP server serves it as
  `skill://rust-anything/new-app.md`. A test now checks that every file of the skill folder is installed (#1153).
- `gate`'s `held-out` check runs for Python PyO3 ports, not only TypeScript/JavaScript napi
  ones: a Python port that matches every recorded case and differs on other inputs now fails
  `gate`, and `selftest` catches its two Python rows that only `fuzz` used to find (#1094,
  #1112 by @RubenPanero).
  Recordings with only keyword arguments also receive perturbed inputs.
- `analyze --whole-app` no longer asks a decision for a Python test, build or lint tool that no
  unit imports (`pytest-cov`, `setuptools`, `wheel`, `coverage`, `tox`, `ruff`... from a dev
  `requirements.txt`): the crate table marks the tooling row with `tooling = true`, and such a
  dependency is still listed. jmespath.py went from five dependency decisions to one (#1136,
  #1137 by @AyhamJo7).
- `app record` keeps its lock under `rust/.app-record/`, ignored by Git. Recording a Node,
  Python or Go app no longer creates a top-level `target/` folder in the original (#1165, #1176
  by @Plastic-time).
- Two `app record --fresh` runs on one repository at once no longer wipe each other's staged
  snapshot: each run stages into a folder of its own, and recordings of one repository take turns
  (#1117, #1149 by @Lewandox).
- `app record` on a lifted app rewrites `rust/app/tests/app_cases.rs` with the skips the new
  recording needs: the list `app lift` chose stayed as it was, so cases recorded after the lift
  that trycmd cannot check failed `cargo test` while `app replay` passed them (#1145, #1146 by
  @AyhamJo7).
- Re-recording a lifted CLI keeps hand-added trycmd skips for cases that still exist.
  If you edited the test in another way, `app record` leaves the file as you wrote it
  and lists the skips the new recording needs (#1169, #1177 by @Plastic-time).
- `app record` says when it skips an `--inputs` line that repeats an earlier case (the same
  arguments, stdin, environment and files): the summary counts them (`1644 from inputs, 17
  duplicate inputs skipped`), a line names each with the case it repeats, and `--json` has them
  in `duplicate_inputs`. Before, the count only came out short (#1140, #1141 by @AyhamJo7).
- `fuzz --generator <command>` takes each round's inputs from your own program, run with
  `RUST_ANYTHING_SEED` and `RUST_ANYTHING_CASES` set and read like a `record --inputs` file, so a
  unit can be fuzzed over its real input domain and `--seed` replays the run. A non-zero exit or
  a bad line fails the run and names the line. Also a `generator` parameter of the MCP `fuzz`
  tool (#1049, #1115 by @og-orca).
- `analyze` and `record` warn when an exported TS/JS function passes a parameter, directly or
  through one local, to `JSON.parse`, `atob`, `Buffer.from(x, "base64" | "base64url" | "hex")`,
  `decodeURIComponent` or `new URLSearchParams`. Even when decoding succeeds, generated strings can
  miss cases that depend on the decoded content (#1163, #1174 by @Plastic-time).
  `analyze` names the parameter, the call and its line per function, and `record` lists the
  functions after its summary and points at `--inputs` (#1050, #679, #1114 by @og-orca).
- A case recorded twice (a generated input that is also a line of the inputs file) can be
  accepted in `known-diffs.jsonl`: one entry now explains every copy of the case, and the count
  of accepted cases that `diff`, `gate` and `--accept-known-diffs` show is the number of
  mismatches the entries explain, not the number of entries used. Before, one entry removed both
  mismatches but counted one, so `behavior` still failed, and a second entry for the same case
  was reported as no longer differing (part of #1108, #1113 by @og-orca).
- `record --from-tests` keeps a reservoir sample of up to 1,000 distinct calls per function over
  the whole test run instead of the first 1,000: a workload that walks one data source after another
  recorded calls from the first source only and caught 0 of 12 planted bugs. The sample is
  reproducible (seeded by the function name), the capture is read line by line with a hashed
  de-duplication set, and a line that is not UTF-8 is skipped (#1071, #1104 by @XiaoBinGan).
- `record --from-tests` capture hooks (TS/JS and Python) skip a call already written for the same
  function, keep the capture file open, and stop at 1 GiB (`RUST_ANYTHING_CAPTURE_MAX_BYTES`),
  which `record`, `go` and the MCP server report as `capture stopped at ...: later calls were not
  sampled` (#1161, #1179 by @Lewandox).
- Two `record --from-tests` runs on one crate at once (CLI and MCP, or two MCP calls) keep their
  own captured calls and input files, and a failed test command leaves no capture files behind.
  Before, they shared `test-calls.raw.jsonl` and `test-inputs.jsonl`, so one run could delete or
  record the other's calls (#1119, #1148 by @Lewandox).
- `app record` warns when every case (two or more) failed with the same exit code and the same
  error output, quoting its last line (`same_failure` in `--json`): a command that never reached
  the app, such as `python3 bin/jp.py` without its package on the path, recorded a
  `ModuleNotFoundError` per case and read as a complete recording (#1142, #1143 by @AyhamJo7).
- `app lift` no longer fails its `cargo test` on a normalizer that spans lines (a traceback's
  frames folded into one `[..]`): trycmd reads `[..]` inside one line only, so the cases whose
  output holds a `[..]` are skipped in `rust/app/tests/app_cases.rs` when such a normalizer is
  saved, `app replay` keeps checking them, and the "replay in CI" note counts them (#1134, #1135
  by @AyhamJo7).
- `app front-door` no longer takes a CLI's free-text first argument for subcommands: when a
  successful case starts with an argument that is neither a word nor a flag (`foo.bar[0]`), the
  app has one root command and its flags come from every successful case. jmespath.py's `jp.py`
  got 44 "commands" (expressions such as `foo`) and lost `--ast` and `-f`, and those cases could
  never stop falling back (#1130, #1131 by @AyhamJo7).
- `app front-door --command <name>` (repeatable, or `--commands a,b`, and `commands` in the MCP
  `app_front_door` tool) names a CLI's subcommands when a free-text first argument would hide
  them, and the front door's notes name the words it did not take for commands and the flags to
  pass (#1167, #1181 by @Lewandox).
- Source walks leave out the repository's `rust/` folder once rust-anything works in it (a
  recording in `rust/app-cases/` or a front door in `rust/app/`), so `analyze` no longer counts
  the port's own scripts as units, entry points or dependencies: mid-port, jmespath.py read as
  16 files in 8 units with `rust/inputs/*.py` as entry points, and is 10 files in 3 units again.
  A project's own `rust/` folder without that state is read as before (#1138, #1139 by
  @AyhamJo7).
- `refresh` puts `cdylib` back in a PyO3, napi or wasm crate's `crate-type` when it is missing,
  keeping the kinds already there: on a unit crate `app lift` had made a plain library, it
  regenerated the bindings but `build` then found no extension module (#1150, #1151 by
  @AyhamJo7).
- Python ports can raise the original's own exception class when its constructor takes other
  arguments than the message, or none (`ParseError(position, token, type)`, `EmptyError()`): the
  bindings make it without running `__init__`, with the message as its `args`, and a class whose
  own `__str__` reads what `__init__` sets is raised through a same-named subclass that prints the
  message, so `except` on the class still catches it. Before, these became `ValueError` and failed
  `diff`; a jmespath.py port went from 3103/3441 to 3441/3441 (#1128, #1129 by @AyhamJo7).
- The generated `pyconv.rs` passes clippy 1.98 (`as_chunks` instead of `chunks_exact(2)` for the
  UTF-16 units of a string with lone surrogates), so `gate` no longer fails a Python port on
  generated code; a test runs `clippy -D warnings` on a bridged PyO3 crate (#1132, #1133 by
  @AyhamJo7).
- A PyO3 crate named like one of its exported functions or classes (`bridge --name slug` for a
  `slug` function) passes `cargo test`: the generated registrations name `crate::slug`, so
  rustdoc's doctest build no longer stops with `error[E0659]: slug is ambiguous` and `gate`'s
  `tests` check no longer fails (#1091, #1098 by @XiaoBinGan).
- `analyze` no longer counts Python `%` string formatting (`"x=%s" % x`, implicitly joined
  literals, bytes, in parentheses) as "Division and modulo": only a `%` whose left side may be a
  number is. On jmespath.py the 31 false hits are gone and the readiness of `jmespath/` goes from
  6 to 16 (#1124, #1125 by @AyhamJo7).
- `analyze` also flags Ruby `/=` and `%=` as `Division and modulo` and `**=` and `<<=` as
  `Integer width and overflow`, alongside `/`, `%`, `**` and `<<` (#1105 by @brixtonpham).
- A whole-repository audit for implicit state machines, following Tobi Lütke's advice (list every
  state machine, model it in TLA+), read every line of `src/`, `tests/`, CI and the scripts,
  modelled the risky ones with [everystate](https://github.com/mattzcarey/everystate) by
  @mattzcarey, and confirmed most findings with a repro. Most fixes below come with a regression
  test that failed before the fix:
  - `record` holds the per-crate recording lock for its whole run, and `diff`, `bench`, `gate`,
    `report` and `enable` hold it while they read `cases.jsonl`, so a `fuzz` or `held-out` round
    can no longer put the old recording back over a new one, or hand a gate its temporary cases
    between the recording check and the diff.
  - `record` fingerprints the original before its drivers run and writes the fingerprint and the
    dropped counts to `recorded-from.json` in one step, so an original edited while `record` runs
    makes the recording stale instead of trusted.
  - `--allow-dropped` applies to the one `record` call that gets it: the MCP server no longer
    keeps one call's allowance for the next.
  - A `record` that fails no longer leaves its `--float-tolerance`, `--ignore-key-order` or
    `--pin-clock` settings behind, and a recording refused for holding a secret puts the previous
    `cases.jsonl` back.
  - An input on which the original ends the process with an error status (PowerShell `exit 3`,
    Kotlin `exitProcess`) is dropped and the rest are recorded, instead of failing the whole
    recording.
  - After a timeout or such an exit, the new driver first runs again the cases already recorded,
    so the original's state matches the one-process `diff` replay and a faithful port of a
    stateful original no longer fails.
  - `record` refuses when the original's source is not where the manifest says (a moved or cloned
    repository) instead of recording the driver's failure to load it.
  - `gate` counts recorded numbers in a file the port includes (`include_str!` of a renamed
    recording), treats `todo! ()`, `unimplemented!{}` and `todo![]` as stubs, and checks `unsafe`
    in `tests/`, `build.rs` and every other Rust file of the crate, not only `src/`. Both read
    whole files, so a string or comment over several lines is not code.
  - `map` trusts a recording whose dropped cases the last passing gate accepted with
    `--accept-dropped`.
  - Switching another unit on no longer makes a recording that imports its file look stale,
    results are stamped with the port version they started on, and the port version follows
    symlinked sources.
  - A library is dated when its build started (TS napi and Python), so a source saved while cargo
    compiled makes it stale instead of being tested as the old version.
  - Python records publish `cases.jsonl` by rename, and two Python runs on one crate no longer
    share `driver.py` or the bench and source-list files.
  - `--json` after `--` (the test command of `record --from-tests`) no longer turns the CLI's
    errors into JSON.
  - `record --from-tests` no longer copies a killed run's backup over a TS/JS file edited since:
    the backup goes back only while the file is still that copy with the capture block, a file
    edited around a stale block is left as it is with an error naming the backup, two captures of
    one file take turns, and a `#!` line stays the first line.
  - The MCP server kills the processes a cancelled call started, so the call lets go of the
    recording lock at once, and at the end of its input it waits up to 5 seconds for cancelled
    calls to stop, so their files are put back.
  - `profile` and `selftest` work in a folder of their own per call: two at once in the MCP
    server no longer read each other's profiles or judge each other's planted ports.
  - `gate`'s fmt, clippy and test checks run under the batch lock, so a `diff` running at the
    same time no longer puts its generated batch test in front of them. When the lock cannot be
    taken, a stale generated test is still removed first.
  - A batch check killed mid-run no longer leaves its temporary copies in `tests/`, and a test
    someone writes at `tests/rust_anything_batch.rs` while one runs is never replaced.
  - Python batch checks recognize every built-in exception class, the warning classes among them,
    so a port raising `UserWarning` like the original no longer fails the batch check.
  - The error-cases check finds a `throw` after a `'}'` string or char literal, and a `raise` in
    a Python function whose signature spans several lines (Black's style).
  - MCP calls with `timeout` 0, a non-list `effect_response` or a bad selftest `lang` fail as
    `invalid_arguments`, not `failed`.
  - `app record --http` and `app replay` stop the whole process tree of a server that did not
    listen in time or failed its `--ready` request, not only the launcher, so a server left
    running can no longer answer the next replay and make a broken build pass.
  - A failed `app record` (a secret refused, a `--db-dump` failure, a literal wildcard) no longer
    replaces the `--fresh` snapshot or rewrites earlier cases: the snapshot is taken beside the
    saved one and swapped in when the settings are written, and HTTP cases are all checked before
    any is written.
  - `app record --http` refuses to write a secret-named environment variable's value and refuses
    literal `[..]`/`...` text in fields that differ between runs, as the CLI recorder already
    did.
  - HTTP requests sent by `app record`, `app replay` and `app shadow` now have `--timeout` for
    the whole response, so a streaming route (SSE, long poll) times out instead of hanging.
  - Outside commands (`--db-reset`, `--db-dump`, builds) and CLI cases end at their time limit
    even when a background or `setsid` descendant keeps their output pipes open.
  - The HTTP front door's original stops with everything it started whenever the front door exits
    (a router or bind panic included), receives Ctrl-C, is found on `::1` as well as `127.0.0.1`,
    gets a new port if another process took the chosen one, and streams fallback answers with a
    60s per-read timeout instead of buffering them under a 60s total. A SIGTERM while the original
    starts reaches the original too, and on shutdown a response still streaming gets 10 seconds
    before the original is stopped.
  - `app wire` refuses routes whose path parameters clash (`/users/{id}` and `/users/{name}`, or
    a parameter and a catch-all at one place, which axum rejects at startup), refuses a crate
    whose unit name, module or switch another wired crate already has, and serializes concurrent
    wires, and a wire with `app lift`, with a lock outside the repository and an atomic state
    write.
  - `app shadow` logs a request the original did not answer (the build was not sent it either),
    keeps it with `--keep`, and removes its scratch folder on a failed start and the folders of shadows stopped with
    Ctrl-C.
  - The Python shadow no longer swaps `sys.stdout` per call: two threads calling a printing
    export at once could leave `sys.stdout` as a StringIO for good and count other threads'
    output as the call's. A stdout proxy is installed only while shadowed calls run, and each
    thread's prints go to its own call.
  - The Ruby shadow no longer swaps `$stdout` per call, for the same reason under Puma or Sidekiq
    threads: each thread's prints go to its own call, and `$stdout` is put back when the last
    shadowed call ends, also when another shadowed file loads during a call.
  - The Go shadow no longer points `os.Stdout` at `/dev/null` while the port runs. Concurrent
    calls could leave it on a closed file and swallow the program's output. The port's output is
    now held back through the wrapper, also when only the port prints.
  - A Python or TypeScript shadow whose original returns a value too deep to encode returns it to
    the caller and reports a mismatch, instead of raising `RecursionError` or `RangeError` (or
    rejecting the caller's promise). In TypeScript, two such values never compare equal.
  - The Ruby shadow returns binary (non-UTF-8) results instead of raising
    `Encoding::UndefinedConversionError` into the caller.
  - A Ruby port returning a `u64` above `i64::MAX` gives Ruby an Integer, not a Float.
  - Go typed and wire calls whose result is over 256 or 512 bytes no longer run the port twice. A
    port with state (a counter, a cache) advanced twice per call. The result is now kept for the
    second read.
  - The C shadow gives the port a `char **` cursor into the port's own copy of the buffer (the
    port panicked and aborted the caller), and frees that copy only after comparing.
  - `app lift` refuses to start or replay while a top-level path of the repository is still named
    `*.rust-anything-hidden`: a lift stopped during its final replay (Ctrl-C, a CI timeout) left
    `src/` moved away, and the next lift skipped the missing path, replayed with nothing hidden
    and lifted anyway. Two lifts at once now refuse the same way.
  - `app lift` copies the checked crates back through a journal (`rust/lift-commit.json`) that
    keeps the checked copy until the lift is in `audit.jsonl`: a lift that stops or fails while
    copying back, or at its final build, is finished by the next `app lift` instead of leaving
    `rust/app` lifted, a unit still bound and no log entry. Every checked crate is checked before
    a file goes, the files the copy removes and the replay counts are saved first, a lift whose
    copy is done only builds again (an edit made to fix the build is kept), and the journal stays
    until the audit entry is written.
  - `app lift` still recognises a CLI front door's `src/main.rs` generated before
    `RUST_ANYTHING_MODE=old` was honoured there, instead of refusing it as changed by hand.
  - `app lift`'s check that the glue no longer calls `original::` reads escaped char literals
    (`'\"'`, `'\''`) and raw strings (`r"\"`, `r#"…"…"#`) as Rust does, so the code after them is
    no longer read as part of a string, and `original::` inside a string is not a call.
  - `--device` runs use a device folder of their own (process id, time and a counter), so two
    hosts sharing a device, or a run after a crash, no longer share jars and results.
  - `enable` and `disable` write a unit's files all or none, each through a temporary file: a
    failed write leaves that file whole and puts back the files already written, and a file saved while `enable` checked the module is not overwritten. If a
    file cannot be put back, `rust/audit.jsonl` lists the files that did change.
  - Two units whose blocks sit at the end of one file without a final newline give the file back
    byte for byte when disabled in the order they were enabled.
  - `spec approve` and `spec check` include the input folder a case names with `fs.base`, so
    editing that input marks an approved case as changed. Cases that set `fs.base` show as
    changed once after upgrading.
  - `rules --add` locks the rules file from read to write, so two adds at once (CLI and MCP) keep
    both rules, and appends, so a failed write leaves the earlier rules. Agent prompts for apps made with `rust-anything new` name `spec/RULES.md` as the
    rules file.
  - `rust/audit.jsonl` is locked between the torn-line check and the append, so a partial line
    from another process can no longer merge with a new entry. `log` no longer panics on a commit
    field that is not ASCII.
  - Library front doors give a unit whose module name a numbered one already took (`util`,
    `util_2`, `util`) the next free name instead of a second `util_2` module.
  - The shared build folder now gives a library name to one crate only, so `foo-rs` and `foo_rs`
    (both `libfoo_rs`) no longer install each other's library.
  - A crate with a path dependency inside its own folder builds in its own `target/`, since cargo
    shares that dependency's build between crates laid out alike.
  - An owner of the shared build folder keeps its names while its Cargo.toml is briefly
    unreadable. `bridge`, `refresh` and manifest saves write files through a temporary file and a
    rename.
  - `rust-anything clean` empties the shared folder under the owners lock and keeps
    `owners.json`, so a build in progress keeps its name.
  - Built libraries are copied out of the shared folder only for the crate types the crate
    builds, so a former owner's `<lib>.lib` or `lib<lib>.a` is no longer installed (the Windows
    go_cgo flake).
  - C-ABI and FFI crates write their repository root relatively, as napi and PyO3 crates do, so a
    clone of the repository no longer records against the original machine's path. A crate folder
    that does not exist yet behind a symlinked path also gets a relative root now.
  - `rust-anything package` writes its stamp before the package files, so an interrupted run no
    longer leaves a folder every rerun refuses.
  - `setup` keeps the first `<file>.rust-anything.bak` instead of overwriting it on every run.
  - Workspace packages are read again on each run, so a long-running MCP server follows packages
    added after it started.
  - The napi wire keeps each loaded copy of a port's `index.cjs` on its own buffers: a second
    evaluation (Jest `resetModules`, `delete require.cache[...]`) took over the one Rust slot,
    and calls through the first copy read the other copy's arguments and returned stale results
    with no error. A call now registers its buffers again when another copy took the slot.
  - A wired TS/JS export called again from a getter on its own argument (napi and wasm) goes
    through JSON for the inner call instead of sharing the wire's write cursor, which returned
    the inner call's answer to the outer one.
  - `RUST_ANYTHING_MODE=old` runs the original from the CLI front door binary too, as the package
    README says: once the postinstall put the binary in place of the Node launcher, the variable
    was ignored. A front door made earlier gets this by regenerating `rust/app/src/main.rs`.
  - TS/JS regular expression literals are read as one by the effect checks: `/\/*$/` opened a
    block comment and hid the rest of the function, so an environment read after it was missed
    and the function bridged.
  - `analyze` of a TS/JS repository skips an unreadable folder and a `package.json` that is not
    JSON (a template's `"<%= name %>"`) instead of stopping, and skips `dist`, `build`, `out`,
    `target` and `coverage` only beside a `package.json`, so code in `src/commands/build` is
    analyzed.
  - Object keys named `__proto__` survive the napi and wasm wire as own keys, as on the JSON
    path, instead of being dropped or setting the prototype.
  - An exported arrow function whose parameter default is itself an arrow (`(s, g = () => {}) =>
    s.length`) is judged by its own body: the default's body was taken for the function's, and an
    expression body was typed `void`.
  - `delete aa.x` (and Python `del dd[...]`) no longer counts as changing a parameter named `a`
    (or `d`) in place.
  - Go and Java JSON dispatchers read each argument of a printing port by its own type when
    `stdout` is not the last parameter, and keep NaN, infinities and -0 in `Option<f64>` and
    `Option<Vec<f64>>` results and changed arguments instead of turning them into `null`.
  - A PHP or Ruby parameter whose default is in parentheses (`$opts = array()`, `width = (4 *
    2)`) keeps its closing parenthesis, so the generated wrapper parses.
  - A Gemfile `begin ... end` block or a one-line `if ... then gem "x" end` inside a `group` no
    longer ends the group early or leaves it open, nested on one line too, so dev and runtime
    gems are told apart.
  - Ruby `private :name` hides that method from an `extend self` module's exports until a later
    `public :name`, and `public` ends a `private` section and `module_function` mode.
  - The generated PHP wrapper says when PHP refused FFI because of `ffi.enable` (the default
    `preload` allows FFI only in the CLI) and how to turn it on, instead of a bare
    `FFI\Exception`.
  - PHP `diff` reports a recorded function that is no longer exported as missing instead of
    stopping with a fatal TypeError.
  - `pynum`'s `Num::max` and `Num::min` return `ValueError` for no values instead of panicking;
    ports call them with `?`.
  - A Python or Ruby parameter used as `fmt % 3` is no longer typed as a number: `%` with a
    number only on the right may format a string.
  - Java, Kotlin, Go and C# `record`, `diff` and `bench` take a per-crate lock
    (`.rust-anything/driver.lock`), so two runs in one crate no longer delete or rebuild each
    other's driver while it runs.
  - `bench` for Go, Java, Kotlin, C# and PowerShell no longer reads an earlier run's timings when
    the driver wrote none.
  - `analyze` loads the project's C# records and classes, as `bridge` does, so a method taking a
    record counts as bridgeable.
  - `go --agent` that ran out of turns with stubs left now says so and points to `--rounds`,
    instead of asking for `--agent`.
  - The C# and PHP wrappers read each changed argument at its place among the port's `&mut`
    parameters, not by the order of the manifest's list.
  - Swift `record` and `diff` runs use their own work files and driver build, so two runs in one
    crate keep their own answers.
  - A Swift case that answered just before the time limit is kept instead of marked timed out; a
    timed-out Swift driver is killed with its whole process group, and gets 30 seconds to start.
  - PowerShell scripts with their own `param()` block or top-level variables (`$Mode`,
    `$targets`) no longer overwrite the driver's.
  - A `var` in a Kotlin companion object or nested object counts as state, and a nested object's
    functions are called on its JVM class (`Outer$Inner`).
  - A multipart MIME body without its closing boundary keeps its last part.
  - `--redact` hashes quoted object keys in mismatch paths, groups and replay problems, so a key
    like an email address no longer shows.
  - Nested-payload case generation with a count of 0 makes no cases.
  - The release job finishes on a re-run: when the GitHub release already exists it uploads the
    assets again (`--clobber`) and updates the notes instead of failing on `gh release create`.
  - The website deploy job builds the site before `void deploy`, and the head middleware no
    longer adds a canonical link, hreflang alternates or JSON-LD to error pages.
  - The GitHub Action gate loop no longer expands `*` in the `crates` input as a glob.
  - The npm launcher says the Linux binaries need glibc on musl systems (Alpine) and points to
    `cargo install`, instead of failing with a bare spawn error.
  - `scripts/check-secrets.sh` and `scripts/rename.py` handle tracked file names with spaces,
    `scripts/sponsors.mjs` works from a path with spaces, and `scripts/gifs.mjs` removes its
    frame folder when rendering fails.
  - `evals/score.py --results` rescores a run that was already scored with `--keep`, instead of
    skipping it as having no kept working folder, and replaces only its own scoring copy.
  - Integration tests: the cgo, N-API, PyO3, magnus, JNI, PHP, C# and Kotlin effects tests no
    longer share the crate name `fx-rs`. A new test checks that a Go port rebuilt after another
    crate gave up its name runs the new library. `fixed_port` skips ports a wildcard listener
    answers on, and locks each port across test processes. CLI runs drop the shell's
    `RUST_ANYTHING_*` settings. Scratch folders are removed when a test fails. The
    interrupted-fuzz test signals the whole process group. macOS CI now requires PHP, .NET and
    Kotlin.
  - Go `diff` rebuilds its driver every time, so on macOS it no longer runs an older Rust library
    than the one just built (a broken port could pass), and on Windows it no longer links another
    crate's leftover static library (the go_cgo CI flakes).
  - The MCP server stops every outside program a cancelled call started (builds, test runs,
    record drivers, the Node diff driver, `app record`, `app replay` and `app drift` cases on
    every worker thread), starts no new ones, and stops `fuzz` between rounds. An outside command
    whose descendant keeps its pipes open after it exits is stopped half a second later, not at
    its time limit.
  - The MCP `record` tool puts back `float_tolerance`, `ignore_key_order` and `pin_clock` (and the
    `pinned.rs` helper it wrote) when the recording fails, as the CLI does, both take the
    recording lock before they change them, Android `diff` takes it too, and the MCP `enable` tool takes the recording lock like
    the CLI.
  - `go` holds the recording lock from recording to switch-on, and lets go of it while its agent
    runs `diff` and `gate`.
  - `fuzz --time --keep` keeps the cases earlier rounds kept when a later round fails, and says
    so in the error.
  - Ruby, PHP, C#, Swift, PowerShell, C-ABI and Android builds date the installed library from
    when the build started too, and `bench` for Ruby and PHP no longer reads an earlier run's
    timings.
  - `--device` runs hold the per-crate driver lock until the dexed driver is packaged.
  - The HTTP front door requires reqwest 0.12.4 or newer, the first with `read_timeout`.
  - Generated Go and Java JSON dispatchers pass `cargo clippy -D warnings` again for exports that
    print or change arguments, so `gate` no longer fails them on a needless borrow.
  - A `--ready` request that answered a non-2xx status reports that status even when the last
    probe timed out.
  - Tests build ports under `target/tmp/rust-anything-ports` (`.cargo/config.toml`) instead of
    the shared cache in your home folder.
- `record` and `gate` report coverage for Python units too: the record driver notes the lines
  the cases run in the unit's files with the standard library (`sys.monitoring` on 3.12+,
  `sys.settrace` before) and counts the lines that hold code from the code objects, so blank
  lines, comments and docstrings do not count (#1056, #1107 by @alex00010).
- Python (PyO3) end-to-end tests for `fuzz` (with `kwargs`, `--keep` and `gate`) and
  `record --pin-clock` (`time.time`, `datetime.now`, `date.today`, `random.random`,
  `random.randint`), a `fuzz` and `held-out` dedup fix so fresh `kwargs` cases sharing positional
  arguments are not dropped, and `TZ=UTC` documented in `record --help` and `docs/how-it-works.md`
  (#1060, #1061, #1078 by @abiramcodes).
- Go fixed-size array parameters and results (`[4]int`, `[32]byte`) are bridged as lists
  (`Vec<T>`) instead of refused. The generated Go decodes only a list of exactly that length, so
  a wrong-length argument or result is refused rather than padded or cut by `encoding/json`, and
  `record` sends exactly that many items plus one list too long (#1103 by @Harsh28-raj, #1044).
- C# value tuple parameters and results (`(int Count, int Width) Sizes(string s)`) bridge as JSON
  arrays (`[7,14]`), so the port takes or returns `serde_json::Value`, instead of being refused
  for using a tuple (#1048, #1106 by @XiaoBinGan).
- A Java function that reaches app state through a helper in another unit
  (`PostDataHelper.createQueryTV` reading `LocaleManager.instance`) stays in Java with the reason
  instead of being bridged as pure, and `analyze` counts the same exports as `bridge`. The reason
  names the call as written (`Query.load`), not the bare method name (#1042, #1100 by
  @XiaoBinGan).
- `bench` times Swift units, running the driver on the original and then through the Rust
  library, so `report` and the card show a Swift port's speed. Before, it refused every Swift
  crate (#1052, #1116 by @XiaoBinGan).
- `to_plain_json` in the generated `js.rs` escapes marker-shaped objects nested inside each
  other in linear time: each `$object` wrap used to shift everything written after it, so a deep
  tree of single-key `$map`-like objects cost the square of its depth on every call (#1095,
  #1102 by @orshih6).
- The commands a message tells you to run quote their paths where a shell would split or change
  them: `bridge`'s `record`/`build`/`diff` line, `profile`'s `bridge` advice, and the fixes
  `gate`, `diff`, `record`, `package`, `app shadow` and the MCP errors suggest no longer break on
  a folder with a space when pasted. Windows hints use PowerShell syntax and select POSIX quotes in Git Bash.
  Ordinary folders with spaces also work at a Windows command prompt (#1175, #1178 by
  @Plastic-time).
- `diff`, `gate`, `enable`, `go` and `library replay` now check custom batch indexes
  (`port::<Fn>Index`) against the crate's recorded cases instead of testing only the per-item
  exports. When a crate defines a custom `<Fn>Index`, `rust-anything` groups the recorded cases by
  the fixed parameters, generates `tests/rust_anything_batch.rs` atomically under a per-crate lock
  (`.rust-anything/batch.lock`), and runs it with `cargo test` to verify `Index::run` (including
  typed recorded errors, Go sentinel errors and `known-diffs.jsonl`) and custom `rank` ordering.
  Valid reports from completed indexes are kept when another index aborts, handwritten tests at
  that path are preserved rather than overwritten, and execution errors report the check failure
  directly instead of pointing at `src/port.rs` (#1054, #1086 by @wasabihu).
- `record` and `diff` on a C unit (and `gate`, `bench` and the others that run `diff`) say on
  Windows that the C driver needs Linux or macOS (WSL on Windows), since it runs each case in a
  forked process. They used to fail inside the driver with `AttributeError: module 'os' has no
  attribute 'fork'`, or with only `exit code: 9009` when `python3` was the Store's stand-in;
  `record` compiled the original first (#1155 by @Plastic-time).
- The translated C language pages say that recording and replay need Linux or macOS (WSL on
  Windows), as the English page does (#1164, #1171 by @Plastic-time).
- A `{"$utf16": [...]}` list whose items are not all code units (70000, -1, `true`, a nested
  value) stays a plain dict in a PyO3 port, as the Python driver already read it, instead of
  raising `ValueError: invalid $utf16 code unit` on every case (#1090, #1099 by @ege-arhan).
- `build` (and the build step of `gate` and `go`) on a napi unit with a Rust toolchain for
  `windows-gnu` explains napi-rs's `libnode.dll not found in any search path`: such a build links
  against a libnode.dll that only MSYS2's Node ships. The error now gives the Build Tools command
  `doctor` prints and `rustup default stable-msvc`, or a new crate with `--kind wasm` (#1156 by
  @Plastic-time).
- The Python `shadow` module takes `enc` from the driver instead of an old copy, so a port that
  returns a wrong path, `Decimal`, date, `UUID`, `Fraction` or other value of a type without a
  `__dict__` is reported as a mismatch. They all used to compare equal by type name (#1093,
  #1101 by @m3lonxd).
- `app record` on Windows also turns the case's folder into `[CWD]` where the original prints it
  with doubled backslashes, as a JSON string or the `path` of Node's `ENOENT` error does. The temp
  folder, with the user's name and the recording process's id in it, used to stay in the committed
  case, so replaying the original from another process failed those cases (#1154 by
  @Plastic-time).

- PHP: a public static method of a `final` class now bridges, records and diffs like a top-level
  function when the class's file can be replaced (one declaration, no top-level code), every
  public member is a static method and the class holds no static properties. The wrapper replaces
  the class with a `final class` of the same name, so the original must already be final; a
  non-final class keeps its static methods in PHP. A class with public instance methods or a
  non-public constructor, static properties, other public members, a method that returns by
  reference or a default that names a class constant or an imported constant, uses `__LINE__`,
  `__FILE__` or `__DIR__`, or creates an object also keeps all its static methods in PHP, with the
  reason. A class with one kept method keeps all its methods, whether the reason is a `void`
  return or `--keep`, and the wrapper keeps a default that ends in `)` (`array()`, `(1)`) and a
  multiline string default byte for byte (#1046, #1109 by @Ilhan-separ).
- The PHP wrapper names the dispatcher's response variable so no parameter can shadow it: a
  by-reference parameter named `answer` used to overwrite `ret`, `after`, `stdout` and `error`
  on write-back, so a successful call returned `null` or threw (#1109 by @Ilhan-separ).
- PHP: two static classes in one unit with a method of the same name (`Str::length`,
  `Arr::length`) no longer refuse the unit. Only clashing methods are qualified, as `str_length`
  and `arr_length` in Rust and `--keep Str::length`; other exports keep their names (#1170, #1182
  by @Lewandox).

### Upgrading

- `app lift` now also refuses while the obligation registry has blockers, so a port made with an
  earlier release stops at its next lift. Run `rust-anything obligations <repo> --check` first (it
  reads the source and the recorded cases, nothing is built), then: attest the families the
  ledger cannot prove complete in one command (`rust-anything obligations attest command flag
  route env error-path --reason "<why>"`, the families it names), record a case for each
  obligation listed, name the case that exercises one in `rust/obligations-bindings.toml`
  (`[[bind]]` with `obligation`, `cases` and `reason`), or waive what needs no case with
  `rust-anything obligations waive <id>... --reason "<why>"`, which takes several ids and patterns
  such as `'flag:*'`. Each decision writes an ADR in `rust/DECISIONS.md`, and commands that write
  decisions take turns through `rust/.rust-anything/obligations.lock`.
- `gate`'s `coverage` check now fails when an export of the unit, a method included, has no
  recorded case, so a unit whose recording never called a method fails `gate`, and with it
  `app wire`, `go` and `app lift`. Record a case that calls it, bind one, or waive its id from the
  repository.
- Tests: three HTTP tests take fixed ports from `fixed_port()` (#1092, #1097 by @qwist1233-cpu),
  an MCP test accepts both of selftest's Go messages (#1126, #1127 by @AyhamJo7), the process
  tests check that child processes really exit (#1121, #1147 by @P-r-e-m-i-u-m), and the test
  targets build on Windows (#1152 by @Plastic-time).

## 5.1.0 (2026-11-30)

- An interrupted `fuzz` round (Ctrl-C, a killed process) no longer leaves its cases in
  `cases.jsonl`: the next `record`, `diff`, `fuzz` or `gate` puts the recording back and says so
  (#1053, #1084 by @jay23606).
- Swift `UInt` and `UInt64` parameters and results are bridged as `u64` instead of refused, so
  values above `Int64.max` keep their range in the port (#1085 by @XiaoBinGan, part of #1045).
- `fuzz --sandbox` (and `sandbox` in the MCP `fuzz` tool) runs the original in every round as
  `record --sandbox` does: no network, its repository read-only, the CPU limit, and on Linux the
  memory limit. It fails with the same message as `record --sandbox` when bubblewrap or
  sandbox-exec is missing, instead of fuzzing unsandboxed. `fuzz` used to run the original
  unsandboxed always (#1051, #1088 by @MannXo).
- Python strings with lone surrogates (from `surrogateescape` or `surrogatepass`) now record,
  cross into a PyO3 port and come back unchanged: the driver and the generated conversion both
  carry them as `$utf16` code units, as the JS side already did (#1083 by @m3lonxd).
- `bridge` JS codec (`index.cjs` / `js.rs`): escape plain marker-shaped objects (`{ $map: ... }`, `{ $set: ... }`, `{ $date: ... }`, `{ $object: ... }`, etc.) under `$object` so they do not revive as special JS types, select `from_plain_json`/`to_plain_json` unless `port.rs` mentions `serde_json` or `Value`, and invoke `.toJSON()` during encoding just as `JSON.stringify` does (#1074, #1076 by @aloneangel45).
- Kotlin: `bridge` keeps a function that reads or writes a top-level `var` or a `var` inside an
  `object` in the original, with the reason (``touches the top-level variable `topCount` ``),
  since a port would hold its own copy of that state. A `val` does not count, nor does a
  parameter or local of the same name (#1043, #1065 by @XiaoBinGan).
- `analyze` says so when it analyzed no file of the detected language but the folder holds
  another language's sources, and that `--lang` picks another: a Python project with a
  `package.json` for its tooling came out as an empty TypeScript/JavaScript plan with no reason
  (#1070 by @XiaoBinGan).
- `REPORT.md`'s table, a recorded one-byte binary body and a one-byte mail attachment count in
  the singular (`0 of 1 recorded case`, `1 byte`) (#1066, #1067, #1068 by @XiaoBinGan).
- The MCP `record` tool reads `device` before it runs the test capture, so a `device` that is not
  a string is refused before the test command runs or the manifest is saved (#987 by @AyhamJo7).
- `gate` has a `held-out` check, so a port that matches every recorded case but not the function
  no longer passes. After `behavior` passes it runs inputs the recording does not hold through
  the original and the port: `--held-out-cases N` fresh ones per function from a seed taken from
  the clock (default 50, printed, not saved), and up to N per function made by changing one thing
  in a recorded call (a character, a sign, a boolean, two list items swapped, a list element added
  or removed). A difference fails `gate` and prints the failing input with the shortest arguments,
  what each side returned and the seed; the time it took is in the verdict. `--held-out-cases 0`
  (and `held_out_cases` in the MCP tool) turns it off and the verdict says so;
  `--held-out-seed N` (`held_out_seed`) replays a failing draw, and the failure prints the commands.
  Calls outside the declared parameter types (a non-array for an array parameter) are not held-out
  inputs; the verdict says how many were left out. It runs for
  TypeScript/JavaScript napi ports, the only path `fuzz` is tested on, and says `skipped` with the
  reason for the other languages. `fuzz` (and so the check) now fails when it generated inputs
  and none could be recorded, instead of reporting "0/0 match". `selftest` runs `gate` with a
  fixed held-out seed and 300 fresh inputs per function, so its rows end the same way on every run:
  for TS/JS the port that differs only outside the recording, and the wrong port behind a recording
  marked legacy, are now refused by `held-out`; both stay known gaps for Python.
- `rust-anything selftest` (and the MCP tool `selftest`) checks that `diff` and `gate` refuse what
  the docs say they refuse. For TS/JS (needs `node`) and Python (needs `python3`; other languages
  are listed as `not run`, with the missing tool), it bridges and records a tiny built-in original
  in a scratch folder, plants wrong ports one at a time (a no-op, always-throws, the wrong error
  type, a hard-coded table of the recorded results, one that exits the process, shells out to the
  original or prints extra output, one that differs only outside the recording) and tampers with the
  recording (`recorded-from.json` deleted, cases deleted, `known-diffs.jsonl` entries added, the
  float tolerance raised), plus three rows for checks that came with the recording audit (a table
  marked `// recorded-literal:` on every line, a port that includes `cases.jsonl`, a recording
  marked `"legacy_recording": true`), and prints each planted bug against the check that refused
  it. It exits 1 when a bug gets through or the correct port is refused; three documented gaps (a
  port that prints, one that differs only outside the recording, and a recording marked legacy)
  are listed, and `--strict` fails on them too.
  `tests/selftest.rs` runs it in CI.
- `gate` has a `spawns` check: a port whose own Rust starts another program (`Command::new`,
  `tokio::process`, `duct`, libc `system`/`fork`/`exec`) fails. A port that ran the original for
  every answer passed `diff` and `gate`; `selftest` found it. Where the original starts a process
  too, mark the line `// SPAWNS: <why>`; the mark counts only when the original's source starts
  processes, so a port of a pure function cannot excuse itself. A port that really starts a
  process needs the mark before its next `gate`; `runtime` still refuses `Command::new` and
  `std::process::Command`, mark or not.
- `gate` fails the `recording` check when `recorded-from.json` is deleted while `cases.jsonl`
  is there (deleting it was a way to remove failing cases unnoticed), and when the float tolerance
  in `rust-anything.json` changed after `record`. `selftest` found both; the recording checks
  below are what refuses them now.
- Review fixes on the verification changes: a TS property key (`{ Name: string }`) is no longer
  taken for a type name, and a quoted interface method (`"run"(x)`) counts as a method; bridging
  one file of a unit is judged by that file's own syntax errors, and a forced bridge of a C or FFI
  unit says its export list may be short; a UTF-16 file cut in the middle of a code unit is
  flagged; code inside a string interpolation (Kotlin `${}`, Python f-strings, JS templates, Ruby
  `#{}`, C#, PHP, Swift, PowerShell) is seen by the effects check; the Go driver's fallback encoder
  follows `omitempty` and `,string` as `encoding/json` does and decodes NaN and infinity markers
  inside `[]float64`; `comparison:` also names inputs `record` left out; `HashMap<K, java.lang.V>`
  is found as unordered.
- `record` warns (CLI and MCP `warning`) when more than half of the recorded cases threw: the
  generated inputs probably do not fit the function, so the recording mostly checks error paths.
- TS/JS, Python, Ruby, Go, Java, Kotlin, PHP and C# functions that change an argument in place or
  print can be bridged again.
  `record` keeps each call's arguments after it (`args_after`, only when they changed; Python also
  `kwargs_after`) and what it wrote to standard output (`stdout`), marked `"post": true`, whether
  the call returned or threw; `diff` compares both with the port's and locates a difference at
  `arguments after the call` or `stdout`. A port takes a changed parameter as `&mut` and writes
  what the original prints to a `stdout: &mut String`; the generated bindings hand both back, and
  `index.cjs` / the Python package write the arguments into the caller's own objects and print the
  text. `shadow` runs Rust on copies taken before the original and compares result, arguments and
  output. A recording without `post` (made before, or captured by `--from-tests`) is compared by
  return value only and `diff` says "legacy recording: N of M cases hold no post-call state".
  Standard error, `print(..., file=...)`, `STDOUT`, `fmt.Fprint*`, methods, and PowerShell and
  Swift keep the block. A Go slice or map, a Java or C# array or collection and a PHP parameter
  taken by reference count as changed arguments; PHP and Kotlin share the JSON dispatcher of Go and
  Java
  (`lang::effects::observes`); a function that returns nothing and neither changes an argument
  nor prints is still kept. Such functions are not sent over the binary wire or batched.
- A recording can no longer be weakened without a word. A missing or unreadable
  `recorded-from.json` fails `gate`, `diff`, `enable`, `report`, `go` and `map --check` (only
  `"legacy_recording": true` skips it, and the verdict says so); `record` fails and keeps the old
  recording when inputs it generated could not be recorded (`--allow-dropped N`; `gate` then needs
  `--accept-dropped N`), and a recording that shrank fails `gate` (`--accept-smaller-recording`).
  `diff` reads a fresh result file per run, so a port that exits 0 cannot reuse an earlier green
  one. The recording's fingerprint covers the files the unit imports (TS/JS, Python, Ruby).
- `known-diffs.jsonl` entries added since the last passing gate, or covering more than a tenth of
  the cases, fail `gate` and `enable` until `--accept-known-diffs N`. `--float-tolerance` above
  `1e-6` needs `--allow-large-tolerance`, and what a verdict loosens (tolerance, key order, known
  differences) is its first line in `diff`, `gate`, `enable`, `report` and the card. `go` has
  `--min-cases` (default 20) and never switches a port on over accepted differences.
- `enable` runs `gate`'s recording, known-differences and cheat checks before it edits a file,
  loads the module first, and prints and logs each check `--force` skipped. `gate` reads every
  `.rs` file of the crate for hard-coded results (hidden folders, `lib.rs` and code after the
  first `#[cfg(test)]` included), has a `runtime` check for a port that spawns a process, embeds
  the original, includes files from outside the crate or has a `build.rs`, and counts
  `// recorded-literal:` and `// INFALLIBLE:` marks (a marker excuses at most two values). A
  `"lifted": true` flag no longer skips the checks.
- The eight demo fixtures under `demo/fixtures/` were recorded before fingerprints, so they carry
  `"legacy_recording": true` and their gate says "legacy recording: not verified". Re-recording
  them with the current generator gives fewer cases (the async fixture: 661 against 900), so they
  keep their committed cases until someone re-records them on purpose.
- Errors: `diff` requires the recorded error's type (TS/JS class, Python exception class) and a
  Rust panic never matches one, including a wasm `RuntimeError` and a Go panic on the JSON path.
  Recordings made before the type was saved still pass, with a counted note.
- `app lift` scans the front door for process spawns, embedded interpreters and paths into the
  original, and runs its final replay with the original's files moved aside; it no longer prints a
  fallback rate it did not measure. `app replay` compares bytes exactly (trailing newline, CRLF),
  a literal `[..]` or `...` in the original's output is no longer a wildcard (the cases file lists
  which fields are), files the build writes beyond the original's are compared, and skipped,
  edited or removed cases fail. `app record` fails and keeps the old cases when a case timed out
  or none were recorded. `package` replays the recorded cases through the written package with no
  fallback to the original, and refuses a stub crate or a stale binary.
- MCP results set `isError` for a failed verdict, and `diff` reports a stale or altered recording
  as the CLI does. The `record` tool takes `allow_dropped`.
- `bridge`, `analyze` and `profile` keep in the original every export whose effects `record`
  cannot see (above: every language but PowerShell, Swift and C now sees an argument's state after the call and standard
  output), with the reason: it returns nothing, prints, changes an argument in place, reads the
  environment or module state, or (with no arguments) reads the clock. The rule is one function
  for every language (`lang::effects` and `bridge::js_only_reason`), `--force` does not bypass it,
  and C still records its `out` and `buffer` arguments back. A function that returns only an `error`
  (Go) is bridged: the error is recorded. Before, a no-op port of `sort_in_place(xs) -> None` passed
  `diff` on every recorded case.
- `bridge` keeps TS/JS exports whose parameters or results are a class, a library type, an
  interface with methods, or an untyped parameter the body calls; classes with a rest parameter;
  C functions that take an array pointer and its count, or a string and its length; Go functions
  that take a named type the bridge cannot generate; Ruby `Symbol` parameters. Python parameters
  used as `int(s)`, `float(s)` or `s * n` are no longer typed as numbers, so strings are recorded.
- `analyze` lists the TS/JS traps it was silent on (`\d`, `\w`, `\s`, `\b` in a regex, `.sort()`
  without a comparator, `==`, the `Math` functions whose last digit differs, `toString(radix)`,
  local-time `Date` methods, `process.env` and module-level mutable state), finds Python and Java
  risks however the module was imported, Go ranges over a map held in a variable, and
  environment, clock and state reads in every language (new risk: state outside the arguments).
  A unit with more than 25 high-severity hits is `caution`, string-offset operations no longer
  raise a unit's priority, and a `caution` unit listed under start here says so.
- A source file that is not UTF-8 is decoded (UTF-16 by its byte-order mark, otherwise with
  replacement characters) and counted as a parse error instead of vanishing from `analyze`;
  `bridge` refuses a unit with a parse error unless `--force`, and says so when forced.
- `profile` counts sleeps, sockets, locks, queues and thread joins as waiting (Python), says when
  a function hands work to threads, and no longer advises porting a function under 5% of the run
  or any function of a run under 100 ms; the report says how short the run was and that cProfile
  slows call-heavy code.
- Docs: the risk table lists all 36 titles and `tests/risks_doc.rs` keeps it in step with
  `src/risks.rs`; STATUS applies its own Verified rubric (go, shadow, `--batch`, `analyze` and the
  whole-app rows), the "gate passes" rows say which crate they ran on and that they predate the
  5.0.0 cheat checks; the Java 3x and Go 4x batch speedups are withdrawn everywhere; errors are
  compared by type, not message (the FAQ says so); the sandbox has no memory limit on macOS;
  `--redact` hashes are not anonymisation; SECURITY.md supports 5.x; the website no longer says
  PHP and C# cannot be bridged; the skills no longer suggest editing `cases.jsonl`.
- CI requires `swiftc` on macOS, `release.yml` runs clippy and the unit tests before it publishes,
  and the GitHub Action fails when its `crates` input is empty.
- `crates.toml`: `fit = "good"` is now `partial` for dayjs/moment, lodash, minimist/yargs,
  fast-xml-parser, pino, marked and ora; PHP's `symfony/yaml` maps to `serde_yaml_ng`.
- Fixed: a port could load another crate's library from the shared build cache. Cargo gives two
  standalone crates with the same package name the same build fingerprint, so when one was deleted
  and the other took over the name in the shared target folder, cargo called the old build fresh
  and the second crate ran the first one's code. Taking over a name now drops that name's old
  build there. This was the intermittent `fuzz_finds_a_mismatch...` CI failure: two tests bridge a
  `calc.ts` into a `calc_rs` crate at once.
- Ruby: a module that calls `extend self` exports its public instance methods, those defined
  before the call too, so `bridge` finds them. `private` still hides the methods after it,
  `private_class_method` still applies, and `extend OtherModule` does not count (#1047, #1077 by @MannXo).
- New apps in Rust, spec first (CLIs). `rust-anything new <dir>` starts a binary crate with
  `spec/`: SPEC.md (what the app does, what it does not, open questions), RULES.md and
  `spec/cases/`, trycmd cases in the format `app record` writes. The user approves the cases with
  `rust-anything spec approve` (a terminal command, not an MCP tool), and `rust-anything spec
  check` builds the app, runs every case against it, runs fmt, clippy, tests and the `unsafe`
  audit, and says whether it is done: every case approved and passing, none edited or removed
  since its approval, no open question. Otherwise it names the next step, and says when the last
  changes to `src/` gained nothing. `new` and `spec_check` are MCP tools, the skill has a
  `new-app.md`, and `rules` writes `spec/RULES.md` in such an app. Design and later slices
  (libraries, servers, a reference program as the oracle): `docs/proposals/new-apps.md`.
- `record` and `fuzz` reach values inside encoded string arguments. When a recorded argument is
  JSON, or base64 or base64url JSON (a token payload), `record` adds cases with each inner value
  changed (dates in the shapes JS's `Date.parse` and other runtimes accept, numbers, strings,
  `null`) and encoded back the same way, and `fuzz` changes them at random from the recorded
  cases. An ISO-only port of a date inside base64url JSON that passed 212/212 now fails 21 of
  244 recorded cases and about 100 of 310 fresh ones per `fuzz` round. Dates without a time zone
  are sent only with `--pin-clock` (#679).
- Java and Kotlin: `bridge` keeps a function that reads app state in the original, with the reason
  in the CLI output and the crate's README: a singleton reached through a static accessor
  (``reads app state (`LocaleManager.instance`)``, `getInstance()` too) or, in Java, a static
  field that is not `final` (``reads app state (the static field `sCount`)``). A caller stays
  with it, as does a caller of a method that reads the clock or the default locale
  (``calls `now`, which reads the clock (`System.currentTimeMillis`)``). A direct call to an
  accessor of the unit is named as such rather than as a chain. `analyze` lists the reads as
  `Global and app state` and counts bridgeable exports by the same rule. The README of every
  bridged crate now lists the functions kept in the original, each with its reason. Reported by
  @ammar-alfifi (#745).
- `bridge` keeps a Java method in Java when it reads the clock (`System.currentTimeMillis`,
  `Instant.now`, ...) or the machine's default locale, time zone or charset, since a port would read
  the machine it runs on (#745, #1036 by @XiaoBinGan).
- Steadier `--json` for scripts, CI and other tools. Every result says which JSON it is
  (`"schema": "rust-anything/gate@1"` and likewise for `map`, `diff`, `enable`, `disable`,
  `report`), and `gate`, `diff`, `report`, `enable` and `disable` say when they ran (`at`, UTC).
  `gate`, `diff` and `report` also print `port`, a hash of the port's `src/`, `Cargo.toml`,
  `cases.jsonl`, `known-diffs.jsonl` and `rust-anything.json`, so a saved result can be matched
  to the port it was made on.
  - `gate` saves its last result in `<crate>/.rust-anything/last-gate.json`, lists the failed
    check names in `failed`, gives the behavior check as numbers (`"behavior": {"matched",
    "total"}`) and writes paths relative to the repository. `gate --json-events` prints each check
    as a JSON line as soon as it is known, then a `result` line.
  - `diff` saves its last result, groups and trend included, in
    `<crate>/.rust-anything/last-diff.json`.
  - `report` writes `report.json` next to `REPORT.md` and `card.svg`, with `language_id` next to
    the display name.
  - `map --json` says whether each unit is on (`enabled`), its `port`, `language_name`, and the
    last gate and diff with their time and port version.
  - A failure under `--json` prints `{"schema": "rust-anything/error@1", "error": {"code",
    "message"}}` on stdout as well as the usual line on stderr; codes are `cases_mismatch`,
    `not_bridged`, `not_recorded`, `not_found` and `failed`.
  - `rust-anything --version --json` prints the version and the schema of every output.

- `analyze` looks type aliases up by name instead of scanning every type in scope, which was most
  of its time on large TypeScript repositories (#1032, #1033 by @XiaoBinGan).
- `analyze` (and `bridge`, which runs it first) parses each imported file once per run instead of
  once per importer, so a monorepo where a package imports another workspace package no longer
  takes minutes: LibreChat went from 134 s to 7.3 s in a release build, with identical output
  (#1026, #1027 by @AyhamJo7).
- `docs/how-it-works.md` and the skill say that batches are not available for C, PHP, C#,
  PowerShell and Swift, as `bridge --batch` does (#926, #1020 by @AyhamJo7).
- The skill says `profile` does not run C, Kotlin, PHP, C#, PowerShell or Swift workloads, not
  only C (#928, #1019 by @AyhamJo7).
- The skill's step 4 and the Shadow row of `docs/how-it-works.md` say that PHP, C#, PowerShell and
  Swift have no shadow module, as `shadow` itself does (#927, #1018 by @AyhamJo7).
- `analyze` calls the Ruby bridge `magnus` instead of `Fiddle (C ABI)`, which is what `bridge`
  generates. `--json` still says `"bridge": "fiddle"` so existing readers keep working
  (#997, #1015 by @AyhamJo7).
- `record --inputs` says that a function that stays in the original (kept with `bridge --keep` or
  blocked by `bridge`) stays there, with its reason, and is not recorded, names the classes of a unit that has any instead of printing `(exports: )`, and
  lists the ported classes when a `"class"` is misspelled (#981, #1011 by @AyhamJo7).
- A Ruby shadow written with `shadow --out` in another folder finds the built extension: its
  `require_relative` now points at `<crate>/ruby/<lib>_native` from the shadow's own folder, where
  it used to name the extension as if it sat next to the shadow and fail with a `LoadError`
  (#992, #1005 by @AyhamJo7).
- The mismatch reports of the generated Python shadow carry the keyword arguments of the call (a
  `kwargs` object, for functions, methods and constructors) when it had any, so a report names a
  call that can be replayed (#991, #1004 by @AyhamJo7).
- `analyze` resolves Python imports from lookups built once per run instead of scanning every
  file path for each import: a repository of about 9,000 Python files went from 153 s to 16 s in a
  release build, with identical output (#1030, #1031 by @AyhamJo7).
- `analyze` looks types up by name when it checks whether a type reaches a function member,
  instead of scanning every type in scope for every word: on a folder that imports thousands of
  generated types it no longer spends most of its time there, with identical output
  (#1028, #1029 by @AyhamJo7).
- `bridge` refuses two exports that become the same Rust function (`fooBar` and `foo_bar`, `$id`
  and `_id`, `self` and `Self`), naming both and the way out (`--keep` one), instead of writing a
  crate that fails `cargo check` with `the name ... is defined multiple times`; the C ABI keeps
  its C names and is not affected (#1024, #1025 by @AyhamJo7).
- `record --inputs`, `app record --inputs` and `known-diffs.jsonl` skip a UTF-8 byte order mark at
  the start of the file instead of failing with `expected value at line 1 column 1`
  (#1022, #1023 by @AyhamJo7).
- The FAQ's runtime table lists Swift 5.9+ (`swiftc`) and its error table has a Swift row: a
  port's `Err("Type: message")` is thrown as `<Crate>Error` with `typeName` and `message`
  (#930, #1021 by @AyhamJo7).
- The skill's list of MCP tools names `fuzz`, `map`, `log` and `package`, and a test keeps it equal
  to what `rust-anything mcp` serves (#925, #1017 by @AyhamJo7).
- `app record --help` and `app front-door --help` name servers (HTTP cases, the axum proxy) and
  libraries next to CLIs, as the MCP tool descriptions already did (#971, #1016 by @AyhamJo7).
- `analyze` words the dynamic regex and dynamic code risks for every language: the guidance, the
  risk title and the note on a blocked unit no longer say "JS syntax", "keep this in JS" or
  `new Function` for a Ruby, Python or PHP unit (#996, #1014 by @AyhamJo7).
- `doctor`'s macOS fixes for `node`, `python3`, `java` and `javac` put the Homebrew formula on
  `PATH` (`node@24` and `openjdk@21` are keg-only, `python@3.13` links only `python3.13`), as the
  Ruby fix already did, so `doctor` finds the command after the fix (#982, #1013 by @AyhamJo7).
- The README `bridge` writes lists the ported classes under `## Classes`, and leaves out a heading
  that has nothing under it (a unit with only a class had an empty `## Functions`)
  (#983, #1012 by @AyhamJo7).
- `record --inputs` refuses a class line whose `ctor` or `calls` is missing or not an array, or
  whose call lacks a `method` or `args`, with the path, the line and the expected shape, instead of
  recording the driver's `Cannot read properties of undefined` as if the original had thrown it
  (#980, #1010 by @AyhamJo7).
- The card (`card.svg`) says `not switched by enable` for a unit that `enable` cannot switch (Go,
  C, Ruby and the others), as `REPORT.md` does, instead of `switched off`, which read as if the
  port could be turned on (#979, #1009 by @AyhamJo7).
- `bridge` no longer adds an unused `serde` to the `Cargo.toml` of a napi crate: `serde` is added
  only when the crate has `src/js.rs` (a function takes or returns JSON, or the file is already
  there); the binary wire needs `serde_json` alone. A `Cargo.toml` that already lists `serde` keeps
  it (#976, #1008 by @AyhamJo7).
- `gate` gives the `size` and `fmt` advice once, in the `fix:` line: the `size` detail ends after
  its explanation, and a failed `fmt` no longer prints a bare "run `cargo fmt`" above the
  `cargo fmt --manifest-path ...` fix, which names the crate (#977, #1007 by @AyhamJo7).
- `gate`'s clippy detail starts at the first `error` block (or the first warning) and keeps up to
  15 lines from there, so it shows what is wrong and where (`--> src/port.rs:10:4`) instead of
  the build summary and manifest warnings clippy prints last (#978, #1006 by @AyhamJo7).
- The generated Ruby shadow module (`<lib>_shadow.rb`) indents each `prepend` block with two
  spaces, not a mix of 15, 8, 6 and 4; the code is the same (#993, #1003 by @AyhamJo7).
- `enable` says `<crate> was already on; nothing changed` when it writes no file, and `log` shows
  `switched on (it was already on)` for that run, instead of `On: ...` and a second `switched on`
  that never happened (#994, #1002 by @AyhamJo7).
- `setup` says `rust-anything is already set up for <agents>` and does not ask for a restart when
  every file was already as it should be; the restart hint is printed only when a file was added
  or updated (#990, #1001 by @AyhamJo7).
- `fuzz` says `No fresh cases` and suggests a larger `--cases` or another `--seed` when every case
  it generated is already in the recording, instead of printing `0/0 fresh cases match`, which
  reads like a pass when nothing was tested (#995, #1000 by @AyhamJo7).
- `setup` sets an agent up once when `--agent` names it twice (`--agent claude --agent claude`),
  instead of naming it twice in the header and listing every file twice (#989, #999 by
  @AyhamJo7).
- The MCP `diff` tool refuses a `float_tolerance` outside 0 to below 1 before it builds or
  replays anything, with the words the CLI uses, instead of failing on the build check or
  replaying every case first (#935, #998 by @AyhamJo7).
- The MCP tools answer a bad `kind`, `profile`, `keep`, `allocator`, `end_state` or `lang`, and a
  `timeout` that is not a whole number, with the code `invalid_arguments` instead of `failed`; a
  string or fractional `timeout` no longer says `--timeout must be at least 1 second` (#938, #988
  by @AyhamJo7).
- The `rules` hint and the `map` footer name the repository folder you passed, so running the
  suggested command from another folder no longer writes `./rust/RULES.md` (#960, #986 by
  @m3lonxd).
- `profile` and `go` say `<path> is a file; `profile` takes the folder of the repository` when
  they get a file, instead of spawning the workload in it and reporting `running node: ... Not a
  directory` as if the interpreter were missing (#950, #985 by @AyhamJo7).
- `profile` prints one sentence instead of an empty table and an empty "What to port" heading
  when nothing in the repository's code is hot (#961, #984 by @m3lonxd).
- The MCP `go` tool refuses an `agent` or `function` that is not a string, and `record` and `diff`
  a `device` or `jni_libs` that is not, naming the argument: a number used to be dropped, so `go`
  profiled the workload and wrote a crate anyway (#937, #972 by @AyhamJo7).
- `analyze --whole-app` reads the `install_requires` list of a `setup.py` (#939, #975 by
  @m3lonxd).
- Ruby `=begin` ... `=end` block comments no longer count as lines of code in `analyze`, `map` and
  `gate`'s size check (#940, #974 by @m3lonxd).
- `log` and map's Last change column say "lifted to pure Rust (1 unit)" for one unit (#951, #973
  by @m3lonxd).
- The MCP tools refuse a list argument (`keep`, `batch`, `command`, `node_args`, `only`, `crates`
  and the others) that is not an array of strings, naming the key: a plain string or a number used
  to be dropped, so `"keep": "add"` bridged with nothing kept (#936, #970 by @AyhamJo7).
- `map` and `analyze --json` count the exports of a blocked or kept unit instead of showing 0
  for it, as `svelte.ts` in the `mini` fixture exports `compileComponent`; the unit keeps its
  status and stays out of `start_here` (#947, #968 by @AyhamJo7).
- `analyze --whole-app` reads a .csproj's `<OutputType>Exe</OutputType>` without regard to case
  and ignores one in an XML comment, as it does the web SDK: `exe` used to be planned as a
  library and a commented-out `Exe` as a CLI (#943, #967 by @AyhamJo7).
- Tamil (`ta`) translation: `docs/README_TA.md`, localized how-it-works graphics
  (`docs/assets/how-it-works/ta-dark.svg`, `docs/assets/how-it-works/ta-light.svg`),
  `docs/translations.md` entry, and full website locale (`website/lib/locales.ts`,
  `website/lib/messages/ta.json`, `website/pages/ta/` with all 47 docs pages, and
  `search-index.ta.json`) (#962 by @abiramcodes).
- Website landing command pills keep their color and single-line layout across translated
  locales (`website/components/landing/Home.tsx`, `website/components/landing/landing.css`), and
  `website/lib/messages/en.ts` adds the missing `/docs/concepts/go` and `/docs/concepts/switch`
  sidebar labels (#962 by @abiramcodes).
- `docs/faq.md` reflects tested Swift unit support (`analyze`, `bridge`, `record`, `build`,
  `diff`, `gate` over the C ABI module map on macOS arm64) consistent with `docs/STATUS.md`, and
  `src/mcp.rs` and `docs/tools.md` wrap unquoted `<...>` path placeholders in code spans
  (#962 by @abiramcodes).
- `analyze --whole-app` reads a `composer.json` `bin` written as a string (`"bin": "bin/demo"`)
  as one CLI entry point, as it does the array form; the app used to be planned as a library
  (#942, #964 by @AyhamJo7).
- `bench` prints no overall speed and no "0 of 0 functions" when no function can be compared yet
  (#946, #957 by @m3lonxd).
- `bridge`, `profile` and `go` say `no folder /nope` for a folder that does not exist, as
  `analyze`, `log` and `rules` do, instead of `resolving /nope: No such file or directory (os
  error 2)` (#948, #966 by @AyhamJo7).
- Lines inside a `/* ... */` block comment no longer count as code when they do not start with
  `*` (a Go package doc, a license header), so `analyze`, `map` and `gate` report the size of a
  unit without them; code after the closing `*/` still counts (#941, #965 by @AyhamJo7).
- `diff`'s `N distinct differences in M cases` line counts every failing case, not only the 20 it
  prints (#945, #956 by @m3lonxd).
- `profile` says `0%` (and `"repo_pct": 0.0`) when no time is spent in the repository's code,
  instead of `-0%` (#949, #955 by @m3lonxd).
- `analyze` reads a `package.json` that starts with a UTF-8 byte order mark, as npm does, instead
  of failing on it (#944, #954 by @m3lonxd).
- The other readers of a manifest skip a leading byte order mark too: `--whole-app` read a
  `package.json` with one as having no entry points, a `composer.json` with one gave a package
  named after its folder and no dependencies, and the `bin` names and the package version
  came out empty (#944, #959 by @AyhamJo7).
- `app wire` and `app lift` keep the helper modules of `rust/app/src/units/mod.rs`: a
  `mod name;` line (with the attributes above it) that is not one of the units' glue modules
  used to be deleted when the file was rewritten, so glue that used a helper stopped compiling
  (#895, #896 by @AyhamJo7).
- C# dependency lists leave out build-only packages and `PrivateAssets="all"` references, which
  never ship with the app (#884, #902 by @OnurrUgur).
- `analyze --whole-app` reads a Python project's `install_requires` from `setup.cfg` (#881, #901
  by @OnurrUgur).
- `analyze --whole-app` reads `gem "rspec", group: :test` and the other inline `group:` /
  `groups:` / `:group =>` options as development dependencies (#879, #900 by @OnurrUgur).
- `map` marks a port that was never recorded as `not recorded` (and `recorded: false` in
  `--json`), where it said its original had not changed since recording (#878, #899 by
  @OnurrUgur).
- `record --inputs` on Python and Ruby refuses a `"kwargs"` that is not an object of argument
  names to values, naming the line, and reads `"kwargs": null` as none (#877, #898 by
  @OnurrUgur).
- `fuzz --keep` refuses to append kept cases that hold the value of a secret-looking environment
  variable, as `record` does, and leaves the recording as it was (#888, #897 by @OnurrUgur).
- The website's command help (`cli-help.json`) is regenerated from the 5.0.2 build, so it shows
  Swift and the `log` command (#845, #922 by @aaas72).
- `gate` on a unit crate that `app lift` has made part of a pure Rust app runs the checks that
  still apply (fmt, clippy, tests, unsafe, lockfile, advisories, ported) and adds a `lifted` line
  saying the recorded cases are checked by `app replay`. It used to fail `api` and `behavior`
  because the bindings `lift` removes are what it compared through (#914, #915 by @AyhamJo7).
- `app lift` no longer fails its `cargo test` check on a recording made with `--db-reset`.
  trycmd cannot run the command that resets state before each case, so the generated
  `rust/app/tests/app_cases.rs` is kept but ignored (with the reason), and the `replay in CI`
  item says to run `rust-anything app replay <repo> --build <the binary>` in CI (#906, #908 by @AyhamJo7).
- `bench`'s advice reads in the singular for one slower or tying function ("Keep the slower one",
  "it ties") (#876, #921 by @aaas72).
- `map --json` names a C ABI port's kind `"c-abi"`, as the manifest and `bridge --kind` do, not
  `"cabi"` (#873, #918 by @aaas72).
- The `assets` item of the `app lift` checklist no longer warns about reads of the machine's own
  files (`/proc/`, `/sys/`, `/dev/`, `/etc/`, `/usr/`, `/var/`, `/run/`): they cannot be embedded
  or shipped, and the warning hid the ones that can (#916, #917 by @AyhamJo7).
- `gate`'s `unsafe` check says `no unsafe code` for zero uses and reports one documented use in the
  singular (#857, #909 by @SPD-RYUK).
- CLI help and MCP initialization instructions tell users to skip `shadow` for PHP, C#,
  PowerShell, and Swift units (#874, #907 by @SPD-RYUK).
- When a profile finds no hot functions, `go` suggests a workload that spends more time in the
  repository's own code (#852, #905 by @SPD-RYUK).
- `package --dry-run` says what it counts: "Would write 12 files for add-rs@1.0.0", and "1 file"
  for one (#841, #913 by @aaas72).
- `diff --profile android` on a crate that is not Java or Kotlin says `--profile android needs a
  JVM crate`, not that on-device recording does (#849, #894 by @SPD-RYUK).
- `record`'s coverage line says "1 more file" instead of "1 more files" (#886, #919 by
  @Harsh28-raj).
- The report card counts one recorded case in the singular in its headline and label (#887, #890
  by @XiaoBinGan).
- The directory plugin's description names PowerShell and Swift among the languages and in the
  shadow exceptions (#846, #923 by @aaas72).
- The MCP `record` tool's `inputs` description mentions `"kwargs"` for Python and Ruby arguments
  passed by keyword (#880, #903 by @OnurrUgur).
- HTTP reads behind `app record`, `app replay` and `app shadow` retry a read that a signal
  interrupts (`Interrupted system call`) until the request's deadline, where one interrupted read
  used to fail the case with `no response: Interrupted system call` (#912 by @abiramcodes).
- `analyze --whole-app` reads a Gemfile group written with braces (`group :test { ... }` or
  `group(:test) { ... }`) as a group; its closing `}` never closed it before, so every later gem
  was read as a development dependency (#875, #912 by @abiramcodes).
- `disable` lists only the functions the removed block had switched on: after `enable --only add`
  it said `greet` was back in the original too, though it was never on (#832, #912 by @abiramcodes).
- `enable` on a language it cannot switch in place (Go, C and the others) gives the shadow-module
  error at once, instead of building, diffing and asking for the cases to pass (#837, #912 by @abiramcodes).
- `record --module` and `diff --module` refuse a crate that is not TS/JS before anything runs
  (#833, #912 by @abiramcodes).
- PowerShell `<# ... #>` comment-based help no longer counts as lines of code in `analyze`, `map`
  and `gate`'s size check (#834, #912 by @abiramcodes).
- Mail recorded with `--effects smtp` decodes `windows-1252` and `cp1252` as windows-1252, so `€`,
  `“` and `”` are no longer stored as control characters; a header with multibyte text next to an
  encoded word no longer panics the decoder (#836, #912 by @abiramcodes).
- Mail recorded with `--effects smtp` decodes the common charsets too (`iso-8859-2`, `koi8-r`,
  `shift_jis`, `gb2312`, `euc-kr`, `windows-1251` and the other WHATWG labels), so a subject or
  body is compared as its text; a label the decoder does not know is still compared by its bytes,
  and malformed bytes fall back to them (#1055, #1081 by @Ilhan-separ).
- `rules` on a folder that does not exist fails with `no folder <path>` and creates nothing; the
  MCP `rules` tool checks the same way (#831, #912 by @abiramcodes).
- `diff`, `app replay` and `app shadow` count distinct failing cases in their `N distinct
  differences in M cases:` line, so one case that differs in two ways is one case (#830, #912 by @abiramcodes).
- The sandbox environment test compares variables by name and no longer prints the environment
  when it fails, so a failing run cannot show tokens (#910, #911 by @AyhamJo7).
- `app record` without examples or inputs names its one run in the summary ("1 run with no
  arguments", `no_args` in `--json`); `app replay --port` on a CLI recording fails instead of being
  ignored; `setup --remove` says "Removed rust-anything from" and its columns line up for Claude
  Code; the `remove` field of `app record --inputs` is in the help, the docs and the error message
  (#838, #839, #840, #851, #893 by @abiramcodes).
- `record --sandbox` and `app record --sandbox` (MCP `record` and `app_record`: `sandbox`) run
  the original with no network, its repository read-only and CPU and memory limits:
  bubblewrap on Linux (`--unshare-net`, the file system read-only apart from the run's scratch
  and work folders), sandbox-exec on macOS (writes refused in the repository, loopback kept for
  `--http` and effect sinks, no memory limit). A missing tool fails with its install command
  instead of recording unsandboxed, and `doctor` has a `sandbox` line.
- An audit log of every change to what runs in production. `enable` (with `--only`, `--partial`
  or `--force`), `disable`, `app wire`, `app lift` and `go` append a line to
  `<repo>/rust/audit.jsonl`, and every `gate` appends its result: the time in UTC, the command,
  the unit and crate, the functions switched, gate's pass or fail with check and case counts, the
  rust-anything version and the repository's git commit, never a user name or email. A forced
  `enable` is marked `"forced": true`. The file is only appended to. `rust-anything log <repo>`
  (`--json`, and the MCP `log` tool) reads it, and `map` has a "Last change" column.

- Swift units: `analyze` reads SwiftPM packages (targets, `.package(url:)` dependencies mapped to
  crates, SwiftUI/UIKit files set aside as UI) and flags Swift's traps, grapheme-counted strings
  and `Double` formatting; `bridge`, `record`, `build`, `diff` and `gate` cover a file's top-level
  functions with `String`, integer, `Double`, `Bool`, optional, array and `[String: T]` types and
  `throws`. The generated `swift/<Crate>.swift` keeps each function's labels and defaults and
  calls Rust through a C module map; `record` compiles a driver with `swiftc` and keeps an `Int`
  overflow as a trap, which a port matches by panicking (Swift crates build with
  `overflow-checks`). `doctor` checks for `swiftc`. No `shadow`, `--batch`, `bench` or `profile`
  for Swift yet (#200).
- A port that imports `PathBuf` (`use std::path::PathBuf;`) and uses it in a signature gets
  bindings that compile: like `Value` and `HashMap`, the bare name is read with its path
  (`std::path::PathBuf`) where the bindings repeat the port's types (#891, #892 by @AyhamJo7).
- `record` refuses to leave a secret in `cases.jsonl`. A recorded function that returned the
  value of an environment variable such as `API_TOKEN` or `DB_PASSWORD` wrote it into the file
  the workflow says to commit. When the recording holds the value (8 characters or more) of a
  variable whose name says secret (also when the driver escaped it, as Go does `<`), `record`
  removes the file, or empties it where the folder does not allow that, and fails, naming the
  variable and the functions, never the value (#869, #870 by @AyhamJo7).
- `record`'s coverage line (and `gate`'s coverage check) says `ran 1 of the original's 1 line`
  for a one-line unit, not "1 lines" (#855, #885 by @XiaoBinGan).
- Two Python units now link into one front door. Every bridged Python crate defined
  `PyInit__native`, so a release build with two of them failed with `duplicate symbol`. The
  module is behind a `python-module` cargo feature (on by default; `refresh` adds it to older
  crates), and `app wire` depends on the unit with `default-features = false` (#882, #883 by
  @AyhamJo7).
- `bridge` writes the repository root of a crate inside its repository as a relative path
  (`"root": "../.."`), where it wrote the absolute one. The manifest is committed with the
  crate, and the absolute path held the machine's user and folder layout and pointed nowhere
  in a clone (#871, #872 by @AyhamJo7).
- The MCP server's `initialize` instructions open with the CLI's own summary, naming all ten
  languages, instead of "Incremental TS/JS to Rust migration" (#844, #866 by @jay23606).
- `record --pin-clock` on a unit it does not cover names the language and the bridge in words
  (`this crate is TypeScript/JavaScript with the wasm-bindgen bridge`), not by their Rust names
  (`Ts with the Wasm bridge`) (#850, #865 by @jay23606).
- `doctor` checks for the Android SDK's `d8` and `android.jar` (an optional "Android build-tools"
  line, also in `doctor --json`), which `record --profile android` needs on a device. A machine
  without them passed `doctor` and failed at record time (#843, #863 by @jay23606).
- `record --inputs` refuses a line with `"kwargs"` on a unit whose language has no keyword
  arguments, naming the file and line and saying to pass them in `"args"`. On a TS/JS unit the
  keyword arguments were dropped without a word and the case was recorded at the defaults
  (#842, #868 by @jay23606).
- `diff` and `app replay` keep the digits of a quoted key when they group mismatches by path:
  `$["a[3]"]` was read as `$["a[]"]`, so a difference under the key `a[3]` was counted together
  with one under `a[4]`. Unit tests now cover `first_difference`, `key_path`, `without_indices`,
  and Python's `requirement_name` and `normalized_name` (#858, #859, #867 by @abiramcodes).
- `map` with one changed unit says `**1 changed upstream** since it was recorded: re-record it`,
  not "since they were recorded: re-record them" (#853, #864 by @jay23606).
- `analyze --whole-app` reads a Gemfile's `group(:test) do` (the parenthesized form) as a group,
  so the gems inside it are development dependencies, as with `group :test do`. They were listed
  as runtime dependencies (#835, #862 by @tony88pisa).
- `bench` on a unit with one function says `0 of 1 function at least 1.1x faster` and "this
  function together with its callers", not "functions" and "these functions" (#856, #861 by
  @jay23606).
- `app record` counts a single trap in the singular: a recording with one trap said
  `(…, 1 traps)` (#854, #860 by @XiaoBinGan).
- Java and Kotlin: `bridge` follows calls inside the unit. A function that calls one kept in the
  original for taking or returning an object of a class (a singleton's `instance()`, say), directly
  or through others, stays too, with a reason that names the chain
  (``calls `instance`, which uses the class `Config` ``). It used to be scaffolded as a pure
  function while its result depended on the app state behind that object. `analyze` counts
  bridgeable exports by the same rule, and `profile` (so `go`) applies it within each file. A
  function kept for its signature alone (overloaded, takes a callback) keeps no caller (#745,
  reported by @ammar-alfifi).
- `analyze` also flags TS/JS unary `~` and bitwise assignment operators (`&=`, `|=`, `^=`, `<<=`,
  `>>=`, `>>>=`) as `Number semantics`, alongside the binary bitwise operators: all of them
  truncate `f64` numbers to 32-bit integers (#789 by @brixtonpham).
- `analyze` no longer lists a Python project's own modules as PyPI dependencies when a script
  imports them from its own folder (`import _kit` next to `_kit.py`) or from a folder it puts on
  `sys.path` itself. They were reported as packages of unknown fit (`-kit`), each with a "which
  crate replaces it" decision, and the unit that uses them was not ordered after the unit that
  holds them (#803, #804 by @AyhamJo7).
- Python: `pathlib.Path` (and `PurePath`, `os.PathLike`) is a bridged type. A `Path` parameter is
  `std::path::PathBuf` in `port.rs`, `record` calls the original with real path objects, and a
  returned path is recorded by its text. Before, the parameter was `serde_json::Value` and every
  recorded case raised `AttributeError` on the dict, list or string it was given, and every
  returned path was recorded as the same `{"$repr": "PosixPath"}` (#807, #808 by @AyhamJo7).
- `record` on Python no longer leaves out the argument of a required parameter typed `T | None`.
  `def pick(text: str, fallback: str | None)` was called without `fallback` whenever the case's
  value was `None`, so each of those cases recorded `TypeError: pick() missing 1 required
  positional argument` and the call callers really make, `pick(text, None)`, was never recorded.
  A parameter without a default now always gets its argument; trailing `None`s are still left out
  for parameters that have a default (#809, #810 by @AyhamJo7).
- `app record` and `app replay` pair a written file by its name with the normalizers applied,
  so an app that names its output by a time or an id can be replayed. Such a case used to be
  reported unstable when recorded and then failed every replay, the original's included,
  with `file <name> (not written)`. `app lift` leaves such a case out of the generated
  `cargo test`, which compares written files by exact name, and says so in its checklist
  (#819, #820 by @AyhamJo7).
- `bridge` on a Python function with an optional list parameter (`paths: Sequence[str] = ()`)
  writes a PyO3 crate that compiles. The binding was a plain `Bound` with a `=None` default,
  which PyO3 rejects (`E0308: expected Bound<'_, PyAny>, found Option<_>`); it is `Option<Bound>`
  now, as for other optional objects (#821, #822 by @AyhamJo7).
- A port may import `serde_json::Value` or `std::collections::HashMap` and use the short name
  in its signatures. `refresh` (and every command that regenerates bindings) repeated the
  short name in `src/lib.rs`, which has none of the port's `use` lines, so the crate stopped
  compiling (`E0425: cannot find type Value in this scope`). Signatures are now read with the
  full path, unless the port defines a type of that name itself (#823, #824 by @AyhamJo7).
- A PyO3 binding takes a dataclass (or any instance that keeps its fields in `__dict__`) where
  the port declares `serde_json::Value`: it arrives as `{"$object": name, "attrs": {...}}`, the
  shape `record` writes. The binding used to raise `TypeError: unsupported argument type`, which
  `diff` did not show, because its driver passes the recorded dict whenever the original module
  is not loaded (#825, #826 by @AyhamJo7).
- `bridge` on a Python function with a parameter named like a Rust keyword (`type`, `ref`)
  writes a PyO3 crate that compiles. The `#[pyo3(signature = ...)]` line named the parameter
  without its `r#`, which is not Rust (`expected identifier, found keyword`); it keeps the raw
  identifier now, and Python still calls the parameter by its own name (#827, #828 by @AyhamJo7).
- `bridge` reads a TypeScript union that holds an arrow, such as `(() => void) | null`, as
  `Option<serde_json::Value>`, where it gave a bare `serde_json::Value`: the `>` of `=>` closed a
  bracket, so the `|` after it was never split (the same for `Map<string, () => number> |
  undefined`) (#776, #815 by @Layfate).
- Docs: `docs/languages.md` lists every file that detects a language (`.slnx`,
  `Directory.Build.props`, `setup.py`, `setup.cfg`) and `docs/examples.md` links to the real speed
  table (#929, #931, #952 by @aaas72); `CONTRIBUTING.md` lists `tests/audit.rs`,
  `docs/whole-apps.md` documents `--effects smtp-raw`, and `docs/STATUS.md` no longer says `enable`
  is TS/JS and Python only (#932, #933, #934, #958 by @aaas72); the website's setup text names
  OpenCode and `CONTRIBUTING.md` lists two test files it left out (#847, #848, #889 by
  @abiramcodes).
- Tests: unit tests for helpers in `analyze`, Go, PowerShell, C#, PHP, the harnesses, codegen,
  HTTP, effects, the card, Java, `enable`, the app and Kotlin (#790 by @XiaoBinGan, #791 by
  @MannXo, #792, #793, #794, #795, #796, #797, #798, #799 by @puretechteam, #800, #801, #802 by
  @RubenPanero, #811, #812, #813, #814, #816, #817 by @Layfate). The HTTP retry test no longer
  takes a port another test can grab first (#805, #806 by @AyhamJo7), the bridge speed test
  counts the steps of its walk instead of timing itself, so a slow runner cannot fail it
  (#1058, #1069 by @XiaoBinGan), and the Swift test fails when a run writes into the committed
  fixture (#1059, #1087 by @XiaoBinGan).

## 5.0.2 (2026-11-28)

- `profile` on Java keeps the samples of every JVM the workload starts. Each one now writes its own
  recording (`profile-<pid>.jfr`) and `profile` reads them all, where they used to share one
  `profile.jfr` and the last JVM to exit replaced the others, so work done in a child JVM (a Gradle
  test worker, say) was lost (#743).
- `bridge --end-state replace|bindings|scaffold` records what the unit's bindings are for once the
  port is done: `replace` (the original is deleted after cut-over), `bindings` (callers keep
  importing it, so the bindings are public API) or `scaffold` (the bindings are deleted at
  cut-over). It is kept as `end_state` in `rust-anything.json` (the MCP `bridge` tool takes it
  too), and crates bridged before it keep working without one.
- The skill reads a short guide for the unit's language before porting (`languages/` next to
  `SKILL.md`, one file per language): how errors, null, numbers, strings, collections and classes
  map to Rust, and the traps that made recorded cases differ in this repository. `setup` installs
  them with the skill, the plugins ship them, and the MCP `port_unit` prompt takes a `language`
  argument that adds the file. The skill now asks the end state before `bridge`, and says a port
  keeps behavior, bugs included: a fix lands in its own change after `gate` passes.
- `evals/` measures what the skill and tool add over an agent without them, with
  `claude plugin eval` and a no-plugin baseline: a TypeScript, a Python and a Go module whose
  callers must keep working while the functions run in Rust. `evals/score.py` checks the callers
  are unchanged, replays held-out inputs the agent never saw, and proves each call enters Rust.
  No results are published until a full run on stated hardware (`docs/evals.md`).
- The MCP server serves the workflow skill over MCP's skills extension
  (`io.modelcontextprotocol/skills`, SEP-2640): `skills/list`, `skills/get` and `resources/read`
  at `skill://rust-anything/`, with each file's SHA-256 digest and size. A client that supports the
  extension gets the skill from `rust-anything mcp` alone, without a plugin.
- `gate` no longer panics on a Go unit whose source file got shorter after `bridge` (the manifest's
  line pointed past the end of the file, as when the package is rewritten to call the Rust
  binding).
- The README says how the tool decides a port is done, what reports and what migrates, how long a
  run takes, how to plan with no model and port with a strong one, and which agents it supports,
  plus a line about consulting for Rust migrations.
- `docs/install.md` lists every way to give an agent the skill: `setup`, the Claude Code and Codex
  plugins, `npx skills add erkamyaman/rust-anything`, a copy by hand (with each agent's skills
  folder), and the MCP server by hand.
- `report` writes what a reviewer needs into `REPORT.md`: the end state, every `known-diffs.jsonl`
  entry with its reason ("Intended differences"), and the exports kept in the original language
  with theirs.
- `gate`'s behavior line counts the `known-diffs.jsonl` entries added since the last passing gate,
  so a behavior change that lands in the same change as the port is visible.

- `analyze` also flags Python bitwise augmented assignments (`&=`, `|=`, `^=`, `>>=`) as
  `Number semantics`, alongside `&`, `|`, `^` and `>>` (and as `//=`, `%=`, `**=` and `<<=`
  already are for division and integer semantics) (#768 by @brixtonpham).
- `analyze` unit notes say "1 parse error", "1 npm dependency not in the crate table: check it by
  hand" and "1 import uses aliases or virtual modules and was not followed" when the count is one,
  instead of the plural (#767 by @brixtonpham).
- `record`, `diff` and `bench` on a Java unit use the `CLASSPATH` variable for classes from outside
  the source tree (a Gradle or Maven module's libraries). `javac` already read it, but the driver
  ran with its own `-cp`, so every case recorded `NoClassDefFoundError` instead of a result. When
  `javac` fails on missing packages or symbols, the error now says to set `CLASSPATH`
  (#744, #765 by @Layfate).
- `record` on Windows reports how much of a TS/JS original the cases ran, as it does elsewhere.
  V8 names files `file:///C:/...` and the unit's files were compared as `\\?\C:\...`, so no file
  matched and the coverage line was missing (#763 by @Layfate).
- The repository checks text files out with `\n` line endings on every OS (`.gitattributes`).
  Git for Windows turns on `core.autocrlf` by default, which gave `docs/tools.md` and
  `skills/rust-anything/SKILL.md` `\r\n` endings, so `tests/tools.rs` and `tests/skill.rs` failed
  on a fresh Windows clone (#761 by @Layfate).
- `map` names a crate folder whose `rust-anything.json` does not parse with `/` between folders
  on Windows too (`rust/util-rs`), as it names every readable port, instead of `rust\util-rs`
  (#760 by @Layfate).
- `profile` on a Java workload keeps JFR's "Started recording" banner off stdout
  (`-Xlog:jfr+startup=error`). Every JVM the workload starts inherits the JFR options, so a build
  tool that runs `java` to read a JDK's version, as Gradle does for its toolchains, failed on the
  banner with `Unable to determine version for JDK` before the build began
  (#742, #759 by @Layfate).
- `profile` on a Java workload reads all of `jfr print`'s output. It kept only the last MiB, so a
  recording of more than a second or two failed with `jfr output: expected value` (#759).
- `go` says "captured 1 real call" / "N real calls", "recorded N cases (N threw in the original)",
  and "gate: 1 check fails" / "N checks fail" instead of "(s)" and "throw"
  (#732, #757 by @Papito084).
- `go` retry prompt says "1 distinct difference" for one difference and "N distinct differences"
  for more, instead of "N distinct difference(s)", and "1 case" instead of "1 case(s)"
  (#731, #756 by @Papito084).
- `record --from-tests` says "Captured 1 call from the tests" for one call and
  "Captured N calls from the tests" for more, instead of "Captured N call(s)"
  (#733, #755 by @Papito084).
- `record` says "Left out 1 input the original ran too long on" for one timed-out
  input and "Left out N inputs ..." for more, instead of "Left out N input(s)"
  (#734, #754 by @Papito084).
- `fuzz --keep` says "Kept 1 case in ..." for one kept case and "Kept N cases in ..."
  for more, instead of "Kept N case(s)" (#735, #753 by @Papito084).
- `enable --only` says "unknown export in ..." for one unknown name and "unknown exports in ..."
  for more, instead of "unknown export(s)", and "requested function does not match" for one
  failing function and "requested functions do not match" for more (#736, #752 by @Papito084).
- `app record --no-fresh` keeps the `files/` snapshot when a case that stays reads it through a
  folder above it (`fs.base = "."`), not only through one inside it (#739, #749 by @XiaoBinGan).
- `analyze`'s empty-plan warnings say "1 TypeScript/JavaScript file under ... is excluded" and
  "only 1 compiled or packaged file" for one file, instead of "1 ... files ... are"
  (#738, #746 by @brixtonpham).
- `npx rust-anything@latest setup` now leaves agents that keep working: a copy run from npx's
  cache sets each agent to start `npx -y rust-anything@<version> mcp` (`cmd /c npx ...` on
  Windows) instead of the cached binary, which npm may delete. `doctor` reads that entry as
  current.
- A GitHub Action runs `rust-anything gate` in CI on every push:
  `uses: erkamyaman/rust-anything@main` with `crates:` listing the crate folders. It installs
  rust-anything from npm and fails the job when any crate fails the gate.
- `analyze` also counts `Number.parseInt` and `Number.parseFloat` calls as `Number semantics`,
  alongside global `parseInt` and `parseFloat` (#730 by @brixtonpham).
- `--db-dump` output is recorded with `\n` line endings: on Windows, Python's `print` and `sqlite3`
  end lines with `\r\n`, so `.effects` mixed both and a recording made there failed replay on Linux
  and macOS. Recordings made on Windows with `--db-dump` before need a fresh `app record`
  (#729 by @Layfate).
- The Android 16 KB page-size check says "1 LOAD segment is not 16 KB aligned" for one
  misaligned segment and "2 LOAD segments are not 16 KB aligned" for more, instead of
  "LOAD segment(s) are" (#718, #728 by @MannXo).
- `app record --fresh` writes the files a case removed (`<case>.removed`) with `/` between folders
  on Windows too, so a recording made on Windows replays on Linux and macOS instead of failing on
  `stale\old.txt`. Recordings made on Windows before need a fresh `app record`
  (#727 by @Layfate).
- `gate` starts a failed check's extra detail lines and its `fix:` line in the same column as the
  first line of its detail, instead of a fixed 12 spaces that no longer lined up after #707
  (#713, #725 by @Layfate).
- `gate`'s `ported` check says "1 place in port.rs" for one stub and "N places" for more,
  instead of "1 place(s)" (#712, #724 by @Layfate).
- `analyze` also counts `toLocaleString`, `toLocaleDateString` and `toLocaleTimeString` calls as
  `Intl and locale-aware strings`: they format numbers and dates with the same ICU data as
  `localeCompare` (#714, #722 by @chuenchen309).
- `analyze` no longer flags `new Date(-1)` (a negative number literal) as `Date parsing`
  (#715, #721 by @brixtonpham).
- `app record` no longer keeps a separator that two runs' random values happen to share: request
  ids `k2Pq_x9Lm4` and `Zt7w_bR3nV` now record as `[..]` instead of `[..]_[..]`, so a replay whose id
  has no `_` passes. A separator next to a part both runs agree on stays, so `id=[..]` keeps its
  `=`. Recordings made before keep their wildcards until the next `app record`
  (#680, #692 by @XiaoBinGan).
- `analyze` flags three more TS/JS risks: `Intl and locale-aware strings` (high: `Intl.*`,
  `localeCompare`, `toLocaleLowerCase`, `normalize("NFC")`), `Date parsing` (high: `Date.parse`,
  `new Date(string)`) and `URL and encoding APIs` (medium: `new URL`, `URLSearchParams`,
  `TextEncoder`/`TextDecoder`, `atob`/`btoa`), each with guidance on the traps a port must match
  (#678, #711 by @antont).
- On Windows, a debug build of the CLI (`cargo run`, and every test that runs the binary) no
  longer overflows the 1 MB main-thread stack before it parses its arguments: the CLI runs on a
  thread with an 8 MB stack on every OS. Release builds were not affected (#710 by @Layfate).
- `package` refuses `--bin` and `--original` on a napi, wasm or PyO3 crate, and `--fallback` on a
  wasm or PyO3 crate, naming the flag and what it is for, before anything is written (also with
  `--dry-run`). They used to be dropped silently (#701, #708 by @Papito084).
- `gate` starts every check's detail in the same column, padding names to the longest one, so
  `error cases` and `known diffs` line up with the rest (#700, #707 by @Papito084).
- `gate` says "the 1 function that fails in the original has a recorded failing case" instead of
  "each of the 1 functions that fail" in the `error cases` check (#698, #706 by @Papito084).
- `app drift` prints "1 case; build: ..." instead of "1 cases" for a one-case recording
  (#699, #705 by @Papito084).
- A napi export called without an optional structured argument, such as an array, now gets
  `None` on the JSON path that async calls always take, instead of failing with
  `invalid type: map, expected a sequence` before the port runs. A `serde_json::Value` parameter
  still receives the `undefined` marker (#681, reported by @antont).
- The MCP `app_replay` tool refuses a `build` or `case`, and `app_drift` a `build`, that is not a
  string with `` `case` must be a string, not 5 ``, instead of dropping it and replaying every case
  or the original. A missing or `null` value still means not given
  (#682, #691 by @susheelg1197).
- The MCP `package` tool refuses a `name`, `version`, `fallback` or `original` that is not a
  string with `` `version` must be a string, not 2 ``, instead of dropping it and packaging with the
  crate's own value. A missing or `null` value still means not given
  (#683, #690 by @susheelg1197).
- The MCP tools refuse an optional path (`out`, `inputs`, `module`, `resolve_from`, `ndk`,
  `jni_libs`) that is not a string with `` `out` must be a string, not 5 ``, instead of dropping
  it and using the default. A missing or `null` path still means not given
  (#686, #689 by @susheelg1197).
- Every MCP tool's required path (`root`, `repo` or `crate`) that is there but not a string is
  refused with `` `root` must be a string, not 5 `` instead of `` missing `root` ``. An absent or
  `null` path still says `` missing `root` `` (#685, #688 by @susheelg1197).
- The MCP `bridge` and `app_wire` tools refuse a `unit` that is not a string with
  `` `unit` must be a string, not 5 `` instead of `` missing `unit` ``, and `bridge` refuses a `name`
  that is not a string instead of writing the bridge under the default name. A missing or `null`
  `unit` still says `` missing `unit` ``. A wrong-type argument to any MCP tool now gets the
  `invalid_arguments` code, not retryable, instead of `failed` (#684, #687 by @susheelg1197).
- `docs/whole-apps.md` says six of the seven `app` commands are MCP tools and that `app shadow` is
  CLI only, instead of "All six are MCP tools too" (#672, #674 by @XiaoBinGan).
- The MCP `app_record` tool refuses a `ready`, `name`, `db_reset` or `db_dump` that is neither a
  string nor `null`, with `` `ready` must be a string, not 42 ``, instead of recording as if it had
  not been given. A `null` still means not given (#671, #673 by @XiaoBinGan).
- `app record --http --inputs` records every input, including one that repeats an earlier request.
  Cases run in name order against one server, so a read after a write is a case of its own; it
  used to be dropped as a duplicate, and the read the recording was made for was never recorded.
  Examples and generated traps are still deduplicated. `app replay`, and the replays `app wire`
  and `app lift` run, send HTTP cases in that same case-name order: sorting file names put
  `add-again` before `add`, so a server with state answered differently than when recorded
  (#677 by @antont).
- The generated `src/utf16.rs` has `slice_units`, JS `slice` on code units with a cut surrogate
  pair kept, and `bridge`'s string-offsets note says to return such a substring through
  `js::utf16_string(utf16::slice_units(..))`. `utf16::slice`, which the note pointed to before,
  turns a lone surrogate into U+FFFD, so a port that followed it failed `diff` on the cases the
  helpers exist for (`head("😀")` → `{"$utf16":[55357]}` in JS) (#676 by @antont).
- A napi port function returning `Option<T>` answers `None` as `null` when its TS export declares
  `T | null`, also through a type alias and `Promise<T | null>`. A call the binary wire refuses
  (such as `null` for an optional array), and every async call, used to get `undefined`, so
  `diff` failed with `expected {"ok":null}, got {"ok":{"$undefined":true}}`; the wire already
  answered `null`. A declared `undefined` still answers `undefined` (#675 by @antont).
- The table of saved settings in `docs/whole-apps.md` names the flag that clears `http`
  (`--no-http`), `http.port` (`--port 0`), `http.args` (`--no-args`) and `http.fresh` / `fresh`
  (`--no-fresh`) instead of saying they cannot be cleared
  (#665, #668 by @alvaroalonsoparrondo-a11y).
- The MCP `app_record` tool called with `http: false` and a `ready` request says
  `--no-http cannot be combined with --http, --port, --arg, --pace, --ready-timeout or --ready`;
  the message used to leave out `--ready`, the one setting the caller had passed
  (#666, #667 by @alvaroalonsoparrondo-a11y).
- `app record --ready` refuses a value that is not `/path` or `METHOD /path` with an uppercase method,
  such as `health`, `get /health` or `GET /health extra`, before the server starts, instead of
  failing after the whole `--ready-timeout`. The MCP `app_record` tool checks it the same way
  (#657, #659 by @susheelg1197).
- `app record --ready "GET /health"` waits, after the server's port opens, until that request
  answers 2xx, so a framework that opens its port before its routes work is not recorded answering
  503. The request is saved with the cases and used by `app replay`, `app shadow` and the front
  door's own start of the original, within `--ready-timeout`; the MCP `app_record` tool takes it
  as `ready` (#332, #656 by @XiaoBinGan).
- `gate`'s literals check no longer counts recorded error text. A port has to reproduce the
  original's error messages, and the runtime often writes them (`ZeroDivisionError: division by zero`),
  so they were wrongly flagged as copied answers and failed the demo gate on macOS.

## 5.0.1 (2026-11-26)

- rust-anything is now dual licensed under MIT OR Apache-2.0, the usual license for Rust projects. You
  can keep using it under MIT exactly as before; Apache-2.0 adds an explicit patent grant. `LICENSE` is
  now `LICENSE-MIT`, next to a new `LICENSE-APACHE`, and both ship in the crate, the npm package and
  the release archives.
- `map` counts units, not crates, in its first line: one unit bridged twice (napi and wasm, or a
  second `bridge --out`) reads `1 of 1 unit has a Rust port` instead of `2 of 2 units have`. The
  Ports table still lists every crate (#609 by @Aadithya-kl).
- `fuzz --time` given a negative or non-finite value says
  `` `--time` must be 0 or more seconds (0 runs one round), not -1 `` instead of
  `` `--time` takes seconds ``, and `--time -1` (with a space) gets the same message instead of clap's
  `unexpected argument '-1' found`. The MCP `fuzz` tool's `time` says the same (#612).
- `bridge --as-json Q` stops before writing anything when no export declares `Q` as a type
  parameter, with ``--as-json `Q` is not a type parameter of `src/math.ts` (type parameters: T)``
  (or "it has none"), instead of ignoring the name and leaving the generic export in TS, as
  `--keep` already does for unknown exports (#608).

## 5.0.0 (2026-11-25)

The old program is the judge, now with sharper eyes: every mismatch says where it starts and
which bug it belongs to, live traffic can be shadowed, drift is checked in CI, and `gate` catches
ports that copy the recording instead of computing it. Ideas from Anthropic's write-up on moving
the Messages API to Rust.

- `bridge` on a crate folder that already has a port names the next step: run
  `rust-anything refresh <crate>` to regenerate the bindings, pass `--out` or `--name` for a new
  crate, or remove the folder to start over (#568, #599 by @alvaroalonsoparrondo-a11y).
- `bridge --kind napi` (or `wasm`) on a unit that is not TS/JS stops before writing anything, with
  `--kind napi is for TS/JS units; mathy.py is Python and is bridged with PyO3`, instead of writing a
  napi crate for a Python unit that only fails at `diff`. The `--kind` help says it is for TS/JS units
  (#575, #598 by @alvaroalonsoparrondo-a11y).
- `--float-tolerance -0.5` (with a space) on `record`, `diff` and `app record` gets the range message
  instead of clap's `unexpected argument '-0' found`, and `diff` checks the tolerance before it
  reads or runs anything (#574, #597 by @alvaroalonsoparrondo-a11y).
- `diff` names where each mismatch first differs, as `at` in the JSON: the channel (`return`,
  `throw`, `return vs throw` or `call N` for a class scenario), the JSON path (`$.items[2].name`),
  the kind (`value`, `type`, `missing key`, `extra key`, `length`) and, for strings, the character
  with a little context around it. `app replay` does the same for each failing field: the line
  and column of text output, the JSON path in a JSON body, the status change (`200→500`).
- `diff`, `app replay` and `report` group the failing cases that differ the same way into
  distinct differences, each with a short stable id and a count, so 40 mismatches from one bug
  read as one line. `rust/app-cases/replay-report.md` gains a "Distinct differences" table before
  the failing cases, `report` a "Remaining differences" table (and `differences` in its JSON)
  while cases still differ, and `go` hands the agent each difference once with an example and
  where it starts, instead of the first five raw mismatches.
- `diff --redact` and `app replay --redact` (MCP `redact: true`) print mismatches as shapes only:
  where they differ, types, lengths and hashes, never arguments, outputs or request paths. The
  replay report is written redacted too, so it can be pasted into an issue or handed to another
  agent.
- `app shadow` checks a server build on live traffic: a proxy answers every request with the
  original, then sends it to the build and compares status, headers and body with the saved
  normalizers. The build's outbound HTTP and mail go to local sinks and its `--fresh` files to a
  copy of its own, so no side effect happens twice. Mismatches are logged to
  `rust/app-cases/shadow/mismatches.jsonl` as redacted shapes (where each field first differs,
  never values) and grouped into distinct differences at the end; `--keep` saves the requests in
  `app record --inputs` format. `--upstream` uses an original that is already running,
  `--requests` stops after a count. Servers only, no MCP tool.
- `app drift [REPO] [--build CMD]` (MCP `app_drift`) checks that the recording still describes
  the original and the port still matches: it replays the original against `rust/app-cases`
  (cases it no longer matches changed upstream), lists examples in its docs that no case records,
  and replays the build (`rust/app`, built with cargo, by default), marking each case "original
  changed, port still old" or "port regression". It writes `rust/app-cases/drift-report.md`,
  leaves `replay-report.md` as it was, and exits 1 on any change. `docs/whole-apps.md` has a
  GitHub Actions workflow that runs it on a schedule.
- `gate` has a cheat guard. `literals` fails when the port writes three or more recorded arguments
  or results (strings of 8 or more characters, numbers with 5 or more significant digits) that the
  original's source never spells out, or names `cases.jsonl`, `known-diffs.jsonl` or
  `recorded-from.json`; one or two are named and pass, and `// recorded-literal: <reason>` on a line
  lets a library constant stay. `tests` fails when the crate has fewer `#[test]`s or assertions, or
  more `#[ignore]`s, than at its last passing gate (kept in `.rust-anything/tests.json`). `record`
  now also saves the number and hash of the recorded lines in `recorded-from.json`, and `recording`
  fails when one of them was edited or removed; appended cases (`fuzz --keep`) still pass, and older
  recordings are not checked until recorded again. `go`'s TASK.md says so.
- `rules` keeps port rules in `rust/RULES.md`: `rust-anything rules <repo>` lists them and
  `--add "<rule>"` appends one (an exact duplicate is skipped; a crate folder stands for its
  repository). `go` puts them in TASK.md (and so in every retry prompt), both MCP prompts end with
  them, and the MCP server's instructions, the `rules` tool and the skill tell agents to read them
  before porting and to add each correction the user makes.

- Docs and tests: translated READMEs link the Types and packaging pages, CONTRIBUTING lists every
  test file, the FAQ states the PHP and .NET requirements, `build` and `refresh` help covers every
  language, and new unit tests cover `c_literal`, `local_module_version`, `shell_quote` and the
  base64 helpers (#564 by @Lewandox, #578 by @XiaoBinGan, #585 to #596 and #600 to #603 by
  @alvaroalonsoparrondo-a11y).

### Upgrading

- `rust/app-cases/replay-report.md` gains a "Distinct differences" section and an `at` line above
  each failing field, so a committed report differs once after upgrading: replay and commit it
  again.
- `gate` has new `literals` and `tests` checks and an extended `recording` check, which can fail
  ports that passed before. A constant the original really takes from a library can stay with
  `// recorded-literal: <reason>` on its line; to accept fewer tests on purpose, delete
  `<crate>/.rust-anything/tests.json` and run `gate` again to save a new baseline.

## 4.2.0 (2026-11-25)

- MCP boolean arguments (`force`, `dry_run`, `whole_app`, `ignore_key_order`, `pin_clock`, `partial`,
  `traps`, `http`, `library`, `check`, `skip_gate`) given a non-boolean such as `"false"` or `1` are
  refused with `` `<key>` must be a boolean ``, instead of silently falling back to the default
  (#563 by @Lewandox).
- `app record` and `app replay` without a fixed `--port` pick a port that is free on both `127.0.0.1`
  and `[::1]`, and try another one if something takes it before the server starts, instead of
  failing now and then with `port <N> is already in use` (#562 by @Lewandox).
- `bench --min-ms 0` and `report --min-ms 0` (and MCP `bench`/`report` with `min_ms: 0`) are refused
  with `` `--min-ms` must be at least 1 ``, like `fuzz --cases 0`, instead of timing a single pass
  (#561 by @ardazeybek).
- A failed MCP tool call whose program is missing (`` `cargo` not found on PATH ``) gets the
  `missing_tool` code with `rust-anything doctor` as the next step, instead of a generic `failed`
  (#557 by @Lewandox).
- `record --count 0` (and MCP `record` with `count: 0`) without `--inputs` or `--from-tests` stops
  with an error before touching `cases.jsonl` or the manifest, like `fuzz --cases 0`: it used to
  replace the recording with an empty file and exit 0. `--count 0 --inputs <file>` still records
  just the given cases (#539, #546 by @alvaroalonsoparrondo-a11y, with the early check and a test
  from #556 by @ardazeybek).
- `enable --partial` and `enable --only` (without `--force`) on a crate with no `cases.jsonl` say
  ``no cases.jsonl in <crate> (run `rust-anything record` first)`` like plain `enable`, instead of
  the bare `No such file or directory (os error 2)` (#540, #545 by @alvaroalonsoparrondo-a11y).
- MCP tools refuse a numeric argument of the wrong type, a negative one or one out of range
  (`count`, `rounds`, `cases`, `seed`, `min_ms`, `time`, `float_tolerance`, `port`, `pace`,
  `ready_timeout`) instead of silently using the default; a `port` above 65535 is an error rather
  than no port (#543 by @Lewandox).
- The "not found on PATH" check behind `build`, `gate` and the other outside-tool steps looks up a
  program the way it is spawned: on Windows only the name and `<name>.exe` count (a bare `.cmd`
  script no longer does), and on Unix a relative `PATH` entry is resolved from the command's
  working directory (#541 by @Lewandox).
- MCP `bridge` refuses a `kind` other than `"napi"` or `"wasm"`, `record`, `build` and `diff` refuse a
  non-string `profile`, and `fuzz` refuses a non-string `keep`, instead of silently falling back to
  the default (#530 by @Lewandox).
- `bridge --name` (and MCP `bridge`'s `name`) is refused before any folder is written when it is
  not a valid Cargo crate name: empty, padded, a path such as `../escape`, a leading digit, a Rust
  keyword or a reserved Windows file name. A unit whose file name starts with a digit or has no
  letters gets a valid default name (`unit-123-rs`, `unit-rs`) (#529 by @Lewandox).
- `build`, `gate` and the other steps that run an outside tool say `` `cargo` not found on PATH ``
  with `doctor`'s install command when the program is missing, instead of the raw `No such file or
  directory (os error 2)`; `gate` no longer tells you to fix a compile error when the build never
  started (#498, #525 by @Lewandox).
- `bridge --keep` refuses a name that is not an export or class of the unit, listing the ones it
  has, before writing anything: a typo used to bridge the export it meant to keep. A bare
  `--keep ' add '` is trimmed like `--keep "add: reason"` already was (#499, #522 by
  @alvaroalonsoparrondo-a11y).
- `--batch function:param` with an unknown function or parameter lists the ones `src/port.rs` has
  (`(functions: add)`, `(parameters: a, b)`), and an empty side (`add:` or `:a`) gets the same
  "write it as function:param" error as a spec without a colon (#504, #521 by
  @alvaroalonsoparrondo-a11y).
- `enable --only` (and `--partial`) with an unknown name lists the unit's exports after the unknown
  ones, so the right spelling is in the error (#500, #520 by @Papito084).
- `package --version` (and MCP `package`'s `version`) is refused before anything is written,
  `--dry-run` included, unless it is `MAJOR.MINOR.PATCH` with an optional `-prerelease`: an empty,
  padded or malformed version used to land in the package and fail only at publish time (#502, #519 by
  @alvaroalonsoparrondo-a11y).
- `gate`'s `size` check and `go`'s "no hot function to port" message say `1 line` and
  `1 hot function` for one, like `analyze`'s plan (#503, #516 by @Papito084).
- The `port_unit` and `port_whole_app` MCP prompts strip the skill's front matter when `SKILL.md`
  has CRLF line endings, as on a Windows checkout with `core.autocrlf=true` (#501, #515 by @Papito084).
- Generated Go, Java, Kotlin and Ruby bridges pass a zero-argument fallible port function straight
  to `run`/`guard` (`run(port::pong)`) instead of wrapping it in a closure, so freshly bridged code
  passes `gate`'s clippy `redundant_closure` check again (#310, #487 by @Lewandox).
- `app record --no-http` turns a saved server recording back into a CLI, `--no-args` and
  `--no-fresh` clear the saved `--arg` and `--fresh` lists (removing an unused snapshot), and
  `--port 0` drops a saved fixed port; MCP `app_record` takes `http: false`, `args: []`, `fresh: []`
  and `port: 0` the same way. A new run command re-infers an inferred app name, while one given
  with `--name` is kept (#330, #486 by @Lewandox).
- `app record --timeout 0` and `app replay --timeout 0` (and MCP `app_record` / `app_replay` with
  `timeout: 0`) are refused before anything runs, instead of killing every run at once; a saved
  `timeout_secs` of 0 is refused too, with a hint to pass `--timeout` (#497, #514 by @aloneangel45).
- `app record --ready-timeout SECS` (and MCP `app_record`'s `ready_timeout`) sets how long a server
  start waits for its port instead of a fixed 60 seconds. It is saved with the cases and used by
  replay and the front door; 0 restores the default (#332, #478 by @XiaoBinGan).
- `tests/skill.rs` fails when the skill names a command the CLI does not have, and `scripts/skill-eval/`
  compares skill versions on a fixed port task, scored by `gate` (turns and cost from the agent's JSON).
- `analyze` prefers a matching sibling source file over a directory index for extensionless
  TypeScript and JavaScript imports, as TypeScript's bundler resolution does
  (#476, #477 by @isnaenihidayat).
- Ruby ports turn `Err("Mod::Error: message")` into that namespaced exception, and Java, Ruby and
  PHP replays load the project's own classes, so a port that returns a project-defined exception
  matches the recorded `error_type`. The Ruby wrapper reopens each receiver with `class << Mod`,
  so it also loads over a class the original defined (#372, #457 by @SPD-RYUK).
- `app record` spreads CLI and HTTP traps round-robin across every base case, deduplicates traps
  before capping at 300, always keeps the HTTP unknown-route probe (`GET /rust-anything-missing`),
  and reports how many traps were dropped (`traps_dropped` in JSON and CLI output) (#335, #454 by @Lewandox).
- HTTP cases support binary request bodies via `body_base64` and `body_file` in `--inputs` and case
  `.toml` files, `curl --data-binary @file` reads raw bytes instead of UTF-8 text, and `curl -F` /
  `--form` builds deterministic `multipart/form-data` uploads (#336, #452 by @Lewandox).
- `app record --effect-response 'METHOD /path=STATUS [BODY|@FILE]'` (and MCP `app_record`'s
  `effect_response`) lets the HTTP effect sink answer matching requests (supporting `*` wildcards)
  with canned statuses and bodies, saved with the cases so replay sees identical replies
  (#334, #451 by @Lewandox).
- `bench`, `report` and the MCP `bench` tool leave functions whose recorded cases do not all match
  out of the overall speedup and the advice, and name them: a port that still panics was timed at
  the cost of catching the panic, which pulled the verdict down (#341, #470 by @AyhamJo7).
- `app record` keeps the saved effects a run does not name: `--effects` replaces the kinds,
  `--effect-env` adds or replaces one variable, and `--db-reset`/`--db-dump` replace only
  themselves, so re-recording with one flag no longer drops the HTTP sink and its variables
  (#331, #468 by @XiaoBinGan).
- Java bridges ordered sets (`SortedSet`, `NavigableSet`, `TreeSet`, `LinkedHashSet`) as arrays
  across the reflection converter and binary wire, and refuses unordered `Set` and `HashSet` with
  "an unordered collection" instead of treating them as project classes (#366, #449 by @Lewandox).
- `docs/types.md` lists, for each language, what each source type becomes in `port.rs` and the
  reason a type keeps a function in its language; a test checks every row against the code
  (#373, #456 by @puretechteam).
- Docs: the README unit-port caption and the FAQ runtime extras table include PowerShell (#505,
  #506), the translated READMEs got a `+ add yours` language link (#513), the PHP and C# unit
  bridges are documented in the Azerbaijani, Uzbek, Turkish, Ukrainian, Simplified Chinese and
  Korean READMEs (#479, #480, #481, #482, #483, #484), the `port.rs` comment is translated in the
  Vietnamese, Kazakh, Kyrgyz and Turkmen READMEs (#485), and the Turkish, Ukrainian, Azerbaijani,
  Vietnamese, Hindi and Arabic READMEs mention Gradle and Kotlin detection (#507, #508, #509,
  #510, #511, #512), by @Papito084; whole-app support for any language (#445), the
  `rust/app-cases/rust-anything.json` settings (#446) and the Japanese Gradle and Kotlin note
  (#444) by @Papito084; the Persian, Kazakh, Kyrgyz, Turkmen, Tatar, Uyghur and Uzbek READMEs
  mention Gradle and Kotlin detection (#547, #548, #549, #550, #551, #552, #553) and include
  PowerShell in the unit-port caption (#559, #560), by @alvaroalonsoparrondo-a11y; the Arabic,
  French, Spanish, German, Italian and Portuguese captions (#555 by @Lewandox) and the Turkish and
  Azerbaijani ones (#558 by @ardazeybek) do too; the Japanese README says PHP and C# units port
  now (#460 by @XiaoBinGan); the Simplified and Traditional Chinese READMEs mention Gradle and
  Kotlin detection (#471, #473 by @hkhkkh); a Thai README was added (#475 by @matavanary); and the
  plugin directory copy of `SKILL.md` is back in sync (#474 by @AyhamJo7).
- Tests: end-to-end Python and Node profile workloads (#447) and a report on a built crate (#459)
  by @Papito084; the busy-port and exiting-build messages (#458) and a check that a forked server
  is gone after record (#544) by @XiaoBinGan.

## 4.1.0 (2026-11-24)

- `enable --only <fn>` (repeatable) switches on just the named functions of a unit, and `--partial`
  switches on every function whose recorded cases all match, so a unit with many exports can go
  over one function at a time. Running it again widens or narrows the marked block in place (#351, #412 by @Lewandox).
- `report` takes `--resolve-from <dir>` like `bench` and `fuzz`, in the CLI and the MCP tool, for
  repositories whose `node_modules` lives elsewhere (#349, #402 by @XiaoBinGan).
- `analyze`'s Start here details name the sibling a unit imports in the same package, which is what
  puts it in a later wave (#348, #422 by @XiaoBinGan).
- A Kotlin unit that takes or returns `ByteArray`, `ShortArray` or `FloatArray` says that the Java
  wire cannot carry that array type yet, instead of calling it a class (#369, #386 by @XiaoBinGan).

- `bridge --batch` on a C unit, and `refresh --batch` on a C, PHP, C# or PowerShell crate, fail with
  "`--batch` is not available for <language> units yet" instead of saving a batch that generates
  nothing (#434, #440 by @SPD-RYUK).
- Java and Kotlin ports turn `Err("Type: message")` into the same exception on the JSON, typed, wire
  and batch paths, and look in `java.time` and `java.util.concurrent` too, so a typed call no
  longer throws `RuntimeException` for `DateTimeException` (#359, #438 by @SPD-RYUK).
- `report` says "Nx slower" for a port slower than the original in the card's `aria-label` and in
  REPORT.md's speedup rows, instead of "0.0x faster" and `0.0x` (#433, #437 by @draarivpatel-ui).
- `analyze` and `map` count lines of code the way `gate`'s size check does, leaving out comment
  lines, so licence headers and JSDoc no longer move a file's Lines, Start here or priority (#342, #435 by @AyhamJo7).
- `profile` and `go` on a Node that refuses `--cpu-prof` in `NODE_OPTIONS` (22.14) pass it to a `node`
  command as arguments, and stop with a clear message for wrappers such as `npx` (#346, #429 by @AyhamJo7).
- `profile` leaves a script's top level (Python's `<module>`, Node's line-1 module function) out of
  "What to port" and no longer advises porting it with a function it calls in a loop (#344, #428 by @AyhamJo7).
- Java and Kotlin parameters accept covariant wildcards and projections (`List<? extends CharSequence>`,
  `List<out CharSequence>`, `Map<String, ? extends Integer>`, `Array<out String>`) through both the
  reflection converter and the binary wire; return positions, `? super T` and `in T` stay refused (#367, #439 by @Lewandox).
- `app record --effects smtp` records each email as its decoded `From`, `To`, `Cc` and `Subject`
  and its MIME parts (attachments as name, type, size and SHA-256), so the same mail sent with
  different MIME framing matches. `--effects smtp-raw` keeps the raw DATA, and cases recorded
  before this keep replaying against the raw form until recorded again (#333, #426 by @Lewandox).
- Go ports map matching error messages back to the package's exported sentinel errors, so callers using `errors.Is` keep working (#365, #413 by @Lewandox).
- `record --ignore-key-order` saves the choice with the crate, so `gate`, `enable`, `report` and
  `go` compare objects regardless of key order too; `--no-ignore-key-order` undoes it (#352, #409 by @XiaoBinGan).
- `map` gives each unit without a port `analyze`'s status and lists the blocked and kept ones
  with the reason, so they no longer read as work left to port (#350, #421 by @XiaoBinGan).
- On Windows, `profile` and `go` find the project's own functions in a Node workload: Node's
  `file:///C:/...` frame URLs kept the slash before the drive letter, so no frame matched the
  project root and `go` stopped with `no hot function to port` (#407, #408 by @Momentum96).
- `app record` and `app replay` fail with `port <port> is already in use` before spawning a server
  on an occupied port and check whether the child exited before treating the port as ready (#326, #395 by @brixtonpham).
- `Err("Outer+Inner: message")` in a C# port throws the nested exception the recording names,
  like `Acme.Parser+ParseException`, instead of falling back to `InvalidOperationException` (#363, #423 by @draarivpatel-ui).
- Recording again removes the cases the last recording wrote and this one did not (an input that
  was removed or renamed, or a case that timed out), for CLIs and in `http/`, so replay no longer
  compares against them. Cases added by hand are kept and named in the output, as are the files
  a kept case reads through `fs.base`; switching between a CLI and `--http` removes nothing (#329, #420 by @puretechteam).
- `app record --http` and `app replay` stop the whole server when it was started through a wrapper
  (`npm start`, `sh -c`, a `.bat` file): every process it started, waiting until all are gone.
  Ctrl-C during `app record --http` still stops the server too.
  The real server used to keep running, so the next run met it on the port and a replay could
  pass against it (#325, #419 by @puretechteam).
- `record`, `fuzz`, `diff` and `bench` pass `--experimental-strip-types` to Node 22.6 to 22.17 (and
  23.0 to 23.5), which only strip TypeScript types with that flag, so TS units no longer fail with
  `ERR_UNKNOWN_FILE_EXTENSION` on Node versions `doctor` accepts (#340, #418 by @puretechteam).
- `app record --http` and `app replay` find a server that listens only on `::1` (a `localhost`
  bind can get IPv6 only) and send its requests there, instead of waiting 60 seconds and failing
  with `did not listen within 60s` (#327, #417 by @puretechteam).
- `app record --db-reset` and `--db-dump` run in the folder a CLI case runs in, as they already did
  for servers, so a database the app keeps next to it is the one reset and dumped, and the
  repository's own copy is left alone. Scripts they name by a relative path with a script
  extension (`reset.py`, `"my scripts/seed.sh"`, `< schema.sql`) still come from the repository;
  output redirects (`> dump.sql`, also unspaced) stay in the case's folder, and here-document
  bodies and `#` comments are left as written. Quotes, line continuations and `( )` blocks are
  read as sh and cmd read them (#324, #416 by @puretechteam).
- `bridge` types Go `uint64` and `uint` as `u64` and `uintptr` as `usize` in `port.rs`, alone or as
  slice items. They were `i64`, so a result above `i64::MAX` could not go back to Go and failed
  `diff` (#357, #414 by @AyhamJo7).
- Docs: the FAQ says how each language reads an error type (#387), the MCP `analyze` and `fuzz`
  descriptions name every language (#392), the risks table lists only what `analyze` detects
  (#424) and how readiness, priority and Start here are scored (#436), by @XiaoBinGan; the
  `shadow --out` help gives each language's default (#401) and the Spanish, Italian and German
  tables gained Kotlin and PowerShell (#396, #399, #400), by @hkhkkh; `enable` help and docs name
  PowerShell (#441) and the Russian and Korean READMEs explain Gradle and Kotlin detection (#442,
  #443), by @Papito084; the German, French and Portuguese READMEs got the same (#410 by @lyn1dev,
  #415 by @sniwas, #411 by @P-r-e-m-i-u-m); CONTRIBUTING lists the missing-folder tests (#391 by
  @NYeswanth08); and the site moved to rust-anything.com with every translated languages table
  brought up to date.

## 4.0.0 (2026-11-24)

- A documentation site at [rust-anything.com](https://rust-anything.com): the README, the guides
  and the real-world ports in 18 languages, with search, falling back to English for pages not
  translated yet. The README links it, and the project has a Discord.
- Python `bytes`, `bytearray` and `memoryview` hints become `Vec<u8>` in the port, and the PyO3
  bridge takes any of the three and returns `bytes` without going through JSON (#370, #381 by
  @Lewandox).
- An integer default on a Python `float` parameter (`def f(x: float = 1)`) types as `f64` instead
  of failing the bridge (#380 by @d0ukan).
- `doctor` checks `adb`, which Android recording needs (#308 by @XiaoBinGan).
- `analyze` refuses a folder that does not exist (#294 by @AyhamJo7), and `analyze --lang` for a
  language the folder does not hold is an error that names the language it found and why any
  files were left out, instead of an empty plan with exit 0 (#345, #385 by @puretechteam).
- `analyze` lists distinct lines as a risk's samples, so several hits on one line no longer hide
  the next location (#347, #382 by @puretechteam).
- `map` says when no unit was found (#296 by @AyhamJo7), refuses a file instead of printing an
  empty map (#307 by @XiaoBinGan), and refuses `--write` with `--json` instead of printing JSON
  and writing nothing (#343, #383 by @puretechteam).
- `diff`, `disable`, `report` and `shadow` on a missing folder say to run `bridge` first (#306 by
  @P-r-e-m-i-u-m, #302 by @Kiddo4993).
- `app record` joins example commands wrapped with a trailing `\`, so a curl example split over
  lines becomes its request (#328, #384 by @puretechteam).
- Parsers: C integer specifiers in any order (#374), Java wildcards named as wildcards and still
  refused (#375), Java C-style array parameters keep their dimensions (#378), phpdoc types that
  contain a space (#376), and YARD `@param` tags in either order (#377), all by @XiaoBinGan.
- HTTP recording treats only two hex digits after `%` as an escape (#298 by @XiaoBinGan).
- `bench` for Go says how much slower instead of "1.0x slower" (#299 by @XiaoBinGan), the card
  never prints a non-zero fallback rate as 0.0% or a partial one as 100.0% (#304 by
  @puretechteam), and `report` leaves out the Risk guide when no unit has a risk (#320 by
  @puretechteam).
- The workflow skill's description names Kotlin, PHP, C# and PowerShell, so agents also pick it
  for those ports (#280, #313 by @athrvd77).
- Docs: an Indonesian README (#295 by @agusmakmun); the PHP and C# unit bridge in Traditional
  Chinese (#316 by @XiaoBinGan), Portuguese (#318 by @XiaoBinGan) and Vietnamese (#379 by @tlq5l);
  the Russian README brought up to date (#319 by @onlykushalll); the PHP wrapper and the `.Rust`
  namespace explained (#317), PowerShell named in the descriptions (#312) and the plugin directory
  listing updated (#315), by @XiaoBinGan; the runtime versions `doctor` checks and `app replay`'s
  default timeout documented (#321, #322 by @puretechteam).

## 3.4.0 (2026-11-23)

- PowerShell units (#209). `analyze` reads `.psm1` modules, `.ps1` scripts and `.psd1` manifests,
  follows `Import-Module`, `using module` and dot-sourced files, and adds notes on implicit output
  and array unrolling, case-insensitive comparison and implicit conversions. `bridge` takes the
  functions a module exports (`Export-ModuleMember`, wildcards included) with `[string]`, integer,
  `[double]`, `[bool]`/`[switch]`, array, `[hashtable]` and untyped parameters, and writes
  `ps/<crate>.ps1`: each function with its original `param()` block, calling the Rust library
  through P/Invoke methods that Reflection.Emit declares at load time, so only `pwsh` 7.4+ is
  needed on Windows, macOS and Linux. Filters, `begin`/`process` blocks, pipeline input,
  `[scriptblock]`, `[ref]`, `$PSCmdlet` and other .NET types stay in PowerShell with the reason.
  `record`, `diff`, `bench` and `gate` run a generated `pwsh` driver; a result is what
  `$r = f ...` holds, and `Write-Host`, warnings and non-terminating errors are recorded as
  `output`. `enable` dot-sources the wrapper after the module's last function, so its own callers
  get Rust too; `disable` restores the file byte for byte. `doctor` checks `pwsh`, and `profile`
  says to time one `pwsh` start first. Each call costs about 0.1 ms of PowerShell-side encoding on
  an Apple M4, more with arrays and hashtables: a port pays off only for functions that do more
  work than that, and never for the start-up of a shell per command.
- Generated JSON dispatchers read `$num` markers (NaN, the infinities, -0) inside an optional list
  of floats (`Option<Vec<f64>>`), which failed with "invalid type: map, expected f64".
- `doctor` checks that PHP has the `FFI` extension loaded (`php -m`), not only PHP 8.0+
  (#240). When `FFI` is missing, the PHP line says so with how to enable or install it, and stays
  optional so the report does not fail.
- `profile` says when the time goes to child processes, not code (#208). Time under Node's
  `execSync`, `execFileSync` and `spawnSync`, and under Python's `subprocess` calls and
  `os.system`, is a new "Child processes" section and a `child_processes` field in `--json`
  (command, file, line, function, ms, share; left out when empty), with the advice to keep one
  long-lived process open, batch the commands, or call the API directly; `child_pct` gives the
  total. A hot function that waits gets its own `child_pct`, and from half its time that advice
  instead of "port it"; `go` passes over such a function, says why when `--function` names it,
  and stops when waiting is half the run or more (`--function` still names a function that does
  not itself mostly wait). A function's `child_pct` counts only waits known to happen under it:
  a helper shared by several callers, or a recursive call, does not pass its waits to every
  caller. `child_pct` for the run also counts waits that no user function owns (a library's
  timer callback); Python waits count only in the interpreter's own `subprocess` and `os`
  modules, not a dependency's file of the same name; `go` looks past the 25 rows the report
  shows; an executable named on its own (`execFileSync("/opt/My Tools/worker")`, an argv list)
  is shown whole.
- `profile` and `go` judge each hot exported function with the rules `bridge` applies. A hot
  function `bridge` keeps in the source language (one taking a callback, typed in TypeScript or
  in a sibling `.d.ts`; a Python generator) was advised as "port it", and `go` picked it and
  stopped with "every export ... must stay in TypeScript/JavaScript" (or Python). `profile` now
  says why `bridge` keeps it (a new `js_only` field in `--json`), and `go` passes over it to the
  next hot function that can cross, or says none can. `go --function f` names `bridge`'s reason for
  such a function and, when two hot functions share the name, takes the one that can cross; the
  functions `go` leaves in the original keep `bridge`'s own reason in `rust-anything.json`
  instead of "not hot in the profiled run"; `profile` reads and judges each hot file once.
- Python ports can raise the original's own exception classes: `Err("sqlparse.exceptions.SQLParseError: msg")`
  imports `sqlparse.exceptions` and raises `SQLParseError("msg")`, and any built-in exception goes by
  its name (`Err("FileNotFoundError: msg")`), not only the twelve the bindings matched before. A
  name that is no `Exception` subclass still gives `ValueError` with the whole message. `diff`
  compares exception classes, so a library with its own error class could not match before;
  `diff` now keeps the original's packages importable (put first on `sys.path` as `record` does,
  not imported), as they are in the app.
- `bridge` no longer refuses a Java, Kotlin or C# file because of an overloaded method. Every
  overload of a name is kept in the original (the bindings name each export by its name
  alone), but the duplicate-name check counted each kept overload, so the unit failed with "`pad`
  is defined twice ... rename one of them" while `analyze` listed it as ready. An overload set
  kept in the original is now one name in one file, also when `--keep` names it; other kept
  functions that share a name still fail the check. C# blocked only the later overloads and
  offered the first one for porting; it now keeps them all, as Java and Kotlin do, so `analyze`
  stops counting it as bridgeable, and it tells overloads apart by class: `Json.Parse` and
  `Xml.Parse` in one file are no longer called overloads (`bridge` still refuses them as one name
  defined twice). The same overloaded name in two files of one unit is still refused.
- Fixes from new contributors, each with a test:
  - `/*` inside a `//` comment no longer hides the Gradle dependencies after it (#222 by @XiaoBinGan).
  - The second `<script>` block of a `.vue`, `.svelte` or `.astro` file keeps its line numbers (#259 by @XiaoBinGan).
  - A huge `RUST_ANYTHING_COMMAND_TIMEOUT`, `RUST_ANYTHING_CASE_TIMEOUT` or `fuzz --time` is rejected or ignored
    instead of panicking (#254, #278 by @XiaoBinGan).
  - The coverage line never rounds 999 of 1000 lines up to 100% (#283 by @XiaoBinGan).
  - The card and `clean` print values just under a unit boundary in the next unit, such as `1.0 ms`, not
    `1000.0 µs` (#221, #253 by @XiaoBinGan).
  - Plans and `record` say "1 line", "1 unit", "1 case" and "1 export" (#282 by @XiaoBinGan, #284 by @tridev-tej).
  - A wasm port switches on through its wrapper (#205 by @XiaoBinGan), and a Python float subclass is recorded as its
    float value (#203 by @fullfud).
- Docs: every CLI flag and MCP parameter is described, and `--help` no longer calls the tool TypeScript-only
  (#228, #236, #250, #258 by @XiaoBinGan); the FAQ names the two timeout variables (#230 by @Kiranpjk); CONTRIBUTING
  lists every test file and what CI installs (#232 by @XiaoBinGan, #244 by @MikeFTV); the Spanish, Italian, French
  and German READMEs describe the PHP and C# unit bridges (#234, #235, #251, #252, #276, #277 by @XiaoBinGan).
- Thanks to @OnurrUgur (#206, #211, #212, #255), @fullfud (#203, #207), @XiaoBinGan, @tridev-tej, @ege-arhan (#224),
  @Kiranpjk and @MikeFTV: 32 contributions from 7 people since 3.3.0.

## 3.3.0 (2026-11-22)

- `go` keeps the file's other classes in the original as well as its other functions. It kept
  only functions, so porting `get_close_matches` from `difflib` also bridged `HtmlDiff`, and
  `diff` and `gate` could not pass on stubs the task said to leave alone.
- Generated Python bindings allow `clippy::too_many_arguments`: a function or method with many
  parameters made `gate` fail on rust-anything's own `lib.rs`.
- `go` takes the repository root as its first argument, as `profile` does
  (`rust-anything go . -- node bench.mjs`); `--root` still works.
- `docs/STATUS.md`'s table of which command covers which language (XiaoBinGan, #201) has rows
  for C++, Swift, Dart, PowerShell, CUDA and Assembly (whole apps only, no adapter yet), from
  his audit in #200.
- PHP units cross into Rust: `bridge` no longer refuses them. A PHP unit's top-level functions
  (namespaced or global) with scalar, string, list and assoc-array parameters get a JSON
  dispatcher crate and `php/<crate>.php`, which redeclares each function in its namespace with the
  original parameters and calls the Rust library through `ext-ffi`. `record` runs the original
  under a generated `driver.php` (after `vendor/autoload.php` when present; omitted middle
  arguments are passed by name so their defaults apply), `build` puts the library beside the
  wrapper, and `diff` and `bench` call it through the wrapper. Results are compared as PHP values
  (int and float, key order, `[]` and `{}` as PHP sees them), exceptions by class, printed output
  too. Static methods, classes, object-typed parameters or returns, references, variadics,
  callables and generators stay in PHP with the reason; `shadow` and `--batch` refuse PHP units.
  A bare `array` parameter or return now gives way to its phpdoc type (`list<float>` is
  `Vec<f64>`), and an undocumented one is a `serde_json::Value`, since it may be a list or a map.
- Real-code run: PEAR `XML_Util` 1.4.5 behind a facade of seven top-level functions, PHP 8.5.12:
  1,838/1,838 recorded cases, gate passes; through the JSON bridge every function is slower than
  PHP (0.09x geometric mean on a busy machine), as `bench` reports
  (`demo/real-world/php-xml-util-rs`, `docs/real-world-languages.md`).
- C# units can be bridged. `bridge` takes the public static methods of a unit's public classes
  and generates a JSON dispatcher over the C ABI (`Kind::Ffi`) plus `cs/<Lib>.cs`: the same
  classes and signatures (defaults kept) under `<namespace>.Rust`, each calling Rust through
  P/Invoke. Arguments may be scalars, strings, arrays, lists, string-keyed dictionaries, nullable
  values, and records or plain classes from the project (public auto-properties, no constructor
  arguments), which cross as JSON objects. Generic, `ref`/`out`/`in`, `params`, overloaded and
  async methods, and `decimal`, `char`, `ulong`, `object`, delegates, tuples and spans stay in
  C# with the reason. `record`, `diff` and `bench` build a console driver with `dotnet build`
  from the owning project's sources and package references, call each method by reflection, and
  compare results as typed JSON, exceptions by type and `Console.Out` output. An input that does
  not convert to a parameter type (a `long` for an `int`) is not recorded. `build` copies the
  library into `cs/`. `shadow` and `--batch` refuse C# units with the reason. Verified on
  Google.Protobuf 3.29.0's `CodedOutputStream.ComputeSize.cs`: 16 methods, 2,941/2,941 with two
  lone-surrogate strings listed in `known-diffs.jsonl` (a Rust `String` cannot hold them), gate
  passes. Calls cost 0.56-3.3 µs, so these 29-87 ns functions are 0.03x as fast through Rust.

## 3.2.0 (2026-11-22)

- Python `record --from-tests` keeps the calls that pass arguments by keyword where Python does
  not bind them by position: keyword-only parameters (`def f(x, *, flag)`) and an argument named
  after a skipped default (`f(x, fill='*')`). They were dropped from `test-inputs.jsonl`; they
  are now written with a `kwargs` object, which the driver already replays.
- Python `diff` and `bench` pass keyword arguments to the Rust bindings under the bindings'
  snake_case names (`scaleBy=10` as `scale_by=10`); a keyword-only parameter named in camelCase
  failed every case with `TypeError: unexpected keyword argument`. A Python mismatch shows its
  keyword arguments after the positional ones, as Ruby's does, so a `known-diffs.jsonl` entry
  for `f(x)` no longer explains `f(x, flag=True)`.
- JS/TS `record --from-tests` encodes the captured arguments with the codec `record` and `diff`
  use, instead of a copy of it that had fallen behind. A `Buffer` was captured as a `Uint8Array`
  (so `b.toString('hex')` recorded `"104,105"`), a `Float64Array` or other typed array as an
  object with numeric keys, and an object shaped like a marker (`{ $date: 'x' }`) was replayed as
  a `Date`. A call is now left out, as one that passes a function or a cycle already was, when an
  argument is a RegExp, an Error, a `URL`, an `ArrayBuffer`, a boxed primitive or an object with
  `toJSON`: those were captured as `{}`, their own fields or their `toJSON` result, which replay
  passed as a different value. A class instance is still captured as its own fields.
- `analyze` judges each export with the same functions `bridge` uses. It had its own copy of
  the rules and put units in `start_here` that `bridge` then refused ("every export ... must
  stay in TypeScript/JavaScript"). The copy missed three of them: a JS unit's sibling `.d.ts` (a
  callback declared there), a class method or constructor that takes a function, and a type
  alias such as `type Pat = RegExp`. Such a unit is now `caution` and left out. Both commands
  share `bridge::ts_functions` and `bridge::class_reason`, so in Python, Ruby, Java, Kotlin and
  Go `analyze` now also checks class methods.

## 3.1.0 (2026-11-22)

- `go` runs `bench` after gate and switches a unit on only when it is not slower as its callers
  call it; otherwise it stops at `slower` with the measured factor and where the speed is (the
  batch class to call from the loop, or the caller to port with it). A wasm port called once per
  item from a JS loop was 7.6x slower than the JIT, and `go` had switched it on. `go` also runs
  `refresh` before building a crate with batches, so a `<Name>Index` the agent writes is used.
  Both found by running `go --agent claude` on a TS fixture (`tests/fixtures/go-search-ts`).
- wasm builds write `pkg/package.json` with `"type": "commonjs"`: inside a `"type": "module"`
  project Node loaded wasm-bindgen's CommonJS output as an ES module and `diff` failed.
- `profile` batches over the innermost loop: with nested loops it named the outer loop's
  variable (`--batch score:query`) instead of the one that runs over the items.
- README: "Only the slow part" in all 20 translations. Website: "Only the slow part" and
  "Switch on and off" pages (English).

- `go`: the hot-path loop in one command. `rust-anything go --agent claude -- python3 app.py`
  profiles the workload, picks the outermost exported function of a portable unit that takes
  arguments (bridged with `--batch` where `profile` advises it; `--function` picks another),
  bridges it alone into `rust/<function>-rs`, records generated cases plus the calls the workload
  makes, writes `TASK.md`, and hands the port to the agent (`claude`, `codex`, or any command
  reading the prompt on stdin, with up to `--rounds` turns that get the failing cases back). It
  then builds, diffs and gates, and switches the unit on with `enable` only when every case
  matches and gate passes. Without `--agent` it stops at the task; run it again after porting and
  it keeps every finished step. Also an MCP tool.
- `enable` and `disable`: switch a TS/JS or Python unit on in place, for every caller, with one
  marked block in its original files that rebinds the ported functions to the Rust module (no
  import changes, no absolute paths); `disable` removes exactly those lines. The unit's
  `RUST_ANYTHING_UNIT_<NAME>=original` or `RUST_ANYTHING_MODE=old` keeps the original for a run,
  and `record`, `diff`, `bench` and `fuzz` set it for the original's side. `enable` refuses
  while recorded cases differ (`--force`). Every switch is listed in one place,
  [Switch a port on and off](docs/how-it-works.md#switch-a-port-on-and-off). MCP tools too.
- `report`: `report/REPORT.md` and `report/card.svg` for a pull request or README, in the v3
  card's light style: the unit, recorded cases matched (`diff`), speedup with the call included
  (`bench`), fallback rate, on or off, and the machine with its core count. MCP tool too.
- One build cache: ports and bridges build into one cargo target folder (`CARGO_TARGET_DIR`, else
  `rust-anything/target` in the user's cache folder), so dependencies compile once. A package
  name belongs to one crate folder there, so a second crate with the same name builds in its own
  `target/` and cannot replace the first one's library; libraries are copied to each crate's
  `target/release`. `clean` removes the folder (`--dry-run`, `--force` for a `CARGO_TARGET_DIR`).
  Front doors keep their own `target/`.
- `profile` reports `portable`, `params` and the `batch` spec per hot function, and its workload's
  stdout goes to stderr, so the MCP `profile` tool no longer writes the workload's output into
  the protocol stream.

- Python: `__all__` was ignored when an earlier top-level statement held no assignment (a
  docstring or an import, as in most modules), so `analyze`, `bridge`, library ports and
  `profile` took every name without a leading underscore: names left out of `__all__` were
  bridged and underscore names listed in it were dropped. `__all__` is now read after such
  statements, with or without a type, follows `__all__ += [...]` and a later `__all__ = [...]`,
  and reads prefixed strings (`r'name'`). An `__all__` built or changed any other way
  (`+ other.__all__`, `sorted(...)`, `__all__.extend(...)`, inside an `if` or `try` block) falls
  back to the names without a leading underscore rather than a partial list. Functions and
  classes a module's `__all__` leaves out are no longer bridged.
- When `build` of a Ruby bridge fails with rb-sys's `Stable API is needed but could not find a
  candidate` and the Ruby rb-sys used (`RUBY`, else `ruby`) is older than `doctor`'s 3.0, the
  error now ends with that Ruby's version and `doctor`'s install command (macOS's system Ruby is
  2.6), instead of only rb-sys's hint to enable `stable-api-compiled-fallback`.

## 3.0.0 (2026-11-21)

- `package` makes a whole Node CLI installable: pointed at a front door (`rust/app`), it lays out
  a main npm package whose command runs the front door binary from `<name>-<platform>` (macOS
  arm64 and x64, Linux x64 and arm64 with glibc, Windows x64), with the original as a dependency
  pinned to the exact recorded version for every run the port hands back. A Node launcher runs
  the binary (or the original where no binary fits, or with `RUST_ANYTHING_MODE=old`); outside
  Windows a postinstall script puts the binary in its place, so a covered run starts no Node.
  `--bin` names the commands, `--original <package>@<version>` the original when it is not in
  the repository's `node_modules`. A generated workflow builds and packs every platform.
- Front doors find the original next to themselves when installed: inside `node_modules`, the
  generated `original.rs` resolves `node_modules/...` from `RUST_ANYTHING_ORIGINAL_BASE` (set by
  the launcher) or the nearest folder above the binary, before the repository it was built in.
  The Prettier and ESLint front doors carry the change.
- The ESLint port on npm as `eslint-rs` (ESLint 10.15.0; macOS and Linux binaries, Windows runs
  ESLint itself), the Prettier port packaged the same way as `prettier-rs` but not published, and
  `.github/workflows/ports-npm.yml`, which builds both front doors on every platform, packs them
  with `package`, and checks the Linux install against the originals.
  Installed from their tarballs on macOS arm64: `prettier-rs` replays 17,224/17,224 recorded runs
  at 7.9% fallback, through the binary and through the launcher; `eslint-rs` replays
  10,492/10,585, the 93 others printing ESLint's own install path, as ESLint 10.15.0 run from the
  same install does (`docs/packaging.md`). The Prettier front door's `Cargo.lock` now lists
  `ignore`, which `--locked` builds needed.

- Prettier demo: about 75 differences from Prettier 3.6.2 outside the recorded corpus, found by
  differential fuzzing, mutation testing and a Doc-level comparison, are fixed or handed to
  Prettier. 355 new cases and the checks are in `demo/real-world/prettier-rs/equiv`. The
  recorded corpus now runs 15,861 of 17,224 cases fully in Rust (7.9% fallback, was 15,837 and
  8.1%).
- `package` (CLI and MCP tool) lays out a gated port as packages end users install, and writes
  files only: PyO3 ports become a maturin project (an abi3 wheel importable under the original's
  module name), napi ports the napi-rs per-platform npm layout (a main package with
  `optionalDependencies` on `<name>-<platform>`, a loader that falls back to the original JS where
  no binary fits), wasm ports one npm package. PyO3 and napi ports also get a GitHub Actions
  workflow building macOS (arm64, x86_64), Linux (x86_64, aarch64) and Windows. Installed from
  their packages, `demo/fuzzy-napi` and `demo/fuzzy-rs` pass 2000/2000 recorded cases and
  `demo/fixtures/python-textkit-rs` 1144/1144 (`docs/packaging.md`).
- `fuzz`: a live differential test. It generates fresh inputs from a new seed (the record
  generator, skipping inputs already recorded), runs them through the original and the built
  port, and reports the mismatches the recorded cases missed. `--cases N` per function, `--seed S`
  (random by default and printed, so a run replays), `--time SECS` for rounds until the budget is
  spent, and `--keep` (`--keep=all`) appends the mismatching (all) fresh cases to `cases.jsonl` so
  the next `diff` and `gate` check them. Works wherever `record` and `diff` do on this machine:
  TS/JS, Python, C, Go, Ruby, Java and Kotlin. Also an MCP tool.
- `record --pin-clock` (TS/JS with the napi bridge, Python): units that read the clock or random
  numbers can be recorded. While pinned (`pinned.json`, until `--no-pin-clock`), record, diff,
  fuzz and gate run with `RUST_ANYTHING_NOW_MS`, `RUST_ANYTHING_SEED` and `TZ=UTC`; `Date.now()`,
  `new Date()`, `Date()` and `Math.random` (`time.time`, `datetime.now`, `date.today` and the
  `random` module) return that instant and a mulberry32 sequence restarted at every case. The port
  reads the same values from `src/port/pinned.rs` (`now_ms()`, `random()`, `getrandbits()`,
  `randbelow()`), written by the first `--pin-clock`. Recordings without the flag are unchanged.
- `analyze`: reads of the clock and random numbers (`Date.now()`, `new Date()`, `Math.random`,
  `performance.now()`; `time.time`, `datetime.now`, `random.*`, `uuid4`) are a new low-severity
  risk, "Clock and random numbers", whose advice points to `record --pin-clock`.
- C bridge: structs of scalar fields cross by value, as parameters and returns (ffmpeg's
  `AVRational av_mul_q(AVRational b, AVRational c)`). The struct is read from the project's
  headers (`typedef struct ... Name;` or `struct tag`), is a `#[repr(C)]` struct at the crate root
  (`crate::AVRational`), and is an object of its fields in cases and recorded results. Structs
  with a pointer, array, bit-field or nested struct field stay in C.
- C bridge: a `char **` / `const char **` out-parameter that the function points into a string
  argument (`av_strstart(str, pfx, &ptr)`, `strtol`'s `endptr`) is recorded as the offset into
  the first `char` string or buffer parameter, and is `Option<&mut Option<usize>>` in the port.
  In cases, give its starting offset, `true` for a `NULL` start, or `null` for a `NULL` pointer.
  A `**` the function advances as its own string (`av_get_token(const char **buf, ...)`) still
  stays in C, as does anything returning memory it allocates.
- `record` (C): generated cases give struct parameters objects of their fields (zeros, ones,
  minus ones, each field's minimum and maximum, each field zero with the others one, and small
  random values) instead of values that were recorded as `TypeError`s, and `char **`
  parameters `true`, `null` or offset 0.
- `diff` (C): a case where the original returned or wrote a pointer outside its arguments (read
  past a string, say) is undefined behavior like a crash, and any answer of the port passes it.
- Case study: the ffmpeg ports add `av_mul_q`, `av_div_q`, `av_add_q`, `av_sub_q`, `av_d2q`,
  `av_nearer_q`, `av_q2intfloat`, `av_rescale_q`, `av_rescale_q_rnd`, `av_strstart` and
  `av_stristart`; 226,447/226,447 recorded calls, gate passes on all 10 crates.
- `diff` (C): a case the original recorded as an error (an argument ctypes could not convert)
  passes when the port gives the same error, instead of always failing.
- Contributors: `mise.toml` pins the toolchains CI uses, and `hk.pkl` runs the secrets check,
  `cargo fmt` and `cargo clippy` before each commit (suggested by u/touristtam on Reddit).
- `setup --no-backup`: changes settings files in place without saving a
  `<file>.rust-anything.bak` copy first.
- `record`/`diff` (TS/JS): plain data shaped like a marker (`{"$date": ...}`, Mongo extended JSON)
  is kept as data instead of being read as a Date, undefined or bigint, and a marker key next to
  other keys is ordinary data. Write such an object in `--inputs` as `{"$object": {...}}` (#121).
- `record`/`diff` (TS/JS): typed arrays other than `Uint8Array` (`Float64Array`, `Int32Array`,
  `Uint8ClampedArray`, ...) are recorded with their kind, so a port returning the wrong one
  fails (#122).
- `app replay`: lines compared in any order are paired by value within `--float-tolerance`, not
  by sorted position (#123, #125 by @sameermankotia).
- `analyze` (C): a unit depends on what its own header includes, so `a.c` that reaches `b()`
  through `a.h` waits for `b.c` (#126).
- README: right under the tagline, it now says the tool doesn't translate code (your agent or you
  write the Rust) and what PHP and C# support today. From a new-user QA review of the README by
  [Mashhood Ali](https://github.com/MASHHOOD2019), an independent AI evaluation and QA specialist
  who tests products and docs the way a new user would ([LinkedIn](https://www.linkedin.com/in/mashhood-ali-514862296)) (#118).
- `app record --fresh` works for CLIs: every case starts from a snapshot of the given files or
  folders (kept in `app-cases/files/`; a path ending in `/` gives its contents, so a whole project
  can be the working directory), written files are what differs from it, and files a case
  removes are recorded in `<case>.removed` and compared on replay. An `--inputs` case can also
  `"remove"` files of the snapshot before it runs. `--fresh` alone no longer implies `--http`.
- Front doors built by rust-anything find the original when `rust/` is a symlink to a folder
  outside the repository (`RUST_ANYTHING_REPO` is set at build time).
- Case study: ESLint 10.15.0 behind a Rust front door, 90 rules (`eslint:recommended` and 26
  more), 10,585/10,585 recorded CLI runs at 3.6% fallback, gate passes on `eslint-stdin-rs`
  (`demo/real-world/eslint-rs`, `docs/real-world.md#eslint`).
- `bridge` and `analyze` read CommonJS exports: `module.exports = { a, b: c }`,
  `module.exports.a = a` and `exports.a = a`, for functions declared in the file. ESLint (and
  most Node code before ESM) exports this way, so its units showed no functions to bridge.
- The `timestamps` normalizer also matches JavaScript's `Date#toString()`
  (`Sat Nov 21 2026 01:30:12 GMT+0300 (...)`). ESLint's HTML report stamps its time that way:
  the two recording runs differed only in the seconds, so only the seconds became a wildcard and a
  replay ten minutes later failed.
- Case study: ffmpeg's libavutil (n7.1), 10 units, 135,773/135,773 recorded calls, gate passes
  on each (`demo/real-world/ffmpeg-rs`, `docs/real-world.md#ffmpeg`).
- C bridge: pointer parameters cross it with the original signatures. A `const` byte pointer
  followed by an integer is a buffer of that length (`&[u8]` in the port); a byte pointer the
  function writes, paired with the next integer or one named like a size, is `&mut [u8]` and its
  contents after the call are recorded; a mutable pointer to one scalar is `Option<&mut T>` and
  its value after the call is recorded; a returned pointer into a parameter is the offset into
  it (`Option<usize>`). In cases, buffers are hex text (or a size, for that many zero bytes) and
  length parameters are left out. Typedefs of scalars and enums resolve through the project's
  headers. Found porting ffmpeg's libavutil, whose APIs all take pointers.
- C bridge: a port can take a `const char *` as `Option<crate::CChars<'_>>` instead of
  `Option<&[u8]>`: the bytes are read as the port goes, without the `strlen` the slice needs
  first. Change the parameter's type in `port.rs` and run `refresh`; `lib.rs` defines `CChars`
  (an iterator over the bytes, with `peek` and `to_bytes`) only when a port uses it. On short
  words the two `strlen` calls cost more than ffmpeg's whole `av_strcasecmp`; with `CChars` the
  port went from 0.23x to 0.68x of C's speed, `av_stristr` from 0.44x to 1.4x.
- `record` and `bench` for C: a folder holding a header named like a C standard one (ffmpeg's
  `libavutil/time.h`) is passed with `-iquote`, so `<time.h>` stays the system's; flags in
  `CFLAGS` are added (`-DHAVE_AV_CONFIG_H`, `-I<tree>`).
- `build`, `diff`, `bench`, `shadow`, `gate`, `refresh` and `record` take the crate path as
  given and make it absolute: `rust-anything build .` on a C crate failed, since the compiler and
  cargo run in a scratch folder.
- `analyze` for C: files under a CPU-architecture folder (`x86/`, `aarch64/`, `arm/`, ...) stay
  in C; `goto` no longer marks a unit blocked as dynamic code; `#include "libavutil/x.h"`
  resolves when the folder analyzed is `libavutil` itself, so its `tests/*.c` count as tests; a
  unit with no bridgeable export gets a note about the C bridge instead of the JS one.
- `gate` for C: the size check counts the project functions the ported functions call, since the
  port does their work too.
- C `char` parameters are `c_char` in generated code (signed or unsigned as the platform's C
  `char`), not `c_schar`.
- `doctor` on Windows: a missing `cargo` gets the C++ Build Tools, then
  `winget install Rustlang.Rustup`, instead of the `sh.rustup.rs` script, which needs a Unix shell.
  The Build Tools come first because winget runs `rustup-init -y`, which skips them with a warning.
  The Build Tools fix also adds the C++ workload (and the ARM64 tools on Windows on ARM): without
  `--add`, winget installs them with no compiler, linker or Windows SDK. Since winget adds nothing
  to Build Tools already installed, the fix also says how to add the workload by hand. A fix of
  several commands prints one per line.
- `analyze --whole-app` lists a library once when the code imports it under one name and the
  manifest declares it under another (`yaml` and `PyYAML`, `androidx.room` and
  `androidx.room:room-runtime`, `active_support` and `activesupport`): names the crate table
  resolves to the same row are one dependency. The JSON keeps `name` (the manifest's spelling
  when declared) and adds `names`, every spelling; `declared` is true if any of them is, and
  `used_by` counts each unit once. The Markdown plan shows the other spellings next to the name.
  Names the table does not know stay separate.
- `analyze --whole-app` reads declared dependencies from each language plugin's own manifest
  parser instead of a second copy, so `analyze` and `--whole-app` agree, and every manifest in
  the workspace counts, not only the root's (a dependency on another package of the workspace is
  not an external one). The plugin parsers gained what only the copy had: Gradle and Maven
  comments are skipped, a Gradle declaration on the same line as `dependencies {` is read,
  requirements files follow `-r` includes and skip VCS, URL and path lines, Poetry dependencies
  count, a gem inside a `group` block is a development dependency, and `add_dependency` is read
  on any receiver. TS/JS counts `peerDependencies` and `optionalDependencies` as declared too.

## 2.1.0 (2026-11-20)

- `app record --float-file PATH=f32le|f64le`: a written file of raw floats is compared value by
  value within `--float-tolerance` instead of byte for byte, and a mismatch reports the count,
  the first index and the largest differences (#114).
- Kotlin/JVM: detection, `analyze`, bridge, record and diff for Gradle modules of top-level
  functions and `@JvmStatic` methods, through the Java bridge (#117).
- Android: `build --profile android` builds the JNI library for the NDK ABIs into `jniLibs/`,
  and `record`/`diff --profile android` run the unit under ART on a connected device; `doctor`
  checks the NDK and Rust targets (#117).
- Java: every overload of an exported name is blocked, since the reflection driver keys methods
  by name; the generated Java runtime uses plain reflection, which ART also runs (#117).
- `record`, `diff` and `bench`: the original and the port run in a temporary working folder,
  removed afterwards, so a function that writes to a path it is given no longer leaves files
  named after the generated inputs in the caller's folder (#115).
- `analyze`: Python functions with numpy array parameters (`np.ndarray`, `NDArray`) carry a new
  risk, since `record` cannot generate arrays for them yet: record the app instead (#113).
- README: the 2.0 headline says how many Prettier runs are fully in Rust (15,837 of 17,224)
  rather than only that none mismatch (#118).
- `lift`: the lifted app or library gets `rust-version` and a release profile with `lto = true`
  and `codegen-units = 1`, unless it sets them already.
- `bridge`: generated crates set `rust-version` and warn on `unused_lifetimes` and
  `trivial_numeric_casts` (so `gate` fails on them).
- `gate`: two checks that never fail it: `lockfile` warns when `Cargo.lock` is missing or out of
  date, and `advisories` runs `cargo deny check advisories` or `cargo audit` when one is
  installed.
- Skill: typed errors inside `port.rs`, Rust's `is_alphanumeric` against the original's letter
  rule, `#[expect(lint, reason = "...")]` over `#[allow]`, and `cargo test` with no tests proving
  nothing.
- `bridge --allocator rusty_alloc`: an opt-in pure-Rust global allocator for batch crates (wasm
  too), kept by `refresh` and taken by the MCP `bridge` tool. mimalloc stays the default (#112).

## 2.0.2 (2026-11-19)

- The npm package carries `mcpName`, and `server.json` describes the MCP server, so it can be
  listed in the official MCP Registry as `io.github.erkamyaman/rust-anything`.

## 2.0.1 (2026-11-19)

- `record`: string traps now include characters that languages classify differently (`²`, `Ⅰ`,
  `½`, `①`, vowel signs such as `ि`, Arabic-Indic digits and letters beyond U+FFFF), so a port
  that tests letters and digits with Rust's `char::is_alphanumeric` instead of the original's
  rule fails `diff`.
- Java demo: `slugify` in `demo/fixtures/java-text-rs` now matches Java's
  `Character.isLetterOrDigit` per UTF-16 unit, and the Java benchmark claims (3x batch) are
  withdrawn: the batch ran on 4 cores against a serial loop. Reported in #110.
- `analyze`: Python packages in a workspace match their dependencies by the normalized name, so
  a package named `core_lib` is found when another one depends on `core_lib>=1` and the port
  order puts it first.
- `setup`: a symlinked settings file (a dotfiles repo) is written at its target instead of being
  replaced by a plain file, and an existing file keeps its permissions (a `600` file stays `600`).
- `setup`: a Codex entry written as an inline table (`rust-anything = { ..., env = { ... } }`)
  keeps its other keys on reinstall, as a `[mcp_servers.rust-anything]` table already did.

## 2.0.0 (2026-11-19)

Highlights:

- **Prettier, ported to Rust.** Prettier 3.6.2 behind a Rust front door: 15,837 of 17,224
  recorded runs format fully in Rust across JavaScript, TypeScript, JSX, JSON, GraphQL, YAML,
  Markdown, CSS, SCSS and Less, and all 17,224 match Prettier byte for byte. 19x faster on JS/TS
  from the command line (Apple M4). See `docs/real-world.md#prettier`.
- **json-server, ported to a pure Rust binary**: 514/514 HTTP cases, 3.5 MB of memory at idle
  instead of 74 MB.
- **Side effects are compared**: outgoing HTTP calls, email and the database's state, per case.
- **`map`**: the whole port at a glance, and every piece whose original changed upstream.
- **Plain JavaScript gets types** from JSDoc and `.d.ts`; **OpenCode** joins the agents `setup`
  registers.

Changed: `diff` exits non-zero when the recording is stale (it printed a warning and exited 0).

- `app record --effects http,smtp`, `--effect-env VAR=KIND`, `--db-reset` and `--db-dump`: record
  what leaves the process per case (outgoing HTTP calls, email, the database's state) and compare
  it on replay, for CLIs and servers. A rewrite that sends an email twice or writes different rows
  now fails the case even when its output matches.
- `map` (CLI and MCP tool): every unit of the original with the crate that ports it, functions
  in Rust and kept in the original, cases and last `diff`, the whole app's glue, units not ported
  yet, and every port whose original changed since it was recorded. `--write` saves
  `rust/PORT_MAP.md`; `--check` exits 1 while a recording is stale.
- Docs: what a real port takes, keeping the original's shape, keeping up with the original, and
  checking a rewrite in any language with `app record` and `app replay --build`.
- `bench` and `record` pass `--experimental-transform-types` only when Node accepts it: Node 26
  removed the option and refused to start (#99).
- `profile` keeps a Python workload script given as a relative path (`python3 bench.py`); its
  functions were dropped and the table came out empty (#101).
- `diff` exits non-zero when the recording is stale, as `gate` already refuses it, and the
  warning says "Stale recording" (#102).
- `analyze` says what a wasm-bindgen bridge needs installed, and that `--kind napi` runs with
  what Node already has (#102).
- `bridge` reads types for plain JavaScript: from a sibling `.d.ts`/`.d.mts`/`.d.cts`, then
  JSDoc `@param {T} name` (with `[name]`, defaults and `opts.field` shapes) and `@returns {T}`.
  Before, only parameters with a literal default were typed and the rest became `unknown`, so
  `record` generated mostly wrong-typed inputs (#100).
- TypeScript analysis and recording resolve path aliases against the inherited `baseUrl`,
  including when the two options come from separate tsconfig files.
- `setup` also registers OpenCode: the MCP server in `~/.config/opencode/opencode.json`
  (`mcp.servers`, the whole argv in `command`) and the workflow skill in
  `~/.config/opencode/skills/`, and `doctor` reads that entry back.
- A port of [Prettier](https://github.com/prettier/prettier) 3.6.2 behind a Rust front door in
  `demo/real-world/prettier-rs` and `docs/real-world.md`: 17,224/17,224 recorded CLI cases match,
  15,837 of them (91.9%) formatted fully in Rust and byte-identical to Prettier, the rest handed to
  Prettier per file (8.1% fallback). JavaScript, TypeScript (849 of 929 cases), JSX, JSON in
  all four flavours (995 of the 1,019 JSON cases Prettier formats), GraphQL (all 787 cases
  Prettier formats, with graphql-js's parser ported) YAML (3,309 of 3,310, with yaml's CST
  parser and yaml-unist-parser ported), Markdown (6,305 of 6,350, with remark-parse ported and
  code blocks formatted by the other ports) and CSS, SCSS and Less (all 2,004 cases Prettier
  formats, with postcss, postcss-scss, postcss-less and the value, selector and media query
  parsers ported) run in Rust, as do all 59 real repository
  files. Ported: the doc printer (`gate` 2,848/2,848), the printer on oxc's ESTree with
  comments, classes, decorators, template literals, ternaries and `prettier-ignore` (`gate`
  15,753/15,753 on `format()`), and the CLI's config resolution (`.prettierrc` JSON,
  `package.json`, overrides, `.editorconfig`, ignore files). On an M4 against Node 24: 19x faster
  per file from the command line, 7x on the median JavaScript/TypeScript file in process (18x on
  the median GraphQL file, 13x on the median YAML file, 25x on the median Markdown file, 9.5x on
  the median CSS/SCSS/Less file); per file from the command line 8.5x for style files and 15.6x
  for Markdown. No file was slower in a first run; one per language was in a second run (a one-off
  stall, 135 µs against 8.5 µs in the first).
- Glue can decline one case after reading stdin: `original::run_with_stdin(args, input)` hands the
  case and its bytes to the original; `lift` refuses while any glue still calls `original::`.
- `bridge` reads `export { a, b as c }` lists.
- Fix: with `CARGO_TARGET_DIR` set, every front door built into the same directory and replays
  ran another app's binary; the front door builds into its own `rust/app/target`.
- Fix: case and input lines nested deeper than 128 levels failed to parse; the harness and
  generated `from_json` read them without a depth limit.
- Fix: `--inputs` case names were cut to 24 characters and collided; given names keep 96.

- A port of [json-server](https://github.com/typicode/json-server) to a pure Rust binary in
  `demo/real-world/json-server-rs` and `docs/real-world.md`: 514/514 recorded HTTP cases match
  with no fallback, and six units pass `gate`. Against Node 24 on an M4: first response in 8 to
  10 ms instead of about 80, 3.5 MB of memory idle instead of 74, 2 to 4x the requests per second
  on one connection and 5 to 13x on 50; 1.1 to 1.2x on writes and on the whole list of a 10,000-post
  database.
- `app record --http --fresh <path>` copies a file or folder the server writes (its database)
  into a fresh working directory for every start, from a snapshot kept with the cases;
  `--arg <arg>` passes the original's arguments to every build too; `--pace <ms>` waits after each
  response for work a server does after answering. json-server needed all three: it rewrites its
  database on every write, and its file watcher can undo a write that follows quickly.
- `bridge --as-json T` bridges a generic the app only fills with data (`paginate<T>(items: T[])`)
  as JSON values instead of keeping it in TS.
- Fix: the HTTP front door's routes with parameters answered axum's own 400 when an escape was not
  UTF-8 (`/posts/%E0`); parameters are now read from the URI and the unit gets the request.
- Fix: `app lift` left out the crates the wired units depend on by path (shared code, other
  units), so the staged build failed; they are staged, stripped of their bindings and synced back
  with the units.
- Fix: a lifted unit that keeps generated modules (`js.rs`) got a `lib.rs` that failed
  `cargo fmt --check`: modules are now listed in the order rustfmt keeps.

- A port of [Fuse.js](https://github.com/krisk/Fuse) string-list search in
  `demo/real-world/fuse-rs` and `docs/real-world.md`: 3,414/3,414 recorded cases match, results
  byte-identical to Fuse, 32x faster on 50,000 strings (5.3x on one core).
- `gate`'s size check counts the files a TS unit imports from the repository, not only the unit.
- Batch crates with string items but other results no longer get an unused helper (clippy failed).
- TypeScript analysis and recording keep inherited path aliases when a later tsconfig base
  omits `compilerOptions.paths`.

- Faster single calls on napi: every sync function crosses the binary wire with no napi
  arguments (each argument cost about 55 ns), behind one JS wrapper instead of two;
  `serde_json::Value` parameters cross as tagged values of any shape, and errors come back in the
  wire buffer. vercel/ms per call: 0.39x to 0.56x of JS over its recorded cases, and `parse` on a
  normal string at JS speed (79 ns).

- `record --from-tests -- <test command>` runs the original's own test suite and records every call
  it makes to the unit's functions: TS/JS with any runner (Jest, Vitest, `node --test`), Python
  with pytest or unittest. On vercel/ms it captured 340 calls from 167 Jest tests, more than
  twice the 149 inputs copied by hand.
- `record` saves a fingerprint of the original unit (`recorded-from.json`); `diff` warns and `gate`
  fails when the original changed since.
- `known-diffs.jsonl` lists cases where the port is meant to differ, each with the result it gives
  and a reason. `diff` and `gate` count them as passing only with exactly that result, and `gate`
  fails on an entry that no longer differs.
- `app replay`'s report no longer carries temporary paths, so CI can commit it and fail on
  `git diff --exit-code`.
- A port of [vercel/ms](https://github.com/vercel/ms), end to end, in `demo/real-world/vercel-ms-rs`
  and `docs/real-world.md`: 975/975 recorded cases match; slower per call, 19x faster as a batch
  for `parse` (3.6x with the handover), 1.3x for `format(x, { long: true })`.
- Fix: a napi batch method with a structured parameter did not compile; crates with batch classes
  now enable napi's `serde-json` feature.
- napi batches pass strings joined: items cross as one string plus UTF-16 end offsets and string
  results come back the same way, about 2x faster each way. The JS API is unchanged.
- napi batches of numbers take their items as one `Float64Array`: `new Batch(numbers)` costs
  0.1 ms instead of 3.3 ms for 100,000 values.
- The generated `js.rs` gains `number_to_string` (JS `String(n)`, digits from serde_json's fast
  printer) and `math_round` (JS `Math.round`), tested against Node.
- `analyze` flags `Math.round`, `toFixed`, and `/i` regexes without `u` where Rust's case folding
  matches more (`ſ`, the Kelvin sign).

## 1.5.1 (2026-11-18)

- Fix ([#80](https://github.com/erkamyaman/rust-anything/issues/80)): `record` could stall for good
  when a generated input made the original run away (a trap like `2147483647` in `[w] * n`
  allocates gigabytes, a loop that never ends). Every recorder (TS/JS, Python, C, Go, Ruby, Java)
  now runs under a watchdog: a case that runs past the limit (10 seconds, or
  `RUST_ANYTHING_CASE_TIMEOUT`) stops the original, the cases recorded so far are kept, and that
  input is left out and listed. Drivers now write each case as it finishes instead of at the end.

## 1.5.0 (2026-11-18)

Twenty-two contributions from the community, Windows in CI, and a README in 16 languages.

- From @rudycelekli, 20 fixes, each with a test that fails without it:
  - TypeScript: keyword-shaped export names survive `refresh` (#57); objects with more than 255
    properties fall back to dynamic wire keys (#58); recording works from a folder with `#` in its
    path (#59); large strings with lone surrogates replay without overflowing Node's argument
    limit (#60); exact `tsconfig` path aliases beat wildcards (#61); `.mjs`/`.cjs` specifiers
    find the authored `.mts`/`.cts` (#62); `bench` awaits async exports (#63).
  - C, Go, C#, PHP, Java: a C function or parameter named `c_str` no longer breaks the bridge
    (#64); private nested Go struct fields stay out of the wire schema (#65); `go.mod` directives
    with tabs and comments are read (#66); a root C# test project's sources count as tests (#67);
    grouped PHP `use` imports keep their namespace (#68); Go packages that use cgo can be recorded
    (#69); a comment in a Java package declaration no longer hides the class (#70).
  - Whole-app and HTTP: HTTP cases sharing a name are all kept (#71); curl `--data @file` bodies
    match curl (#72); an invalid `Content-Length` is an error, not a body read until close (#73);
    Node profiles work from a folder with spaces (#74) and decode `file://` URLs (#75); re-recording
    keeps a configured port (#76).
- From @atontini: native Windows CI for the bridge tests, with Windows fixes for absolute paths in
  run commands, Python's UTF-8 output and line endings (#78). On top of it: the Go driver finds the
  Rust DLL on Windows, and the Ruby test skips there, since RubyInstaller's MinGW Ruby cannot load
  an MSVC extension.
- From @lyufeng000: README translations in Chinese (simplified and traditional), German, French,
  Japanese, Korean and Russian (#36). Turkish, Azerbaijani, Uzbek, Kazakh, Kyrgyz, Turkmen, Tatar,
  Uyghur and Ukrainian followed, every translation is marked community-maintained, and each README
  links all 16 languages.
- CI runs on Node 24. `profile` on Node needs it, since Node 22 refuses `--cpu-prof` in
  `NODE_OPTIONS`.
- A social preview image (`docs/assets/social-preview.png`) without a version or star count, so
  link cards never go stale.

## 1.4.0 (2026-11-18)

Fixes from the first round of outside issues and pull requests, and the project's community files.

- Fix ([#31](https://github.com/erkamyaman/rust-anything/issues/31)): `bridge` takes a single source
  file inside a unit (`rust-anything bridge . pkg/core.py`) and ports just that file, so a helper
  script next to the real module can stay in the source language.
- Fix ([#32](https://github.com/erkamyaman/rust-anything/issues/32)): a name defined twice in one
  unit (a wrapper in `__init__.py` and the function it wraps in a submodule, say) made one
  definition silently replace the other. `bridge` now refuses with both locations and how to
  bridge the module you want on its own.
- Fix ([#33](https://github.com/erkamyaman/rust-anything/issues/33)): Python command-line entry
  points are kept in Python instead of offered as ports: functions the
  `if __name__ == "__main__":` block (or a package's `__main__.py`) calls, and functions returning
  an `argparse.ArgumentParser`. `app front-door` takes the command line over in a whole-app port.
- Fix ([#34](https://github.com/erkamyaman/rust-anything/issues/34)): a Python parameter typed with a
  dataclass now gets real instances in recorded cases, built from the dataclass's fields (defaulted
  fields sometimes left out), instead of only `None` and shapes that can never fit.
- From @elfenomenokim: optional dataclass parameters bind as `Option` so the generated crate
  compiles (#28), and Python's whole standard library resolves as stdlib, with unknown dependencies
  named by the language's registry instead of "npm" (#29).
- Community files: CONTRIBUTING, SECURITY (with private vulnerability reporting), CODE_OF_CONDUCT
  and ACCESSIBILITY, issue and pull request templates. The README names its author up top, opens
  with the speed demo, and lists its sponsors.

## 1.3.0 (2026-11-18)

Two new languages in preview (PHP and C#), a stricter `diff`, a sturdier napi bridge, and 18
fixes from the first outside contributor.

- 18 pull requests from @rudycelekli, merged with their history: HTTP responses that end early
  or carry informational headers (#7, #8), empty recordings no longer pass (#9), float tolerance
  keeps key order (#10), own `__proto__` keys survive (#11), curl examples with a query right
  after the host (#12), TS projects without a manifest and `.mts`/`.cts` (#13), `setup` keeps
  custom MCP server options (#14), replay deadlines cover child processes (#15), colliding case
  names (#16), binary CLI cases keep both streams exactly (#17), the Rust 1.97 minimum is declared
  and checked (#18), a missing port source fails `gate` (#19), Ruby recordings are published
  only when complete (#20), JNI names with `$` and non-ASCII (#21), Go internal packages and
  versioned modules (#22), generated Go names that clash with parameters (#23), and invalid Java
  replay arguments (#24).
- PHP, in preview: detected from `composer.json` or `.php` files. `analyze` reads Composer
  packages and PSR-4 roots, resolves `require` and `use`, finds functions and public static
  methods with native and phpdoc types, flags PHP's risks (loose `==`, `/` returning floats, byte
  strings against `mb_*`, PCRE features the `regex` crate lacks, `eval`, magic methods) and maps
  common Composer packages to crates. `analyze --whole-app` finds CLIs (`$argv`, composer `bin`)
  and servers (front controllers, `$_SERVER`). `app record`, `app replay` and `app front-door`
  work on PHP CLIs and on servers run with `php -S`. Bridging PHP units into Rust (PHP FFI over a
  C ABI) comes next; `bridge` says so for now.
- Fix ([#3](https://github.com/erkamyaman/rust-anything/issues/3)): `.gitignore` files in folders
  above the repository (a `*` in a home-folder `.gitignore`, for one) no longer hide every source
  file. Ignore files are read the way git reads them: from the repository root down, and not from
  parent folders at all outside a repository. When ignore rules still exclude every source file,
  `analyze` says so instead of returning an empty plan.
- PHP's built-in server echoes a `Host` header with the port it ran on; HTTP recordings now skip
  it, like `Date`.
- Fix ([#4](https://github.com/erkamyaman/rust-anything/issues/4)): Python units bridged on macOS
  failed to link (`Undefined symbols ... _Py_IsInitialized`). The PyO3 crate now gets the same
  `build.rs` the Ruby bridge has, which lets the interpreter provide Python's symbols at load time.
  `rust-anything refresh <crate>` adds it to crates bridged before this fix.
- Fix: a Rust panic no longer passes `diff` where the original also threw. An unfinished port
  (`unimplemented!`) used to "match" every recorded error case in TS, Ruby (a panic arrives as
  `RuntimeError`), Java (`RuntimeException`) and Go (a panic where the original panicked). Python's
  driver crashed on the first `PanicException` instead of reporting it, and `shadow` let it reach
  the app. Each language now has a test that an unported crate passes no case.
- The napi bridge, after a study of napi-rs:
  - errors keep their JS class: a port's `Err("TypeError: ...")` throws a real `TypeError`, a
    wrong argument type is a `TypeError`, and a panic carries `code: 'RUST_PANIC'`;
  - async exports reject their promise instead of throwing at the call;
  - `Uint8Array`, `Buffer`, `Map`, `Set`, `Date` and `bigint` cross the bridge with the markers
    recordings use, instead of turning into plain objects or throwing;
  - a string with a lone surrogate is refused with a `TypeError` instead of silently becoming
    U+FFFD in a Rust `String`;
  - `build` replaces the `.node` (and the PyO3 module) by renaming, and `diff` refuses to run when
    the built module is older than the crate's sources.
- From Reddit feedback:
  - `analyze` refuses a compiled app (APK, JAR, .exe and the like) with an explanation instead of
    an empty plan, and warns when a folder holds only compiled files.
  - Platform-dependent C (inline assembly, `volatile`, bitfields, packed layouts, compiler
    extensions, integers cast to addresses) is a new `platform-specific` risk, and its unit is
    kept in C: a recording on this machine says nothing about the target.
  - `analyze --whole-app` recognizes Electron apps and plans the main process, keeping the web UI.
  - `gate` has a `size` check: the port fails above 3x the original's lines (plus 50).
  - README FAQ: APKs, battle-tested C, Electron, C#, and code growth.
- C#, in preview: detected from a `.csproj` or `.sln`. `analyze` reads projects and their NuGet
  packages (mapped to crates, test projects left out), resolves `using` directives to folders,
  finds `public static` methods with their types, and flags C#'s risks (`decimal`, `dynamic`,
  LINQ queries, `Task`, `lock`, `unsafe`, reflection, regex features the `regex` crate lacks).
  `analyze --whole-app` finds CLIs (`<OutputType>Exe`) and ASP.NET servers (the web SDK,
  `WebApplication.CreateBuilder`). `app record`, `app replay` and `app front-door` run built C#
  apps (`dotnet out/app.dll`). Bridging C# units (P/Invoke over a C ABI) comes next; `bridge` says
  so for now.
- Fix ([#25](https://github.com/erkamyaman/rust-anything/issues/25)): a bridge crate in its default
  place inside the project (`rust/<crate>`) was read as source, so Java `record` compiled its
  generated wrappers next to the originals ("duplicate class"). Every source walk now skips
  folders holding a `rust-anything.json`.
- Fix ([#26](https://github.com/erkamyaman/rust-anything/issues/26)): on Windows, paths handed to
  `java -cp`, `-D` library paths and the other runtimes carried the `\\?\` verbatim prefix, so
  Java `record`, `diff` and `bench` could not find their classes. Paths are now made absolute
  without it everywhere.
- Fixes found by gating every demo port ([#27](https://github.com/erkamyaman/rust-anything/issues/27)
  reported the first): the generated binary wire tripped the new
  `chunks_exact_to_as_chunks` lint (every Go and Java port failed `gate`), and on macOS the
  Python and Ruby extension's test binary failed to link; the generated `build.rs` now covers it,
  and `refresh` adds it to Ruby crates too. CI now gates all demo ports on macOS.
- CI also runs every test on macOS, and a new `tests/native.rs` builds a napi addon and a PyO3
  extension for real, loads them from Node and Python and replays the recording, so link problems
  like #4 fail CI instead of reaching users.
- A `.github/FUNDING.yml` turns on the repository's Sponsor button.

## 1.2.0 (2026-11-17)

Numeric code, already compiled code, and the edges of what a recording proves, after the first
round of feedback. rust-anything is now on crates.io: `cargo install rust-anything`.

- Float tolerance for numeric code: `record --float-tolerance 1e-9` (and `app record`) lets floats
  match when they differ by at most that share of the larger value (absolute below 1); `diff`,
  `gate`, `app replay` and the lift use it. Integers, text, structure and formatting (`3` against
  `3.0`) still match exactly. `diff --float-tolerance` tries one for a single run.
- Noise is sorted by kind: when the original's two runs disagree, `app record` reports `values`
  (now `[..]`), `order` (the same lines in another order: replay now compares them in any order
  instead of wildcarding them, so a port must still produce exactly those lines) and `lines` (a
  `...` that matches anything), by case and field. The lift's trycmd test skips `order` cases and
  says to run `app replay` in CI for them.
- Regex traps: functions in files that use regexes get extra string inputs where engines
  disagree (Turkish i, Kelvin sign, long s, joiners, non-ASCII digits and spaces, line separators,
  final sigma), in all six languages. Every string trap now also includes a dotless `ı`, a
  zero-width-joiner emoji and a non-breaking space.
- C: recording runs the library in the "C" locale, as a C program has unless it calls
  `setlocale`. It ran in the user's locale (Python sets it at startup), so `isspace` and friends
  could record a different answer per machine; the new non-breaking-space trap caught it.
- The pitch says what passing means: the Rust matches the original's recorded behavior. The
  README has a "What it can't catch" section.
- Already compiled code: `profile` and `analyze` flag Python functions compiled by numba
  (`@njit`, `@jit`, `@vectorize`, ...), Cython or JAX, and the hot functions that call them, since
  a Rust port gains little speed there.
- Go: crates no longer build a static library. Go 1.26.11 and 1.27.4 refuse to link archives
  that carry LLVM bitcode, which every Rust static library does; cgo links the shared library
  anyway. Run `rust-anything refresh <crate>` on a Go crate bridged by an earlier version.

## 1.1.0 (2026-11-16)

Whole-app ports: rust-anything now takes a TypeScript/JavaScript, Python, C, Go, Ruby or Java app
all the way to a pure Rust app, proving at every step that it still behaves the same. CLIs and HTTP
servers in all six languages, and libraries (proven end to end in TypeScript, Python and C so
far); every `app` command is also an MCP tool (`app_record`, `app_replay`, `app_front_door`, `app_wire`, `app_lift`).

- Plan: `analyze --whole-app` gives the app's shape (CLI, server or library) and entry points,
  every external dependency (imported, or declared in package.json, pyproject or
  requirements.txt, go.mod, Gemfile or gemspec, pom.xml or Gradle) with its crate and fit, the port
  order as pieces (units that import each other move together), and numbered decisions with a
  recommended answer for the user. POSIX headers and `com.sun.*` now map to their Rust
  counterparts.
- Record: `app record` runs the original on its own documented examples, an `--inputs` file and
  semantic traps (non-ASCII and emoji, negative division and modulo, overflow, float extremes,
  map order, missing files), twice; what differs between the two runs becomes a wildcard, and
  named normalizers (`timestamps`, `uuids`, `key-order`, `name=regex`) are saved with the cases.
  CLI cases are trycmd files in `rust/app-cases/` (argv, stdin, env and files in; stdout, stderr,
  exit code and files out). With `--http` (or `--port`) the command starts a server, and requests
  from the `curl` lines in its docs, `--inputs` and traps are stored in `rust/app-cases/http/`.
- Replay: `app replay` runs any build (the original, the front door, the final binary) against
  the cases, prints `passed/total` and the fallback rate, writes a report with a diff per failing
  case, and exits non-zero on any mismatch, so CI can run it. Any build can report its fallbacks
  through the file named by `RUST_ANYTHING_FALLBACK_LOG`. `--case <name>` reruns one
  failing case, the fast loop for fixing a mismatch.
- Front door: `app front-door` scaffolds `rust/app`, which owns the entry point from day one and
  hands what is not ported yet to the original, counting every fallback: for a CLI a clap binary
  that runs the original with the same argv, stdin and environment; for a server an axum app that
  starts the original on its own port and proxies to it; for a library (no `main`, no server, or
  `--library`) a Rust crate with the public API, while the original package keeps its callers.
  Replay against a fresh front door passes 100% at 100% fallback.
- Wire: after a unit passes `gate`, `app wire` adds its crate to `rust/app` and routes commands
  (`--command`), routes (`--route 'GET /users/{id}'`, `*`) or, for a library, the unit's exports
  to it, behind a kill switch, `RUST_ANYTHING_UNIT_<NAME>=original`; it writes a glue file to fill
  in once, then builds and replays. For a library it writes the unit's shadow drop-in for the
  original package to import, and shadows in every language but C (switched at build time) honor
  the kill switch.
- Lift: once the fallback rate is 0 and every unit passes `gate`, `app lift` makes it pure Rust.
  It refuses until then and lists every blocker; it works on a copy, removes the fallback path and
  the kill switches, turns each unit crate into a plain library (no `cdylib`, bindings or
  generated wrappers), runs the lift checklist (fmt, clippy, tests, every target in
  `rust/DECISIONS.md`, assets, replay in CI) and replays the pure binary, and writes the result
  back only when all of it passes. CLIs get a trycmd test that runs the cases on `cargo test`.
  The original is never touched.
- `gate` checks error paths: every place the original fails on purpose (`throw`, `raise`, an
  `error` result) needs a recorded failing case, and `port.rs` may not `unwrap`, `expect` or
  `panic!` in a function whose original returns an error, unless marked `// INFALLIBLE: <why>`.
- `record` adds the semantic traps to every function: each trap value of a parameter's type, one
  parameter at a time, next to the generated cases.
- Proved end to end on a small CLI and a small HTTP server written in each of the six languages,
  replayed with the original moved away, and on libraries (a C library lifted to one pure Rust
  crate; TypeScript and Python libraries moved unit by unit).
- The skill gains a whole-app guide (`whole-app.md`, installed by `setup`): it grills the user in
  rounds with a recommended answer for each question, researches dependencies against primary
  sources, and keeps the port going across sessions with `rust/MAP.md` (claim one unit at a
  time), ADRs in `rust/DECISIONS.md`, `rust/GLOSSARY.md` and a `rust/HANDOFF.md` at each
  checkpoint. It fixes red replays one case at a time, can port a wave in parallel with
  subagents, and ends with `rust/cutover.sh` for the steps only the user can do. Grilling,
  research and these practices are adapted from Matt Pocock's agent skills.
- The pitch is now rewriting a whole app in Rust; making the slow part fast stays as a smaller use
  of the same tool.

## 1.0.1 (2026-11-16)

- npm: one `rust-anything` package that carries the binaries for macOS, Linux and Windows.

## 1.0.0 (2026-11-16)

First version: the full loop for TypeScript/JavaScript, Python, C, Go, Ruby and Java.

- Python: PyO3 crates, typed exceptions, literal defaults and keyword-only parameters kept.
- C: drop-in `extern "C"` replacements and a header; crash-safe recording through ctypes; shadow
  builds with `-D` renames.
- Go, Ruby, Java: one JSON dispatcher and generated wrappers (cgo package, Fiddle file, JNI
  classes) with the original API; generated drivers record and replay in the original runtime;
  shadow drop-ins per language.
- Direct bridges: PyO3 conversion without JSON and `pynum::Num`, a magnus extension for Ruby,
  typed JNI and cgo functions, and a generated binary wire for lists, maps, structs and several
  results in Go and Java, and for TS through napi-rs and wasm-bindgen; `bench` times calls in process and ends with a verdict.
- `profile`: hot functions of a real workload (node `--cpu-prof`, cProfile, `go test` pprof, JFR,
  a Ruby tracer) with callers, call counts and advice. Batch classes (`--batch fn:param`) for TS,
  Python, Ruby, Go and Java keep items in Rust and run on all cores, with mimalloc; a
  `<Function>Index` in `port.rs` prepares the items once. x18n's search: 20x faster than TS (11.5x in wasm), with an index that ranks by itself; Go
  and Java batches 4x and 3x faster than the originals.
- Run end to end on Go's `path`, Ruby's `shellwords`, Python's `colorsys`, and JDK and glibc
  behavior; fixes from those runs: exact float parsing, crash isolation, `module_function :name`,
  numeric inference for untyped parameters, ints in Python inputs.

- `analyze`: units, port order, risks with `file:line`, bridge per unit, npm-to-crate fit,
  readiness and priority; counts bridgeable exports; follows tsconfig paths and workspace packages.
- `bridge` / `refresh`: crates with napi-rs or wasm-bindgen bindings generated from `port.rs`;
  functions, async functions and classes; JS-only exports stay in TS with a reason.
- `record` / `diff` / `bench`: recorded TS behavior from shaped, edge-case inputs and class
  scenarios, replayed against Rust; timing with the bridge included.
- `shadow`: drop-in modules running TS and Rust side by side, `RUST_ANYTHING_MODE=old|shadow|new`.
- `gate`: fmt, clippy, tests, `unsafe` audit, nothing unported, build, API, behavior.
- `setup`: registers the MCP server and the workflow skill with Claude Code, Codex, Cursor and
  Gemini CLI, keeping other settings and backing up each file it changes; `--remove` and
  `--dry-run`.
- `mcp`: every step as an MCP tool; agent skill in `skills/rust-anything`.
- Install with `npm install -g rust-anything` (prebuilt binaries for macOS, Linux and Windows) or
  from the binaries attached to the GitHub release.
