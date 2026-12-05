//! Integration tests that run `profile` on real Python (cProfile), Node (`--cpu-prof`) and Java
//! (JFR) workloads instead of hand-built profiler fixtures.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, PoisonError};

mod common;

use rust_anything::lang::Lang;
use rust_anything::profile;

// `profile::profile` keys its temp work folder by PID, so serialize calls in this test binary.
static PROFILE_LOCK: Mutex<()> = Mutex::new(());

struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("rust-anything {name} {}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        TempDir(dir)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn python_bin() -> Option<&'static str> {
    for bin in ["python3", "python"] {
        if let Ok(out) = Command::new(bin).arg("--version").output()
            && out.status.success()
            && String::from_utf8_lossy(&out.stdout).starts_with("Python 3.")
        {
            return Some(bin);
        }
    }
    None
}

fn node_24_plus() -> bool {
    let Ok(out) = Command::new("node").arg("--version").output() else {
        return false;
    };
    if !out.status.success() {
        return false;
    }
    let ver = String::from_utf8_lossy(&out.stdout);
    ver.trim()
        .strip_prefix('v')
        .and_then(|v| v.split('.').next())
        .and_then(|m| m.parse::<u32>().ok())
        .is_some_and(|major| major >= 24)
}

#[test]
fn profile_python_workload_finds_hot_function() {
    let py = python_bin().expect("Python 3 is required for profiling integration tests");
    let tmp = TempDir::new("profile-py");
    std::fs::write(
        tmp.path().join("lib.py"),
        r#"def lev(a: str, b: str) -> int:
    dp = list(range(len(b) + 1))
    for i, ca in enumerate(a, 1):
        prev = dp[0]
        dp[0] = i
        for j, cb in enumerate(b, 1):
            cur = dp[j]
            dp[j] = prev if ca == cb else 1 + min(prev, dp[j], dp[j - 1])
            prev = cur
    return dp[-1]
"#,
    )
    .unwrap();
    std::fs::write(
        tmp.path().join("app.py"),
        r#"from lib import lev

total = 0
for _ in range(3000):
    total += lev("kitten", "sitting")
assert total == 9000
"#,
    )
    .unwrap();

    let _guard = PROFILE_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let cmd = vec![py.to_string(), "app.py".to_string()];
    let report = profile::profile(tmp.path(), &cmd, Some(Lang::Python)).unwrap();
    assert_eq!(report.language, Lang::Python);

    let lev = report
        .hot
        .iter()
        .find(|h| h.name == "lev" && h.file.ends_with("lib.py"))
        .unwrap_or_else(|| panic!("expected `lev` in `lib.py`, got: {:?}", report.hot));
    assert!(
        lev.calls.is_some_and(|c| c >= 3000),
        "expected >= 3000 calls, got {:?}",
        lev.calls
    );
    let md = profile::markdown(&report);
    assert!(
        md.contains("rust-anything bridge"),
        "expected bridge command in markdown:\n{md}"
    );
}

#[test]
fn profile_node_workload_finds_hot_function() {
    if !node_24_plus() {
        return;
    }
    let tmp = TempDir::new("profile-node");
    std::fs::write(
        tmp.path().join("package.json"),
        r#"{"name":"profile-node-test","type":"module"}"#,
    )
    .unwrap();
    std::fs::write(
        tmp.path().join("$lib.js"),
        r#"export function lev(a, b) {
  const dp = Array.from({ length: b.length + 1 }, (_, i) => i);
  for (let i = 1; i <= a.length; i++) {
    let prev = dp[0];
    dp[0] = i;
    for (let j = 1; j <= b.length; j++) {
      const cur = dp[j];
      dp[j] = a[i - 1] === b[j - 1] ? prev : 1 + Math.min(prev, dp[j], dp[j - 1]);
      prev = cur;
    }
  }
  return dp[b.length];
}
"#,
    )
    .unwrap();
    std::fs::write(
        tmp.path().join("app.js"),
        r#"import { lev } from "./$lib.js";

let total = 0;
for (let i = 0; i < 80000; i++) {
  total += lev("kitten", "sitting");
}
if (total !== 240000) throw new Error(`unexpected ${total}`);
"#,
    )
    .unwrap();

    let _guard = PROFILE_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let cmd = vec!["node".to_string(), "app.js".to_string()];
    let report = profile::profile(tmp.path(), &cmd, Some(Lang::Ts)).unwrap();
    assert_eq!(report.language, Lang::Ts);

    let lev = report
        .hot
        .iter()
        .find(|h| h.name == "lev" && h.file.ends_with("$lib.js"))
        .unwrap_or_else(|| panic!("expected `lev` in `$lib.js`, got: {:?}", report.hot));
    assert!(lev.total_ms > 0.0);
    let md = profile::markdown(&report);
    let id = if cfg!(windows) && std::env::var_os("MSYSTEM").is_none() {
        r#"$"lib.js""#
    } else {
        "'$lib.js'"
    };
    assert!(
        md.contains("rust-anything bridge") && md.contains(&format!(" {id}`")),
        "{md}"
    );
}

/// A Java workload: `demo/Hot.java` holds the hot function, `demo/Main.java` drives it. Compiled
/// into `out`, run as `java -cp out demo.Main`.
fn java_workload(dir: &Path, main: &str) {
    let demo = dir.join("demo");
    std::fs::create_dir_all(&demo).unwrap();
    std::fs::write(
        demo.join("Hot.java"),
        r#"package demo;

public class Hot {
    public static int lev(String a, String b) {
        int[] dp = new int[b.length() + 1];
        for (int j = 0; j <= b.length(); j++) dp[j] = j;
        for (int i = 1; i <= a.length(); i++) {
            int prev = dp[0];
            dp[0] = i;
            for (int j = 1; j <= b.length(); j++) {
                int cur = dp[j];
                dp[j] = a.charAt(i - 1) == b.charAt(j - 1)
                    ? prev
                    : 1 + Math.min(prev, Math.min(dp[j], dp[j - 1]));
                prev = cur;
            }
        }
        return dp[b.length()];
    }

    /// About two seconds of work, so JFR's 10 ms sampling sees it.
    public static void spin() {
        long total = 0;
        long end = System.nanoTime() + 2_000_000_000L;
        while (System.nanoTime() < end) {
            for (int i = 0; i < 1000; i++) total += lev("kitten", "sitting");
        }
        if (total <= 0) throw new IllegalStateException("no work");
    }
}
"#,
    )
    .unwrap();
    std::fs::write(demo.join("Main.java"), main).unwrap();
    let status = Command::new("javac")
        .args(["-d", "out", "demo/Hot.java", "demo/Main.java"])
        .current_dir(dir)
        .status()
        .unwrap();
    assert!(status.success(), "javac failed");
}

#[test]
fn profile_java_workload_whose_child_jvm_prints_to_a_pipe() {
    if !common::have("java") || !common::have("javac") {
        return;
    }
    let tmp = TempDir::new("profile-java-probe");
    // Like Gradle reading a JDK's version: run another JVM, which inherits JAVA_TOOL_OPTIONS,
    // and fail when its stdout holds anything but what it printed.
    java_workload(
        tmp.path(),
        r#"package demo;

import java.nio.charset.StandardCharsets;

public class Main {
    public static void main(String[] args) throws Exception {
        if (args.length > 0) {
            System.out.println("probe ok");
            return;
        }
        String java = ProcessHandle.current().info().command().orElse("java");
        Process probe = new ProcessBuilder(
                java, "-cp", System.getProperty("java.class.path"), "demo.Main", "probe")
            .redirectError(ProcessBuilder.Redirect.DISCARD)
            .start();
        String out = new String(probe.getInputStream().readAllBytes(), StandardCharsets.UTF_8);
        if (probe.waitFor() != 0 || !out.strip().equals("probe ok")) {
            System.err.println("unexpected probe output: " + out);
            System.exit(3);
        }
        Hot.spin();
    }
}
"#,
    );

    let _guard = PROFILE_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let cmd: Vec<String> = ["java", "-cp", "out", "demo.Main"]
        .map(String::from)
        .to_vec();
    let report = profile::profile(tmp.path(), &cmd, Some(Lang::Java)).unwrap();
    assert_eq!(report.language, Lang::Java);
    report
        .hot
        .iter()
        .find(|h| (h.name == "lev" || h.name == "spin") && h.file.ends_with("Hot.java"))
        .unwrap_or_else(|| {
            panic!(
                "expected `lev` or `spin` in `Hot.java`, got: {:?}",
                report.hot
            )
        });
}

#[test]
fn profile_java_keeps_the_samples_of_a_child_jvm() {
    if !common::have("java") || !common::have("javac") {
        return;
    }
    let tmp = TempDir::new("profile-java-child");
    java_workload(
        tmp.path(),
        r#"package demo;

public class Main {
    public static void main(String[] args) throws Exception {
        if (args.length > 0) {
            Hot.spin();
            return;
        }
        String java = ProcessHandle.current().info().command().orElse("java");
        Process child = new ProcessBuilder(
                java, "-cp", System.getProperty("java.class.path"), "demo.Main", "work")
            .redirectOutput(ProcessBuilder.Redirect.DISCARD)
            .redirectError(ProcessBuilder.Redirect.DISCARD)
            .start();
        if (child.waitFor() != 0) {
            System.exit(3);
        }
    }
}
"#,
    );

    let _guard = PROFILE_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let cmd: Vec<String> = ["java", "-cp", "out", "demo.Main"]
        .map(String::from)
        .to_vec();
    let report = profile::profile(tmp.path(), &cmd, Some(Lang::Java)).unwrap();
    report
        .hot
        .iter()
        .find(|h| (h.name == "lev" || h.name == "spin") && h.file.ends_with("Hot.java"))
        .unwrap_or_else(|| {
            panic!(
                "expected the child's `Hot.java` work, got: {:?}",
                report.hot
            )
        });
}

#[test]
fn profile_and_go_help_only_list_the_five_profiled_languages() {
    let bin = env!("CARGO_BIN_EXE_rust-anything");
    for sub in ["profile", "go"] {
        let out = std::process::Command::new(bin)
            .args([sub, "--help"])
            .output()
            .unwrap();
        assert!(out.status.success(), "{sub} --help failed");
        let stdout = String::from_utf8_lossy(&out.stdout);
        for lang in ["ts", "python", "go", "java", "ruby"] {
            assert!(
                stdout.contains(lang),
                "{sub} --help missing `{lang}`:\n{stdout}"
            );
        }
        for lang in ["csharp", "php", "kotlin", "powershell", "swift"] {
            assert!(
                !stdout.contains(lang),
                "{sub} --help should not list `{lang}`:\n{stdout}"
            );
        }
    }
}

#[test]
fn go_names_itself_when_the_language_is_not_profiled() {
    let tmp = TempDir::new("go-unsupported-swift");
    std::fs::write(
        tmp.path().join("Package.swift"),
        "// swift-tools-version:5.9\n",
    )
    .unwrap();
    std::fs::write(tmp.path().join("main.swift"), "print(1)\n").unwrap();

    let out = std::process::Command::new(env!("CARGO_BIN_EXE_rust-anything"))
        .args(["go", "--root"])
        .arg(tmp.path())
        .args(["--", "swift", "main.swift"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("`go` does not run Swift workloads yet"),
        "{stderr}"
    );
    assert!(!stderr.contains("`profile` does not run"), "{stderr}");
}

/// Issue #1309: a workload `go` or `profile` cannot run names the subcommand that was run and the
/// repository as it was given, so the suggested command works when copied. The check comes before
/// the workload starts, so neither Python nor Go is needed.
#[test]
fn the_workload_hint_names_the_subcommand_and_the_repository() {
    let tmp = TempDir::new("workload-hint");
    let py = tmp.path().join("py app");
    std::fs::create_dir_all(&py).unwrap();
    std::fs::write(py.join("main.py"), "print(1)\n").unwrap();
    let go = tmp.path().join("goapp");
    std::fs::create_dir_all(&go).unwrap();
    std::fs::write(go.join("go.mod"), "module goapp\n\ngo 1.22\n").unwrap();
    std::fs::write(go.join("main.go"), "package main\n\nfunc main() {}\n").unwrap();

    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_rust-anything"))
            .current_dir(tmp.path())
            .args(args)
            .output()
            .unwrap();
        assert!(!out.status.success(), "{args:?} succeeded");
        String::from_utf8_lossy(&out.stderr).into_owned()
    };
    let py_app = rust_anything::app::cli_path("py app");
    let python = |sub: &str| format!("`rust-anything {sub} {py_app} -- python3 bench.py`");
    let go_test =
        |sub: &str| format!("`rust-anything {sub} goapp -- go test -run XXX -bench . ./pkg`");
    let cases: [(&[&str], String); 5] = [
        (&["go", "py app", "--", "./run.sh"], python("go")),
        (&["go", "--root", "py app", "--", "./run.sh"], python("go")),
        (&["profile", "py app", "--", "./run.sh"], python("profile")),
        (&["go", "goapp", "--", "./run.sh"], go_test("go")),
        (&["profile", "goapp", "--", "./run.sh"], go_test("profile")),
    ];
    for (args, hint) in cases {
        let stderr = run(args);
        assert!(stderr.contains(&hint), "{args:?}: {stderr}");
        if args[0] == "go" {
            assert!(!stderr.contains("rust-anything profile"), "{stderr}");
        }
    }
}

#[test]
fn profile_lang_php_still_names_the_profiler_to_use() {
    let tmp = TempDir::new("profile-lang-php");
    let out = Command::new(env!("CARGO_BIN_EXE_rust-anything"))
        .arg("profile")
        .arg(tmp.path())
        .args(["--lang", "php", "--", "php", "x.php"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("`profile` does not run PHP workloads yet; use SPX"),
        "{stderr}"
    );
}

#[test]
fn profile_lang_c_names_macos_and_linux_profilers() {
    let tmp = TempDir::new("profile-lang-c");
    let out = Command::new(env!("CARGO_BIN_EXE_rust-anything"))
        .arg("profile")
        .arg(tmp.path())
        .args(["--lang", "c", "--", "./main"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("`profile` does not run C workloads yet"),
        "{stderr}"
    );
    assert!(stderr.contains("Instruments"), "{stderr}");
    assert!(stderr.contains("perf record -g"), "{stderr}");
}
