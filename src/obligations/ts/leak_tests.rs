//! The inverted rule: any reference to a tracked object (`process`, the environment, the
//! parser object) that is not consumed by a recognised form is a site; a parser received
//! from elsewhere is read with the scope written here and flagged.

use super::surface;
use crate::obligations::Family;
use crate::obligations::surface::Surface;

fn run(source: &str) -> Surface {
    surface("src/app.ts", source)
}

fn run_js(source: &str) -> Surface {
    surface("src/app.js", source)
}

fn items(s: &Surface, family: Family) -> Vec<String> {
    let mut out: Vec<String> = s
        .found
        .iter()
        .filter(|f| f.family == family)
        .map(|f| match &f.scope {
            Some(scope) => format!("{scope}/{}", f.name),
            None => f.name.clone(),
        })
        .collect();
    out.sort();
    out
}

fn reasons(s: &Surface, family: Family) -> Vec<String> {
    s.unresolved
        .iter()
        .filter(|u| u.family == family)
        .map(|u| u.reason.clone())
        .collect()
}

fn has_reason(s: &Surface, family: Family, start: &str) -> bool {
    reasons(s, family).iter().any(|r| r.starts_with(start))
}

const PROCESS_LEAK: &str = "the process object is passed on";
const PARSER_LEAK: &str = "the parser object leaves this file";
const RECEIVED: &str = "the parser object comes from a parameter or another module";
const ENV_EXPORTED: &str = "the environment object is exported";

// --- A2: an exported alias of the environment ---

#[test]
fn an_exported_environment_alias_is_a_site() {
    for source in [
        "export const env = process.env;",
        "const e = process.env; export { e };",
        "const e = process.env; export { e as config };",
        "const { env } = process; export { env };",
        "export const env = import.meta.env;",
        "module.exports.env = process.env;",
        "exports.env = process.env;",
        "export { env } from 'node:process';",
    ] {
        let s = run(source);
        assert_eq!(
            reasons(&s, Family::Env).len(),
            1,
            "{source}: {:?}",
            s.unresolved
        );
        assert!(items(&s, Family::Env).is_empty(), "{source}");
    }
    // The ESM forms say why.
    for source in [
        "export const env = process.env;",
        "const e = process.env; export { e };",
        "export { env } from 'node:process';",
    ] {
        assert!(
            has_reason(&run(source), Family::Env, ENV_EXPORTED),
            "{source}"
        );
    }
}

#[test]
fn an_environment_imported_from_a_project_module_names_nothing() {
    // The site is on the exporter's side: here, nothing proves that `env` is the environment.
    let s = run("import { env } from './config.js';\nexport const x = env.CROSS_FILE;");
    assert!(s.found.is_empty(), "{:?}", s.found);
    assert!(s.unresolved.is_empty(), "{:?}", s.unresolved);
}

#[test]
fn an_exported_variable_read_from_the_environment_is_not_a_leak() {
    let s = run("export const PORT = process.env.PORT; export const { HOST } = process.env;");
    assert_eq!(items(&s, Family::Env), ["HOST", "PORT"]);
    assert!(s.unresolved.is_empty(), "{:?}", s.unresolved);
}

// --- A3: every way to reach `process` ---

#[test]
fn nested_destructuring_of_process_names_each_variable() {
    let s = run(
        "const { env: { NESTED, D = \"x\" }, platform } = process;\nexport const f = () => NESTED + D;",
    );
    assert_eq!(items(&s, Family::Env), ["D", "NESTED"]);
    assert!(s.unresolved.is_empty(), "{:?}", s.unresolved);
    let s = run("const { env: { A, ...others } } = process;");
    assert_eq!(items(&s, Family::Env), ["A"]);
    assert_eq!(reasons(&s, Family::Env).len(), 1);
}

#[test]
fn a_process_alias_and_a_required_process_are_followed() {
    let s = run(r#"
        const p = process;
        const q = globalThis.process;
        export const a = p.env.VIA_ALIAS;
        export const b = q.env.VIA_GLOBAL;
        export const c = require("process").env.VIA_REQUIRE;
        export const d = require("node:process").env.VIA_NODE;
        const { env: e } = p;
        export const f = e.VIA_DESTRUCTURED_ALIAS;
    "#);
    assert_eq!(
        items(&s, Family::Env),
        [
            "VIA_ALIAS",
            "VIA_DESTRUCTURED_ALIAS",
            "VIA_GLOBAL",
            "VIA_NODE",
            "VIA_REQUIRE"
        ]
    );
    assert!(s.unresolved.is_empty(), "{:?}", s.unresolved);
}

#[test]
fn process_leaving_by_any_other_form_is_a_site_in_env_command_and_flag() {
    for source in [
        "configure(process);",
        "export default process;",
        "const p = process; export { p };",
        "module.exports = { process };",
        "const { ...all } = process;",
        "const { [key]: v } = process;",
        "export function f() { return process; }",
        "export const f = () => globalThis.process;",
        "const x = process || {};",
        "const v = process[name];",
        "store.proc = process;",
        "new Worker(require('process'));",
        "export * from 'node:process';",
        "const list = [process];",
    ] {
        let s = run(source);
        for family in [Family::Env, Family::Command, Family::Flag] {
            assert!(
                has_reason(&s, family, PROCESS_LEAK),
                "{source}: {family:?} {:?}",
                s.unresolved
            );
        }
    }
}

#[test]
fn uses_that_consume_process_are_not_leaks() {
    let s = run(r#"
        if (typeof process !== "undefined" && process.version) {}
        if (process) {}
        const isNode = !!process;
        process.exit(1);
        process.on("exit", () => {});
        const { stdout, platform } = process;
        const cwd = process.cwd();
        const p = process;
        p.stdout.write("x");
    "#);
    assert!(s.unresolved.is_empty(), "{:?}", s.unresolved);
}

#[test]
fn a_local_named_process_is_not_the_global() {
    let s = run("const process = spawn('ls'); watch(process); export { process };");
    assert!(s.unresolved.is_empty(), "{:?}", s.unresolved);
}

// --- neighbouring areas: Deno, Bun, import.meta ---

#[test]
fn deno_env_and_bun_env_leaving_are_sites() {
    for source in [
        "const e = Deno.env; e.get('X');",
        "use(Deno.env);",
        "const e = Bun.env; export { e };",
        "const e = import.meta.env; export default e;",
    ] {
        let s = run(source);
        assert_eq!(
            reasons(&s, Family::Env).len(),
            1,
            "{source}: {:?}",
            s.unresolved
        );
    }
    let s = run("const a = Deno.env.get('A'); const b = Bun.env.B;");
    assert_eq!(items(&s, Family::Env), ["A", "B"]);
    assert!(s.unresolved.is_empty(), "{:?}", s.unresolved);
}

// --- the parser object that leaves ---

#[test]
fn a_parser_object_leaving_the_file_is_a_site() {
    for source in [
        "import { Command } from 'commander'; export const program = new Command(); program.option('--root-flag');",
        "import { Command } from 'commander'; const program = new Command(); register(program);",
        "import { Command } from 'commander'; const program = new Command(); export default program;",
        "import { Command } from 'commander'; const program = new Command(); export { program };",
        "import { Command } from 'commander'; const program = new Command(); module.exports = program;",
        "import { Command } from 'commander'; export function make() { return new Command().option('-x'); }",
        "import { Command } from 'commander'; export const make = () => new Command();",
        "import { program } from 'commander'; setup(program.option('-v'));",
        "import yargs from 'yargs'; const y = yargs(process.argv.slice(2)).option('a', {}); export default y;",
        "import { Command } from 'commander'; const holder = {}; holder.cli = new Command();",
    ] {
        let s = run(source);
        for family in [Family::Command, Family::Flag] {
            assert!(
                has_reason(&s, family, PARSER_LEAK),
                "{source}: {family:?} {:?}",
                s.unresolved
            );
        }
    }
}

#[test]
fn a_parser_consumed_in_its_file_is_not_a_leak() {
    let s = run(r#"
        import { Command } from "commander";
        const program = new Command();
        const sub = new Command("sub");
        sub.option("--deep");
        program.addCommand(sub);
        program.command("run").option("-f").action(() => {});
        const opts = program.parse().opts();
        export const verbose = opts.verbose;
    "#);
    assert_eq!(items(&s, Family::Command), ["run", "sub"]);
    assert_eq!(items(&s, Family::Flag), ["run/-f", "sub/--deep"]);
    assert!(s.unresolved.is_empty(), "{:?}", s.unresolved);
    // The result of a strict yargs is not the parser: passing it on is not a leak (when not
    // strict, it is one: see below).
    let s = run(
        "import yargs from 'yargs';\nconst argv = yargs(process.argv.slice(2)).option('port', {}).strict().parse();\nrun(argv);",
    );
    assert_eq!(items(&s, Family::Flag), ["--port"]);
    assert!(s.unresolved.is_empty(), "{:?}", s.unresolved);
}

// --- A1: a parser received from elsewhere ---

#[test]
fn a_parser_imported_from_a_project_module_is_read_and_flagged() {
    let s = run_js(
        "import { program } from \"./program.js\";\nprogram.command(\"build\").option(\"--watch\");\nprogram.parse();\n",
    );
    assert_eq!(items(&s, Family::Command), ["build"]);
    assert_eq!(items(&s, Family::Flag), ["build/--watch"]);
    for family in [Family::Command, Family::Flag] {
        assert_eq!(reasons(&s, family).len(), 1, "{family:?}");
        assert!(has_reason(&s, family, RECEIVED), "{family:?}");
    }
    assert_eq!(s.unresolved[0].line, 2);
}

#[test]
fn a_parser_received_as_a_parameter_is_read_and_flagged() {
    let s = run_js(
        "export function register(p) {\n  p.command(\"deploy\").option(\"--force\");\n  const sub = p.command(\"sync\");\n  sub.option(\"-n, --dry-run\");\n}\n",
    );
    assert_eq!(items(&s, Family::Command), ["deploy", "sync"]);
    assert_eq!(
        items(&s, Family::Flag),
        ["deploy/--force", "sync/--dry-run"]
    );
    assert!(has_reason(&s, Family::Command, RECEIVED));
    assert!(has_reason(&s, Family::Flag, RECEIVED));
    // The same file, with commander imported: same reading, same site.
    let s = run(
        "import { Command } from 'commander';\nexport function register(p: Command) {\n  p.command('deploy').option('--force');\n}\n",
    );
    assert_eq!(items(&s, Family::Command), ["deploy"]);
    assert_eq!(items(&s, Family::Flag), ["deploy/--force"]);
    assert!(has_reason(&s, Family::Command, RECEIVED));
    assert!(has_reason(&s, Family::Flag, RECEIVED));
}

#[test]
fn calls_without_the_shape_of_a_parser_are_not_read_as_one() {
    for source in [
        // A bot: `.command(name, callback)`.
        "export function setup(bot) { bot.command('start', (ctx) => ctx.reply('hi')); }",
        // A schema: neither a command nor a flag.
        "export function up(table) { table.string('email'); table.boolean('active'); }",
        // A widget: the option is not a flag.
        "export function f(w) { w.option('disabled', true); }",
        // A global name, neither a parameter nor an import from the project.
        "const x = list.command('a'); list.option('-p');",
    ] {
        let s = run_js(source);
        assert!(s.found.is_empty(), "{source}: {:?}", s.found);
        assert!(s.unresolved.is_empty(), "{source}: {:?}", s.unresolved);
    }
}

#[test]
fn a_yargs_builder_parameter_is_the_parser_of_this_file() {
    let s = run(
        "import yargs from 'yargs';\nyargs(process.argv.slice(2)).command('serve', 'start', (y) => y.option('port', {})).parse();",
    );
    assert_eq!(items(&s, Family::Flag), ["serve/--port"]);
    assert!(s.unresolved.is_empty(), "{:?}", s.unresolved);
}

// --- B2: a command built with a name, attached elsewhere ---

#[test]
fn a_named_command_attached_elsewhere_scopes_its_flags_and_is_a_site() {
    let s = run(
        "import { Command } from 'commander';\nexport function makeSub() {\n  return new Command('sub').option('--deep');\n}\n",
    );
    assert!(items(&s, Family::Command).is_empty(), "{:?}", s.found);
    assert_eq!(items(&s, Family::Flag), ["sub/--deep"]);
    for family in [Family::Command, Family::Flag] {
        assert!(
            has_reason(
                &s,
                family,
                "command sub is declared here but attached elsewhere"
            ),
            "{family:?}: {:?}",
            s.unresolved
        );
    }
    let s = run(
        "import { Command } from 'commander';\nconst sub = new Command('sub');\nsub.option('--deep');\n",
    );
    assert_eq!(items(&s, Family::Flag), ["sub/--deep"]);
    assert!(has_reason(
        &s,
        Family::Command,
        "command sub is declared here but attached elsewhere"
    ));
}

#[test]
fn a_named_root_program_keeps_global_flags() {
    for source in [
        "import { Command } from 'commander'; const p = new Command('tool'); p.option('-g'); p.parse();",
        "import { Command } from 'commander'; new Command('tool').option('-g').parse();",
        "import { Command } from 'commander'; const p = new Command('tool'); p.option('-g'); p.command('x');",
    ] {
        let s = run(source);
        assert!(
            items(&s, Family::Flag).contains(&"-g".to_string()),
            "{source}"
        );
        assert!(s.unresolved.is_empty(), "{source}: {:?}", s.unresolved);
    }
}

// --- A6, A7: undeclared arguments ---

#[test]
fn undeclared_arguments_accepted_or_read_by_hand_are_flag_sites() {
    for source in [
        "import { program } from 'commander'; program.option('-d').allowUnknownOption(); program.parse();",
        "import { program } from 'commander'; program.passThroughOptions(); program.parse();",
        "import { program } from 'commander'; program.allowExcessArguments(); program.parse();",
        "import { program } from 'commander'; program.parse(); const rest = program.args;",
        "import { Command } from 'commander'; const c = new Command(); c.parse(); use(c.rawArgs);",
        "import { program } from 'commander'; const { unknown } = program.parseOptions(['-x']);",
    ] {
        let s = run(source);
        assert!(!reasons(&s, Family::Flag).is_empty(), "{source}");
    }
    let s = run("import { program } from 'commander'; program.allowUnknownOption(false).parse();");
    assert!(s.unresolved.is_empty(), "{:?}", s.unresolved);
}

#[test]
fn an_executable_subcommand_returns_its_parent() {
    let s = run(
        "import { program } from 'commander';\nprogram.command('install [pkg]', 'install packages').option('-g');\nprogram.parse();",
    );
    assert_eq!(items(&s, Family::Command), ["install"]);
    assert_eq!(items(&s, Family::Flag), ["-g", "install/[pkg]"]);
    assert_eq!(
        reasons(&s, Family::Flag),
        ["flags of executable subcommand install are read by another executable"]
    );
}

// --- yargs and parseArgs that accept unknown arguments ---

#[test]
fn a_lenient_yargs_or_parse_args_is_a_flag_site() {
    for source in [
        "import yargs from 'yargs'; yargs(process.argv.slice(2)).option('a', {}).strict(false).parse();",
        "import yargs from 'yargs'; yargs(process.argv.slice(2)).parserConfiguration({ 'unknown-options-as-args': true }).parse();",
        "import { parseArgs } from 'node:util'; parseArgs({ strict: false, options: { a: { type: 'string' } } });",
        "import { parseArgs } from 'node:util'; parseArgs({ tokens: true, options: { a: { type: 'string' } } });",
    ] {
        let s = run(source);
        assert!(!reasons(&s, Family::Flag).is_empty(), "{source}");
    }
    // Without `strict`, positionals are allowed too.
    let s =
        run("import { parseArgs } from 'node:util'; parseArgs({ strict: false, options: {} });");
    assert_eq!(
        reasons(&s, Family::Command),
        ["positionals of parseArgs are read by hand"]
    );
    let s = run("import yargs from 'yargs'; yargs(process.argv.slice(2)).strict().parse();");
    assert!(s.unresolved.is_empty(), "{:?}", s.unresolved);
}

// --- B1: an object from another package is never a route ---

#[test]
fn a_route_shaped_call_on_an_object_from_another_package_is_a_site() {
    let s = run_js(
        r#"
        import memjs from "memjs";
        const client = memjs.createClient();
        client.get("/cache-key", (err, v) => v);
        client.post("/remote/api", { a: 1 }, (err, v) => v);
        client.get("no-slash", (err, v) => v);
    "#,
    );
    assert!(items(&s, Family::Route).is_empty(), "{:?}", s.found);
    let routes = reasons(&s, Family::Route);
    assert_eq!(routes.len(), 2, "{routes:?}");
    assert!(routes[0].starts_with("route-shaped call on an object from memjs"));
    // A `KNOWN_INERT` package declares no route: its object carries none.
    let s = run_js(
        "import redis from 'redis';
const client = redis.createClient();
client.get('/cache-key', (err, v) => v);",
    );
    assert!(
        s.found.is_empty() && s.unresolved.is_empty(),
        "{:?}",
        s.unresolved
    );
}

#[test]
fn a_parameter_in_a_file_that_imports_another_package_and_no_framework_is_a_site() {
    let s = run_js(
        r#"
        import redis from "redis";
        export function fetchUser(client, id) {
          client.get("/cache-key", (err, v) => v);
        }
    "#,
    );
    assert!(items(&s, Family::Route).is_empty(), "{:?}", s.found);
    assert_eq!(reasons(&s, Family::Route).len(), 1, "{:?}", s.unresolved);
    // Without another package, or on an object from a project module, the route stays named.
    let s = run_js("export function mount(app) { app.get('/hidden', (q, s) => s.end()); }");
    assert_eq!(items(&s, Family::Route), ["GET /hidden"]);
    let s = run_js(
        "import { z } from 'zod';\nimport { router } from './router.js';\nrouter.get('/x', (q, s) => s.end());",
    );
    assert_eq!(items(&s, Family::Route), ["GET /x"]);
}

#[test]
fn a_client_call_without_a_handler_is_nothing() {
    let s = run_js("import axios from 'axios';\naxios.get('/api');\naxios.post('/api', { a: 1 });");
    assert!(
        s.found.is_empty() && s.unresolved.is_empty(),
        "{:?}",
        s.unresolved
    );
}

// --- the environment object that leaves: inverted rule and the `{ env }` exception ---

const WHOLE_ENV: &str = "the whole environment object is used";

#[test]
fn the_environment_or_an_alias_leaving_by_any_form_is_a_whole_environment_site() {
    for source in [
        "export function f() { return process.env; }",
        "function f() { const e = process.env; return e; }",
        "const e = process.env; export const g = () => e;",
        "configure(process.env);",
        "const e = process.env; configure(e);",
        "const cfg = { vars: process.env };",
        "const list = [process.env];",
        "const copy = { ...process.env };",
        "const keys = Object.keys(process.env);",
        "const e = process.env; for (const k in e) {}",
        "const v = process.env[name];",
        "const { env } = process; use(env);",
        "spawn('ls', [], makeOptions(process.env));",
        "spawn('ls', [], { cwd: process.env });",
    ] {
        let s = run(source);
        assert!(
            !reasons(&s, Family::Env).is_empty(),
            "{source}: {:?}",
            s.unresolved
        );
    }
    assert!(has_reason(
        &run("configure(process.env);"),
        Family::Env,
        WHOLE_ENV
    ));
}

#[test]
fn the_environment_handed_to_a_call_as_the_env_option_is_not_a_site() {
    for source in [
        "import { spawn } from 'node:child_process'; spawn('ls', [], { env: process.env });",
        "import { execa } from 'execa'; await execa('ls', [], { env: { ...process.env, X: '1' } });",
        "import cp from 'node:child_process'; cp.fork('w.js', [], { env: process.env });",
        "import spawn from 'cross-spawn'; const e = process.env; spawn('ls', [], { stdio: 'inherit', env: e });",
        "const { spawnSync } = require('child_process'); spawnSync('ls', { env: process.env });",
        "require('child_process').execFile('ls', { env: process.env });",
        "import { Worker } from 'node:worker_threads'; new Worker('w.js', { env: process.env });",
    ] {
        let s = run(source);
        assert!(s.unresolved.is_empty(), "{source}: {:?}", s.unresolved);
    }
    // A name read alongside stays an obligation.
    let s = run(
        "import { execa } from 'execa';\nexeca('ls', [], { env: { ...process.env, PATH: process.env.EXTRA_PATH } });",
    );
    assert_eq!(items(&s, Family::Env), ["EXTRA_PATH"]);
    assert!(s.unresolved.is_empty(), "{:?}", s.unresolved);
}

// --- `process.argv` taken apart by destructuring ---

#[test]
fn argv_taken_apart_from_process_is_a_raw_arguments_site() {
    for source in [
        "const { argv: [, , x] } = process;",
        "const { argv } = process; export const first = argv[2];",
    ] {
        let s = run(source);
        for family in [Family::Command, Family::Flag] {
            assert!(
                has_reason(&s, family, "process.argv is read directly"),
                "{source}: {family:?} {:?}",
                s.unresolved
            );
        }
    }
}

// --- yargs' parsed object when yargs is not strict ---

const NOT_DECLARED: &str = "is read but not declared";
const PARSED_LEAK: &str = "the parsed arguments object is passed on";

fn flag_reasons(source: &str) -> Vec<String> {
    reasons(&run(source), Family::Flag)
}

#[test]
fn an_undeclared_read_on_a_lenient_yargs_result_is_a_flag_site() {
    let s = run(r#"
        import yargs from "yargs";
        import { hideBin } from "yargs/helpers";
        const argv = yargs(hideBin(process.argv)).option("port", { alias: "p" }).argv;
        console.log(argv.port, argv.p, argv._, argv.$0, argv.secret);
    "#);
    assert_eq!(
        reasons(&s, Family::Flag),
        ["argv.secret is read but not declared"]
    );
    for source in [
        "import yargs from 'yargs'; const a = yargs(process.argv.slice(2)).parse(); use(a.hidden);",
        "import yargs from 'yargs'; const a = await yargs(process.argv.slice(2)).parseAsync(); if (a['hidden']) {}",
        "import yargs from 'yargs'; const { hidden } = yargs(process.argv.slice(2)).parseSync();",
        "import yargs from 'yargs'; const a = yargs(process.argv.slice(2)).argv; const b = a; b.hidden;",
        "import yargs from 'yargs'; const a = yargs(process.argv.slice(2)).argv; if ('hidden' in a) {}",
        "import yargs from 'yargs'; yargs(process.argv.slice(2)).command('serve', 'start', (y) => y.option('port', {}), (argv) => argv.hidden).parse();",
        "import yargs from 'yargs'; yargs(process.argv.slice(2)).command('serve', 'start', {}, ({ port, hidden }) => port).parse();",
        "import yargs from 'yargs'; yargs(process.argv.slice(2)).middleware((argv) => { argv.hidden; }).parse();",
    ] {
        let found = flag_reasons(source);
        assert!(
            found.iter().any(|r| r.ends_with(NOT_DECLARED)),
            "{source}: {found:?}"
        );
    }
}

#[test]
fn a_lenient_yargs_result_leaving_or_taken_apart_is_a_flag_site() {
    for source in [
        "import yargs from 'yargs'; const a = yargs(process.argv.slice(2)).argv; run(a);",
        "import yargs from 'yargs'; const a = yargs(process.argv.slice(2)).argv; const o = { ...a };",
        "import yargs from 'yargs'; const a = yargs(process.argv.slice(2)).argv; Object.keys(a);",
        "import yargs from 'yargs'; const { port, ...rest } = yargs(process.argv.slice(2)).option('port', {}).argv;",
        "import yargs from 'yargs'; const a = yargs(process.argv.slice(2)).argv; const v = a[key];",
        "import yargs from 'yargs'; export default yargs(process.argv.slice(2)).argv;",
        "import yargs from 'yargs'; export const f = () => yargs(process.argv.slice(2)).parse();",
    ] {
        let found = flag_reasons(source);
        assert!(
            found.iter().any(|r| r.starts_with(PARSED_LEAK)),
            "{source}: {found:?}"
        );
    }
}

#[test]
fn a_strict_yargs_or_declared_reads_only_give_no_site() {
    for source in [
        // Strict: yargs refuses undeclared flags.
        "import yargs from 'yargs'; const a = yargs(process.argv.slice(2)).strict().argv; run(a); a.other;",
        "import yargs from 'yargs'; const a = yargs(process.argv.slice(2)).strictOptions().parse(); run(a);",
        // Not strict, but every read is declared (alias, kebab-case and camelCase).
        "import yargs from 'yargs'; const a = yargs(process.argv.slice(2)).option('dry-run', { alias: 'n' }).boolean('verbose').argv; a.dryRun; a['dry-run']; a.n; a.verbose; a._;",
        "import yargs from 'yargs'; const { port, p } = yargs(process.argv.slice(2)).option('port', {}).alias('p', 'port').argv;",
        "import yargs from 'yargs'; yargs(process.argv.slice(2)).command('get <url>', 'fetch', {}, ({ url }) => url).parse();",
        "import yargs from 'yargs'; if (yargs(process.argv.slice(2)).option('x', {}).argv.x) {}",
    ] {
        let s = run(source);
        assert!(s.unresolved.is_empty(), "{source}: {:?}", s.unresolved);
    }
    // `.strict()` of another library does not make yargs strict.
    let found = flag_reasons(
        "import yargs from 'yargs'; import { z } from 'zod'; const S = z.object({}).strict(); const a = yargs(process.argv.slice(2)).argv; a.hidden;",
    );
    assert_eq!(found, ["argv.hidden is read but not declared"]);
}

#[test]
fn parse_args_without_strict_is_already_a_flag_site_whatever_is_read() {
    let s = run(
        "import { parseArgs } from 'node:util'; const { values } = parseArgs({ strict: false, allowPositionals: false, options: { a: { type: 'string' } } }); values.a; values.other;",
    );
    assert_eq!(
        reasons(&s, Family::Flag),
        ["the parser accepts arguments it does not declare, so they are read by hand"]
    );
}

// --- yargs: keys declared outside `.option()`, strictness per parser, `commandDir` ---

fn flag_details(s: &Surface) -> Vec<(String, Option<String>)> {
    let mut out: Vec<(String, Option<String>)> = s
        .found
        .iter()
        .filter(|f| f.family == Family::Flag)
        .map(|f| (f.name.clone(), f.detail.clone()))
        .collect();
    out.sort();
    out
}

#[test]
fn yargs_keys_declared_by_other_methods_are_flags() {
    let s = run(
        "import yargs from 'yargs'; yargs(process.argv.slice(2)).boolean('verbose').default('port', 3000).argv;",
    );
    assert_eq!(items(&s, Family::Flag), ["--port", "--verbose"]);
    // String, array of strings and object keys; `.config({...})` carries values.
    let s = run(r#"
        import yargs from "yargs";
        yargs(process.argv.slice(2))
          .string(["host", "name"])
          .default({ retries: 3 })
          .describe({ host: "h" })
          .choices("mode", ["a", "b"])
          .count("v")
          .group(["host"], "Net:")
          .implies("cert", "key")
          .conflicts({ quiet: "loud" })
          .nargs("files", 2)
          .coerce("when", Date.parse)
          .requiresArg("token")
          .normalize("dir")
          .hide("secret")
          .deprecateOption("old", "use new")
          .demandOption(["must"])
          .config("settings")
          .config({ ignored: 1 })
          .parse();
    "#);
    assert_eq!(
        items(&s, Family::Flag),
        [
            "--cert",
            "--dir",
            "--files",
            "--host",
            "--key",
            "--loud",
            "--mode",
            "--must",
            "--name",
            "--old",
            "--quiet",
            "--retries",
            "--secret",
            "--settings",
            "--token",
            "--when",
            "-v"
        ]
    );
    assert!(s.unresolved.is_empty(), "{:?}", s.unresolved);
}

#[test]
fn a_yargs_key_named_twice_is_one_flag_with_its_aliases() {
    let s = run(
        "import yargs from 'yargs'; yargs(process.argv.slice(2)).option('port', { type: 'number' }).default('port', 80).alias('p', 'port').describe('port', 'x').parse();",
    );
    assert_eq!(
        flag_details(&s),
        [("--port".to_string(), Some("-p (number)".to_string()))]
    );
    let s = run(
        "import yargs from 'yargs'; yargs(process.argv.slice(2)).alias({ v: ['verbose', 'loud'] }).boolean('verbose').parse();",
    );
    assert_eq!(
        flag_details(&s),
        [("-v".to_string(), Some("--verbose --loud".to_string()))]
    );
}

#[test]
fn a_yargs_key_that_is_not_a_literal_is_a_site_and_other_objects_are_not_read() {
    let s = run("import yargs from 'yargs'; yargs(process.argv.slice(2)).boolean(flags).parse();");
    assert_eq!(
        reasons(&s, Family::Flag),
        ["option name is not a string literal"]
    );
    let s = run(
        "import yargs from 'yargs'; const s = schema.string('email').default('x', 1); yargs(process.argv.slice(2)).parse();",
    );
    assert!(items(&s, Family::Flag).is_empty(), "{:?}", s.found);
}

#[test]
fn strict_applies_only_to_the_parser_it_is_set_on() {
    let two = ["argv.two is read but not declared"];
    assert_eq!(
        flag_reasons(
            "import yargs from 'yargs'; const a = yargs(process.argv.slice(2)).strict().argv; const b = yargs(['x']).argv; a.one; b.two;"
        ),
        two
    );
    assert_eq!(
        flag_reasons(
            "import yargs from 'yargs'; const y = yargs(process.argv.slice(2)); y.strict(); const other = yargs([]); const a = y.parse(); const b = other.parse(); a.one; b.two;"
        ),
        two
    );
    // A command's builder makes that command strict, and only that one.
    assert_eq!(
        flag_reasons(
            "import yargs from 'yargs'; yargs(process.argv.slice(2)).command('a', 'A', (y) => y.strict(), (argv) => argv.one).command('b', 'B', (y) => y, (argv) => argv.two).parse();"
        ),
        two
    );
    // A `.strict()` whose parser is not known makes nothing strict.
    assert_eq!(
        flag_reasons(
            "import yargs from 'yargs'; export function harden(p) { p.strict(); }\nconst a = yargs(process.argv.slice(2)).argv; a.two;"
        ),
        two
    );
}

#[test]
fn command_dir_is_a_site_in_command_and_flag() {
    let s =
        run("import yargs from 'yargs'; yargs(process.argv.slice(2)).commandDir('cmds').parse();");
    for family in [Family::Command, Family::Flag] {
        assert!(
            has_reason(&s, family, "commands are loaded from a directory"),
            "{family:?}: {:?}",
            s.unresolved
        );
    }
}

#[test]
fn the_environment_handed_to_a_constructor_as_the_env_option_is_not_a_site() {
    let s = run(
        "import { Worker } from 'node:worker_threads'; new Worker('w.js', { env: process.env });",
    );
    assert!(s.unresolved.is_empty(), "{:?}", s.unresolved);
    let s = run(
        "import { Worker } from 'node:worker_threads'; new Worker('w.js', { workerData: process.env });",
    );
    assert!(has_reason(&s, Family::Env, WHOLE_ENV), "{:?}", s.unresolved);
}

#[test]
fn yargs_global_and_require_declare_their_keys() {
    let s = run(
        "import yargs from 'yargs'; yargs(process.argv.slice(2)).global(['config', 'v']).require('token').required('id', 'needed').require(1).parse();",
    );
    assert_eq!(
        items(&s, Family::Flag),
        ["--config", "--id", "--token", "-v"]
    );
    assert!(s.unresolved.is_empty(), "{:?}", s.unresolved);
}

#[test]
fn a_key_method_on_a_positional_of_the_command_is_the_positional() {
    for source in [
        "import yargs from 'yargs'; yargs(process.argv.slice(2)).command('serve <port>', 'start', (y) => y.default('port', 80).describe('port', 'p')).parse();",
        "import yargs from 'yargs'; yargs(process.argv.slice(2)).command('serve', 'start', (y) => y.default('port', 80).positional('port', {})).parse();",
    ] {
        let s = run(source);
        assert_eq!(items(&s, Family::Flag), ["serve/<port>"], "{source}");
    }
}

// --- Review 4, A1/A2: a route-shaped call is never dropped ---

#[test]
fn a_route_shaped_call_without_an_inline_handler_is_a_site() {
    for source in [
        "import { body } from 'express-validator';\nimport * as ctrl from './ctrl';\nexport default function routes(app) {\n  app.post('/login', body('email').isEmail(), ctrl.login);\n}",
        "import { body } from 'express-validator';\nimport * as ctrl from './ctrl';\nexport default function routes(app) {\n  app.get('/users', ctrl.list);\n}",
        "import passport from 'passport';\nexport function mount(app) {\n  app.get('/auth/github', passport.authenticate('github'));\n}",
        "import fp from 'fastify-plugin';\nimport { list } from './users';\nexport default fp(async (app) => {\n  app.get('/users', list);\n});",
        "const h = require('./handlers');\nconst router = require('express-promise-router')();\nrouter.get('/items', h.list);\nmodule.exports = router;",
    ] {
        let s = run_js(source);
        let route = reasons(&s, Family::Route);
        assert!(
            route.iter().any(|r| r.starts_with("route-shaped call")),
            "{source}: {:?} {:?}",
            s.unresolved,
            s.found
        );
    }
    // Only object literals after the path, or nothing: a client call, not a route.
    let s = run_js(
        "import got from 'got-like';\nexport function f(client) { client.post('/x', { a: 1 }); client.get('/y'); }",
    );
    assert!(reasons(&s, Family::Route).is_empty(), "{:?}", s.unresolved);
}

// --- Review 4, A6: a computed method ---

#[test]
fn a_route_call_with_a_computed_method_is_a_site() {
    for source in [
        "import express from 'express';\nconst app = express();\nfor (const m of ['get', 'post']) { app[m]('/multi', h); }",
        "import express from 'express';\nconst app = express();\nexport function add(method, path, fn) { app[method](path, wrap(fn)); }",
        "export function add(router, m) { router[m]('/x', handler); }",
    ] {
        let s = run(source);
        assert_eq!(
            reasons(&s, Family::Route),
            ["route method is computed"],
            "{source}"
        );
    }
    // An object proven to be outside a framework, or a key that is not a path: nothing.
    for source in [
        "const m = new Map();\nm[k]('/x', h);",
        "handlers[type](data, cb);",
        "app[m]('/x', { a: 1 });",
    ] {
        let s = run(source);
        assert!(
            reasons(&s, Family::Route).is_empty(),
            "{source}: {:?}",
            s.unresolved
        );
    }
}

// --- Review 4, A3: the forwarding exception holds only for a process launcher ---

#[test]
fn the_environment_given_to_anything_but_a_process_launcher_is_a_site() {
    for source in [
        "import { load } from './config';\nload({ env: process.env });",
        "start({env: process.env});",
        "class S { constructor() { this.env = process.env; } port() { return this.env.PORT; } }",
        "const options = {};\noptions.env = process.env;",
        "import { spawn } from './my-spawn';\nspawn('ls', { env: process.env });",
        "new Thing({ env: process.env });",
    ] {
        let s = run(source);
        assert!(
            has_reason(&s, Family::Env, WHOLE_ENV),
            "{source}: {:?}",
            s.unresolved
        );
    }
}

// --- Review 4, A7: a yargs command module also hides its flags ---

#[test]
fn a_yargs_command_module_is_a_command_and_flag_site() {
    let s = run_js("const yargs = require('yargs');\nyargs.command(require('./serve')).parse();");
    let reason = "command is defined by a module, so its name and flags are not visible here";
    assert_eq!(reasons(&s, Family::Command), [reason]);
    assert_eq!(reasons(&s, Family::Flag), [reason]);
}

// --- Review 4, early returns ---

#[test]
fn a_lenient_yargs_handler_taking_its_argument_apart_otherwise_is_a_site() {
    let found = flag_reasons(
        "import yargs from 'yargs'; yargs(process.argv.slice(2)).command('serve', 'd', {}, ([first]) => first).parse();",
    );
    assert_eq!(found.len(), 1, "{found:?}");
    // When strict, the same form reads nothing undeclared.
    let found = flag_reasons(
        "import yargs from 'yargs'; yargs(process.argv.slice(2)).strict().command('serve', 'd', {}, ([first]) => first).parse();",
    );
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_computed_commander_version_still_declares_its_flag() {
    for (source, flag) in [
        ("program.version(pkg.version);", "--version"),
        (
            "program.version(pkg.version, '-v, --vers', 'output the version');",
            "--vers",
        ),
    ] {
        let s = run(&format!(
            "import {{ program }} from 'commander';\nimport pkg from './package.json';\n{source}"
        ));
        assert_eq!(items(&s, Family::Flag), [flag], "{source}");
    }
}

#[test]
fn a_hono_on_with_a_computed_method_or_path_is_a_site() {
    for source in [
        "import { Hono } from 'hono';\nconst app = new Hono();\napp.on(method, '/x', h);",
        "import { Hono } from 'hono';\nconst app = new Hono();\napp.on('GET', path, h);",
    ] {
        let s = run(source);
        assert_eq!(
            reasons(&s, Family::Route),
            ["route method or path is not a string literal"],
            "{source}"
        );
    }
}

#[test]
fn a_prefix_mounted_on_a_router_received_from_elsewhere_is_a_site() {
    let s = run("export function mount(router, sub) { router.use('/api', sub); }");
    assert_eq!(
        reasons(&s, Family::Route),
        ["routes are mounted under a prefix \"/api\"; listed paths under it are relative"]
    );
    let s = run("import i18n from 'i18next';\ni18n.use(backend);");
    assert!(s.unresolved.is_empty(), "{:?}", s.unresolved);
}
