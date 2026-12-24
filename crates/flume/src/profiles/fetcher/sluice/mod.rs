//! The host's fetcher through sluice host, each host's one fetcher of the
//! clones under the host's clone root, on a host whose configuration
//! names `sluice` (sluice-host-alone-fetches-and-only-when-an-act-asks,
//! point 10; flume-reads-whether-a-host-runs-sluice-from-one-fact).
//!
//! A head is one `refresh` ask on sluice host's socket, through the sluice
//! profile's socket client, naming the repository as its folder, the
//! branch, the remote and `json`, its answer read past each `stdout` and
//! `stderr` line sluice host sends while it fetches to its `output`, whose
//! `stdout` is the refresh's document, `branch`, `remote`, `revision`,
//! `began`, `ended` and `refused`, and whose `code` is 0 where the branch is
//! there, 1 where the remote lacks it, 2 where the repository lacks the
//! remote, and 3 where a refusal stands or sluice failed
//! (the-head-of-a-branch-is-asked-as-sluices-refresh-of-the-branch). A
//! remote the copy lacks is no such remote with no ask. A record of the
//! default branch is one `refresh` of `origin` with no branch, at which
//! sluice host sets `origin/HEAD` where it is unset; a repository with no
//! `origin` is recorded with no ask. The copies are those of sluice host's
//! overview, as the sluice merge queue profile reads them, and for a
//! status they end by its moment and are the last overview's where sluice
//! host does not answer by then. Each ask ends at its process's halt
//! (no-wait-on-another-tool-holds-a-resident-past-its-bounds).
//!
//! A sluice host whose hello names a version before [`least_version`], by
//! SemVer precedence, the first that answers the `refresh` ask, or names
//! none, read as weir-resident reads a version, is refused with no ask. No socket, an `error` line or no line within the socket client's
//! bound is refused in the socket's words. The fetcher starts no sluice
//! host, no `sluice` command and no git
//! (the-service-manager-starts-each-resident,
//! flumes-reads-start-no-git-process).

use crate::git::Reader;
use crate::profiles::merge_queue::sluice::{ask, folder_of, Sluice, REFRESH};
use crate::version::Version;
use flume_seams::{
    CopiesBy, CopiesRead, Fetcher, HeadFor, MergeQueue as _, RemoteHead, Revision, ORIGIN,
};
use serde_json::Value;
use std::time::Instant;
use weir_bounded::Halt;

/// The profile's name in the host's configuration, `[host] fetcher`.
pub const NAME: &str = "sluice";

/// The first version of sluice whose sluice host answers the `refresh`
/// ask (the-head-of-a-branch-is-asked-as-sluices-refresh-of-the-branch).
pub fn least_version() -> Version {
    Version::new(0, 129, 0)
}

/// The host's fetcher through sluice host's socket, which the sluice
/// merge queue profile finds and asks.
#[derive(Clone, Debug, Default)]
pub struct SluiceFetcher {
    queue: Sluice,
}

impl SluiceFetcher {
    /// The fetcher asking the sluice host that sluice as `PATH` finds
    /// would ask.
    pub fn new() -> SluiceFetcher {
        SluiceFetcher {
            queue: Sluice::new(),
        }
    }

    /// The fetcher whose asks end once `halt` is set, as the sluice merge
    /// queue profile's do
    /// (no-wait-on-another-tool-holds-a-resident-past-its-bounds).
    pub fn with_halt(self, halt: Halt) -> SluiceFetcher {
        SluiceFetcher {
            queue: self.queue.with_halt(halt),
        }
    }

    /// The fetcher asking through `queue`, the sluice merge queue profile,
    /// its variables and its socket among it.
    pub fn over(queue: Sluice) -> SluiceFetcher {
        SluiceFetcher { queue }
    }

    /// `ask`, a `refresh`, asked of sluice host on its socket once its
    /// hello names a version that answers it: its `output`, or why there
    /// is none, with no ask where the version is too old.
    fn refreshed(&self, ask: &Value) -> Result<ask::Output, String> {
        let host = self
            .queue
            .host()
            .map_err(|reason| format!("sluice refresh: {reason}"))?;
        answers_refresh(host.version())?;
        host.changed(ask)
            .map_err(|reason| format!("sluice refresh: {reason}"))
    }
}

/// Whether the sluice host whose hello named `version` answers the
/// `refresh` ask: where it names a version from [`least_version`] on, by
/// SemVer precedence, read as flume reads every version,
/// [`Version::parse`], and otherwise the words the ask is refused with,
/// what sluice host named and the version flume needs. A prerelease of
/// 0.129.0 is before it, and one past it answers.
fn answers_refresh(version: Option<&str>) -> Result<(), String> {
    let least = least_version();
    let said = match version.map(str::trim).filter(|version| !version.is_empty()) {
        Some(version) => match Version::parse(version) {
            Some(named) if named >= least => return Ok(()),
            Some(_) => format!("sluice host {version} answers no refresh ask"),
            None => format!("sluice host's hello named {version}, which is no version"),
        },
        None => "sluice host's hello named no version".to_string(),
    };
    Err(format!(
        "{said}; flume needs sluice {least} or later, the first whose sluice host answers the head ask"
    ))
}

/// Whether the host's copy of `repository` names the remote `remote`;
/// why where it cannot be read.
fn has_remote(repository: &str, remote: &str) -> Result<bool, String> {
    Ok(Reader::at(repository)
        .remotes()?
        .iter()
        .any(|named| named == remote))
}

/// The refusal a refresh's `output` gives: the document's `refused`, else
/// sluice's errors, else its output.
fn refusal(output: &ask::Output, document: Option<&Value>) -> String {
    let refused = document
        .and_then(|document| document.get("refused"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|words| !words.is_empty());
    match refused {
        Some(words) => words.to_string(),
        None if !output.stderr.trim().is_empty() => output.stderr.trim().to_string(),
        None => format!(
            "sluice refresh exited {} with {}",
            output.code,
            output.stdout.trim()
        ),
    }
}

impl Fetcher for SluiceFetcher {
    /// One `refresh` of `branch` on `remote`, for every act alike: exit 0
    /// at the document's revision, 1 lacking, 2 no such remote, and 3, or
    /// any other, refused with the remote's words and the copy's age.
    fn head(&self, repository: &str, remote: &str, branch: &str, _act: HeadFor) -> RemoteHead {
        match has_remote(repository, remote) {
            Ok(true) => {}
            Ok(false) => return RemoteHead::NoRemote,
            Err(reason) => return RemoteHead::Refused { reason },
        }
        let ask = ask::refresh(&folder_of(repository), remote, Some(branch));
        let output = match self.refreshed(&ask) {
            Ok(output) => output,
            Err(reason) => return RemoteHead::Refused { reason },
        };
        let document: Option<Value> = serde_json::from_str(output.stdout.trim()).ok();
        let revision = document
            .as_ref()
            .and_then(|document| document.get("revision"))
            .and_then(Value::as_str)
            .filter(|revision| !revision.is_empty());
        match (output.code, revision) {
            (0, Some(revision)) => RemoteHead::At {
                revision: Revision::new(revision),
            },
            (1, _) => RemoteHead::Lacks,
            (2, _) => RemoteHead::NoRemote,
            _ => {
                let began = document
                    .as_ref()
                    .and_then(|document| document.get("began"))
                    .and_then(Value::as_str);
                let age = match began {
                    Some(began) => format!("the copy as fetched at {began}"),
                    None => "the copy never fetched".to_string(),
                };
                RemoteHead::Refused {
                    reason: format!(
                        "sluice host's refresh of {branch} on {remote} was refused: {}; {age}",
                        refusal(&output, document.as_ref())
                    ),
                }
            }
        }
    }

    /// One `refresh` of `origin` with no branch, which sets `origin/HEAD`
    /// where it is unset: recorded on exit 0, refused in its words on any
    /// other. A repository with no `origin` is recorded with no ask.
    fn record_default_branch(&self, repository: &str) -> Result<(), String> {
        if !has_remote(repository, ORIGIN)? {
            return Ok(());
        }
        let output = self.refreshed(&ask::refresh(&folder_of(repository), ORIGIN, None))?;
        if output.code == 0 {
            return Ok(());
        }
        let document: Option<Value> = serde_json::from_str(output.stdout.trim()).ok();
        Err(format!(
            "sluice host's refresh of {ORIGIN} was refused: {}",
            refusal(&output, document.as_ref())
        ))
    }

    /// The `copies` of sluice host's overview, as the sluice merge queue
    /// profile reads them.
    fn copies(&self, repository: &str) -> CopiesRead {
        self.queue.copies(repository)
    }

    /// The `copies` of sluice host's overview, read by `until`; where it
    /// does not answer by then, its last overview's, as the sluice merge
    /// queue profile keeps it, with its time and why
    /// (a-read-holds-each-change-before-its-ask-and-waits-for-no-pass).
    fn read_copies(&self, repository: &str, until: Instant) -> CopiesBy {
        let read = self.queue.read_repository(repository, &[], until);
        CopiesBy {
            copies: read.copies,
            last_read: read.last_read,
        }
    }

    /// `sluice refresh`, the merge queue profile's own text, formed with
    /// no ask of sluice host and no `sluice` command: sluice host, not
    /// flume, fetches the host's clones
    /// (the-head-of-a-branch-is-asked-as-sluices-refresh-of-the-branch,
    /// flume-reads-whether-a-host-runs-sluice-from-one-fact).
    fn refresh(&self) -> Option<String> {
        Some(REFRESH.into())
    }
}

#[cfg(test)]
mod tests;
