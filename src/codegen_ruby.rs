//! Ruby: the magnus extension wrapper (the original module functions over the Rust library), and the
//! driver that calls them by name for record, diff and bench.

use crate::MIN_RUST;
use std::fmt::Write as _;

use crate::bridge::Manifest;
use crate::lang::ruby::{receiver, signature};

/// JSON markers shared by the wrapper and the driver: floats JSON cannot carry, symbols,
/// hashes with non-string keys, and other objects.
const CODEC_RB: &str = r#"
module RustAnythingCodec
  module_function

  def enc(v)
    case v
    when Float
      return { "$num" => "NaN" } if v.nan?
      return { "$num" => v.positive? ? "Infinity" : "-Infinity" } if v.infinite?
      return { "$num" => "-0" } if v.zero? && (1.0 / v).negative?

      v
    when Integer, String, true, false, nil then v
    when Symbol then { "$sym" => v.to_s }
    when Array then v.map { |x| enc(x) }
    when Hash
      if v.keys.all? { |k| k.is_a?(String) }
        v.transform_values { |x| enc(x) }
      else
        { "$hash" => v.map { |k, x| [enc(k), enc(x)] } }
      end
    else
      { "$object" => v.class.name, "value" => v.respond_to?(:to_h) ? enc(v.to_h) : v.inspect }
    end
  end

  def dec(v)
    case v
    when Array then v.map { |x| dec(x) }
    when Hash
      if v.size == 1 && v.key?("$num")
        { "NaN" => Float::NAN, "Infinity" => Float::INFINITY, "-Infinity" => -Float::INFINITY, "-0" => -0.0 }.fetch(v["$num"])
      elsif v.size == 1 && v.key?("$undefined")
        nil
      elsif v.size == 1 && v.key?("$sym")
        v["$sym"].to_sym
      elsif v.size == 1 && v.key?("$hash")
        v["$hash"].to_h { |k, x| [dec(k), dec(x)] }
      else
        v.transform_values { |x| dec(x) }
      end
    else v
    end
  end
end
"#;

/// What the Ruby wrapper does with the answer of an extension function that changes arguments or
/// prints: writes each changed argument into the caller's own object, prints, then raises the
/// error of the port, if it had one (`"Kind: text"` as the other errors are).
const EFFECTS_RB: &str = r#"
module RustAnythingEffects
  module_function

  def merge(old, fresh)
    old.class == fresh.class && write_back(old, fresh) ? old : fresh
  end

  def write_back(target, source)
    case target
    when Array
      old = target.dup
      target.replace(source.each_with_index.map { |x, i| i < old.size ? merge(old[i], x) : x })
      true
    when Hash
      old = target.dup
      target.clear
      source.each { |k, v| target[k] = old.key?(k) ? merge(old[k], v) : v }
      true
    when String
      target.replace(source)
      true
    else
      false
    end
  end

  def finish(text, failure)
    $stdout.write(text) unless text.empty?
    return unless failure

    raise error_of(failure)
  end

  # The exception a port's `"Kind: text"` stands for, as the extension builds it.
  def error_of(failure)
    return failure if failure.is_a?(Exception)

    kind, message = failure.split(": ", 2)
    klass = begin
      Object.const_get(kind) if message && kind.match?(/\A[A-Z]\w*(::[A-Z]\w*)*\z/)
    rescue NameError
      nil
    end
    return exception(klass, message) if klass.is_a?(Class) && klass <= Exception

    RuntimeError.new(failure)
  end

  # `klass` with exactly `message`: `new(message)` when that keeps it, else allocated and given
  # the message by Exception#initialize alone.
  def exception(klass, message)
    built = begin
      klass.new(message)
    rescue StandardError
      nil
    end
    return built if built.is_a?(klass) && built.message == message

    bare = klass.allocate
    Exception.instance_method(:initialize).bind(bare).call(message)
    bare
  rescue StandardError
    built.is_a?(Exception) ? built : RuntimeError.new(klass.to_s + ": " + message.to_s)
  end
end
"#;

/// Keeps what is printed and passes it on, for the shadow.
const STDOUT_RB: &str = r#"
unless defined?(RustAnythingStdout)
class RustAnythingStdout < StringIO
  LOCK = Mutex.new
  @users = 0
  @proxy = nil

  def self.printed(buffer, passes)
    LOCK.synchronize do
      if @users.zero?
        @proxy = new($stdout)
        $stdout = @proxy
      end
      @users += 1
    end
    sinks = (Thread.current[:rust_anything_sinks] ||= [])
    sinks.push([buffer, passes])
    begin
      yield
    ensure
      sinks.pop
      LOCK.synchronize do
        @users -= 1
        if @users.zero?
          $stdout = @proxy.real if $stdout.equal?(@proxy)
          @proxy = nil
        end
      end
    end
  end

  attr_reader :real

  def initialize(real)
    super()
    @real = real
  end

  def write(*parts)
    (Thread.current[:rust_anything_sinks] || []).reverse_each do |buffer, passes|
      buffer.write(*parts)
      return parts.sum { |part| part.to_s.bytesize } unless passes
    end
    @real.write(*parts)
  end
end
end
"#;

/// The wrapper: the same modules and module functions, each calling the Rust library.
pub fn wrapper(m: &Manifest, api: &crate::codegen::PortApi) -> Result<String, String> {
    let lib = m.lib_name();
    let mut out = native(
        m,
        api.functions
            .iter()
            .any(crate::codegen::PortFn::has_effects),
    );
    out.push_str(&module_functions(m, &lib, api));
    out.push_str(&crate::codegen_batch_native::ruby_wrapper(m, api)?);
    Ok(out)
}

/// The codec and the module that calls the Rust library.
fn native(m: &Manifest, api_has_effects: bool) -> String {
    let lib = m.lib_name();
    format!(
        "# frozen_string_literal: true\n\n\
         # The Rust port of `{unit}`, generated by rust-anything: the same module functions, each\n\
         # calling the Rust extension `{lib}_native`. Load it in place of the original files.\n\
         # Regenerate with `rust-anything refresh`.\n\n\
         require_relative \"{lib}_native\"\n{effects}",
        unit = m.unit,
        effects = if api_has_effects { EFFECTS_RB } else { "" },
    )
}

/// One of the four locals the wrapper and the shadow read a magnus answer into — the result, the
/// changed arguments, what was printed and the port's error — named past the caller's arguments the
/// way the extension's own binders are named: `ra0`, `ra1`, ... for the arguments, so these start
/// after them. It used to be `ret`, `after`, `text` and `failure`: a parameter the caller named
/// `after` then was the changed-arguments list itself, so the write back replaced that list with its
/// own first element and the caller's argument stayed as it was.
fn answer(visible: usize, taken: &[&str], slot: usize) -> String {
    // The response locals sit after the arguments, so a parameter declared later cannot take one of
    // their names by accident — but one declared `ra2` still can. Growing the name until it is free
    // asks the function's own parameter list, not a list that has to be kept in step (review of
    // #1795).
    let mut name = format!("ra{}", visible + slot);
    while taken.contains(&name.as_str()) {
        name.push('_');
    }
    name
}

/// A local name in a shadow method, with underscores added while a parameter has that name.
fn shadow_local(base: &str, taken: &[&str]) -> String {
    let mut name = base.to_string();
    while taken.contains(&name.as_str()) {
        name.push('_');
    }
    name
}

fn module_functions(m: &Manifest, lib: &str, api: &crate::codegen::PortApi) -> String {
    let mut out = String::new();
    let mut by_module: Vec<(String, Vec<(usize, String)>)> = Vec::new();
    for f in &m.exports {
        let (recv, name) = receiver(f);
        let sig = signature(f);
        // The signature's lines after the first: copied from the source, so not ours to indent.
        let sig_continuation = sig.matches('\n').count();
        let args: Vec<&str> = f.params.iter().map(|p| p.name.as_str()).collect();
        let port = api.functions.iter().find(|p| p.js_name == f.name);
        let def = if let Some(port) = port.filter(|p| p.has_effects()) {
            // The extension answers `[result, changed arguments, printed text, error]`, read into
            // locals of the generator's own, past the caller's arguments: a parameter called
            // `after` cannot take the second.
            let (ret, after, text, failure) = (
                answer(args.len(), &args, 0),
                answer(args.len(), &args, 1),
                answer(args.len(), &args, 2),
                answer(args.len(), &args, 3),
            );
            let changed: Vec<usize> = port
                .visible()
                .iter()
                .enumerate()
                .filter(|(_, (_, _, mutable))| *mutable)
                .map(|(i, _)| i)
                .collect();
            let writes: String = changed
                .iter()
                .enumerate()
                .map(|(n, i)| {
                    format!(
                        "  RustAnythingEffects.write_back({}, {after}[{n}])\n",
                        args.get(*i).unwrap_or(&"nil")
                    )
                })
                .collect();
            format!(
                "def {name}({sig})\n  {ret}, {after}, {text}, {failure} = RustAnythingNative{}.{}({})\n\
                 {writes}  RustAnythingEffects.finish({text}, {failure})\n  {ret}\nend",
                camel(lib),
                f.name,
                args.join(", ")
            )
        } else {
            format!(
                "def {name}({sig})\n  RustAnythingNative{}.{}({})\nend",
                camel(lib),
                f.name,
                args.join(", ")
            )
        };
        match by_module.iter_mut().find(|(r, _)| *r == recv) {
            Some((_, defs)) => defs.push((sig_continuation, def)),
            None => by_module.push((recv, vec![(sig_continuation, def)])),
        }
    }
    for (recv, defs) in by_module {
        let mut code = reopen(&recv);
        let _ = writeln!(code, "class << {recv}");
        for (i, (continuation, def)) in defs.iter().enumerate() {
            if i > 0 {
                code.push('\n');
            }
            for (n, line) in def.lines().enumerate() {
                // A multi-line string default copied from the source keeps its bytes: indenting
                // its continuation lines would put the spaces into the string.
                if (1..=*continuation).contains(&n) {
                    let _ = writeln!(code, "{line}");
                } else {
                    let _ = writeln!(code, "  {line}");
                }
            }
        }
        code.push_str("end\n");
        let _ = write!(out, "\n{code}");
    }
    out
}

/// Lines that make each module of `A::B` that is not defined yet, so the wrapper can reopen a
/// receiver that the original made a class (loaded first in replays) as well as a module.
pub(crate) fn reopen(recv: &str) -> String {
    let parts: Vec<&str> = recv.split("::").collect();
    let mut code = String::new();
    for i in 1..=parts.len() {
        let path = parts[..i].join("::");
        let _ = writeln!(code, "module {path}; end unless defined?(::{path})");
    }
    code
}

/// A shadow file: require it after the original. Each module function runs the original and
/// the Rust port, returns the original's result and counts mismatches. `RUST_ANYTHING_MODE=old`
/// runs the original only, `new` the port only. `native` is where the built extension is, as
/// `require_relative` takes it from the shadow file.
pub fn shadow(m: &Manifest, native: &str) -> String {
    let lib = m.lib_name();
    let call = format!("RustAnythingNative{}", camel(&lib));
    let mut out = format!(
        "# frozen_string_literal: true\n\n\
         # Runs `{unit}` and its Rust port side by side. Generated by rust-anything: require it after the\n\
         # original files. RUST_ANYTHING_MODE=old|shadow|new.\n\n\
         require \"json\"\nrequire \"stringio\"\nrequire_relative \"{native}\"\n{CODEC_RB}{effects}",
        unit = m.unit,
        effects = if m.exports.iter().any(|f| !f.mutates.is_empty() || f.prints) {
            format!("{EFFECTS_RB}{STDOUT_RB}")
        } else {
            String::new()
        },
    );
    out.push_str(
        &r#"
module RustAnythingShadow
  MODE = ENV.fetch("RUST_ANYTHING_MODE", "shadow")
  MESSAGES = {messages}
  @calls = 0
  @mismatches = 0

  class << self
    attr_reader :calls, :mismatches

    def compare(name, expected, actual)
      @calls += 1
      return if same?(expected, actual)

      @mismatches += 1
      warn "[rust-anything] mismatch in #{name}: expected #{expected.inspect}, got #{actual.inspect}" if @mismatches <= 10
    end

    # An error as it is compared: its class, and its message when recorded with --messages.
    def error(e)
      MESSAGES ? { "error" => e.class.name, "message" => e.message } : { "error" => e.class.name }
    end

    def same?(expected, actual)
      JSON.generate(RustAnythingCodec.enc(expected)) == JSON.generate(RustAnythingCodec.enc(actual))
    rescue StandardError, SystemStackError
      begin
        expected == actual
      rescue StandardError, SystemStackError
        false
      end
    end
  end
end
"#
        .replace("{messages}", if m.messages { "true" } else { "false" }),
    );
    for f in &m.exports {
        let (recv, name) = receiver(f);
        let sig = signature(f);
        let args: Vec<&str> = f.params.iter().map(|p| p.name.as_str()).collect();
        let args = args.join(", ");
        if !f.mutates.is_empty() || f.prints {
            // The original runs on the caller's arguments and prints as usual; the port runs on
            // copies taken before, with its output held back, and both are compared on result,
            // arguments after the call and what was printed.
            let changed: Vec<usize> = f
                .params
                .iter()
                .enumerate()
                .filter(|(_, p)| f.mutates.contains(&p.name))
                .map(|(i, _)| i)
                .collect();
            // The same answer, read into the generator's own locals here too: the arguments after
            // the call must not land in a parameter of the same name.
            let taken: Vec<&str> = f.params.iter().map(|p| p.name.as_str()).collect();
            let (ret, after, text, failure) = (
                answer(f.params.len(), &taken, 0),
                answer(f.params.len(), &taken, 1),
                answer(f.params.len(), &taken, 2),
                answer(f.params.len(), &taken, 3),
            );
            let copies = shadow_local("ra_copies", &taken);
            let printed = shadow_local("ra_printed", &taken);
            let raised = shadow_local("ra_raised", &taken);
            let expected = shadow_local("ra_expected", &taken);
            let want_var = shadow_local("want", &taken);
            let got_var = shadow_local("got", &taken);
            let writes: String = changed
                .iter()
                .enumerate()
                .map(|(n, i)| {
                    format!(
                        "      RustAnythingEffects.write_back({}, {after}[{n}])\n",
                        f.params[*i].name
                    )
                })
                .collect();
            let wanted: Vec<String> = changed.iter().map(|i| f.params[*i].name.clone()).collect();
            let got: Vec<String> = (0..changed.len())
                .map(|n| format!("{after}[{n}]"))
                .collect();
            let _ = write!(
                out,
                "
{recv}.singleton_class.prepend(Module.new do
  def {name}({sig})
    if RustAnythingShadow::MODE == \"new\"
      {ret}, {after}, {text}, {failure} = {call}.{fname}({args})
{writes}      RustAnythingEffects.finish({text}, {failure})
      return {ret}
    end

    {copies} = begin
      Marshal.load(Marshal.dump([{args}]))
    rescue StandardError
      nil
    end
    {printed} = StringIO.new
    {raised} = nil
    {expected} = nil
    begin
      {expected} = RustAnythingStdout.printed({printed}, true) {{ super }}
    rescue StandardError => e
      {raised} = e
    end
    if {copies} && RustAnythingShadow::MODE != \"old\"
      {ret}, {after}, {text}, {failure} = begin
        {call}.{fname}(*{copies})
      rescue StandardError => e
        [nil, [], \"\", e]
      end
      {want_var} = [{raised} ? RustAnythingShadow.error({raised}) : {{ \"ok\" => {expected} }}, [{wanted}], {printed}.string]
      {got_var} = [{failure} ? RustAnythingShadow.error(RustAnythingEffects.error_of({failure})) : {{ \"ok\" => {ret} }}, [{got}], {text}]
      RustAnythingShadow.compare(\"{recv}.{name}\", {want_var}, {got_var})
    end
    raise {raised} if {raised}

    {expected}
  end
end)
",
                wanted = wanted.join(", "),
                got = got.join(", "),
                fname = f.name,
                copies = copies,
                printed = printed,
                raised = raised,
                expected = expected,
                want_var = want_var,
                got_var = got_var,
            );
            continue;
        }
        let taken: Vec<&str> = f.params.iter().map(|p| p.name.as_str()).collect();
        let raised = shadow_local("ra_raised", &taken);
        let expected = shadow_local("ra_expected", &taken);
        let actual = shadow_local("ra_actual", &taken);
        let want_var = shadow_local("ra_want", &taken);
        let got_var = shadow_local("ra_got", &taken);
        let _ = write!(
            out,
            "
{recv}.singleton_class.prepend(Module.new do
  def {name}({sig})
    return {call}.{fname}({args}) if RustAnythingShadow::MODE == \"new\"

    {raised} = nil
    begin
      {expected} = super
    rescue StandardError => e
      {raised} = e
    end
    unless RustAnythingShadow::MODE == \"old\"
      {actual} = begin
        {call}.{fname}({args})
      rescue StandardError => e
        e
      end
      {want_var} = {raised} ? RustAnythingShadow.error({raised}) : {expected}
      {got_var} = {actual}.is_a?(Exception) ? RustAnythingShadow.error({actual}) : {actual}
      RustAnythingShadow.compare(\"{recv}.{name}\", {want_var}, {got_var})
    end
    raise {raised} if {raised}

    {expected}
  end
end)
",
            fname = f.name,
            raised = raised,
            expected = expected,
            actual = actual,
            want_var = want_var,
            got_var = got_var,
        );
    }
    out
}

pub fn camel(lib: &str) -> String {
    lib.split('_')
        .map(|p| {
            let mut c = p.chars();
            c.next()
                .map(|f| f.to_uppercase().chain(c).collect::<String>())
                .unwrap_or_default()
        })
        .collect()
}

/// `{ name: [receiver, method] }` for the driver.
pub fn targets(m: &Manifest) -> serde_json::Value {
    serde_json::Value::Object(
        m.exports
            .iter()
            .map(|f| {
                let (recv, name) = receiver(f);
                (f.name.clone(), serde_json::json!([recv, name]))
            })
            .collect(),
    )
}

/// The value codec the driver and the wrapper use, for the `record --from-tests` hook.
pub(crate) fn codec() -> &'static str {
    CODEC_RB
}

pub fn driver() -> String {
    format!("{CODEC_RB}\n{DRIVER_RB}")
}

const DRIVER_RB: &str = r#"
require "json"
require "stringio"

def lines(path)
  File.readlines(path, chomp: true).reject { |line| line.strip.empty? }.map { |l| JSON.parse(l) }
end

mode, targets_path, cases_path, out_path, min_ms, *files = ARGV
recorded = lines(cases_path) if mode == "diff"
files.each { |f| require f }
TARGETS = JSON.parse(File.read(targets_path))

# What the call did besides returning: the arguments after it when they changed, and what it wrote
# to `$stdout`. `fx` holds the changes, `now` the arguments after the call changed or not.
def effects_of(args, kwargs, before, buffer)
  after = [RustAnythingCodec.enc(args), RustAnythingCodec.enc(kwargs)]
  fx = {}
  fx["args_after"] = after[0] if after[0].inspect != before[0]
  fx["kwargs_after"] = after[1] if after[1].inspect != before[1]
  fx["stdout"] = buffer.string if buffer && !buffer.string.empty?
  [fx, { "args_after" => after[0], "kwargs_after" => after[1] }]
end

def required_count(method)
  method.parameters.take_while { |kind, _| kind == :req }.size
end

def call(c)
  recv, name = TARGETS.fetch(c["fn"])
  # A copy: a String the call changes in place must not change the case that is written next.
  args = Marshal.load(Marshal.dump(c["args"] || []))
  keep = required_count(Object.const_get(recv).method(name))
  args.pop while args.size > keep && args.last.is_a?(Hash) && args.last.key?("$undefined")
  args = RustAnythingCodec.dec(args)
  kwargs = RustAnythingCodec.dec(Marshal.load(Marshal.dump(c["kwargs"] || {}))).transform_keys(&:to_sym)
  before = [RustAnythingCodec.enc(args).inspect, RustAnythingCodec.enc(kwargs).inspect]
  buffer = StringIO.new
  saved = $stdout
  begin
    $stdout = buffer
    result = { "ok" => RustAnythingCodec.enc(Object.const_get(recv).public_send(name, *args, **kwargs)) }
  rescue StandardError, ScriptError => e
    result = { "error" => e.message, "error_type" => e.class.name }
  ensure
    $stdout = saved
  end
  result["fx"], result["now"] = effects_of(args, kwargs, before, buffer)
  result
rescue StandardError, ScriptError => e
  { "error" => e.message, "error_type" => e.class.name }
end

# JSON to compare: with object keys sorted when `record --ignore-key-order` asked.
def canonical(v)
  JSON.generate(ENV["RUST_ANYTHING_KEY_ORDER"] == "sort" ? sorted(v) : v)
end

def sorted(v)
  case v
  when Hash then v.keys.sort_by(&:to_s).map { |k| [k, sorted(v[k])] }.to_h
  when Array then v.map { |x| sorted(x) }
  else v
  end
end

def same?(expected, got)
  return false if got["error"].to_s.start_with?("Rust panic:")
  if expected.key?("error")
    return got.key?("error") && expected["error_type"] == got["error_type"] &&
           (ENV["RUST_ANYTHING_MESSAGES"] != "1" || expected["error"] == got["error"])
  end

  !got.key?("error") && canonical(expected["ok"]) == canonical(got["ok"])
end

def wrapper_error(fn_name, wrapper)
  return nil if wrapper.nil? || wrapper.empty?

  recv, name = TARGETS.fetch(fn_name)
  loc = Object.const_get(recv).method(name).source_location&.first
  return nil if loc && File.realpath(loc) == File.realpath(wrapper)

  { "error" => "wrapper did not override #{recv}.#{name} (got #{loc.inspect}, expected #{wrapper.inspect})", "error_type" => "RuntimeError" }
rescue KeyError, NameError, SystemCallError => e
  { "error" => e.message, "error_type" => e.class.name }
end

case mode
when "record"
  progress = ENV["RUST_ANYTHING_PROGRESS"]
  File.open(out_path, "w") do |out|
    JSON.parse(File.read(cases_path)).each_with_index do |c, index|
      File.open(progress, "a") { |p| p.puts(index) } if progress
      line = { "fn" => c["fn"], "args" => c["args"] }
      line["kwargs"] = c["kwargs"] if c["kwargs"]
      result = call(c)
      fx = result.delete("fx")
      result.delete("now")
      line.merge!(result)
      # `post`: this line holds what the call changed and printed, so the port is compared on both.
      line["post"] = true
      line.merge!(fx) if fx
      begin
        out.puts(JSON.generate(line))
        out.flush
      rescue JSON::GeneratorError, Encoding::UndefinedConversionError
        next
      end
    end
  end
when "diff"
  wrapper = ENV["RUST_ANYTHING_WRAPPER"]
  summary = { "total" => 0, "passed" => 0, "failed" => 0, "missing" => [], "mismatches" => [], "legacy_cases" => 0 }
  # The index of each case as it starts, for the watchdog that stops a port looping on one.
  progress = ENV["RUST_ANYTHING_PROGRESS"] && File.open(ENV["RUST_ANYTHING_PROGRESS"], "a")
  progress&.sync = true
  recorded.each_with_index do |c, index|
    progress&.puts(index)
    summary["total"] += 1
    expected = c.slice("ok", "error", "error_type")
    mismatch = wrapper_error(c["fn"], wrapper)
    got = mismatch || call(c)
    fx = got.delete("fx") || {}
    now = got.delete("now") || {}
    effects_ok = true
    if c["post"] && mismatch.nil?
      wanted = c.slice("args_after", "kwargs_after", "stdout")
      expected.merge!(wanted)
      got.merge!(fx)
      wanted.each_key { |k| got[k] = now[k] if !got.key?(k) && now.key?(k) }
      got["stdout"] = "" if wanted.key?("stdout") && !got.key?("stdout")
      effects_ok = %w[args_after kwargs_after stdout].all? { |k| canonical(wanted[k]) == canonical(fx[k]) }
    elsif mismatch.nil?
      summary["legacy_cases"] += 1
    end
    if mismatch.nil? && effects_ok && same?(expected, got)
      summary["passed"] += 1
    else
      summary["failed"] += 1
      shown = c["kwargs"].nil? || c["kwargs"].empty? ? c["args"] : c["args"] + [c["kwargs"]]
      summary["mismatches"] << { "case_number" => summary["total"], "fn" => c["fn"], "args" => shown, "expected" => expected, "actual" => got }
    end
  end
  progress&.puts("end")
  File.write(out_path, JSON.generate(summary))
when "bench"
  groups = lines(cases_path).group_by { |c| c["fn"] }
  result = {}
  groups.each do |name, cases|
    # Arguments are decoded once, the method looked up once: only the calls are timed.
    recv, meth = TARGETS.fetch(name)
    target = Object.const_get(recv).method(meth)
    keep = required_count(target)
    prepared = cases.map do |c|
      args = (c["args"] || []).dup
      args.pop while args.size > keep && args.last.is_a?(Hash) && args.last.key?("$undefined")
      [RustAnythingCodec.dec(args), RustAnythingCodec.dec(c["kwargs"] || {}).transform_keys(&:to_sym)]
    end
    once = lambda do
      prepared.each do |args, kwargs|
        target.call(*args, **kwargs)
      rescue StandardError
        nil
      end
    end
    once.call
    passes = 0
    start = Process.clock_gettime(Process::CLOCK_MONOTONIC)
    loop do
      once.call
      passes += 1
      elapsed = Process.clock_gettime(Process::CLOCK_MONOTONIC) - start
      if elapsed * 1000 >= min_ms.to_i
        result[name] = { "cases" => cases.size, "ns" => elapsed * 1e9 / (passes * cases.size) }
        break
      end
    end
  end
  File.write(out_path, JSON.generate(result))
end
"#;

/// A call whose panic is reported, and whose `Err` is handed back, so the effects before it are kept.
const RUBY_CAUGHT: &str = r#"
/// Runs the port; a panic becomes a RuntimeError, an `Err` comes back for the caller to deliver
/// with what the call changed and printed.
fn caught<T>(ruby: &Ruby, f: impl FnOnce() -> Result<T, String>) -> Result<Result<T, String>, Error> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|panic| {
        let text = panic
            .downcast_ref::<&str>()
            .map(ToString::to_string)
            .or_else(|| panic.downcast_ref::<String>().cloned())
            .unwrap_or_default();
        Error::new(ruby.exception_runtime_error(), format!("Rust panic: {text}"))
    })
}
"#;

/// A Rust value as a Ruby value.
fn to_rb_expr(ty: &str, x: &str) -> String {
    if ty.trim() == "()" {
        "ruby.qnil().as_value()".into()
    } else if via_json(ty) {
        format!("rbconv::to_rb(ruby, &{x})?")
    } else {
        format!("magnus::IntoValue::into_value_with({x}, ruby)")
    }
}

/// The local an argument is read into: `ra0`, `ra1`, ... The name is the generator's, not the
/// port's, so a parameter the caller named cannot take it. A port parameter called `after` used
/// to be the local this binding hands back too, so the answer held the list of changed arguments
/// inside itself; one called `ruby` repeated `&Ruby` and the crate did not compile.
fn binder(index: usize) -> String {
    format!("ra{index}")
}

/// The extension function of a port function that changes arguments or prints, and its
/// registration. It answers `[result, [changed arguments], printed text, error or nil]`.
fn effects_binding(f: &crate::codegen::PortFn) -> (String, String) {
    let visible = f.visible();
    // The sink of what the port prints is the one binder past the caller's arguments.
    let sink = binder(visible.len());
    let mut next = 0;
    let binders: Vec<String> = f
        .params
        .iter()
        .map(|(n, t)| {
            if n == "stdout" && t.trim() == "&mut String" {
                sink.clone()
            } else {
                let name = binder(next);
                next += 1;
                name
            }
        })
        .collect();
    let params: Vec<String> = visible
        .iter()
        .enumerate()
        .map(|(i, (_, t, _))| {
            if via_json(t) {
                format!("{}: magnus::Value", binder(i))
            } else {
                format!("{}: {t}", binder(i))
            }
        })
        .collect();
    let mut body = String::new();
    for (i, (_, t, mutable)) in visible.iter().enumerate() {
        let keyword = if *mutable { "mut " } else { "" };
        if via_json(t) {
            let _ = writeln!(
                body,
                "    let {keyword}{}: {t} = rbconv::arg({}).map_err(|m| error(ruby, m))?;",
                binder(i),
                binder(i)
            );
        } else if *mutable {
            let _ = writeln!(body, "    let mut {} = {};", binder(i), binder(i));
        }
    }
    if f.prints() {
        let _ = writeln!(body, "    let mut {sink} = String::new();");
    }
    let args: Vec<String> = binders
        .iter()
        .zip(&f.params)
        .map(|(b, (_, t))| {
            if t.trim_start().starts_with("&mut ") {
                format!("&mut {b}")
            } else {
                b.clone()
            }
        })
        .collect();
    let call = format!("port::{}({})", f.rust_name, args.join(", "));
    let call = if f.fallible {
        call
    } else {
        format!("Ok::<_, String>({call})")
    };
    let ret = f.ret.trim();
    let _ = writeln!(
        body,
        "    let result = caught(ruby, || {call})?;\n    \
         let (ret, failure): (magnus::Value, Option<String>) = match result {{\n        \
         Ok({}) => ({}, None),\n        Err(e) => (ruby.qnil().as_value(), Some(e)),\n    }};",
        if ret == "()" { "_" } else { "out" },
        to_rb_expr(ret, "out"),
    );
    // The arguments are kept to be handed back: a copy goes to Ruby.
    let after: Vec<String> = visible
        .iter()
        .enumerate()
        .filter(|(_, (_, _, m))| *m)
        .map(|(i, (_, t, _))| {
            if via_json(t) {
                to_rb_expr(t, &binder(i))
            } else {
                to_rb_expr(t, &format!("{}.clone()", binder(i)))
            }
        })
        .collect();
    body.push_str("    let after = ruby.ary_new();\n");
    for expr in &after {
        let _ = writeln!(body, "    after.push({expr})?;");
    }
    let printed = if f.prints() {
        format!("&{sink}")
    } else {
        "\"\"".to_string()
    };
    let _ = writeln!(
        body,
        "    let error = failure.map_or(ruby.qnil().as_value(), |e| ruby.str_new(&e).as_value());\n    \
         Ok(ruby.ary_new_from_values(&[ret, after.as_value(), ruby.str_new({printed}).as_value(), error]).as_value())"
    );
    let rb_name = format!("rb_{}", f.rust_name.trim_start_matches("r#"));
    let ruby_param = if params.is_empty() {
        "ruby: &Ruby".to_string()
    } else {
        format!("ruby: &Ruby, {}", params.join(", "))
    };
    let code = format!(
        "\n/// `{js}`.\nfn {rb_name}({ruby_param}) -> Result<magnus::Value, Error> {{\n{body}}}\n",
        js = f.js_name
    );
    let def = format!(
        "    native.define_module_function(\"{}\", function!({rb_name}, {}))?;",
        f.js_name,
        visible.len()
    );
    (code, def)
}

/// Whether a port type holds `serde_json::Value`: such values convert through `rbconv.rs`;
/// everything else (strings, numbers, booleans, `Vec`, `Option`, `HashMap`) converts directly.
fn via_json(ty: &str) -> bool {
    ty.contains("Value")
}

/// `src/lib.rs` of a Ruby crate: a magnus extension defining `RustAnythingNative<Lib>` with one
/// module function per port function, positional arguments only (the Ruby wrapper keeps the
/// original defaults and keywords).
pub fn lib_rs(m: &Manifest, api: &crate::codegen::PortApi) -> Result<String, String> {
    let lib = m.lib_name();
    let (batches, batch_init) = crate::codegen_batch_native::ruby_rs(m, api)?;
    // `Object` and `method!` serve only the batch classes: a crate without one failed clippy on them.
    let magnus_use = if batches.is_empty() {
        "Error, ExceptionClass, Module, Ruby, function, value::ReprValue"
    } else {
        "Error, ExceptionClass, Module, Object, Ruby, function, method, value::ReprValue"
    };
    let mut out = format!(
        "//! Ruby extension for `{unit}`, generated by rust-anything from `src/port.rs`. Regenerate with\n\
         //! `rust-anything refresh`. Values convert directly between Ruby and Rust: no JSON.\n\n\
         use magnus::{{{magnus_use}}};\n\
         #[allow(unused_imports)]\nuse serde_json::Value;\n\n\
         pub mod port;\nmod rbconv;\n\n\
         /// Resolves a `::`-separated constant path like `\"Textkit::ParseError\"` to an `Exception` subclass.\n\
         fn resolve_exception(ruby: &Ruby, kind: &str) -> Option<ExceptionClass> {{\n    \
         let mut parts = kind.split(\"::\").peekable();\n    \
         let mut cur = ruby.class_object().as_value();\n    \
         let mut first = true;\n    \
         while let Some(part) = parts.next() {{\n        \
         if !part.starts_with(|c: char| c.is_ascii_uppercase())\n            \
         || !part.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')\n        \
         {{\n            \
         return None;\n        \
         }}\n        \
         if parts.peek().is_none() {{\n            \
         let class: ExceptionClass = if first {{\n                \
         cur.funcall(\"const_get\", (part,)).ok()?\n            \
         }} else {{\n                \
         cur.funcall(\"const_get\", (part, false)).ok()?\n            \
         }};\n            \
         let exc = ruby\n                \
         .class_object()\n                \
         .const_get::<_, magnus::Value>(\"Exception\")\n                \
         .ok()?;\n            \
         if class.as_value().funcall::<_, _, Option<bool>>(\"<=\", (exc,)).ok().flatten() != Some(true) {{\n                \
         return None;\n            \
         }}\n            \
         return Some(class);\n        \
         }}\n        \
         cur = if first {{\n            \
         first = false;\n            \
         cur.funcall(\"const_get\", (part,)).ok()?\n        \
         }} else {{\n            \
         cur.funcall(\"const_get\", (part, false)).ok()?\n        \
         }};\n        \
         if magnus::RModule::from_value(cur).is_none()\n            \
         && magnus::RClass::from_value(cur).is_none()\n        \
         {{\n            \
         return None;\n        \
         }}\n    \
         }}\n    \
         None\n\
         }}\n\n\
         /// `Err(\"ArgumentError: message\")` raises that exception class; otherwise a RuntimeError.\n\
         fn error(ruby: &Ruby, message: String) -> Error {{\n    \
         if let Some((kind, text)) = message.split_once(\": \")\n        \
         && let Some(class) = resolve_exception(ruby, kind)\n    \
         {{\n        \
         return exception(ruby, class, text).unwrap_or_else(|| Error::new(class, text.to_string()));\n    \
         }}\n    \
         Error::new(ruby.exception_runtime_error(), message)\n\
         }}\n\n\
         /// `class` with exactly `text`: `new(text)` when that keeps it, else allocated and given the\n\
         /// text by `Exception#initialize` alone, so an `initialize` that takes other arguments or\n\
         /// rewrites the message still raises the original's class with the original's message.\n\
         fn exception(ruby: &Ruby, class: ExceptionClass, text: &str) -> Option<Error> {{\n    \
         if let Ok(built) = class.funcall::<_, _, magnus::Value>(\"new\", (text,))\n        \
         && built.funcall::<_, _, bool>(\"is_a?\", (class,)).unwrap_or(false)\n        \
         && built.funcall::<_, _, String>(\"message\", ()).ok().as_deref() == Some(text)\n        \
         && let Some(e) = magnus::Exception::from_value(built)\n    \
         {{\n        \
         return Some(e.into());\n    \
         }}\n    \
         let bare: magnus::Value = class.funcall(\"allocate\", ()).ok()?;\n    \
         let base: magnus::Value = ruby.class_object().const_get(\"Exception\").ok()?;\n    \
         let init: magnus::Value = base.funcall(\"instance_method\", (\"initialize\",)).ok()?;\n    \
         let bound: magnus::Value = init.funcall(\"bind\", (bare,)).ok()?;\n    \
         let _: magnus::Value = bound.funcall(\"call\", (text,)).ok()?;\n    \
         magnus::Exception::from_value(bare).map(Error::from)\n\
         }}\n\n\
         /// Runs the port; a panic becomes a RuntimeError instead of Ruby's uncatchable `fatal`.\n\
         fn guard<T>(ruby: &Ruby, f: impl FnOnce() -> Result<T, String>) -> Result<T, Error> {{\n    \
         match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {{\n        \
         Ok(result) => result.map_err(|m| error(ruby, m)),\n        \
         Err(panic) => {{\n            \
         let text = panic\n                .downcast_ref::<&str>()\n                .map(ToString::to_string)\n                \
         .or_else(|| panic.downcast_ref::<String>().cloned())\n                .unwrap_or_default();\n            \
         Err(Error::new(ruby.exception_runtime_error(), format!(\"Rust panic: {{text}}\")))\n        }}\n    }}\n}}\n",
        unit = m.unit,
    );
    if api
        .functions
        .iter()
        .any(crate::codegen::PortFn::has_effects)
    {
        out.push_str(RUBY_CAUGHT);
    }
    let mut defs = Vec::new();
    for f in &api.functions {
        if f.has_effects() {
            let (code, def) = effects_binding(f);
            out.push_str(&code);
            defs.push(def);
            continue;
        }
        let binders: Vec<String> = (0..f.params.len()).map(binder).collect();
        let params: Vec<String> = f
            .params
            .iter()
            .zip(&binders)
            .map(|((_, t), b)| {
                if via_json(t) {
                    format!("{b}: magnus::Value")
                } else {
                    format!("{b}: {t}")
                }
            })
            .collect();
        let mut body = String::new();
        for (i, (_, t)) in f.params.iter().enumerate() {
            if via_json(t) {
                let _ = writeln!(
                    body,
                    "    let {b}: {t} = rbconv::arg({b}).map_err(|m| error(ruby, m))?;",
                    b = binder(i)
                );
            }
        }
        let args: Vec<&str> = binders.iter().map(String::as_str).collect();
        let call = format!("port::{}({})", f.rust_name, args.join(", "));
        let guarded = if args.is_empty() && f.fallible {
            format!("guard(ruby, port::{})", f.rust_name)
        } else if f.fallible {
            format!("guard(ruby, || {call})")
        } else {
            format!("guard(ruby, || Ok({call}))")
        };
        let (ret, tail) = if f.ret == "()" {
            ("()".to_string(), "")
        } else if via_json(&f.ret) {
            (
                "magnus::Value".to_string(),
                "\n        .and_then(|out| rbconv::to_rb(ruby, &out))",
            )
        } else {
            (f.ret.clone(), "")
        };
        let rb_name = format!("rb_{}", f.rust_name.trim_start_matches("r#"));
        let ruby_param = if params.is_empty() {
            "ruby: &Ruby".to_string()
        } else {
            format!("ruby: &Ruby, {}", params.join(", "))
        };
        let _ = writeln!(
            out,
            "\n/// `{js}`.\nfn {rb_name}({ruby_param}) -> Result<{ret}, Error> {{\n{body}    {guarded}{tail}\n}}",
            js = f.js_name,
        );
        defs.push(format!(
            "    native.define_module_function(\"{}\", function!({rb_name}, {}))?;",
            f.js_name,
            f.params.len()
        ));
    }
    out.push_str(&batches);
    let _ = writeln!(
        out,
        "\n#[magnus::init(name = \"{lib}_native\")]\nfn init(ruby: &Ruby) -> Result<(), Error> {{\n    \
         let native = ruby.define_module(\"RustAnythingNative{camel}\")?;\n{}\n{batch_init}    Ok(())\n}}",
        defs.join("\n"),
        camel = camel(&lib),
    );
    Ok(out)
}

pub fn cargo_toml(m: &Manifest) -> String {
    format!(
        "[package]\nname = \"{}\"\nversion = \"0.1.0\"\nedition = \"2024\"\nrust-version = \"{MIN_RUST}\"\npublish = false\n\
         description = {}\n\n\
         [lib]\ncrate-type = [\"cdylib\", \"rlib\"]\n\n[dependencies]\nmagnus = \"0.8\"\n\
         serde = {{ version = \"1\", features = [\"derive\"] }}\n\
         serde_json = {{ version = \"1\", features = [\"preserve_order\", \"float_roundtrip\"] }}\n\n\
         [profile.release]\nlto = true\n\n[lints.clippy]\nall = {{ level = \"warn\", priority = -1 }}\n\n[lints.rust]\nunused_lifetimes = \"warn\"\ntrivial_numeric_casts = \"warn\"\n",
        m.crate_name,
        crate::codegen::description(m)
    )
}

/// `src/rbconv.rs`: Ruby values to `serde_json::Value` and back, with the markers recorded
/// cases use (`$num`, `$sym`, `$hash`, `$int`).
pub const RBCONV_RS: &str = r#"//! Ruby values to `serde_json::Value` and back, in Rust. Generated by rust-anything.

// Ports without dynamic values use only some of these.
#![allow(dead_code)]

use magnus::{Float, Integer, RArray, RHash, RString, Ruby, Symbol, value::ReprValue};
use serde_json::{Map, Value, json};

/// A Ruby value as JSON.
pub fn from_rb(v: magnus::Value) -> Result<Value, String> {
    let ruby = Ruby::get().map_err(|e| e.to_string())?;
    if v.is_nil() {
        return Ok(Value::Null);
    }
    if v.is_kind_of(ruby.class_true_class()) {
        return Ok(Value::Bool(true));
    }
    if v.is_kind_of(ruby.class_false_class()) {
        return Ok(Value::Bool(false));
    }
    if let Some(i) = Integer::from_value(v) {
        return Ok(match i.to_i64() {
            Ok(n) => json!(n),
            Err(_) => json!({"$int": v.funcall::<_, _, String>("to_s", ()).map_err(|e| e.to_string())?}),
        });
    }
    if let Some(f) = Float::from_value(v) {
        let x = f.to_f64();
        return Ok(if x.is_nan() {
            json!({"$num": "NaN"})
        } else if x.is_infinite() {
            json!({"$num": if x > 0.0 { "Infinity" } else { "-Infinity" }})
        } else if x == 0.0 && x.is_sign_negative() {
            json!({"$num": "-0"})
        } else {
            json!(x)
        });
    }
    if let Some(s) = RString::from_value(v) {
        return s.to_string().map(Value::String).map_err(|e| e.to_string());
    }
    if let Some(s) = Symbol::from_value(v) {
        return Ok(json!({"$sym": s.name().map_err(|e| e.to_string())?}));
    }
    if let Some(a) = RArray::from_value(v) {
        let mut out = Vec::with_capacity(a.len());
        for item in a.into_iter() {
            out.push(from_rb(item)?);
        }
        return Ok(Value::Array(out));
    }
    if let Some(h) = RHash::from_value(v) {
        let mut map = Map::new();
        let mut pairs = Vec::new();
        let mut string_keys = true;
        h.foreach(|k: magnus::Value, x: magnus::Value| {
            let value = from_rb(x).map_err(|e| magnus::Error::new(ruby.exception_type_error(), e))?;
            match RString::from_value(k) {
                Some(s) => {
                    let key = s.to_string()?;
                    pairs.push(json!([key.clone(), value.clone()]));
                    map.insert(key, value);
                }
                None => {
                    string_keys = false;
                    let key = from_rb(k).map_err(|e| magnus::Error::new(ruby.exception_type_error(), e))?;
                    pairs.push(json!([key, value]));
                }
            }
            Ok(magnus::r_hash::ForEach::Continue)
        })
        .map_err(|e| e.to_string())?;
        return Ok(if string_keys { Value::Object(map) } else { json!({"$hash": pairs}) });
    }
    Err(format!("TypeError: unsupported argument {}", v.class().inspect()))
}

/// A Ruby argument as the port's parameter type.
pub fn arg<T: serde::de::DeserializeOwned>(v: magnus::Value) -> Result<T, String> {
    serde_json::from_value(from_rb(v)?).map_err(|e| format!("TypeError: {e}"))
}

/// A port result as a Ruby value.
pub fn to_rb<T: serde::Serialize>(ruby: &Ruby, out: &T) -> Result<magnus::Value, magnus::Error> {
    let value = serde_json::to_value(out).map_err(|e| magnus::Error::new(ruby.exception_type_error(), e.to_string()))?;
    value_to_rb(ruby, &value)
}

fn value_to_rb(ruby: &Ruby, v: &Value) -> Result<magnus::Value, magnus::Error> {
    Ok(match v {
        Value::Null => ruby.qnil().as_value(),
        Value::Bool(true) => ruby.qtrue().as_value(),
        Value::Bool(false) => ruby.qfalse().as_value(),
        Value::Number(n) => match (n.as_i64(), n.as_u64()) {
            (Some(i), _) => ruby.integer_from_i64(i).as_value(),
            (None, Some(u)) => ruby.integer_from_u64(u).as_value(),
            _ => ruby.float_from_f64(n.as_f64().unwrap_or(f64::NAN)).as_value(),
        },
        Value::String(s) => ruby.str_new(s).as_value(),
        Value::Array(items) => {
            let array = ruby.ary_new_capa(items.len());
            for item in items {
                array.push(value_to_rb(ruby, item)?)?;
            }
            array.as_value()
        }
        Value::Object(o) if o.len() == 1 && o.keys().next().is_some_and(|k| k.starts_with('$')) => {
            let (key, inner) = o.iter().next().expect("one entry");
            match key.as_str() {
                "$num" => ruby
                    .float_from_f64(match inner.as_str() {
                        Some("Infinity") => f64::INFINITY,
                        Some("-Infinity") => f64::NEG_INFINITY,
                        Some("-0") => -0.0,
                        _ => f64::NAN,
                    })
                    .as_value(),
                "$sym" => ruby.to_symbol(inner.as_str().unwrap_or_default()).as_value(),
                "$int" => ruby.str_new(inner.as_str().unwrap_or("0")).funcall("to_i", ())?,
                "$hash" => {
                    let hash = ruby.hash_new();
                    for pair in inner.as_array().map(Vec::as_slice).unwrap_or_default() {
                        if let Some([k, x]) = pair.as_array().map(Vec::as_slice) {
                            hash.aset(value_to_rb(ruby, k)?, value_to_rb(ruby, x)?)?;
                        }
                    }
                    hash.as_value()
                }
                _ => {
                    let hash = ruby.hash_new();
                    hash.aset(ruby.str_new(key), value_to_rb(ruby, inner)?)?;
                    hash.as_value()
                }
            }
        }
        Value::Object(o) => {
            let hash = ruby.hash_new();
            for (k, x) in o {
                hash.aset(ruby.str_new(k), value_to_rb(ruby, x)?)?;
            }
            hash.as_value()
        }
    })
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_shadow_loaded_during_a_call_keeps_the_shared_stdout() {
        if std::process::Command::new("ruby")
            .arg("--version")
            .output()
            .is_err()
        {
            return;
        }
        let dir = crate::app::temp_dir("ruby-stdout-once").unwrap();
        let helper = dir.join("helper.rb");
        std::fs::write(&helper, STDOUT_RB).unwrap();
        let script = "require 'stringio'\nload ARGV[0]\nreal = $stdout\n\
                      RustAnythingStdout.printed(StringIO.new, false) { load ARGV[0] }\n\
                      exit($stdout.equal?(real) ? 0 : 1)\n";
        let status = std::process::Command::new("ruby")
            .args(["-W0", "-e", script])
            .arg(&helper)
            .status()
            .unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(status.success(), "$stdout was left on the proxy");
    }

    #[test]
    fn effects_raise_the_class_with_the_message_whatever_its_initialize_takes() {
        if std::process::Command::new("ruby")
            .arg("--version")
            .output()
            .is_err()
        {
            return;
        }
        let script = format!(
            "{EFFECTS_RB}\nmodule Guard\n  class NotFound < StandardError\n    def initialize(id)\n      super(\"record #{{id}} not found\")\n    end\n  end\n\n  \
             class Pair < StandardError\n    def initialize(a, b)\n      super(\"#{{a}}/#{{b}}\")\n    end\n  end\nend\n\
             [\"Guard::NotFound: record 7 not found\", \"Guard::Pair: x/8\", \"ArgumentError: bad\", \"Nope: x\", \"plain\"].each do |f|\n  \
             begin\n    RustAnythingEffects.finish(\"\", f)\n  rescue StandardError => e\n    puts \"#{{e.class}}|#{{e.message}}\"\n  end\nend\n"
        );
        let out = std::process::Command::new("ruby")
            .args(["-W0", "-e", &script])
            .output()
            .unwrap();
        assert_eq!(
            String::from_utf8_lossy(&out.stdout),
            "Guard::NotFound|record 7 not found\nGuard::Pair|x/8\nArgumentError|bad\nRuntimeError|Nope: x\nRuntimeError|plain\n",
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    #[test]
    fn lib_rs_resolves_namespaced_ruby_exceptions() {
        let m = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: std::path::PathBuf::new(),
            root_written: None,
            unit: "lib/textkit/nums.rb".into(),
            language: crate::lang::Lang::Ruby,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "textkit-rs".into(),
            exports: Vec::new(),
            classes: Vec::new(),
            js_only: Vec::new(),
            batches: Vec::new(),
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        let rs = lib_rs(&m, &crate::codegen::PortApi::default()).unwrap();
        assert!(rs.contains("fn resolve_exception("), "{rs}");
        assert!(rs.contains("split(\"::\")"), "{rs}");
        assert!(rs.contains("value::ReprValue"), "{rs}");
        assert!(rs.contains("const_get\", (part, false)"), "{rs}");
        assert!(
            rs.contains("return exception(ruby, class, text).unwrap_or_else(")
                && rs.contains("class.funcall(\"allocate\", ())")
                && rs.contains("base.funcall(\"instance_method\", (\"initialize\",))"),
            "{rs}"
        );
        // No batch class: `Object` and `method` would be unused imports and fail clippy.
        assert!(
            rs.contains(
                "use magnus::{Error, ExceptionClass, Module, Ruby, function, value::ReprValue};"
            ),
            "{rs}"
        );
    }

    #[test]
    fn a_multiline_string_default_keeps_its_bytes_in_the_wrapper() {
        let m = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: std::path::PathBuf::new(),
            root_written: None,
            unit: "lib/text.rb".into(),
            language: crate::lang::Lang::Ruby,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "text-rs".into(),
            exports: crate::lang::ruby::exports(
                "lib/text.rb",
                "module Text\n  def self.banner(title = \"Title\nUnderline\")\n    title\n  end\nend\n",
            ),
            classes: Vec::new(),
            js_only: Vec::new(),
            batches: Vec::new(),
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        assert_eq!(m.exports.len(), 1, "{:?}", m.exports);
        let rb = module_functions(&m, "text", &crate::codegen::PortApi::default());
        // The wrapper indents its own lines, never the continuation line of a copied default.
        assert!(
            rb.contains("  def banner(title = \"Title\nUnderline\")\n"),
            "{rb}"
        );
        assert!(!rb.contains("\n  Underline"), "{rb}");
    }

    #[test]
    fn the_shadow_module_indents_each_prepend_block_with_two_spaces() {
        let param = |name: &str| crate::ts::exports::Param {
            name: name.into(),
            ..Default::default()
        };
        let m = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: std::path::PathBuf::new(),
            root_written: None,
            unit: "lib/tiny/calc.rb".into(),
            language: crate::lang::Lang::Ruby,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "tiny-rs".into(),
            exports: vec![crate::ts::exports::ExportedFn {
                name: "add".into(),
                prototype: Some("Tiny::Calc.add(a, b)".into()),
                params: vec![param("a"), param("b")],
                ..Default::default()
            }],
            classes: Vec::new(),
            js_only: Vec::new(),
            batches: Vec::new(),
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        let rb = shadow(&m, &format!("{}_native", m.lib_name()));
        let start = rb.find("Tiny::Calc.singleton_class.prepend").unwrap();
        let block = &rb[start..rb[start..].find("\nend)\n").map(|i| start + i + 5).unwrap()];
        let expected = "\
Tiny::Calc.singleton_class.prepend(Module.new do
  def add(a, b)
    return RustAnythingNativeTinyRs.add(a, b) if RustAnythingShadow::MODE == \"new\"

    ra_raised = nil
    begin
      ra_expected = super
    rescue StandardError => e
      ra_raised = e
    end
    unless RustAnythingShadow::MODE == \"old\"
      ra_actual = begin
        RustAnythingNativeTinyRs.add(a, b)
      rescue StandardError => e
        e
      end
      ra_want = ra_raised ? RustAnythingShadow.error(ra_raised) : ra_expected
      ra_got = ra_actual.is_a?(Exception) ? RustAnythingShadow.error(ra_actual) : ra_actual
      RustAnythingShadow.compare(\"Tiny::Calc.add\", ra_want, ra_got)
    end
    raise ra_raised if ra_raised

    ra_expected
  end
end)";
        assert_eq!(block, expected);
    }

    #[test]
    fn the_shadow_calls_the_original_with_parameters_named_like_its_locals() {
        let param = |name: &str| crate::ts::exports::Param {
            name: name.into(),
            ..Default::default()
        };
        let m = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: std::path::PathBuf::new(),
            root_written: None,
            unit: "lib/check.rb".into(),
            language: crate::lang::Lang::Ruby,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "check-rs".into(),
            exports: vec![
                crate::ts::exports::ExportedFn {
                    name: "report".into(),
                    prototype: Some("Check.report(expected, actual)".into()),
                    params: vec![param("expected"), param("actual")],
                    prints: true,
                    ..Default::default()
                },
                crate::ts::exports::ExportedFn {
                    name: "seen".into(),
                    prototype: Some("Check.seen(copies, printed, raised)".into()),
                    params: vec![param("copies"), param("printed"), param("raised")],
                    prints: true,
                    ..Default::default()
                },
                crate::ts::exports::ExportedFn {
                    name: "near".into(),
                    prototype: Some("Check.near(expected, actual)".into()),
                    params: vec![param("expected"), param("actual")],
                    ..Default::default()
                },
            ],
            classes: Vec::new(),
            js_only: Vec::new(),
            batches: Vec::new(),
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        let rb = shadow(&m, "check_native");
        let report = &rb[rb.find("def report(").unwrap()..];
        let report = &report[..report.find("super").unwrap()];
        for local in ["expected", "actual", "copies", "printed", "raised"] {
            assert!(!report.contains(&format!("\n    {local} =")), "{report}");
        }
        if !have_ruby() {
            return;
        }
        let dir = std::env::temp_dir().join(format!(
            "rust-anything-ruby-shadow-locals-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("check.rb"),
            "module Check\n  def self.report(expected, actual)\n    puts \"want #{expected}, got #{actual}\"\n    \
             expected == actual\n  end\n\n  def self.seen(copies, printed, raised)\n    puts copies\n    \
             [copies, printed, raised]\n  end\n\n  def self.near(expected, actual)\n    expected - actual\n  end\nend\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("check_native.rb"),
            "module RustAnythingNativeCheckRs\n  def self.report(expected, actual)\n    \
             [expected == actual, [], \"want #{expected}, got #{actual}\\n\", nil]\n  end\n\n  \
             def self.seen(copies, printed, raised)\n    [[copies, printed, raised], [], \"#{copies}\\n\", nil]\n  end\n\n  \
             def self.near(expected, actual)\n    expected - actual\n  end\nend\n",
        )
        .unwrap();
        std::fs::write(dir.join("check_shadow.rb"), &rb).unwrap();
        for mode in ["old", "shadow"] {
            let out = std::process::Command::new("ruby")
                .args([
                    "-e",
                    "require ARGV[0]\nrequire ARGV[1]\np Check.report(1, 1)\np Check.seen(1, 2, 3)\n\
                     p Check.near(5, 2)\np RustAnythingShadow.mismatches\n",
                ])
                .arg(dir.join("check.rb"))
                .arg(dir.join("check_shadow.rb"))
                .env("RUST_ANYTHING_MODE", mode)
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
            assert_eq!(
                String::from_utf8_lossy(&out.stdout),
                "want 1, got 1\ntrue\n1\n[1, 2, 3]\n3\n0\n",
                "{mode}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn shadow_locals_never_take_a_parameter_name() {
        let param = |name: &str| crate::ts::exports::Param {
            name: name.into(),
            ..Default::default()
        };
        let plain_params = ["ra_raised", "ra_expected", "ra_actual", "ra_want", "ra_got"];
        let effect_params = [
            "ra_copies",
            "ra_copies_",
            "ra_printed",
            "ra_raised",
            "ra_expected",
            "want",
            "got",
        ];
        let m = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: std::path::PathBuf::new(),
            root_written: None,
            unit: "lib/check.rb".into(),
            language: crate::lang::Lang::Ruby,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "check-rs".into(),
            exports: vec![
                crate::ts::exports::ExportedFn {
                    name: "plain".into(),
                    prototype: Some(format!("Check.plain({})", plain_params.join(", "))),
                    params: plain_params.iter().map(|n| param(n)).collect(),
                    ..Default::default()
                },
                crate::ts::exports::ExportedFn {
                    name: "loud".into(),
                    prototype: Some(format!("Check.loud({})", effect_params.join(", "))),
                    params: effect_params.iter().map(|n| param(n)).collect(),
                    prints: true,
                    ..Default::default()
                },
            ],
            classes: Vec::new(),
            js_only: Vec::new(),
            batches: Vec::new(),
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        let rb = shadow(&m, "check_native");
        for (fn_name, params) in [("plain", &plain_params[..]), ("loud", &effect_params[..])] {
            let start = rb.find(&format!("def {fn_name}(")).unwrap();
            let end = start + rb[start..].find("\nend)\n").unwrap();
            let block = &rb[start..end];
            for line in block.lines() {
                let trimmed = line.trim();
                if let Some((lhs, _)) = trimmed.split_once(" = ") {
                    assert!(
                        !params.contains(&lhs),
                        "shadow {fn_name} overwrites parameter {lhs}: {line}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_shadow_compares_the_error_class_and_with_messages_the_message() {
        let param = |name: &str| crate::ts::exports::Param {
            name: name.into(),
            ..Default::default()
        };
        let export = |name: &str, prints: bool| crate::ts::exports::ExportedFn {
            name: name.into(),
            prototype: Some(format!("Check.{name}(n)")),
            params: vec![param("n")],
            prints,
            ..Default::default()
        };
        let mut m = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: std::path::PathBuf::new(),
            root_written: None,
            unit: "lib/check.rb".into(),
            language: crate::lang::Lang::Ruby,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "check-rs".into(),
            exports: vec![export("loud", true), export("quiet", false)],
            classes: Vec::new(),
            js_only: Vec::new(),
            batches: Vec::new(),
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        if !have_ruby() {
            return;
        }
        let dir = std::env::temp_dir().join(format!(
            "rust-anything-ruby-shadow-errors-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("check.rb"),
            "module Check\n  class Bad < StandardError; end\n\n  \
             def self.loud(n)\n    puts n\n    raise Bad, \"bad 1\" if n.positive?\n\n    n\n  end\n\n  \
             def self.quiet(n)\n    raise Bad, \"bad 1\" if n.positive?\n\n    n\n  end\nend\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("check_native.rb"),
            "module RustAnythingNativeCheckRs\n  FAILURES = [nil, \"Check::Bad: bad 1\", \"ArgumentError: bad 1\", \"Check::Bad: other\"].freeze\n\n  \
             def self.loud(n)\n    [n, [], \"#{n}\\n\", FAILURES[n]]\n  end\n\n  \
             def self.quiet(n)\n    RustAnythingEffects.finish(\"\", FAILURES[n]) if FAILURES[n]\n\n    n\n  end\nend\n",
        )
        .unwrap();
        for (messages, mismatches) in [(false, "2"), (true, "4")] {
            m.messages = messages;
            std::fs::write(dir.join("check_shadow.rb"), shadow(&m, "check_native")).unwrap();
            let out = std::process::Command::new("ruby")
                .args([
                    "-e",
                    "require ARGV[0]\nrequire ARGV[1]\n$stdout = StringIO.new\n\
                     (0..3).each do |n|\n  %i[loud quiet].each do |f|\n    Check.public_send(f, n)\n  rescue Check::Bad\n    nil\n  end\nend\n\
                     $stdout = STDOUT\np RustAnythingShadow.mismatches\n",
                ])
                .arg(dir.join("check.rb"))
                .arg(dir.join("check_shadow.rb"))
                .output()
                .unwrap();
            assert_eq!(
                String::from_utf8_lossy(&out.stdout).trim(),
                mismatches,
                "messages {messages}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn run_shadow(name: &str, script: &str) -> serde_json::Value {
        let param = |name: &str| crate::ts::exports::Param {
            name: name.into(),
            ..Default::default()
        };
        let m = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: std::path::PathBuf::new(),
            root_written: None,
            unit: "tiny.rb".into(),
            language: crate::lang::Lang::Ruby,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "tiny-rs".into(),
            exports: vec![
                crate::ts::exports::ExportedFn {
                    name: "digest".into(),
                    prototype: Some("Tiny.digest(s)".into()),
                    params: vec![param("s")],
                    ..Default::default()
                },
                crate::ts::exports::ExportedFn {
                    name: "log_line".into(),
                    prototype: Some("Tiny.log_line(msg)".into()),
                    params: vec![param("msg")],
                    prints: true,
                    ..Default::default()
                },
            ],
            classes: Vec::new(),
            js_only: Vec::new(),
            batches: Vec::new(),
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        let dir = std::env::temp_dir().join(format!(
            "rust-anything-ruby-shadow-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("tiny.rb"),
            "module Tiny\n  GATES = {}\n\n  def self.digest(s)\n    s\n  end\n\n  def self.log_line(msg)\n    puts msg\n    \
             if (gate = GATES[msg])\n      gate[0].push(true)\n      gate[1].pop\n    end\n    msg.size\n  end\nend\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("tiny_native.rb"),
            "module RustAnythingNativeTinyRs\n  def self.digest(s)\n    s\n  end\n\n  \
             def self.log_line(msg)\n    [msg.size, [], \"#{msg}\\n\", nil]\n  end\nend\n",
        )
        .unwrap();
        std::fs::write(dir.join("tiny_shadow.rb"), shadow(&m, "tiny_native")).unwrap();
        let out = std::process::Command::new("ruby")
            .args(["-e", script])
            .arg(dir.join("tiny.rb"))
            .arg(dir.join("tiny_shadow.rb"))
            .env_remove("RUST_ANYTHING_MODE")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let _ = std::fs::remove_dir_all(&dir);
        let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        serde_json::from_str(stdout.lines().last().unwrap_or_default()).unwrap()
    }

    fn have_ruby() -> bool {
        std::process::Command::new("ruby")
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success())
    }

    /// A port that changes its first argument, called once `after` and once `xs`: the wrapper and
    /// the shadow must reach the caller's own array through both names.
    #[test]
    fn a_mutable_argument_called_after_still_reaches_the_caller() {
        if !have_ruby() {
            return;
        }
        let changed = |name: &str, arg: &str, prototype: &str| crate::ts::exports::ExportedFn {
            name: name.into(),
            prototype: Some(prototype.into()),
            params: vec![
                crate::ts::exports::Param {
                    name: arg.into(),
                    ..Default::default()
                },
                crate::ts::exports::Param {
                    name: "word".into(),
                    ..Default::default()
                },
            ],
            mutates: vec![arg.into()],
            ..Default::default()
        };
        let m = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: std::path::PathBuf::new(),
            root_written: None,
            unit: "lib/raft/".into(),
            language: crate::lang::Lang::Ruby,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "raft-rs".into(),
            exports: vec![
                changed("append", "after", "Raft::Words.append(after, word)"),
                changed("push_word", "xs", "Raft::Words.push_word(xs, word)"),
            ],
            classes: Vec::new(),
            js_only: Vec::new(),
            batches: Vec::new(),
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        let api = crate::codegen::parse_port(
            "/// Port of `Raft::Words.append`.\npub fn append(after: &mut Vec<String>, word: String) -> \
             Result<Vec<String>, String> {\n    Ok(after.clone())\n}\n\n\
             /// Port of `Raft::Words.push_word`.\npub fn push_word(xs: &mut Vec<String>, word: String) -> \
             Result<Vec<String>, String> {\n    Ok(xs.clone())\n}\n",
        );
        let dir = crate::app::temp_dir("ruby-mutable-argument").unwrap();
        // The extension's answer, `[result, [changed arguments], printed text, error]`, with the
        // result and the changed argument two objects, as magnus hands them over.
        std::fs::write(
            dir.join("raft_rs_native.rb"),
            "module RustAnythingNativeRaftRs\n  module_function\n\n  \
             def append(after, word)\n    fresh = after + [word]\n    [fresh, [fresh.dup], \"\", nil]\n  end\n\n  \
             def push_word(xs, word)\n    fresh = xs + [word]\n    [fresh, [fresh.dup], \"\", nil]\n  end\nend\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("words.rb"),
            "module Raft\n  module Words\n    module_function\n\n    \
             def append(after, word)\n      after << word\n    end\n\n    \
             def push_word(xs, word)\n      xs << word\n    end\n  end\nend\n",
        )
        .unwrap();
        std::fs::write(dir.join("raft_rs.rb"), wrapper(&m, &api).unwrap()).unwrap();
        std::fs::write(dir.join("raft_rs_shadow.rb"), shadow(&m, "raft_rs_native")).unwrap();
        let run = |script: &str, files: &[&str]| {
            let out = std::process::Command::new("ruby")
                .args(["-W0", "-e", script])
                .args(files.iter().map(|f| dir.join(f)))
                .env_remove("RUST_ANYTHING_MODE")
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
            serde_json::from_str::<serde_json::Value>(String::from_utf8_lossy(&out.stdout).trim())
                .unwrap()
        };
        // Both calls, on a fresh array each: the original and the extension change the array the
        // caller passed, not a copy of the answer.
        let body = "a = [\"a\"]\nret = Raft::Words.append(a, \"b\")\n\
                    x = [\"a\"]\nret2 = Raft::Words.push_word(x, \"b\")\n\
                    out = {\"append\" => ret, \"after\" => a, \"push_word\" => ret2, \"xs\" => x}\n";
        // The wrapper over the extension: the caller's own array holds the change.
        assert_eq!(
            run(
                &format!("require \"json\"\nrequire ARGV[0]\n{body}puts JSON.generate(out)\n"),
                &["raft_rs.rb"],
            ),
            serde_json::json!({
                "append": ["a", "b"], "after": ["a", "b"],
                "push_word": ["a", "b"], "xs": ["a", "b"],
            })
        );
        // The shadow runs the original and the port side by side: they agree on both.
        assert_eq!(
            run(
                &format!(
                    "require \"json\"\nrequire ARGV[0]\nrequire ARGV[1]\n{body}\
                     puts JSON.generate(out.merge(\"calls\" => RustAnythingShadow.calls, \
                     \"mismatches\" => RustAnythingShadow.mismatches))\n"
                ),
                &["words.rb", "raft_rs_shadow.rb"],
            ),
            serde_json::json!({
                "append": ["a", "b"], "after": ["a", "b"],
                "push_word": ["a", "b"], "xs": ["a", "b"],
                "calls": 2, "mismatches": 0,
            })
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_shadow_hands_back_a_binary_result() {
        if !have_ruby() {
            return;
        }
        let out = run_shadow(
            "binary",
            "require \"json\"\nrequire ARGV[0]\nrequire ARGV[1]\n\
             value = \"\\xff\\x00\\x10\".b\n\
             got = begin\n  Tiny.digest(value) == value\nrescue Exception => e\n  e.class.name\nend\n\
             puts JSON.generate(\"got\" => got, \"calls\" => RustAnythingShadow.calls)\n",
        );
        assert_eq!(out, serde_json::json!({ "got": true, "calls": 1 }));
    }

    #[test]
    fn shadow_calls_on_two_threads_leave_stdout_to_the_app() {
        if !have_ruby() {
            return;
        }
        let out = run_shadow(
            "threads",
            "require \"json\"\nrequire \"stringio\"\n\
             real = StringIO.new\n$stdout = real\n\
             require ARGV[0]\nrequire ARGV[1]\n\
             gates = { \"a\" => [Queue.new, Queue.new], \"b\" => [Queue.new, Queue.new] }\n\
             Tiny::GATES.update(gates)\n\
             a = Thread.new { Tiny.log_line(\"a\") }\ngates[\"a\"][0].pop\n\
             b = Thread.new { Tiny.log_line(\"b\") }\ngates[\"b\"][0].pop\n\
             puts \"app\"\n\
             gates[\"a\"][1].push(true)\na.join\n\
             gates[\"b\"][1].push(true)\nb.join\n\
             restored = $stdout.equal?(real)\nputs \"after\"\n$stdout = STDOUT\n\
             puts JSON.generate(\"restored\" => restored, \"text\" => real.string, \
             \"calls\" => RustAnythingShadow.calls, \"mismatches\" => RustAnythingShadow.mismatches)\n",
        );
        assert_eq!(
            out,
            serde_json::json!({ "restored": true, "text": "a\nb\napp\nafter\n", "calls": 2, "mismatches": 0 })
        );
    }

    #[test]
    fn rbconv_keeps_unsigned_results_above_i64_max_integers() {
        let start = RBCONV_RS.find("fn value_to_rb(").unwrap();
        let body = &RBCONV_RS[start..];
        let unsigned = body.find("as_u64()").expect("a u64 branch");
        let float = body.find("float_from_f64(n.as_f64()").unwrap();
        assert!(unsigned < float, "{body}");
        assert!(body.contains("integer_from_u64"), "{body}");
    }

    #[test]
    fn lib_rs_avoids_redundant_closure_for_zero_arg_fallible_functions() {
        let m = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: std::path::PathBuf::new(),
            root_written: None,
            unit: "lib/ping.rb".into(),
            language: crate::lang::Lang::Ruby,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "ping-rs".into(),
            exports: Vec::new(),
            classes: Vec::new(),
            js_only: Vec::new(),
            batches: Vec::new(),
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        let api = crate::codegen::parse_port(
            "pub fn pong() -> Result<String, String> { Ok(\"pong\".into()) }\n\
             pub fn pure_pong() -> String { \"pong\".into() }\n\
             pub fn echo(s: String) -> Result<String, String> { Ok(s) }\n",
        );
        let rs = lib_rs(&m, &api).unwrap();
        assert!(rs.contains("guard(ruby, port::pong)"), "{rs}");
        assert!(!rs.contains("guard(ruby, || port::pong())"), "{rs}");
        assert!(rs.contains("guard(ruby, || Ok(port::pure_pong()))"), "{rs}");
        assert!(rs.contains("guard(ruby, || port::echo(ra0))"), "{rs}");
    }

    #[test]
    fn an_argument_binder_never_takes_the_ports_own_parameter_name() {
        // The binding used to read every argument into a local named after the port's parameter,
        // so a parameter called `after` was also the list of changed arguments (the answer held
        // itself) and one called `ruby` repeated `&Ruby`, so the crate did not compile.
        let m = Manifest {
            proved: Vec::new(),
            schema: String::new(),
            root: std::path::PathBuf::new(),
            root_written: None,
            unit: "lib/shadowkit.rb".into(),
            language: crate::lang::Lang::Ruby,
            kind: crate::bridge::Kind::Ffi,
            crate_name: "shadowkit-rs".into(),
            exports: Vec::new(),
            classes: Vec::new(),
            js_only: Vec::new(),
            batches: Vec::new(),
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
        };
        let api = crate::codegen::parse_port(
            "pub fn append(after: &mut Vec<String>, word: String) -> Result<i64, String> {\n\
                 after.push(word);\n    Ok(after.len() as i64)\n}\n\
             pub fn ruby(ruby: String, n: i64) -> Result<i64, String> { Ok(n) }\n\
             pub fn result(result: serde_json::Value) -> Result<serde_json::Value, String> { Ok(result) }\n\
             pub fn log(line: String, stdout: &mut String) -> Result<(), String> { Ok(()) }\n",
        );
        let rs = lib_rs(&m, &api).unwrap();
        assert!(
            rs.contains("fn rb_append(ruby: &Ruby, ra0: Vec<String>, ra1: String)"),
            "{rs}"
        );
        assert!(rs.contains("let mut ra0 = ra0;"), "{rs}");
        assert!(rs.contains("port::append(&mut ra0, ra1)"), "{rs}");
        // The answer holds the argument the port changed, never the list it goes into.
        assert!(
            rs.contains("after.push(magnus::IntoValue::into_value_with(ra0.clone(), ruby))?;"),
            "{rs}"
        );
        assert!(
            rs.contains("fn rb_ruby(ruby: &Ruby, ra0: String, ra1: i64)"),
            "{rs}"
        );
        assert!(
            rs.contains("fn rb_result(ruby: &Ruby, ra0: magnus::Value)"),
            "{rs}"
        );
        assert!(
            rs.contains("let ra0: serde_json::Value = rbconv::arg(ra0)"),
            "{rs}"
        );
        // The sink of what the port prints is a binder past the caller's arguments, filled here.
        assert!(
            rs.contains("fn rb_log(ruby: &Ruby, ra0: String) -> Result<magnus::Value, Error>"),
            "{rs}"
        );
        assert!(rs.contains("let mut ra1 = String::new();"), "{rs}");
        assert!(rs.contains("port::log(ra0, &mut ra1)"), "{rs}");
        assert!(rs.contains("ruby.str_new(&ra1)"), "{rs}");
        for name in ["after", "ruby", "result", "word", "line", "n"] {
            assert!(!rs.contains(&format!("let mut {name} = {name};")), "{rs}");
            assert!(!rs.contains(&format!("{name}: Vec<String>")), "{rs}");
            assert!(!rs.contains(&format!("{name}: magnus::Value")), "{rs}");
            assert!(!rs.contains(&format!("{name}: String, ")), "{rs}");
        }
    }
}
