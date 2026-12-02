//! The commands, flags and environment variables, bound to the CLI cases.
//!
//! A case is an `args` and an `env.add`. Nothing here runs anything: the recorded arguments are
//! read. When in doubt, the obligation stays without a case.
//!
//! A case is read only if the registry explains each of its tokens before `--` (`read_case`, the
//! only function that decides this). An unread case credits no command, no flag and no variable;
//! the obligation it would have credited says so in its note. The conditions, all necessary:
//!
//! - Every token before `--` that starts with `-` and is longer than one character is exactly one
//!   spelling (name or alias) of a flag declared for the case's scope (the global flags and those
//!   of its command), or `--name=value` where `--name` is one. A token that may be the value of
//!   an option (`--offset -5`, `--host -h`) is therefore explained too, or the case is not read.
//! - `--help`, `-h`, `--version`, `-V` (and `--help=…`, `--version=…`) make the case unread even
//!   if the registry declares them: the list only removes, it never allows.
//! - When the registry declares at least one command: empty `args` are not read; a first word
//!   (not starting with `-`) must be a declared command or alias; if the chosen command has
//!   subcommands, the next word (if it exists and does not start with `-`) must be one of them.
//!   With no declared command, only the first two conditions apply.
//! - When the case's scope declares a positional that takes the rest of the line (`detail`
//!   `positional remainder`: `argparse.REMAINDER`, `"..."`, `PARSER`), no option token comes
//!   after a token that is not one (beyond the command's words): what follows a word may belong
//!   to the positional, and the program exits 0 without having read it.
//! - When the case's scope declares an option that takes the rest of the line
//!   (`nargs=REMAINDER`, `"..."`, `PARSER`, or an unreadable `nargs`: the segment `takes the
//!   rest of the line` of its detail), no option token comes after it. Written with no option
//!   behind it, it can still be credited.
//!
//! These conditions hold only if everything was read. While the registry has a site of the
//! `flag` family that it could not enumerate (a declaration unpacked from a value, `prefix_chars`
//! other than `-`, a method that is not followed...), anywhere in the registry, no flag is
//! bound by a rule: what an argument means on this command line is not known, and each extra
//! form that could be read would leave another one. The declared bindings
//! (`rust/obligations-bindings.toml`) remain the way out; commands and variables do not
//! depend on this rule.
//!
//! For a case that is read:
//!
//! - A command is named by the first words of `args`, starting at `args[0]` and nowhere else. A
//!   case whose first argument starts with `-` names no command: it is not known whether that
//!   argument takes a value, nor therefore where the command starts.
//! - A flag is counted if it is written alone or as `--name=value`, before `--`, and if the
//!   argument before it is not an option (or the flag comes first, or that option is written
//!   `--name=value`): otherwise it may be the value of that option. No exception for "this
//!   flag takes no value".
//! - A variable set to an empty value is not bound.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::json;

use crate::app::{RecordedCase, RecordedStatus};
use crate::obligations::{Family, Ledger, Obligation};

use super::{Verdict, cite, file_of};

/// The spellings that make the program print something and stop.
const INFORMATIONAL: [&str; 4] = ["--help", "-h", "--version", "-V"];

struct Prepared {
    reference: String,
    args: Vec<String>,
    env: BTreeMap<String, String>,
    /// Why the case is not read, or `None` if it is. Only the cases that are read credit.
    unread: Option<String>,
}

struct Command {
    id: String,
    file: String,
    name: String,
    /// The ways to write the command: its name, and each alias in place of the last word.
    variants: Vec<Vec<String>>,
}

/// A declared flag: its command (none if it is global), its file, its spellings.
struct Declared {
    scope: Option<String>,
    file: String,
    tokens: Vec<String>,
    /// The name of the positional when it is one that can swallow the options written after it.
    remainder: Option<String>,
    /// It is an option that can swallow the options written after it (`nargs=REMAINDER`...).
    rest_option: bool,
}

/// The command that a case names.
enum Win {
    None,
    /// A single command, the longest; `after` is the position that follows its words.
    One {
        command: usize,
        after: usize,
    },
    /// Several commands of the same length: it is not known which one.
    Many {
        all: Vec<usize>,
        after: usize,
    },
}

pub(super) struct Index {
    cases: Vec<Prepared>,
    commands: Vec<Command>,
    wins: Vec<Win>,
    /// How many obligations carry the same flag (scope, name).
    flag_names: BTreeMap<(Option<String>, String), usize>,
    /// The flag declaration sites that the registry could not enumerate (site, reason). While
    /// there is one, no automatic rule binds a flag: what an argument means on this command line
    /// is not known (closed world, as for routes).
    flag_sites: Vec<(String, String)>,
    declared: Vec<Declared>,
    subcommand_owns_options: bool,
    /// Why the registry does not allow explaining a command line that no case records (no
    /// reason: it allows it).
    closed: Option<String>,
}

impl Index {
    pub fn new(ledger: &Ledger, recorded: &[RecordedCase]) -> Self {
        let commands: Vec<Command> = ledger
            .obligations
            .iter()
            .filter(|o| o.family == Family::Command)
            .map(|o| Command {
                id: o.id.clone(),
                file: file_of(o),
                name: o.name.clone(),
                variants: variants(o),
            })
            .collect();
        let declared: Vec<Declared> = ledger
            .obligations
            .iter()
            .filter(|o| o.family == Family::Flag)
            .map(|o| Declared {
                scope: scope_and_name(o).0,
                file: file_of(o),
                tokens: tokens(o),
                remainder: o
                    .is_remainder()
                    .then(|| positional_word(&scope_and_name(o).1)),
                rest_option: o.is_remainder_option(),
            })
            .collect();
        let subcommand_owns_options = ledger.language == crate::lang::Lang::Python;
        let mut cases: Vec<Prepared> = Vec::new();
        let mut wins: Vec<Win> = Vec::new();
        for c in recorded
            .iter()
            .filter(|c| c.status != RecordedStatus::Skipped)
        {
            let w = win(&commands, &c.args);
            let unread = read_case(&commands, &declared, c.status, &c.args, &w).err();
            cases.push(Prepared {
                reference: format!("cli:{}", c.name),
                args: c.args.clone(),
                env: c.env_add.clone(),
                unread,
            });
            wins.push(w);
        }
        let mut flag_names: BTreeMap<(Option<String>, String), usize> = BTreeMap::new();
        for o in ledger
            .obligations
            .iter()
            .filter(|o| o.family == Family::Flag)
        {
            let (scope, name) = scope_and_name(o);
            *flag_names.entry((scope, name)).or_default() += 1;
        }
        let closed = closed_reason(ledger);
        Self {
            cases,
            commands,
            wins,
            flag_names,
            declared,
            subcommand_owns_options,
            closed,
            flag_sites: ledger
                .unresolved
                .iter()
                .filter(|u| u.family == Family::Flag)
                .map(|u| (u.site.clone(), u.reason.clone()))
                .collect(),
        }
    }

    /// Does the registry explain a command line that no case records? `Ok` only if `read_case`
    /// would read it as a case that exits 0, and the registry is closed on commands and flags.
    /// Refusal first: `read_case` accepts free words when no command is declared, so the line
    /// then needs at least one declared option.
    pub fn explains(&self, args: &[String]) -> Result<(), String> {
        if let Some(why) = &self.closed {
            return Err(why.clone());
        }
        let w = win(&self.commands, args);
        read_case(
            &self.commands,
            &self.declared,
            RecordedStatus::Code(0),
            args,
            &w,
        )?;
        if self.commands.is_empty() {
            let spelled = before_separator(args).iter().any(|a| {
                let name = if a.starts_with("--") {
                    a.split_once('=').map_or(a.as_str(), |(n, _)| n)
                } else {
                    a.as_str()
                };
                a.starts_with('-')
                    && a.len() > 1
                    && self
                        .declared
                        .iter()
                        .any(|d| d.tokens.iter().any(|t| t == name))
            });
            if !spelled {
                return Err(
                    "the registry lists no command and the line names no declared option"
                        .to_string(),
                );
            }
        }
        Ok(())
    }

    /// The only cases that credit: those that `read_case` read.
    fn read_ones(&self) -> impl Iterator<Item = (usize, &Prepared)> {
        self.cases
            .iter()
            .enumerate()
            .filter(|(_, c)| c.unread.is_none())
    }

    /// The note of an obligation that unread cases would have credited: the case and the reason,
    /// the first ones in sorted order, then a count. `would` says whether the case would have
    /// credited it.
    fn unread_note(&self, would: impl Fn(usize, &Prepared) -> bool) -> Option<String> {
        let mut found: Vec<String> = self
            .cases
            .iter()
            .enumerate()
            .filter(|(i, c)| c.unread.is_some() && would(*i, c))
            .map(|(_, c)| {
                format!(
                    "{} is not read: {}",
                    c.reference,
                    c.unread.as_deref().unwrap_or_default()
                )
            })
            .collect();
        if found.is_empty() {
            return None;
        }
        found.sort();
        let more = found.len().saturating_sub(3);
        found.truncate(3);
        let mut note = found.join("; ");
        if more > 0 {
            note.push_str(&format!(" (and {more} more)"));
        }
        Some(note)
    }

    pub fn command(&self, o: &Obligation) -> Verdict {
        let candidate = Some(command_candidate(o));
        let Some(me) = self.commands.iter().position(|c| c.id == o.id) else {
            return Verdict::uncovered("not a command the ledger lists", candidate);
        };
        let mut cases = BTreeSet::new();
        let mut ambiguous = BTreeSet::new();
        for (i, case) in self.read_ones() {
            match &self.wins[i] {
                Win::One { command, .. } if *command == me => {
                    cases.insert(case.reference.clone());
                }
                Win::Many { all, .. } if all.contains(&me) => {
                    ambiguous.insert(case.reference.clone());
                }
                _ => {}
            }
        }
        if !cases.is_empty() {
            return Verdict::matched("cli-command", cases);
        }
        let unread = self.unread_note(|i, c| {
            let by_window = match &self.wins[i] {
                Win::One { command, .. } => *command == me,
                Win::Many { all, .. } => all.contains(&me),
                Win::None => false,
            };
            // A case that puts an option first has no window: it is named if the command (or an
            // alias) appears among its arguments before `--`.
            by_window || (starts_with_option(&c.args) && names_command(&self.commands[me], &c.args))
        });
        let note = if !ambiguous.is_empty() {
            format!(
                "{} could run it or another command of the same name: bind a case",
                cite(&ambiguous)
            )
        } else if let Some(unread) = unread {
            format!("{unread}: bind a case")
        } else {
            format!("no recorded case runs `{}`", o.name)
        };
        Verdict::uncovered(note, candidate)
    }

    pub fn flag(&self, o: &Obligation) -> Verdict {
        let candidate = Some(flag_candidate(o));
        let uncovered = |note: String| Verdict::uncovered(note, candidate.clone());
        // Refusal first: an unread flag site, anywhere in the registry (a parser can be built
        // across several files), removes every automatic binding.
        if let Some((site, reason)) = self.flag_sites.first() {
            let more = self.flag_sites.len() - 1;
            let and = if more > 0 {
                format!(" (and {more} more)")
            } else {
                String::new()
            };
            return uncovered(format!(
                "a flag declaration is not read (`{site}`: {reason}){and}: what an argument means \
                 on this command line is not known: bind a case"
            ));
        }
        let (scope, name) = scope_and_name(o);
        if o.is_positional() || name.starts_with('<') || name.starts_with('[') {
            return uncovered(
                "a positional argument is not linked automatically: bind a case".into(),
            );
        }
        let toks = tokens(o);
        if toks.is_empty() {
            return uncovered(format!(
                "`{name}` has no spelling the rule can look for in the arguments"
            ));
        }
        if toks.iter().any(|t| informational(t)) {
            return uncovered(
                "help and version cases are not read: bind a case explicitly".to_string(),
            );
        }
        let same = self
            .flag_names
            .get(&(scope.clone(), name.clone()))
            .copied()
            .unwrap_or(1);
        if same > 1 {
            return uncovered(format!(
                "{same} obligations share this name; bind a case explicitly"
            ));
        }
        let scope_commands: Vec<usize> = match &scope {
            Some(s) => scope_commands(&self.commands, o, s),
            None => Vec::new(),
        };
        if let Some(s) = &scope
            && scope_commands.is_empty()
        {
            return uncovered(format!(
                "its command `{s}` is not one the ledger lists: bind a case"
            ));
        }
        // The slice of arguments where the flag is read for this case, or `None` if it is not
        // there.
        let flag_file = file_of(o);
        let slice = |i: usize, case: &Prepared| -> Option<Vec<String>> {
            match (&scope, &self.wins[i]) {
                (None, Win::One { command, .. }) if self.subcommand_owns_options => {
                    let named = &self.commands[*command];
                    let shadowed = self.declared.iter().any(|d| {
                        d.file == named.file
                            && d.scope.as_deref() == Some(named.name.as_str())
                            && d.tokens.iter().any(|t| toks.contains(t))
                    });
                    (named.file == flag_file && !shadowed).then(|| case.args.clone())
                }
                (None, Win::Many { .. }) if self.subcommand_owns_options => None,
                (None, _) => Some(case.args.clone()),
                (Some(_), Win::One { command, after }) if scope_commands.contains(command) => {
                    Some(case.args[*after..].to_vec())
                }
                _ => None,
            }
        };
        let mut cases = BTreeSet::new();
        let mut after_option = BTreeSet::new();
        for (i, case) in self.read_ones() {
            let Some(args) = slice(i, case) else {
                continue;
            };
            match flag_hit(&args, &toks) {
                Hit::Named => {
                    cases.insert(case.reference.clone());
                }
                Hit::AfterOption => {
                    after_option.insert(case.reference.clone());
                }
                Hit::Absent => {}
            }
        }
        if cases.is_empty() {
            let at = scope
                .as_ref()
                .map_or(String::new(), |s| format!(" of `{s}`"));
            let unread = self.unread_note(|i, case| {
                slice(i, case).is_some_and(|args| flag_hit(&args, &toks) != Hit::Absent)
            });
            if let Some(unread) = unread {
                return uncovered(format!("{unread}: bind a case"));
            }
            if after_option.is_empty() {
                return uncovered(format!("no recorded case passes `{name}`{at}"));
            }
            return uncovered(format!(
                "`{name}`{at} appears only right after an option that may take it as a value ({})",
                cite(&after_option)
            ));
        }
        Verdict::matched("cli-flag", cases)
    }

    pub fn env(&self, o: &Obligation) -> Verdict {
        let candidate =
            Some(json!({ "args": [], "env": { o.name.as_str(): "<value>" } }).to_string());
        let mut cases = BTreeSet::new();
        let mut empty = BTreeSet::new();
        for (_, case) in self.read_ones() {
            match case.env.get(&o.name) {
                Some(value) if !value.trim().is_empty() => {
                    cases.insert(case.reference.clone());
                }
                Some(_) => {
                    empty.insert(case.reference.clone());
                }
                None => {}
            }
        }
        if !cases.is_empty() {
            return Verdict::matched("cli-env", cases);
        }
        let unread =
            self.unread_note(|_, case| case.env.get(&o.name).is_some_and(|v| !v.trim().is_empty()));
        let note = if let Some(unread) = unread {
            format!("{unread}: bind a case")
        } else if empty.is_empty() {
            format!("no recorded CLI case sets `{}`", o.name)
        } else {
            format!("`{}` set to an empty value in {}", o.name, cite(&empty))
        };
        Verdict::uncovered(note, candidate)
    }
}

/// Why the registry's commands and flags do not allow explaining a command line: a family that
/// is absent or open (`partial`, `unknown`), or an unread site. `None`: they allow it.
fn closed_reason(ledger: &Ledger) -> Option<String> {
    for family in [Family::Command, Family::Flag] {
        match ledger.families.iter().find(|f| f.family == family) {
            None => return Some(format!("the ledger has no {} family", family.label())),
            Some(f) if f.completeness.is_open() => {
                return Some(format!(
                    "the {} family is {}",
                    family.label(),
                    f.completeness.label()
                ));
            }
            Some(_) => {}
        }
        if let Some(u) = ledger.unresolved.iter().find(|u| u.family == family) {
            return Some(format!(
                "a {} site is not read (`{}`)",
                family.label(),
                u.site
            ));
        }
    }
    None
}

/// Is a case read? `Ok` only if the registry explains each of its tokens before `--`; otherwise
/// the reason. This is the only function that decides it, written refusal first: nothing is read
/// until a condition is met.
fn read_case(
    commands: &[Command],
    flags: &[Declared],
    status: RecordedStatus,
    args: &[String],
    win: &Win,
) -> Result<(), String> {
    // 0. A case proves nothing if it does not record exit 0: a program that fails did not
    // exercise what its arguments name.
    match status {
        RecordedStatus::Code(0) => {}
        RecordedStatus::Code(c) => return Err(format!("it records exit code {c}")),
        RecordedStatus::Failed => return Err("it records a failed run".to_string()),
        RecordedStatus::Interrupted => return Err("it records an interrupted run".to_string()),
        RecordedStatus::Skipped => return Err("it is skipped".to_string()),
    }
    let before = before_separator(args);
    // 2. Help and version: the list removes, it never allows.
    if let Some(a) = before.iter().find(|a| informational(a)) {
        return Err(format!("`{a}` is a help or version spelling"));
    }
    // 3. Command words, when the registry declares any.
    if !commands.is_empty() {
        if before.is_empty() {
            return Err("it has no arguments before `--`".to_string());
        }
        // A case that puts an option before the command names no command: not read.
        if starts_with_option(args) {
            return Err("it puts an option before the command".to_string());
        }
        match win {
            Win::None => {
                return Err(format!("`{}` is not a declared command or alias", args[0]));
            }
            Win::One { after, .. } | Win::Many { after, .. } => {
                match subcommand_problem(commands, args, *after) {
                    Some(Subcommand::Missing) => {
                        let parent = args[..*after].join(" ");
                        return Err(format!("`{parent}` is given no subcommand"));
                    }
                    Some(Subcommand::Undeclared(word)) => {
                        let parent = args[..*after].join(" ");
                        return Err(format!(
                            "`{word}` is not a declared subcommand of `{parent}`"
                        ));
                    }
                    None => {}
                }
            }
        }
    }
    // 1. Options: each one is a spelling declared for the case's scope.
    let mut spellings: BTreeSet<&str> = BTreeSet::new();
    let mut swallowing: Option<&str> = None;
    // The spellings of the scope's options that take the rest of the line.
    let mut rest_options: BTreeSet<&str> = BTreeSet::new();
    for f in flags {
        let in_scope = match (&f.scope, win) {
            (None, _) => true,
            (Some(s), Win::One { command, .. }) => in_command(&commands[*command], &f.file, s),
            (Some(s), Win::Many { all, .. }) => {
                all.iter().any(|c| in_command(&commands[*c], &f.file, s))
            }
            (Some(_), Win::None) => false,
        };
        if in_scope {
            spellings.extend(f.tokens.iter().map(String::as_str));
            if f.rest_option {
                rest_options.extend(f.tokens.iter().map(String::as_str));
            }
            if swallowing.is_none() {
                swallowing = f.remainder.as_deref();
            }
        }
    }
    for a in before {
        if !a.starts_with('-') || a.len() < 2 {
            continue;
        }
        let name = if a.starts_with("--") {
            a.split_once('=').map_or(a.as_str(), |(n, _)| n)
        } else {
            a.as_str()
        };
        if !spellings.contains(name) {
            return Err(format!("`{a}` is not a declared option"));
        }
    }
    // 5. An option that takes the rest of the line (`nargs=argparse.REMAINDER`) swallows the
    // options written after it: `build --rest a --fast` exits 0 without `--fast` having been
    // read. Only the first occurrence counts; with no option after it, the option can still be
    // credited.
    if let Some(at) = before.iter().position(|a| {
        let name = if a.starts_with("--") {
            a.split_once('=').map_or(a.as_str(), |(n, _)| n)
        } else {
            a.as_str()
        };
        rest_options.contains(name)
    }) && let Some(next) = before[at + 1..]
        .iter()
        .find(|a| a.starts_with('-') && a.len() > 1)
    {
        return Err(format!(
            "`{}` takes the rest of the line: `{next}` after it may belong to it",
            before[at]
        ));
    }
    // 4. A positional that takes the rest of the line (`argparse.REMAINDER`) swallows the options
    // written after a word: `build src x --fast` exits 0 without `--fast` having been read.
    // Overcautious on purpose (`--out f --fast` is refused too): when in doubt, the case is not
    // read.
    if let Some(rest) = swallowing {
        let words = match win {
            Win::One { after, .. } | Win::Many { after, .. } => *after,
            Win::None => 0,
        };
        if option_after_plain_word(before.get(words..).unwrap_or_default()) {
            return Err(format!(
                "its command takes the rest of the line (`{rest}`): an option after a plain \
                 word may belong to it"
            ));
        }
    }
    Ok(())
}

/// Does an option token (`-x`, `--x`) come after a token that is not one?
fn option_after_plain_word(tokens: &[String]) -> bool {
    let mut plain = false;
    for t in tokens {
        if t.starts_with('-') && t.len() > 1 {
            if plain {
                return true;
            }
        } else {
            plain = true;
        }
    }
    false
}

/// The word of a positional written `<rest...>`, `[rest]`, `<rest>`.
fn positional_word(name: &str) -> String {
    name.trim_matches(|c| matches!(c, '<' | '>' | '[' | ']'))
        .trim_end_matches("...")
        .to_string()
}

/// Does the command's name, or one of its aliases, appear before `--` in these arguments?
fn names_command(c: &Command, args: &[String]) -> bool {
    let before = before_separator(args);
    c.variants
        .iter()
        .any(|v| !v.is_empty() && before.windows(v.len()).any(|w| w == v.as_slice()))
}

/// Is the flag `scope` of the file `file` the one of this command?
fn in_command(c: &Command, file: &str, scope: &str) -> bool {
    c.file == file && c.name == scope
}

/// A help or version spelling, alone or as `--name=value`?
fn informational(arg: &str) -> bool {
    let name = if arg.starts_with("--") {
        arg.split_once('=').map_or(arg, |(n, _)| n)
    } else {
        arg
    };
    INFORMATIONAL.contains(&name)
}

/// What is wrong after the first `after` words, when those have declared subcommands.
enum Subcommand<'a> {
    /// No word follows: end of the arguments, an option or `--`.
    Missing,
    /// The word that follows is not a declared subcommand.
    Undeclared(&'a str),
}

/// Are the subcommands declared under these words satisfied by what follows? `None` if the
/// words have no declared subcommand, or if the next word is one.
fn subcommand_problem<'a>(
    commands: &[Command],
    args: &'a [String],
    after: usize,
) -> Option<Subcommand<'a>> {
    let prefix = &args[..after];
    let subs: Vec<&Vec<String>> = commands
        .iter()
        .flat_map(|c| c.variants.iter())
        .filter(|w| w.len() > after && w[..after] == *prefix)
        .collect();
    if subs.is_empty() {
        return None;
    }
    // A missing word, an option or `--` in that place: the subcommand is absent.
    let next = match before_separator(args).get(after) {
        Some(next) if !next.starts_with('-') => next,
        _ => return Some(Subcommand::Missing),
    };
    if subs.iter().any(|w| w[after] == *next) {
        return None;
    }
    Some(Subcommand::Undeclared(next.as_str()))
}

/// The arguments before `--`.
fn before_separator(args: &[String]) -> &[String] {
    let end = args.iter().position(|a| a == "--").unwrap_or(args.len());
    &args[..end]
}

/// Is the first argument an option (`-x`, `--x`), and not a word, `--` or a lone `-`?
fn starts_with_option(args: &[String]) -> bool {
    args.first()
        .is_some_and(|a| a.starts_with('-') && a.len() > 1 && a != "--")
}

/// The command named by the first words of `args`, read from `args[0]`.
fn win(commands: &[Command], args: &[String]) -> Win {
    if args.is_empty() || starts_with_option(args) {
        return Win::None;
    }
    let mut found: Vec<(usize, usize)> = Vec::new();
    for (i, c) in commands.iter().enumerate() {
        let best = c
            .variants
            .iter()
            .filter(|words| args.len() >= words.len() && args[..words.len()] == words[..])
            .map(Vec::len)
            .max();
        if let Some(len) = best {
            found.push((i, len));
        }
    }
    let Some(longest) = found.iter().map(|(_, len)| *len).max() else {
        return Win::None;
    };
    let winners: Vec<(usize, usize)> = found
        .into_iter()
        .filter(|(_, len)| *len == longest)
        .collect();
    match winners.as_slice() {
        [(command, len)] => Win::One {
            command: *command,
            after: *len,
        },
        _ => Win::Many {
            all: winners.iter().map(|(i, _)| *i).collect(),
            after: longest,
        },
    }
}

/// The commands of the same file that carry the name `scope`.
fn scope_commands(commands: &[Command], o: &Obligation, scope: &str) -> Vec<usize> {
    let file = file_of(o);
    commands
        .iter()
        .enumerate()
        .filter(|(_, c)| c.file == file && c.name == scope)
        .map(|(i, _)| i)
        .collect()
}

/// What `flag_hit` finds of a flag in some arguments.
#[derive(Debug, PartialEq, Eq)]
enum Hit {
    /// Written where it cannot be the value of another option.
    Named,
    /// Written, but only right after an option that could take it as a value.
    AfterOption,
    Absent,
}

/// Is one of the spellings passed as an argument, alone or as `--name=value`, before `--`? The
/// argument before it must not be an option (except `--name=value`, which already carries its
/// value): otherwise it may be the value of that option. The first argument of the slice has no
/// predecessor.
fn flag_hit(args: &[String], tokens: &[String]) -> Hit {
    let args = before_separator(args);
    let mut after_option = false;
    for (i, a) in args.iter().enumerate() {
        let named = tokens.iter().any(|t| {
            a == t
                || (t.starts_with("--")
                    && a.strip_prefix(t.as_str())
                        .is_some_and(|rest| rest.starts_with('=')))
        });
        if !named {
            continue;
        }
        let free = i == 0 || {
            let before = args[i - 1].as_str();
            !before.starts_with('-') || (before.starts_with("--") && before.contains('='))
        };
        if free {
            return Hit::Named;
        }
        after_option = true;
    }
    if after_option {
        Hit::AfterOption
    } else {
        Hit::Absent
    }
}

/// The ways to write a command: its name, and each alias in place of its last word.
fn variants(o: &Obligation) -> Vec<Vec<String>> {
    let words: Vec<String> = o.name.split_whitespace().map(str::to_string).collect();
    let mut out = vec![words.clone()];
    for alias in aliases(o) {
        let mut v = words.clone();
        v.pop();
        v.extend(alias.split_whitespace().map(str::to_string));
        if !v.is_empty() && !out.contains(&v) {
            out.push(v);
        }
    }
    out
}

/// The aliases that a command's detail declares: `alias s, t` (TS) or `aliases: a, b` (Python).
fn aliases(o: &Obligation) -> Vec<String> {
    let mut out = Vec::new();
    for segment in o.detail.as_deref().unwrap_or_default().split("; ") {
        let segment = segment.trim();
        let list = segment
            .strip_prefix("aliases: ")
            .or_else(|| segment.strip_prefix("alias "));
        if let Some(list) = list {
            out.extend(
                list.split(',')
                    .map(str::trim)
                    .filter(|a| !a.is_empty())
                    .map(str::to_string),
            );
        }
    }
    out
}

/// The scope command and the name of a flag, read from its id
/// (`flag:<file>#<command>/<name>` or `flag:<file>#<name>`, suffix `~N` dropped).
fn scope_and_name(o: &Obligation) -> (Option<String>, String) {
    let file = file_of(o);
    let rest =
        o.id.strip_prefix(&format!("flag:{file}#"))
            .unwrap_or(o.name.as_str());
    let rest = match rest.rsplit_once('~') {
        Some((head, n)) if !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) => head,
        _ => rest,
    };
    match rest.rsplit_once('/') {
        Some((scope, name)) => (Some(scope.to_string()), name.to_string()),
        None => (None, rest.to_string()),
    }
}

/// The words of the form `-x` in the name and detail of a flag: its ways of being written.
fn tokens(o: &Obligation) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let detail = o.detail.as_deref().unwrap_or_default();
    for t in std::iter::once(o.name.as_str())
        .chain(detail.split(|c: char| c.is_whitespace() || c == ',' || c == ';'))
    {
        if t.len() > 1 && t.starts_with('-') && !out.iter().any(|x| x == t) {
            out.push(t.to_string());
        }
    }
    out
}

/// The value marker of a flag: `<n>` or `[x]` (commander), `(number)` (yargs). Python gives
/// none. It is used only to write the candidate line: the binding rule does not use it.
fn value_marker(o: &Obligation) -> Option<String> {
    o.detail
        .as_deref()
        .unwrap_or_default()
        .split_whitespace()
        .find_map(|t| {
            let inner = t
                .strip_prefix('<')
                .and_then(|r| r.strip_suffix('>'))
                .or_else(|| t.strip_prefix('[').and_then(|r| r.strip_suffix(']')))
                .or_else(|| {
                    t.strip_prefix('(')
                        .and_then(|r| r.strip_suffix(')'))
                        .filter(|r| !matches!(*r, "boolean" | "count"))
                })?;
            (!inner.is_empty()).then(|| inner.to_string())
        })
}

fn command_candidate(o: &Obligation) -> String {
    let mut args: Vec<String> = o.name.split_whitespace().map(str::to_string).collect();
    for segment in o.detail.as_deref().unwrap_or_default().split("; ") {
        if segment.starts_with('<') || segment.starts_with('[') {
            args.extend(segment.split_whitespace().map(str::to_string));
        }
    }
    json!({ "args": args }).to_string()
}

fn flag_candidate(o: &Obligation) -> String {
    let (scope, name) = scope_and_name(o);
    let mut args: Vec<String> = scope
        .iter()
        .flat_map(|s| s.split_whitespace())
        .map(str::to_string)
        .collect();
    args.push(name);
    if let Some(marker) = value_marker(o) {
        args.push(format!("<{marker}>"));
    }
    json!({ "args": args }).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::obligations::Obligation;

    fn flag(id: &str, name: &str, detail: Option<&str>) -> Obligation {
        Obligation {
            id: id.to_string(),
            family: Family::Flag,
            name: name.to_string(),
            site: "cli.ts:1".to_string(),
            unit: None,
            detail: detail.map(str::to_string),
        }
    }

    fn a(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn a_flag_id_gives_its_command_and_name() {
        let o = flag("flag:cli.ts#serve/--port", "--port", Some("-p <number>"));
        assert_eq!(
            scope_and_name(&o),
            (Some("serve".to_string()), "--port".to_string())
        );
        let o = flag("flag:cli.ts#db migrate/--steps~2", "--steps", None);
        assert_eq!(
            scope_and_name(&o),
            (Some("db migrate".to_string()), "--steps".to_string())
        );
        let o = flag("flag:cli.ts#--verbose", "--verbose", Some("-v"));
        assert_eq!(scope_and_name(&o), (None, "--verbose".to_string()));
    }

    #[test]
    fn spellings_come_from_the_name_and_the_aliases_of_the_detail() {
        let o = flag("flag:a#--port", "--port", Some("-p <number>"));
        assert_eq!(tokens(&o), vec!["--port", "-p"]);
        let o = flag("flag:a#--debug", "--debug", Some("--no-debug, -d"));
        assert_eq!(tokens(&o), vec!["--debug", "--no-debug", "-d"]);
        assert_eq!(value_marker(&o), None);
    }

    #[test]
    fn a_value_marker_is_read_from_commander_and_yargs_forms_only() {
        let o = flag("flag:a#--port", "--port", Some("-p <number>"));
        assert_eq!(value_marker(&o).as_deref(), Some("number"));
        let o = flag("flag:a#--n", "--n", Some("(number)"));
        assert_eq!(value_marker(&o).as_deref(), Some("number"));
        let o = flag("flag:a#--q", "--q", Some("(boolean)"));
        assert_eq!(value_marker(&o), None);
        let o = flag("flag:a#--q", "--q", Some("(count)"));
        assert_eq!(value_marker(&o), None);
    }

    #[test]
    fn a_flag_is_named_alone_or_with_an_equals_sign_never_after_the_separator() {
        let toks = a(&["--port", "-p"]);
        assert_eq!(flag_hit(&a(&["serve", "--port", "1"]), &toks), Hit::Named);
        assert_eq!(flag_hit(&a(&["serve", "--port=1"]), &toks), Hit::Named);
        assert_eq!(flag_hit(&a(&["-p", "1"]), &toks), Hit::Named);
        assert_eq!(flag_hit(&a(&["serve", "--portal"]), &toks), Hit::Absent);
        assert_eq!(flag_hit(&a(&["serve", "--", "--port"]), &toks), Hit::Absent);
        assert_eq!(flag_hit(&a(&["serve", "-p1"]), &toks), Hit::Absent);
    }

    #[test]
    fn a_flag_right_after_an_option_may_be_its_value() {
        let toks = a(&["--port"]);
        // Right after another option: it may be its value.
        assert_eq!(
            flag_hit(&a(&["d", "--host", "--port"]), &toks),
            Hit::AfterOption
        );
        // After a value or after `--name=value`, the flag is a real flag.
        assert_eq!(flag_hit(&a(&["--host", "h", "--port"]), &toks), Hit::Named);
        assert_eq!(flag_hit(&a(&["--host=h", "--port"]), &toks), Hit::Named);
        // One free place is enough.
        assert_eq!(
            flag_hit(&a(&["--host", "--port", "x", "--port"]), &toks),
            Hit::Named
        );
    }

    fn decl(scope: Option<&str>, file: &str, tokens: &[&str]) -> Declared {
        Declared {
            scope: scope.map(str::to_string),
            file: file.to_string(),
            tokens: a(tokens),
            remainder: None,
            rest_option: false,
        }
    }

    /// A declared option that takes the rest of the line.
    fn rest_decl(scope: Option<&str>, file: &str, tokens: &[&str]) -> Declared {
        Declared {
            rest_option: true,
            ..decl(scope, file, tokens)
        }
    }

    #[test]
    fn a_remainder_positional_refuses_an_option_after_a_plain_word() {
        let (commands, mut flags) = registry();
        // `serve` takes the rest of the line.
        flags.push(Declared {
            scope: Some("serve".to_string()),
            file: "a".to_string(),
            tokens: Vec::new(),
            remainder: Some("rest".to_string()),
            rest_option: false,
        });
        let refused = |args: &[&str]| read(&commands, &flags, args).unwrap_err();
        for args in [
            &["serve", "src", "x", "--verbose"][..],
            &["serve", "--port", "1", "--verbose"],
            &["serve", "x", "-v"],
        ] {
            let why = refused(args);
            assert!(why.contains("takes the rest of the line (`rest`)"), "{why}");
        }
        // Options before any word, words alone and anything after `--` are read.
        for args in [
            &["serve", "--verbose", "src", "x"][..],
            &["serve", "src", "x"],
            &["serve", "--verbose"],
            &["serve", "src", "--", "--verbose"],
            &["serve", "-"],
        ] {
            assert_eq!(read(&commands, &flags, args), Ok(()), "{args:?}");
        }
        // Another command of the registry is not concerned.
        assert_eq!(
            read(&commands, &flags, &["db", "migrate", "x", "--steps", "1"]),
            Ok(())
        );
    }

    #[test]
    fn a_global_remainder_positional_counts_from_the_command_words() {
        let (commands, mut flags) = registry();
        flags.push(Declared {
            scope: None,
            file: "a".to_string(),
            tokens: Vec::new(),
            remainder: Some("rest".to_string()),
            rest_option: false,
        });
        // The command word itself is not a plain word before the option.
        assert_eq!(read(&commands, &flags, &["serve", "--verbose"]), Ok(()));
        assert!(read(&commands, &flags, &["serve", "x", "--verbose"]).is_err());
        // Without a declared command, every word counts.
        let global = vec![Declared {
            scope: None,
            file: "a".to_string(),
            tokens: a(&["--fast"]),
            remainder: Some("rest".to_string()),
            rest_option: false,
        }];
        assert!(read(&[], &global, &["build", "--fast"]).is_err());
        assert_eq!(read(&[], &global, &["--fast", "build"]), Ok(()));
    }

    #[test]
    fn an_option_that_takes_the_rest_of_the_line_refuses_an_option_after_it() {
        let (commands, mut flags) = registry();
        flags.push(rest_decl(Some("serve"), "a", &["--rest", "-r"]));
        let refused = |args: &[&str]| read(&commands, &flags, args).unwrap_err();
        for args in [
            &["serve", "--rest", "x", "--verbose"][..],
            &["serve", "--rest", "--verbose"],
            &["serve", "--rest=x", "--port", "1"],
            &["serve", "-r", "x", "-v"],
            // The option before it changes nothing: what follows `--rest` is its own.
            &["serve", "--port", "1", "--rest", "x", "--host", "h"],
        ] {
            let why = refused(args);
            assert!(
                why.contains("takes the rest of the line"),
                "{args:?}: {why}"
            );
        }
        // No option after it, nothing after `--`, or an option that is not its own before
        // it: the case is read.
        for args in [
            &["serve", "--rest", "x", "y"][..],
            &["serve", "--rest"],
            &["serve", "--verbose", "--rest", "x"],
            &["serve", "--rest", "x", "--", "--verbose"],
            &["serve", "--port", "1"],
        ] {
            assert_eq!(read(&commands, &flags, args), Ok(()), "{args:?}");
        }
        // Another command is not concerned by an option of `serve`.
        assert_eq!(
            read(&commands, &flags, &["db", "migrate", "--steps", "1", "-v"]),
            Ok(())
        );
    }

    #[test]
    fn a_global_option_that_takes_the_rest_of_the_line_is_refused_the_same_way() {
        let (commands, mut flags) = registry();
        flags.push(rest_decl(None, "a", &["--rest"]));
        assert!(read(&commands, &flags, &["serve", "--rest", "x", "-v"]).is_err());
        assert_eq!(read(&commands, &flags, &["serve", "--rest", "x"]), Ok(()));
        // Without a declared command too.
        let global = vec![
            rest_decl(None, "a", &["--rest"]),
            decl(None, "a", &["--fast"]),
        ];
        assert!(read(&[], &global, &["--rest", "x", "--fast"]).is_err());
        assert_eq!(read(&[], &global, &["--fast", "--rest", "x"]), Ok(()));
    }

    #[test]
    fn an_option_marked_as_taking_the_rest_of_the_line_is_read_from_its_detail() {
        let marked = |d: Option<&str>| flag("flag:a#--rest", "--rest", d).is_remainder_option();
        assert!(marked(Some("takes the rest of the line")));
        assert!(marked(Some("-r; takes the rest of the line")));
        assert!(!marked(Some("-r")));
        assert!(!marked(None));
        // The segment must be exact: an alias or a type that looks like it is not one.
        assert!(!marked(Some("takes the rest of the line today")));
        // Its aliases remain spellings of the option.
        let o = flag(
            "flag:a#--rest",
            "--rest",
            Some("-r; takes the rest of the line"),
        );
        assert_eq!(tokens(&o), vec!["--rest", "-r"]);
    }

    #[test]
    fn the_word_of_a_positional_is_read_from_its_name() {
        assert_eq!(positional_word("<rest...>"), "rest");
        assert_eq!(positional_word("[rest...]"), "rest");
        assert_eq!(positional_word("<rest>"), "rest");
    }

    /// The registry of the tests: `serve` and `db` with `db migrate`, a global flag
    /// `--verbose`/`-v`, `--port`/`-p` for `serve`, and `--helpful` declared nowhere.
    fn registry() -> (Vec<Command>, Vec<Declared>) {
        (
            vec![
                command("command:a#serve", "serve", "a"),
                command("command:a#db", "db", "a"),
                command("command:a#db migrate", "db migrate", "a"),
            ],
            vec![
                decl(None, "a", &["--verbose", "-v"]),
                decl(Some("serve"), "a", &["--port", "-p"]),
                decl(Some("serve"), "a", &["--host"]),
                decl(Some("db migrate"), "a", &["--steps"]),
            ],
        )
    }

    fn read(commands: &[Command], flags: &[Declared], args: &[&str]) -> Result<(), String> {
        let args = a(args);
        read_case(
            commands,
            flags,
            RecordedStatus::Code(0),
            &args,
            &win(commands, &args),
        )
    }

    #[test]
    fn a_case_is_read_only_when_every_option_before_the_separator_is_declared() {
        let (commands, flags) = registry();
        let ok = |args: &[&str]| read(&commands, &flags, args);
        assert_eq!(ok(&["serve", "-p", "1", "--verbose"]), Ok(()));
        assert_eq!(ok(&["serve", "--port=1", "--host", "h"]), Ok(()));
        assert_eq!(ok(&["serve", "-v"]), Ok(()));
        assert_eq!(
            ok(&["-v", "serve"]),
            Err("it puts an option before the command".to_string())
        );
        assert_eq!(
            ok(&["--config", "serve"]),
            Err("it puts an option before the command".to_string())
        );
        assert_eq!(ok(&["serve", "--", "--anything", "-fh"]), Ok(()));
        // A cluster, a prefix, an unknown option, a value that looks like an option: not read.
        for args in [
            &["serve", "-pv"][..],
            &["serve", "--por"],
            &["serve", "--vers"],
            &["serve", "--nope"],
            &["serve", "--host", "-h"],
            &["serve", "--port", "-5"],
            &["serve", "-p=1"],
        ] {
            let why = ok(args).unwrap_err();
            assert!(
                why.contains("is not a declared option") || why.contains("help or version"),
                "{args:?}: {why}"
            );
        }
        // An option of another command is not declared for this one.
        assert!(ok(&["db", "--port", "1"]).is_err());
        assert!(ok(&["serve", "--steps", "1"]).is_err());
    }

    #[test]
    fn an_undeclared_spelling_is_not_read_even_if_it_looks_like_a_declared_one() {
        let (commands, mut flags) = registry();
        assert!(read(&commands, &flags, &["serve", "--helpful"]).is_err());
        // Declared, it is an ordinary flag.
        flags.push(decl(Some("serve"), "a", &["--helpful"]));
        assert_eq!(read(&commands, &flags, &["serve", "--helpful"]), Ok(()));
    }

    #[test]
    fn help_and_version_spellings_make_a_case_unread_even_when_declared() {
        let (commands, mut flags) = registry();
        flags.push(decl(None, "a", &["--version", "-V"]));
        flags.push(decl(None, "a", &["--help", "-h"]));
        for args in [
            &["serve", "--help"][..],
            &["serve", "-h"],
            &["serve", "--version"],
            &["serve", "-V"],
            &["serve", "--version=1"],
            &["serve", "--help=x"],
        ] {
            let why = read(&commands, &flags, args).unwrap_err();
            assert!(why.contains("help or version"), "{args:?}: {why}");
        }
        // After the separator it is a plain argument.
        assert_eq!(read(&commands, &flags, &["serve", "--", "--help"]), Ok(()));
    }

    #[test]
    fn a_first_word_must_be_a_declared_command_and_a_subcommand_must_be_declared() {
        let (commands, flags) = registry();
        let why = read(&commands, &flags, &["help", "serve"]).unwrap_err();
        assert!(why.contains("`help` is not a declared command"), "{why}");
        assert!(read(&commands, &flags, &["help", "--verbose"]).is_err());
        assert!(
            read(&commands, &flags, &[])
                .unwrap_err()
                .contains("no arguments")
        );
        let why = read(&commands, &flags, &["db", "help"]).unwrap_err();
        assert!(why.contains("not a declared subcommand of `db`"), "{why}");
        assert_eq!(
            read(&commands, &flags, &["db", "migrate", "--steps", "2"]),
            Ok(())
        );
        // A group with declared subcommands needs one: nothing after it, an option or `--`.
        for args in [&["db"][..], &["db", "--verbose"], &["db", "--", "migrate"]] {
            let why = read(&commands, &flags, args).unwrap_err();
            assert_eq!(why, "`db` is given no subcommand", "{args:?}");
        }
        assert_eq!(read(&commands, &flags, &["serve", "-"]), Ok(()));
        // A command without subcommands takes its positionals.
        assert_eq!(read(&commands, &flags, &["serve", "dir"]), Ok(()));
    }

    #[test]
    fn only_an_exit_code_of_zero_reads_a_case() {
        let (commands, flags) = registry();
        let args = a(&["serve", "--port", "1"]);
        let w = win(&commands, &args);
        let run = |s| read_case(&commands, &flags, s, &args, &w);
        assert_eq!(run(RecordedStatus::Code(0)), Ok(()));
        assert_eq!(
            run(RecordedStatus::Code(2)),
            Err("it records exit code 2".to_string())
        );
        assert_eq!(
            run(RecordedStatus::Code(1)),
            Err("it records exit code 1".to_string())
        );
        assert_eq!(
            run(RecordedStatus::Failed),
            Err("it records a failed run".to_string())
        );
        assert_eq!(
            run(RecordedStatus::Interrupted),
            Err("it records an interrupted run".to_string())
        );
        assert_eq!(
            run(RecordedStatus::Skipped),
            Err("it is skipped".to_string())
        );
    }

    #[test]
    fn a_flag_scoped_to_a_command_the_registry_does_not_list_is_not_declared() {
        // The registry has a flag scoped to `serve` but no command: no window, so the flag is
        // declared for no case.
        let flags = vec![decl(Some("serve"), "a", &["--port"])];
        assert!(read(&[], &flags, &["--port", "1"]).is_err());
        let global = vec![decl(None, "a", &["--port"])];
        assert_eq!(read(&[], &global, &["--port", "1"]), Ok(()));
    }

    #[test]
    fn without_a_declared_command_only_the_options_are_judged() {
        let flags = vec![decl(None, "a", &["--verbose"])];
        assert_eq!(read(&[], &flags, &[]), Ok(()));
        assert_eq!(read(&[], &flags, &["whatever", "--verbose"]), Ok(()));
        assert!(read(&[], &flags, &["--nope"]).is_err());
        assert!(read(&[], &flags, &["-h"]).is_err());
    }

    #[test]
    fn only_a_leading_option_hides_the_command() {
        assert!(starts_with_option(&a(&["--config", "serve"])));
        assert!(starts_with_option(&a(&["-vc", "serve"])));
        assert!(!starts_with_option(&a(&["-", "serve"])));
        assert!(!starts_with_option(&a(&["serve", "--config"])));
        assert!(!starts_with_option(&a(&[])));
    }

    #[test]
    fn aliases_are_read_from_both_detail_forms() {
        let mut o = flag(
            "command:a#serve",
            "serve",
            Some("<dir>; alias s, t; default command"),
        );
        o.family = Family::Command;
        assert_eq!(aliases(&o), vec!["s", "t"]);
        o.detail = Some("aliases: a, b".to_string());
        assert_eq!(aliases(&o), vec!["a", "b"]);
        assert_eq!(variants(&o), vec![vec!["serve"], vec!["a"], vec!["b"]]);
        let mut sub = flag("command:a#db migrate", "db migrate", Some("alias m"));
        sub.family = Family::Command;
        assert_eq!(variants(&sub), vec![vec!["db", "migrate"], vec!["db", "m"]]);
    }

    fn command(id: &str, name: &str, site: &str) -> Command {
        Command {
            id: id.to_string(),
            file: site.to_string(),
            name: name.to_string(),
            variants: vec![name.split_whitespace().map(str::to_string).collect()],
        }
    }

    #[test]
    fn a_command_is_read_from_the_first_word_and_the_longest_wins() {
        let commands = vec![
            command("command:a#db", "db", "a"),
            command("command:a#db migrate", "db migrate", "a"),
        ];
        assert!(matches!(
            win(&commands, &a(&["db", "migrate", "--steps"])),
            Win::One {
                command: 1,
                after: 2
            }
        ));
        assert!(matches!(win(&commands, &a(&["x", "db"])), Win::None));
        assert!(matches!(win(&commands, &a(&["--v", "db"])), Win::None));
        assert!(matches!(win(&commands, &[]), Win::None));
    }

    #[test]
    fn the_same_command_in_two_files_is_not_told_apart() {
        let commands = vec![
            command("command:a#serve", "serve", "a"),
            command("command:b#serve", "serve", "b"),
        ];
        assert!(matches!(
            win(&commands, &a(&["serve"])),
            Win::Many { all, after: 1 } if all == vec![0, 1]
        ));
    }
}
