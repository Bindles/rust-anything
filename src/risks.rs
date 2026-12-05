//! The catalog of source-language behaviors to account for when porting to Rust.

use std::borrow::Cow;

use serde::Serialize;

use crate::lang::Lang;

/// A construct whose source-language semantics differ from the obvious Rust translation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Risk {
    StringOffsets,
    RegexSyntax,
    DynamicRegex,
    DynamicCode,
    DynamicTyping,
    OrderedCollections,
    Exceptions,
    Async,
    Generators,
    ClassInheritance,
    Reflection,
    Callbacks,
    NumberSemantics,
    Json,
    /// Unbounded or differently sized integers (Python `int`, C/Go/Java widths and overflow).
    IntegerSemantics,
    /// Floor division and modulo that differ from Rust's (`//`, `%` on negatives, C `/` by zero).
    DivisionSemantics,
    /// Iteration over hash sets or maps whose order a port cannot reproduce.
    UnorderedIteration,
    /// Raw pointers, pointer arithmetic, manual memory.
    Pointers,
    /// Threads, goroutines, locks, shared mutable state.
    Concurrency,
    /// Null references that any object value may hold (Java, Go nil, C NULL).
    NullReferences,
    /// Changing classes, modules or methods at runtime (monkeypatching, `method_missing`).
    Monkeypatching,
    /// Code already compiled to machine code (numba, Cython, JAX): Rust gains little speed.
    AlreadyCompiled,
    /// Parameters typed as numpy arrays, which `record` cannot generate.
    ArrayParameters,
    /// C that depends on the target: inline assembly, `volatile` hardware access, bitfields,
    /// packed layouts, compiler extensions, integers cast to addresses.
    PlatformSpecific,
    /// Reads of the clock or random numbers, which change between runs.
    ClockAndRandom,
    /// PowerShell sends every uncaptured value to the pipeline and unrolls arrays on the way out.
    PipelineOutput,
    /// PowerShell's `-eq`, `-like`, `-match`, `-contains`, `switch` and hashtable keys ignore case.
    CaseInsensitive,
    /// PowerShell converts between types on its own: the left operand decides, `/` on integers
    /// gives a double, an integer that overflows becomes a double, `[int]` rounds to even.
    LooseConversion,
    /// JS `Intl` and locale-aware string methods: word breaks, collation, normalization.
    Intl,
    /// `Date.parse` and `new Date(string)`: implementation-defined formats and local time.
    DateParsing,
    /// WHATWG `URL`/`URLSearchParams` and the encoding APIs (`TextEncoder`, `atob`).
    WebApis,
    /// Swift stops the program on integer overflow, `!` on nil, an index out of range and
    /// division by zero.
    SwiftTraps,
    /// Swift strings count, index and compare by grapheme cluster and canonical equivalence.
    GraphemeStrings,
    /// Swift's text form of a `Double`: shortest round-trip digits, `1.0`, `1e-05`, `inf`.
    DoubleFormatting,
    /// Module, package or global variables that a function reads or changes, and the
    /// environment it reads: a port owns a second copy, and a recording holds one machine's value.
    SharedState,
    /// Reads of state the running app owns: singletons, static fields that change.
    AppState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Low,
    Medium,
    High,
}

impl Severity {
    pub fn weight(self) -> f64 {
        match self {
            Self::Low => 1.0,
            Self::Medium => 3.0,
            Self::High => 6.0,
        }
    }
}

impl Risk {
    pub fn severity(self) -> Severity {
        match self {
            Self::StringOffsets | Self::RegexSyntax | Self::DynamicRegex | Self::DynamicCode => {
                Severity::High
            }
            Self::DynamicTyping
            | Self::OrderedCollections
            | Self::Async
            | Self::Generators
            | Self::ClassInheritance
            | Self::Reflection
            | Self::Callbacks => Severity::Medium,
            Self::Exceptions | Self::NumberSemantics | Self::Json | Self::ClockAndRandom => {
                Severity::Low
            }
            Self::Pointers
            | Self::Monkeypatching
            | Self::UnorderedIteration
            | Self::PlatformSpecific => Severity::High,
            Self::IntegerSemantics
            | Self::DivisionSemantics
            | Self::Concurrency
            | Self::NullReferences
            | Self::AlreadyCompiled => Severity::Medium,
            Self::ArrayParameters => Severity::High,
            Self::PipelineOutput | Self::CaseInsensitive | Self::LooseConversion => {
                Severity::Medium
            }
            Self::Intl | Self::DateParsing => Severity::High,
            Self::WebApis => Severity::Medium,
            Self::SwiftTraps | Self::GraphemeStrings => Severity::Medium,
            Self::DoubleFormatting => Severity::Low,
            Self::SharedState => Severity::Medium,
            Self::AppState => Severity::Medium,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::StringOffsets => "String offsets and slicing",
            Self::RegexSyntax => "Regex features the `regex` crate lacks",
            Self::DynamicRegex => "Regexes built at runtime",
            Self::DynamicCode => "Dynamic code (eval, code built at runtime, computed import)",
            Self::DynamicTyping => "Dynamic typing",
            Self::OrderedCollections => "Insertion-ordered maps and object keys",
            Self::Exceptions => "Exceptions",
            Self::Async => "Async and promises",
            Self::Generators => "Generators",
            Self::ClassInheritance => "Class inheritance",
            Self::Reflection => "Reflection and prototypes",
            Self::Callbacks => "Callback-shaped APIs",
            Self::NumberSemantics => "Number semantics",
            Self::Json => "JSON round-trips",
            Self::IntegerSemantics => "Integer width and overflow",
            Self::DivisionSemantics => "Division and modulo",
            Self::UnorderedIteration => "Hash iteration order",
            Self::Pointers => "Pointers and manual memory",
            Self::Concurrency => "Concurrency",
            Self::NullReferences => "Null references",
            Self::Monkeypatching => "Runtime changes to code",
            Self::AlreadyCompiled => "Already compiled (numba, Cython, JAX)",
            Self::ArrayParameters => "numpy array parameters",
            Self::PlatformSpecific => "Platform-specific C (asm, volatile, bitfields, packing)",
            Self::ClockAndRandom => "Clock and random numbers",
            Self::PipelineOutput => "Implicit output and the pipeline",
            Self::CaseInsensitive => "Case-insensitive comparison",
            Self::LooseConversion => "Implicit type conversion",
            Self::Intl => "Intl and locale-aware strings",
            Self::DateParsing => "Date parsing",
            Self::WebApis => "URL and encoding APIs",
            Self::SwiftTraps => "Runtime traps (overflow, `!`, index out of range)",
            Self::GraphemeStrings => "Strings counted in grapheme clusters",
            Self::DoubleFormatting => "Double to text",
            Self::SharedState => "State outside the arguments (globals, environment)",
            Self::AppState => "Global and app state",
        }
    }

    pub fn guidance(self) -> &'static str {
        match self {
            Self::StringOffsets => {
                "Rust slices strings at UTF-8 byte offsets that fall on character boundaries. \
                 Convert offsets from the source's indexing units as needed and test with \
                 non-ASCII text."
            }
            Self::RegexSyntax => {
                "Lookaround, backreferences and the `y` flag are not in the `regex` crate. Use \
                 `fancy-regex` for those patterns, or rewrite them, and test them on non-ASCII \
                 text: `\\w`, `\\b` and case-insensitive matching differ between engines even \
                 where a pattern compiles. JS `/i` without `u` never matches a non-ASCII letter to \
                 an ASCII one, Rust `(?i)` does (`ſ` matches `s`, the Kelvin sign `K` matches `k`): \
                 write `(?i-u)` or compare with `eq_ignore_ascii_case`."
            }
            Self::DynamicRegex => {
                "Patterns come from data or config, in the original language's regex syntax. Rust \
                 regex syntax differs, so user-visible behavior can change. Pin it with tests on \
                 real patterns."
            }
            Self::DynamicCode => {
                "eval, code built and run at runtime, and computed imports have no Rust equivalent. \
                 Keep this part in the original language or replace it with an explicit registry."
            }
            Self::DynamicTyping => {
                "Values whose shape is checked at runtime need an explicit Rust enum or \
                 `serde_json::Value`."
            }
            Self::OrderedCollections => {
                "JS Map, Set and object keys keep insertion order. `HashMap` does not: use \
                 `indexmap` wherever order reaches output. With serde_json's `preserve_order`, \
                 `Map::remove` swaps the last key into the hole: use `shift_remove` for JS `delete`. \
                 Sort with `js::sort` when a comparator can return NaN: the order then depends \
                 on V8's algorithm."
            }
            Self::Exceptions => {
                "Represent source exceptions with `Result`. Preserve the original exception type \
                 and message when errors cross the bridge."
            }
            Self::Async => {
                "Promises become futures. Bridge with napi-rs `async fn` or `wasm-bindgen-futures`, \
                 or keep the async shell in JS and port the sync core."
            }
            Self::Generators => {
                "Lazy generators become iterators, or return a collected Vec across the bridge."
            }
            Self::ClassInheritance => {
                "Class hierarchies become traits plus composition; `instanceof` checks become enums."
            }
            Self::Reflection => {
                "Proxy, Reflect, Symbol and prototype tricks need a redesign, not a translation."
            }
            Self::Callbacks => {
                "Function-typed parameters and methods cross the bridge on every call. Keep \
                 boundaries coarse: pass data in, get data out."
            }
            Self::NumberSemantics => {
                "Numbers differ between languages in width, rounding, parsing and printing. Pick \
                 Rust types deliberately and record values at the edges."
            }
            Self::Json => {
                "JSON.stringify key order and number formatting must match `serde_json` output if \
                 the result is user-visible."
            }
            Self::IntegerSemantics => {
                "Python ints never overflow; C, Go and Java ints wrap or are undefined on overflow. \
                 Pick i64, i128 or a bignum crate deliberately, and use wrapping_* where the source wraps."
            }
            Self::DivisionSemantics => {
                "Languages differ in rounding, the sign of the remainder, a zero divisor and \
                 `MIN / -1`. Rust `/` and `%` truncate toward zero, the remainder takes the sign of \
                 the dividend, and integers panic on a zero divisor and on `MIN / -1`."
            }
            Self::UnorderedIteration => {
                "Set and map iteration order comes from the source language's hash function. A port \
                 cannot reproduce it: sort before output, or make the order part of the contract."
            }
            Self::Pointers => {
                "Pointer arithmetic and manual memory become slices, indices and owned types. Code that \
                 exposes pointers across the boundary needs `unsafe`, isolated and explained."
            }
            Self::Concurrency => {
                "Threads, goroutines and locks need a design in Rust (channels, Send/Sync), not a \
                 line-by-line translation; keep concurrency in the caller where possible."
            }
            Self::NullReferences => {
                "Any reference may be null in the source: decide per parameter whether it is `Option` \
                 and what null means, instead of mapping every value to `Option`."
            }
            Self::Monkeypatching => {
                "Code that rewrites classes or modules at runtime has no Rust equivalent: keep it in \
                 the source language and port the stable parts."
            }
            Self::AlreadyCompiled => {
                "numba, Cython and JAX already compile this code to machine code (numba through \
                 LLVM, like Rust): a Rust port is unlikely to run much faster. Port it for a pure \
                 Rust app, not for speed, and profile first. Its floats may not match Rust's bit for \
                 bit (fastmath, operation order): record with `--float-tolerance`."
            }
            Self::ArrayParameters => {
                "`record` passes JSON values, never numpy arrays, so a function that takes \
                 `np.ndarray` gets no valid cases on the unit path. Record the app instead \
                 (`app record`, `app replay`), or port the function together with a caller that \
                 takes and returns plain lists."
            }
            Self::PlatformSpecific => {
                "This C depends on its target: register access, memory layout, the compiler's \
                 type sizes or its assembly. A recording on this machine says nothing about the \
                 target, and battle-tested driver or firmware code gains little from a rewrite: \
                 keep it in C and port the portable logic around it."
            }
            Self::ClockAndRandom => {
                "Results that depend on the time or on random numbers differ on every run, so a \
                 plain recording cannot pin them down. Record with `record --pin-clock` (TS/JS with \
                 the napi bridge, Python): `Date.now()`, `new Date()` and `Math.random` (`time.time`, \
                 `datetime.now` and `random`) then return fixed values during record, diff and \
                 gate, and the port reads the same ones from `src/port/pinned.rs` (`now_ms()`, \
                 `random()`, a documented mulberry32). Or pass the time and the seed in as \
                 parameters."
            }
            Self::PipelineOutput => {
                "Every value a PowerShell function does not assign or discard is output, not only \
                 what `return` names, and arrays unroll on the way out: no output reads as `$null`, \
                 one item as that item, `,@(x)` keeps the array. `$r = f ...` is what callers see, \
                 so the bridge records and compares that value; the port returns it whole (a `Vec` \
                 for several items). `Write-Host` text and non-terminating `Write-Error` records go \
                 to other streams: recorded as `output`, which a port cannot produce, so such cases \
                 fail until the function stops writing them."
            }
            Self::CaseInsensitive => {
                "`-eq`, `-ne`, `-like`, `-match`, `-replace`, `-split`, `-contains`, `-in`, `switch` \
                 and `@{}` keys ignore case unless written `-ceq`, `-cmatch`, `switch -CaseSensitive`. \
                 Rust's `==`, `contains` and `HashMap` do not: compare with `eq_ignore_ascii_case` or \
                 `to_lowercase()` on both sides, write regexes with `(?i)`, and key maps by a folded \
                 string. Test with non-ASCII letters: .NET folds with invariant culture rules."
            }
            Self::LooseConversion => {
                "PowerShell converts the right operand to the left one's type (`'10' -eq 10` is \
                 true, `10 -eq '10.0'` is true, `'a' + 1` is `a1`), `/` on two integers gives a \
                 double (`5 / 2` is 2.5), an `[int]` that overflows becomes a `[double]`, and `[int]` \
                 casts round halves to even (`[int]2.5` is 2). `$null -eq $x` and `$x -eq $null` \
                 differ when `$x` is an array (the second filters it). Write each conversion out in \
                 Rust and record cases at the edges."
            }
            Self::Intl => {
                "`Intl.Segmenter`, `Intl.Collator`, `normalize` and the `toLocale*` methods run on \
                 the engine's ICU data. ICU4X (`icu_segmenter`, `icu_collator`, `icu_normalizer`) \
                 covers them, but engines still differ at the edges: V8 splits a katakana compound \
                 such as \"ドラゴンクエスト\" with its CJK dictionary where ICU4X keeps it whole. Record \
                 CJK, Thai and accented inputs, and list a difference you accept in \
                 `known-diffs.jsonl`."
            }
            Self::DateParsing => {
                "`Date.parse` and `new Date(string)` accept implementation-defined formats: V8 \
                 takes `Wed, 25 Nov 2026 10:00:00 GMT`, `May 1, 21` and \
                 `Wed Sep 1 2021 08:43:51 (Coordinated Universal Time)`, rolls `2026-02-30` over \
                 to 2 March, and reads a date-time without a zone in local time. No crate parses \
                 the same set. Port the formats the data really holds, and test them with a \
                 generator of date strings, not only the recorded cases: dates inside other \
                 encodings rarely come out of `record` or `fuzz`."
            }
            Self::WebApis => {
                "`new URL` and `URLSearchParams` follow the WHATWG URL standard: the `url` crate \
                 does too (`host` with a default port dropped, IDNA to Punycode, `query_pairs` for \
                 `searchParams`). `atob` validates its input before decoding, `TextDecoder` \
                 replaces bad UTF-8 and drops a leading BOM, `btoa` takes Latin-1: port each \
                 exactly, and record malformed inputs."
            }
            Self::SwiftTraps => {
                "Swift stops the program where Rust's release build would go on: `Int` arithmetic \
                 that overflows, `!` on `nil`, an array index out of range, `Int(x)` of a `Double` \
                 out of range, division by zero. `record` keeps such a case as a trap. A Swift \
                 crate builds with `overflow-checks = true` in release, so `+`, `-` and `*` panic \
                 on overflow as Swift traps; the wrapper turns a Rust panic into `fatalError`, and \
                 `diff` compares a trap with a trap. `&+`, `&-` and `&*` wrap: write \
                 `wrapping_add`. Swift's `<<` past the width gives 0, where Rust's panics: write \
                 `checked_shl(n).unwrap_or(0)`."
            }
            Self::GraphemeStrings => {
                "A Swift `String`'s `count`, indices, `prefix`, `reversed` and `first` work on \
                 grapheme clusters (\"👍🏽\" is 1, \"e\\u{301}\" is 1), and `==` compares canonical \
                 equivalence (\"é\" equals \"e\\u{301}\"). Rust's `chars()` counts scalars and \
                 `==` compares bytes: use `unicode-segmentation`'s `graphemes(true)` to count and \
                 slice, and compare NFC forms (`unicode-normalization`). Record emoji, flags and \
                 combining marks."
            }
            Self::SharedState => {
                "A function that reads or changes a module, package or global variable, or reads \
                 the environment, does not depend on its arguments alone: a port owns a second \
                 copy of the variable (other code of the source module no longer sees its changes) \
                 and a recording holds this machine's value. `bridge` keeps such an export in the \
                 source language; port it together with the state, or pass the state in as a \
                 parameter."
            }
            Self::DoubleFormatting => {
                "`\\(x)`, `String(x)` and `description` of a `Double` print the shortest digits \
                 that read back the same, with `.0` on whole numbers (`1.0`), exponents from 1e16 \
                 and below 1e-4 (`1e+16`, `1e-05`), and `inf`, `-inf`, `nan`. Rust's `{}` prints \
                 `1`, `10000000000000000` and `0.00001`. Write Swift's rules out in the port and \
                 record whole numbers, tiny and huge values."
            }
            Self::AppState => {
                "The result depends on state the running app owns: a singleton reached through a \
                 static accessor (`LocaleManager.instance()`, `getInstance()`) or a static field \
                 that changes. A port has no such state to read, so `bridge` keeps a function that \
                 reads it, directly or through the unit's other functions, in the original. Port \
                 the pure part with that state as parameters (the locale, the visitor id) and \
                 leave the read in the caller."
            }
        }
    }

    /// The guidance for a unit of `lang`. Division and number semantics differ too much between
    /// languages for one text, so they get one per language. Every other risk reads the same.
    pub fn guidance_for(self, lang: Lang) -> Cow<'static, str> {
        match (self, lang) {
            (Self::NumberSemantics, Lang::Ts) => Cow::Borrowed(
                "JS numbers are f64; bitwise ops truncate to i32; parseInt is lenient. Pick Rust \
                 integer types deliberately. Printing differs: `${n}` gives `1e+21`, `1e-7` and `0` \
                 for -0 where Rust's `{}` does not, so use `js::number_to_string`. `Math.round` \
                 rounds halves up (-2.5 gives -2), Rust's `round` away from zero: use \
                 `js::math_round`. `toFixed` rounds exact halves up ((2.5).toFixed(0) is \"3\"), \
                 Rust's `{:.0}` to even.",
            ),
            (Self::NumberSemantics, Lang::Python) => Cow::Borrowed(
                "Python ints have no width: `&`, `|`, `^` and `>>` work on any size and read a \
                 negative number as two's complement with endless sign bits (`(1 << 70) | 1` is \
                 exact). A Rust integer has a fixed width: pick `i64`, `i128` or a bignum crate \
                 deliberately, and test negative values and values past 64 bits.",
            ),
            (Self::NumberSemantics, Lang::Php) => Cow::Borrowed(
                "PHP `/` gives an int when both operands are ints, or numeric strings that read \
                 as ints, and divide exactly (`6 / 3` and `\"6\" / \"3\"` are `2`), and a float \
                 otherwise (`7 / 2` is `3.5`), where Rust's `/` on two integers truncates. Decide \
                 the result type per call, and record exact and inexact divisions. \
                 `PHP_INT_MIN / -1` is a float, and a zero divisor throws DivisionByZeroError.",
            ),
            (Self::NumberSemantics, Lang::Csharp) => Cow::Borrowed(
                "C# `decimal` is a base-10 type with 28 to 29 digits: `0.1m + 0.2m` is exactly \
                 `0.3m` and `1.10m` keeps its trailing zero. Rust has no such built-in type, and \
                 no JSON number or `f64` keeps it exactly. `bridge` refuses a `decimal` in a \
                 signature: keep that method in C#, or pass the value as a string through a wrapper \
                 and use `rust_decimal` inside the port.",
            ),
            (Self::DivisionSemantics, Lang::Python | Lang::Ruby) => {
                let (ops, example, floats) = if lang == Lang::Python {
                    (
                        "`//` and `%`",
                        "Python's `7 // -2`",
                        "Floats floor too, but the formulas are for ints: `1.0 // 0.1` is 9.0 where \
                         `(1.0 / 0.1).floor()` is 10. A zero divisor raises ZeroDivisionError for \
                         ints and floats, where Rust panics for ints and gives an infinity or NaN \
                         for floats.",
                    )
                } else {
                    (
                        "`/` and `%`",
                        "Ruby's `7 / -2`",
                        "The quotient formula is for integers: a float `/` does not floor, and by \
                         zero it gives an infinity or NaN. A float `%` floors too (`-7.5 % 2` is \
                         0.5). An integer zero divisor raises ZeroDivisionError, where Rust panics.",
                    )
                };
                Cow::Owned(format!(
                    "{lang} integer {ops} floor toward negative infinity and the remainder takes \
                     the sign of the divisor. Rust `/` and `%` truncate. `div_euclid` and \
                     `rem_euclid` equal the floor forms only for a positive divisor \
                     (`7.div_euclid(-2)` is -3, {example} is -4): write \
                     `q = a / b; if a % b != 0 && (a < 0) != (b < 0) {{ q - 1 }}` and \
                     `r = a % b; if r != 0 && (r < 0) != (b < 0) {{ r + b }}`, and record negative \
                     divisors. {floats} Ints never overflow in {lang}, but `i64::MIN / -1` and \
                     `i64::MIN % -1` panic in Rust: use `checked_div` for the first and \
                     `wrapping_rem` for the second, whose answer is 0.",
                    lang = lang.name(),
                ))
            }
            (
                Self::DivisionSemantics,
                Lang::C | Lang::Go | Lang::Java | Lang::Kotlin | Lang::Csharp | Lang::Php,
            ) => {
                let ops = match lang {
                    Lang::Php => "`%`, `intdiv` and `fmod`",
                    _ => "integer `/` and `%`",
                };
                let edges = match lang {
                    Lang::C => {
                        "Integer division by zero and `INT_MIN / -1` (also `INT_MIN % -1`) are \
                         undefined behavior in C, and Rust panics on them: check the divisor first, \
                         or use `checked_div` and `checked_rem`. A `short` or `char` divides as \
                         `int`: widen it first."
                    }
                    Lang::Go => {
                        "An integer zero divisor panics in Go: return `Err`, since `wrapping_div` \
                         panics on it too. The most negative value divided by -1 wraps to itself \
                         and its remainder is 0, where Rust panics: use `wrapping_div` and \
                         `wrapping_rem` at the source's width (`i8` for `int8`, `i32` for `int32`, \
                         and `i64` for `int`, or `i32` on a 32-bit target). Float division by zero \
                         gives an infinity or NaN, as in Rust."
                    }
                    Lang::Java | Lang::Kotlin => {
                        "An integer zero divisor throws ArithmeticException: return `Err`, since \
                         `wrapping_div` panics on it too. `MIN_VALUE / -1` wraps to `MIN_VALUE` and \
                         `MIN_VALUE % -1` is 0, where Rust panics: use `wrapping_div` and \
                         `wrapping_rem` at the source's width (`i32` for an int, short or byte, \
                         since Java and Kotlin divide those as int, and `i64` for a long). Float \
                         division by zero gives an infinity or NaN, as in Rust."
                    }
                    Lang::Csharp => {
                        "An integer or `decimal` zero divisor throws DivideByZeroException, and \
                         `int.MinValue / -1` and `int.MinValue % -1` throw OverflowException on \
                         .NET, also in `unchecked`: return `Err` for both, with `checked_div` and \
                         `checked_rem` at the source's width (`i32` for `int`, `short` and `sbyte`, \
                         which C# divides as `int`, and `i64` for `long`). `double` and `float` \
                         division by zero gives an infinity or NaN, as in Rust."
                    }
                    _ => {
                        "A zero divisor throws DivisionByZeroError for `%` and `intdiv`, and \
                         `intdiv(PHP_INT_MIN, -1)` throws ArithmeticError: use `checked_div` and map \
                         `None` to the error the source threw. `PHP_INT_MIN % -1` is 0, where Rust \
                         panics and `checked_rem` gives `None`: check for a zero divisor, then use \
                         `wrapping_rem`. `%` turns float operands into ints first. `fmod` with a \
                         zero divisor gives NAN, as `%` on `f64` does."
                    }
                };
                Cow::Owned(format!(
                    "{lang} {ops} truncate toward zero and the remainder takes the sign of the \
                     dividend, like Rust: do not add a floor correction or switch to `div_euclid`, \
                     each changes some results when an operand is negative. {edges}",
                    lang = lang.name(),
                ))
            }
            _ => Cow::Borrowed(self.guidance()),
        }
    }
}

/// Strings where regex engines disagree most: `\\w`, `\\d`, `\\s` and `\\b` on non-ASCII,
/// case-insensitive matching (Turkish i, Kelvin sign, long s, final sigma), joiners, line
/// separators and combining marks.
pub const REGEX_TRAPS: [&str; 12] = [
    "Iı İi",
    "K \u{212A} k",
    "ſ s S",
    "x\u{200D}y 👨\u{200D}👩\u{200D}👧",
    "a\u{00A0}b\u{2009}c\u{3000}d",
    "١٢٣ ٤٥",
    "𝟘𝟙 ²³",
    "snake_case foo-bar o'neil",
    "ǅungla Ǆ",
    "one\r\ntwo\u{2028}three\u{85}four",
    "cafe\u{301} café",
    "ΣΑΣ σας ς",
];

/// Whether source text uses regular expressions, so its string inputs get [`REGEX_TRAPS`].
pub fn uses_regex(lang: crate::lang::Lang, source: &str) -> bool {
    use crate::lang::Lang;
    static JS_LITERAL: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let has = |needles: &[&str]| needles.iter().any(|n| source.contains(n));
    match lang {
        Lang::Ts => {
            has(&["RegExp("])
                || JS_LITERAL
                    .get_or_init(|| {
                        regex::Regex::new(
                            r"(?:^|[=(,:!&|?{;]|return)\s*/[^/*\s\n][^/\n]*/[dgimsuyv]*",
                        )
                        .expect("valid regex")
                    })
                    .is_match(source)
        }
        Lang::Python => has(&["re.compile("]) || python_imports_regex(source),
        Lang::Ruby => has(&[
            "=~", "Regexp", "%r{", ".match(", ".scan(/", ".gsub(/", ".sub(/", ".split(/",
            ".match?(",
        ]),
        Lang::Go => has(&["\"regexp\""]),
        Lang::Java => has(&[
            "java.util.regex",
            "Pattern.compile",
            ".replaceAll(",
            ".matches(",
            ".split(",
        ]),
        Lang::Kotlin => has(&["kotlin.text.Regex", "Regex(", ".toRegex("]),
        Lang::C => has(&["<regex.h>", "pcre", "regcomp("]),
        Lang::Php => has(&["preg_", "mb_ereg"]),
        Lang::Csharp => has(&["Regex", "RegularExpressions"]),
        Lang::Powershell => {
            let lower = source.to_ascii_lowercase();
            ["-match", "-replace", "-split", "[regex]", "select-string"]
                .iter()
                .any(|n| lower.contains(n))
        }
        Lang::Swift => has(&["NSRegularExpression", "Regex", "#/", "try /"]),
    }
}

/// Whether Python source contains an `import` or `from ... import` statement naming `re` or `regex`.
fn python_imports_regex(source: &str) -> bool {
    let bytes = source.strip_prefix('\u{FEFF}').unwrap_or(source).as_bytes();
    let (mut i, mut depth, mut buf) = (0, 0usize, Vec::new());
    while i < bytes.len() {
        match bytes[i] {
            b'#' => {
                while i < bytes.len() && !matches!(bytes[i], b'\n' | b'\r') {
                    i += 1;
                }
            }
            b'\'' | b'"' => {
                i = skip_py_string(bytes, i);
                buf.push(b'"');
            }
            b'\\' if matches!(bytes.get(i + 1), Some(b'\n' | b'\r')) => {
                i += 2 + usize::from(bytes.get(i + 1..i + 3) == Some(b"\r\n"));
                buf.push(b' ');
            }
            b'\n' | b'\r' | b';' | b':' if depth == 0 => {
                if std::str::from_utf8(&buf).is_ok_and(is_py_regex_import) {
                    return true;
                }
                buf.clear();
                i += 1;
            }
            b => {
                match b {
                    b'(' | b'[' | b'{' => depth += 1,
                    b')' | b']' | b'}' => depth = depth.saturating_sub(1),
                    _ => {}
                }
                buf.push(if matches!(b, b'\n' | b'\r') { b' ' } else { b });
                i += 1;
            }
        }
    }
    std::str::from_utf8(&buf).is_ok_and(is_py_regex_import)
}

fn skip_py_string(bytes: &[u8], mut i: usize) -> usize {
    let q = bytes[i];
    let triple = bytes.get(i..i + 3) == Some(&[q, q, q]);
    i += if triple { 3 } else { 1 };
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2 + usize::from(bytes.get(i + 1..i + 3) == Some(b"\r\n")),
            _ if triple && bytes.get(i..i + 3) == Some(&[q, q, q]) => return i + 3,
            b if !triple && b == q => return i + 1,
            b'\n' | b'\r' if !triple => return i,
            _ => i += 1,
        }
    }
    i
}

fn is_py_regex_import(stmt: &str) -> bool {
    let is_mod = |m: &str| !m.ends_with('.') && matches!(m.split('.').next(), Some("re" | "regex"));
    let Some((kw, rest)) = stmt.trim().split_once(char::is_whitespace) else {
        return false;
    };
    match kw {
        "import" => rest
            .split(',')
            .any(|item| item.split_whitespace().next().is_some_and(is_mod)),
        "from" => rest
            .trim_start()
            .split_once(char::is_whitespace)
            .is_some_and(|(module, after)| {
                is_mod(module)
                    && after.trim_start().strip_prefix("import").is_some_and(|t| {
                        t.starts_with(|c: char| c.is_whitespace() || matches!(c, '(' | '*'))
                    })
            }),
        _ => false,
    }
}

/// What compiles a Python function to machine code, from one of its decorators
/// (`@njit`, `@numba.jit(cache=True)`, `@cython.cfunc`, `@jax.jit`).
pub fn compiled_by(decorator: &str) -> Option<&'static str> {
    let d = decorator.trim().trim_start_matches('@');
    let name = d.split('(').next().unwrap_or(d).trim();
    if name.starts_with("cython.") {
        return Some("Cython");
    }
    let (module, last) = name.rsplit_once('.').map_or(("", name), |(m, l)| (m, l));
    if module == "jax" || module.starts_with("jax.") {
        return (last == "jit").then_some("JAX");
    }
    let numba_module = matches!(module, "" | "numba" | "nb" | "cuda" | "numba.cuda");
    let numba_name = matches!(
        last,
        "jit" | "njit" | "vectorize" | "guvectorize" | "cfunc" | "stencil" | "generated_jit"
    );
    (numba_module && numba_name).then_some("numba")
}

/// The Python functions a decorator compiles: name, line of the `def`, compiler.
pub fn python_compiled(source: &str) -> Vec<(String, u32, &'static str)> {
    let mut out = Vec::new();
    let (mut pending, mut depth) = (None, 0i32);
    for (i, line) in source.lines().enumerate() {
        let t = line.trim_start();
        if depth > 0 {
            depth += paren_balance(t);
            continue;
        }
        if let Some(rest) = t.strip_prefix('@') {
            pending = pending.or(compiled_by(rest));
            depth = paren_balance(t).max(0);
        } else if let Some(def) = t
            .strip_prefix("def ")
            .or_else(|| t.strip_prefix("async def "))
        {
            if let Some(by) = pending.take() {
                let name = def.split(['(', ':']).next().unwrap_or("").trim();
                out.push((name.to_string(), (i + 1) as u32, by));
            }
        } else if !t.is_empty() && !t.starts_with('#') {
            pending = None;
        }
    }
    out
}

fn paren_balance(line: &str) -> i32 {
    line.chars().fold(0, |n, c| match c {
        '(' => n + 1,
        ')' => n - 1,
        _ => n,
    })
}

/// Whether a JS regex matches case-insensitively where Rust's `(?i)` folds more: without the
/// `u` or `v` flag JS never folds `ſ` to `s` or the Kelvin sign to `k`.
pub fn regex_folds_differently(pattern: &str, flags: &str) -> bool {
    if !flags.contains('i') || flags.contains('u') || flags.contains('v') {
        return false;
    }
    let mut escaped = false;
    pattern.chars().any(|c| {
        let letter = !escaped && matches!(c, 's' | 'S' | 'k' | 'K');
        escaped = !escaped && c == '\\';
        letter
    })
}

/// Whether a JS regex uses a class whose meaning differs between JS and the `regex` crate:
/// `\d`, `\w` and `\b` are ASCII-only in JS (Unicode in Rust unless written `(?-u)`), and
/// `\s` covers other spaces (U+FEFF; Rust's `\s` has U+0085).
pub fn regex_classes_differ(pattern: &str) -> bool {
    let mut chars = pattern.chars();
    while let Some(c) = chars.next() {
        if c == '\\'
            && let Some(next) = chars.next()
            && matches!(next, 'd' | 'D' | 'w' | 'W' | 's' | 'S' | 'b' | 'B')
        {
            return true;
        }
    }
    false
}

/// Whether a JS regex uses features the `regex` crate does not support.
pub fn regex_needs_fancy(pattern: &str, flags: &str) -> bool {
    if flags.contains('y') {
        return true;
    }
    if ["(?=", "(?!", "(?<=", "(?<!", "\\k<"]
        .iter()
        .any(|needle| pattern.contains(needle))
    {
        return true;
    }
    let bytes = pattern.as_bytes();
    let mut in_class = false;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => {
                if !in_class && bytes.get(i + 1).is_some_and(|b| (b'1'..=b'9').contains(b)) {
                    return true;
                }
                i += 1;
            }
            b'[' => in_class = true,
            b']' => in_class = false,
            _ => {}
        }
        i += 1;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::{
        compiled_by, python_compiled, regex_folds_differently, regex_needs_fancy, uses_regex,
    };

    #[test]
    fn detects_case_folds_rust_widens() {
        assert!(regex_folds_differently("^(ms|secs?)$", "i"));
        assert!(regex_folds_differently("K", "gi"));
        assert!(!regex_folds_differently("secs?", "iu"));
        assert!(!regex_folds_differently("secs?", "g"));
        assert!(!regex_folds_differently("\\s+\\d", "i"));
        assert!(!regex_folds_differently("abc", "i"));
    }
    use crate::lang::Lang;

    #[test]
    fn finds_regex_use() {
        assert!(uses_regex(Lang::Ts, "const re = /\\w+/gu;"));
        assert!(uses_regex(Lang::Ts, "return s.replace(/[^a-z]/g, '')"));
        assert!(uses_regex(Lang::Ts, "new RegExp(p, 'i')"));
        assert!(!uses_regex(Lang::Ts, "const half = a / b / 2;"));
        assert!(!uses_regex(Lang::Ts, "// a comment\nconst x = 1;"));
        for src in [
            "import re\n\ndef f(s):\n    return re.sub('a', 'b', s)\n",
            "import re\r\n\r\ndef f(s):\r\n    return re.sub('a', 'b', s)\r\n",
            "import re",
            "\u{FEFF}import re\r\n",
            "import re  # comment\n",
            "import os, re\n",
            "import re, os\n",
            "import os, re as rx, sys\n",
            "import re as rx\n",
            "import regex\n",
            "import os, regex\n",
            "import regex as re2\n",
            "from re import sub\n",
            "from re import (\n    sub,\n    match,\n)\n",
            "from regex import compile\n",
            "def f(s):\n    import re\n    return re.sub('a', 'b', s)\n",
            "import os; import re\n",
            "if cond: import re\n",
            "import os, \\\n    re\n",
            "import os, \\\r\n    re\r\n",
            "p = re.compile(r'\\d+')\n",
        ] {
            assert!(uses_regex(Lang::Python, src), "expected regex: {src:?}");
        }
        for src in [
            "import requests\n",
            "import result\n",
            "from re_utils import x\n",
            "from regex_utils import x\n",
            "import regex_utils\n",
            "from mypkg.re import x\n",
            "import mypkg.re\n",
            "from .re import x\n",
            "from . import re\n",
            "import os as re\n",
            "# import re\n",
            "\"\"\"\nimport re\n\"\"\"\n",
            "s = \"a; import re\"\n",
        ] {
            assert!(!uses_regex(Lang::Python, src), "unexpected regex: {src:?}");
        }
        assert!(uses_regex(Lang::Go, "import \"regexp\""));
        assert!(uses_regex(Lang::Ruby, "s =~ /a/"));
        assert!(uses_regex(Lang::Java, "Pattern.compile(\"a+\")"));
        assert!(uses_regex(Lang::C, "#include <regex.h>"));
    }

    #[test]
    fn finds_compiled_python() {
        assert_eq!(compiled_by("@njit"), Some("numba"));
        assert_eq!(
            compiled_by("@numba.jit(nopython=True, cache=True)"),
            Some("numba")
        );
        assert_eq!(compiled_by("@nb.vectorize(['f8(f8)'])"), Some("numba"));
        assert_eq!(compiled_by("@cuda.jit"), Some("numba"));
        assert_eq!(compiled_by("@cython.cfunc"), Some("Cython"));
        assert_eq!(compiled_by("@jax.jit"), Some("JAX"));
        assert_eq!(compiled_by("@functools.lru_cache"), None);
        assert_eq!(compiled_by("@app.jit_route"), None);
        let src = "import numba\n\n@numba.njit(\n    cache=True,\n)\ndef step(x, dt):\n    return x + dt\n\n@staticmethod\ndef plain():\n    pass\n\n@property\n@njit\ndef energy(s):\n    return s\n";
        assert_eq!(
            python_compiled(src),
            [
                ("step".to_string(), 6, "numba"),
                ("energy".to_string(), 15, "numba")
            ]
        );
    }

    #[test]
    fn detects_classes_that_differ_between_engines() {
        assert!(super::regex_classes_differ("^\\d+$"));
        assert!(super::regex_classes_differ("[\\w-]+"));
        assert!(super::regex_classes_differ("\\bword\\b"));
        assert!(!super::regex_classes_differ("\\\\d"));
        assert!(!super::regex_classes_differ("[a-z]+\\."));
    }

    #[test]
    fn detects_unsupported_regex_features() {
        assert!(regex_needs_fancy("(?<=a)b", ""));
        assert!(regex_needs_fancy("(a)\\1", ""));
        assert!(regex_needs_fancy("a", "y"));
        assert!(!regex_needs_fancy("[\\w\\d]+?", "g"));
        assert!(!regex_needs_fancy("(?<name>x)", "d"));
        assert!(!regex_needs_fancy("[\\1]", ""));
    }
}
