#!/usr/bin/env node
'use strict'
const fs = require('node:fs')
const path = require('node:path')
const { spawnSync } = require('node:child_process')

const musl =
  process.platform === 'linux' && !(process.report?.getReport()?.header?.glibcVersionRuntime)
const key = `${process.platform}-${process.arch}${musl ? '-musl' : ''}`
const exe = process.platform === 'win32' ? 'rust-anything.exe' : 'rust-anything'

function find() {
  try {
    const dir = path.dirname(require.resolve(`rust-anything-${key}/package.json`))
    const bin = path.join(dir, exe)
    if (fs.existsSync(bin)) return bin
  } catch {}
  const bundled = path.join(__dirname, '..', 'binaries', key, exe)
  return fs.existsSync(bundled) ? bundled : null
}

const bin = find()
if (!bin) {
  const known = ['darwin-arm64', 'darwin-x64', 'linux-arm64', 'linux-x64', 'win32-x64'].includes(key)
  console.error(
    known
      ? `rust-anything: the binary package rust-anything-${key} is not installed. ` +
          'It is an optional dependency, so it is skipped by --omit=optional or --no-optional; ' +
          'install rust-anything again without that flag, or run: cargo install rust-anything'
      : `rust-anything: no prebuilt binary for ${key}${musl ? ' (the Linux binaries need glibc)' : ''}.\n` +
          'Install it with Cargo instead: cargo install rust-anything',
  )
  process.exit(1)
}

const result = spawnSync(bin, process.argv.slice(2), { stdio: 'inherit' })
if (result.error) {
  console.error(`rust-anything: ${result.error.message}`)
  process.exit(1)
}
if (result.signal) {
  process.kill(process.pid, result.signal)
}
process.exit(result.status ?? 1)
