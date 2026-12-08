mod common;

use std::process::Command;

use rust_anything::{bridge, harness};

const SOURCE: &str = "package ctr

import (
\t\"fmt\"
\t\"strconv\"
\t\"strings\"
)

var calls int

func Tag(s string) string {
\tcalls++
\treturn strings.Repeat(s, 300) + \"#\" + strconv.Itoa(calls)
}

func Tags(s string) []string {
\tcalls++
\treturn []string{strings.Repeat(s, 600), strconv.Itoa(calls)}
}

func Shout(s string) int {
\tfmt.Println(s + \"!\")
\treturn len(s)
}
";

const PORT: &str = "#![forbid(unsafe_code)]

use std::sync::atomic::{AtomicI64, Ordering};

static CALLS: AtomicI64 = AtomicI64::new(0);

pub fn tag(s: String) -> Result<String, String> {
    let calls = CALLS.fetch_add(1, Ordering::SeqCst) + 1;
    Ok(format!(\"{}#{calls}\", s.repeat(300)))
}

pub fn tags(s: String) -> Result<Vec<String>, String> {
    let calls = CALLS.fetch_add(1, Ordering::SeqCst) + 1;
    Ok(vec![s.repeat(600), calls.to_string()])
}

pub fn shout(s: String, stdout: &mut String) -> Result<i64, String> {
    stdout.push_str(&format!(\"{s}!\\n\"));
    Ok(i64::try_from(s.len()).unwrap_or(0))
}
";

const APP: &str = "package main

import (
\t\"encoding/json\"
\t\"fmt\"
\t\"os\"
\t\"sync\"

\tport \"rust-anything.local/ctr_rs\"
\tshadow \"rust-anything.local/ctr_rs/shadow\"
)

func main() {
\treal := os.Stdout
\ttags := []string{port.Tag(\"a\")[300:], port.Tag(\"b\")[300:], port.Tags(\"c\")[1], port.Tags(\"d\")[1]}
\tmoved := 0
\tfor round := 0; round < 2000; round++ {
\t\tvar wg sync.WaitGroup
\t\tfor g := 0; g < 2; g++ {
\t\t\twg.Add(1)
\t\t\tgo func() { defer wg.Done(); shadow.Shout(\"x\") }()
\t\t}
\t\twg.Wait()
\t\tif os.Stdout != real {
\t\t\tmoved++
\t\t\tos.Stdout = real
\t\t}
\t}
\tout, _ := json.Marshal(map[string]any{\"tags\": tags, \"moved\": moved, \"calls\": shadow.Calls.Load(), \"mismatches\": shadow.Mismatches.Load()})
\tfmt.Println(string(out))
}
";

#[test]
fn go_ports_run_once_per_call_and_the_shadow_leaves_stdout_alone() {
    let root = std::env::temp_dir().join(format!("rust-anything-go-shadow-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("ctr")).unwrap();
    std::fs::write(root.join("go.mod"), "module example.com/ctr\n\ngo 1.21\n").unwrap();
    std::fs::write(root.join("ctr/ctr.go"), SOURCE).unwrap();
    let out = root.join("rust/ctr-rs");
    bridge::bridge(&bridge::Options {
        root: &root,
        unit: "ctr/",
        kind: None,
        out: Some(out.clone()),
        name: Some("ctr-rs".into()),
        force: false,
        keep: Vec::new(),
        lang: None,
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    })
    .unwrap();
    if !common::have("go") {
        let _ = std::fs::remove_dir_all(&root);
        return;
    }
    if !common::cgo() {
        let _ = std::fs::remove_dir_all(&root);
        return;
    }
    std::fs::write(out.join("src/port.rs"), PORT).unwrap();
    harness::build(&out).unwrap();
    rust_anything::shadow::shadow(&out, None).unwrap();
    let app = root.join("app");
    std::fs::create_dir_all(&app).unwrap();
    let quoted = |p: &std::path::Path| {
        format!(
            "\"{}\"",
            p.display()
                .to_string()
                .replace('\\', "\\\\")
                .replace('"', "\\\"")
        )
    };
    std::fs::write(
        app.join("go.mod"),
        format!(
            "module example.com/app\n\ngo 1.21\n\nrequire (\n\texample.com/ctr v0.0.0\n\trust-anything.local/ctr_rs v0.0.0\n)\n\n\
             replace example.com/ctr => {}\n\nreplace rust-anything.local/ctr_rs => {}\n",
            quoted(&root),
            quoted(&out.join("go"))
        ),
    )
    .unwrap();
    std::fs::write(app.join("main.go"), APP).unwrap();
    let mut run = Command::new("go");
    run.args(["run", "."])
        .current_dir(&app)
        .env("GOWORK", "off")
        .env("GOFLAGS", "-mod=mod")
        .env("CGO_ENABLED", "1")
        .env_remove("RUST_ANYTHING_MODE");
    if cfg!(windows) {
        // Windows finds the port's DLL through `PATH` (`driver_command` in `harness_go` does the
        // same for `diff`), and `go run` builds its binary in a folder of its own.
        let mut path = out.join("target").join("release").into_os_string();
        if let Some(rest) = std::env::var_os("PATH") {
            path.push(";");
            path.push(rest);
        }
        run.env("PATH", path);
    }
    let run = run.output().unwrap();
    let stdout = String::from_utf8_lossy(&run.stdout).into_owned();
    assert!(
        run.status.success(),
        "{stdout}{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let mut lines: Vec<&str> = stdout.lines().collect();
    let summary: serde_json::Value = serde_json::from_str(lines.pop().unwrap()).unwrap();
    assert_eq!(
        summary,
        serde_json::json!({ "tags": ["#1", "#2", "3", "4"], "moved": 0, "calls": 4000, "mismatches": 0 })
    );
    assert_eq!(lines.len(), 4000, "{stdout}");
    assert!(lines.iter().all(|l| *l == "x!"), "{stdout}");
    let _ = std::fs::remove_dir_all(&root);
}
