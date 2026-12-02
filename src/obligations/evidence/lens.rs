//! What the registry and the recorded cases say about a line of the fallback journal
//! (`obligations fallbacks`).
//!
//! Nothing is rewritten here: `explains` of the two indexes calls the rules that bind a case
//! (`read_case`, `place`), and the candidates are computed with those same indexes, to which the
//! explained lines are added as in-memory cases. The files that are opened (the `.stdin` of a
//! case) go through `open_bytes`, the guard of the other reads, and only when the arguments are
//! already equal.
//!
//! Everything is written refusal first: a refused file, a stdin that cannot be read or a line
//! that the journal marks `lossy` records nothing and explains nothing.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::app::{CASES_DIR, RecordedCase, RecordedStatus, RecordedStdin};
use crate::http::{RecordedBody, RecordedRequest};
use crate::obligations::standing::fnv16;
use crate::obligations::{Family, Ledger, Obligation};
use crate::walk::Canonical;

use super::{OpenedBytes, Sources, cli, env, open_bytes, routes};

/// The length and the FNV-1a digest of a stdin or a body, as the journal writes them.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Digest {
    pub bytes: u64,
    pub fnv: String,
}

impl Digest {
    fn of(bytes: &[u8]) -> Self {
        Self {
            bytes: bytes.len() as u64,
            fnv: fnv16(bytes),
        }
    }
}

/// Is the body of a recorded case that of a fallback (`None`: the fallback had none)? An empty
/// body counts as no body; a body that the case's header does not give (`Unread`) is the body
/// of no fallback, neither "no body" nor anything else.
fn same_body(sent: &RecordedBody, want: Option<&Digest>) -> bool {
    match (sent, want) {
        (RecordedBody::None, None) => true,
        (RecordedBody::Bytes(bytes), None) => bytes.is_empty(),
        (RecordedBody::Bytes(bytes), Some(want)) => !bytes.is_empty() && &Digest::of(bytes) == want,
        (RecordedBody::None, Some(_)) | (RecordedBody::Unread, _) => false,
    }
}

/// A command line explained by the registry: its in-memory name and its arguments.
pub(crate) struct CliProbe {
    pub name: String,
    pub args: Vec<String>,
}

/// A request explained by the registry: its in-memory name, its method and its target.
pub(crate) struct HttpProbe {
    pub name: String,
    pub method: String,
    pub target: String,
}

pub(crate) struct Lens {
    root: PathBuf,
    sources: Sources,
    cli: cli::Index,
    http: routes::Index,
}

impl Lens {
    /// Reads the cases of the repository `root` and prepares the rules of the ledger `ledger`.
    pub fn load(root: &Path, ledger: &Ledger) -> Result<Self> {
        let root = root
            .canonical()
            .with_context(|| format!("finding {}", root.display()))?;
        let sources = Sources::read(&root)?;
        let cli = cli::Index::new(ledger, &sources.cli);
        let http = routes::Index::new(ledger, &sources.http, sources.config.as_ref());
        Ok(Self {
            root,
            sources,
            cli,
            http,
        })
    }

    /// Does a recorded CLI case have exactly these arguments, an exit 0 and, if the journal line
    /// carries a stdin, a stdin of the same length and digest? Without a stdin in the line (the
    /// original inherited the terminal), the arguments are enough.
    /// A case that adds environment variables records nothing: the fallback's environment is
    /// not in the journal, and the same argument could do something else.
    pub fn cli_recorded(&self, args: &[String], stdin: Option<&Digest>) -> bool {
        self.sources.cli.iter().any(|case| {
            case.status == RecordedStatus::Code(0)
                && case.env_add.is_empty()
                && case.args == args
                && stdin.is_none_or(|want| self.case_stdin(case).is_some_and(|got| &got == want))
        })
    }

    /// The stdin of a case, `None` if it cannot be read (refused file): the case then records
    /// nothing. A case without a stdin sends an empty stdin, like `replay`.
    fn case_stdin(&self, case: &RecordedCase) -> Option<Digest> {
        match &case.stdin {
            RecordedStdin::Inline(text) => Some(Digest::of(text.as_bytes())),
            RecordedStdin::File(file) => {
                match open_bytes(&self.root, &format!("{CASES_DIR}/{file}")) {
                    OpenedBytes::Absent => Some(Digest::of(b"")),
                    OpenedBytes::Bytes(bytes) => Some(Digest::of(&bytes)),
                    OpenedBytes::Refused(_) => None,
                }
            }
        }
    }

    /// Does a recorded HTTP case have the same method, the same path (query included), a 2xx
    /// answer and the same body (no body matches no digest)?
    pub fn http_recorded(&self, method: &str, target: &str, body: Option<&Digest>) -> bool {
        self.sources.http.iter().any(|case| {
            (200..300).contains(&case.status)
                && case.method == method
                && case.full_path == target
                && same_body(&case.body, body)
        })
    }

    /// Does the registry explain this command line?
    pub fn cli_explained(&self, args: &[String]) -> Result<(), String> {
        self.cli.explains(args)
    }

    /// Does the registry explain this request? `Ok(route)`.
    pub fn http_explained(&self, method: &str, target: &str) -> Result<String, String> {
        self.http.explains(method, target)
    }

    /// For each line, the obligations without a case that a case of that line would move to
    /// `matched`. `uncovered` holds the ids of the obligations that have no case today; the
    /// indexes are those of the rules, with the lines added as CLI cases that exit 0 and as
    /// requests that answer 200. A line that moves none is not in the result.
    pub fn gains(
        &self,
        ledger: &Ledger,
        uncovered: &BTreeSet<String>,
        clis: &[CliProbe],
        https: &[HttpProbe],
    ) -> BTreeMap<String, Vec<String>> {
        let mut cases: Vec<RecordedCase> = self.sources.cli.clone();
        cases.extend(clis.iter().map(|p| RecordedCase {
            name: p.name.clone(),
            args: p.args.clone(),
            env_add: BTreeMap::new(),
            status: RecordedStatus::Code(0),
            stdin: RecordedStdin::Inline(String::new()),
        }));
        let mut requests: Vec<RecordedRequest> = self.sources.http.clone();
        requests.extend(https.iter().map(|p| {
            RecordedRequest {
                name: p.name.clone(),
                method: p.method.clone(),
                path: p
                    .target
                    .split(['?', '#'])
                    .next()
                    .unwrap_or_default()
                    .to_string(),
                full_path: p.target.clone(),
                body: RecordedBody::None,
                status: 200,
            }
        }));
        let cli = cli::Index::new(ledger, &cases);
        let http = routes::Index::new(ledger, &requests, self.sources.config.as_ref());
        let names: BTreeSet<String> = clis
            .iter()
            .map(|p| format!("cli:{}", p.name))
            .chain(https.iter().map(|p| format!("http:{}", p.name)))
            .collect();
        let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for o in ledger
            .obligations
            .iter()
            .filter(|o| uncovered.contains(&o.id))
        {
            let verdict = verdict(&cli, &http, o);
            let Some(verdict) = verdict else { continue };
            for case in verdict.iter().filter(|c| names.contains(*c)) {
                let name = case.split_once(':').map_or(case.as_str(), |(_, n)| n);
                out.entry(name.to_string()).or_default().push(o.id.clone());
            }
        }
        out
    }
}

/// The case references that the rules bind to `o`, or `None` if none binds `o`. Only the
/// families that a CLI or HTTP case binds are looked at: the units do not change.
fn verdict(cli: &cli::Index, http: &routes::Index, o: &Obligation) -> Option<BTreeSet<String>> {
    let verdict = match o.family {
        Family::Command => cli.command(o),
        Family::Flag => cli.flag(o),
        Family::Route => http.route(o),
        Family::Env => env(cli, http, o),
        Family::Export | Family::ErrorPath => return None,
    };
    (verdict.rule.is_some() && !verdict.cases.is_empty()).then_some(verdict.cases)
}
