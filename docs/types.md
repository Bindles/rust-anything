# Types

`bridge` reads each exported function's types from the source and writes the port's signature in
`port.rs` from them. This page lists, per language, what a source type becomes there, and which
types keep a function in its language, with the reason `bridge` gives.

How to read the tables:

- **Port type** is the Rust type of a parameter or result. A port function returns
  `Result<T, String>` and the table gives the `T`; in C it returns `T`, as the C function does.
- `serde_json::Value` means the value crosses as JSON as it is: objects, maps, unions of different
  types and anything the mapping does not know.
- **refused** means the function stays in its language. The note is the reason `bridge` prints,
  where it names the type.
- A parameter with a default becomes `Option<T>`, unless the default is a literal Rust can write
  (a number, `true`/`false` or a plain string), in Python, Ruby, PHP and C#. In TypeScript and
  JavaScript every parameter with a default is `Option<T>`. PowerShell has its own rule, under
  [PowerShell](#powershell).
- `cargo test --test types_doc` checks every row against the mapping, so a row that no longer
  matches the code fails the build.

## TypeScript

Types are read from the annotations. Local type aliases are resolved first.

| Source type | Port type | Notes |
|---|---|---|
| `string` | `String` | |
| `number` | `f64` | |
| `boolean` | `bool` | |
| `void`, `undefined` | refused | returns nothing: the recording only compares return values, so a port that does nothing would pass |
| `string[]`, `Array<string>`, `readonly string[]` | `Vec<String>` | |
| `string \| undefined`, `string \| null` | `Option<String>` | |
| `'a' \| 'b'` | `String` | a union of string literals |
| `Promise<boolean>` | `bool` | the port function is `async` |
| `Record<string, number>`, `Map<string, number>`, `{ x: number }` | `serde_json::Value` | |
| `string \| number` | `serde_json::Value` | |
| `(x: number) => number`, `Function` | refused | takes or returns a function |
| `RegExp` | refused | takes or returns a RegExp |
| `Iterator<number>`, `Generator<number>` | refused | a lazy iterator |

A parameter with no annotation takes its JSDoc type, else the type of its default, else
`serde_json::Value`. A function with a rest parameter (`...xs: string[]`) is kept in TypeScript/JavaScript. A type whose members include a method, and a function's own type parameter
that is not limited to data, are refused too.

## JavaScript

Types are read from JSDoc `@param {T}` and `@returns {T}` tags, or from a `.d.ts` file next to the
source.

| Source type | Port type | Notes |
|---|---|---|
| `{string}`, `{String}` | `String` | |
| `{number}`, `{Number}` | `f64` | |
| `{boolean}` | `bool` | |
| `{string[]}`, `{Array<string>}`, `{Array.<string>}` | `Vec<String>` | |
| `{?number}` | `Option<f64>` | |
| `{number=}` | `Option<f64>` | an optional parameter |
| `{...string}` | refused | takes a rest parameter |
| `{Object.<string, number>}`, `{Object}`, `{*}` | `serde_json::Value` | |
| `{function(string): number}` | `serde_json::Value` | not read: the parameter counts as untyped |
| `{RegExp}` | refused | takes or returns a RegExp |

## Python

Types are read from the hints. `typing.` and quotes around a forward reference are dropped.

| Source type | Port type | Notes |
|---|---|---|
| `str` | `String` | |
| `int` | `i64` | |
| `float` | `f64` | |
| `bool` | `bool` | |
| `bytes`, `bytearray`, `memoryview` | `Vec<u8>` | |
| `Path`, `pathlib.Path`, `PurePath`, `os.PathLike` | `std::path::PathBuf` | the port gets the path's text (`os.fspath`); a result goes back as a `pathlib.Path` |
| `Optional[Path]`, `Path \| None` | `Option<std::path::PathBuf>` | |
| `None` | refused | returns nothing: the recording only compares return values, so a port that does nothing would pass |
| `list[str]`, `List[str]`, `Sequence[str]`, `Iterable[str]` | `Vec<String>` | |
| `list` | `Vec<serde_json::Value>` | |
| `Optional[int]`, `int \| None` | `Option<i64>` | |
| `list[int \| None]` | `Vec<Option<i64>>` | |
| `dict[str, float]`, `Mapping[str, float]` | `serde_json::Value` | |
| `dict[int, str]`, `dict` | `serde_json::Value` | a dict with one key named like a marker (`{"$set": {...}}`) is still the dict: a caller's reaches the port as `{"$dict": [[key, value]]}`, which a port that means such a dict reads and writes the same way; a marker is read only when its value has the marker's shape, so `{"$set": {...}}` is the dict and `{"$set": [...]}` is a set; a port that writes the bare `{"$set": {...}}` returns that dict; a `set`, a tuple or a lone surrogate is passed as the value itself, and a dict that is exactly the `{"$object": ..., "attrs": ...}` pair a class instance records as is read as that instance |
| `tuple[int, int]`, `set[str]`, `frozenset[str]` | `serde_json::Value` | |
| `int \| str`, `Union[int, str]` | `serde_json::Value` | |
| `Literal['a', 'b']` | `String` | |
| `Any`, `object` | `serde_json::Value` | |
| `Callable[[int], int]` | refused | takes or returns a function |
| `Iterator[int]`, `Generator[int, None, None]` | refused | a lazy iterator |

A parameter with no hint takes the type of its default, else `f64` if the body uses it as a number,
else `serde_json::Value`. These count: `-`, `/`, `//` and `**` with it; a comparison with a number
literal (`x < 1`); `min`, `max`, `abs`, `round`, `divmod` and `math.*` calls; `*` next to a float
literal (`x * 0.5`); `+` next to a number literal; `%` after one. `x * 2` does not, since `"ab" * 2`
repeats a string. Only a plain parameter name as an operand or call argument counts: `(x) - 1`, `-x` and
`abs(f(x))` do not. `*args`, `**kwargs`, generators and decorators other than `@cache` and
`@lru_cache` are refused.

## Go

| Source type | Port type | Notes |
|---|---|---|
| `string` | `String` | |
| `bool` | `bool` | |
| `int`, `int8`, `int16`, `int32`, `int64` | `i64` | |
| `uint8`, `uint16`, `uint32`, `byte`, `rune` | `i64` | |
| `uint64`, `uint` | `u64` | |
| `uintptr` | `usize` | |
| `float32`, `float64` | `f64` | |
| `[]string` | `Vec<String>` | |
| `[]uint64` | `Vec<u64>` | |
| `[]byte` | `Vec<i64>` | a list of numbers, not bytes |
| `[4]int`, `[32]byte` | `Vec<i64>` | exactly that many items: a list of another length is refused, not padded or cut |
| `[2]uint64` | `Vec<u64>` | |
| `map[string]int` | `serde_json::Value` | |
| `Point` | refused | uses the type `Point`, which is not a struct of plain fields declared in this file |
| `map[int]string` | refused | JSON object keys are strings |
| `*Point` | refused | takes or returns a pointer |
| `func(int) int` | refused | takes or returns a function |
| `chan int` | refused | takes or returns a channel |
| `any`, `interface{}` | refused | values of any type |
| `[][4]int` | refused | fixed-size array inside another type |
| `[2][]byte` | refused | a fixed-size array of byte slices crosses as base64 |
| `time.Time` | refused | from another package |

A trailing `error` result is dropped from the port type: the Rust function returns `Err` where the
Go one returns an error. Two or more other results cross as one `serde_json::Value` array. An
`error` parameter, a generic function and a variadic one are refused.

## C

`bridge` passes C scalars at the C ABI, so the port keeps their width and sign.

| Source type | Port type | Notes |
|---|---|---|
| `int` | `std::ffi::c_int` | |
| `unsigned int` | `std::ffi::c_uint` | |
| `short` | `std::ffi::c_short` | |
| `unsigned short` | `std::ffi::c_ushort` | |
| `long` | `std::ffi::c_long` | 32 bits on Windows |
| `unsigned long` | `std::ffi::c_ulong` | |
| `long long` | `std::ffi::c_longlong` | |
| `unsigned long long` | `std::ffi::c_ulonglong` | |
| `char` | `std::ffi::c_char` | |
| `signed char` | `std::ffi::c_schar` | |
| `unsigned char` | `std::ffi::c_uchar` | |
| `int8_t` | `i8` | |
| `int16_t` | `i16` | |
| `int32_t` | `i32` | |
| `int64_t` | `i64` | |
| `uint8_t` | `u8` | |
| `uint16_t` | `u16` | |
| `uint32_t` | `u32` | |
| `uint64_t` | `u64` | |
| `size_t`, `uintptr_t` | `usize` | |
| `ssize_t`, `ptrdiff_t`, `intptr_t` | `isize` | |
| `float` | `f32` | |
| `double` | `f64` | |
| `bool`, `_Bool` | `bool` | |
| `void` | `()` | |
| `long double`, `wchar_t` | refused | not a C scalar the bridge knows |

The specifiers may come in any order (`long unsigned int`), and `const` and `volatile` are
ignored. An `enum` is `std::ffi::c_int`, and a project `typedef` of a scalar is that scalar.

Pointers depend on the parameter next to them:

- `const char *` is a string: `Option<&[u8]>`.
- A `const` byte pointer (`const uint8_t *`, `const void *`) followed by an integer length is
  `&[u8]`, and the length is left out of the port.
- A writable byte pointer (`char *`, `uint8_t *`) with a size parameter is `&mut [u8]`.
- A pointer to a scalar the function writes (`int *`, `size_t *`) is `Option<&mut T>`, with `T`
  the scalar's port type.
- `char **` that points into one of the string parameters is `Option<&mut Option<usize>>`, an
  offset into that string. A returned pointer into one is `Option<usize>`.
- A struct passed by value whose fields are all scalars becomes a `#[repr(C)]` struct in the port.

Any other pointer, array or function pointer parameter is refused ("ownership must be designed"),
and so are any other returned pointer ("who frees it must be designed") and variadic functions.

## Java

| Source type | Port type | Notes |
|---|---|---|
| `String`, `CharSequence` | `String` | |
| `int`, `long`, `short`, `byte`, `Integer`, `Long` | `i64` | a boxed `Integer` is not optional |
| `double`, `float`, `Double`, `Float` | `f64` | |
| `boolean`, `Boolean` | `bool` | |
| `void` | refused | returns nothing: the recording only compares return values, so a port that does nothing would pass |
| `int[]`, `List<Integer>`, `ArrayList<Integer>`, `Collection<Integer>`, `Iterable<Integer>` | `Vec<i64>` | |
| `Map<String, Integer>`, `HashMap<String, Integer>` | `serde_json::Value` | |
| `Optional<String>` | `Option<String>` | |
| `OptionalInt` | `Option<i64>` | |
| `List<? extends CharSequence>` | `Vec<String>` | in a parameter; refused in a result |
| `Map<Integer, String>` | refused | JSON object keys are strings |
| `List<? super String>` | refused | uses a wildcard |
| `char`, `Character` | refused | a UTF-16 code unit |
| `Object` | refused | values of any type |
| `TreeSet<String>`, `SortedSet<String>`, `NavigableSet<String>`, `LinkedHashSet<String>` | `Vec<String>` | in the set's order; repeated elements are a mismatch |
| `Set<String>`, `HashSet<String>` | refused | an unordered collection |
| `BigInteger`, `BigDecimal` | refused | an immutable JDK value: bridge a `public static` seam that takes and returns its `toString()` text |
| `Function<Integer, Integer>`, `Runnable` | refused | takes or returns a function |
| `Stream<String>` | refused | a lazy sequence |

Generic and variadic methods are refused.

`java.math.BigDecimal` and `BigInteger` hold no state, so unlike other classes their reason is not
passed to callers: a seam such as `String feeText(String amount)` that returns
`Fees.fee(new BigDecimal(amount)).toString()` is bridged. A method that also reads a singleton, a
static field, the clock or the default locale keeps that reason, and a project class named
`BigDecimal` is still a class.

## Kotlin

| Source type | Port type | Notes |
|---|---|---|
| `String` | `String` | |
| `Int`, `Long`, `Short`, `Byte` | `i64` | |
| `Double`, `Float` | `f64` | |
| `Boolean` | `bool` | |
| `Unit` | refused | returns nothing: the recording only compares return values, so a port that does nothing would pass |
| `String?` | `Option<String>` | |
| `List<Int>`, `MutableList<Int>`, `ArrayList<Int>`, `Array<Int>`, `IntArray`, `LongArray` | `Vec<i64>` | |
| `List<Int?>` | `Vec<Option<i64>>` | |
| `DoubleArray` | `Vec<f64>` | |
| `BooleanArray` | `Vec<bool>` | |
| `Map<String, Int>`, `HashMap<String, Int>` | `serde_json::Value` | |
| `LinkedHashSet<String>` | `Vec<String>` | in the set's order; repeated elements are a mismatch |
| `List<out CharSequence>` | `Vec<String>` | in a parameter; refused in a result |
| `List<in String>` | refused | uses a projection |
| `UInt`, `ULong` | refused | uses the class |
| `ByteArray`, `ShortArray`, `FloatArray` | refused | which the Java wire cannot carry yet |
| `Char`, `CharArray` | refused | UTF-16 code unit |
| `Any` | refused | values of any type |
| `Set<String>`, `MutableSet<String>`, `HashSet<String>` | refused | an unordered collection |
| `Pair<Int, Int>` | refused | no tuple in the dialect |
| `(Int) -> Int` | refused | takes or returns a function |
| `Sequence<Int>` | refused | a lazy sequence |

`vararg` parameters are refused.

## C#

| Source type | Port type | Notes |
|---|---|---|
| `string` | `String` | |
| `int`, `long`, `short`, `byte`, `sbyte`, `uint`, `ushort` | `i64` | |
| `double`, `float` | `f64` | |
| `bool` | `bool` | |
| `void` | refused | returns nothing: the recording only compares return values, so a port that does nothing would pass |
| `int?`, `Nullable<int>` | `Option<i64>` | |
| `int[]`, `List<int>`, `IEnumerable<int>`, `IReadOnlyList<int>`, `HashSet<int>`, `ISet<int>` | `Vec<i64>` | a set crosses as an array |
| `Dictionary<string, int>` | `serde_json::Value` | |
| `ulong`, `nint`, `nuint` | refused | wider than a JSON-safe integer |
| `decimal` | refused | a 128-bit decimal no JSON number keeps exactly |
| `Dictionary<int, string>` | refused | JSON object keys are strings |
| `(int, string)`, `(int Count, int Width)` | `serde_json::Value` | crosses as a JSON array `[3, 10]`; element names are compile-time only, so the recording keeps values, not names |
| `(int, int, int, int, int, int, int, int)` | refused | whose tail `ValueTuple` the converter cannot read back |
| `char` | refused | a UTF-16 code unit |
| `object`, `dynamic` | refused | values of any type |
| `Func<int, int>`, `Action<int>` | refused | takes or returns a delegate |
| `Task<int>` | refused | is async |
| `DateTime`, `Guid` | refused | uses the type |

A record, class or struct declared in the project crosses as `serde_json::Value` when:

- it is `public`, and not `static`, `abstract` or generic, and has no base list (it neither
  derives from a class nor implements an interface);
- its name is declared once in the project (two classes named `Point` in different namespaces
  refuse both);
- it has no constructor that takes arguments and no public instance fields (static fields are
  fine);
- it has at least one property, and each property's type crosses (a `decimal` property refuses
  it, and so does a type that contains itself).

Its properties are the public instance auto-properties with `get` and `set` or `init`
(`{ get; set; }`, `{ get; init; }`), plus a positional record's parameters, as in
`public record Point(double X, double Y)`. Other members, such as a getter-only `{ get; }` or a
static property, are left out and their types are not checked.

`ref`, `out`, `in` and `params` parameters and generic methods are refused. So is a parameter whose
default is not a literal (`int width = Width`): the wrapper is another class and cannot see the
name. Numbers, strings, `true`, `false`, `null` and `default` are copied as written.

## Ruby

Types are read from the YARD tags in the comment right above the `def`: `@param name [Types]` (or
`@param [Types] name`) and `@return [Types]`. The table shows what goes between the brackets.

| Source type | Port type | Notes |
|---|---|---|
| `String`, `Symbol` | `String` | |
| `Integer` | `i64` | |
| `Float`, `Numeric` | `f64` | |
| `Boolean`, `true`, `false` | `bool` | |
| `nil` | refused | returns nothing: the recording only compares return values, so a port that does nothing would pass |
| `String, nil` | `Option<String>` | |
| `Array<String>` | `Vec<String>` | |
| `Array` | `Vec<serde_json::Value>` | |
| `Hash{String => Integer}`, `Hash{Symbol => Integer}` | `serde_json::Value` | |
| `Hash<String, Integer>`, `Array(String)` | `serde_json::Value` | not read: write `Hash{K => V}` and `Array<T>` |
| `Integer, Float`, `Object` | `serde_json::Value` | |

A parameter with no tag takes the type of its default, else `f64` if the body does arithmetic with
it, else `serde_json::Value`. `*args`, `**options`, blocks and methods that `yield` are refused.

## PHP

Types are read from the declarations and from phpdoc (`@param int[] $xs`, `@return list<string>`).
A declared type wins, except `array` and `mixed`, where a phpdoc type is used when there is one.

| Source type | Port type | Notes |
|---|---|---|
| `string` | `String` | |
| `int` | `i64` | |
| `float` | `f64` | |
| `bool`, `true`, `false` | `bool` | |
| `void` | refused | returns nothing: the recording only compares return values, so a port that does nothing would pass |
| `null` | refused | returns nothing: the recording only compares return values, so a port that does nothing would pass |
| `?int`, `int\|null` | `Option<i64>` | |
| `int[]`, `list<int>`, `array<int>`, `array<int, int>` | `Vec<i64>` | |
| `array<string, int>` | `serde_json::Value` | |
| `array`, `iterable`, `mixed` | `serde_json::Value` | |
| `int\|string` | `serde_json::Value` | |
| `array{a: int}` | `serde_json::Value` | a shape is not read |

A parameter with no type takes the type of its default, else `serde_json::Value`. A parameter
taken by reference (`int &$n`) becomes `&mut T` in the port, and `record` keeps its value after the
call. A declared `callable` or class type, `...$args` and generators are refused. A
function whose default names a constant the file declares with `const`, or one imported with
`use const`, stays in PHP: the wrapper copies neither.

A public static method of a class crosses the bridge like a function only when the wrapper can
replace the class's file: one declaration, no top-level code (a `define`, a `require` or a side
effect), a `final` class, every public member a static method and no static property. A class
that is not final keeps its static methods in PHP, and so does one with a public instance method,
a non-public constructor, a public constant or property, a static property, a trait, a parent, an
interface, a method that returns by reference, or a default that names a class constant or an
imported constant, uses `__LINE__`, `__FILE__` or `__DIR__`, or creates an object. The reason: the
generated wrapper replaces the whole class and the whole file with a `final class`, PHP has no
partial classes, and a non-final original could be extended elsewhere. Private and protected
instance helpers other than the constructor do not block: the wrapper has no instance methods,
and the port carries their logic. A class with one kept method keeps all its methods, whether the
reason is a `void` return or `--keep`.

## PowerShell

Types are read from the `[type]` before each parameter in `param()`, and the result from
`[OutputType()]`. `System.` is optional, and case does not matter.

| Source type | Port type | Notes |
|---|---|---|
| `[string]` | `String` | |
| `[int]`, `[long]`, `[byte]`, `[uint32]` | `i64` | |
| `[double]`, `[float]`, `[single]` | `f64` | |
| `[bool]`, `[switch]` | `bool` | |
| `[string[]]` | `Vec<String>` | |
| `[array]`, `[object[]]` | `Vec<serde_json::Value>` | |
| `[hashtable]`, `[ordered]`, `[pscustomobject]`, `[object]` | `serde_json::Value` | |
| `[uint64]`, `[ulong]` | refused | wider than a JSON-safe integer |
| `[decimal]` | refused | a 128-bit decimal no JSON number keeps exactly |
| `[char]`, `[char[]]` | refused | `char` is a UTF-16 code unit |
| `[datetime]`, `[guid]` | refused | takes a .NET object |
| `[scriptblock]` | refused | takes a script block |

An untyped parameter is `serde_json::Value`. A parameter that is untyped or typed as an array,
`[hashtable]`, `[ordered]`, `[pscustomobject]` or `[object]` is `Option<T>`, unless it is
`Mandatory` or has a default other than `$null`. A result type the table refuses is
`serde_json::Value`. Filters, workflows and functions that read the pipeline are refused.

## Swift

Types are read from each parameter's annotation and the `->` result. `Swift.` is optional.

| Source type | Port type | Notes |
|---|---|---|
| `String` | `String` | |
| `Int`, `Int64`, `Int32`, `Int16`, `Int8`, `UInt32`, `UInt16`, `UInt8` | `i64` | |
| `Double`, `Float` | `f64` | |
| `Bool` | `bool` | |
| `Void`, `()` | refused | returns nothing: the recording only compares return values, so a port that does nothing would pass |
| `Int?`, `Optional<Int>` | `Option<i64>` | |
| `[String]`, `Array<String>` | `Vec<String>` | |
| `[String: Int]`, `Dictionary<String, Int>` | `serde_json::Value` | |
| `UInt`, `UInt64` | `u64` | the port keeps the upper half of the range; an optional or an array follows (`Option<u64>`, `Vec<u64>`) |
| `[Int: String]` | refused | JSON object keys are strings |
| `Set<Int>` | refused | uses a `Set`, whose order changes from run to run |
| `(Int, String)` | refused | uses a tuple |
| `Character` | refused | uses a `Character`: one grapheme cluster |
| `Substring` | refused | shares its string's storage |
| `(Int) -> Int` | refused | takes or returns a closure |
| `inout Int` | refused | takes an `inout` parameter |
| `Any`, `AnyObject` | refused | values of any type |
| `Decimal` | refused | a decimal no JSON number keeps exactly |
| `Date`, `Data`, `URL` | refused | uses the Foundation type |
| `Point` | refused | uses the class `Point` |

A parameter's default stays in the wrapper, which passes every argument, so the port's parameter
is the plain type. Generic, `async` and `rethrows` functions, variadic parameters and `@objc`
functions are refused, and so are methods and functions in an `extension`: a unit is a file's
top-level functions.
