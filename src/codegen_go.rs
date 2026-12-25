//! Go: the cgo wrapper package (the original API over the Rust library), and the driver that
//! calls a package's functions by name for record, diff and bench.

use std::cell::OnceCell;
use std::collections::HashSet;
use std::fmt::Write as _;
use std::path::Path;

use crate::bridge::Manifest;
use crate::ts::exports::ExportedFn;

/// The result types of a Go function, without the trailing `error`, and whether it has one.
pub fn results(f: &ExportedFn) -> (Vec<String>, bool) {
    let text = f.native_return.as_deref().unwrap_or("()").trim();
    let inner = text
        .strip_prefix('(')
        .and_then(|s| s.strip_suffix(')'))
        .unwrap_or(text);
    let mut parts = split_top(inner);
    let fallible = parts.last().is_some_and(|p| p == "error");
    if fallible {
        parts.pop();
    }
    (parts, fallible)
}

/// The port type of a Go type whose range `i64` cannot hold (`uint64`, `uint`, `uintptr`), alone
/// or as the items of a slice or a fixed-size array; `None` for every other type.
pub fn unsigned_port_type(go: &str) -> Option<String> {
    match go.trim() {
        "uint64" | "uint" => Some("u64".into()),
        "uintptr" => Some("usize".into()),
        go => go
            .strip_prefix("[]")
            .or_else(|| fixed_array(go).map(|(_, item)| item))
            .and_then(unsigned_port_type)
            .map(|item| format!("Vec<{item}>")),
    }
}

/// The length and item type of a Go fixed-size array (`[4]int` is `(4, "int")`); `None` for a
/// slice or any other type. The length has to be an integer literal, read as Go reads it.
pub fn fixed_array(go: &str) -> Option<(usize, &str)> {
    let (len, item) = go.trim().strip_prefix('[')?.split_once(']')?;
    Some((go_int_literal(len.trim())?, item.trim()))
}

/// A Go integer literal: decimal, `0x`/`0o`/`0b`, or octal with a leading `0` (`010` is 8), with
/// `_` between digits; `None` for anything else, a named constant included.
fn go_int_literal(text: &str) -> Option<usize> {
    let lower = text.to_ascii_lowercase();
    let (digits, radix) = if let Some(rest) = lower.strip_prefix("0x") {
        (rest, 16)
    } else if let Some(rest) = lower.strip_prefix("0o") {
        (rest, 8)
    } else if let Some(rest) = lower.strip_prefix("0b") {
        (rest, 2)
    } else if lower.len() > 1 && lower.starts_with('0') {
        (&lower[1..], 8)
    } else {
        (lower.as_str(), 10)
    };
    // One `_` may follow a base prefix (`0x_FF`, `0_17`); a decimal cannot start with one.
    let digits = match radix {
        10 => digits,
        _ => digits.strip_prefix('_').unwrap_or(digits),
    };
    if digits.is_empty()
        || digits.starts_with('_')
        || digits.ends_with('_')
        || digits.contains("__")
    {
        return None;
    }
    let digits = digits.replace('_', "");
    if !digits.chars().all(|c| c.is_digit(radix)) {
        return None;
    }
    usize::from_str_radix(&digits, radix).ok()
}

fn split_top(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut current = String::new();
    for c in text.chars() {
        match c {
            '[' | '(' | '{' => depth += 1,
            ']' | ')' | '}' => depth -= 1,
            ',' if depth == 0 => {
                out.push(current.trim().to_string());
                current.clear();
                continue;
            }
            _ => {}
        }
        current.push(c);
    }
    if !current.trim().is_empty() {
        out.push(current.trim().to_string());
    }
    out
}

/// Exported identifiers in a Go type: the package's own named types.
fn local_types(t: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut word = String::new();
    let mut prev = ' ';
    for c in t.chars().chain(std::iter::once(' ')) {
        if c.is_alphanumeric() || c == '_' {
            word.push(c);
            continue;
        }
        if !word.is_empty() {
            if word.starts_with(char::is_uppercase) && prev != '.' {
                out.push(std::mem::take(&mut word));
            }
            word.clear();
        }
        prev = c;
    }
    out
}

/// `t` with the package's named types qualified as `pkg.Name`.
fn qualify(t: &str) -> String {
    let mut out = String::new();
    let mut word = String::new();
    let mut prev = ' ';
    for c in t.chars().chain(std::iter::once('\0')) {
        if c.is_alphanumeric() || c == '_' {
            word.push(c);
            continue;
        }
        if !word.is_empty() {
            if word.starts_with(char::is_uppercase) && prev != '.' {
                out.push_str("pkg.");
            }
            out.push_str(&word);
            word.clear();
        }
        if c != '\0' {
            out.push(c);
        }
        prev = c;
    }
    out
}

/// Every named type the exported signatures use.
pub fn used_types(m: &Manifest) -> Vec<String> {
    let mut names: Vec<String> = m
        .exports
        .iter()
        .flat_map(|f| {
            f.params
                .iter()
                .filter_map(|p| p.native_type.clone())
                .chain(results(f).0)
                .collect::<Vec<_>>()
        })
        .flat_map(|t| local_types(&t))
        .collect();
    names.sort();
    names.dedup();
    names
}

/// The Go sources of the unit (not tests).
pub fn unit_sources(m: &Manifest) -> Vec<String> {
    let unit = m.root.join(m.unit.trim_end_matches('/'));
    package_sources(&m.root, &unit, None)
}

/// Profiling passes the already-read hot file separately. Reuse the wrapper's
/// target and declaration filters when looking up its sibling types.
pub(crate) fn package_sources(root: &Path, unit: &Path, exclude: Option<&Path>) -> Vec<String> {
    let _target = crate::lang::go::target_scope();
    let dir = if unit.is_file() {
        unit.parent().unwrap_or(unit)
    } else {
        unit
    };
    // Walk from the project root so its ignore rules also apply when a
    // nested package is profiled without a surrounding Git checkout.
    let package = dir.to_path_buf();
    let mut files: Vec<_> = crate::walk::filtered(root, move |e| {
        if e.file_type().is_some_and(|t| t.is_dir()) {
            package.starts_with(e.path())
        } else {
            e.path().parent() == Some(package.as_path())
        }
    })
    .hidden(true)
    .require_git(false)
    .build()
    .flatten()
    .filter(|e| e.file_type().is_some_and(|t| t.is_file()))
    .map(|e| e.into_path())
    .filter(|p| {
        Some(p.as_path()) != exclude
            && p.extension().is_some_and(|e| e == "go")
            && !p.to_string_lossy().ends_with("_test.go")
    })
    .collect();
    files.sort();
    files
        .iter()
        .filter_map(|p| {
            let src = std::fs::read_to_string(p).ok()?;
            crate::lang::go::host_applies(p.file_name()?.to_str()?, &src).then_some(src)
        })
        .collect()
}

pub fn package_name(m: &Manifest) -> String {
    unit_sources(m)
        .iter()
        .find_map(|s| crate::lang::go::package_name(s))
        .unwrap_or_else(|| "port".into())
}

pub(crate) fn sentinel_errors_for(m: &Manifest) -> Vec<crate::lang::go::SentinelError> {
    crate::lang::go::sentinel_errors(&unit_sources(m))
}

/// Re-declares exported sentinel errors and emits `rustAnythingToErr` so `errors.Is` and `==`
/// match the package's own error values.
fn emit_sentinel_lookup(out: &mut String, sentinels: &[crate::lang::go::SentinelError]) {
    // JSON allows U+FEFF in a string. Go only permits a literal BOM at file start.
    let quote = |text: &str| {
        serde_json::to_string(text)
            .expect("a string always serializes")
            .replace('\u{feff}', r"\uFEFF")
    };
    if sentinels.is_empty() {
        out.push_str("\nfunc rustAnythingToErr(msg string) error {\n\treturn errors.New(msg)\n}\n");
        return;
    }
    out.push('\n');
    for s in sentinels {
        if let Some(target) = &s.alias_of {
            let _ = writeln!(out, "var {} = {target}", s.name);
        } else {
            let text = s.message.as_deref().unwrap_or(&s.name);
            let quoted = quote(text);
            let _ = writeln!(out, "var {} = errors.New({quoted})", s.name);
        }
    }
    out.push_str(
        "\ntype rustAnythingWrappedErr struct {\n\tsentinel error\n\tmsg      string\n}\n\n\
         func (e *rustAnythingWrappedErr) Error() string { return e.msg }\n\
         func (e *rustAnythingWrappedErr) Unwrap() error { return e.sentinel }\n\n\
         type rustAnythingSentinel struct {\n\tname    string\n\ttext    string\n\thasText bool\n\terr     error\n}\n\n\
         var rustAnythingSentinels = []rustAnythingSentinel{\n",
    );
    for s in sentinels {
        let name_q = serde_json::to_string(&s.name).unwrap_or_else(|_| format!("{:?}", s.name));
        let (has_text, text_q) = match &s.message {
            Some(t) => ("true", quote(t)),
            None => ("false", "\"\"".into()),
        };
        let _ = writeln!(
            out,
            "\t{{name: {name_q}, text: {text_q}, hasText: {has_text}, err: {}}},",
            s.name
        );
    }
    out.push_str(
        r#"}

func rustAnythingToErr(msg string) error {
	for _, s := range rustAnythingSentinels {
		if msg == s.name || (s.hasText && msg == s.text) {
			return s.err
		}
	}
	for _, s := range rustAnythingSentinels {
		if prefix := s.name + ": "; strings.HasPrefix(msg, prefix) {
			rest := strings.TrimPrefix(msg, prefix)
			if !s.hasText {
				return &rustAnythingWrappedErr{sentinel: s.err, msg: rest}
			}
			return fmt.Errorf("%w: %s", s.err, rest)
		}
		if s.hasText && s.text != "" {
			if prefix := s.text + ": "; strings.HasPrefix(msg, prefix) {
				return fmt.Errorf("%w: %s", s.err, strings.TrimPrefix(msg, prefix))
			}
			if suffix := ": " + s.text; strings.HasSuffix(msg, suffix) {
				return fmt.Errorf("%s: %w", strings.TrimSuffix(msg, suffix), s.err)
			}
		}
	}
	return errors.New(msg)
}
"#,
    );
}

/// JSON helpers shared by the wrapper and the driver.
pub(crate) const HELPERS_GO: &str = r#"
// Defined floats share the built-in float kind. Look through named slices, arrays,
// string-keyed maps and structs too, without changing []byte's base64 encoding.
func rustAnythingFloatType(t reflect.Type) bool {
	seen := map[reflect.Type]bool{}
	var contains func(reflect.Type) bool
	contains = func(t reflect.Type) bool {
		if seen[t] {
			return false
		}
		seen[t] = true
		switch t.Kind() {
		case reflect.Float32, reflect.Float64:
			return true
		case reflect.Slice, reflect.Array:
			return contains(t.Elem())
		case reflect.Map:
			return t.Key().Kind() == reflect.String && contains(t.Elem())
		case reflect.Struct:
			for i := 0; i < t.NumField(); i++ {
				field := t.Field(i)
				if field.IsExported() && field.Tag.Get("json") != "-" && contains(field.Type) {
					return true
				}
			}
		}
		return false
	}
	return contains(t)
}

func rustAnythingTrimJSON(raw json.RawMessage) json.RawMessage {
	for len(raw) > 0 {
		switch raw[0] {
		case ' ', '\t', '\r', '\n':
			raw = raw[1:]
		default:
			return raw
		}
	}
	return raw
}

// Report whether a value can contain a string-keyed map. Go structs that cross this bridge have
// named exported JSON fields; the signature check rejects hidden, embedded and custom-coded
// fields before this helper is generated.
func rustAnythingMapType(t reflect.Type) bool {
	seen := map[reflect.Type]bool{}
	var contains func(reflect.Type) bool
	contains = func(t reflect.Type) bool {
		if seen[t] {
			return false
		}
		seen[t] = true
		switch t.Kind() {
		case reflect.Slice, reflect.Array:
			return contains(t.Elem())
		case reflect.Map:
			return t.Key().Kind() == reflect.String
		case reflect.Struct:
			for i := 0; i < t.NumField(); i++ {
				field := t.Field(i)
				if field.IsExported() && field.Tag.Get("json") != "-" && contains(field.Type) {
					return true
				}
			}
		}
		return false
	}
	return contains(t)
}

func rustAnythingJSONField(field reflect.StructField) (string, bool) {
	tag := field.Tag.Get("json")
	name, options, _ := strings.Cut(tag, ",")
	omit := false
	for _, option := range strings.Split(options, ",") {
		if option == "omitempty" {
			omit = true
		}
	}
	if !rustAnythingValidJSONTag(name) {
		name = field.Name
	}
	return name, omit
}

// rustAnythingValidJSONTag is encoding/json's tag-name rule.
func rustAnythingValidJSONTag(name string) bool {
	if name == "" {
		return false
	}
	for _, c := range name {
		if strings.ContainsRune("!#$%&()*+-./:;<=>?@[]^_{|}~ ", c) {
			continue
		}
		if !rustAnythingUnicode.IsLetter(c) && !rustAnythingUnicode.IsDigit(c) {
			return false
		}
	}
	return true
}

// rustAnythingJSONEmpty is encoding/json's omitempty rule. In particular, a zero struct is not
// empty, while an empty non-nil map or slice is.
func rustAnythingJSONEmpty(v reflect.Value) bool {
	switch v.Kind() {
	case reflect.Array, reflect.Map, reflect.Slice, reflect.String:
		return v.Len() == 0
	case reflect.Bool:
		return !v.Bool()
	case reflect.Int, reflect.Int8, reflect.Int16, reflect.Int32, reflect.Int64:
		return v.Int() == 0
	case reflect.Uint, reflect.Uint8, reflect.Uint16, reflect.Uint32, reflect.Uint64, reflect.Uintptr:
		return v.Uint() == 0
	case reflect.Float32, reflect.Float64:
		return v.Float() == 0
	case reflect.Interface, reflect.Pointer:
		return v.IsNil()
	}
	return false
}

// rustAnythingDecode decodes JSON into target; floats may be {"$num": "NaN" | "Infinity" | ...}.
func rustAnythingDecode(raw json.RawMessage, target any) error {
	rv := reflect.ValueOf(target).Elem()
	trimmed := rustAnythingTrimJSON(raw)
	if len(trimmed) > 0 && rustAnythingFloatType(rv.Type()) {
		switch rv.Kind() {
		case reflect.Float32, reflect.Float64:
			if trimmed[0] != '{' {
				break
			}
			var marker map[string]string
			if err := json.Unmarshal(trimmed, &marker); err != nil {
				return err
			}
			switch marker["$num"] {
			case "NaN":
				rv.SetFloat(math.NaN())
			case "Infinity":
				rv.SetFloat(math.Inf(1))
			case "-Infinity":
				rv.SetFloat(math.Inf(-1))
			case "-0":
				rv.SetFloat(math.Copysign(0, -1))
			default:
				return errors.New("not a number")
			}
			return nil
		case reflect.Slice:
			if trimmed[0] != '[' {
				break
			}
			var items []json.RawMessage
			if err := json.Unmarshal(trimmed, &items); err != nil {
				return err
			}
			out := reflect.MakeSlice(rv.Type(), len(items), len(items))
			for i, item := range items {
				if err := rustAnythingDecode(item, out.Index(i).Addr().Interface()); err != nil {
					return err
				}
			}
			rv.Set(out)
			return nil
		case reflect.Map:
			if trimmed[0] != '{' {
				break
			}
			var items map[string]json.RawMessage
			if err := json.Unmarshal(trimmed, &items); err != nil {
				return err
			}
			out := reflect.MakeMapWithSize(rv.Type(), len(items))
			for k, item := range items {
				v := reflect.New(rv.Type().Elem())
				if err := rustAnythingDecode(item, v.Interface()); err != nil {
					return err
				}
				out.SetMapIndex(reflect.ValueOf(k).Convert(rv.Type().Key()), v.Elem())
			}
			rv.Set(out)
			return nil
		case reflect.Struct:
			if trimmed[0] != '{' {
				break
			}
			var items map[string]json.RawMessage
			if err := json.Unmarshal(trimmed, &items); err != nil {
				return err
			}
			t := rv.Type()
			claimed := make(map[string]bool, len(items))
			for i := 0; i < t.NumField(); i++ {
				field := t.Field(i)
				if !field.IsExported() || field.Tag.Get("json") == "-" {
					continue
				}
				name, _ := rustAnythingJSONField(field)
				if item, ok := items[name]; ok {
					claimed[name] = true
					if err := rustAnythingDecode(item, rv.Field(i).Addr().Interface()); err != nil {
						return err
					}
				}
			}
			for i := 0; i < t.NumField(); i++ {
				field := t.Field(i)
				if !field.IsExported() || field.Tag.Get("json") == "-" {
					continue
				}
				name, _ := rustAnythingJSONField(field)
				if claimed[name] {
					continue
				}
				for k, item := range items {
					if !claimed[k] && strings.EqualFold(k, name) {
						claimed[k] = true
						if err := rustAnythingDecode(item, rv.Field(i).Addr().Interface()); err != nil {
							return err
						}
						break
					}
				}
			}
			return nil
		}
	}
	// A fixed-size array: encoding/json pads a short list with zero values and drops the items of
	// a long one past the end, so a wrong length would reach the call as a different argument.
	// Only a list of exactly its length decodes, item by item for the markers above.
	if rv.Kind() == reflect.Array {
		var items []json.RawMessage
		if len(trimmed) == 0 || trimmed[0] != '[' {
			return errors.New("a fixed-size array needs a list")
		}
		if err := json.Unmarshal(trimmed, &items); err != nil {
			return err
		}
		if len(items) != rv.Len() {
			return errors.New("a list of the wrong length for a fixed-size array")
		}
		for i, item := range items {
			if err := rustAnythingDecode(item, rv.Index(i).Addr().Interface()); err != nil {
				return err
			}
		}
		return nil
	}
	if len(raw) == 0 {
		raw = json.RawMessage("null")
	}
	return json.Unmarshal(raw, target)
}

// rustAnythingEncode marks the floats JSON cannot carry and turns nil string-keyed maps into
// empty maps, as the binary wire does for Rust's non-optional maps.
func rustAnythingEncode(v any) any {
	return rustAnythingEncodeWithNilMaps(v, true)
}

// rustAnythingEncodeWithNilMaps keeps nil maps as null for recordings, but turns them into empty
// objects on the Rust-bound path, where a Go map has a non-nullable object type.
func rustAnythingEncodeWithNilMaps(v any, emptyNilMaps bool) any {
	rv := reflect.ValueOf(v)
	if !rv.IsValid() || (rv.Kind() != reflect.Array && !rustAnythingFloatType(rv.Type()) &&
		!rustAnythingMapType(rv.Type())) {
		return v
	}
	kind := rv.Kind()
	switch kind {
	case reflect.Array, reflect.Slice:
		if kind == reflect.Slice && rv.IsNil() {
			return v
		}
		items := make([]any, rv.Len())
		for i := range items {
			items[i] = rustAnythingEncodeWithNilMaps(rv.Index(i).Interface(), emptyNilMaps)
		}
		return items
	case reflect.Map:
		if rv.IsNil() {
			if emptyNilMaps {
				return map[string]any{}
			}
			return v
		}
		items := make(map[string]any, rv.Len())
		for iter := rv.MapRange(); iter.Next(); {
			items[iter.Key().String()] = rustAnythingEncodeWithNilMaps(iter.Value().Interface(), emptyNilMaps)
		}
		return items
	case reflect.Struct:
		if !emptyNilMaps {
			return v
		}
		items := map[string]any{}
		t := rv.Type()
		for i := 0; i < t.NumField(); i++ {
			field := t.Field(i)
			tag := field.Tag.Get("json")
			if !field.IsExported() || tag == "-" {
				continue
			}
			name, omit := rustAnythingJSONField(field)
			value := rv.Field(i)
			if omit && rustAnythingJSONEmpty(value) {
				continue
			}
			items[name] = rustAnythingEncodeWithNilMaps(value.Interface(), emptyNilMaps)
		}
		return items
	}
	f := rv.Float()
	switch {
	case math.IsNaN(f):
		return map[string]string{"$num": "NaN"}
	case math.IsInf(f, 1):
		return map[string]string{"$num": "Infinity"}
	case math.IsInf(f, -1):
		return map[string]string{"$num": "-Infinity"}
	case f == 0 && math.Signbit(f):
		return map[string]string{"$num": "-0"}
	}
	return v
}
"#;

/// The wrapper package: the original package's API, each function calling the Rust library.
pub fn wrapper(m: &Manifest, api: &crate::codegen::PortApi) -> String {
    let lib = m.lib_name();
    let sources = unit_sources(m);
    let mut used_types = used_types(m);
    let functions: Vec<String> = m.exports.iter().map(|export| export.name.clone()).collect();
    used_types.extend(crate::lang::go::used_exported_aliases(&sources, &functions));
    let types = crate::lang::go::type_decls(&sources, &used_types);
    let sentinels = crate::lang::go::sentinel_errors(&unit_sources(m));
    let any_effects = api
        .functions
        .iter()
        .any(crate::codegen::PortFn::has_effects);
    let extra_imports = match (sentinels.is_empty(), any_effects) {
        (true, false) => "\t\"strings\"\n",
        (false, false) => "\t\"fmt\"\n\t\"strings\"\n",
        (true, true) => "\t\"os\"\n\t\"strings\"\n",
        (false, true) => "\t\"fmt\"\n\t\"os\"\n\t\"strings\"\n",
    };
    let mut out = format!(
        "// Package {pkg} is the Rust port of `{unit}`, generated by rust-anything: the same API, each\n\
         // function calling the Rust library. Regenerate with `rust-anything refresh`.\n\
         package {pkg}\n\n\
         /*\n#cgo LDFLAGS: -L${{SRCDIR}}/../target/release -l{lib} -Wl,-rpath,${{SRCDIR}}/../target/release\n\
         #include <stdbool.h>\n#include <stdint.h>\n#include <stdlib.h>\n\
         char *rust_anything_call(const char *name, const char *args);\n\
         void rust_anything_free(char *ptr);\n\
         void rust_anything_take(void *held, uint8_t *out);\n{typed_c}*/\nimport \"C\"\n\n\
         import (\n\t\"encoding/binary\"\n\t\"encoding/json\"\n\t\"errors\"\n{extra_imports}\t\"math\"\n\t\"reflect\"\n\t\"runtime\"\n\t\"sync\"\n\trustAnythingUnicode \"unicode\"\n\t\"unsafe\"\n)\n\nvar _ = binary.LittleEndian\nvar _ = runtime.KeepAlive\nvar _ sync.RWMutex\n\n\
         var RustAnythingStdout interface{{ Write([]byte) (int, error) }}\n",
        pkg = package_name(m),
        unit = m.unit,
        typed_c = typed_prototypes(m, api),
    );
    for t in types {
        let _ = write!(out, "\n{t}\n");
    }
    emit_sentinel_lookup(&mut out, &sentinels);
    out.push_str(HELPERS_GO);
    out.push_str(
        r#"
type rustAnythingAnswer struct {
	Ok    json.RawMessage `json:"ok"`
	Error *string         `json:"error"`
	Panic *string         `json:"panic"`
}

func rustAnythingCall(name string, args ...any) (json.RawMessage, error) {
	for i, a := range args {
		args[i] = rustAnythingEncode(a)
	}
	encoded, err := json.Marshal(args)
	if err != nil {
		panic(err)
	}
	cName := C.CString(name)
	defer C.free(unsafe.Pointer(cName))
	cArgs := C.CString(string(encoded))
	defer C.free(unsafe.Pointer(cArgs))
	answer := C.rust_anything_call(cName, cArgs)
	if answer == nil {
		panic("rust-anything: no answer from " + name)
	}
	defer C.rust_anything_free(answer)
	var a rustAnythingAnswer
	if err := json.Unmarshal([]byte(C.GoString(answer)), &a); err != nil {
		panic(err)
	}
	if a.Panic != nil {
		panic("Rust panic: " + *a.Panic)
	}
	if a.Error != nil {
		return nil, rustAnythingToErr(*a.Error)
	}
	return a.Ok, nil
}

func rustAnythingMust(err error) {
	if err != nil {
		panic(err)
	}
}
"#,
    );
    let typed_fns: Vec<&str> = api
        .functions
        .iter()
        .filter(|f| typed(m, f).is_some())
        .map(|f| f.js_name.as_str())
        .collect();
    let wired = wire_fns(m, api);
    if any_effects {
        out.push_str(EFFECTS_HELPERS_GO);
        out.push_str(COPY_BACK_GO);
    }
    if !typed_fns.is_empty() || !wired.is_empty() || !m.batches.is_empty() {
        out.push_str(TYPED_HELPERS_GO);
    }
    if !wired.is_empty() {
        out.push_str(WIRE_HELPERS_GO);
    }
    for f in &m.exports {
        if typed_fns.contains(&f.name.as_str()) {
            out.push_str(&typed_go(f));
            continue;
        }
        if let Some((e, params, result, _)) = wired.iter().find(|(e, ..)| e.name == f.name) {
            out.push_str(&wire_go(e, params, result.as_ref()));
            continue;
        }
        let (results, fallible) = results(f);
        let params = wrapper_params(f);
        let mut all_results = results.clone();
        if fallible {
            all_results.push("error".into());
        }
        let ret = match all_results.len() {
            0 => String::new(),
            1 => format!(" {}", all_results[0]),
            _ => format!(" ({})", all_results.join(", ")),
        };
        let args: Vec<String> = (0..f.params.len()).map(wrapper_arg).collect();
        let call_args = if args.is_empty() {
            String::new()
        } else {
            format!(", {}", args.join(", "))
        };
        let _ = writeln!(
            out,
            "\n// {} is the Rust port of `{}` (`{}:{}`).\nfunc {}({}){ret} {{",
            f.name,
            f.prototype.as_deref().unwrap_or(&f.name),
            f.file,
            f.line,
            f.name,
            params
        );
        let names: Vec<String> = (0..results.len()).map(|i| format!("r{i}")).collect();
        let decls: String = results
            .iter()
            .enumerate()
            .map(|(i, t)| format!("\tvar r{i} {t}\n"))
            .collect();
        let effects = api
            .functions
            .iter()
            .find(|p| p.js_name == f.name)
            .filter(|p| p.has_effects());
        if let Some(port) = effects {
            // The dispatcher answers `{ret, after, error, stdout}`: the changed arguments go back
            // into the caller's slice or map, the text to `os.Stdout`, then the result or error.
            let _ = writeln!(
                out,
                "\tanswer, err := rustAnythingCall(\"{}\"{call_args})\n\trustAnythingMust(err)\n\
                 \tvar fx rustAnythingEffects\n\trustAnythingMust(json.Unmarshal(answer, &fx))",
                f.name
            );
            let mut n = 0;
            for (i, (_, _, mutable)) in port.visible().iter().enumerate() {
                if *mutable {
                    let ty = f.params[i].native_type.as_deref().unwrap_or("any");
                    let _ = writeln!(
                        out,
                        "\tvar after{n} {ty}\n\trustAnythingMust(rustAnythingDecode(fx.After[{n}], &after{n}))\n\
                         \trustAnythingCopyBack({}, after{n})",
                        wrapper_arg(i)
                    );
                    n += 1;
                }
            }
            out.push_str(
                "\tif RustAnythingStdout != nil {\n\t\tRustAnythingStdout.Write([]byte(fx.Stdout))\n\t} else {\n\t\tos.Stdout.WriteString(fx.Stdout)\n\t}\n\tvar raw json.RawMessage = fx.Ret\n\tvar err2 error\n\
                 \tif fx.Error != nil {\n\t\terr2 = rustAnythingToErr(*fx.Error)\n\t}\n\t_ = raw\n",
            );
        }
        let raw = if results.is_empty() { "_" } else { "raw" };
        if effects.is_none() {
            let _ = writeln!(
                out,
                "\t{raw}, err := rustAnythingCall(\"{}\"{call_args})",
                f.name
            );
        }
        let err_var = if effects.is_some() { "err2" } else { "err" };
        if fallible {
            let _ = writeln!(
                out,
                "\tif {err_var} != nil {{\n{decls}\t\treturn {}\n\t}}",
                {
                    let mut r = names.clone();
                    r.push(err_var.into());
                    r.join(", ")
                }
            );
        } else {
            let _ = writeln!(out, "\trustAnythingMust({err_var})");
        }
        out.push_str(&decls);
        match results.len() {
            0 => {}
            1 => out.push_str("\trustAnythingMust(rustAnythingDecode(raw, &r0))\n"),
            n => {
                let _ = writeln!(
                    out,
                    "\tvar parts []json.RawMessage\n\trustAnythingMust(json.Unmarshal(raw, &parts))\n\
                     \tif len(parts) != {n} {{\n\t\tpanic(\"rust-anything: expected {n} results\")\n\t}}"
                );
                for i in 0..n {
                    let _ = writeln!(
                        out,
                        "\trustAnythingMust(rustAnythingDecode(parts[{i}], &r{i}))"
                    );
                }
            }
        }
        let mut r = names;
        if fallible {
            r.push("nil".into());
        }
        if r.is_empty() {
            out.push_str("}\n");
        } else {
            let _ = writeln!(out, "\treturn {}\n}}", r.join(", "));
        }
    }
    // Validated with the Rust side in `ffi_bindings`.
    out.push_str(&crate::codegen_batch_native::go_wrapper(m, api).unwrap_or_default());
    out
}

// ---- typed calls: numbers, booleans and strings cross cgo without JSON ----------------------

/// A Go type that crosses cgo directly: its C type, the port type it must match, the Rust
/// parameter type, and how Go converts it back from C.
pub(crate) struct Typed {
    pub c: &'static str,
    pub port: &'static str,
    pub rust: &'static str,
}

pub(crate) fn typed_type(go: &str) -> Option<Typed> {
    Some(match go.trim() {
        "int" | "int8" | "int16" | "int32" | "int64" | "uint8" | "uint16" | "uint32" | "byte"
        | "rune" => Typed {
            c: "int64_t",
            port: "i64",
            rust: "i64",
        },
        "float64" | "float32" => Typed {
            c: "double",
            port: "f64",
            rust: "f64",
        },
        "bool" => Typed {
            c: "bool",
            port: "bool",
            rust: "bool",
        },
        "string" => Typed {
            c: "string",
            port: "String",
            rust: "String",
        },
        _ => return None,
    })
}

/// Whether a function crosses as a typed cgo call: typed parameters, and no result, one typed
/// result, or one with a trailing `error`; the port kept the matching Rust types.
fn typed<'m>(m: &'m Manifest, f: &crate::codegen::PortFn) -> Option<&'m ExportedFn> {
    // A function that changes arguments or prints answers with more than a result.
    if f.has_effects() {
        return None;
    }
    let e = m.exports.iter().find(|e| e.name == f.js_name)?;
    if e.params.len() != f.params.len() {
        return None;
    }
    for (p, (_, port)) in e.params.iter().zip(&f.params) {
        if typed_type(p.native_type.as_deref()?)?.port != port {
            return None;
        }
    }
    let (results, _) = results(e);
    match results.as_slice() {
        [] => (f.ret == "()").then_some(e),
        [r] => (typed_type(r)?.port == f.ret).then_some(e),
        _ => None,
    }
}

/// C prototypes of the typed functions, for the cgo preamble.
fn typed_prototypes(m: &Manifest, api: &crate::codegen::PortApi) -> String {
    let mut out = String::new();
    for f in &api.functions {
        let Some(e) = typed(m, f) else { continue };
        let mut params: Vec<String> = Vec::new();
        for (index, p) in e.params.iter().enumerate() {
            let name = format!("ra_arg{index}");
            let t = typed_type(p.native_type.as_deref().unwrap_or_default()).expect("typed");
            if t.c == "string" {
                params.push(format!("const uint8_t *{name}_ptr, size_t {name}_len"));
            } else {
                params.push(format!("{} {name}", t.c));
            }
        }
        match results(e).0.first().and_then(|r| typed_type(r)) {
            Some(t) if t.c == "string" => {
                params.push("uint8_t *out, size_t out_cap, size_t *out_len, void **held".into())
            }
            Some(t) => params.push(format!("{} *out", t.c)),
            None => {}
        }
        params.push("char **err".into());
        let _ = writeln!(
            out,
            "int rust_anything_t_{}({});",
            symbol(&f.js_name),
            params.join(", ")
        );
    }
    out.push_str(&crate::codegen_batch_native::go_prototypes(m, api));
    for (e, ..) in wire_fns(m, api) {
        let _ = writeln!(
            out,
            "int rust_anything_w_{}(const uint8_t *in, size_t in_len, uint8_t *out, size_t out_cap, size_t *out_len, void **held, char **err);",
            symbol(&e.name)
        );
    }
    out
}

/// What the Go wrapper does with the answer of a function that changes arguments or prints.
const EFFECTS_HELPERS_GO: &str = r#"
type rustAnythingEffects struct {
	Ret    json.RawMessage   `json:"ret"`
	After  []json.RawMessage `json:"after"`
	Error  *string           `json:"error"`
	Stdout string            `json:"stdout"`
}

"#;

const COPY_BACK_GO: &str = r#"
// rustAnythingCopyBack writes `source` into the caller's own slice or map: the elements a slice
// holds, as the original changes them (a slice cannot change its length for its caller), and a
// map's entries.
func rustAnythingCopyBack(target, source any) {
	t, s := reflect.ValueOf(target), reflect.ValueOf(source)
	switch t.Kind() {
	case reflect.Slice:
		reflect.Copy(t, s)
	case reflect.Map:
		if t.IsNil() {
			return
		}
		for _, k := range t.MapKeys() {
			t.SetMapIndex(k, reflect.Value{})
		}
		for _, k := range s.MapKeys() {
			t.SetMapIndex(k, s.MapIndex(k))
		}
	}
}
"#;

const TYPED_HELPERS_GO: &str = r#"
// rustAnythingStr is a string's bytes for C, without copying; nil for "".
func rustAnythingStr(s string) *C.uint8_t {
	if len(s) == 0 {
		return nil
	}
	return (*C.uint8_t)(unsafe.Pointer(unsafe.StringData(s)))
}

// rustAnythingErr takes the error message the Rust side allocated.
func rustAnythingErr(p *C.char) string {
	msg := C.GoString(p)
	C.rust_anything_free(p)
	return msg
}
"#;

fn wrapper_arg(index: usize) -> String {
    format!("raArg{index}")
}

fn wrapper_params(export: &ExportedFn) -> String {
    export
        .params
        .iter()
        .enumerate()
        .map(|(index, param)| {
            format!(
                "{} {}",
                wrapper_arg(index),
                param.native_type.as_deref().unwrap_or("any")
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// The Go wrapper function of a typed export: one cgo call, retried once with a bigger buffer
/// when a string result does not fit.
fn typed_go(e: &ExportedFn) -> String {
    let (results, fallible) = results(e);
    let result = results.first().cloned();
    let params = wrapper_params(e);
    let mut sig_results: Vec<String> = result.iter().cloned().collect();
    if fallible {
        sig_results.push("error".into());
    }
    let ret = match sig_results.len() {
        0 => String::new(),
        1 => format!(" {}", sig_results[0]),
        _ => format!(" ({})", sig_results.join(", ")),
    };
    let mut args: Vec<String> = Vec::new();
    for (index, p) in e.params.iter().enumerate() {
        let name = wrapper_arg(index);
        let t = typed_type(p.native_type.as_deref().unwrap_or_default()).expect("typed");
        match t.c {
            "string" => {
                args.push(format!("rustAnythingStr({name})"));
                args.push(format!("C.size_t(len({name}))"));
            }
            "int64_t" => args.push(format!("C.int64_t({name})")),
            "double" => args.push(format!("C.double({name})")),
            _ => args.push(format!("C.bool({name})")),
        }
    }
    let rt = result.as_deref().and_then(typed_type);
    let mut body = String::new();
    let zero = match (&result, rt.as_ref().map(|t| t.c)) {
        (_, Some("string")) => "\"\"".to_string(),
        (_, Some("bool")) => "false".to_string(),
        (Some(_), _) => "0".to_string(),
        _ => String::new(),
    };
    let fail = |body: &mut String| {
        if fallible {
            let ret = if zero.is_empty() {
                "rustAnythingToErr(rustAnythingErr(errp))".to_string()
            } else {
                format!("{zero}, rustAnythingToErr(rustAnythingErr(errp))")
            };
            let _ = writeln!(body, "\tif status == 1 {{\n\t\treturn {ret}\n\t}}");
        } else {
            let _ = writeln!(
                body,
                "\tif status == 1 {{\n\t\tpanic(rustAnythingErr(errp))\n\t}}"
            );
        }
    };
    body.push_str("\tvar errp *C.char\n");
    let ok_tail = if fallible { ", nil" } else { "" };
    match rt.as_ref().map(|t| t.c) {
        Some("string") => {
            let call = |buf: &str| {
                let mut a = args.clone();
                a.push(format!("(*C.uint8_t)(unsafe.Pointer(&{buf}[0]))"));
                a.push(format!("C.size_t(len({buf}))"));
                a.push("&n".into());
                a.push("&held".into());
                a.push("&errp".into());
                format!("C.rust_anything_t_{}({})", symbol(&e.name), a.join(", "))
            };
            let _ = writeln!(
                body,
                "\tvar stack [256]byte\n\tbuf := stack[:]\n\tvar n C.size_t\n\tvar held unsafe.Pointer\n\tstatus := {}",
                call("buf")
            );
            body.push_str(
                "\tif status == 2 {\n\t\tbuf = make([]byte, int(n))\n\t\tC.rust_anything_take(held, (*C.uint8_t)(unsafe.Pointer(&buf[0])))\n\t\tstatus = 0\n\t}\n",
            );
            fail(&mut body);
            let _ = writeln!(body, "\treturn string(buf[:n]){ok_tail}");
        }
        Some(c) => {
            let ty = match c {
                "int64_t" => "C.int64_t",
                "double" => "C.double",
                _ => "C.bool",
            };
            let mut a = args.clone();
            a.push("&out".into());
            a.push("&errp".into());
            let _ = writeln!(
                body,
                "\tvar out {ty}\n\tstatus := C.rust_anything_t_{}({})",
                symbol(&e.name),
                a.join(", ")
            );
            fail(&mut body);
            let _ = writeln!(
                body,
                "\treturn {}(out){ok_tail}",
                result.as_deref().unwrap_or_default()
            );
        }
        None => {
            let mut a = args.clone();
            a.push("&errp".into());
            let _ = writeln!(
                body,
                "\tstatus := C.rust_anything_t_{}({})",
                symbol(&e.name),
                a.join(", ")
            );
            fail(&mut body);
            if fallible {
                body.push_str("\treturn nil\n");
            }
        }
    }
    format!(
        "\n// {} is the Rust port of `{}` (`{}:{}`): a typed call, no JSON.\nfunc {}({}){ret} {{\n{body}}}\n",
        e.name,
        e.prototype.as_deref().unwrap_or(&e.name),
        e.file,
        e.line,
        e.name,
        params
    )
}

/// A Go name as part of a C symbol. Go takes any letter (`É`), while `no_mangle` refuses a name
/// that is not ASCII (E0754) and the linker's export list cannot hold one, so such a name is
/// spelled with code points (`u_u00c9_`). Only the generated files use the symbol.
///
/// Two names never share a symbol: an exported ASCII name starts with a capital, never with `u_`,
/// and `_` is spelled out as well, so every `_` after the prefix ends a code point.
fn symbol(name: &str) -> std::borrow::Cow<'_, str> {
    if name.is_ascii() {
        return name.into();
    }
    let mut out = String::from("u_");
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else {
            let _ = write!(out, "u{:04x}_", u32::from(c));
        }
    }
    out.into()
}

/// The typed `extern "C"` functions for `lib.rs`. Status: 0 ok, 1 error (message in `err`,
/// freed with `rust_anything_free`), 2 the string result needs `*out_len` bytes.
pub fn typed_rs(m: &Manifest, api: &crate::codegen::PortApi) -> String {
    let mut out = String::from(
        r#"
/// The port's result, or its error message; a panic becomes an error.
#[allow(dead_code)]
fn run<T>(f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|panic| {
        let text = panic
            .downcast_ref::<&str>()
            .map(ToString::to_string)
            .or_else(|| panic.downcast_ref::<String>().cloned())
            .unwrap_or_default();
        Err(format!("Rust panic: {text}"))
    })
}

/// A Go string argument.
///
/// # Safety
///
/// `ptr` points at `len` readable bytes, or `len` is 0.
#[allow(dead_code)]
// SAFETY: unsafe to call; callers uphold the contract above.
unsafe fn go_str(ptr: *const u8, len: usize) -> String {
    if len == 0 {
        return String::new();
    }
    // SAFETY: the caller passes a Go string's bytes and its length (see above).
    String::from_utf8_lossy(unsafe { std::slice::from_raw_parts(ptr, len) }).into_owned()
}

/// Reports an error through `err`.
///
/// # Safety
///
/// `err` is a valid pointer to write to.
#[allow(dead_code)]
// SAFETY: unsafe to call; callers uphold the contract above.
unsafe fn fail(err: *mut *mut c_char, message: String) -> i32 {
    let message = CString::new(message.replace('\0', " ")).unwrap_or_default();
    // SAFETY: `err` is a valid out-pointer (see above).
    unsafe { *err = message.into_raw() };
    1
}

/// Copies `bytes` into Go's buffer, or keeps them for `rust_anything_take` and answers 2.
///
/// # Safety
///
/// `out` has `out_cap` writable bytes; `out_len` and `held` are valid to write.
#[allow(dead_code)]
// SAFETY: unsafe to call; callers uphold the contract above.
unsafe fn give(bytes: Vec<u8>, out: *mut u8, out_cap: usize, out_len: *mut usize, held: *mut *mut std::ffi::c_void) -> i32 {
    // SAFETY: valid pointers (see above).
    unsafe {
        *out_len = bytes.len();
        if bytes.len() > out_cap {
            *held = Box::into_raw(Box::new(bytes)).cast();
            return 2;
        }
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), out, bytes.len());
    }
    0
}

/// Copies the bytes a call kept with status 2 into Go's buffer, and frees them.
///
/// # Safety
///
/// `held` is what that call wrote, taken once; `out` has room for the bytes.
#[cfg_attr(not(feature = "bridge-exports"), allow(dead_code))]
#[cfg(feature = "bridge-exports")]
// SAFETY: exported unmangled under a name only rust-anything defines.
#[unsafe(no_mangle)]
// SAFETY: callers uphold the contract under `# Safety`.
pub unsafe extern "C" fn rust_anything_take(held: *mut std::ffi::c_void, out: *mut u8) {
    // SAFETY: `held` came from `give` (see above).
    let bytes = unsafe { Box::from_raw(held.cast::<Vec<u8>>()) };
    // SAFETY: `out` has room for the bytes (see above).
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), out, bytes.len()) };
}
"#,
    );
    for f in &api.functions {
        let Some(e) = typed(m, f) else { continue };
        let mut params = Vec::new();
        let mut convert = String::new();
        let mut args = Vec::new();
        for (index, p) in e.params.iter().enumerate() {
            let name = format!("ra_arg{index}");
            let t = typed_type(p.native_type.as_deref().unwrap_or_default()).expect("typed");
            if t.c == "string" {
                params.push(format!("{name}_ptr: *const u8, {name}_len: usize"));
                let _ = writeln!(
                    convert,
                    "    // SAFETY: Go passes the string's bytes and length.\n    let {name} = unsafe {{ go_str({name}_ptr, {name}_len) }};"
                );
            } else {
                params.push(format!("{name}: {}", t.rust));
            }
            args.push(name);
        }
        let rt = results(e).0.first().and_then(|r| typed_type(r));
        match rt.as_ref().map(|t| t.c) {
            Some("string") => {
                params.push("out: *mut u8, out_cap: usize, out_len: *mut usize, held: *mut *mut std::ffi::c_void".into())
            }
            Some(_) => params.push(format!(
                "out: *mut {}",
                rt.as_ref().map_or("i64", |t| t.rust)
            )),
            None => {}
        }
        params.push("err: *mut *mut c_char".into());
        let call = format!("port::{}({})", f.rust_name, args.join(", "));
        let run_call = if args.is_empty() && f.fallible {
            format!("run(port::{})", f.rust_name)
        } else if f.fallible {
            format!("run(|| {call})")
        } else {
            format!("run(|| Ok({call}))")
        };
        let ok = match rt.as_ref().map(|t| t.c) {
            Some("string") => "{\n            \
                // SAFETY: Go passes a buffer of `out_cap` bytes and valid `out_len` and `held`.\n            \
                unsafe { give(value.into_bytes(), out, out_cap, out_len, held) }\n        }".to_string(),
            Some(_) => "{\n            // SAFETY: Go passes a valid `out`.\n            unsafe { *out = value };\n            0\n        }".to_string(),
            None => "{\n            let () = value;\n            0\n        }".to_string(),
        };
        let _ = writeln!(
            out,
            "\n/// `{proto}`: a typed call.\n///\n/// # Safety\n///\n/// Called by the generated Go wrapper with valid pointers.\n\
             #[cfg_attr(not(feature = \"bridge-exports\"), allow(dead_code))]\n#[cfg(feature = \"bridge-exports\")]\n// SAFETY: exported unmangled under a name only rust-anything defines.\n#[unsafe(no_mangle)]\n\
             // SAFETY: callers uphold the contract under `# Safety`.\n\
             pub unsafe extern \"C\" fn rust_anything_t_{name}({params}) -> i32 {{\n{convert}    \
             match {run_call} {{\n        Ok(value) => {ok}\n        \
             // SAFETY: Go passes a valid `err`.\n        Err(message) => unsafe {{ fail(err, message) }},\n    }}\n}}",
            proto = e.prototype.as_deref().unwrap_or(&e.name),
            name = symbol(&f.js_name),
            params = params.join(", "),
        );
    }
    out
}

// ---- the binary wire: lists, maps, structs and several results, without JSON ----------------

use crate::wire::Ty;

/// The wire type of a Go type; `None` for types the wire does not carry.
fn go_ty(
    go: &str,
    sources: &[String],
    defined_string_keys: &OnceCell<HashSet<String>>,
    depth: usize,
    field: bool,
) -> Option<Ty> {
    let go = go.trim();
    if depth > 8 {
        return None;
    }
    if let Some(t) = typed_type(go) {
        return Some(match t.c {
            "int64_t" => Ty::I64(go.into()),
            "double" => Ty::F64(go.into()),
            "bool" => Ty::Bool,
            _ => Ty::Str,
        });
    }
    if let Some(item) = go.strip_prefix("[]") {
        return Some(Ty::List {
            item: Box::new(go_ty(item, sources, defined_string_keys, depth + 1, field)?),
            native: go.into(),
            array: false,
        });
    }
    if let Some((key, value)) = crate::lang::go::map_parts(go)
        && go
            .strip_prefix("map[")
            .and_then(|rest| rest.strip_prefix(key))
            .is_some_and(|rest| rest.starts_with(']'))
        && (key == "string"
            || field
                && defined_string_keys
                    .get_or_init(|| wire_defined_string_keys(sources))
                    .contains(key))
    {
        return Some(Ty::Map {
            value: Box::new(go_ty(
                value,
                sources,
                defined_string_keys,
                depth + 1,
                field,
            )?),
            native: go.into(),
        });
    }
    if go.starts_with(char::is_uppercase) && !go.contains(['.', '[', '*']) {
        let fields = crate::lang::go::struct_fields(sources, go)?;
        let fields = fields
            .into_iter()
            .map(|(f, t, key)| {
                Some((
                    f,
                    key,
                    go_ty(&t, sources, defined_string_keys, depth + 1, true)?,
                ))
            })
            .collect::<Option<Vec<_>>>()?;
        return Some(Ty::Struct {
            name: go.into(),
            fields,
        });
    }
    None
}

/// The parameter and result wire types of an export, when the wire carries all of them.
/// A wire export: the export, its parameter and result wire types, and its Rust code.
type WireFn<'m> = (&'m ExportedFn, Vec<(String, Ty)>, Option<Ty>, String);

/// Wire types of an export's parameters, and of its result.
type WireSig = (Vec<(String, Ty)>, Option<Ty>);

fn wire_sig(
    e: &ExportedFn,
    sources: &[String],
    defined_string_keys: &OnceCell<HashSet<String>>,
) -> Option<WireSig> {
    let params = e
        .params
        .iter()
        .map(|p| {
            Some((
                p.name.clone(),
                go_ty(
                    p.native_type.as_deref()?,
                    sources,
                    defined_string_keys,
                    0,
                    false,
                )?,
            ))
        })
        .collect::<Option<Vec<_>>>()?;
    let (results, _) = results(e);
    let result = match results.len() {
        0 => None,
        1 => Some(go_ty(&results[0], sources, defined_string_keys, 0, false)?),
        _ => Some(Ty::Tuple(
            results
                .iter()
                .map(|r| go_ty(r, sources, defined_string_keys, 0, false))
                .collect::<Option<Vec<_>>>()?,
        )),
    };
    Some((params, result))
}

/// Go statements appending `expr` of type `t` to the byte slice `b`.
fn go_enc(expr: &str, t: &Ty, depth: usize) -> String {
    let v = format!("v{depth}");
    match t {
        Ty::I64(_) => format!("cwb = cwI64(cwb, int64({expr}))\n"),
        Ty::F64(_) => format!("cwb = cwF64(cwb, float64({expr}))\n"),
        Ty::Bool => format!("cwb = cwBool(cwb, {expr})\n"),
        Ty::Str => format!("cwb = cwStr(cwb, {expr})\n"),
        Ty::List { item, .. } => format!(
            "if {expr} == nil {{\ncwb = append(cwb, 0)\n}} else {{\ncwb = append(cwb, 1)\ncwb = cwU32(cwb, len({expr}))\nfor _, {v} := range {expr} {{\n{}}}\n}}\n",
            go_enc(&v, item, depth + 1)
        ),
        Ty::Map { value, native } => {
            let key = crate::lang::go::map_parts(native).map_or("string", |(key, _)| key);
            let key = match key {
                "string" => format!("k{depth}"),
                _ => format!("string(k{depth})"),
            };
            format!(
                "if {expr} == nil {{\ncwb = append(cwb, 0)\n}} else {{\ncwb = append(cwb, 1)\ncwb = cwU32(cwb, len({expr}))\nfor k{depth}, {v} := range {expr} {{\ncwb = cwStr(cwb, {key})\n{}}}\n}}\n",
                go_enc(&v, value, depth + 1)
            )
        }
        Ty::Struct { fields, .. } => {
            let mut out = String::from("cwb = append(cwb, 1)\n");
            for (field, _, ft) in fields {
                out.push_str(&go_enc(&format!("{expr}.{field}"), ft, depth + 1));
            }
            out
        }
        Ty::Opt { inner, .. } => go_enc(expr, inner, depth),
        // Tuples are handled by the caller; JS-only types never come from Go.
        _ => String::new(),
    }
}

/// Go statements decoding a value of type `t` from reader `r` into `target`.
fn go_dec(target: &str, t: &Ty, depth: usize) -> String {
    match t {
        Ty::I64(native) => format!("{target} = {native}(cwr.i64())\n"),
        Ty::F64(native) => format!("{target} = {native}(cwr.f64())\n"),
        Ty::Bool => format!("{target} = cwr.bool()\n"),
        Ty::Str => format!("{target} = cwr.str()\n"),
        Ty::List { item, native, .. } => format!(
            "if cwr.u8() == 1 {{\nn{depth} := cwr.u32()\n{target} = make({native}, n{depth})\nfor i{depth} := range {target} {{\n{}}}\n}}\n",
            go_dec(&format!("{target}[i{depth}]"), item, depth + 1)
        ),
        Ty::Map { value, native } => {
            let (key, item) = crate::lang::go::map_parts(native).unwrap_or(("string", "any"));
            let key = match key {
                "string" => format!("k{depth}"),
                _ => format!("{key}(k{depth})"),
            };
            format!(
                "if cwr.u8() == 1 {{\nn{depth} := cwr.u32()\n{target} = make({native}, n{depth})\nfor j{depth} := 0; j{depth} < n{depth}; j{depth}++ {{\nk{depth} := cwr.str()\nvar v{depth} {item}\n{}{target}[{key}] = v{depth}\n}}\n}}\n",
                go_dec(&format!("v{depth}"), value, depth + 1)
            )
        }
        Ty::Struct { fields, .. } => {
            let mut out = String::from("if cwr.u8() == 1 {\n");
            for (field, _, ft) in fields {
                out.push_str(&go_dec(&format!("{target}.{field}"), ft, depth + 1));
            }
            out.push_str("}\n");
            out
        }
        Ty::Opt { inner, .. } => go_dec(target, inner, depth),
        // Tuples are handled by the caller; JS-only types never come from Go.
        _ => String::new(),
    }
}

const WIRE_HELPERS_GO: &str = r#"
// The binary wire: little endian; strings, slices, maps and structs start with 0 for nil.
func cwU32(b []byte, n int) []byte { return binary.LittleEndian.AppendUint32(b, uint32(n)) }
func cwI64(b []byte, v int64) []byte { return binary.LittleEndian.AppendUint64(b, uint64(v)) }
func cwF64(b []byte, v float64) []byte {
	return binary.LittleEndian.AppendUint64(b, math.Float64bits(v))
}
func cwBool(b []byte, v bool) []byte {
	if v {
		return append(b, 1)
	}
	return append(b, 0)
}
func cwStr(b []byte, s string) []byte {
	b = append(b, 1)
	b = cwU32(b, len(s))
	return append(b, s...)
}

type cwReader struct {
	b []byte
	i int
}

func (r *cwReader) u8() byte {
	v := r.b[r.i]
	r.i++
	return v
}
func (r *cwReader) u32() int {
	v := binary.LittleEndian.Uint32(r.b[r.i:])
	r.i += 4
	return int(v)
}
func (r *cwReader) i64() int64 {
	v := binary.LittleEndian.Uint64(r.b[r.i:])
	r.i += 8
	return int64(v)
}
func (r *cwReader) f64() float64 { return math.Float64frombits(uint64(r.i64())) }
func (r *cwReader) bool() bool   { return r.u8() != 0 }
func (r *cwReader) str() string {
	if r.u8() == 0 {
		return ""
	}
	n := r.u32()
	s := string(r.b[r.i : r.i+n])
	r.i += n
	return s
}

func cwPtr(b []byte) *C.uint8_t {
	if len(b) == 0 {
		return nil
	}
	return (*C.uint8_t)(unsafe.Pointer(&b[0]))
}
"#;

/// The Go wrapper function of a wire export: encode the arguments, one cgo call, decode.
fn wire_go(e: &ExportedFn, params: &[(String, Ty)], result: Option<&Ty>) -> String {
    let (results, fallible) = results(e);
    let sig_params = wrapper_params(e);
    let mut sig_results = results.clone();
    if fallible {
        sig_results.push("error".into());
    }
    let ret = match sig_results.len() {
        0 => String::new(),
        1 => format!(" {}", sig_results[0]),
        _ => format!(" ({})", sig_results.join(", ")),
    };
    let mut body = String::from("\tcwb := make([]byte, 0, 128)\n");
    for (index, (_, t)) in params.iter().enumerate() {
        body.push_str(&go_enc(&wrapper_arg(index), t, 0));
    }
    let names: Vec<String> = (0..results.len()).map(|i| format!("r{i}")).collect();
    for (i, r) in results.iter().enumerate() {
        let _ = writeln!(body, "\tvar r{i} {r}");
    }
    let call = |buf: &str| {
        format!(
            "C.rust_anything_w_{}(cwPtr(cwb), C.size_t(len(cwb)), (*C.uint8_t)(unsafe.Pointer(&{buf}[0])), C.size_t(len({buf})), &n, &held, &errp)",
            symbol(&e.name)
        )
    };
    let _ = writeln!(
        body,
        "\tvar cwStack [512]byte\n\tcwOut := cwStack[:]\n\tvar n C.size_t\n\tvar errp *C.char\n\tvar held unsafe.Pointer\n\tstatus := {}\n\
         \tif status == 2 {{\n\t\tcwOut = make([]byte, int(n))\n\t\tC.rust_anything_take(held, (*C.uint8_t)(unsafe.Pointer(&cwOut[0])))\n\t\tstatus = 0\n\t}}",
        call("cwOut"),
    );
    let mut fail_ret: Vec<String> = names.clone();
    if fallible {
        fail_ret.push("rustAnythingToErr(rustAnythingErr(errp))".into());
        let _ = writeln!(
            body,
            "\tif status == 1 {{\n\t\treturn {}\n\t}}",
            fail_ret.join(", ")
        );
    } else {
        body.push_str("\tif status == 1 {\n\t\tpanic(rustAnythingErr(errp))\n\t}\n");
    }
    if !results.is_empty() {
        body.push_str("\tcwr := &cwReader{b: cwOut[:n]}\n");
        match result {
            Some(Ty::Tuple(items)) => {
                for (i, t) in items.iter().enumerate() {
                    body.push_str(&go_dec(&format!("r{i}"), t, 0));
                }
            }
            Some(t) => body.push_str(&go_dec("r0", t, 0)),
            None => {}
        }
    }
    let mut ok = names;
    if fallible {
        ok.push("nil".into());
    }
    if !ok.is_empty() {
        let _ = writeln!(body, "\treturn {}", ok.join(", "));
    }
    format!(
        "\n// {} is the Rust port of `{}` (`{}:{}`): binary wire, no JSON.\nfunc {}({}){ret} {{\n{body}}}\n",
        e.name,
        e.prototype.as_deref().unwrap_or(&e.name),
        e.file,
        e.line,
        e.name,
        sig_params
    )
}

/// The exports that cross the binary wire (not typed, but every type fits the wire and the port).
fn wire_fns<'m>(m: &'m Manifest, api: &crate::codegen::PortApi) -> Vec<WireFn<'m>> {
    let sources = unit_sources(m);
    let defined_string_keys = OnceCell::new();
    let mut out = Vec::new();
    for f in &api.functions {
        if typed(m, f).is_some() || f.has_effects() {
            continue;
        }
        let Some(e) = m.exports.iter().find(|e| e.name == f.js_name) else {
            continue;
        };
        let Some((params, result)) = wire_sig(e, &sources, &defined_string_keys) else {
            continue;
        };
        if params.len() != f.params.len() {
            continue;
        }
        if let Some(code) = wire_rs_fn(f, e, &params, result.as_ref()) {
            out.push((e, params, result, code));
        }
    }
    out
}

#[cfg(test)]
thread_local! {
    static WIRE_DEFINED_STRING_KEYS_CALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn wire_defined_string_keys(sources: &[String]) -> HashSet<String> {
    #[cfg(test)]
    WIRE_DEFINED_STRING_KEYS_CALLS.with(|calls| calls.set(calls.get() + 1));
    crate::lang::go::defined_string_keys(sources)
}

#[cfg(test)]
fn take_wire_defined_string_keys_calls() -> usize {
    WIRE_DEFINED_STRING_KEYS_CALLS.with(|calls| {
        let count = calls.get();
        calls.set(0);
        count
    })
}

/// The Rust `extern "C"` function of a wire export, with its schema statics.
fn wire_rs_fn(
    f: &crate::codegen::PortFn,
    e: &ExportedFn,
    params: &[(String, Ty)],
    result: Option<&Ty>,
) -> Option<String> {
    let mut statics = String::new();
    // Use the port's unique snake_case name: uppercasing the Go name directly would make
    // exports that differ only by case (`Foo` and `FOo`) share one schema static.
    let prefix = format!("S_{}", f.rust_name.trim_start_matches("r#").to_uppercase());
    let bindings: Vec<_> = f
        .params
        .iter()
        .enumerate()
        .map(|(index, (_, ty))| (format!("ra_arg{index}"), ty.clone()))
        .collect();
    let reads = crate::wire::rust_read_args_with_static_attributes(
        params,
        &bindings,
        &prefix,
        "#[cfg_attr(not(feature = \"bridge-exports\"), allow(dead_code))]\n",
        &mut statics,
    )?;
    let args: Vec<&str> = bindings.iter().map(|(n, _)| n.as_str()).collect();
    let call = format!("port::{}({})", f.rust_name, args.join(", "));
    let call = if f.fallible { format!("{call}?") } else { call };
    let write = match result {
        None => {
            if f.ret != "()" {
                return None;
            }
            format!("        let () = {call};\n")
        }
        Some(t) => {
            let schema = format!("{prefix}_OUT");
            let w = crate::wire::rust_write(t, &f.ret, "out", &schema, 0)?;
            if w.contains(&schema) {
                let _ = writeln!(
                    statics,
                    "#[cfg_attr(not(feature = \"bridge-exports\"), allow(dead_code))]\nstatic {schema}: wire::Schema = {};",
                    crate::wire::schema_expr(t)
                );
            }
            format!("        let out = &{call};\n        {w}\n")
        }
    };
    // A wrapper with no parameters decodes nothing: no reader. Building the input slice from
    // the ABI's pointer and length relies on the caller's pointer contract; it does not validate it.
    let no_params = params.is_empty();
    let input_name = if no_params { "_input" } else { "input" };
    let reader = if no_params {
        String::new()
    } else {
        "        let r = &mut wire::Reader::new(input);\n".to_string()
    };
    Some(format!(
        "\n{statics}\n/// `{proto}`: binary wire.\n///\n/// # Safety\n///\n/// Called by the generated Go wrapper with valid pointers.\n\
         #[cfg_attr(not(feature = \"bridge-exports\"), allow(dead_code))]\n#[cfg(feature = \"bridge-exports\")]\n// SAFETY: exported unmangled under a name only rust-anything defines.\n#[unsafe(no_mangle)]\n\
         // SAFETY: callers uphold the contract under `# Safety`.\n\
         pub unsafe extern \"C\" fn rust_anything_w_{name}(in_ptr: *const u8, in_len: usize, out: *mut u8, out_cap: usize, out_len: *mut usize, held: *mut *mut std::ffi::c_void, err: *mut *mut c_char) -> i32 {{\n    \
         let {input_name}: &[u8] = if in_len == 0 {{\n        &[]\n    }} else {{\n        \
         // SAFETY: Go passes its buffer and length.\n        unsafe {{ std::slice::from_raw_parts(in_ptr, in_len) }}\n    }};\n    \
         let result = run(|| {{\n{reader}{reads}        let w = &mut wire::Writer::default();\n{write}        \
         Ok(std::mem::take(&mut w.0))\n    }});\n    \
         match result {{\n        \
         // SAFETY: Go passes a buffer of `out_cap` bytes and valid `out_len` and `held`.\n        Ok(bytes) => unsafe {{ give(bytes, out, out_cap, out_len, held) }},\n        \
         // SAFETY: Go passes a valid `err`.\n        Err(message) => unsafe {{ fail(err, message) }},\n    }}\n}}",
        proto = e.prototype.as_deref().unwrap_or(&e.name),
        name = symbol(&f.js_name),
    ))
}

/// Rust code of every wire export, for `lib.rs`.
pub fn wire_rs(m: &Manifest, api: &crate::codegen::PortApi) -> String {
    wire_fns(m, api)
        .into_iter()
        .map(|(_, _, _, code)| code)
        .collect()
}

/// Replay uses only names from the wrapper. The recording itself says when the
/// original returned a computed sentinel directly, so replay never infers that
/// permission from a placeholder string or from the formatting of generated Go.
pub(crate) fn wrapper_driver(m: &Manifest, import_path: &str, wrapper: &Path) -> String {
    let mut generated = m.clone();
    generated.root = wrapper.to_owned();
    generated.unit = ".".into();
    driver(&generated, import_path)
}

/// A `main` package that calls `import_path`'s functions by name: record, diff and bench.
pub fn driver(m: &Manifest, import_path: &str) -> String {
    let sentinels = sentinel_errors_for(m);
    let mut cases = String::new();
    let mut prepares = String::new();
    let mut diff_types = String::from(
        "func rustAnythingNormalizeDiffCase(name string, values map[string]any) {\n\tswitch name {\n",
    );
    for f in &m.exports {
        let (results, fallible) = results(f);
        let _ = writeln!(diff_types, "\tcase {}:", crate::codegen::quoted(&f.name));
        if results.len() == 1 {
            let ty = qualify(&results[0]);
            let _ = writeln!(
                diff_types,
                "\t\tif value, ok := values[\"ok\"]; ok {{\n\t\t\tdeclared := reflect.TypeOf((*{ty})(nil)).Elem()\n\t\t\tif rustAnythingTypeHasStringMap(declared) {{ values[\"ok\"] = rustAnythingNormalizeMapNulls(value, declared) }}\n\t\t}}"
            );
        } else if !results.is_empty() {
            let types = results
                .iter()
                .map(|result| {
                    let ty = qualify(result);
                    format!("reflect.TypeOf((*{ty})(nil)).Elem()")
                })
                .collect::<Vec<_>>()
                .join(", ");
            let _ = writeln!(
                diff_types,
                "\t\tif value, ok := values[\"ok\"]; ok {{\n\t\t\tdeclared := []reflect.Type{{{types}}}\n\t\t\tif rustAnythingTypesHaveStringMap(declared...) {{ values[\"ok\"] = rustAnythingNormalizeMapNullList(value, declared...) }}\n\t\t}}"
            );
        }
        if !f.params.is_empty() {
            let types = f
                .params
                .iter()
                .map(|param| {
                    let ty = qualify(param.native_type.as_deref().unwrap_or("any"));
                    format!("reflect.TypeOf((*{ty})(nil)).Elem()")
                })
                .collect::<Vec<_>>()
                .join(", ");
            let _ = writeln!(
                diff_types,
                "\t\tif value, ok := values[\"args_after\"]; ok {{\n\t\t\tdeclared := []reflect.Type{{{types}}}\n\t\t\tif rustAnythingTypesHaveStringMap(declared...) {{ values[\"args_after\"] = rustAnythingNormalizeMapNullList(value, declared...) }}\n\t\t}}"
            );
        }
        let _ = writeln!(cases, "\tcase {}:", crate::codegen::quoted(&f.name));
        let mut args = Vec::new();
        for (i, p) in f.params.iter().enumerate() {
            let t = qualify(p.native_type.as_deref().unwrap_or("any"));
            let _ = writeln!(
                cases,
                "\t\tvar a{i} {t}\n\t\tif rustAnythingDecode(argAt(args, {i}), &a{i}) != nil {{\n\t\t\treturn invalid\n\t\t}}"
            );
            args.push(format!("a{i}"));
        }
        let _ = writeln!(prepares, "\tcase {}:", crate::codegen::quoted(&f.name));
        for (i, p) in f.params.iter().enumerate() {
            let t = qualify(p.native_type.as_deref().unwrap_or("any"));
            let _ = writeln!(
                prepares,
                "\t\tvar a{i} {t}\n\t\tif rustAnythingDecode(argAt(args, {i}), &a{i}) != nil {{\n\t\t\treturn nil\n\t\t}}"
            );
        }
        let _ = writeln!(
            prepares,
            "\t\treturn func() {{ pkg.{}({}) }}",
            f.name,
            args.join(", ")
        );
        let mut lhs: Vec<String> = (0..results.len()).map(|i| format!("r{i}")).collect();
        if fallible {
            lhs.push("err".into());
        }
        let call = format!("pkg.{}({})", f.name, args.join(", "));
        // Keep the decoded arguments in scope for the deferred snapshot, including after a panic.
        let _ = writeln!(
            cases,
            "\t\tstate := []any{{{}}}\n\t\tbefore = driverState(state)\n\t\tstartCapture()\n\t\tcapturedArgs = state",
            args.join(", ")
        );
        if lhs.is_empty() {
            let _ = writeln!(cases, "\t\t{call}");
        } else {
            let _ = writeln!(cases, "\t\t{} := {call}", lhs.join(", "));
        }
        let _ = writeln!(
            cases,
            "\t\tcapturedArgs = nil\n\t\tfx, now := driverEffects(before, state, endCapture())"
        );
        if fallible {
            cases.push_str(
                "\t\tif err != nil {\n\t\t\tres := map[string]any{\"error\": err.Error(), \"fx\": fx, \"now\": now}\n\t\t\tif s, placeholder := rustAnythingSentinelName(err); s != \"\" {\n\t\t\t\tres[\"sentinel\"] = s\n\t\t\t\tif placeholder { res[\"sentinel_placeholder\"] = true }\n\t\t\t}\n\t\t\treturn res\n\t\t}\n",
            );
        }
        let ok = match results.len() {
            0 => "nil".to_string(),
            1 => "driverEncode(r0)".to_string(),
            n => format!(
                "[]any{{{}}}",
                (0..n)
                    .map(|i| format!("driverEncode(r{i})"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        };
        let _ = writeln!(
            cases,
            "\t\treturn map[string]any{{\"ok\": {ok}, \"fx\": fx, \"now\": now}}"
        );
    }
    diff_types.push_str("\t}\n}\n");
    let mut sentinel_fn =
        String::from("func rustAnythingSentinelName(err error) (string, bool) {\n");
    if !sentinels.is_empty() {
        sentinel_fn.push_str("\tfor e := err; e != nil; e = errors.Unwrap(e) {\n\t\tif !reflect.ValueOf(e).Comparable() { continue }\n");
        for s in &sentinels {
            let name_q = serde_json::to_string(&s.name).unwrap_or_else(|_| format!("{:?}", s.name));
            let _ = writeln!(
                sentinel_fn,
                "\t\tif e == pkg.{} {{\n\t\t\treturn {name_q}, {}\n\t\t}}",
                s.name,
                if s.message.is_none() && s.alias_of.is_none() {
                    "err == e"
                } else {
                    "false"
                }
            );
        }
        sentinel_fn.push_str("\t}\n");
    }
    for s in &sentinels {
        let name_q = serde_json::to_string(&s.name).unwrap_or_else(|_| format!("{:?}", s.name));
        let _ = writeln!(
            sentinel_fn,
            "\tif errors.Is(err, pkg.{}) {{\n\t\treturn {name_q}, false\n\t}}",
            s.name
        );
    }
    sentinel_fn.push_str("\treturn \"\", false\n}\n");
    DRIVER_GO
        .replace("IMPORT_PATH", import_path)
        .replace("// CASES\n", &cases)
        .replace("// PREPARES\n", &prepares)
        .replace("// SENTINELS\n", &sentinel_fn)
        .replace("// DIFF TYPES\n", &diff_types)
        .replace("// HELPERS\n", HELPERS_GO)
}

const DRIVER_GO: &str = r#"// Generated by rust-anything: calls the package's functions by name.
package main

import (
	"bufio"
	"bytes"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"math"
	"os"
	"reflect"
	"strings"
	"time"
	rustAnythingUnicode "unicode"
	"unicode/utf8"

	pkg "IMPORT_PATH"
)

var _ = errors.New

// driverEncode is rustAnythingEncode at any depth. encoding/json refuses NaN and infinities
// wherever they sit, and rewrites a string that is not valid UTF-8 to U+FFFD: both would drop or
// blur a recorded case. Floats become {"$num": ...} markers and such a string becomes
// {"$bytes": [...]}. Values json.Marshal already carries are returned untouched, so their key
// order and shape stay as before.
func driverEncode(v any) any {
	v = rustAnythingEncodeWithNilMaps(v, false)
	text, err := json.Marshal(v)
	// An invalid byte is written as the six characters \ufffd by encoding/json, and as a literal
	// U+FFFD by newer Go versions: look for both, or the string is carried as U+FFFD without a
	// word. A real U+FFFD in a valid string only takes the slower path below, which keeps it.
	if err == nil && !bytes.Contains(text, []byte(`\ufffd`)) && !bytes.Contains(text, []byte("\uFFFD")) {
		return v
	}
	return deepEncode(reflect.ValueOf(v), 0)
}

type orderedField struct {
	name  string
	value any
}

// orderedObject is a struct as JSON, its fields in declaration order.
type orderedObject []orderedField

func (o orderedObject) MarshalJSON() ([]byte, error) {
	var out bytes.Buffer
	out.WriteByte('{')
	for i, f := range o {
		if i > 0 {
			out.WriteByte(',')
		}
		name, _ := json.Marshal(f.name)
		value, err := json.Marshal(f.value)
		if err != nil {
			return nil, err
		}
		out.Write(name)
		out.WriteByte(':')
		out.Write(value)
	}
	out.WriteByte('}')
	return out.Bytes(), nil
}

func deepEncode(v reflect.Value, depth int) any {
	if !v.IsValid() {
		return nil
	}
	if depth > 64 {
		return v.Interface()
	}
	if v.CanInterface() {
		if _, ok := v.Interface().(json.Marshaler); ok {
			return v.Interface()
		}
	}
	switch v.Kind() {
	case reflect.Float32, reflect.Float64:
		return rustAnythingEncode(v.Float())
	case reflect.String:
		text := v.String()
		if utf8.ValidString(text) {
			return text
		}
		raw := make([]int, len(text))
		for i := 0; i < len(text); i++ {
			raw[i] = int(text[i])
		}
		return map[string]any{"$bytes": raw}
	case reflect.Pointer, reflect.Interface:
		if v.IsNil() {
			return nil
		}
		return deepEncode(v.Elem(), depth+1)
	case reflect.Slice, reflect.Array:
		if v.Kind() == reflect.Slice && v.IsNil() {
			return nil
		}
		if v.Type().Elem().Kind() == reflect.Uint8 {
			return v.Interface()
		}
		out := make([]any, v.Len())
		for i := range out {
			out[i] = deepEncode(v.Index(i), depth+1)
		}
		return out
	case reflect.Map:
		if v.IsNil() {
			return nil
		}
		if v.Type().Key().Kind() != reflect.String {
			return v.Interface()
		}
		out := map[string]any{}
		for it := v.MapRange(); it.Next(); {
			out[it.Key().String()] = deepEncode(it.Value(), depth+1)
		}
		return out
	case reflect.Struct:
		return encodeStruct(v, depth, orderedObject{})
	}
	return v.Interface()
}

// jsonEmpty is encoding/json's omitempty rule: false, 0, a nil pointer or interface, and an empty
// array, slice, map or string. A struct is never empty, a zero one included (reflect's IsZero
// says otherwise), and an empty non-nil slice or map is.
func jsonEmpty(v reflect.Value) bool {
	switch v.Kind() {
	case reflect.Array, reflect.Map, reflect.Slice, reflect.String:
		return v.Len() == 0
	case reflect.Bool:
		return !v.Bool()
	case reflect.Int, reflect.Int8, reflect.Int16, reflect.Int32, reflect.Int64:
		return v.Int() == 0
	case reflect.Uint, reflect.Uint8, reflect.Uint16, reflect.Uint32, reflect.Uint64, reflect.Uintptr:
		return v.Uint() == 0
	case reflect.Float32, reflect.Float64:
		return v.Float() == 0
	case reflect.Interface, reflect.Pointer:
		return v.IsNil()
	}
	return false
}

func hasOption(options, want string) bool {
	for _, o := range strings.Split(options, ",") {
		if o == want {
			return true
		}
	}
	return false
}

// quotedScalar is what the `,string` option makes of a field: the value as JSON text, inside a
// string. encoding/json applies it by the field's declared type (a bool, number or string, or a
// pointer to one), so a scalar held in an `any` field is left as it is. NaN, infinities and a
// string already carried as {"$bytes": ...} stay, and -0 is written "-0" as encoding/json does.
func quotedScalar(declared reflect.Type, v reflect.Value, encoded any) any {
	for declared.Kind() == reflect.Pointer {
		declared = declared.Elem()
	}
	switch declared.Kind() {
	case reflect.Bool, reflect.Int, reflect.Int8, reflect.Int16, reflect.Int32, reflect.Int64,
		reflect.Uint, reflect.Uint8, reflect.Uint16, reflect.Uint32, reflect.Uint64, reflect.Uintptr:
	case reflect.String:
		if _, plain := encoded.(string); !plain {
			return encoded
		}
	case reflect.Float32, reflect.Float64:
	default:
		return encoded
	}
	for v.Kind() == reflect.Pointer {
		if v.IsNil() {
			return encoded
		}
		v = v.Elem()
	}
	if (v.Kind() == reflect.Float32 || v.Kind() == reflect.Float64) &&
		(math.IsNaN(v.Float()) || math.IsInf(v.Float(), 0)) {
		return encoded
	}
	if (v.Kind() == reflect.Float32 || v.Kind() == reflect.Float64) &&
		v.Float() == 0 && math.Signbit(v.Float()) {
		return "-0"
	}
	text, err := json.Marshal(encoded)
	if err != nil {
		return encoded
	}
	return string(text)
}

// encodeStruct adds the exported fields of a struct as encoding/json names them.
func encodeStruct(v reflect.Value, depth int, out orderedObject) orderedObject {
	t := v.Type()
	for i := 0; i < t.NumField(); i++ {
		field := t.Field(i)
		tag := field.Tag.Get("json")
		name, options, _ := strings.Cut(tag, ",")
		if tag == "-" || (!field.IsExported() && !field.Anonymous) {
			continue
		}
		if !rustAnythingValidJSONTag(name) {
			name = ""
		}
		if field.Anonymous && name == "" && field.Type.Kind() == reflect.Struct {
			out = encodeStruct(v.Field(i), depth+1, out)
			continue
		}
		if !field.IsExported() {
			continue
		}
		if name == "" {
			name = field.Name
		}
		if strings.Contains(options, "omitempty") && jsonEmpty(v.Field(i)) {
			continue
		}
		value := deepEncode(v.Field(i), depth+1)
		// `json:",string"` writes a number, bool or string field as a JSON string.
		if hasOption(options, "string") {
			value = quotedScalar(field.Type, v.Field(i), value)
		}
		out = append(out, orderedField{name, value})
	}
	return out
}

// SENTINELS

// HELPERS

func rustAnythingJSONValue(value any) (any, bool) {
	text, err := json.Marshal(value)
	if err != nil {
		return value, false
	}
	decoder := json.NewDecoder(bytes.NewReader(text))
	decoder.UseNumber()
	var decoded any
	if err := decoder.Decode(&decoded); err != nil {
		return value, false
	}
	return decoded, true
}

func rustAnythingTypeHasStringMap(declared reflect.Type) bool {
	return rustAnythingTypeHasStringMapSeen(declared, map[reflect.Type]bool{})
}

func rustAnythingTypeHasStringMapSeen(declared reflect.Type, seen map[reflect.Type]bool) bool {
	for declared.Kind() == reflect.Pointer {
		declared = declared.Elem()
	}
	if seen[declared] {
		return false
	}
	seen[declared] = true
	switch declared.Kind() {
	case reflect.Map:
		return declared.Key().Kind() == reflect.String
	case reflect.Slice, reflect.Array:
		return rustAnythingTypeHasStringMapSeen(declared.Elem(), seen)
	case reflect.Struct:
		for i := 0; i < declared.NumField(); i++ {
			field := declared.Field(i)
			if field.IsExported() && field.Tag.Get("json") != "-" && rustAnythingTypeHasStringMapSeen(field.Type, seen) {
				return true
			}
		}
	}
	return false
}

func rustAnythingTypesHaveStringMap(declared ...reflect.Type) bool {
	for _, item := range declared {
		if rustAnythingTypeHasStringMap(item) {
			return true
		}
	}
	return false
}

func rustAnythingCopyDiffCase(values map[string]any) map[string]any {
	out := make(map[string]any, len(values))
	for key, value := range values {
		out[key] = value
	}
	return out
}

// rustAnythingNormalizeMapNulls applies the bridge's map representation while diffing. Go nil
// maps record as null, but their Rust HashMap counterparts return {}.
func rustAnythingNormalizeMapNulls(value any, declared reflect.Type) any {
	decoded, ok := rustAnythingJSONValue(value)
	if !ok {
		return value
	}
	return rustAnythingNormalizeMapNullsValue(decoded, declared)
}

func rustAnythingNormalizeMapNullList(value any, declared ...reflect.Type) any {
	decoded, ok := rustAnythingJSONValue(value)
	if !ok {
		return value
	}
	items, ok := decoded.([]any)
	if !ok || len(items) != len(declared) {
		return decoded
	}
	for i, item := range items {
		items[i] = rustAnythingNormalizeMapNullsValue(item, declared[i])
	}
	return items
}

func rustAnythingNormalizeMapNullsValue(value any, declared reflect.Type) any {
	for declared.Kind() == reflect.Pointer {
		if value == nil {
			return nil
		}
		declared = declared.Elem()
	}
	switch declared.Kind() {
	case reflect.Map:
		if declared.Key().Kind() != reflect.String {
			return value
		}
		if value == nil {
			return map[string]any{}
		}
		items, ok := value.(map[string]any)
		if !ok {
			return value
		}
		for key, item := range items {
			items[key] = rustAnythingNormalizeMapNullsValue(item, declared.Elem())
		}
		return items
	case reflect.Slice, reflect.Array:
		items, ok := value.([]any)
		if !ok {
			return value
		}
		for i, item := range items {
			items[i] = rustAnythingNormalizeMapNullsValue(item, declared.Elem())
		}
		return items
	case reflect.Struct:
		items, ok := value.(map[string]any)
		if !ok {
			return value
		}
		for i := 0; i < declared.NumField(); i++ {
			field := declared.Field(i)
			if !field.IsExported() || field.Tag.Get("json") == "-" {
				continue
			}
			name, _ := rustAnythingJSONField(field)
			if item, ok := items[name]; ok {
				items[name] = rustAnythingNormalizeMapNullsValue(item, field.Type)
			}
		}
	}
	return value
}

// DIFF TYPES

var invalid = map[string]any{"invalid": true}

func argAt(args []json.RawMessage, i int) json.RawMessage {
	if i < len(args) {
		return args[i]
	}
	return nil
}

// What a call did besides returning: its arguments after it, and what it wrote to os.Stdout.
// The arguments are compared as encoded JSON before and after; a slice or a map the call changed
// changes under the caller, a struct passed by value does not.
var capture struct {
	r, w, saved *os.File
	done        chan string
}

func startCapture() {
	r, w, err := os.Pipe()
	if err != nil {
		return
	}
	capture.r, capture.w, capture.saved = r, w, os.Stdout
	capture.done = make(chan string)
	os.Stdout = w
	go func() {
		text, _ := io.ReadAll(r)
		capture.done <- string(text)
	}()
}

func endCapture() string {
	if capture.w == nil {
		return ""
	}
	capture.w.Close()
	os.Stdout = capture.saved
	text := <-capture.done
	capture.r.Close()
	capture.w = nil
	return text
}

func driverState(args []any) string {
	text, err := json.Marshal(driverEncodeAll(args))
	if err != nil {
		return "unencodable: " + err.Error()
	}
	return string(text)
}

func driverEncodeAll(args []any) []any {
	out := make([]any, len(args))
	for i, a := range args {
		out[i] = driverEncode(a)
	}
	return out
}

// driverEffects is what changed (`args_after`, `stdout`) and the arguments as they are now.
func driverEffects(before string, args []any, printed string) (map[string]any, any) {
	fx := map[string]any{}
	now := driverEncodeAll(args)
	if driverState(args) != before {
		fx["args_after"] = now
	}
	if printed != "" {
		fx["stdout"] = printed
	}
	return fx, now
}

// Snapshot the values while recovery is active. An argument's MarshalJSON can
// itself panic, so store only encoded data and mark an unavailable snapshot.
func driverPanicEffects(out map[string]any, before string, args []any, printed string) {
	fx := map[string]any{}
	if printed != "" {
		fx["stdout"] = printed
	}
	out["fx"] = fx
	defer func() {
		if recover() != nil {
			out["effects_error"] = "argument snapshot panicked"
		}
	}()
	text, err := json.Marshal(driverEncodeAll(args))
	if err != nil {
		out["effects_error"] = "could not encode the argument snapshot"
		return
	}
	now := json.RawMessage(text)
	out["now"] = now
	if string(text) != before {
		fx["args_after"] = now
	}
}

func call(name string, args []json.RawMessage) (out map[string]any) {
	var capturedArgs []any
	var before string
	defer func() {
		if r := recover(); r != nil {
			printed := endCapture()
			out = map[string]any{}
			if capturedArgs != nil {
				driverPanicEffects(out, before, capturedArgs, printed)
			}
			out["panic"] = fmt.Sprint(r)
		}
	}()
	switch name {
	// CASES
	}
	return map[string]any{"missing": name}
}

// prepare decodes a case's arguments once and returns the bare call; nil if they do not fit.
func prepare(name string, args []json.RawMessage) func() {
	switch name {
	// PREPARES
	}
	return nil
}

type input struct {
	Fn   string            `json:"fn"`
	Args []json.RawMessage `json:"args"`
}

// canon re-encodes a JSON value with exact numbers, so equal values compare equal as text.
func canon(v any) string {
	text, err := json.Marshal(v)
	if err != nil {
		return "unencodable: " + err.Error()
	}
	d := json.NewDecoder(bytes.NewReader(text))
	d.UseNumber()
	var x any
	if err := d.Decode(&x); err != nil {
		return string(text)
	}
	out, _ := json.Marshal(x)
	return string(out)
}

func record(inputs, out string) {
	data, err := os.ReadFile(inputs)
	if err != nil {
		panic(err)
	}
	var cases []input
	if err := json.Unmarshal(data, &cases); err != nil {
		panic(err)
	}
	f, err := os.Create(out)
	if err != nil {
		panic(err)
	}
	defer f.Close()
	w := bufio.NewWriter(f)
	defer w.Flush()
	progress := os.Getenv("RUST_ANYTHING_PROGRESS")
	for index, c := range cases {
		if progress != "" {
			if p, err := os.OpenFile(progress, os.O_APPEND|os.O_CREATE|os.O_WRONLY, 0o644); err == nil {
				fmt.Fprintln(p, index)
				p.Close()
			}
		}
		result := call(c.Fn, c.Args)
		if result["invalid"] != nil {
			// The arguments do not fit the parameter types: tell `record`, which lists it.
			if progress != "" {
				if p, err := os.OpenFile(progress, os.O_APPEND|os.O_CREATE|os.O_WRONLY, 0o644); err == nil {
					fmt.Fprintln(p, index, "invalid")
					p.Close()
				}
			}
			continue
		}
		if result["effects_error"] != nil {
			// An unobservable effect must count as a dropped case.
			continue
		}
		line := map[string]any{"fn": c.Fn, "args": c.Args}
		fx, _ := result["fx"].(map[string]any)
		delete(result, "fx")
		delete(result, "now")
		for k, v := range result {
			line[k] = v
		}
		// `post`: this line holds what the call changed and printed, so the port is compared on both.
		line["post"] = true
		for k, v := range fx {
			line[k] = v
		}
		text, err := json.Marshal(line)
		if err != nil {
			continue
		}
		w.Write(text)
		w.WriteByte('\n')
		w.Flush()
	}
}

func readCases(path string) []map[string]json.RawMessage {
	data, err := os.ReadFile(path)
	if err != nil {
		panic(err)
	}
	var out []map[string]json.RawMessage
	for _, line := range bytes.Split(data, []byte("\n")) {
		if len(bytes.TrimSpace(line)) == 0 {
			continue
		}
		var c map[string]json.RawMessage
		if err := json.Unmarshal(line, &c); err != nil {
			panic(err)
		}
		out = append(out, c)
	}
	return out
}

func argsOf(c map[string]json.RawMessage) (string, []json.RawMessage) {
	var name string
	var args []json.RawMessage
	json.Unmarshal(c["fn"], &name)
	json.Unmarshal(c["args"], &args)
	return name, args
}

func diff(cases, out string) {
	summary := map[string]any{"total": 0, "passed": 0, "failed": 0}
	legacy := 0
	missing := []string{}
	mismatches := []any{}
	var progress *os.File
	if path := os.Getenv("RUST_ANYTHING_PROGRESS"); path != "" {
		var err error
		progress, err = os.OpenFile(path, os.O_APPEND|os.O_CREATE|os.O_WRONLY, 0o600)
		if err != nil {
			panic(err)
		}
		defer progress.Close()
	}
	total, passed, failed := 0, 0, 0
	for index, c := range readCases(cases) {
		if progress != nil {
			if _, err := fmt.Fprintln(progress, index); err != nil {
				panic(err)
			}
		}
		total++
		name, args := argsOf(c)
		got := call(name, args)
		if got["missing"] != nil {
			failed++
			missing = append(missing, name)
			continue
		}
		expected := map[string]any{}
		for _, k := range []string{"ok", "error", "sentinel", "panic"} {
			if raw, ok := c[k]; ok {
				expected[k] = raw
			}
		}
		if _, ok := c["sentinel"]; !ok {
			delete(got, "sentinel")
		}
		fx, _ := got["fx"].(map[string]any)
		now := got["now"]
		delete(got, "fx")
		delete(got, "now")
		if _, post := c["post"]; post {
			for _, k := range []string{"args_after", "stdout"} {
				if raw, ok := c[k]; ok {
					expected[k] = raw
				}
				if v, ok := fx[k]; ok {
					got[k] = v
				}
			}
			// A mismatch shows the arguments after the call, changed or not.
			if _, ok := expected["args_after"]; ok {
				if _, ok := got["args_after"]; !ok {
					got["args_after"] = now
				}
			}
			if _, ok := expected["stdout"]; ok {
				if _, ok := got["stdout"]; !ok {
					got["stdout"] = ""
				}
			}
		} else if got["missing"] == nil {
			delete(got, "effects_error")
			legacy++
		}
		// This is evidence from record, never a property the port can assert.
		delete(got, "sentinel_placeholder")
		if s, ok := got["sentinel"].(string); ok && got["error"] == s && string(c["sentinel_placeholder"]) == "true" {
			var wantS string
			if json.Unmarshal(c["sentinel"], &wantS) == nil && wantS == s {
				got["error"] = c["error"]
			}
		}
		compExpected := rustAnythingCopyDiffCase(expected)
		compGot := rustAnythingCopyDiffCase(got)
		rustAnythingNormalizeDiffCase(name, compExpected)
		rustAnythingNormalizeDiffCase(name, compGot)
		if e, ok := compGot["error"]; ok && os.Getenv("RUST_ANYTHING_ERROR_TEXT") == "ignore" {
			if want, ok := compExpected["error"]; ok && !strings.Contains(fmt.Sprint(e), "Rust panic:") {
				compGot["error"] = want
				if canon(compExpected) == canon(compGot) {
					passed++
					continue
				}
				compGot["error"] = e
			}
		}
		same := false
		if p, panicked := compGot["panic"]; panicked {
			if want, ok := compExpected["panic"]; ok && !strings.Contains(fmt.Sprint(p), "Rust panic:") {
				// Ignore panic text for comparison, while keeping it in mismatch reports.
				compGot["panic"] = want
				same = canon(compExpected) == canon(compGot)
				compGot["panic"] = p
			}
		} else {
			same = canon(compExpected) == canon(compGot)
		}
		if same {
			passed++
		} else {
			failed++
			mismatch := map[string]any{"fn": name, "args": args, "expected": expected, "actual": got}
			if canon(compExpected) != canon(expected) || canon(compGot) != canon(got) {
				mismatch["compare_expected"] = compExpected
				mismatch["compare_actual"] = compGot
			}
			mismatches = append(mismatches, mismatch)
		}
	}
	if progress != nil {
		if _, err := fmt.Fprintln(progress, "end"); err != nil {
			panic(err)
		}
	}
	summary["total"], summary["passed"], summary["failed"] = total, passed, failed
	summary["missing"], summary["mismatches"], summary["legacy_cases"] = missing, mismatches, legacy
	text, _ := json.Marshal(summary)
	os.WriteFile(out, text, 0o644)
}

func bench(cases, out string, minMs int) {
	groups := map[string][][]json.RawMessage{}
	order := []string{}
	for _, c := range readCases(cases) {
		name, args := argsOf(c)
		if _, ok := groups[name]; !ok {
			order = append(order, name)
		}
		groups[name] = append(groups[name], args)
	}
	result := map[string]any{}
	for _, name := range order {
		// Arguments are decoded once: only the calls are timed.
		var calls []func()
		for _, args := range groups[name] {
			if f := prepare(name, args); f != nil {
				calls = append(calls, f)
			}
		}
		if len(calls) == 0 {
			continue
		}
		once := func() {
			for _, f := range calls {
				func() {
					defer func() { recover() }()
					f()
				}()
			}
		}
		once()
		passes, start := 0, time.Now()
		for {
			once()
			passes++
			if elapsed := time.Since(start); elapsed.Milliseconds() >= int64(minMs) {
				result[name] = map[string]any{"cases": len(calls), "ns": float64(elapsed.Nanoseconds()) / float64(passes*len(calls))}
				break
			}
		}
	}
	text, _ := json.Marshal(result)
	os.WriteFile(out, text, 0o644)
}

func main() {
	switch os.Args[1] {
	case "record":
		record(os.Args[2], os.Args[3])
	case "diff":
		diff(os.Args[2], os.Args[3])
	case "bench":
		var ms int
		fmt.Sscan(os.Args[4], &ms)
		bench(os.Args[2], os.Args[3], ms)
	}
}
"#;

const SHADOW_CONVERT_GO: &str = r#"
// Copy between matching declarations in two packages. A JSON round trip
// silently loses non-finite floats and changes nil/omitted fields.
func convert[T any](v any) T {
	var out T
	copyValue(reflect.ValueOf(&out).Elem(), reflect.ValueOf(v))
	return out
}

func copyValue(dst, src reflect.Value) {
	switch dst.Kind() {
	case reflect.Slice, reflect.Array:
		if dst.Kind() == reflect.Slice {
			if src.IsNil() {
				return
			}
			dst.Set(reflect.MakeSlice(dst.Type(), src.Len(), src.Len()))
		}
		for i := 0; i < src.Len(); i++ {
			copyValue(dst.Index(i), src.Index(i))
		}
	case reflect.Map:
		if src.IsNil() {
			return
		}
		dst.Set(reflect.MakeMapWithSize(dst.Type(), src.Len()))
		for iter := src.MapRange(); iter.Next(); {
			value := reflect.New(dst.Type().Elem()).Elem()
			copyValue(value, iter.Value())
			dst.SetMapIndex(iter.Key().Convert(dst.Type().Key()), value)
		}
	case reflect.Struct:
		for i := 0; i < src.NumField(); i++ {
			if dst.Field(i).CanSet() {
				copyValue(dst.Field(i), src.Field(i))
			}
		}
	default:
		dst.Set(src.Convert(dst.Type()))
	}
}
"#;

/// A shadow package with the original's API: each call runs the original and the Rust port
/// (through the wrapper), returns the original's results and logs mismatches.
/// `RUST_ANYTHING_MODE=old` runs the original only, `new` the port only.
pub fn shadow(m: &Manifest, original: &str) -> String {
    let wrapper = crate::harness_go::wrapper_module(m);
    let sentinels = crate::lang::go::sentinel_errors(&unit_sources(m));
    let remap_sentinels = !sentinels.is_empty() && m.exports.iter().any(|f| results(f).1);
    let extra_imports = if remap_sentinels {
        "\t\"errors\"\n\t\"fmt\"\n\t\"strings\"\n"
    } else {
        ""
    };
    let mut out = format!(
        "// Package {pkg} runs the Go original and the Rust port of `{unit}` side by side. Generated\n\
         // by rust-anything: import it in place of {original}. RUST_ANYTHING_MODE=old|shadow|new.\n\
         package {pkg}\n\n\
         import (\n{extra_imports}\t\"log\"\n\t\"os\"\n\t\"reflect\"\n\t\"sync/atomic\"\n\n\
         \torig \"{original}\"\n\tport \"{wrapper}\"\n)\n\n\
         var mode = func() string {{\n\tif m := os.Getenv(\"RUST_ANYTHING_MODE\"); m != \"\" {{\n\t\treturn m\n\t}}\n\treturn \"shadow\"\n}}()\n\n\
         // Calls and Mismatches count shadowed calls.\nvar Calls, Mismatches atomic.Int64\n\n\
         {SHADOW_CONVERT_GO}\n{COPY_BACK_GO}\n\
         func compare(name string, expected, actual []any) {{\n\tCalls.Add(1)\n\tif !reflect.DeepEqual(expected, actual) {{\n\
         \t\tif Mismatches.Add(1) <= 10 {{\n\t\t\tlog.Printf(\"[rust-anything] mismatch in %s: expected %v, got %v\", name, expected, actual)\n\t\t}}\n\t}}\n}}\n",
        pkg = package_name(m),
        unit = m.unit,
    );
    let sources = unit_sources(m);
    let functions: Vec<String> = m.exports.iter().map(|export| export.name.clone()).collect();
    let mut shadow_types = used_types(m);
    shadow_types.extend(crate::lang::go::used_exported_aliases(&sources, &functions));
    let defined_keys = crate::lang::go::defined_string_keys(&sources);
    let declarations = crate::lang::go::named_type_decls(&sources, &shadow_types);
    let mut used_keys = Vec::new();
    for (name, _) in declarations {
        if let Some(fields) = crate::lang::go::struct_fields(&sources, &name) {
            for (_, field_type, _) in fields {
                let mut rest = field_type.as_str();
                while let Some(offset) = rest.find("map[") {
                    rest = &rest[offset..];
                    if let Some((key, _)) = crate::lang::go::map_parts(rest)
                        && defined_keys.contains(key)
                        && !used_keys.iter().any(|used| used == key)
                    {
                        used_keys.push(key.to_string());
                    }
                    rest = &rest[4..];
                }
            }
        }
    }
    shadow_types.extend(
        crate::lang::go::named_type_decls(&sources, &used_keys)
            .into_iter()
            .map(|(name, _)| name)
            .filter(|name| {
                defined_keys.contains(name) && !matches!(name.as_str(), "Calls" | "Mismatches")
            }),
    );
    shadow_types.sort();
    shadow_types.dedup();
    for t in shadow_types {
        let _ = write!(
            out,
            "\n// {t} is the original's type.\ntype {t} = orig.{t}\n"
        );
    }
    for s in &sentinels {
        let _ = write!(
            out,
            "\n// {} is the original's sentinel error.\nvar {} = orig.{}\n",
            s.name, s.name, s.name
        );
    }
    if remap_sentinels {
        out.push_str(
            "\nfunc remapErr(err error) error {\n\tif err == nil {\n\t\treturn nil\n\t}\n",
        );
        for s in &sentinels {
            let n = &s.name;
            let _ = write!(
                out,
                "\tif err == port.{n} {{\n\t\treturn orig.{n}\n\t}}\n\
                 \tif errors.Is(err, port.{n}) {{\n\
                 \t\tmsg := err.Error()\n\
                 \t\ttext := port.{n}.Error()\n\
                 \t\tif prefix := text + \": \"; strings.HasPrefix(msg, prefix) {{\n\
                 \t\t\treturn fmt.Errorf(\"%w: %s\", orig.{n}, strings.TrimPrefix(msg, prefix))\n\
                 \t\t}}\n\
                 \t\tif suffix := \": \" + text; strings.HasSuffix(msg, suffix) {{\n\
                 \t\t\treturn fmt.Errorf(\"%s: %w\", strings.TrimSuffix(msg, suffix), orig.{n})\n\
                 \t\t}}\n\
                 \t\treturn orig.{n}\n\
                 \t}}\n"
            );
        }
        out.push_str("\treturn err\n}\n");
    }
    out.push_str(
        "\ntype rustAnythingHeld struct{}\n\nfunc (rustAnythingHeld) Write(p []byte) (int, error) { return len(p), nil }\n\n\
         func init() {\n\tif mode != \"new\" {\n\t\tport.RustAnythingStdout = rustAnythingHeld{}\n\t}\n}\n",
    );
    for f in &m.exports {
        let (results, fallible) = results(f);
        let arg_names: Vec<String> = (0..f.params.len()).map(wrapper_arg).collect();
        let params: Vec<String> = f
            .params
            .iter()
            .zip(&arg_names)
            .map(|(p, n)| format!("{n} {}", p.native_type.as_deref().unwrap_or("any")))
            .collect();
        let mut all: Vec<String> = results.clone();
        if fallible {
            all.push("error".into());
        }
        let ret = match all.len() {
            0 => String::new(),
            1 => format!(" {}", all[0]),
            _ => format!(" ({})", all.join(", ")),
        };
        let names: Vec<String> = (0..all.len()).map(|i| format!("o{i}")).collect();
        let rust_names: Vec<String> = (0..all.len()).map(|i| format!("n{i}")).collect();
        let args: Vec<&str> = arg_names.iter().map(String::as_str).collect();
        let port_args: Vec<String> = f
            .params
            .iter()
            .zip(&arg_names)
            .map(|(p, n)| {
                let t = p.native_type.as_deref().unwrap_or("any");
                if local_types(t).is_empty() {
                    n.clone()
                } else {
                    format!("convert[{}]({n})", qualify(t).replace("pkg.", "port."))
                }
            })
            .collect();
        let lhs = |v: &[String]| {
            if v.is_empty() {
                String::new()
            } else {
                format!("{} := ", v.join(", "))
            }
        };
        let back: Vec<String> = all
            .iter()
            .zip(&rust_names)
            .map(|(t, n)| {
                if t == "error" && remap_sentinels {
                    format!("remapErr({n})")
                } else if local_types(t).is_empty() {
                    n.clone()
                } else {
                    format!("convert[{t}]({n})")
                }
            })
            .collect();
        let errors_text = |v: &[String]| -> Vec<String> {
            v.iter()
                .zip(&all)
                .map(|(n, t)| {
                    if t == "error" {
                        format!("errText({n})")
                    } else {
                        n.clone()
                    }
                })
                .collect()
        };
        let _ = writeln!(
            out,
            "\n// {} shadows the original `{}`.\nfunc {}({}){ret} {{",
            f.name,
            f.name,
            f.name,
            params.join(", ")
        );
        // The port accepts its own package's named types. Copy a changed
        // named value back through the original type so the caller observes
        // the write, even when direct slice conversion is impossible.
        let mut new_args = port_args.clone();
        let mut copy_back = String::new();
        out.push_str("\tif mode == \"new\" {\n");
        for (i, p) in f.params.iter().enumerate() {
            let t = p.native_type.as_deref().unwrap_or("any");
            if f.mutates.contains(&p.name) && !local_types(t).is_empty() {
                let _ = writeln!(out, "\t\trc{i} := {}", port_args[i]);
                new_args[i] = format!("rc{i}");
                let _ = writeln!(
                    copy_back,
                    "\t\trustAnythingCopyBack({}, convert[{t}](rc{i}))",
                    arg_names[i]
                );
            }
        }
        let _ = writeln!(
            out,
            "\t\t{}port.{}({})\n{copy_back}\t\treturn{}\n\t}}",
            lhs(&rust_names),
            f.name,
            new_args.join(", "),
            if all.is_empty() {
                String::new()
            } else {
                format!(" {}", back.join(", "))
            }
        );
        // A function that changes arguments or prints: Rust runs on copies taken before the
        // original runs, with its output held back, and the arguments after the call are compared
        // too.
        let changed: Vec<usize> = f
            .params
            .iter()
            .enumerate()
            .filter(|(_, p)| f.mutates.contains(&p.name))
            .map(|(i, _)| i)
            .collect();
        let effectful = !changed.is_empty() || f.prints;
        let mut port_args = port_args;
        if effectful {
            for i in &changed {
                let p = &f.params[*i];
                let t = qualify(p.native_type.as_deref().unwrap_or("any")).replace("pkg.", "port.");
                let _ = writeln!(out, "\trc{i} := convert[{t}]({})", arg_names[*i]);
                port_args[*i] = format!("rc{i}");
            }
        }
        let _ = writeln!(out, "\t{}orig.{}({})", lhs(&names), f.name, args.join(", "));
        let ret_old = if all.is_empty() {
            "return".to_string()
        } else {
            format!("return {}", names.join(", "))
        };
        let mut want = errors_text(&names);
        let mut got = errors_text(&back);
        for i in &changed {
            want.push(arg_names[*i].clone());
            let t = f.params[*i].native_type.as_deref().unwrap_or("any");
            got.push(if local_types(t).is_empty() {
                format!("rc{i}")
            } else {
                format!("convert[{t}](rc{i})")
            });
        }
        let _ = writeln!(
            out,
            "\tif mode != \"old\" {{\n\t\tfunc() {{\n\t\t\tdefer func() {{\n\t\t\t\tif r := recover(); r != nil {{\n\
             \t\t\t\t\tcompare(\"{name}\", []any{{\"no panic\"}}, []any{{r}})\n\t\t\t\t}}\n\t\t\t}}()\n\
             \t\t\t{}port.{name}({})\n\t\t\tcompare(\"{name}\", []any{{{}}}, []any{{{}}})\n\t\t}}()\n\t}}\n\t{ret_old}\n}}",
            lhs(&rust_names),
            port_args.join(", "),
            want.join(", "),
            got.join(", "),
            name = f.name,
        );
    }
    out.push_str("\nfunc errText(err error) any {\n\tif err == nil {\n\t\treturn nil\n\t}\n\treturn err.Error()\n}\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrapper_keeps_exported_aliases_and_resolves_unexported_aliases() {
        let dir = crate::app::temp_dir("go-type-alias-wrapper").unwrap();
        let original = dir.join("original");
        let generated = dir.join("generated");
        std::fs::create_dir_all(&original).unwrap();
        std::fs::create_dir_all(&generated).unwrap();
        let src = "package rows\n\n\
                   type Row = []int\n\
                   type Rows = []Row\n\
                   type row = []int\n\n\
                   func RowSum(r Row) int { return 0 }\n\
                   func RowsSum(rows Rows) int { return 0 }\n\
                   func UnexportedSum(r row) int { return 0 }\n";
        std::fs::write(original.join("rows.go"), src).unwrap();
        let exports = crate::lang::go::exports("rows.go", src);
        let manifest = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: original,
            root_written: None,
            unit: "rows.go".into(),
            language: crate::lang::Lang::Go,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "rows-rs".into(),
            exports,
            classes: vec![],
            js_only: vec![],
            batches: vec![],
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        let mut api = crate::codegen::parse_port(&crate::codegen::port_rs(&manifest));
        crate::bridge::match_export_names(&manifest, &mut api);
        let source = wrapper(&manifest, &api);
        assert!(source.contains("type Row = []int"), "{source}");
        assert!(source.contains("type Rows = []Row"), "{source}");
        assert!(source.contains("func RowSum(raArg0 []int) int"), "{source}");
        assert!(
            source.contains("func RowsSum(raArg0 [][]int) int"),
            "{source}"
        );
        assert!(
            source.contains("func UnexportedSum(raArg0 []int) int"),
            "{source}"
        );
        let shadow_source = shadow(&manifest, "example.com/original/rows");
        assert!(
            shadow_source.contains("type Row = orig.Row"),
            "{shadow_source}"
        );
        assert!(
            shadow_source.contains("type Rows = orig.Rows"),
            "{shadow_source}"
        );
        std::fs::write(generated.join("rows.go"), source).unwrap();
        std::fs::create_dir_all(generated.join("drv")).unwrap();
        std::fs::write(
            generated.join("drv/main.go"),
            driver(&manifest, "example.com/rows"),
        )
        .unwrap();
        std::fs::write(
            generated.join("go.mod"),
            "module example.com/rows\n\ngo 1.22\n",
        )
        .unwrap();
        std::fs::create_dir_all(generated.join("external")).unwrap();
        std::fs::write(
            generated.join("external/external.go"),
            "package external\n\n\
             import rows \"example.com/rows\"\n\n\
             func Use() int {\n\
             \trow := rows.Row{1, 2}\n\
             \tall := rows.Rows{row}\n\
             \treturn rows.RowSum(row) + rows.RowsSum(all)\n\
             }\n",
        )
        .unwrap();
        let go_available = std::process::Command::new("go")
            .arg("version")
            .env("GOTOOLCHAIN", "local")
            .output()
            .is_ok_and(|out| out.status.success());
        let cgo = go_available
            && std::process::Command::new("go")
                .args(["env", "CGO_ENABLED"])
                .env("GOTOOLCHAIN", "local")
                .output()
                .is_ok_and(|out| {
                    out.status.success() && String::from_utf8_lossy(&out.stdout).trim() == "1"
                });
        let cc = cgo
            .then(|| {
                std::process::Command::new("go")
                    .args(["env", "CC"])
                    .env("GOTOOLCHAIN", "local")
                    .output()
                    .ok()
            })
            .flatten()
            .filter(|out| out.status.success())
            .and_then(|out| String::from_utf8(out.stdout).ok())
            .map(|cc| cc.trim().to_string())
            .filter(|cc| !cc.is_empty());
        if cc.as_deref().is_some_and(|cc| {
            std::process::Command::new(cc)
                .arg("--version")
                .output()
                .is_ok_and(|out| out.status.success())
        }) {
            let out = std::process::Command::new("go")
                .current_dir(&generated)
                .args(["vet", "./..."])
                .env("GOTOOLCHAIN", "local")
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "{}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            );
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn reads_a_fixed_size_array() {
        assert_eq!(fixed_array("[4]int"), Some((4, "int")));
        assert_eq!(fixed_array(" [32]byte "), Some((32, "byte")));
        assert_eq!(fixed_array("[2][]string"), Some((2, "[]string")));
        for not_one in ["[]int", "[N]int", "[]", "int", "map[string]int", "[Int]"] {
            assert_eq!(fixed_array(not_one), None, "{not_one}");
        }
        // The length is a Go integer literal: `010` is octal, as Go reads it.
        for (literal, len) in [
            ("10", 10),
            ("010", 8),
            ("0_17", 15),
            ("0o17", 15),
            ("0x10", 16),
            ("0X_1f", 31),
            ("0b101", 5),
            ("1_000", 1000),
            ("0", 0),
        ] {
            assert_eq!(
                fixed_array(&format!("[{literal}]int")),
                Some((len, "int")),
                "{literal}"
            );
        }
        for not_a_literal in ["_1", "1_", "1__0", "08", "0x", "0b2", "1e2"] {
            assert_eq!(
                fixed_array(&format!("[{not_a_literal}]int")),
                None,
                "{not_a_literal}"
            );
        }
        // A `[N]uint64` keeps the upper half of the range, as a `[]uint64` does.
        assert_eq!(unsigned_port_type("[2]uint64").as_deref(), Some("Vec<u64>"));
        assert_eq!(unsigned_port_type("[2]int"), None);
    }

    #[test]
    fn a_go_name_that_is_not_ascii_has_an_ascii_symbol() {
        assert_eq!(symbol("Plain_1"), "Plain_1");
        assert_eq!(symbol("É"), "u_u00c9_");
        assert_eq!(symbol("AñB"), "u_Au00f1_B");
        // Names that spell another one's code points keep a symbol of their own.
        let names = ["AñB", "Au00f1_B", "Éñ", "Éu00f1_", "Éu00f1", "É_", "É"];
        let symbols: std::collections::HashSet<_> = names.iter().map(|n| symbol(n)).collect();
        assert_eq!(symbols.len(), names.len(), "{symbols:?}");
    }

    #[test]
    fn go_codegen_reserves_its_own_bindings() {
        let exports = crate::lang::go::exports(
            "names.go",
            r#"package names
func Typed(out int, C string) int { return out + len(C) }
func Wire(cwb []int, r []int) []int { return append(cwb, r...) }
func Json(raw uint64) uint64 { return raw }"#,
        );
        let manifest = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: std::path::PathBuf::new(),
            root_written: None,
            unit: "names.go".into(),
            language: crate::lang::Lang::Go,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "names-rs".into(),
            exports,
            classes: vec![],
            js_only: vec![],
            batches: vec![],
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        let mut api = crate::codegen::parse_port(&crate::codegen::port_rs(&manifest));
        crate::bridge::match_export_names(&manifest, &mut api);
        let go = wrapper(&manifest, &api);
        assert!(go.contains("func Typed(raArg0 int, raArg1 string) int {"));
        assert!(go.contains("C.rust_anything_t_Typed(C.int64_t(raArg0),"));
        assert!(go.contains("int64_t ra_arg0, const uint8_t *ra_arg1_ptr"));
        assert!(go.contains("func Wire(raArg0 []int, raArg1 []int) []int {"));
        assert!(go.contains("C.rust_anything_w_Wire(cwPtr(cwb)"));
        assert!(go.contains("func Json(raArg0 uint64) uint64 {"));
        assert!(go.contains(r#"raw, err := rustAnythingCall("Json", raArg0)"#));
        let typed = typed_rs(&manifest, &api);
        assert!(typed.contains("port::typed(ra_arg0, ra_arg1)"));
        let wire = wire_rs(&manifest, &api);
        assert!(wire.contains("port::wire(ra_arg0, ra_arg1)"));

        let assert_gated_export = |generated: &str, name: &str| {
            let declaration = format!("fn {name}(");
            let function = generated
                .find(&declaration)
                .unwrap_or_else(|| panic!("missing {name}: {generated}"));
            let attributes = "#[cfg(feature = \"bridge-exports\")]\n// SAFETY: exported unmangled under a name only rust-anything defines.\n#[unsafe(no_mangle)]\n";
            let attribute = generated[..function]
                .rfind(attributes)
                .unwrap_or_else(|| panic!("missing export attributes on {name}: {generated}"));
            assert!(
                !generated[attribute + attributes.len()..function].contains("\n}"),
                "attributes belong to an earlier function, not {name}: {generated}"
            );
        };
        assert_gated_export(&typed, "rust_anything_take");
        assert_gated_export(&typed, "rust_anything_t_Typed");
        assert_gated_export(&wire, "rust_anything_w_Wire");

        // Separately reject any generated unmangled export that lacks the feature gate.
        for generated in [&typed, &wire] {
            let mut saw_no_mangle = false;
            let mut current_item_has_gate = false;
            for (line, previous) in generated
                .lines()
                .zip(std::iter::once("").chain(generated.lines()))
            {
                if line == "#[cfg(feature = \"bridge-exports\")]" {
                    current_item_has_gate = true;
                }
                if line == "#[unsafe(no_mangle)]" {
                    saw_no_mangle = true;
                    assert!(previous.contains("SAFETY:"), "{generated}");
                    assert!(
                        current_item_has_gate,
                        "unmangled export lacks bridge-exports gate: {generated}"
                    );
                }
                if line.starts_with("fn ")
                    || line.starts_with("pub fn ")
                    || line.starts_with("pub unsafe extern ")
                {
                    current_item_has_gate = false;
                }
            }
            assert!(saw_no_mangle, "{generated}");
        }
    }

    #[test]
    fn wire_static_attributes_do_not_rewrite_go_json_field_names() {
        let dir = crate::app::temp_dir("go-wire-static-field").unwrap();
        let source = r#"package rows
type Row struct { Count int `json:"static count"` }
func Echo(row Row) Row { return row }
"#;
        std::fs::write(dir.join("rows.go"), source).unwrap();
        let manifest = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: dir.clone(),
            root_written: None,
            unit: "rows.go".into(),
            language: crate::lang::Lang::Go,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "rows-rs".into(),
            exports: crate::lang::go::exports("rows.go", source),
            classes: vec![],
            js_only: vec![],
            batches: vec![],
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        let mut api = crate::codegen::parse_port(&crate::codegen::port_rs(&manifest));
        crate::bridge::match_export_names(&manifest, &mut api);
        let rust = wire_rs(&manifest, &api);
        let _ = std::fs::remove_dir_all(dir);
        assert!(
            rust.contains("(\"static count\", wire::Schema::I64)"),
            "{rust}"
        );
        syn::parse_file(&rust).unwrap_or_else(|error| panic!("{error}: {rust}"));
    }

    #[test]
    fn only_struct_fields_with_defined_string_keys_use_the_binary_wire() {
        let source = "package rows\n\
                      type UserID string\n\
                      type Entry struct { Value int }\n\
                      type Scores struct { ByUser map[UserID]int64 }\n\
                      type StringScores struct { ByUser map[string]int64 }\n\
                      type SpacedScores struct { ByUser map[ UserID ]int64 }\n\
                      type SpacedStringScores struct { ByUser map[ string ]int64 }\n\
                      func Count(values map[UserID]int) int { return len(values) }\n\
                      func CountList(values []map[UserID]int) int { return len(values) }\n\
                      func CountEntries(values map[UserID]Entry) int { return len(values) }\n\
                      func Combined(values map[UserID]int, scores Scores) Scores { return scores }\n\
                      func CombinedStrings(values map[UserID]int, scores StringScores) StringScores { return scores }\n\
                      func Echo(s Scores) Scores { return s }\n";
        let sources = vec![source.to_owned()];
        let defined_string_keys = OnceCell::new();
        for top_level in ["map[UserID]int", "[]map[UserID]int", "map[UserID]Entry"] {
            assert!(
                go_ty(top_level, &sources, &defined_string_keys, 0, false).is_none(),
                "{top_level}"
            );
        }
        assert!(go_ty("map[ string ]int", &sources, &defined_string_keys, 0, false).is_none());
        assert!(go_ty("map[string]int", &sources, &defined_string_keys, 0, false).is_some());
        assert!(go_ty("SpacedScores", &sources, &defined_string_keys, 0, false).is_none());
        assert!(
            go_ty(
                "SpacedStringScores",
                &sources,
                &defined_string_keys,
                0,
                false
            )
            .is_none()
        );
        let scores = go_ty("Scores", &sources, &defined_string_keys, 0, false).unwrap();
        let Ty::Struct { fields, .. } = &scores else {
            panic!("{scores:?}");
        };
        let map = &fields[0].2;
        assert!(matches!(map, Ty::Map { native, .. } if native == "map[UserID]int64"));
        assert!(matches!(
            go_ty("StringScores", &sources, &defined_string_keys, 0, false),
            Some(Ty::Struct { .. })
        ));
        assert!(go_enc("values", map, 0).contains("cwStr(cwb, string(k0))"));
        assert!(go_dec("values", map, 0).contains("values[UserID(k0)] = v0"));
        assert!(
            go_ty(
                "map[ids.UserID]int",
                &sources,
                &defined_string_keys,
                0,
                false
            )
            .is_none()
        );
        assert!(
            go_ty(
                "map[MissingID]int",
                &sources,
                &defined_string_keys,
                0,
                false
            )
            .is_none()
        );

        let dir = crate::app::temp_dir("go-defined-key-wire-scope").unwrap();
        std::fs::write(dir.join("rows.go"), source).unwrap();
        let manifest = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: dir.clone(),
            root_written: None,
            unit: "rows.go".into(),
            language: crate::lang::Lang::Go,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "rows-rs".into(),
            exports: crate::lang::go::exports("rows.go", source),
            classes: vec![],
            js_only: vec![],
            batches: vec![],
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        let mut api = crate::codegen::parse_port(&crate::codegen::port_rs(&manifest));
        crate::bridge::match_export_names(&manifest, &mut api);
        let wired = wire_fns(&manifest, &api);
        assert_eq!(
            wired
                .iter()
                .map(|(export, ..)| export.name.as_str())
                .collect::<Vec<_>>(),
            ["Echo"]
        );
        let generated = wrapper(&manifest, &api);
        for name in [
            "Count",
            "CountList",
            "CountEntries",
            "Combined",
            "CombinedStrings",
        ] {
            assert!(
                generated.contains(&format!("rustAnythingCall(\"{name}\"")),
                "{name}: {generated}"
            );
        }
        assert!(generated.contains("rust_anything_w_Echo"), "{generated}");
        let _ = std::fs::remove_dir_all(dir);

        let builtin_shadow = vec!["package rows\ntype string int\n".to_string()];
        let builtin_keys = OnceCell::new();
        assert!(go_ty("map[string]int", &builtin_shadow, &builtin_keys, 0, false).is_some());
    }

    #[test]
    fn scalar_and_builtin_map_exports_do_not_scan_defined_string_keys() {
        let dir = crate::app::temp_dir("go-wire-lazy-defined-keys").unwrap();
        let source = "package rows\n\
                      func Scalar(value int) int { return value }\n\
                      func Strings(values map[string]int) map[string]int { return values }\n";
        std::fs::write(dir.join("rows.go"), source).unwrap();
        let manifest = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: dir.clone(),
            root_written: None,
            unit: "rows.go".into(),
            language: crate::lang::Lang::Go,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "rows-rs".into(),
            exports: crate::lang::go::exports("rows.go", source),
            classes: vec![],
            js_only: vec![],
            batches: vec![],
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        let mut api = crate::codegen::parse_port(&crate::codegen::port_rs(&manifest));
        crate::bridge::match_export_names(&manifest, &mut api);
        take_wire_defined_string_keys_calls();
        let wired = wire_fns(&manifest, &api);
        assert!(wired.iter().any(|(export, ..)| export.name == "Strings"));
        assert_eq!(take_wire_defined_string_keys_calls(), 0);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn wrappers_and_shadows_keep_defined_key_dependencies_without_counter_collisions() {
        let dir = crate::app::temp_dir("go-defined-key-dependencies").unwrap();
        let source = "package rows\ntype Calls string\ntype Alias = Calls\ntype Scores struct { ByUser map[Alias]int }\nfunc Echo(s Scores) Scores { return s }\n";
        std::fs::write(dir.join("rows.go"), source).unwrap();
        let manifest = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: dir.clone(),
            root_written: None,
            unit: "rows.go".into(),
            language: crate::lang::Lang::Go,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "rows-rs".into(),
            exports: crate::lang::go::exports("rows.go", source),
            classes: vec![],
            js_only: vec![],
            batches: vec![],
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        let mut api = crate::codegen::parse_port(&crate::codegen::port_rs(&manifest));
        crate::bridge::match_export_names(&manifest, &mut api);
        let wrapper = wrapper(&manifest, &api);
        for declaration in ["type Calls string", "type Alias = Calls"] {
            assert!(wrapper.contains(declaration), "{wrapper}");
        }
        let generated_shadow = shadow(&manifest, "example.com/original/rows");
        assert!(
            generated_shadow.contains("type Alias = orig.Alias"),
            "{generated_shadow}"
        );
        assert!(
            !generated_shadow.contains("type Calls = orig.Calls"),
            "{generated_shadow}"
        );
        assert_eq!(
            generated_shadow.matches("var Calls, Mismatches").count(),
            1,
            "{generated_shadow}"
        );

        let unrelated = source.replace("map[Alias]int", "int `json:\"map[Alias]\"`");
        std::fs::write(dir.join("rows.go"), &unrelated).unwrap();
        let mut unrelated_manifest = manifest.clone();
        unrelated_manifest.exports = crate::lang::go::exports("rows.go", &unrelated);
        let unrelated_shadow = shadow(&unrelated_manifest, "example.com/original/rows");
        assert!(
            !unrelated_shadow.contains("type Alias ="),
            "{unrelated_shadow}"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_shadow_keeps_parameters_named_port_orig_or_mode_off_its_own_names() {
        let exports = crate::lang::go::exports(
            "addr.go",
            r#"package addr
func Join(host string, port int) string { return host }
func Label(mode string, orig string) string { return mode + orig }"#,
        );
        let manifest = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: std::path::PathBuf::new(),
            root_written: None,
            unit: "addr.go".into(),
            language: crate::lang::Lang::Go,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "addr-rs".into(),
            exports,
            classes: vec![],
            js_only: vec![],
            batches: vec![],
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        let s = shadow(&manifest, "example.com/addr");
        assert!(
            s.contains("func Join(raArg0 string, raArg1 int) string {"),
            "{s}"
        );
        assert!(
            s.contains("func Label(raArg0 string, raArg1 string) string {"),
            "{s}"
        );
        assert!(s.contains("n0 := port.Label(raArg0, raArg1)"), "{s}");
        assert!(s.contains("o0 := orig.Label(raArg0, raArg1)"), "{s}");
        assert!(s.contains("o0 := orig.Join(raArg0, raArg1)"), "{s}");
        let label = &s[s.find("func Label(").unwrap()..];
        assert!(label.contains("\tif mode == \"new\" {"), "{s}");
        assert!(label.contains("\tif mode != \"old\" {"), "{s}");
    }

    #[test]
    fn qualifies_local_types() {
        assert_eq!(qualify("[]Point"), "[]pkg.Point");
        assert_eq!(qualify("map[string]Point"), "map[string]pkg.Point");
        assert_eq!(qualify("time.Duration"), "time.Duration");
        assert_eq!(local_types("map[string][]Point"), ["Point"]);
    }

    #[test]
    fn maps_sentinel_errors_in_wrapper_driver_and_shadow() {
        let dir =
            std::env::temp_dir().join(format!("rust-anything-go-sentinels-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("store")).unwrap();
        let src = r#"package store

import "errors"

var (
	ErrNotFound = errors.New("not found")
	ErrAlias    error = ErrNotFound
	ErrBadInput = errors.New("bad input")
)

func Lookup(id int) (string, error) {
	if id < 0 {
		return "", ErrBadInput
	}
	return "", ErrNotFound
}
"#;
        std::fs::write(dir.join("store/store.go"), src).unwrap();
        // Platform-specific file for another OS must be excluded from sentinel discovery.
        let other_os = if crate::lang::go::host_applies("errors_windows.go", "package store") {
            "linux"
        } else {
            "windows"
        };
        std::fs::write(
            dir.join(format!("store/errors_{other_os}.go")),
            "package store\nimport \"errors\"\nvar ErrOtherOS = errors.New(\"other\")\n",
        )
        .unwrap();
        let exports = crate::lang::go::exports("store/store.go", src);
        let manifest = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: dir.clone(),
            root_written: None,
            unit: "store/".into(),
            language: crate::lang::Lang::Go,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "store-rs".into(),
            exports,
            classes: vec![],
            js_only: vec![],
            batches: vec![],
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        let mut api = crate::codegen::parse_port(&crate::codegen::port_rs(&manifest));
        crate::bridge::match_export_names(&manifest, &mut api);

        let w = wrapper(&manifest, &api);
        assert!(
            w.contains("var ErrNotFound = errors.New(\"not found\")"),
            "{w}"
        );
        assert!(w.contains("var ErrAlias = ErrNotFound"), "{w}");
        assert!(
            w.contains("var ErrBadInput = errors.New(\"bad input\")"),
            "{w}"
        );
        assert!(!w.contains("ErrOtherOS"), "{w}");
        assert!(w.contains("hasText: true"), "{w}");
        assert!(
            w.contains("func rustAnythingToErr(msg string) error"),
            "{w}"
        );
        assert!(w.contains("fmt.Errorf(\"%w: %s\""), "{w}");
        assert!(
            w.contains("rustAnythingToErr(rustAnythingErr(errp))"),
            "{w}"
        );
        assert!(!w.contains("errors.New(rustAnythingErr(errp))"), "{w}");

        let d = driver(&manifest, "example.com/app/store");
        assert!(d.contains("errors.Is(err, pkg.ErrNotFound)"), "{d}");
        assert!(!d.contains("ErrOtherOS"), "{d}");
        assert!(d.contains("res[\"sentinel\"] = s"), "{d}");
        assert!(d.contains("delete(got, \"sentinel\")"), "{d}");

        let s = shadow(&manifest, "example.com/app/store");
        assert!(s.contains("var ErrNotFound = orig.ErrNotFound"), "{s}");
        assert!(s.contains("func remapErr(err error) error"), "{s}");
        assert!(s.contains("remapErr(n1)"), "{s}");
        assert!(
            s.contains("port.RustAnythingStdout = rustAnythingHeld{}"),
            "a port that prints though the original does not would write to os.Stdout: {s}"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn diff_handles_legacy_cases_without_sentinel_and_rejects_plain_error() {
        if std::process::Command::new("go")
            .arg("version")
            .output()
            .is_err()
        {
            return;
        }
        let dir = std::env::temp_dir().join(format!(
            "rust-anything-go-sentinel-diff-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("store")).unwrap();
        std::fs::create_dir_all(dir.join("drv")).unwrap();

        let src = r#"package store

import "errors"

var ErrNotFound = errors.New("not found")

func Lookup(id int) (string, error) {
	if id == 1 {
		return "", ErrNotFound
	}
	return "", errors.New("not found")
}
"#;
        std::fs::write(dir.join("go.mod"), "module example.com/app\n\ngo 1.22\n").unwrap();
        std::fs::write(dir.join("store/store.go"), src).unwrap();

        let exports = crate::lang::go::exports("store/store.go", src);
        let manifest = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: dir.clone(),
            root_written: None,
            unit: "store/".into(),
            language: crate::lang::Lang::Go,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "store-rs".into(),
            exports,
            classes: vec![],
            js_only: vec![],
            batches: vec![],
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        let drv = driver(&manifest, "example.com/app/store");
        std::fs::write(dir.join("drv/main.go"), drv).unwrap();

        // 1) Legacy case (no "sentinel" key) passes even though Lookup(1) returns ErrNotFound.
        // 2) Recorded sentinel case passes when Lookup(1) returns ErrNotFound.
        // 3) Recorded sentinel case fails when Lookup(2) returns a plain error with the same text.
        let cases_path = dir.join("cases.jsonl");
        let out_path = dir.join("out.json");
        std::fs::write(
            &cases_path,
            concat!(
                "{\"fn\":\"Lookup\",\"args\":[1],\"error\":\"not found\"}\n",
                "{\"fn\":\"Lookup\",\"args\":[1],\"error\":\"not found\",\"sentinel\":\"ErrNotFound\"}\n",
                "{\"fn\":\"Lookup\",\"args\":[2],\"error\":\"not found\",\"sentinel\":\"ErrNotFound\"}\n",
            ),
        )
        .unwrap();

        let status = std::process::Command::new("go")
            .current_dir(&dir)
            .args([
                "run",
                "./drv",
                "diff",
                cases_path.to_str().unwrap(),
                out_path.to_str().unwrap(),
            ])
            .status()
            .unwrap();
        assert!(status.success(), "go driver diff failed to run");

        let summary: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&out_path).unwrap()).unwrap();
        assert_eq!(summary["total"], 3, "{summary}");
        assert_eq!(summary["passed"], 2, "{summary}");
        assert_eq!(summary["failed"], 1, "{summary}");
        let mismatches = summary["mismatches"].as_array().unwrap();
        assert_eq!(mismatches.len(), 1, "{summary}");
        assert_eq!(mismatches[0]["args"], serde_json::json!([2]), "{summary}");
        assert_eq!(
            mismatches[0]["expected"]["sentinel"], "ErrNotFound",
            "{summary}"
        );
        assert!(
            mismatches[0]["actual"].get("sentinel").is_none(),
            "{summary}"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn diff_reports_keep_recorded_struct_order_and_null_maps() {
        if !std::process::Command::new("perl")
            .args(["-e", "alarm 900; exec @ARGV", "go", "version"])
            .output()
            .is_ok_and(|output| output.status.success())
        {
            return;
        }
        let dir = crate::app::temp_dir("go-diff-original-values").unwrap();
        std::fs::create_dir_all(dir.join("values")).unwrap();
        std::fs::create_dir_all(dir.join("drv")).unwrap();
        let src = r#"package values

type Result struct {
	Z int `json:"z"`
	A map[string]int `json:"a"`
}

func Value() Result { return Result{Z: 1, A: nil} }
func Filled() Result { return Result{Z: 1, A: map[string]int{"x": 3}} }
"#;
        std::fs::write(dir.join("go.mod"), "module example.com/app\n\ngo 1.22\n").unwrap();
        std::fs::write(dir.join("values/values.go"), src).unwrap();
        let manifest = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: dir.clone(),
            root_written: None,
            unit: "values/".into(),
            language: crate::lang::Lang::Go,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "values-rs".into(),
            exports: crate::lang::go::exports("values/values.go", src),
            classes: vec![],
            js_only: vec![],
            batches: vec![],
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        std::fs::write(
            dir.join("drv/main.go"),
            driver(&manifest, "example.com/app/values"),
        )
        .unwrap();
        let cases = dir.join("cases.jsonl");
        let out = dir.join("out.json");
        std::fs::write(
            &cases,
            concat!(
                "{\"fn\":\"Value\",\"args\":[],\"ok\":{\"z\":2,\"a\":null}}\n",
                "{\"fn\":\"Filled\",\"args\":[],\"ok\":{\"z\":2,\"a\":{\"x\":3}}}\n"
            ),
        )
        .unwrap();
        let status = std::process::Command::new("perl")
            .current_dir(&dir)
            .args([
                "-e",
                "alarm 900; exec @ARGV",
                "go",
                "run",
                "./drv",
                "diff",
                cases.to_str().unwrap(),
                out.to_str().unwrap(),
            ])
            .status()
            .unwrap();
        assert!(status.success(), "go driver diff failed to run");
        let report = std::fs::read_to_string(out).unwrap();
        assert!(
            report.contains(r#""expected":{"ok":{"z":2,"a":null}}"#),
            "{report}"
        );
        assert!(
            report.contains(r#""actual":{"ok":{"z":1,"a":null}}"#),
            "{report}"
        );
        assert!(
            report.contains(r#""compare_expected":{"ok":{"a":{},"z":2}}"#),
            "{report}"
        );
        assert!(
            report.contains(r#""compare_actual":{"ok":{"a":{},"z":1}}"#),
            "{report}"
        );
        let summary: serde_json::Value = serde_json::from_str(&report).unwrap();
        let filled = summary["mismatches"]
            .as_array()
            .unwrap()
            .iter()
            .find(|mismatch| mismatch["fn"] == "Filled")
            .unwrap();
        assert!(filled.get("compare_expected").is_none(), "{filled}");
        assert!(filled.get("compare_actual").is_none(), "{filled}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn diff_normalizes_nil_maps_in_args_after() {
        if !std::process::Command::new("perl")
            .args(["-e", "alarm 900; exec @ARGV", "go", "version"])
            .output()
            .is_ok_and(|output| output.status.success())
        {
            return;
        }
        let dir = crate::app::temp_dir("go-diff-args-after-maps").unwrap();
        std::fs::create_dir_all(dir.join("values")).unwrap();
        std::fs::create_dir_all(dir.join("drv")).unwrap();
        let src = r#"package values

import "os"

func SortWithNilMap(values []map[string]int) {
	if os.Getenv("RUST_ANYTHING_DIFF_EMPTY") != "" {
		values[0] = map[string]int{}
	}
}
"#;
        std::fs::write(dir.join("go.mod"), "module example.com/app\n\ngo 1.22\n").unwrap();
        std::fs::write(dir.join("values/values.go"), src).unwrap();
        let manifest = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: dir.clone(),
            root_written: None,
            unit: "values/".into(),
            language: crate::lang::Lang::Go,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "values-rs".into(),
            exports: crate::lang::go::exports("values/values.go", src),
            classes: vec![],
            js_only: vec![],
            batches: vec![],
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        std::fs::write(
            dir.join("drv/main.go"),
            driver(&manifest, "example.com/app/values"),
        )
        .unwrap();
        let cases = dir.join("cases.jsonl");
        let out = dir.join("out.json");
        std::fs::write(
            &cases,
            "{\"fn\":\"SortWithNilMap\",\"args\":[[null]],\"ok\":null,\"post\":true,\"args_after\":[[null]]}\n",
        )
        .unwrap();
        let status = std::process::Command::new("perl")
            .current_dir(&dir)
            .env("RUST_ANYTHING_DIFF_EMPTY", "1")
            .args([
                "-e",
                "alarm 900; exec @ARGV",
                "go",
                "run",
                "./drv",
                "diff",
                cases.to_str().unwrap(),
                out.to_str().unwrap(),
            ])
            .status()
            .unwrap();
        assert!(status.success(), "go driver diff failed to run");
        let summary: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(out).unwrap()).unwrap();
        assert_eq!(
            (summary["failed"].as_u64(), summary["passed"].as_u64()),
            (Some(0), Some(1)),
            "{summary}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn typed_rs_avoids_redundant_closure_for_zero_arg_fallible_functions() {
        let src = r#"package ping

func Pong() (string, error) { return "pong", nil }
func PurePong() string { return "pong" }
func Echo(s string) (string, error) { return s, nil }
"#;
        let exports = crate::lang::go::exports("ping.go", src);
        let manifest = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: std::path::PathBuf::new(),
            root_written: None,
            unit: "ping".into(),
            language: crate::lang::Lang::Go,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "ping-rs".into(),
            exports,
            classes: vec![],
            js_only: vec![],
            batches: vec![],
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        let mut api = crate::codegen::parse_port(
            "pub fn pong() -> Result<String, String> { Ok(\"pong\".into()) }\n\
             pub fn pure_pong() -> String { \"pong\".into() }\n\
             pub fn echo(s: String) -> Result<String, String> { Ok(s) }\n",
        );
        crate::bridge::match_export_names(&manifest, &mut api);
        let rs = typed_rs(&manifest, &api);
        assert!(rs.contains("match run(port::pong)"), "{rs}");
        assert!(!rs.contains("run(|| port::pong())"), "{rs}");
        assert!(rs.contains("match run(|| Ok(port::pure_pong()))"), "{rs}");
        assert!(rs.contains("match run(|| port::echo(ra_arg0))"), "{rs}");
    }

    #[test]
    fn a_panicking_argument_marshaler_does_not_escape_panic_recovery() {
        if !std::process::Command::new("go")
            .arg("version")
            .output()
            .is_ok_and(|out| out.status.success())
        {
            return;
        }
        let dir = crate::app::temp_dir("go-panic-effects-marshal").unwrap();
        let src = r#"package check

import "fmt"

type Item struct { Broken bool }

func (item Item) MarshalJSON() ([]byte, error) {
    if item.Broken { panic("cannot marshal") }
    return []byte("{}"), nil
}

func Check(items []Item) {
    items[0].Broken = true
    fmt.Println("before panic")
    panic("original panic")
}
"#;
        let manifest = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: dir.clone(),
            root_written: None,
            unit: "check/".into(),
            language: crate::lang::Lang::Go,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "check-rs".into(),
            exports: crate::lang::go::exports("check/check.go", src),
            classes: vec![],
            js_only: vec![],
            batches: vec![],
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        std::fs::create_dir_all(dir.join("check")).unwrap();
        std::fs::write(
            dir.join("go.mod"),
            "module example.com/panicfx\n\ngo 1.22\n",
        )
        .unwrap();
        std::fs::write(dir.join("check/check.go"), src).unwrap();
        std::fs::write(
            dir.join("driver.go"),
            driver(&manifest, "example.com/panicfx/check"),
        )
        .unwrap();
        std::fs::write(
            dir.join("driver_test.go"),
            r#"package main

import (
    "encoding/json"
    "os"
    "path/filepath"
    "testing"
)

func TestPanicEffects(t *testing.T) {
    result := call("Check", []json.RawMessage{json.RawMessage(`[{}]`)})
    if result["panic"] != "original panic" || result["effects_error"] == nil {
        t.Fatalf("lost panic or accepted an unobservable effect: %v", result)
    }
    if result["fx"].(map[string]any)["stdout"] != "before panic\n" {
        t.Fatalf("lost captured stdout: %v", result)
    }
    dir := t.TempDir()
    in, out := filepath.Join(dir, "inputs.json"), filepath.Join(dir, "cases.jsonl")
    if err := os.WriteFile(in, []byte(`[{"fn":"Check","args":[[{}]]}]`), 0600); err != nil {
        t.Fatal(err)
    }
    record(in, out)
    data, err := os.ReadFile(out)
    if err != nil || len(data) != 0 {
        t.Fatalf("record kept a case with unobservable effects: %q, %v", data, err)
    }
    known := []byte(`{"fn":"Check","args":[[{}]],"post":true,"panic":"original panic","stdout":"before panic\n"}` + "\n")
    if err := os.WriteFile(out, known, 0600); err != nil {
        t.Fatal(err)
    }
    report := filepath.Join(dir, "diff.json")
    diff(out, report)
    data, err = os.ReadFile(report)
    if err != nil {
        t.Fatal(err)
    }
    var verdict struct {
        Failed int
        Mismatches []struct { Actual map[string]any }
    }
    if err := json.Unmarshal(data, &verdict); err != nil {
        t.Fatal(err)
    }
    if verdict.Failed != 1 || len(verdict.Mismatches) != 1 ||
        verdict.Mismatches[0].Actual["effects_error"] != "argument snapshot panicked" {
        t.Fatalf("diff did not report the unobservable effect: %s", data)
    }
}
"#,
        )
        .unwrap();
        let output = std::process::Command::new("go")
            .current_dir(&dir)
            .args(["test", "."])
            .output()
            .unwrap();
        let _ = std::fs::remove_dir_all(dir);
        assert!(
            output.status.success(),
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        );
    }

    /// Results `encoding/json` cannot carry used to drop the whole case from the recording: a NaN
    /// inside a slice or a struct, and a string cut in the middle of a rune.
    #[test]
    fn record_keeps_nested_non_finite_floats_and_invalid_utf8() {
        if std::process::Command::new("go")
            .arg("version")
            .output()
            .is_err()
        {
            return;
        }
        let dir =
            std::env::temp_dir().join(format!("rust-anything-go-encode-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("calc")).unwrap();
        std::fs::create_dir_all(dir.join("drv")).unwrap();
        let src = r#"package calc

import "math"

type Pair struct {
	A float64
	B string `json:"b"`
}

type Inner struct{ X int }

// Mixed has one field that is not valid UTF-8, so the whole result takes the fallback encoder.
type Mixed struct {
	Tags []string          `json:"tags,omitempty"`
	Meta map[string]string `json:"meta,omitempty"`
	In   Inner             `json:"in,omitempty"`
	N    int               `json:"n,string"`
	On   bool              `json:"on,string"`
	Name string            `json:"name,string"`
	Any  any               `json:"any,string"`
	Ptr  *int              `json:"ptr,string"`
	NegZ float64           `json:"neg_zero,string"`
	Bad  string
}

func Mix(n int) Mixed {
	seven := 7
	return Mixed{Tags: []string{}, Meta: map[string]string{}, N: 42, On: true, Name: "ab", Any: 42, Ptr: &seven, NegZ: math.Copysign(0, -1), Bad: "x\xff"}
}

func Total(xs []float64) float64 {
	t := 0.0
	for _, x := range xs {
		t += x
	}
	return t
}

type Ratio float64
type Rates []Ratio
type Score float32
func Value(x Ratio) Ratio { return x }
func Ratings(x Rates) Rates {return x}
func Scores(x map[string]Score) map[string]Score {return x}
func Ratios(n int) []float64 { return []float64{1, math.NaN(), math.Inf(1)} }
func Pairing(n int) Pair     { return Pair{A: math.NaN(), B: "x"} }
func Fine(n int) Pair        { return Pair{A: 2, B: "y"} }
func Cut(s string, n int) string { return s[:n] }

func Halve(x float32) float64 { return float64(x) / 2 }
func Sum32(xs []float32) float64 {
	t := 0.0
	for _, x := range xs {
		t += float64(x)
	}
	return t
}
"#;
        std::fs::write(dir.join("go.mod"), "module example.com/app\n\ngo 1.22\n").unwrap();
        std::fs::write(dir.join("calc/calc.go"), src).unwrap();
        let manifest = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: dir.clone(),
            root_written: None,
            unit: "calc/".into(),
            language: crate::lang::Lang::Go,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "calc-rs".into(),
            exports: crate::lang::go::exports("calc/calc.go", src),
            classes: vec![],
            js_only: vec![],
            batches: vec![],
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        std::fs::write(
            dir.join("drv/main.go"),
            driver(&manifest, "example.com/app/calc"),
        )
        .unwrap();
        let inputs = dir.join("inputs.json");
        std::fs::write(
            &inputs,
            r#"[{"fn":"Ratios","args":[1]},{"fn":"Pairing","args":[1]},{"fn":"Fine","args":[1]},{"fn":"Cut","args":["h\u00e9llo",2]},{"fn":"Mix","args":[1]},{"fn":"Total","args":[[1,{"$num":"NaN"},2]]},{"fn":"Halve","args":[{"$num":"Infinity"}]},{"fn":"Sum32","args":[[1,{"$num":"-Infinity"}]]},{"fn":"Value","args":[{"$num":"NaN"}]},{"fn":"Ratings","args":[[1.5,{"$num":"-0"},{"$num":"Infinity"}]]},{"fn":"Scores","args":[{"a":{"$num":"-Infinity"}}]}]"#,
        )
        .unwrap();
        let out = dir.join("out.jsonl");
        let status = std::process::Command::new("go")
            .current_dir(&dir)
            .args(["run", "./drv", "record"])
            .arg(&inputs)
            .arg(&out)
            .status()
            .unwrap();
        assert!(status.success(), "go driver record failed to run");
        let lines: Vec<serde_json::Value> = std::fs::read_to_string(&out)
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(lines.len(), 11, "every case is recorded: {lines:?}");
        let nan = serde_json::json!({"$num": "NaN"});
        let inf = serde_json::json!({"$num": "Infinity"});
        assert_eq!(
            lines[0]["ok"],
            serde_json::json!([1, nan, inf]),
            "{lines:?}"
        );
        assert_eq!(
            lines[1]["ok"],
            serde_json::json!({"A": nan, "b": "x"}),
            "{lines:?}"
        );
        // A struct json.Marshal can carry is left as it was.
        assert_eq!(
            lines[2]["ok"],
            serde_json::json!({"A": 2, "b": "y"}),
            "{lines:?}"
        );
        assert_eq!(
            lines[3]["ok"],
            serde_json::json!({"$bytes": [104, 195]}),
            "{lines:?}"
        );
        // The fallback encoder follows encoding/json: `omitempty` drops an empty slice and map but
        // keeps a zero struct, and `,string` quotes a number, a bool and a string.
        assert_eq!(
            lines[4]["ok"],
            serde_json::json!({
                "in": {"X": 0},
                "n": "42",
                "on": "true",
                "name": "\"ab\"",
                // `,string` goes by the declared type: not for a scalar held in `any`, yes for a
                // pointer to one.
                "any": 42,
                "ptr": "7",
                "neg_zero": "-0",
                "Bad": {"$bytes": [120, 255]},
            }),
            "{lines:?}"
        );
        // A NaN marker inside a list argument decodes, and the sum is NaN.
        assert_eq!(lines[5]["ok"], nan, "{lines:?}");
        // The same markers for float32 and lists of float32.
        assert_eq!(lines[6]["ok"], inf, "{lines:?}");
        assert_eq!(
            lines[7]["ok"],
            serde_json::json!({"$num": "-Infinity"}),
            "{lines:?}"
        );
        assert_eq!(lines[8]["ok"], nan);
        assert_eq!(lines[9]["ok"], serde_json::json!([1.5, {"$num":"-0"}, inf]));
        assert_eq!(
            lines[10]["ok"],
            serde_json::json!({"a":{"$num":"-Infinity"}})
        );
    }

    #[test]
    fn wire_schema_names_do_not_collide_when_export_names_differ_only_by_case() {
        let src = r#"package dup

type Row struct { N int }

func Foo(r Row) Row { return r }
func FOo(r Row) Row { return r }
"#;
        let dir = crate::app::temp_dir("go-wire-static-names").unwrap();
        std::fs::write(dir.join("dup.go"), src).unwrap();
        let exports = crate::lang::go::exports("dup.go", src);
        assert_eq!(exports.len(), 2, "{exports:?}");
        let manifest = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: dir.clone(),
            root_written: None,
            unit: "dup.go".into(),
            language: crate::lang::Lang::Go,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "dup-rs".into(),
            exports,
            classes: vec![],
            js_only: vec![],
            batches: vec![],
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        let mut api = crate::codegen::parse_port(&crate::codegen::port_rs(&manifest));
        crate::bridge::match_export_names(&manifest, &mut api);
        let rs = wire_rs(&manifest, &api);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(rs.contains("static S_FOO_OUT"), "wire output:\n{rs}");
        assert!(
            rs.contains("static S_F_OO_OUT"),
            "wire schemas collide after uppercasing:\n{rs}"
        );
    }

    #[test]
    fn struct_float_markers_and_whitespace_round_trip() {
        if !std::process::Command::new("go")
            .arg("version")
            .output()
            .is_ok_and(|output| output.status.success())
        {
            return;
        }
        let dir = crate::app::temp_dir("go-struct-float-markers").unwrap();
        std::fs::write(dir.join("go.mod"), "module example.com/check\n\ngo 1.22\n").unwrap();
        let main_go = format!(
            r#"package main

import (
	"encoding/json"
	"errors"
	"fmt"
	"math"
	"os"
	"reflect"
	"strings"
	rustAnythingUnicode "unicode"
)

{HELPERS_GO}

type Pair struct {{
	A float64
	B string `json:"b"`
	R []byte `json:"r"`
}}

type Holder struct {{
	Coords [2]float64
	Pairs  []Pair
}}

func main() {{
	in := Pair{{A: math.NaN(), B: "x", R: []byte{{1, 2}}}}
	encoded, err := json.Marshal(rustAnythingEncode(in))
	if err != nil {{
		fmt.Fprintf(os.Stderr, "encode NaN struct: %v\n", err)
		os.Exit(1)
	}}
	if string(encoded) != `{{"A":{{"$num":"NaN"}},"b":"x","r":"AQI="}}` {{
		fmt.Fprintf(os.Stderr, "bad NaN struct JSON: %s\n", encoded)
		os.Exit(1)
	}}

	neg := Pair{{A: math.Copysign(0, -1), B: "y"}}
	encoded, err = json.Marshal(rustAnythingEncode(neg))
	if err != nil || !strings.Contains(string(encoded), `"-0"`) {{
		fmt.Fprintf(os.Stderr, "lost -0 in struct: %s (err=%v)\n", encoded, err)
		os.Exit(1)
	}}

	var out Pair
	if err := rustAnythingDecode(json.RawMessage(`  {{"a":{{"$num":"Infinity"}},"b":"ok","r":"AQI="}}`), &out); err != nil {{
		fmt.Fprintf(os.Stderr, "decode struct: %v\n", err)
		os.Exit(1)
	}}
	if !math.IsInf(out.A, 1) || out.B != "ok" || string(out.R) != "\x01\x02" {{
		fmt.Fprintf(os.Stderr, "wrong decoded struct: %+v\n", out)
		os.Exit(1)
	}}

	var f float64
	if err := rustAnythingDecode(json.RawMessage(`  {{"$num":"NaN"}}`), &f); err != nil || !math.IsNaN(f) {{
		fmt.Fprintf(os.Stderr, "decode spaced NaN: %v %v\n", f, err)
		os.Exit(1)
	}}

	var h Holder
	if err := rustAnythingDecode(json.RawMessage(`{{"Coords":[{{"$num":"-0"}},{{"$num":"-Infinity"}}],"Pairs":[{{"A":{{"$num":"NaN"}},"b":"z"}}]}}`), &h); err != nil {{
		fmt.Fprintf(os.Stderr, "decode holder: %v\n", err)
		os.Exit(1)
	}}
	if h.Coords[0] != 0 || !math.Signbit(h.Coords[0]) || !math.IsInf(h.Coords[1], -1) || len(h.Pairs) != 1 || !math.IsNaN(h.Pairs[0].A) || h.Pairs[0].B != "z" {{
		fmt.Fprintf(os.Stderr, "wrong decoded holder: %+v\n", h)
		os.Exit(1)
	}}
}}
"#
        );
        std::fs::write(dir.join("main.go"), main_go).unwrap();
        let output = std::process::Command::new("go")
            .current_dir(&dir)
            .args(["run", "."])
            .output()
            .unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(
            output.status.success(),
            "stdout: {}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    fn results_strips_only_one_outer_paren_pair() {
        let one = ExportedFn {
            native_return: Some("(func())".into()),
            ..Default::default()
        };
        assert_eq!(results(&one), (vec!["func()".into()], false));
        let two = ExportedFn {
            native_return: Some("(int, func())".into()),
            ..Default::default()
        };
        assert_eq!(results(&two), (vec!["int".into(), "func()".into()], false));
        let fallible = ExportedFn {
            native_return: Some("(func(), error)".into()),
            ..Default::default()
        };
        assert_eq!(results(&fallible), (vec!["func()".into()], true));
    }
}
