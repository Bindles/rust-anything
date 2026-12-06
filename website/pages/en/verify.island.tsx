import Navbar from '../../components/site/Navbar' with { island: 'load' }
import Footer from '../../components/site/Footer'
import { Head } from '../../components/landing/Home'
import { messages } from '../../lib/i18n'
import { localizedNav } from '../../lib/nav'
import { REPO_URL } from '../../lib/site'

const LOCALE = 'en'
const RW = `${REPO_URL}/blob/main/docs/real-world.md`

const PORTS = [
  {
    name: 'ESLint',
    what: 'The CLI with 90 rules, in front of ESLint 10.15.0',
    big: '10,585/10,585',
    result: 'CLI runs byte-identical (stdout, stderr, exit code) at 3.6% fallback; 10,204 answered fully in Rust',
    recorded: '8,856 runs from ESLint’s own rule tests, 902 on real files, 555 linter-core runs and 272 traps, each run twice',
    matched:
      'espree types a keyword used as a property name (a.if) as Identifier, except let, static and yield, which stay Keyword',
    href: `${RW}#eslint`,
  },
  {
    name: 'Prettier',
    what: 'JS, TS, JSON, GraphQL, YAML, Markdown, CSS, SCSS and Less',
    big: '17,224/17,224',
    result:
      'CLI cases byte-identical at 7.9% fallback; 15,861 formatted fully in Rust. About 6M fuzzing runs then found about 75 more differences, now fixed or handed to Prettier',
    recorded:
      'Prettier’s own format fixtures, the same fixtures with common options, real files from three repositories, config files and traps',
    matched:
      'Prettier’s docs share subtrees, and propagateBreaks marks a shared group once for all its uses; the Rust doc keeps that identity',
    href: `${RW}#prettier`,
  },
  {
    name: 'json-server',
    what: 'A whole Node server, lifted to a pure Rust binary',
    big: '514/514',
    result: 'HTTP requests matched by a 5.3 MB Rust binary at 0% fallback; six units pass gate',
    recorded: 'Every route and method, 29 malformed JSON bodies, /__proto__, bad escapes and 245 traps, each recorded twice',
    matched:
      'HEAD /posts runs the GET handler, then POST’s, and answers POST’s 400: tinyhttp matches every route again after each next()',
    href: '/docs/real-world/json-server',
  },
  {
    name: 'ffmpeg libavutil',
    what: '10 crates: adler32, base64, mathematics, avstring, rational, parseutils, CRC, MD5, SHA and murmur3',
    big: '226,447/226,447',
    result: 'Calls matched; gate passes on all 10 crates',
    recorded:
      'ffmpeg’s own test vectors and FATE references, plus integer limits, buffers one byte too small, and every hash input fed at ten chunk sizes',
    matched:
      'A bug in ffmpeg itself: av_murmur3 gives a different digest when a 16-byte block is split across two calls. The port keeps it, since the bar is identical output',
    href: `${RW}#ffmpeg`,
  },
  {
    name: 'Fuse.js',
    what: 'Fuzzy search over string lists',
    big: '3,414/3,414',
    result: 'Cases matched on the first build; the drop-in returns byte-identical results to Fuse on 360 searches',
    recorded:
      'Titles from Fuse’s own fixtures, non-ASCII, emoji, patterns longer than 32 units, every option, and 149 wrong-typed options',
    matched: 'Bitap runs on 32-bit JS integers: 1 << 31 is negative, and (1 << 31) - 1 becomes 2147483647 at the next shift',
    href: '/docs/real-world/fuse-js',
  },
  {
    name: 'vercel/ms',
    what: 'A tiny duration parser and formatter',
    big: '975/975',
    result: 'Cases matched',
    recorded: 'Generated cases, traps, and 340 calls captured from its 167 Jest tests',
    matched:
      'A /…/i regex without the u flag folds only ASCII, so with Rust’s regex "1 ſ" (long s) would have parsed as seconds',
    href: '/docs/real-world/vercel-ms',
  },
  {
    name: 'x18n',
    what: 'The case study: fuzzyScore and the rest of packages/core',
    big: '2,000/2,000',
    result: 'fuzzyScore cases after the fix (the first port matched 198/200); every gate across packages/core passes',
    recorded: '2,000 cases for fuzzyScore; 9,582 across packages/core',
    matched: 'JS indexOf counts UTF-16 code units, so an emoji is two positions; the first port counted Rust chars',
    href: '/docs/real-world/x18n',
  },
] as const

const REFUSED = [
  ['A recorded case that does not match', 'Every case is replayed; one mismatch fails, unless it is listed as a known diff'],
  ['Inputs nobody recorded', 'held-out: fresh inputs from a new seed, and recorded ones with one change, must match the original'],
  ['Expected answers written into the port', 'literals: no recorded value may appear in the Rust'],
  ['A port that calls the original', 'runtime and spawns: the port may not run the original, start another program or read the recording'],
  ['Stubs', 'Nothing unimplemented!, todo! or only a panic!'],
  ['A panic where the original returns an error', 'No unwrap, expect or panic! in a function whose original fails on purpose'],
  ['An edited recording', 'The recording must be unchanged since record wrote it, from an original that has not changed'],
  ['Deleted tests', 'No test or assertion removed since the last passing gate'],
] as const

export default function Verify() {
  const m = messages(LOCALE)
  return (
    <div className="bg-bg text-fg">
      <header className="sticky top-0 z-50 border-b border-line bg-bg/85 backdrop-blur-md">
        <Navbar currentPath="/verify" locale={LOCALE} ui={m.ui} nav={localizedNav(LOCALE)} />
      </header>
      <main id="main-content" className="home verify" tabIndex={-1}>
        <section className="hero verify-hero">
          <div className="wrap">
            <h1>How each port is checked</h1>
            <p className="sub">
              Rust Anything does not ask whether the tests pass. It records what the original returns or throws, replays
              every recorded case against the Rust, and calls a port done only when all of them match and gate passes.
            </p>
          </div>
        </section>

        <section className="section" aria-labelledby="tests">
          <div className="wrap">
            <Head
              id="tests"
              title="Tests passing is not the same behavior"
              desc="A suite checks the cases someone thought to write down. An agent can satisfy it in ways that change everything else: a different rounding, a string counted in characters instead of UTF-16 units, an error with another message. The tests stay green."
              locale={LOCALE}
            />
            <div className="panel verify-why">
              <div className="titlebar">what record runs the original on</div>
              <ul>
                <li>Generated edge cases for every parameter</li>
                <li>
                  Traps: UTF-16, <code>-0</code>, <code>NaN</code>, 32-bit overflow, prototype names
                </li>
                <li>Your real inputs</li>
                <li>
                  With <code>--from-tests</code>, every call the project’s own tests make
                </li>
              </ul>
              <p>Whatever the original returned or threw is the answer the Rust has to give.</p>
            </div>
          </div>
        </section>

        <section className="section" aria-labelledby="ports">
          <div className="wrap">
            <Head
              id="ports"
              title="Port by port"
              desc="What was recorded from each original, what replayed against the Rust, and one behavior the port had to match. Each card links to the full write-up."
              locale={LOCALE}
            />
            <div className="ports verify-ports">
              {PORTS.map((p) => (
                <a key={p.name} href={p.href} className="port-card">
                  <div className="port-top">
                    <span className="port-kind">{p.name}</span>
                    <span className="badge">{m.home.verified}</span>
                  </div>
                  <div className="big">{p.big}</div>
                  <p>{p.result}</p>
                  <dl className="verify-facts">
                    <dt>Recorded</dt>
                    <dd>{p.recorded}</dd>
                    <dt>Had to match</dt>
                    <dd>{p.matched}</dd>
                  </dl>
                  <span className="verify-what">{p.what}</span>
                </a>
              ))}
            </div>
          </div>
        </section>

        <section className="section" aria-labelledby="gate">
          <div className="wrap">
            <Head
              id="gate"
              title="What gate refuses"
              desc="Matching cases is the main check, not the only one. These are the ways a port could look done without being done, and the check that stops each. The full list is on the [gate page](/docs/concepts/gate)."
              locale={LOCALE}
            />
            <div className="panel vs-panel">
              <table className="vs verify-gate">
                <thead>
                  <tr>
                    <th scope="col">A port that</th>
                    <th scope="col">Is stopped by</th>
                  </tr>
                </thead>
                <tbody>
                  {REFUSED.map(([a, b]) => (
                    <tr key={a}>
                      <th scope="row">{a}</th>
                      <td data-label="Is stopped by">{b}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </div>
        </section>

        <section className="section" aria-labelledby="rerun">
          <div className="wrap">
            <Head
              id="rerun"
              title="Run it again yourself"
              desc={`Every port keeps its crate, its inputs and, where the license allows, its recorded cases in [demo/real-world](${REPO_URL}/tree/main/demo/real-world). Put the original in place as its README says, then run the three checks.`}
              locale={LOCALE}
            />
            <div className="panel">
              <div className="titlebar">~/demo/real-world</div>
              <pre>
                <code>
                  <span className="p">$ </span>
                  {'rust-anything record <crate> --inputs <crate>/inputs.jsonl\n'}
                  <span className="p">$ </span>
                  {'rust-anything diff <crate>\n'}
                  <span className="p">$ </span>
                  {'rust-anything gate <crate>\n\n'}
                  <span className="c">{'# check the checker: plants wrong ports and a tampered recording\n'}</span>
                  <span className="c">{'# against a small built-in original; diff or gate must refuse each one\n'}</span>
                  <span className="p">$ </span>
                  {'rust-anything selftest'}
                </code>
              </pre>
            </div>
          </div>
        </section>

        <section className="section last" aria-labelledby="limits">
          <div className="wrap">
            <Head
              id="limits"
              title="What it can’t catch"
              desc="A recording proves the port matches on the inputs it holds and on the fresh ones gate adds, not on every possible input. Behavior that depends on time, randomness, the machine or the network has to be pinned or left to the original. [What it can’t catch](/docs/concepts/limits) lists the gaps, and each write-up says what its port leaves to the original."
              locale={LOCALE}
            />
          </div>
        </section>
      </main>
      <Footer locale={LOCALE} />
    </div>
  )
}
