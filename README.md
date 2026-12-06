<p align="center">
  <a href="https://rustanything.ai/">
    <img src="docs/assets/logo.png" width="140" height="140" alt="The Rust Anything crab">
  </a>
</p>

<h1 align="center">Rust Anything</h1>

<p align="center"><b>Port your app to Rust with your coding agent, and prove the port still behaves the same. Free and open source, runs on your machine, no account.</b></p>

<p align="center">
<a href="https://crates.io/crates/rust-anything"><img src="https://img.shields.io/crates/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=crates.io" alt="crates.io version"></a>
<a href="https://www.npmjs.com/package/rust-anything"><img src="https://img.shields.io/npm/v/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=npm" alt="npm version"></a>
<a href="https://github.com/erkamyaman/rust-anything/stargazers"><img src="https://img.shields.io/github/stars/erkamyaman/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=stars" alt="GitHub stars"></a>
<a href="https://discord.gg/FXhUEA8eBR"><img src="https://img.shields.io/badge/discord-join-111111?style=flat&colorA=111111&colorB=b34a1a" alt="Discord"></a>
<a href="#license"><img src="https://img.shields.io/badge/license-MIT-111111?style=flat&colorA=111111&colorB=b34a1a" alt="MIT license"></a>
<a href="https://rustanything.ai/"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Frustanything.ai%2Fbadge-downloads.json&style=flat" alt="Total downloads, crates.io and npm"></a>
<a href="https://crates.io/crates/rust-anything"><img src="https://img.shields.io/crates/d/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=crates.io%20downloads" alt="crates.io downloads"></a>
<a href="https://www.npmjs.com/package/rust-anything"><img src="https://img.shields.io/npm/d18m/rust-anything?style=flat&colorA=111111&colorB=b34a1a&label=npm%20downloads" alt="npm downloads"></a>
</p>

**13.8K GitHub stars · 1.1K forks · 86 contributors** (read 2026-12-04) · #1 Rust repository of the day and the week on Trendshift · live on [Product Hunt](https://www.producthunt.com/products/rust-anything?launch=rust-anything) today

> Rust Anything has no translator inside. Your coding agent writes the Rust. Rust Anything records what the original code does, replays every recorded case against the port, and only calls the port done when every case matches. [Docs](https://rustanything.ai/)

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/how-it-works-dark.svg">
    <img src="docs/assets/how-it-works-light.svg" width="880" alt="analyze plans what to port; rust-anything go bridges, records, lets your agent port and gates the result">
  </picture>
</p>

**Contents:** [Why](#why) · [Install](#install) · [Try it](#try-it) · [Results](#results) · [How it works](#how-it-works) · [Languages](#languages) · [Commands](#commands) · [Security and privacy](#security-and-privacy) · [Consulting](#consulting) · [Sponsors](#sponsors) · [License](#license) · [Community](#community)

## Why

Coding agents made rewriting cheap. The hard part is the question after: is the Rust version the same? Same output, same errors, same edge cases.

- **Done means same behavior, not "it compiles".** `gate` passes only when every recorded case matches, and `cargo fmt`, `clippy`, `cargo test`, an `unsafe` check and a stub check pass.
- **One function at a time.** Callers keep the same API, the rest of the app stays where it is, and `disable` switches back.
- **Whole apps too.** A Rust front door sits in front of a CLI or server and sends each request to Rust or to the original, so the app works at every step.
- **Runs on your machine.** No telemetry and no account. The plan (`analyze`) needs no model and costs no tokens.
- **Checked on real code.** Prettier: 17,224 of 17,224 recorded runs byte-identical. ESLint: 10,585 of 10,585. ffmpeg's libavutil: 226,447 of 226,447 recorded calls. See [Results](#results).

<p align="center">
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/daily?language=Rust" alt="erkamyaman/rust-anything: #1 Rust repository of the day on Trendshift" width="250" height="55"/></a>
<a href="https://trendshift.io/repositories/363468" target="_blank" rel="noopener noreferrer"><img src="https://trendshift.io/api/badge/trendshift/repositories/363468/weekly?language=Rust" alt="erkamyaman/rust-anything: #1 Rust repository of the week on Trendshift" width="250" height="55"/></a>
</p>

## Install


Paste this into your coding agent:

```text
Install Rust Anything with npm i -g rust-anything, then run rust-anything setup. Run rust-anything go -- <slow command of this app> and finish the port until rust-anything gate passes.
```

Or install it yourself:

```sh
cargo install rust-anything   # or: npm install -g rust-anything
rust-anything setup           # adds it to Claude Code, Codex, Cursor, Gemini CLI and OpenCode
rust-anything doctor          # checks the runtimes your original needs, with the fix for each
```

Or with a package manager (the `.deb` is attached to each [release](https://github.com/erkamyaman/rust-anything/releases/latest); more in [install](docs/install.md#package-managers)):

```sh
brew install erkamyaman/tap/rust-anything                              # macOS, Linux
scoop bucket add erkamyaman https://github.com/erkamyaman/scoop-bucket  # Windows
scoop install erkamyaman/rust-anything
sudo apt install ./rust-anything_*_amd64.deb                           # Debian, Ubuntu
nix run github:erkamyaman/rust-anything                                # Nix
```

**Agents:** read [rustanything.ai/llms.txt](https://rustanything.ai/llms.txt) for the install steps, every command and the porting workflow.

## Try it

Paste this into your agent after the install, with the command that is slow in your app:

```text
Run rust-anything go -- <slow command of this app> and finish the port until rust-anything gate passes.
```

`go` profiles the workload, picks the hottest function that can be ported, bridges it, records it, hands the port to your agent and gates it. Want the plan first? `rust-anything analyze .` gives a ranked list of what to port and what is risky, with no model and no tokens.

## Results

Real code someone else wrote, run through Rust Anything. Every row links to the full run, with dates, commands and the cases that failed on the way ([all runs](docs/real-world.md)).

| Project | What was ported | Behavior | Speed |
|---|---|---|---|
| [Prettier](docs/real-world.md#prettier) | JS, TS, JSON, GraphQL, YAML, Markdown, CSS, SCSS, Less | 17,224/17,224 byte-identical, 15,861 fully in Rust | CLI on 59 real files: 3.63 s to 0.20 s, **18x** (mostly Node start-up; about 7x per file in process) |
| [ESLint](docs/real-world.md#eslint) | the linter core and 90 rules, behind a Rust front door | 10,585/10,585 byte-identical stdout, stderr and exit code, 10,204 fully in Rust | |
| [ffmpeg libavutil](docs/real-world.md#ffmpeg) | 10 crates of portable C | 226,447/226,447 recorded calls | |
| [json-server](docs/real-world.md#json-server) | the whole server, lifted to a 5.3 MB Rust binary | 514/514 recorded requests | `GET /posts`, 50 connections: 19.7k to 115.0k requests/s |
| [Fuse.js](docs/real-world.md#fusejs) | fuzzy search | 3,414/3,414 | 50,000 strings: **32x** on all cores, 5.3x on one |
| [vercel/ms](docs/real-world.md#vercelms) | `parse`, `format` | 975/975, including 340 calls from its own Jest tests | `parse` x100,000 in a batch: **18x** |

Rust is not automatically faster. A small function called across a bridge one call at a time is often slower than the JIT, and `bench` shows it. Port what is hot, or batch it.

## How it works

**What counts as done.** Behavior, not your tests. `record` runs the original on generated and given inputs and saves what each call returns, throws and prints. A port is done when `gate` passes: every recorded case matches (including error types), and fmt, clippy, `cargo test`, the `unsafe` check, the stub check and the check for recorded answers pasted into the port all pass. Error messages are ignored by default. `record --messages` compares them in every later `diff` and `gate`. Go and Swift compare messages with or without `--messages`, except for Swift traps. Your own tests run too.

**Your tests become cases.** `record --from-tests -- npx jest` (or `pytest`) runs the original's own suite and records the calls it makes to the unit. `--pin-clock` fixes the clock and random numbers on both sides (TS/JS with the napi bridge, and Python), so date-dependent code can match. Calls whose arguments include a function, a symbol, a cycle, a RegExp or an Error are left out of what `--from-tests` records.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/how-it-works-app-dark.svg">
    <img src="docs/assets/how-it-works-app-light.svg" width="880" alt="Porting a whole app: analyze plans it, you settle the decisions, app record captures its real behavior, the front door runs Rust in front of the original, units move over one by one until nothing falls back, then lift leaves a pure Rust app">
  </picture>
</p>

**Whole apps: CLIs and servers.** `app record` records a CLI (exit code, stdout, stderr, files written) or, with `--http`, a server's answers to every request. `app front-door` scaffolds `rust/app`, a Rust binary that owns the entry point and hands everything not ported yet to the original. `app wire` moves units over one at a time, `app replay` must stay at 100% while the fallback rate drops to zero, and `app lift` leaves a pure Rust app.

**Side effects count.** A port that forgets to send the webhook or the email must fail. `app record --effects http,smtp` (or `--effect-env WEBHOOK_URL=http-url`) points the app at local stand-ins that record every outgoing call and mail, and `--db-dump "sqlite3 app.db .dump"` records the database after each request; replay checks the port does the same.

**What `app lift` waits for.** `rust-anything obligations <repo>` lists what the original offers (exports, commands, flags, routes, environment variables, the places it fails on purpose), and `--evidence` links each item to the recorded cases that exercise it. `obligations --check` says what still blocks `app lift`: an item no case exercises, a family nobody attested, an expected file with a `...` line, a fallback the front door took that no case explains. Only exports can be listed in full; the rest is what the detectors recognise, and a person attests it (`obligations attest`) or waives an item with a reason (`obligations waive`); each decision writes an ADR. The MCP server offers `obligations`, `obligations_check` and `obligations_fallbacks`; the first two only read, the third writes only when given `write` or `inputs`, and none of them waives, attests or binds a case to an obligation: deciding is left to you. A port made with an earlier release stops at its next `app lift` until `obligations <repo> --check` lists nothing.

**The original keeps changing?** `app drift` replays the original against its recording and lists what now answers differently, and the [GitHub Action](docs/install.md#in-ci) runs `gate` on every push.

**You make the calls.** When you correct the port's behavior, `rules --add "<rule>"` keeps it, and every later agent prompt includes it. Everything rust-anything generates lives in `<repo>/rust/`; `enable` edits the original's files with one removable block, and `setup` writes your agents' config.

**Report or migrate, you pick.** `analyze` and `profile` only report: a ranked plan of what to port, and what is hot under a real workload. They are plain commands, so the report costs no tokens. `go` migrates one unit: it bridges the hottest function, records it, hands the port to your agent, then builds, diffs and gates it, and switches it on only when everything matches. It needs `profile`, so it runs for TS/JS, Python, Go, Ruby and Java; it switches on in place for TS/JS and Python (`disable` switches it back off), and for the others it stops after `gate` and `bench`. PowerShell units go through `bridge`, `record`, `diff`, `gate` and `enable` by hand: `profile` does not run PowerShell.

**How long a run takes.** One `go` run ports one unit, with at most `--rounds` agent turns (3 by default): one for the port, then one per failing diff or gate. A whole app is one run per unit, so you can stop after any of them.

**Cheap model for the plan, strong model for the port.** The plan needs no model. For the port, pass any agent command: `rust-anything go --agent "claude --model <model>" -- <workload>`.

**Agents.** `rust-anything setup` adds it to Claude Code, Codex, Cursor, Gemini CLI and OpenCode. Any other MCP client can run `rust-anything mcp`, and the skill also installs on its own with `npx skills add erkamyaman/rust-anything` (see [install](docs/install.md)).

## Languages

| Language | Status | Checked on |
| --- | --- | --- |
| TypeScript/JavaScript | Verified | ESLint, Prettier, json-server, Fuse.js, vercel/ms |
| Python | Verified | CPython's `colorsys` (2,400/2,400 cases) |
| Go | Verified | Go's `path` (2,642/2,642) |
| Ruby | Verified | `shellwords` from Ruby 3.3 (1,617/1,617) |
| Java | Verified | JDK 21 behind a facade (4,492/4,492) |
| C | Verified | ffmpeg's libavutil, glibc |
| C# | Verified | Google.Protobuf (2,941/2,941) |
| PHP | Verified | PEAR `XML_Util` (1,838/1,838) |
| Kotlin | Tested | this repository's fixtures; Android on one TV, 279 of 291 cases matched, 12 not investigated |
| PowerShell | Tested | this repository's fixtures |
| Swift | Tested | this repository's fixtures |

**Verified** means ported end to end on real code someone else wrote; **Tested** means covered by this repository's tests on fixtures. Every run, with dates and how it was checked: [docs/STATUS.md](docs/STATUS.md).

## Commands

| Command | What it does |
| --- | --- |
| `rust-anything go -- <workload>` | Profile, bridge the hottest function, record it, hand the port to your agent, gate it, switch it on |
| `rust-anything analyze <repo>` | Ranked migration plan: units, readiness, risks, dependencies |
| `rust-anything profile <repo> -- <workload>` | What is hot under a real workload, and what to port or batch |
| `rust-anything bridge <repo> <unit>` | Rust crate with bindings for one unit, stubs in `src/port.rs` |
| `rust-anything record <crate>` | Record what the original returns, throws and prints (`--inputs`, `--from-tests`, `--pin-clock`) |
| `rust-anything diff <crate>` | Replay every recorded case against the Rust module |
| `rust-anything bench <crate>` | Time the original and Rust on the recorded cases, bridge included |
| `rust-anything fuzz <crate>` | Fresh inputs through both sides: what the recording did not cover |
| `rust-anything gate <crate>` | The definition of done |
| `rust-anything selftest` | Plant wrong ports in a scratch folder and check that `diff` and `gate` refuse each |
| `rust-anything enable` / `disable <crate>` | Switch callers to Rust, or back |
| `rust-anything report <crate>` | `REPORT.md` and a card for a pull request |
| `rust-anything app record` / `front-door` / `wire` / `replay` / `lift` / `drift` | Port a whole CLI or server |
| `rust-anything rules <repo> --add "<rule>"` | Behavior you corrected, kept by every later port |
| `rust-anything map <repo>` | Every unit, its crate, cases and last diff |
| `rust-anything log <repo>` | Every switch on or off, wire, lift and gate result, from `rust/audit.jsonl` |
| `rust-anything setup` / `doctor` / `mcp` | Install for agents, check runtimes, MCP server |

## Security and privacy

Recording runs the original's real code. Work on a copy, and point a server at a test database.
`record --sandbox` and `app record --sandbox` run it with no network, the repository read-only
and a CPU limit (sandbox-exec on macOS, bubblewrap on Linux; `doctor` checks for it). There is no
memory limit on macOS, and the Linux path has not been run yet (see [STATUS](docs/STATUS.md)).

rust-anything runs on your machine. The CLI, the MCP server and the skill send none of your code, recordings or results anywhere, collect no telemetry, and need no account. What reaches the network is what you or your agent run: Cargo, the package managers your original needs, and the RustSec database when `gate` runs `cargo deny` or `cargo audit`. Details: [Privacy](docs/privacy.md).

## Consulting

Moving a codebase to Rust? I offer consulting for Rust migrations: [hello@rustanything.ai](mailto:hello@rustanything.ai)

## Sponsors

<p align="center">
  Made in Türkiye 🇹🇷 by <a href="https://github.com/erkamyaman">erKam Yaman</a><br>
  X: <a href="https://x.com/RustAnything">@RustAnything</a> · <a href="https://x.com/erkamyaman_ng">@erkamyaman_ng</a><br>
  Rust Anything is free and open source. If it helps your work, sponsoring keeps it going.
</p>

<p align="center"><sub>Your safety comes first: sponsors get a logo and a link here, and a shout-out on social media. No paid recommendations and no setup guides for third-party AI API resellers, so nothing here steers your code, keys or data somewhere you didn't choose.</sub></p>

<p align="center"><sub><b>There is no Rust Anything coin or token.</b> Anyone offering or selling one is not affiliated with this project or with me, so don't trust anything shady or dodgy that uses these names.</sub></p>

<p align="center">
  <a href="https://coderabbit.link/er-kam">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/company-dark.svg">
      <img src="docs/assets/sponsors/company-light.svg" width="800" alt="Company sponsor: CodeRabbit">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://contextmode.ai">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/partner-dark.svg">
      <img src="docs/assets/sponsors/partner-light.svg" width="800" alt="Partner: Context Mode">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://www.atakdomain.com/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/domain-dark.svg">
      <img src="docs/assets/sponsors/domain-light.svg" width="800" alt="Domain sponsor: Atak Domain">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/erkamyaman">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/sponsors/sponsors-dark.svg">
      <img src="docs/assets/sponsors/sponsors-light.svg" width="800" alt="Sponsors: Santosh Yadav, Hakan Soytürk, Ali Yilmaz, Ashley Hunter, Fatih Uzuntaş, bugrcvi, starwish.ing, omerrgoren">
    </picture>
  </a>
</p>

<p align="center">
  <a href="https://github.com/sponsors/erkamyaman"><img src="https://img.shields.io/badge/Become_a_sponsor-%E2%9D%A4-db61a2?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="Become a sponsor"></a>
  <a href="https://buymeacoffee.com/erkamyaman"><img src="https://img.shields.io/badge/Buy_me_a_coffee-%E2%98%95-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

<p align="center">Sponsoring as a company, or anything else? <a href="mailto:hello@rustanything.ai">hello@rustanything.ai</a></p>

## License

Licensed under [MIT](./LICENSE-MIT). © [Erkam Yaman](https://github.com/erkamyaman). Ports and generated code in your repository are yours.

Unless you explicitly state otherwise, any contribution you intentionally submit for inclusion in rust-anything is licensed under MIT, without any additional terms or conditions.

## Community

Questions and ideas on [Discord](https://discord.gg/FXhUEA8eBR). Bugs and requests in [issues](https://github.com/erkamyaman/rust-anything/issues); new to the repo? Start with a [good first issue](https://github.com/erkamyaman/rust-anything/issues?q=is%3Aissue+is%3Aopen+label%3A%22good+first+issue%22).

Every contributor gets a badge and share cards in their own language: [find yours](https://github.com/erkamyaman/rust-anything/discussions/1508).
