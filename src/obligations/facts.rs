//! What reading a source file gives the registry, whatever the language.

/// A name exported by a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Named {
    pub name: String,
    pub line: u32,
    /// The kind of thing exported: `value`, `enum`, `re-export`, `static method`...
    pub detail: Option<String>,
}

impl Named {
    pub fn new(name: impl Into<String>, line: u32, detail: Option<&str>) -> Self {
        Self {
            name: name.into(),
            line,
            detail: detail.map(str::to_string),
        }
    }
}

/// A statement that raises an error, with the function that contains it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Raise {
    /// The nearest named function (`Class.method`), or `(module)` at file level.
    pub owner: String,
    pub line: u32,
    /// The exact text of the statement, whitespace collapsed to one space.
    pub statement: String,
}

#[derive(Debug, Default)]
pub(super) struct FileFacts {
    pub parse_errors: usize,
    pub named: Vec<Named>,
    /// What is exported without being nameable: (line, reason).
    pub unresolved: Vec<(u32, String)>,
    /// Relative re-exports without a rename: the registry checks that the target is inventoried.
    pub relative_reexports: Vec<(u32, String)>,
    /// What the file hides from every family without naming it: nesting that is too deep, a
    /// relative import whose specifier is not a literal: (line, reason).
    pub unreadable: Vec<(u32, String)>,
    /// The error-raising sites of the whole file; empty for languages without AST reading.
    pub raises: Vec<Raise>,
}

/// Depth beyond which a tree is no longer read: the node becomes an unenumerated site.
pub(super) const MAX_DEPTH: usize = 256;

/// The stack reserved for reading a file: the parser and the visits go down a chain of `a.b.c` or
/// `f().g()` one level per call, and a level takes at most a few hundred bytes for one byte of
/// source. So it is proportional to the size of the file.
const STACK_PER_SOURCE_BYTE: usize = 16384;
const MIN_STACK: usize = 8 * 1024 * 1024;
const MAX_STACK: usize = 512 * 1024 * 1024;

/// Runs `work` on a thread whose stack is proportional to `source`: a chain of tens of thousands
/// of links must not overflow the calling thread's stack. A panic of the thread propagates as it
/// is; if the thread cannot be created, `work` runs on the current thread.
pub(super) fn on_stack_for<T: Send>(source: &str, work: &(dyn Fn() -> T + Sync)) -> T {
    on_stack_of(source.len(), work)
}

/// The stack for work that reads files of which the biggest is `bytes` long.
pub(crate) fn stack_for(bytes: usize) -> usize {
    bytes
        .saturating_mul(STACK_PER_SOURCE_BYTE)
        .clamp(MIN_STACK, MAX_STACK)
}

/// Like `on_stack_for`, for work that reads files of which the biggest is `bytes` long.
pub(super) fn on_stack_of<T: Send>(bytes: usize, work: &(dyn Fn() -> T + Sync)) -> T {
    let stack = stack_for(bytes);
    std::thread::scope(|scope| {
        match std::thread::Builder::new()
            .stack_size(stack)
            .spawn_scoped(scope, work)
        {
            Ok(handle) => handle
                .join()
                .unwrap_or_else(|panic| std::panic::resume_unwind(panic)),
            Err(_) => work(),
        }
    })
}

/// Whitespace (newlines included) collapsed to one space.
pub(super) fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// One `Named` per name: the last assignment wins (a reassigned CommonJS export), at the place
/// its first appearance held.
pub(super) fn dedupe_last(named: Vec<Named>) -> Vec<Named> {
    let mut out: Vec<Named> = Vec::new();
    for n in named {
        match out.iter().position(|o| o.name == n.name) {
            Some(i) => out[i] = n,
            None => out.push(n),
        }
    }
    out
}

/// Line numbers (starting at 1) of the positions in a text.
pub(super) struct Lines(Vec<u32>);

impl Lines {
    pub fn new(source: &str) -> Self {
        Self(
            std::iter::once(0)
                .chain(
                    source
                        .match_indices('\n')
                        .map(|(i, _)| u32::try_from(i + 1).unwrap_or(u32::MAX)),
                )
                .collect(),
        )
    }

    pub fn at(&self, offset: u32) -> u32 {
        u32::try_from(self.0.partition_point(|&s| s <= offset)).unwrap_or(u32::MAX)
    }
}

/// A path without `.` or `..`, with `/` separators; `None` when it would leave the root.
pub(super) fn normalize(path: &str) -> Option<String> {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            other => parts.push(other),
        }
    }
    Some(parts.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_assignment_of_a_name_wins() {
        let out = dedupe_last(vec![
            Named::new("f", 1, None),
            Named::new("g", 2, None),
            Named::new("f", 9, Some("commonjs")),
        ]);
        let seen: Vec<(&str, u32)> = out.iter().map(|n| (n.name.as_str(), n.line)).collect();
        assert_eq!(seen, [("f", 9), ("g", 2)]);
    }

    #[test]
    fn paths_are_normalized_and_cannot_leave_the_root() {
        assert_eq!(normalize("a/./b/../c.ts").as_deref(), Some("a/c.ts"));
        assert_eq!(normalize("../x"), None);
        assert_eq!(Lines::new("a\nb\nc").at(2), 2);
    }
}
