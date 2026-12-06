//! Every outside program runs with stdin closed, in its own process group, under a time limit.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};

mod drain_io;

const KEEP: usize = 1 << 20;

pub struct Output {
    pub status: ExitStatus,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

impl Output {
    pub fn success(&self) -> bool {
        self.status.success()
    }

    pub fn stdout_text(&self) -> String {
        String::from_utf8_lossy(&self.stdout).into_owned()
    }

    pub fn stderr_text(&self) -> String {
        String::from_utf8_lossy(&self.stderr).into_owned()
    }
}

/// `RUST_ANYTHING_COMMAND_TIMEOUT` seconds when set, else `default`.
pub fn limit(default: Duration) -> Duration {
    std::env::var("RUST_ANYTHING_COMMAND_TIMEOUT")
        .ok()
        .and_then(|v| v.parse::<f64>().ok())
        .and_then(seconds)
        .unwrap_or(default)
}

/// A duration from a number of seconds; `None` when the value cannot be one (not positive, not
/// finite, or too large for `Duration` — a plain conversion panics on `1e20`).
pub fn seconds(v: f64) -> Option<Duration> {
    if !v.is_finite() || v <= 0.0 {
        return None;
    }
    Duration::try_from_secs_f64(v).ok()
}

/// The limit in a message that names it: `1800` for half an hour, `1.5` for 1.5s, `0.3` for
/// 300ms. `as_secs` alone names a limit the variable does not accept (`0` for 0.3s, which
/// `RUST_ANYTHING_COMMAND_TIMEOUT` ignores) or one it was not (`1` for 1.5s).
pub(crate) fn seconds_text(limit: Duration) -> String {
    let (secs, nanos) = (limit.as_secs(), limit.subsec_nanos());
    if nanos == 0 {
        return secs.to_string();
    }
    let mut fraction = format!("{nanos:09}");
    while fraction.ends_with('0') {
        fraction.pop();
    }
    format!("{secs}.{fraction}")
}

pub const TESTS: Duration = Duration::from_secs(30 * 60);
pub const BUILD: Duration = Duration::from_secs(30 * 60);
pub const QUICK: Duration = Duration::from_secs(60);

/// Runs `cmd` and captures its output (the last MiB of each stream).
pub fn output(cmd: &mut Command, default: Duration) -> Result<Output> {
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    let limit = limit(default);
    let (mut child, _tracked) = spawn(cmd)?;
    let out = Drain::start(child.stdout.take(), KEEP);
    let err = Drain::start(child.stderr.take(), KEEP);
    let status = wait(&mut child, cmd, limit)?;
    let grace = Instant::now() + Duration::from_millis(500);
    while !(out.is_finished() && err.is_finished()) && Instant::now() < grace {
        std::thread::sleep(Duration::from_millis(5));
    }
    if !(out.is_finished() && err.is_finished()) {
        kill_group(child.id());
        settle(&[&out, &err]);
    }
    Ok(Output {
        status,
        stdout: out.take(),
        stderr: err.take(),
    })
}

/// Runs `cmd` with the output streams it was given.
pub fn status(cmd: &mut Command, default: Duration) -> Result<ExitStatus> {
    let (mut child, _tracked) = spawn(cmd)?;
    wait(&mut child, cmd, limit(default))
}

/// Runs `cmd` with `input` on its stdin and the output streams it was given (an agent reading
/// its prompt).
pub fn status_with_input(cmd: &mut Command, input: &[u8], default: Duration) -> Result<ExitStatus> {
    let (mut child, _tracked) = spawn_with(cmd, Stdio::piped())?;
    let mut stdin = child.stdin.take().context("no stdin")?;
    let input = input.to_vec();
    let writer = std::thread::spawn(move || {
        use std::io::Write as _;
        let _ = stdin.write_all(&input);
    });
    let status = wait(&mut child, cmd, limit(default));
    let _ = writer.join();
    status
}

fn spawn(cmd: &mut Command) -> Result<(Child, crate::mcp::Tracked)> {
    spawn_with(cmd, Stdio::null())
}

/// A failed launch of an outside command (`Command::spawn` / `Command::output`), kept as a
/// structured error so callers like `gate` can distinguish missing tools and launch failures from
/// compile errors without parsing message text.
#[derive(Debug)]
pub(crate) struct SpawnError {
    pub(crate) program: String,
    pub(crate) missing: bool,
    message: String,
    source: std::io::Error,
}

impl std::fmt::Display for SpawnError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for SpawnError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        (!self.missing).then_some(&self.source)
    }
}

fn effective_env(cmd: &Command, key: &str) -> Option<std::ffi::OsString> {
    let mut overridden = None;
    for (k, v) in cmd.get_envs() {
        let matched = if cfg!(windows) {
            k.to_string_lossy().eq_ignore_ascii_case(key)
        } else {
            k == OsStr::new(key)
        };
        if matched {
            overridden = Some(v);
        }
    }
    match overridden {
        Some(Some(val)) => Some(val.to_os_string()),
        Some(None) => None,
        None => std::env::var_os(key),
    }
}

/// Matches `std::process::Command`'s executable check: exact file path, plus `.exe` on Windows
/// when no extension is given (Rust does not expand `PATHEXT` for `Command::spawn`).
#[cfg(windows)]
fn file_exists_as_executable(path: &Path) -> bool {
    if path.is_file() {
        return true;
    }
    if path.extension().is_none() {
        let mut with_exe = path.as_os_str().to_os_string();
        with_exe.push(".exe");
        return Path::new(&with_exe).is_file();
    }
    false
}

/// Matches `std::process::Command`'s executable check on non-Windows platforms.
#[cfg(not(windows))]
fn file_exists_as_executable(path: &Path) -> bool {
    path.is_file()
}

/// Whether `cmd`'s executable exists at its explicit path or on `cmd`'s effective `PATH`.
/// Used to distinguish a missing executable from `ENOENT` caused by a missing shebang or ELF
/// interpreter on Linux.
fn program_exists(cmd: &Command) -> bool {
    find_program(cmd).is_some()
}

/// Where `cmd`'s executable is: its explicit path, or the first match on its effective `PATH`.
fn find_program(cmd: &Command) -> Option<PathBuf> {
    let program = cmd.get_program();
    let prog_str = program.to_string_lossy();
    let base = cmd
        .get_current_dir()
        .map(Path::to_path_buf)
        .or_else(|| std::env::current_dir().ok());
    if prog_str.contains('/') || prog_str.contains('\\') {
        let path = Path::new(program);
        let path = if path.is_absolute() {
            path.to_path_buf()
        } else {
            base?.join(path)
        };
        return file_exists_as_executable(&path).then_some(path);
    }
    let paths = effective_env(cmd, "PATH")?;
    // On Unix, `Command::spawn` changes into `current_dir` before searching `PATH`; on Windows,
    // `resolve_exe` resolves relative `PATH` entries against the parent's working directory.
    let path_base = if cfg!(windows) {
        std::env::current_dir().ok()
    } else {
        base
    };
    std::env::split_paths(&paths).find_map(|dir| {
        let resolved = if dir.is_absolute() {
            dir
        } else if let Some(cwd) = &path_base {
            cwd.join(dir)
        } else {
            dir
        };
        let path = resolved.join(program);
        file_exists_as_executable(&path).then_some(path)
    })
}

/// Turns a failed `Command::spawn` / `Command::output` into an actionable error.
/// When the program is confirmed absent (`ErrorKind::NotFound` and not found on `PATH`), names it
/// and includes `doctor`'s install command when known instead of the raw OS error.
pub(crate) fn spawn_error(cmd: &Command, what: &str, err: std::io::Error) -> anyhow::Error {
    let program = cmd.get_program().to_string_lossy().into_owned();
    if err.kind() == std::io::ErrorKind::NotFound && cmd.get_current_dir().is_none_or(Path::is_dir)
    {
        if !program_exists(cmd) {
            let message = if program.contains('/') || program.contains('\\') {
                format!("`{program}` not found; run `rust-anything doctor`")
            } else {
                match crate::doctor::missing_command(&program) {
                    Some(install) if install.contains('\n') => format!(
                        "`{program}` not found on PATH; run `rust-anything doctor` or install it:\n{install}"
                    ),
                    Some(install) => format!(
                        "`{program}` not found on PATH; install it with `{install}`, or run `rust-anything doctor`"
                    ),
                    None => format!("`{program}` not found on PATH; run `rust-anything doctor`"),
                }
            };
            return anyhow::Error::new(SpawnError {
                program,
                missing: true,
                message,
                source: err,
            });
        }
        return anyhow::Error::new(SpawnError {
            program,
            missing: false,
            message: format!(
                "running {what} (executable exists, but its interpreter or loader may be missing)"
            ),
            source: err,
        });
    }
    anyhow::Error::new(SpawnError {
        program,
        missing: false,
        message: format!("running {what}"),
        source: err,
    })
}

fn spawn_with(cmd: &mut Command, stdin: Stdio) -> Result<(Child, crate::mcp::Tracked)> {
    if crate::mcp::cancelled() {
        bail!("`{}` was not started: the call was cancelled", shown(cmd));
    }
    cmd.stdin(stdin);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt as _;
        cmd.process_group(0);
    }
    let child = cmd
        .spawn()
        .map_err(|e| spawn_error(cmd, &format!("`{}`", shown(cmd)), e))?;
    let tracked = crate::mcp::track(child.id());
    Ok((child, tracked))
}

/// A stream read to its end on a thread of its own, keeping its last `cap` bytes where they can be
/// taken before the end. Once the `Drain` is taken or dropped, the thread keeps nothing more and
/// a blocked platform stream read is woken so the thread can let go of the stream.
pub(crate) struct Drain {
    thread: std::thread::JoinHandle<()>,
    kept: std::sync::Arc<std::sync::Mutex<Vec<u8>>>,
    cap: usize,
    _stop: StopOnDrop,
}

struct StopOnDrop {
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    signal: Option<drain_io::Stopper>,
}

impl StopOnDrop {
    fn stop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
        if let Some(mut signal) = self.signal.take() {
            signal.signal();
        }
    }
}

impl Drop for StopOnDrop {
    fn drop(&mut self) {
        self.stop();
    }
}

impl Drain {
    pub(crate) fn start(
        stream: Option<impl drain_io::DrainRead + Send + 'static>,
        cap: usize,
    ) -> Drain {
        let kept = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let shared = kept.clone();
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let stopped = stop.clone();
        let interruptible = stream.as_ref().is_some_and(|s| s.interruptible());
        let (signal, wake) = if interruptible {
            match drain_io::channel() {
                Some((signal, wake)) => (Some(signal), Some(wake)),
                None => (None, None),
            }
        } else {
            (None, None)
        };
        let thread = std::thread::spawn(move || {
            let Some(stream) = stream else {
                return;
            };
            drain_io::drain(stream, wake, stopped, shared, cap);
        });
        Drain {
            thread,
            kept,
            cap,
            _stop: StopOnDrop { stop, signal },
        }
    }

    pub(crate) fn is_finished(&self) -> bool {
        self.thread.is_finished()
    }

    /// Everything, once the stream ended.
    pub(crate) fn finish(self) -> Vec<u8> {
        let _ = self.thread.join();
        Self::last(&self.kept, self.cap)
    }

    /// What was read so far: everything, once the stream ended.
    pub(crate) fn take(mut self) -> Vec<u8> {
        self._stop.stop();
        Self::last(&self.kept, self.cap)
    }

    fn last(kept: &std::sync::Mutex<Vec<u8>>, cap: usize) -> Vec<u8> {
        let mut kept = kept
            .lock()
            .map(|mut k| std::mem::take(&mut *k))
            .unwrap_or_default();
        if kept.len() > cap {
            kept.drain(..kept.len() - cap);
        }
        kept
    }
}

/// Waits a moment for `drains` to see the end of their streams.
pub(crate) fn settle(drains: &[&Drain]) {
    let until = Instant::now() + Duration::from_millis(200);
    while drains.iter().any(|d| !d.is_finished()) && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn wait(child: &mut Child, cmd: &Command, limit: Duration) -> Result<ExitStatus> {
    let start = Instant::now();
    let mut pause = Duration::from_millis(5);
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(status);
        }
        if start.elapsed() > limit {
            kill(child);
            bail!(
                "`{}` was still running after {}s and was stopped (set RUST_ANYTHING_COMMAND_TIMEOUT to allow longer; a test runner in watch mode never ends, so run it once, e.g. `vitest run`)",
                shown(cmd),
                seconds_text(limit)
            );
        }
        std::thread::sleep(pause);
        pause = (pause * 2).min(Duration::from_millis(100));
    }
}

fn kill(child: &mut Child) {
    kill_group(child.id());
    let _ = child.kill();
    let _ = child.wait();
}

/// SIGKILL to the process group `pgid` leads (every program here runs in its own); on Windows,
/// the process `pgid` and its descendants.
pub(crate) fn kill_group(pgid: u32) {
    #[cfg(unix)]
    let _ = Command::new("/bin/kill")
        .args(["-KILL", "--", &format!("-{pgid}")])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    #[cfg(windows)]
    let _ = Command::new("taskkill")
        .args(["/T", "/F", "/PID", &pgid.to_string()])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

fn shown(cmd: &Command) -> String {
    std::iter::once(cmd.get_program())
        .chain(cmd.get_args())
        .map(|a| a.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Where `record --sandbox` and `app record --sandbox` run the original: no network, its
/// repository read-only, and CPU and memory limits. bubblewrap on Linux (the whole file system
/// read-only apart from `scratch` and `writable`), sandbox-exec on macOS (writes refused in the
/// repository only, and no memory limit, which macOS does not enforce).
pub struct Sandbox<'a> {
    /// The original's repository: read, never written.
    pub read_only: &'a Path,
    /// A folder of the run's own it may write to, also its `TMPDIR` on Linux.
    pub scratch: &'a Path,
    /// More folders it may write to (the recording's work folder).
    pub writable: &'a [&'a Path],
    /// Keep loopback open: a server rust-anything sends requests to, or local effect sinks.
    pub loopback: bool,
}

/// The command `doctor` and a missing sandbox tool give to install it.
pub(crate) const SANDBOX_INSTALL: &str = if cfg!(target_os = "macos") {
    "sandbox-exec ships with macOS at /usr/bin/sandbox-exec"
} else {
    "sudo apt install bubblewrap  (or `sudo dnf install bubblewrap`, `sudo pacman -S bubblewrap`)"
};

/// `RUST_ANYTHING_SANDBOX_CPU` seconds of CPU time per process, 600 by default.
fn sandbox_cpu() -> u64 {
    std::env::var("RUST_ANYTHING_SANDBOX_CPU")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|&v| v > 0)
        .unwrap_or(600)
}

/// `RUST_ANYTHING_SANDBOX_MEMORY_MB` of data memory per process, 4096 by default (Linux).
fn sandbox_memory_mb() -> u64 {
    std::env::var("RUST_ANYTHING_SANDBOX_MEMORY_MB")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|&v| v > 0)
        .unwrap_or(4096)
}

pub(crate) fn sandbox_tool() -> Result<PathBuf> {
    if cfg!(target_os = "macos") {
        let tool = PathBuf::from("/usr/bin/sandbox-exec");
        if !tool.is_file() {
            bail!("`--sandbox` needs sandbox-exec, which is missing: {SANDBOX_INSTALL}");
        }
        return Ok(tool);
    }
    if !cfg!(target_os = "linux") {
        bail!(
            "`--sandbox` runs on Linux (bubblewrap) and macOS (sandbox-exec), not on this system; \
             record without it"
        );
    }
    find_program(&Command::new("bwrap")).with_context(|| {
        format!(
            "`--sandbox` needs bubblewrap (`bwrap`), which is not on PATH; install it with \
             `{SANDBOX_INSTALL}`, or run `rust-anything doctor`"
        )
    })
}

impl Sandbox<'_> {
    /// `cmd` (its program, arguments, environment and working directory) run inside the sandbox,
    /// with the environment it gets unsandboxed: `env` puts back the variables the shell that
    /// sets the limits changes (`PWD`, `OLDPWD`, `SHLVL`, `_`). Call it once the environment is
    /// set, with `inherit_env` false when the program must get only what `cmd` sets; give the
    /// result its stdio afterwards.
    pub fn wrap(&self, cmd: &Command, inherit_env: bool) -> Result<Command> {
        let tool = sandbox_tool()?;
        if self.loopback && cfg!(target_os = "linux") {
            bail!(
                "`--sandbox` gives the original a network of its own on Linux (bubblewrap's \
                 --unshare-net), so no loopback is shared with rust-anything: it cannot reach a \
                 server's port (`--http`) or let the original reach local effect sinks \
                 (`--effects`). Record those without `--sandbox`; on macOS loopback stays open"
            );
        }
        let program = find_program(cmd).ok_or_else(|| {
            spawn_error(
                cmd,
                &format!("`{}`", shown(cmd)),
                std::io::Error::from(std::io::ErrorKind::NotFound),
            )
        })?;
        if program.as_os_str().to_string_lossy().contains('=') {
            bail!(
                "cannot run {} in the sandbox: `env` would read a program path with `=` as a variable",
                program.display()
            );
        }
        let real = |p: &Path| {
            use crate::walk::Canonical as _;
            p.canonical()
                .with_context(|| format!("resolving {}", p.display()))
        };
        let read_only = real(self.read_only)?;
        let scratch = real(self.scratch)?;
        let writable = self
            .writable
            .iter()
            .map(|p| real(p))
            .collect::<Result<Vec<_>>>()?;
        let mut out = Command::new(&tool);
        if cfg!(target_os = "macos") {
            let mut profile = String::from(
                "(version 1)(allow default)(deny network*)(deny file-write* (subpath (param \"REPO\")))",
            );
            if self.loopback {
                profile.push_str(
                    "(allow network-outbound (remote ip \"localhost:*\"))\
                     (allow network-inbound (local ip \"localhost:*\"))\
                     (allow network-bind (local ip \"localhost:*\"))",
                );
            }
            out.arg("-D").arg(format!("REPO={}", read_only.display()));
            for (i, dir) in std::iter::once(&scratch).chain(&writable).enumerate() {
                profile.push_str(&format!("(allow file-write* (subpath (param \"W{i}\")))"));
                out.arg("-D").arg(format!("W{i}={}", dir.display()));
            }
            out.arg("-p").arg(profile);
        } else {
            out.args(["--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc"]);
            for dir in std::iter::once(&scratch).chain(&writable) {
                out.arg("--bind").arg(dir).arg(dir);
            }
            out.args([
                "--unshare-net",
                "--unshare-pid",
                "--unshare-ipc",
                "--die-with-parent",
                "--new-session",
            ]);
            out.arg("--setenv").arg("TMPDIR").arg(&scratch);
            let resolved_dir = cmd
                .get_current_dir()
                .map(|d| real(d).unwrap_or_else(|_| d.to_path_buf()));
            if let Some(dir) = &resolved_dir {
                out.arg("--chdir").arg(dir);
            }
            out.arg("--");
        }
        let mut script = format!("ulimit -t {}", sandbox_cpu());
        if cfg!(target_os = "linux") {
            script.push_str(&format!(
                " && ulimit -d {}",
                sandbox_memory_mb().saturating_mul(1024)
            ));
        }
        script.push_str(" || exit 126; exec /usr/bin/env \"$@\"");
        out.args(["/bin/sh", "-c", &script, "sh"]);
        let mut unsets: Vec<&str> = Vec::new();
        let mut sets: Vec<std::ffi::OsString> = Vec::new();
        for key in ["PWD", "OLDPWD", "SHLVL", "_"] {
            let value = if inherit_env {
                effective_env(cmd, key)
            } else {
                let mut found: Option<std::ffi::OsString> = None;
                for (k, v) in cmd.get_envs() {
                    if k == OsStr::new(key) {
                        found = v.map(OsStr::to_os_string);
                    }
                }
                found
            };
            match value {
                Some(value) => {
                    let mut set = std::ffi::OsString::from(format!("{key}="));
                    set.push(value);
                    sets.push(set);
                }
                None => unsets.push(key),
            }
        }
        for key in unsets {
            out.args(["-u", key]);
        }
        for set in sets {
            out.arg(set);
        }
        out.arg(&program).args(cmd.get_args());
        if !inherit_env {
            out.env_clear();
        }
        for (key, value) in cmd.get_envs() {
            match value {
                Some(value) => out.env(key, value),
                None => out.env_remove(key),
            };
        }
        if let Some(dir) = cmd.get_current_dir() {
            let resolved = real(dir).unwrap_or_else(|_| dir.to_path_buf());
            out.current_dir(resolved);
        }
        Ok(out)
    }
}

/// Whether `--sandbox` can run here: what it runs with, or why not. Wraps `true` the way a
/// recording is wrapped, so a bubblewrap that is installed but not allowed to make namespaces
/// shows up here rather than mid-recording.
pub fn sandbox_ready() -> Result<String, String> {
    let tool = sandbox_tool().map_err(|e| format!("{e:#}"))?;
    let dir = crate::app::temp_dir("sandbox-check").map_err(|e| format!("{e:#}"))?;
    let sandbox = Sandbox {
        read_only: &dir,
        scratch: &dir,
        writable: &[],
        loopback: false,
    };
    let ran = sandbox
        .wrap(Command::new("true").current_dir(&dir), true)
        .and_then(|mut cmd| output(&mut cmd, QUICK));
    let _ = std::fs::remove_dir_all(&dir);
    match ran {
        Ok(out) if out.success() => Ok(tool.display().to_string()),
        Ok(out) => Err(format!(
            "{} is installed but could not start a sandbox: {}",
            tool.display(),
            out.stderr_text().trim()
        )),
        Err(e) => Err(format!("{e:#}")),
    }
}

#[cfg(test)]
mod tests {
    #[cfg(unix)]
    struct KillOnDrop(u32);

    #[cfg(unix)]
    impl Drop for KillOnDrop {
        fn drop(&mut self) {
            let _ = std::process::Command::new("kill")
                .args(["-9", &self.0.to_string()])
                .status();
        }
    }

    #[cfg(unix)]
    fn pid_alive(pid: u32) -> bool {
        std::process::Command::new("kill")
            .args(["-0", &pid.to_string()])
            .status()
            .map(|status| status.success())
            .unwrap_or(false)
    }

    #[cfg(unix)]
    fn wait_until_gone(pid: u32) -> bool {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(3) {
            if !pid_alive(pid) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        !pid_alive(pid)
    }

    #[cfg(unix)]
    fn descendant_pid(stdout: &str) -> u32 {
        stdout
            .lines()
            .find_map(|line| line.trim().parse::<u32>().ok())
            .unwrap_or_else(|| panic!("the descendant's pid was not printed: {stdout}"))
    }

    use super::*;

    #[test]
    fn a_taken_drain_lets_go_of_a_stream_that_never_ends() {
        struct Endless(std::sync::Arc<std::sync::atomic::AtomicBool>);
        impl std::io::Read for Endless {
            fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
                std::thread::sleep(Duration::from_millis(1));
                buf[0] = b'x';
                Ok(1)
            }
        }
        impl drain_io::DrainRead for Endless {}
        impl Drop for Endless {
            fn drop(&mut self) {
                self.0.store(true, std::sync::atomic::Ordering::Relaxed);
            }
        }
        let released = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let drain = Drain::start(Some(Endless(released.clone())), usize::MAX);
        let until = Instant::now() + Duration::from_secs(5);
        while drain.kept.lock().is_ok_and(|k| k.is_empty()) && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(1));
        }
        assert!(!drain.take().is_empty());
        let until = Instant::now() + Duration::from_secs(5);
        while !released.load(std::sync::atomic::Ordering::Relaxed) && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(released.load(std::sync::atomic::Ordering::Relaxed));
    }

    #[cfg(unix)]
    #[test]
    fn a_dropped_drain_wakes_a_reader_blocked_on_a_silent_descendants_pipe() {
        if !Command::new("python3")
            .arg("--version")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
        {
            return;
        }
        let dir = crate::app::temp_dir("drain-descendant").unwrap();
        std::fs::set_permissions(&dir, std::os::unix::fs::PermissionsExt::from_mode(0o700))
            .unwrap();
        let pid_file = dir.join("pid");
        let (reader, writer) = std::io::pipe().unwrap();
        let mut cmd = Command::new("sh");
        cmd.args([
            "-c",
            "python3 -c 'import os, time; os.setsid(); time.sleep(30)' & echo $! > \"$RA_DRAIN_PID_FILE\"",
        ])
        .env("RA_DRAIN_PID_FILE", &pid_file)
        .stdin(Stdio::null())
        .stdout(writer)
        .stderr(Stdio::null());
        let mut child = cmd.spawn().unwrap();
        drop(cmd);
        child.wait().unwrap();
        let pid: u32 = std::fs::read_to_string(&pid_file)
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        let _reap = KillOnDrop(pid);

        struct ObservedPipe {
            reader: std::io::PipeReader,
            waiting: std::sync::Arc<std::sync::atomic::AtomicBool>,
            dropped: std::sync::Arc<std::sync::atomic::AtomicBool>,
        }
        impl std::io::Read for ObservedPipe {
            fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
                self.reader.read(buf)
            }
        }
        impl drain_io::DrainRead for ObservedPipe {
            fn interruptible(&self) -> bool {
                self.reader.interruptible()
            }

            fn make_nonblocking(&self) -> bool {
                self.reader.make_nonblocking()
            }

            fn poll_readiness(
                &self,
                wake: &drain_io::unix::Waiter,
            ) -> Option<rustix::io::Result<drain_io::unix::Readiness>> {
                self.waiting
                    .store(true, std::sync::atomic::Ordering::Relaxed);
                self.reader.poll_readiness(wake)
            }
        }
        impl Drop for ObservedPipe {
            fn drop(&mut self) {
                self.dropped
                    .store(true, std::sync::atomic::Ordering::Relaxed);
            }
        }
        let waiting = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let dropped = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let drain = Drain::start(
            Some(ObservedPipe {
                reader,
                waiting: waiting.clone(),
                dropped: dropped.clone(),
            }),
            usize::MAX,
        );
        let until = Instant::now() + Duration::from_secs(3);
        while !waiting.load(std::sync::atomic::Ordering::Relaxed) && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(waiting.load(std::sync::atomic::Ordering::Relaxed));
        assert!(!drain.is_finished());
        drop(drain);
        let until = Instant::now() + Duration::from_secs(3);
        while !dropped.load(std::sync::atomic::Ordering::Relaxed) && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(dropped.load(std::sync::atomic::Ordering::Relaxed));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn a_temporary_poll_failure_does_not_end_capture() {
        use std::io::Write;

        struct FlakyPipe {
            reader: std::io::PipeReader,
            polls: std::sync::atomic::AtomicUsize,
        }
        impl std::io::Read for FlakyPipe {
            fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
                self.reader.read(buf)
            }
        }
        impl drain_io::DrainRead for FlakyPipe {
            fn interruptible(&self) -> bool {
                self.reader.interruptible()
            }

            fn make_nonblocking(&self) -> bool {
                self.reader.make_nonblocking()
            }

            fn poll_readiness(
                &self,
                wake: &drain_io::unix::Waiter,
            ) -> Option<rustix::io::Result<drain_io::unix::Readiness>> {
                if self
                    .polls
                    .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
                    == 0
                {
                    return Some(Err(rustix::io::Errno::AGAIN));
                }
                self.reader.poll_readiness(wake)
            }
        }

        let (reader, mut writer) = std::io::pipe().unwrap();
        writer.write_all(b"kept").unwrap();
        drop(writer);
        let drain = Drain::start(
            Some(FlakyPipe {
                reader,
                polls: std::sync::atomic::AtomicUsize::new(0),
            }),
            usize::MAX,
        );
        assert_eq!(drain.finish(), b"kept");
    }

    #[test]
    fn a_timeout_value_that_cannot_be_a_duration_falls_back_instead_of_panicking() {
        // `Duration::from_secs_f64(1e20)` panics; an over-large value is ignored, as a bad one is.
        assert_eq!(seconds(1e20), None);
        assert_eq!(seconds(f64::INFINITY), None);
        assert_eq!(seconds(f64::NAN), None);
        assert_eq!(seconds(-1.0), None);
        assert_eq!(seconds(0.0), None);
        assert_eq!(seconds(2.5), Some(Duration::from_secs_f64(2.5)));
    }

    #[test]
    fn a_stopped_program_names_the_limit_that_was_applied() {
        // The variable takes any number above zero, so a limit can be 0.3s: `as_secs` said "0",
        // a limit the variable ignores, and said "1" for 1.5s. No clock here, so no flakes.
        assert_eq!(seconds_text(Duration::from_millis(300)), "0.3");
        assert_eq!(seconds_text(Duration::from_millis(1500)), "1.5");
        assert_eq!(seconds_text(Duration::from_millis(1201)), "1.201");
        assert_eq!(seconds_text(Duration::from_millis(250)), "0.25");
        assert_eq!(seconds_text(Duration::from_nanos(5)), "0.000000005");
        // A whole number of seconds reads as it did before.
        assert_eq!(seconds_text(Duration::from_secs(60)), "60");
        assert_eq!(seconds_text(TESTS), "1800");
        // And the message a stopped program gets carries that, not `after 0s`.
        #[cfg(unix)]
        {
            let err = output(
                Command::new("sh").args(["-c", "sleep 5"]),
                Duration::from_millis(300),
            )
            .err()
            .map(|e| e.to_string())
            .unwrap_or_default();
            assert!(err.contains("still running"), "{err}");
            assert!(!err.contains("after 0s"), "{err}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_program_past_its_limit_is_stopped() {
        let start = Instant::now();
        let err = output(
            Command::new("sh").args(["-c", "sleep 30"]),
            Duration::from_millis(300),
        )
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
        assert!(err.contains("still running"), "{err}");
        assert!(start.elapsed() < Duration::from_secs(5));
    }

    #[cfg(unix)]
    #[test]
    fn a_descendant_holding_the_pipes_does_not_outlast_the_limit() {
        let start = Instant::now();
        let out = output(
            Command::new("sh").args(["-c", "sleep 30 & echo $!"]),
            Duration::from_millis(500),
        )
        .unwrap();
        let pid = descendant_pid(&out.stdout_text());
        let _reap = KillOnDrop(pid);
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "{:?}",
            start.elapsed()
        );
        assert!(out.success());
        assert!(wait_until_gone(pid), "descendant {pid} is still running");
    }

    #[cfg(unix)]
    #[test]
    fn a_descendant_holding_the_pipes_is_stopped_soon_after_the_program_exits() {
        let start = Instant::now();
        let out = output(
            Command::new("sh").args(["-c", "sleep 30 & echo $!"]),
            Duration::from_secs(60),
        )
        .unwrap();
        let pid = descendant_pid(&out.stdout_text());
        let _reap = KillOnDrop(pid);
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "{:?}",
            start.elapsed()
        );
        assert!(wait_until_gone(pid), "descendant {pid} is still running");
    }

    #[cfg(unix)]
    #[test]
    fn a_cancelled_call_stops_its_programs_and_starts_no_more() {
        let dir = std::env::temp_dir().join(format!("ra-process-cancel-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let started = dir.join("started");
        let call = crate::mcp::as_call();
        let cancel = call.canceller();
        let watched = started.clone();
        let canceller = std::thread::spawn(move || {
            while !watched.exists() {
                std::thread::sleep(Duration::from_millis(5));
            }
            cancel();
        });
        let start = Instant::now();
        let sh = format!("sleep 30 & echo $!; touch '{}'; wait", started.display());
        let out = output(
            Command::new("sh").args(["-c", &sh]),
            Duration::from_secs(60),
        )
        .unwrap();
        let pid = descendant_pid(&out.stdout_text());
        let _reap = KillOnDrop(pid);
        canceller.join().unwrap();
        assert!(!out.success());
        assert!(wait_until_gone(pid), "descendant {pid} is still running");
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "{:?}",
            start.elapsed()
        );
        let refused = output(Command::new("sh").args(["-c", "true"]), QUICK)
            .err()
            .map(|e| e.to_string())
            .unwrap_or_default();
        assert!(refused.contains("cancelled"), "{refused}");
        drop(call);
        assert!(
            output(Command::new("sh").args(["-c", "true"]), QUICK)
                .unwrap()
                .success()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn stdin_is_closed() {
        let out = output(&mut Command::new("cat"), Duration::from_secs(5)).unwrap();
        assert!(out.success());
        assert!(out.stdout.is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn output_is_kept_and_capped() {
        let out = output(
            Command::new("sh").args(["-c", "yes | head -c 3000000; echo err >&2"]),
            Duration::from_secs(10),
        )
        .unwrap();
        assert_eq!(out.stdout.len(), KEEP);
        assert_eq!(out.stderr_text(), "err\n");
    }

    #[test]
    fn a_sandboxed_program_gets_the_environment_it_gets_unsandboxed() {
        if sandbox_ready().is_err() {
            return;
        }
        let dir = crate::app::temp_dir("sandbox-env").unwrap();
        let sandbox = Sandbox {
            read_only: &dir,
            scratch: &dir,
            writable: &[],
            loopback: false,
        };
        let env = |cmd: &mut Command| output(cmd, QUICK).unwrap().stdout_text();
        let mut plain = Command::new("env");
        plain.current_dir(&dir).env("FOO", "1").env_remove("HOME");
        let inherited = env(&mut sandbox.wrap(&plain, true).unwrap());
        let cleared = env(&mut sandbox.wrap(&plain, false).unwrap());
        let unsandboxed = env(&mut plain);
        let _ = std::fs::remove_dir_all(&dir);
        // The order of `env`'s lines is the sandbox tool's, and on Linux the sandbox sets
        // `TMPDIR` to its scratch folder on purpose. Compare the variables, and name the ones
        // that differ: a failure must not print the environment, which can hold tokens.
        let vars = |text: &str| -> std::collections::BTreeMap<String, String> {
            text.lines()
                .filter_map(|line| line.split_once('='))
                .filter(|(name, _)| *name != "TMPDIR")
                .map(|(name, value)| (name.to_string(), value.to_string()))
                .collect()
        };
        let (inherited, unsandboxed, cleared) =
            (vars(&inherited), vars(&unsandboxed), vars(&cleared));
        let differing: Vec<&String> = inherited
            .keys()
            .chain(unsandboxed.keys())
            .filter(|name| inherited.get(*name) != unsandboxed.get(*name))
            .collect();
        assert!(differing.is_empty(), "the sandbox changed: {differing:?}");
        // Nothing is inherited when the environment is cleared: only what the command sets.
        assert_eq!(cleared.keys().collect::<Vec<_>>(), ["FOO"]);
        // The value the command set is the value it sees (the message does not print it).
        assert!(
            cleared.get("FOO").is_some_and(|value| value == "1"),
            "FOO was not kept as the command set it"
        );
    }

    #[test]
    fn missing_program_names_it_and_points_to_doctor() {
        let program = "rust-anything-nonexistent-program-498";
        let err = output(&mut Command::new(program), Duration::from_secs(5))
            .err()
            .expect("nonexistent program must fail");
        let msg = format!("{err:#}");
        assert!(
            msg.contains(&format!("`{program}` not found on PATH")),
            "{msg}"
        );
        assert!(msg.contains("rust-anything doctor"), "{msg}");
        assert!(!msg.contains("os error"), "{msg}");
    }

    #[test]
    fn missing_cargo_includes_doctor_install_command() {
        let mut cmd = Command::new("cargo");
        cmd.env_remove("PATH");
        let err = spawn_error(
            &cmd,
            "cargo build",
            std::io::Error::new(std::io::ErrorKind::NotFound, "not found"),
        );
        let spawn = err.downcast_ref::<SpawnError>().unwrap();
        assert!(spawn.missing);
        assert_eq!(spawn.program, "cargo");
        let msg = format!("{err:#}");
        let install = crate::doctor::missing_command("cargo").unwrap();
        assert!(msg.contains("`cargo` not found on PATH"), "{msg}");
        assert!(msg.contains(&install), "{msg}");
        assert!(msg.contains("rust-anything doctor"), "{msg}");
    }

    #[test]
    fn existing_executable_with_not_found_keeps_launch_context() {
        let dir = std::env::temp_dir().join(format!("ra-proc-exists-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let wrapper = dir.join("fake-cargo");
        std::fs::write(&wrapper, "#!/missing/interpreter\n").unwrap();

        let mut on_path = Command::new("fake-cargo");
        on_path.env("PATH", &dir);
        let err = spawn_error(
            &on_path,
            "cargo build",
            std::io::Error::new(std::io::ErrorKind::NotFound, "no interpreter"),
        );
        let spawn = err.downcast_ref::<SpawnError>().unwrap();
        assert!(!spawn.missing);
        let msg = format!("{err:#}");
        assert!(msg.starts_with("running cargo build"), "{msg}");
        assert!(msg.contains("interpreter"), "{msg}");
        assert!(msg.contains("no interpreter"), "{msg}");
        assert!(!msg.contains("not found on PATH"), "{msg}");

        let explicit = Command::new(&wrapper);
        let explicit_err = spawn_error(
            &explicit,
            "fake-cargo",
            std::io::Error::new(std::io::ErrorKind::NotFound, "no interpreter"),
        );
        assert!(!explicit_err.downcast_ref::<SpawnError>().unwrap().missing);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn relative_path_entry_resolves_against_child_cwd() {
        let dir = std::env::temp_dir().join(format!("ra-proc-relpath-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let bin = dir.join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        let name = if cfg!(windows) {
            "fake-rel-tool.exe"
        } else {
            "fake-rel-tool"
        };
        std::fs::write(bin.join(name), "").unwrap();

        let mut cmd = Command::new("fake-rel-tool");
        cmd.current_dir(&dir).env("PATH", "bin");
        let err = spawn_error(
            &cmd,
            "fake-rel-tool",
            std::io::Error::new(std::io::ErrorKind::NotFound, "no interpreter"),
        );
        if cfg!(windows) {
            assert!(
                err.downcast_ref::<SpawnError>().unwrap().missing,
                "on Windows, relative PATH entries resolve against the parent cwd, not child cwd"
            );
        } else {
            assert!(
                !err.downcast_ref::<SpawnError>().unwrap().missing,
                "on Unix, relative PATH entries resolve against child cwd"
            );
        }

        #[cfg(windows)]
        {
            std::fs::write(bin.join("only-cmd.cmd"), "@echo off\r\n").unwrap();
            let mut cmd_only = Command::new("only-cmd");
            cmd_only.env("PATH", &bin);
            let err = spawn_error(
                &cmd_only,
                "only-cmd",
                std::io::Error::new(std::io::ErrorKind::NotFound, "not found"),
            );
            assert!(
                err.downcast_ref::<SpawnError>().unwrap().missing,
                "bare extensionless lookup on Windows should not match .cmd via PATHEXT"
            );
        }

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_cwd_or_other_spawn_errors_keep_running_context() {
        let mut bad_cwd = Command::new("cargo");
        bad_cwd.env_remove("PATH");
        bad_cwd.current_dir(std::env::temp_dir().join("rust-anything-no-such-dir-498"));
        let err = spawn_error(
            &bad_cwd,
            "cargo build",
            std::io::Error::new(std::io::ErrorKind::NotFound, "missing cwd"),
        );
        assert!(!err.downcast_ref::<SpawnError>().unwrap().missing);
        let msg = format!("{err:#}");
        assert!(msg.starts_with("running cargo build"), "{msg}");
        assert!(!msg.contains("not found on PATH"), "{msg}");

        let cmd = Command::new("cargo");
        let perm = spawn_error(
            &cmd,
            "cargo build",
            std::io::Error::new(std::io::ErrorKind::PermissionDenied, "denied"),
        );
        assert!(!perm.downcast_ref::<SpawnError>().unwrap().missing);
        let perm_msg = format!("{perm:#}");
        assert!(perm_msg.starts_with("running cargo build"), "{perm_msg}");
    }
}
