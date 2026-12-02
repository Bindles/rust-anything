//! The text both front doors write, included as is (`include!`) and read back by the strict
//! reader: a line the front door writes and the reader refuses would be an unusable journal.

use std::ffi::OsString;

use super::entry::{Identity, read, writer};
use crate::front_door::AppKind;
use crate::obligations::standing::fnv16;

/// The arguments of a line written then read back.
fn round_trip(args: &[&str]) -> Vec<String> {
    let os: Vec<OsString> = args.iter().map(OsString::from).collect();
    let line = writer::cli_line(&os, None, 0);
    let r = read(&line, "j", AppKind::Cli);
    assert!(r.faults.is_empty(), "{line}: {:?}", r.faults);
    assert_eq!(r.entries.len(), 1, "{line}");
    match &r.entries[0].1.identity {
        Identity::Cli { args, lossy, stdin } => {
            assert!(!lossy && stdin.is_none(), "{line}");
            args.clone()
        }
        other => panic!("not a CLI entry: {other:?}"),
    }
}

#[test]
fn the_arguments_come_back_as_they_went_in() {
    for args in [
        vec![],
        vec![""],
        vec!["", ""],
        vec!["build", "--out", "d"],
        vec!["say \"hi\""],
        vec!["back\\slash", "\\\"", "\\\\n"],
        vec!["line\nbreak", "tab\there", "cr\rlf"],
        vec!["nul\0byte", "\u{1}\u{1f}", "del\u{7f}"],
        vec!["é à ñ", "日本語", "emoji \u{1f600}", "\u{2028}\u{2029}"],
        vec!["{\"v\":1}", "[1,2]", "a,b"],
    ] {
        assert_eq!(round_trip(&args), args, "{args:?}");
    }
}

#[test]
fn the_line_has_the_shape_the_spec_gives() {
    let os = [OsString::from("build"), OsString::from("--out")];
    assert_eq!(
        writer::cli_line(&os, None, 3),
        "{\"v\":1,\"kind\":\"cli\",\"args\":[\"build\",\"--out\"],\"status\":3}"
    );
    assert_eq!(
        writer::cli_line(&[], None, 0),
        "{\"v\":1,\"kind\":\"cli\",\"args\":[],\"status\":0}"
    );
    assert_eq!(
        writer::http_line("GET", "/a?b=1", b"", Some(200)),
        "{\"v\":1,\"kind\":\"http\",\"method\":\"GET\",\"path\":\"/a?b=1\",\"status\":200}"
    );
    assert_eq!(
        writer::http_line("GET", "/a", b"", None),
        "{\"v\":1,\"kind\":\"http\",\"method\":\"GET\",\"path\":\"/a\"}"
    );
}

#[test]
fn a_stdin_is_a_length_and_a_digest_never_its_content() {
    let os = [OsString::from("fmt")];
    let secret = b"password=hunter2\n";
    let line = writer::cli_line(&os, Some(secret), 0);
    assert!(!line.contains("hunter2"), "{line}");
    let r = read(&line, "j", AppKind::Cli);
    assert!(r.faults.is_empty(), "{line}: {:?}", r.faults);
    let Identity::Cli { stdin, .. } = &r.entries[0].1.identity else {
        panic!("not a CLI entry");
    };
    let d = stdin.as_ref().expect("a stdin digest");
    assert_eq!(d.bytes, secret.len() as u64);
    assert_eq!(d.fnv, fnv16(secret));
    // An empty stdin is a stdin: length 0 and the fingerprint of nothing.
    let empty = writer::cli_line(&os, Some(b""), 0);
    assert!(empty.contains("\"stdin_bytes\":0"), "{empty}");
}

#[test]
fn a_body_is_a_length_and_a_digest_and_no_header_is_written() {
    let line = writer::http_line("POST", "/users", b"{\"token\":\"s3cret\"}", Some(201));
    assert!(
        !line.contains("s3cret") && !line.contains("token"),
        "{line}"
    );
    let r = read(&line, "j", AppKind::Http);
    assert!(r.faults.is_empty(), "{line}: {:?}", r.faults);
    let Identity::Http { method, path, body } = &r.entries[0].1.identity else {
        panic!("not an HTTP entry");
    };
    assert_eq!((method.as_str(), path.as_str()), ("POST", "/users"));
    let d = body.as_ref().expect("a body digest");
    assert_eq!(d.fnv, fnv16(b"{\"token\":\"s3cret\"}"));
    assert_eq!(r.entries[0].1.status, Some(201));
}

#[test]
fn the_digest_is_the_one_standing_uses() {
    for bytes in [
        &b""[..],
        b"a",
        b"foobar",
        b"\0\0\0",
        "é\n".as_bytes(),
        &[0xff, 0xfe, 0x80],
        &[7u8; 5000],
    ] {
        assert_eq!(writer::fnv(bytes), fnv16(bytes), "{bytes:?}");
    }
}

#[test]
fn a_line_longer_than_the_bound_becomes_a_skipped_line_the_reader_counts() {
    let big = "x".repeat(70 * 1024);
    let line = writer::cli_line(&[OsString::from(&big)], None, 0);
    assert!(line.len() < 100, "{}", line.len());
    assert!(
        line.starts_with("{\"v\":1,\"kind\":\"skipped\",\"bytes\":"),
        "{line}"
    );
    let r = read(&line, "j", AppKind::Cli);
    assert!(r.faults.is_empty(), "{:?}", r.faults);
    assert_eq!((r.entries.len(), r.skipped), (1, 1));
    assert!(r.entries[0].1.is_unreadable());
    // A line of the allowed size goes through.
    let fits = "x".repeat(60 * 1024);
    let line = writer::cli_line(&[OsString::from(&fits)], None, 0);
    assert!(line.len() > 60 * 1024, "{}", line.len());
    assert_eq!(read(&line, "j", AppKind::Cli).entries.len(), 1);
    // A path that does not start with `/` (the `*` form) is not an entry.
    let line = writer::http_line("OPTIONS", "*", b"", Some(200));
    assert!(line.contains("\"skipped\""), "{line}");
}

#[cfg(unix)]
#[test]
fn an_argument_that_is_not_utf8_is_marked_lossy() {
    use std::os::unix::ffi::OsStringExt;
    let os = [
        OsString::from("a"),
        OsString::from_vec(vec![b'b', 0xff, b'c']),
    ];
    let line = writer::cli_line(&os, None, 0);
    let r = read(&line, "j", AppKind::Cli);
    assert!(r.faults.is_empty(), "{line}: {:?}", r.faults);
    let Identity::Cli { args, lossy, .. } = &r.entries[0].1.identity else {
        panic!("not a CLI entry");
    };
    assert!(lossy, "{line}");
    assert_eq!(args[0], "a");
    assert!(
        args[1].starts_with('b') && args[1].ends_with('c'),
        "{args:?}"
    );
}

#[test]
fn the_variable_the_writer_reads_is_the_one_the_commands_set() {
    // The name the front door reads and the one `app replay` sets or removes are the same.
    assert_eq!(writer::ENV, crate::app::JOURNAL_ENV);
}

/// A line the `obligations fallbacks` reader reads without a fault, or the reason for refusal.
fn accepted(line: &str, app: AppKind) -> Result<usize, String> {
    let r = read(line, "j", app);
    if r.faults.is_empty() {
        Ok(r.entries.len())
    } else {
        Err(r.faults.join("; "))
    }
}

#[test]
fn every_line_the_writer_can_produce_at_its_bounds_is_read_by_the_reader() {
    let os = |text: &str| vec![OsString::from(text)];
    // Exit codes: both bounds of a byte.
    for status in [0u8, 1, 127, 255] {
        let line = writer::cli_line(&os("a"), None, status);
        assert_eq!(accepted(&line, AppKind::Cli), Ok(1), "{line}");
    }
    // HTTP statuses: those hyper accepts (100 to 999) are all written and all read, the others
    // are written as "no answer".
    for status in [0u16, 99, 100, 101, 200, 599, 600, 998, 999, 1000, u16::MAX] {
        let line = writer::http_line("GET", "/a", b"", Some(status));
        assert_eq!(accepted(&line, AppKind::Http), Ok(1), "{status}: {line}");
        let r = read(&line, "j", AppKind::Http);
        let expected = (writer::HTTP_STATUS_MIN..=writer::HTTP_STATUS_MAX)
            .contains(&status)
            .then_some(status);
        assert_eq!(r.entries[0].1.status, expected, "{status}: {line}");
    }
    // A path without `/`, a body, an empty stdin.
    for path in ["*", "", "a", "http://x/"] {
        let line = writer::http_line("OPTIONS", path, b"", Some(200));
        assert_eq!(accepted(&line, AppKind::Http), Ok(1), "{path}: {line}");
    }
    let line = writer::http_line("POST", "/b", b"body", None);
    assert_eq!(accepted(&line, AppKind::Http), Ok(1), "{line}");
    let line = writer::cli_line(&[], Some(b""), 0);
    assert_eq!(accepted(&line, AppKind::Cli), Ok(1), "{line}");
}

#[test]
fn a_line_of_exactly_the_bound_is_written_and_read_and_one_byte_more_is_skipped() {
    let base = writer::cli_line(&os_one(""), None, 0).len();
    let exact = "x".repeat(writer::MAX_LINE - base);
    let line = writer::cli_line(&os_one(&exact), None, 0);
    assert_eq!(line.len(), writer::MAX_LINE);
    assert_eq!(accepted(&line, AppKind::Cli), Ok(1));
    let over = "x".repeat(writer::MAX_LINE - base + 1);
    let line = writer::cli_line(&os_one(&over), None, 0);
    assert!(line.contains("\"kind\":\"skipped\""), "{line}");
    assert_eq!(accepted(&line, AppKind::Cli), Ok(1));
    // The same for a request.
    let base = writer::http_line("GET", "/", b"", Some(200)).len();
    let path = format!("/{}", "y".repeat(writer::MAX_LINE - base));
    assert_eq!(
        writer::http_line("GET", &path, b"", Some(200)).len(),
        writer::MAX_LINE
    );
    let over = format!("{path}y");
    assert!(writer::http_line("GET", &over, b"", Some(200)).contains("\"kind\":\"skipped\""));
}

fn os_one(text: &str) -> Vec<OsString> {
    vec![OsString::from(text)]
}

#[test]
fn the_reader_refuses_a_line_longer_than_the_bound_the_writer_keeps_to() {
    // A well-formed line but one byte too long: no front door writes one.
    let base = writer::cli_line(&os_one(""), None, 0).len();
    let over = "x".repeat(writer::MAX_LINE - base + 1);
    let line = format!("{{\"v\":1,\"kind\":\"cli\",\"args\":[\"{over}\"],\"status\":0}}");
    assert_eq!(line.len(), writer::MAX_LINE + 1);
    let why = accepted(&line, AppKind::Cli).unwrap_err();
    assert!(why.contains("longer than a front door writes"), "{why}");
    let fits = "x".repeat(writer::MAX_LINE - base);
    let line = format!("{{\"v\":1,\"kind\":\"cli\",\"args\":[\"{fits}\"],\"status\":0}}");
    assert_eq!(line.len(), writer::MAX_LINE);
    assert_eq!(accepted(&line, AppKind::Cli), Ok(1));
}

#[test]
fn the_reader_refuses_the_statuses_the_writer_never_writes() {
    for status in [256, 1000, 65535] {
        let line = format!("{{\"v\":1,\"kind\":\"cli\",\"args\":[],\"status\":{status}}}");
        assert!(accepted(&line, AppKind::Cli).is_err(), "{line}");
    }
    for status in [0, 99, 1000] {
        let line = format!(
            "{{\"v\":1,\"kind\":\"http\",\"method\":\"GET\",\"path\":\"/\",\"status\":{status}}}"
        );
        assert!(accepted(&line, AppKind::Http).is_err(), "{line}");
    }
}

#[cfg(unix)]
mod files {
    //! What `append_to` does with a path: it opens only a regular file, does not touch what the
    //! program prints, and creates with mode 0600.

    use std::ffi::OsStr;
    use std::os::unix::fs::{FileTypeExt, PermissionsExt};
    use std::path::PathBuf;
    use std::sync::mpsc;
    use std::time::Duration;

    use super::writer;

    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "rust-anything-journal-unit-{}-{tag}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Runs `append_to` on another thread: a path that would block does not block the test.
    fn append_within(path: &std::path::Path, line: &str, limit: Duration) -> bool {
        let (tx, rx) = mpsc::channel();
        let (path, line) = (path.to_path_buf(), line.to_string());
        std::thread::spawn(move || {
            writer::append_to(OsStr::new(&path), &line);
            let _ = tx.send(());
        });
        rx.recv_timeout(limit).is_ok()
    }

    #[test]
    fn a_new_file_is_created_with_mode_0600_and_lines_are_appended() {
        let dir = scratch("mode");
        let path = dir.join("j.jsonl");
        writer::append_to(path.as_os_str(), "one");
        writer::append_to(path.as_os_str(), "two");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "one\ntwo\n");
        let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "{mode:o}");
    }

    #[test]
    fn a_journal_that_is_full_takes_no_more_lines() {
        let dir = scratch("full");
        let path = dir.join("j.jsonl");
        std::fs::write(
            &path,
            vec![b'x'; usize::try_from(writer::MAX_FILE).unwrap()],
        )
        .unwrap();
        writer::append_to(path.as_os_str(), "late");
        assert_eq!(
            std::fs::metadata(&path).unwrap().len(),
            writer::MAX_FILE,
            "a full journal is left as it is"
        );
    }

    #[test]
    fn a_named_pipe_is_never_opened() {
        let dir = scratch("fifo");
        let path = dir.join("pipe");
        let made = std::process::Command::new("mkfifo")
            .arg(&path)
            .status()
            .is_ok_and(|s| s.success());
        if !made {
            return;
        }
        // Without a reader, opening the pipe for writing would block: the call must return.
        assert!(
            append_within(&path, "line", Duration::from_secs(10)),
            "append_to blocked on a named pipe"
        );
        assert!(
            std::fs::symlink_metadata(&path)
                .unwrap()
                .file_type()
                .is_fifo()
        );
    }

    #[test]
    fn a_folder_and_a_link_to_a_folder_are_left_alone() {
        let dir = scratch("folder");
        let sub = dir.join("sub");
        std::fs::create_dir_all(&sub).unwrap();
        writer::append_to(sub.as_os_str(), "line");
        assert!(sub.is_dir());
        assert_eq!(std::fs::read_dir(&sub).unwrap().count(), 0);
        let link = dir.join("link");
        std::os::unix::fs::symlink(&sub, &link).unwrap();
        writer::append_to(link.as_os_str(), "line");
        assert_eq!(std::fs::read_dir(&sub).unwrap().count(), 0);
    }
}

#[test]
fn a_skipped_line_carries_the_digest_of_what_was_not_written_and_the_reader_tells_them_apart() {
    // A request without a leading `/`: what is not written is the path, whose fingerprint is
    // recomputed here without going through the writer.
    let line = writer::http_line("OPTIONS", "*", b"", Some(200));
    assert_eq!(
        line,
        format!(
            "{{\"v\":1,\"kind\":\"skipped\",\"bytes\":1,\"fnv\":\"{}\"}}",
            fnv16(b"*")
        )
    );
    // Two paths of the same size: two entries; the same one twice: a single one.
    let a = writer::http_line("GET", "a", b"", None);
    let b = writer::http_line("GET", "b", b"", None);
    assert_ne!(a, b);
    let both = format!("{a}\n{b}\n{a}\n");
    let r = read(&both, "j", AppKind::Http);
    assert!(r.faults.is_empty(), "{:?}", r.faults);
    let mut ids: Vec<String> = r.entries.iter().map(|(_, e)| e.id()).collect();
    assert_eq!(ids.len(), 3);
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 2, "{ids:?}");
    // Two lines too long, of the same size and different contents.
    let base = writer::cli_line(&os_one(""), None, 0).len();
    let n = writer::MAX_LINE - base + 1;
    let x = writer::cli_line(&os_one(&"x".repeat(n)), None, 0);
    let y = writer::cli_line(&os_one(&"y".repeat(n)), None, 0);
    assert_ne!(x, y, "the digest tells the two apart");
    let r = read(&format!("{x}\n{y}\n"), "j", AppKind::Cli);
    assert_ne!(r.entries[0].1.id(), r.entries[1].1.id());
}
