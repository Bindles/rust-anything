import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const [version, binDirArg, outDirArg] = process.argv.slice(2)
if (!version || !binDirArg || !outDirArg) {
  console.error('usage: node scripts/npm-packages.mjs <version> <binaries dir> <out dir>')
  process.exit(2)
}
const binDir = path.resolve(binDirArg)
const outDir = path.resolve(outDirArg)
const root = path.join(path.dirname(fileURLToPath(import.meta.url)), '..')
const cargo = fs.readFileSync(path.join(root, 'Cargo.toml'), 'utf8')
const cargoVersion = cargo.match(/^version = "(.*)"/m)[1]
if (cargoVersion !== version) {
  console.error(`version ${version} does not match Cargo.toml ${cargoVersion}`)
  process.exit(1)
}

const platforms = ['darwin-arm64', 'darwin-x64', 'linux-arm64', 'linux-x64', 'win32-x64']

fs.rmSync(outDir, { recursive: true, force: true })
const mainDir = path.join(outDir, 'rust-anything')
fs.cpSync(path.join(root, 'npm/rust-anything'), mainDir, { recursive: true })
const main = JSON.parse(fs.readFileSync(path.join(mainDir, 'package.json'), 'utf8'))
main.version = version
main.optionalDependencies = {}

const dirs = []
for (const key of platforms) {
  const [os, cpu] = key.split('-')
  const exe = os === 'win32' ? 'rust-anything.exe' : 'rust-anything'
  const from = path.join(binDir, `npm-${key}`, exe)
  if (!fs.existsSync(from)) {
    console.error(`missing binary for ${key}: ${from}`)
    process.exit(1)
  }
  const name = `rust-anything-${key}`
  const dir = path.join(outDir, name)
  fs.mkdirSync(dir, { recursive: true })
  fs.copyFileSync(from, path.join(dir, exe))
  fs.chmodSync(path.join(dir, exe), 0o755)
  for (const f of ['LICENSE-MIT', 'LICENSE-APACHE']) fs.copyFileSync(path.join(root, f), path.join(dir, f))
  const pkg = {
    name,
    version,
    description: `The ${key} binary of rust-anything. Install rust-anything instead: it picks this package for you.`,
    license: main.license,
    repository: main.repository,
    homepage: main.homepage,
    author: main.author,
    os: [os],
    cpu: [cpu],
    files: [exe, 'LICENSE-MIT', 'LICENSE-APACHE'],
  }
  if (os === 'linux') pkg.libc = ['glibc']
  fs.writeFileSync(path.join(dir, 'package.json'), JSON.stringify(pkg, null, 2) + '\n')
  fs.writeFileSync(
    path.join(dir, 'README.md'),
    `# ${name}\n\nThe ${key} binary of [rust-anything](https://github.com/erkamyaman/rust-anything). ` +
      'Install `rust-anything` instead; npm installs the package for your platform.\n',
  )
  main.optionalDependencies[name] = version
  dirs.push(dir)
}

fs.writeFileSync(path.join(mainDir, 'package.json'), JSON.stringify(main, null, 2) + '\n')
fs.copyFileSync(path.join(root, 'README.md'), path.join(mainDir, 'README.md'))
for (const f of ['LICENSE-MIT', 'LICENSE-APACHE']) fs.copyFileSync(path.join(root, f), path.join(mainDir, f))

for (const dir of [...dirs, mainDir]) console.log(dir)
