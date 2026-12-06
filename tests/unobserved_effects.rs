//! `record` compares return values only, so an export that changes its argument in place,
//! prints, or returns nothing is "matched" by a port that does nothing. Every language keeps
//! such an export in the original, with the reason, and bridges its pure neighbour.

use std::path::Path;

use rust_anything::bridge;
use rust_anything::lang::Lang;

/// Bridges `file` and returns the bridged export names and `name: reason` of those kept.
fn bridge_one(lang: Lang, file: &str, source: &str) -> (Vec<String>, Vec<String>) {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let root = std::env::temp_dir().join(format!(
        "rust-anything-effects-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join(file), source).unwrap();
    let out = root.join("port");
    let outcome = bridge::bridge(&bridge::Options {
        root: &root,
        unit: file,
        kind: None,
        out: Some(out.clone()),
        name: Some("sample-rs".into()),
        // `--force` does not bring such an export back: it only bridges a unit the plan refuses.
        force: true,
        keep: Vec::new(),
        lang: Some(lang),
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    })
    .unwrap();
    let manifest = bridge::Manifest::load(Path::new(&out)).unwrap();
    let kept = manifest
        .js_only
        .into_iter()
        .map(|j| format!("{}: {}", j.name, j.reason))
        .collect();
    let _ = std::fs::remove_dir_all(&root);
    (outcome.exports, kept)
}

fn assert_split(lang: Lang, file: &str, source: &str, pure: &str, kept: &[(&str, &str)]) {
    let (exports, reasons) = bridge_one(lang, file, source);
    // A class that can be bridged is listed as `class Name`; the functions are what is judged here.
    let exports: Vec<String> = exports
        .into_iter()
        .filter(|e| !e.starts_with("class "))
        .collect();
    assert_eq!(
        exports,
        [pure],
        "{file}: bridged {exports:?}, kept {reasons:?}"
    );
    for (name, why) in kept {
        assert!(
            reasons
                .iter()
                .any(|r| r.starts_with(&format!("{name}: ")) && r.contains(why)),
            "{file}: `{name}` should be kept for `{why}`; kept {reasons:?}"
        );
    }
}

#[test]
fn typescript_bridges_mutators_and_printers_and_keeps_what_it_cannot_see() {
    // `record` keeps the arguments after the call and what a call printed to standard output
    // (`tests/post_call_state.rs`), so these are bridged. Standard error, and a function that
    // returns nothing and does nothing visible, are not seen.
    let (exports, kept) = bridge_one(
        Lang::Ts,
        "m.ts",
        "export function sortInPlace(xs: number[]): void { xs.sort((a, b) => a - b) }\n\
         export function fill(o: { n: number }) { o.n = 99 }\n\
         export function shout(s: string): string { console.log(s); return s.toUpperCase() }\n\
         export function grow(xs: number[]): number { xs.push(1); return xs.length }\n\
         export function warn(s: string): string { console.error(s); return s }\n\
         export function quiet(s: string): void { void s }\n\
         export function total(xs: number[]): number { let t = 0; for (const x of xs) t += x; return t }\n",
    );
    for bridged in ["sortInPlace", "fill", "shout", "grow", "total"] {
        assert!(
            exports.contains(&bridged.to_string()),
            "{bridged}: {exports:?} / {kept:?}"
        );
    }
    let reason = |name: &str| {
        kept.iter()
            .find(|k| k.starts_with(&format!("{name}: ")))
            .unwrap_or_else(|| panic!("`{name}` should be kept: {kept:?}"))
    };
    assert!(reason("warn").contains("prints"), "{kept:?}");
    assert!(reason("quiet").contains("returns nothing"), "{kept:?}");
}

#[test]
fn typescript_keeps_a_class_with_a_rest_parameter() {
    let (exports, kept) = bridge_one(
        Lang::Ts,
        "c.ts",
        "export class Joiner {\n  constructor(private sep: string, ...parts: string[]) {}\n  add(x: string, ...more: string[]): string { return x }\n}\n\
         export function one(n: number): number { return n + 1 }\n",
    );
    assert_eq!(exports, ["one"]);
    assert!(
        kept.iter().any(|k| k.contains("rest parameter")),
        "{kept:?}"
    );
}

#[test]
fn python_bridges_mutators_and_printers_and_keeps_what_it_cannot_see() {
    let (exports, kept) = bridge_one(
        Lang::Python,
        "m.py",
        "import sys\n\n\
         def sort_in_place(xs: list[int]) -> None:\n    xs.sort()\n\n\
         def untyped_void(xs):\n    xs.append(1)\n\n\
         def shout(s: str) -> str:\n    print(s)\n    return s.upper()\n\n\
         def grow(xs: list[int]) -> int:\n    xs[0] = 1\n    return len(xs)\n\n\
         def warn(s: str) -> str:\n    print(s, file=sys.stderr)\n    return s\n\n\
         def total(xs: list[int]) -> int:\n    return sum(xs)\n",
    );
    for bridged in ["sort_in_place", "untyped_void", "shout", "grow", "total"] {
        assert!(
            exports.contains(&bridged.to_string()),
            "{bridged}: {exports:?} / {kept:?}"
        );
    }
    assert!(
        kept.iter()
            .any(|k| k.starts_with("warn: ") && k.contains("prints")),
        "{kept:?}"
    );
}

#[test]
fn a_method_that_changes_an_argument_or_prints_stays_with_its_class() {
    // The recording follows the arguments of functions, not of methods.
    let (exports, kept) = bridge_one(
        Lang::Ts,
        "k.ts",
        "export class Sorter { run(a: number[]): number { a.sort(); return a[0] } }\n\
         export function one(n: number): number { return n + 1 }\n",
    );
    assert_eq!(exports, ["one"]);
    assert!(kept.iter().any(|k| k.contains("mutates")), "{kept:?}");
}

#[test]
fn go_bridges_slice_mutators_and_printers_and_keeps_what_it_cannot_see() {
    let (exports, kept) = bridge_one(
        Lang::Go,
        "m.go",
        "package m\n\nimport (\n\t\"fmt\"\n\t\"log\"\n\t\"sort\"\n)\n\n\
         func SortInPlace(xs []int) { sort.Ints(xs) }\n\n\
         func Fill(xs []int) int { xs[0] = 1; return len(xs) }\n\n\
         func Say(s string) int { fmt.Println(s); return len(s) }\n\n\
         func Warn(s string) int { log.Println(s); return len(s) }\n\n\
         func Total(xs []int) int { t := 0; for _, x := range xs { t += x }; return t }\n",
    );
    for bridged in ["SortInPlace", "Fill", "Say", "Total"] {
        assert!(
            exports.contains(&bridged.to_string()),
            "{bridged}: {exports:?} / {kept:?}"
        );
    }
    assert!(
        kept.iter()
            .any(|k| k.starts_with("Warn: ") && k.contains("prints")),
        "{kept:?}"
    );
}

#[test]
fn java_bridges_collection_mutators_and_printers_and_keeps_what_it_cannot_see() {
    let (exports, kept) = bridge_one(
        Lang::Java,
        "M.java",
        "package com.example;\nimport java.util.*;\npublic final class M {\n\
         public static void sortInPlace(List<Integer> xs) { Collections.sort(xs); }\n\
         public static int grow(List<Integer> xs) { xs.add(1); return xs.size(); }\n\
         public static int shout(int n) { System.out.println(n); return n; }\n\
         public static int warn(int n) { System.err.println(n); return n; }\n\
         public static int twice(int n) { return n * 2; }\n}\n",
    );
    for bridged in ["sortInPlace", "grow", "shout", "twice"] {
        assert!(
            exports.contains(&bridged.to_string()),
            "{bridged}: {exports:?} / {kept:?}"
        );
    }
    assert!(
        kept.iter()
            .any(|k| k.starts_with("warn: ") && k.contains("prints")),
        "{kept:?}"
    );
}

#[test]
fn kotlin_bridges_collection_mutators_and_printers_and_keeps_what_it_cannot_see() {
    let (exports, kept) = bridge_one(
        Lang::Kotlin,
        "M.kt",
        "package acme\n\
         fun sortInPlace(xs: MutableList<Int>) { xs.sort() }\n\
         fun grow(xs: MutableList<Int>): Int { xs.add(1); return xs.size }\n\
         fun say(n: Int): Int { println(n); return n }\n\
         fun warn(n: Int): Int { System.err.println(n); return n }\n\
         fun twice(n: Int): Int = n * 2\n",
    );
    for bridged in ["sortInPlace", "grow", "say", "twice"] {
        assert!(
            exports.contains(&bridged.to_string()),
            "{bridged}: {exports:?} / {kept:?}"
        );
    }
    assert!(
        kept.iter()
            .any(|k| k.starts_with("warn: ") && k.contains("prints")),
        "{kept:?}"
    );
}

#[test]
fn csharp_bridges_collection_mutators_and_printers_and_keeps_what_it_cannot_see() {
    let (exports, kept) = bridge_one(
        Lang::Csharp,
        "M.cs",
        "namespace Acme;\nusing System;\npublic static class M\n{\n\
         public static void SortInPlace(int[] xs) { Array.Sort(xs); }\n\
         public static int Grow(System.Collections.Generic.List<int> xs) { xs.Add(1); return xs.Count; }\n\
         public static int Say(int n) { Console.WriteLine(n); return n; }\n\
         public static int Warn(int n) { Console.Error.WriteLine(n); return n; }\n\
         public static void Quiet(int n) { }\n\
         public static int Twice(int n) { return n * 2; }\n}\n",
    );
    for bridged in ["SortInPlace", "Grow", "Say", "Twice"] {
        assert!(
            exports.contains(&bridged.to_string()),
            "{bridged}: {exports:?} / {kept:?}"
        );
    }
    for (name, why) in [("Warn", "prints"), ("Quiet", "returns nothing")] {
        assert!(
            kept.iter()
                .any(|k| k.starts_with(&format!("{name}: ")) && k.contains(why)),
            "{name}: {kept:?}"
        );
    }
}

#[test]
fn ruby_bridges_mutators_and_printers_and_keeps_what_it_cannot_see() {
    let (exports, kept) = bridge_one(
        Lang::Ruby,
        "m.rb",
        "module M\n\
         \x20 # @param xs [Array<Integer>]\n\
         \x20 # @return [nil]\n\
         \x20 def self.sort_in_place(xs)\n    xs.sort!\n    nil\n  end\n\n\
         \x20 # @param s [String]\n\
         \x20 # @return [Integer]\n\
         \x20 def self.mark(s)\n    s << \"!\"\n    s.length\n  end\n\n\
         \x20 # @param s [String]\n\
         \x20 # @return [String]\n\
         \x20 def self.shout(s)\n    puts s\n    s.upcase\n  end\n\n\
         \x20 # @param s [String]\n\
         \x20 # @return [String]\n\
         \x20 def self.warns(s)\n    warn s\n    s\n  end\n\n\
         \x20 # @param n [Integer]\n\
         \x20 # @return [Integer]\n\
         \x20 def self.twice(n)\n    n * 2\n  end\nend\n",
    );
    for bridged in ["sort_in_place", "mark", "shout", "twice"] {
        assert!(
            exports.contains(&bridged.to_string()),
            "{bridged}: {exports:?} / {kept:?}"
        );
    }
    assert!(
        kept.iter()
            .any(|k| k.starts_with("warns: ") && k.contains("prints")),
        "{kept:?}"
    );
}

#[test]
fn php_bridges_printers_and_reference_parameters_and_keeps_what_it_cannot_see() {
    let (exports, kept) = bridge_one(
        Lang::Php,
        "m.php",
        "<?php\n\
         function say(string $s): void { echo $s; }\n\
         function shout(string $s): string { echo $s; return strtoupper($s); }\n\
         function fill(array &$xs): void { $xs[] = 1; }\n\
         function copied(array $xs): array { sort($xs); return $xs; }\n\
         function log_it(string $s): string { error_log($s); return $s; }\n\
         function twice(int $n): int { return $n * 2; }\n",
    );
    for bridged in ["say", "shout", "fill", "copied", "twice"] {
        assert!(
            exports.contains(&bridged.to_string()),
            "{bridged}: {exports:?} / {kept:?}"
        );
    }
    assert!(
        kept.iter()
            .any(|k| k.starts_with("log_it: ") && k.contains("prints")),
        "{kept:?}"
    );
}

#[test]
fn powershell_keeps_mutators() {
    assert_split(
        Lang::Powershell,
        "m.psm1",
        "function Add-Item {\n    param([System.Collections.ArrayList]$List, [int]$X)\n    $null = $List.Add($X)\n    $List.Count\n}\n\
         function Get-Twice {\n    param([int]$N)\n    $N * 2\n}\n\
         Export-ModuleMember -Function Add-Item, Get-Twice\n",
        "Get-Twice",
        &[("Add-Item", "mutates its argument `List`")],
    );
}

#[test]
fn swift_keeps_voids_and_printers() {
    assert_split(
        Lang::Swift,
        "M.swift",
        "public func say(_ s: String) { print(s) }\n\
         public func shout(_ s: String) -> String { print(s); return s.uppercased() }\n\
         public func twice(_ n: Int) -> Int { return n * 2 }\n",
        "twice",
        &[("say", "prints"), ("shout", "prints")],
    );
}

#[test]
fn c_keeps_a_void_function_without_out_parameters_but_records_back_the_out_ones() {
    let (exports, kept) = bridge_one(
        Lang::C,
        "m.c",
        "int twice(int n) { return n * 2; }\n\
         void bump(int *x) { *x += 1; }\n\
         void nothing(int n) { (void)n; }\n\
         int noisy(int n) { printf(\"%d\", n); return n; }\n",
    );
    assert!(exports.contains(&"twice".to_string()), "{exports:?}");
    assert!(exports.contains(&"bump".to_string()), "{exports:?}");
    assert!(
        kept.iter()
            .any(|k| k.starts_with("nothing: ") && k.contains("returns nothing")),
        "{kept:?}"
    );
    assert!(
        kept.iter()
            .any(|k| k.starts_with("noisy: ") && k.contains("prints")),
        "{kept:?}"
    );
}

#[test]
fn c_keeps_callers_of_printing_helpers() {
    assert_split(
        Lang::C,
        "m.c",
        "#include <stdio.h>\n\
         static void emit(int n) { printf(\"%d\\n\", n); }\n\
         static void relay(int n) { emit(n); }\n\
         int announce(int n) { relay(n); return n; }\n\
         int log_value(int n) { printf(\"%d\\n\", n); return n; }\n\
         int add(int a, int b) { log_value(a); return a + b; }\n\
         int direct(int n) { printf(\"%d\\n\", n); return n; }\n\
         static int twice(int n) { return n * 2; }\n\
         int quiet(int n) { return twice(n); }\n",
        "quiet",
        &[
            ("announce", "prints through static helper `relay`"),
            ("log_value", "prints"),
            ("add", "prints through helper `log_value`"),
            ("direct", "prints"),
        ],
    );
}

#[test]
fn a_function_that_returns_nothing_is_kept_even_when_it_does_nothing_visible() {
    let cases: &[(Lang, &str, &str, &str, &str)] = &[
        (
            Lang::Ts,
            "v.ts",
            "export function noop(n: number): void {}\nexport function one(n: number): number { return n }\n",
            "noop",
            "one",
        ),
        (
            Lang::Python,
            "v.py",
            "def noop(n: int) -> None:\n    pass\n\ndef one(n: int) -> int:\n    return n\n",
            "noop",
            "one",
        ),
        (
            Lang::Go,
            "v.go",
            "package v\n\nfunc Noop(n int) {}\n\nfunc One(n int) int { return n }\n",
            "Noop",
            "One",
        ),
        (
            Lang::Java,
            "V.java",
            "package com.example;\npublic final class V {\npublic static void noop(int n) {}\npublic static int one(int n) { return n; }\n}\n",
            "noop",
            "one",
        ),
        (
            Lang::Csharp,
            "V.cs",
            "namespace Acme;\npublic static class V\n{\npublic static void Noop(int n) {}\npublic static int One(int n) { return n; }\n}\n",
            "Noop",
            "One",
        ),
        (
            Lang::Php,
            "v.php",
            "<?php\nfunction noop(int $n): void {}\nfunction one(int $n): int { return $n; }\n",
            "noop",
            "one",
        ),
    ];
    for (lang, file, source, void, pure) in cases {
        assert_split(*lang, file, source, pure, &[(void, "returns nothing")]);
    }
}

#[test]
fn go_function_returning_only_an_error_is_bridged_because_the_error_is_recorded() {
    let (exports, _) = bridge_one(
        Lang::Go,
        "e.go",
        "package e\n\nimport \"errors\"\n\nfunc Check(n int) error { if n < 0 { return errors.New(\"neg\") }; return nil }\n",
    );
    assert_eq!(exports, ["Check"]);
}

// Functions that take a callback or a class instance cross as JSON: the port cannot call the
// callback, a recording holds only throws or a flattened object, and the diff is vacuous.

#[test]
fn typescript_keeps_function_valued_and_instance_valued_parameters() {
    assert_split(
        Lang::Ts,
        "t.ts",
        "export class Config { private v = 3; get(): number { return this.v } }\n\
         export interface Svc { run(x: number): number }\n\
         export interface Plain { n: number; tags: string[] }\n\
         export function fromCfg(c: Config, n: number): number { return c.get() + n }\n\
         export function useSvc(s: Svc): number { return s.run(1) }\n\
         export function log(l: Logger): number { return 1 }\n\
         export function make(): Config { return new Config() }\n\
         export function size(p: Plain, mode: 'A' | 'B', when: Date): number { return p.n }\n",
        "size",
        &[
            ("fromCfg", "`Config`"),
            ("useSvc", "function members"),
            ("log", "`Logger`"),
            ("make", "`Config`"),
        ],
    );
}

#[test]
fn untyped_javascript_keeps_a_parameter_it_calls() {
    assert_split(
        Lang::Ts,
        "u.js",
        "export function use(plugin) { return plugin(1) }\n\
         export function each(items, fn) { const out = []; for (const i of items) out.push(fn(i)); return out }\n\
         export function pass(items, fn) { return items.map(fn) }\n\
         export function double(n) { return n * 2 }\n",
        "double",
        &[
            ("use", "calls its parameter `plugin`"),
            ("each", "calls its parameter `fn`"),
        ],
    );
}

#[test]
fn go_keeps_a_named_type_it_cannot_generate() {
    assert_split(
        Lang::Go,
        "t.go",
        "package t\n\ntype Color int\n\ntype Opt struct{ V *int }\n\ntype Point struct{ X int `json:\"x\"` }\n\n\
         func Paint(c Color) string { if c == 1 { return \"red\" }; return \"other\" }\n\n\
         func UseOpt(o Opt) int { return 1 }\n\n\
         func Norm(p Point) int { return p.X }\n",
        "Norm",
        &[("Paint", "`Color`"), ("UseOpt", "`Opt`")],
    );
}

#[test]
fn python_keeps_a_string_parameter_a_number_would_not_cover() {
    let (exports, _) = bridge_one(
        Lang::Python,
        "p.py",
        "def parse(s):\n    return int(s) + 1\n",
    );
    assert_eq!(exports, ["parse"]);
    let manifest_json = {
        // The parameter stays untyped, so records hold strings as well as numbers.
        let found =
            rust_anything::lang::python::exports("p.py", "def parse(s):\n    return int(s) + 1\n")
                .0;
        found[0].params[0].ts_type.clone()
    };
    assert_eq!(manifest_json, "unknown");
}

#[test]
fn c_keeps_an_array_pointer_and_its_length() {
    let (exports, kept) = bridge_one(
        Lang::C,
        "a.c",
        "int sum_arr(int *xs, int n) { return xs[0] + n; }\n\
         int count_a(const char *s, size_t len) { return (int)len; }\n\
         int twice(int n) { return n * 2; }\n",
    );
    assert_eq!(exports, ["twice"]);
    assert_eq!(kept.len(), 2, "{kept:?}");
}

#[test]
fn ruby_keeps_a_symbol_parameter() {
    assert_split(
        Lang::Ruby,
        "s.rb",
        "module S\n\
         \x20 # @param mode [Symbol]\n\
         \x20 # @return [String]\n\
         \x20 def self.kind(mode)\n    case mode\n    when :a then \"A\"\n    else \"other\"\n    end\n  end\n\n\
         \x20 # @param n [Integer]\n\
         \x20 # @return [Integer]\n\
         \x20 def self.twice(n)\n    n * 2\n  end\nend\n",
        "twice",
        &[("kind", "Symbol")],
    );
}

#[test]
fn exports_that_read_the_environment_or_shared_state_are_kept() {
    assert_split(
        Lang::Python,
        "e.py",
        "import os\n\nCOUNT = 0\n\n\
         def home() -> str:\n    return os.environ.get('HOME', '')\n\n\
         def counter() -> int:\n    global COUNT\n    COUNT += 1\n    return COUNT\n\n\
         def twice(n: int) -> int:\n    return n * 2\n",
        "twice",
        &[("home", "reads the environment"), ("counter", "state")],
    );
    assert_split(
        Lang::Ruby,
        "e.rb",
        "module E\n\
         \x20 # @return [String]\n\
         \x20 def self.env_name\n    ENV.fetch('HOME')\n  end\n\n\
         \x20 # @return [Integer]\n\
         \x20 def self.bump\n    @count += 1\n  end\n\n\
         \x20 # @param n [Integer]\n\
         \x20 # @return [Integer]\n\
         \x20 def self.twice(n)\n    n * 2\n  end\nend\n",
        "twice",
        &[("env_name", "reads the environment"), ("bump", "state")],
    );
}

/// A call written with a space before its parenthesis is still a call: PHP allows it, and GNU C
/// style writes `time (NULL)`, so `getenv ('HOME')` reads the environment and `time (NULL)` the
/// clock (#1499). Before the fix the lists searched for `getenv(` and found neither.
#[test]
fn a_space_before_the_parenthesis_is_still_a_call() {
    use rust_anything::lang::effects::reason;
    use rust_anything::risks::Risk;

    let home = "<?php\nfunction home(string $sub): string {\n    return getenv ('HOME') . '/' . $sub;\n}\n";
    for (lang, code, why) in [
        (Lang::Php, home, "reads the environment"),
        (
            Lang::C,
            "const char *home(void) {\n    return getenv (\"HOME\");\n}\n",
            "reads the environment",
        ),
        (
            Lang::C,
            "long stamp(void) {\n    return time (NULL);\n}\n",
            "reads the clock",
        ),
        (
            Lang::Php,
            "function stamp(): int {\n    return time ();\n}\n",
            "reads the clock",
        ),
    ] {
        let found = reason(lang, &[], code);
        assert!(
            found.as_deref().is_some_and(|f| f.contains(why)),
            "{lang:?}: expected `{why}`, got {found:?} for:\n{code}"
        );
    }

    // `analyze` lists the same call as a risk: this is what its report showed.
    let facts = rust_anything::lang::scan(Lang::Php, "paths.php", home);
    assert!(
        facts
            .risks
            .get(&Risk::SharedState)
            .is_some_and(|lines| lines.contains(&3)),
        "expected the environment read on line 3, got {:?}",
        facts.risks
    );

    // A mutator and a printer spelled that way are seen too, in function and method form.
    for (lang, code) in [
        (
            Lang::Java,
            "void sort(List<Integer> xs) { Collections.sort (xs); }\n",
        ),
        (
            Lang::Java,
            "void sort(List<Integer> xs) { xs.sort (null); }\n",
        ),
        (Lang::Csharp, "void Sort(List<int> xs) { xs.Sort (); }\n"),
        (Lang::Ruby, "def sort!(xs)\n  xs.sort!\nend\n"),
    ] {
        let sorted = rust_anything::lang::effects::observed(lang, &["xs"], code);
        assert_eq!(sorted.mutates, ["xs"], "{lang:?}: {code}");
    }
    assert!(rust_anything::lang::effects::observed(Lang::Python, &[], "print ('x')\n").prints);
    // `print (x, file=f)` goes where `f` says, not to standard output.
    assert!(
        !rust_anything::lang::effects::observed(Lang::Python, &[], "print ('x', file=f)\n").prints
    );
}

/// A bare name, or a longer one in front of the parenthesis, is not a call.
#[test]
fn a_bare_or_longer_name_is_not_a_call() {
    use rust_anything::lang::effects::reason;

    for code in [
        "const char *x(void) {\n    return (const char *)getenv;\n}\n",
        "const char *x(void) {\n    return getenvx (\"HOME\");\n}\n",
        "long x(void) {\n    return mytime (NULL);\n}\n",
    ] {
        assert_eq!(reason(Lang::C, &[], code), None, "{code}");
    }
}

#[test]
fn typescript_tells_property_keys_and_quoted_methods_from_types() {
    let (exports, reasons) = bridge_one(
        Lang::Ts,
        "t.ts",
        "export interface Quoted { \"a-b\": number }\n\
         export interface QuotedSvc { \"run\"(x: number): number }\n\
         export function wrap(x: string): { Name: string } { return { Name: x } }\n\
         export function opt(x: string): { Label?: string } { return { Label: x } }\n\
         export function useQuoted(q: Quoted): number { return q[\"a-b\"] }\n\
         export function useSvc(s: QuotedSvc): number { return s.run(1) }\n\
         export function holds(x: string): { value: Logger } { return { value: x as never } }\n\
         export function both(x: string): { Name: Name } { return { Name: x as never } }\n",
    );
    for pure in ["wrap", "opt", "useQuoted"] {
        assert!(exports.iter().any(|e| e == pure), "{exports:?} {reasons:?}");
    }
    for (name, why) in [
        ("useSvc", "function members"),
        ("holds", "`Logger`"),
        ("both", "`Name`"),
    ] {
        assert!(
            reasons
                .iter()
                .any(|r| r.starts_with(&format!("{name}: ")) && r.contains(why)),
            "`{name}` should be kept for `{why}`; bridged {exports:?}, kept {reasons:?}"
        );
    }
}
