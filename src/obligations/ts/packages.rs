//! The imported packages that no detector reads and that are not known to be inert: each can
//! declare commands, flags, routes or read the environment in place of the app
//! (`@fastify/env`, `routing-controllers`, `cleye`...). The core makes a site of each in every
//! family, and removes those that resolve inside the repository.

use std::collections::HashSet;

use super::{
    COMMANDER, Collector, ENV_LIBRARIES, FRAMEWORKS, OTHER_SERVER_PREFIXES, OTHER_SERVERS,
    UNSUPPORTED_PARSERS,
};

/// Node's built-in modules (also written `node:x`): neither a dependency nor a hidden surface.
/// `process` is read by the environment and argument detector.
pub(super) const NODE_BUILTINS: &[&str] = &[
    "assert",
    "async_hooks",
    "buffer",
    "child_process",
    "cluster",
    "console",
    "constants",
    "crypto",
    "dgram",
    "diagnostics_channel",
    "dns",
    "domain",
    "events",
    "fs",
    "http",
    "http2",
    "https",
    "inspector",
    "module",
    "net",
    "os",
    "path",
    "perf_hooks",
    "process",
    "punycode",
    "querystring",
    "readline",
    "repl",
    "stream",
    "string_decoder",
    "sys",
    "timers",
    "tls",
    "trace_events",
    "tty",
    "url",
    "util",
    "v8",
    "vm",
    "wasi",
    "worker_threads",
    "zlib",
];

/// The common packages known to declare no command, flag or route, and not to read the
/// environment for the app. When in doubt, a package is not in it: no argument parser, router,
/// middleware, framework plugin, nor configuration or environment package (`debug`,
/// `dotenv`...). Some read variables for themselves (colors, HTTP proxy): those names are not
/// settings of the app.
pub(super) const KNOWN_INERT: &[&str] = &[
    // Interface (rendering, state, styles, components). Not `styled-components`, which reads
    // SC_ATTR, REACT_APP_SC_ATTR and SC_DISABLE_SPEEDY for the app.
    "@chakra-ui/react",
    "@emotion/css",
    "@emotion/react",
    "@emotion/styled",
    "@headlessui/react",
    "@heroicons/react",
    "@hookform/resolvers",
    "@mui/icons-material",
    "@mui/material",
    "@react-three/fiber",
    "@reduxjs/toolkit",
    "@tanstack/react-query",
    "@tanstack/react-table",
    "antd",
    "chart.js",
    "class-variance-authority",
    "classnames",
    "clsx",
    "d3",
    "formik",
    "framer-motion",
    "i18next",
    "immer",
    "jotai",
    "lit",
    "lucide-react",
    "mobx",
    "mobx-react-lite",
    "preact",
    "react",
    "react-chartjs-2",
    "react-dom",
    "react-dropzone",
    "react-hook-form",
    "react-hot-toast",
    "react-i18next",
    "react-icons",
    "react-markdown",
    "react-redux",
    "react-select",
    "react-toastify",
    "recharts",
    "recoil",
    "redux",
    "solid-js",
    "sonner",
    "svelte",
    "swr",
    "tailwind-merge",
    "three",
    "vue",
    "zustand",
    // Utilities, dates, identifiers, data validation.
    "@paralleldrive/cuid2",
    "ajv",
    "ajv-formats",
    "big.js",
    "bignumber.js",
    "class-transformer",
    "class-validator",
    "clone-deep",
    "date-fns",
    "date-fns-tz",
    "dayjs",
    "decimal.js",
    "deepmerge",
    "dequal",
    "fast-deep-equal",
    "fp-ts",
    "fuse.js",
    "immutable",
    "io-ts",
    "joi",
    "libphonenumber-js",
    "lodash",
    "lodash-es",
    "luxon",
    "moment",
    "moment-timezone",
    "ms",
    "nanoid",
    "neverthrow",
    "numeral",
    "object-hash",
    "ramda",
    "rfdc",
    "rxjs",
    "superstruct",
    "ts-pattern",
    "type-fest",
    "ulid",
    "underscore",
    "uuid",
    "valibot",
    "validator",
    "yup",
    "zod",
    // Text, terminal, file formats.
    "@iarna/toml",
    "ansi-colors",
    "ansi-styles",
    "boxen",
    "bytes",
    "camelcase",
    "change-case",
    "chalk",
    "cheerio",
    "cli-progress",
    "cli-table3",
    "colorette",
    "csv-parse",
    "csv-stringify",
    "diff",
    "dompurify",
    "entities",
    "escape-string-regexp",
    "exceljs",
    "fast-xml-parser",
    "figures",
    "he",
    "highlight.js",
    "html-entities",
    "iconv-lite",
    "isomorphic-dompurify",
    "js-yaml",
    "jsdom",
    "json5",
    "kleur",
    "log-symbols",
    "markdown-it",
    "marked",
    "ora",
    "papaparse",
    "pdf-lib",
    "pdfkit",
    "picocolors",
    "pluralize",
    "pretty-bytes",
    "pretty-ms",
    "prismjs",
    "qrcode",
    "remark",
    "sanitize-html",
    "slugify",
    "smol-toml",
    "string-width",
    "strip-ansi",
    "unified",
    "wrap-ansi",
    "xlsx",
    "xml2js",
    "yaml",
    // Files, archives, asynchrony, cache.
    "adm-zip",
    "archiver",
    "async",
    "bluebird",
    "chokidar",
    "del",
    "eventemitter3",
    "fast-glob",
    "file-type",
    "fs-extra",
    "glob",
    "globby",
    "graceful-fs",
    "jszip",
    "lru-cache",
    "micromatch",
    "mime",
    "mime-types",
    "minimatch",
    "mitt",
    "mkdirp",
    "p-limit",
    "p-map",
    "p-queue",
    "p-retry",
    "picomatch",
    "quick-lru",
    "rimraf",
    "tar",
    "tmp",
    // HTTP clients (they call routes, they do not declare any).
    "axios",
    "cross-fetch",
    "form-data",
    "got",
    "isomorphic-fetch",
    "ky",
    "node-fetch",
    "qs",
    "query-string",
    "socket.io-client",
    "superagent",
    "supertest",
    // Cryptography, tokens, templates, logs.
    "argon2",
    "bcrypt",
    "bcryptjs",
    "crypto-js",
    "ejs",
    "handlebars",
    "jose",
    "jsonwebtoken",
    "mustache",
    "nunjucks",
    "pino",
    "pug",
    "winston",
    // Databases (clients that do not read the environment). Not `pg` (PGHOST, PGUSER,
    // PGPASSWORD... when the app does not pass them), nor what loads it for the app (`knex`,
    // `sequelize`, `drizzle-orm`), nor `mongodb` and `mongoose` (AWS credentials read from the
    // environment for MONGODB-AWS), nor `nodemailer` (ETHEREAL_API, ETHEREAL_API_KEY...
    // for test accounts).
    "better-sqlite3",
    "ioredis",
    "mysql2",
    "redis",
    "sqlite3",
    // Runtime and tests.
    "@babel/runtime",
    "@faker-js/faker",
    "@jest/globals",
    "@testing-library/jest-dom",
    "@testing-library/react",
    "@testing-library/user-event",
    "chai",
    "core-js",
    "jest",
    "mocha",
    "nock",
    "reflect-metadata",
    "regenerator-runtime",
    "sinon",
    "source-map-support",
    "tslib",
    "vitest",
];

/// The servers the detector reads otherwise than through their calls: file-based routes
/// (`file_convention`) or hand-written routing (`serves`).
const FILE_ROUTED: &[&str] = &["koa", "next", "nuxt", "@sveltejs/kit"];

/// A package the detector reads, or reports with its own site.
fn is_read(package: &str) -> bool {
    FRAMEWORKS.contains(&package)
        || COMMANDER.contains(&package)
        || package == "yargs"
        || UNSUPPORTED_PARSERS.contains(&package)
        || ENV_LIBRARIES.contains(&package)
        || OTHER_SERVERS.contains(&package)
        || OTHER_SERVER_PREFIXES.iter().any(|p| package.starts_with(p))
        || FILE_ROUTED.contains(&package)
        || package.starts_with("@remix-run/")
}

/// A read package that has a site only if it is used (`library_used`).
fn reported_on_use(package: &str) -> bool {
    ENV_LIBRARIES.contains(&package)
        || OTHER_SERVERS.contains(&package)
        || OTHER_SERVER_PREFIXES.iter().any(|p| package.starts_with(p))
}

impl Collector {
    /// Fills `unknown_packages`: one package per file, at its first line. An environment library
    /// or a server without a detector, loaded for its effect (`import "x/register"`), has no
    /// site of use: it is set here, because the import alone runs it. An import that binds a
    /// name never used has none: TypeScript erases it.
    pub(super) fn report_unknown_packages(&mut self) {
        let mut seen = HashSet::new();
        let mut unknown = Vec::new();
        let mut loaded = Vec::new();
        for value in self.imports.values() {
            let package = value.package.as_str();
            if super::imports::is_relative_package(package)
                || value.builtin_prefix
                || NODE_BUILTINS.contains(&package)
            {
                continue;
            }
            if is_read(package) {
                if value.bare && reported_on_use(package) {
                    loaded.push((package.to_string(), value.line));
                }
            } else if !KNOWN_INERT.contains(&package) && seen.insert(package.to_string()) {
                unknown.push((package.to_string(), value.line));
            }
        }
        for (package, line) in loaded {
            if !self.reported_libs.contains(&package) {
                self.library_used(&package, line);
            }
        }
        self.out.unknown_packages = unknown;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::obligations::Family;
    use crate::obligations::surface::Surface;

    fn run(source: &str) -> Surface {
        super::super::surface("src/app.ts", source)
    }

    fn unknown(source: &str) -> Vec<(String, u32)> {
        run(source).unknown_packages
    }

    fn names(source: &str) -> Vec<String> {
        unknown(source).into_iter().map(|(p, _)| p).collect()
    }

    #[test]
    fn every_way_of_loading_a_package_lists_it_once_at_its_first_line() {
        let source = "import a from 'pkg-a';
            import * as b from '@scope/pkg-b/sub/path';
            const c = require('pkg-c/lib');
            require('pkg-d');
            const e = await import('pkg-e');
            export { f } from 'pkg-f';
            export * from 'pkg-g';
            import 'pkg-h';
            import again from 'pkg-a/other';
            import { type T, value } from 'pkg-i';
";
        assert_eq!(
            unknown(source),
            [
                ("pkg-a".to_string(), 1),
                ("@scope/pkg-b".to_string(), 2),
                ("pkg-c".to_string(), 3),
                ("pkg-d".to_string(), 4),
                ("pkg-e".to_string(), 5),
                ("pkg-f".to_string(), 6),
                ("pkg-g".to_string(), 7),
                ("pkg-h".to_string(), 8),
                ("pkg-i".to_string(), 10),
            ]
        );
    }

    #[test]
    fn relative_builtin_type_only_read_and_inert_packages_are_not_listed() {
        let source = "import a from './a';
            import b from '../b';
            import c from '#internal';
            import fs from 'node:fs';
            import path from 'path';
            import { test } from 'node:test';
            import { Database } from 'bun:sqlite';
            import type { T } from 'typed-a';
            import { type U, type V } from 'typed-b';
            export type { W } from 'typed-c';
            export { type X } from 'typed-d';
            export type * from 'typed-e';
            import express from 'express';
            import { Command } from 'commander';
            import yargs from 'yargs/yargs';
            import minimist from 'minimist';
            import env from 'envalid';
            import { Controller } from '@nestjs/common';
            import Link from 'next/link';
            import _ from 'lodash/fp';
            import chalk from 'chalk';
            import { z } from 'zod';
";
        assert_eq!(names(source), Vec::<String>::new());
    }

    #[test]
    fn packages_that_can_hide_a_surface_are_listed() {
        // A4, A5, A8: an environment plugin, route decorators, an argument parser without a
        // detector; and those that are never inert.
        let source = "import fastifyEnv from '@fastify/env';
            import { JsonController } from 'routing-controllers';
            import { controller } from 'inversify-express-utils';
            import { cli } from 'cleye';
            import 'dotenv/config';
            import createDebug from 'debug';
            import cors from 'cors';
            import Router from 'express-promise-router';
";
        assert_eq!(
            names(source),
            [
                "@fastify/env",
                "routing-controllers",
                "inversify-express-utils",
                "cleye",
                "dotenv",
                "debug",
                "cors",
                "express-promise-router",
            ]
        );
    }

    #[test]
    fn libraries_that_read_the_environment_for_the_app_are_not_inert() {
        // They read variables for the app (PGHOST, AWS_ACCESS_KEY_ID, SC_ATTR, ETHEREAL_API):
        // they stay listed. Controls: clients that read nothing of the kind.
        let source = "import knex from 'knex';
            import { Sequelize } from 'sequelize';
            import { drizzle } from 'drizzle-orm/node-postgres';
            import { MongoClient } from 'mongodb';
            import mongoose from 'mongoose';
            import styled from 'styled-components';
            import nodemailer from 'nodemailer';
            import Redis from 'ioredis';
            import Database from 'better-sqlite3';
";
        assert_eq!(
            names(source),
            [
                "knex",
                "sequelize",
                "drizzle-orm",
                "mongodb",
                "mongoose",
                "styled-components",
                "nodemailer",
            ]
        );
    }

    #[test]
    fn a_read_library_loaded_for_its_effect_is_a_site_of_its_own() {
        let s = run("import 'dotenv-flow/config';
const a = process.env.A;");
        let env: Vec<&str> = s
            .unresolved
            .iter()
            .filter(|u| u.family == Family::Env)
            .map(|u| u.reason.as_str())
            .collect();
        assert_eq!(
            env,
            ["environment is read through dotenv-flow, which has no detector"]
        );
        assert!(s.unknown_packages.is_empty());
        let s = run("require('socket.io');");
        assert_eq!(s.unresolved.len(), 1, "{:?}", s.unresolved);
        // An imported name never used: TypeScript erases the import.
        assert!(run("import lib from 'convict';").unresolved.is_empty());
    }

    #[test]
    fn the_inert_list_holds_no_package_that_can_hide_a_surface() {
        let forbidden = [
            "env",
            "conf",
            "setting",
            "rout",
            "debug",
            "middleware",
            "plugin",
            "argv",
            "args",
            "cli-parse",
            "express",
            "koa",
            "fastify",
            "hono",
            "yargs",
            "commander",
        ];
        for package in KNOWN_INERT {
            assert!(
                !forbidden.iter().any(|f| package.contains(f)),
                "{package} must not be inert"
            );
            assert!(!is_read(package), "{package} is read by the detector");
            assert!(!NODE_BUILTINS.contains(package), "{package} is built in");
        }
        let unique: HashSet<&&str> = KNOWN_INERT.iter().collect();
        assert_eq!(unique.len(), KNOWN_INERT.len());
        assert!((150..=250).contains(&KNOWN_INERT.len()));
    }
}
