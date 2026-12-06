import Navbar from '../../components/site/Navbar' with { island: 'load' }
import Footer from '../../components/site/Footer'
import { messages } from '../../lib/i18n'
import { localizedNav } from '../../lib/nav'

const LOCALE = 'en'
const F = '/brand'

const FILES = [
  ['crab-512.png', 'The crab, transparent, 512 by 512'],
  ['crab-1024.png', 'The crab, transparent, 1024 by 1024'],
  ['crab-on-dark-1024.png', 'The crab on black, for avatars'],
  ['crab-on-orange-1024.png', 'The crab on orange, for avatars'],
  ['wordmark-on-light@2x.png', 'Crab and wordmark for light backgrounds, transparent'],
  ['wordmark-on-dark@2x.png', 'Crab and wordmark for dark backgrounds, transparent'],
  ['card-dark-1280x640.png', 'Share card on dark, GitHub social preview size'],
  ['card-orange-1200x630.png', 'Share card on orange'],
  ['tokens.json', 'Every color, font and size on this page'],
  ['brand.md', 'This page as Markdown, for agents'],
] as const

const COLORS = [
  ['bg', '#fafafa', '#0d0d0d', 'Page background'],
  ['bg-soft', '#f0f0f0', '#181818', 'Bands, inline code'],
  ['card', '#ffffff', '#141414', 'Cards and panels'],
  ['fg', '#111111', '#ededea', 'Headlines, body, primary buttons'],
  ['muted', '#5d6166', '#9b9e9f', 'Secondary text, captions'],
  ['line', '#dcdcdc', 'rgb(237 237 234 / 0.13)', 'Borders and rules'],
  ['rust', '#b34a1a', '#e0763f', 'The accent: the word Rust, links, focus ring, one highlight per image'],
  ['good', '#0f7a4d', '#4fc48f', 'Cases that match'],
  ['bad', '#b8321c', '#f2735c', 'Cases that don’t'],
  ['screen', '#111111', '#161616', 'Terminal and code blocks'],
] as const

function Chip({ c, dark }: { c: string; dark?: boolean }) {
  return (
    <span className="inline-flex items-center gap-2 whitespace-nowrap">
      <span
        aria-hidden
        className="inline-block h-4 w-4 rounded-[4px] border border-line"
        style={{ background: dark && c.startsWith('rgb') ? `#0d0d0d linear-gradient(${c},${c})` : c }}
      />
      <code>{c}</code>
    </span>
  )
}

export default function Brand() {
  const m = messages(LOCALE)
  return (
    <div className="min-h-screen bg-bg text-fg">
      <header className="sticky top-0 z-50 border-b border-line bg-bg/85 backdrop-blur-md">
        <Navbar currentPath="/brand" locale={LOCALE} ui={m.ui} nav={localizedNav(LOCALE)} />
      </header>
      <div className="px-5 pt-12 pb-20 sm:px-8">
        <main id="main-content" className="void-md mx-auto max-w-3xl" tabIndex={-1}>
          <h1>The Rust Anything brand</h1>
          <p className="lead">
            Logo, color, type, voice and images, as this site uses them on 6 December 2026. Use this page as the one
            reference for social images, videos, slides and anything else people will see.
          </p>
          <p className="flex gap-5">
            <a href={`${F}/brand.md`}>View as Markdown</a>
            <a href={`${F}/tokens.json`}>tokens.json</a>
          </p>

          <h2 id="summary">Summary</h2>
          <table>
            <thead>
              <tr><th>Part</th><th>Rule</th></tr>
            </thead>
            <tbody>
              <tr><td>Name</td><td>Rust Anything: two words, both capitalized. <code>rust-anything</code> only for commands, packages and the repository.</td></tr>
              <tr><td>Logo</td><td>The crab, then the words Rust Anything in Mona Sans 600, with Rust in the rust color.</td></tr>
              <tr><td>Color</td><td>Ink on near-white. One accent: rust, <code>#b34a1a</code> on light and <code>#e0763f</code> on dark. Green and red only for match and mismatch.</td></tr>
              <tr><td>Type</td><td>Mona Sans for everything, IBM Plex Mono for commands, code and numbers in data.</td></tr>
              <tr><td>Voice</td><td>Short, plain sentences. Every number measured, with where it came from. No em dashes.</td></tr>
              <tr><td>Images</td><td>The crab, one accent color, real output. No emoji icon rows, no invented numbers.</td></tr>
            </tbody>
          </table>

          <h2 id="logo">Logo</h2>
          <div className="not-prose my-6 grid gap-3 sm:grid-cols-2">
            <div className="flex h-36 items-center justify-center rounded-[14px] border border-line bg-white p-6">
              <img src={`${F}/wordmark-on-light@2x.png`} width={300} height={62} alt="Rust Anything wordmark for light backgrounds" />
            </div>
            <div className="flex h-36 items-center justify-center rounded-[14px] border border-line p-6" style={{ background: '#0d0d0d' }}>
              <img src={`${F}/wordmark-on-dark@2x.png`} width={300} height={62} alt="Rust Anything wordmark for dark backgrounds" />
            </div>
          </div>
          <p>The logo is the crab and the words Rust Anything. The crab carries <code>&lt;/&gt;</code> on its shell.</p>
          <ul>
            <li>Words: Mona Sans, weight 600, width 92%, letter-spacing -0.01em.</li>
            <li>Rust in the rust color, Anything in <code>#111111</code> on light or <code>#ededea</code> on dark.</li>
            <li>The nav sets the crab at 32px and the words at 19px, 8px apart.</li>
            <li>On a busy or colored background, use the crab on dark or on orange, or put the wordmark on a plain panel.</li>
          </ul>
          <p>
            Don't recolor the crab, put it in a glowing circle, stretch it, or set the words in another font. Don't write
            RustAnything, Rust-Anything or rust anything in prose.
          </p>

          <h2 id="files">Files</h2>
          <table>
            <thead>
              <tr><th>File</th><th>What it is</th></tr>
            </thead>
            <tbody>
              {FILES.map(([f, d]) => (
                <tr key={f}><td><a href={`${F}/${f}`}>{f}</a></td><td>{d}</td></tr>
              ))}
            </tbody>
          </table>

          <h2 id="color">Color</h2>
          <table>
            <thead>
              <tr><th>Token</th><th>Light</th><th>Dark</th><th>Use</th></tr>
            </thead>
            <tbody>
              {COLORS.map(([t, l, d, u]) => (
                <tr key={t}><td><code>{t}</code></td><td><Chip c={l} /></td><td><Chip c={d} dark /></td><td>{u}</td></tr>
              ))}
            </tbody>
          </table>
          <p>Rust is the only accent. Green and red mean match and mismatch, nothing else.</p>

          <h2 id="type">Type</h2>
          <table>
            <thead>
              <tr><th>Family</th><th>Use</th></tr>
            </thead>
            <tbody>
              <tr><td style={{ fontStretch: '92%', fontWeight: 600 }}>Mona Sans (variable)</td><td>Everything. Headings at weight 600 and width 92%.</td></tr>
              <tr><td className="font-mono">IBM Plex Mono 400, 500</td><td>Commands, code, file names, URLs, and numbers in tables and terminal lines</td></tr>
              <tr><td>IBM Plex Sans</td><td>Fallback only</td></tr>
            </tbody>
          </table>
          <p>Headings: h1 2.25rem, line-height 1.2, -0.025em. h2 1.65rem, -0.01em. Body 16px, line-height 1.75.</p>

          <h2 id="voice">Voice</h2>
          <ul>
            <li>Short, plain sentences, one idea each. Write for developers.</li>
            <li>Every number is measured and says where it came from: "ESLint: 10,585 of 10,585 cases match", not "massive speedups".</li>
            <li>Say what was proven. Runs that didn't help stay in the write-ups, not in headlines.</li>
            <li>No em dashes: use a period, a comma or parentheses. No exclamation marks in docs.</li>
            <li>No hype words: seamless, revolutionary, blazing, effortless, supercharge, unlock, game changer, world-class, cutting-edge.</li>
            <li>Rust Anything has no translator inside. Your coding agent writes the Rust, and Rust Anything checks it. Say it that way.</li>
            <li>There is no Rust Anything coin or token.</li>
          </ul>

          <h2 id="images">Images</h2>
          <img src={`${F}/card-dark-1280x640.png`} width={1280} height={640} alt="Rust Anything share card on dark: the crab, the wordmark, a gate run where 10,585 of 10,585 cases match, and four short facts" className="rounded-[14px] border border-line" loading="lazy" />
          <ul>
            <li>Rust orange on dark (<code>#0d0d0d</code>) or on near-white. The crab is the mark.</li>
            <li>Show real output: a command, a match count, a time.</li>
            <li>Steps are plain type: a number, a word, one line. No row of identical rounded cards with an emoji in each.</li>
            <li>Every number on an image is in the README or a write-up.</li>
            <li>Sizes: GitHub social preview 1280 by 640, link cards 1200 by 630, square 1080 by 1080, portrait 1080 by 1350, vertical video 1080 by 1920.</li>
          </ul>
        </main>
      </div>
      <Footer locale={LOCALE} />
    </div>
  )
}
