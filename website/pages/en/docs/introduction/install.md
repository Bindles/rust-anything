---
title: Install
description: Install rust-anything from crates.io, npm, Homebrew, Scoop, a .deb, Nix or a release binary, and the runtimes each language needs.
---

# Install

## From crates.io, npm or a release

::: tabs
== cargo
```sh
cargo install rust-anything
rust-anything setup
```
== npm
```sh
npm install -g rust-anything
rust-anything setup
```
:::

npm installs the same binary, for JavaScript projects.

Prebuilt binaries for macOS, Linux and Windows are attached to each [GitHub release](https://github.com/erkamyaman/rust-anything/releases). In Claude Code you can also install it as a plugin (the MCP server and the skill; the CLI must be on your `PATH`):

```text
/plugin marketplace add erkamyaman/rust-anything
/plugin install rust-anything@rust-anything
```

## Package managers

<!-- include: docs/install.md#package-managers -->

## From source

<!-- include: docs/install.md#install -->

## Update or remove

<!-- include: docs/install.md#update-or-remove -->
