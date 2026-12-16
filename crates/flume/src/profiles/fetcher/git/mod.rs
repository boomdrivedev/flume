//! The host's fetcher through git: flume's own fetch, on a host whose
//! configuration names no fetcher or names `git`, at a launch alone, one
//! time in each floor
//! (flume-reads-each-acts-base-through-the-fetcher-its-host-names).
//!
//! A move of a checkout, a submit and a take read the head of a branch as
//! the host's copy holds it, `refs/remotes/<remote>/<branch>`, with no
//! call. A launch's head and a record of the default branch make the
//! repository's one fetch of the remote, [`Git::fetch_remote`], which
//! takes every branch, pruned, and sets `<remote>/HEAD` where it is unset,
//! then read the copy; flume runs no `git ls-remote`. The fetch runs
//! through the child call, stopped at weir-bounded's limit
//! (weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote).
//!
//! The floor is [`FLOOR`], 10 seconds on the host's clock. Under a lock of
//! the repository's record, `<state>/fetches/<id>`, `<id>` named from the
//! repository's common git directory, a fetch of the remote that began
//! within the floor before the ask is joined: its answer, or its refusal,
//! stands, and no call is made. A launch in another flume process waits
//! on the lock and takes the answer. The record keeps, for each remote,
//! when the last answered fetch began and ended, when the last fetch
//! began, and the words of a refusal that stands, and the copies are read
//! from it with no call (a-host-fetches-only-for-an-act-even-under-load).

use crate::git::{ChildCall, Git, Reader};
use flume_seams::{
    rfc3339_of, CopiesRead, Fetcher, HeadFor, RemoteCopy, RemoteHead, Seconds, ORIGIN,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::File;
use std::os::fd::AsRawFd as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The profile's name in the host's configuration, `[host] fetcher`.
pub const NAME: &str = "git";

/// The floor of the fetches of one remote: a fetch that began within it
/// answers each launch in it, sluice's own floor of 10 seconds.
pub const FLOOR: Seconds = 10;

/// The host's clock, in seconds, as the git fetcher reads it.
pub type Clock = Arc<dyn Fn() -> Seconds + Send + Sync>;

/// The host's fetcher through git, over flume's state folder, the child
/// call each git process starts through and the host's clock.
#[derive(Clone)]
pub struct GitFetcher {
    state: PathBuf,
    calls: ChildCall,
    clock: Clock,
    /// The limit of the fetch, where a unit test sets it shorter than
    /// weir-bounded's.
    #[cfg(test)]
    limit: Option<std::time::Duration>,
}

impl std::fmt::Debug for GitFetcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GitFetcher")
            .field("state", &self.state)
            .finish_non_exhaustive()
    }
}

/// What the record keeps of the fetches of one repository: each remote's,
/// by its name.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Record {
    #[serde(default)]
    remotes: BTreeMap<String, Fetched>,
}

/// What the record keeps of the fetches of one remote.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Fetched {
    /// When the last fetch the remote answered began, on the host's clock.
    #[serde(default)]
    began: Option<Seconds>,
    /// When the last fetch the remote answered ended.
    #[serde(default)]
    ended: Option<Seconds>,
    /// When the last fetch began, answered or not.
    #[serde(default)]
    last: Option<Seconds>,
    /// The words of a refusal that stands since the last answered fetch.
    #[serde(default)]
    refused: Option<String>,
}

/// The lock of a record, held until dropped: an exclusive lock of its
/// file, which every flume process takes before it reads the record to
/// fetch, so a fetch in flight is waited for and joined.
struct Held(File);

impl Held {
    /// The lock at `path`, waited for where another holds it.
    fn take(path: &Path) -> Result<Held, String> {
        let file = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(path)
            .map_err(|error| format!("the lock {} could not be opened: {error}", path.display()))?;
        loop {
            // SAFETY: flock reads the open file's descriptor and an integer;
            // the file outlives the call.
            if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) } == 0 {
                return Ok(Held(file));
            }
            let error = std::io::Error::last_os_error();
            if error.kind() != std::io::ErrorKind::Interrupted {
                return Err(format!(
                    "the lock {} could not be taken: {error}",
                    path.display()
                ));
            }
        }
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        // SAFETY: flock reads the open file's descriptor and an integer.
        unsafe { libc::flock(self.0.as_raw_fd(), libc::LOCK_UN) };
    }
}

impl GitFetcher {
    /// The git fetcher keeping its records under `state`, flume's state
    /// folder, each git process started through `calls`, the floor read on
    /// `clock`, the host's.
    pub fn new(state: &Path, calls: ChildCall, clock: Clock) -> GitFetcher {
        GitFetcher {
            state: state.to_path_buf(),
            calls,
            clock,
            #[cfg(test)]
            limit: None,
        }
    }

    /// The same fetcher, its fetch stopped at `limit`: a unit test's alone.
    #[cfg(test)]
    pub(crate) fn with_limit(self, limit: std::time::Duration) -> GitFetcher {
        GitFetcher {
            limit: Some(limit),
            ..self
        }
    }

    /// The repository at `common`, its git run through the child call.
    fn git(&self, common: &str) -> Git {
        let git = Git::at(common, &self.calls);
        #[cfg(test)]
        let git = match self.limit {
            Some(limit) => git.with_remote_for(limit),
            None => git,
        };
        git
    }

    /// The record of the repository whose common git directory is
    /// `common`, in flume's state folder.
    fn record_of(&self, common: &str) -> PathBuf {
        self.state
            .join("fetches")
            .join(flume_core::repository_id(common))
    }

    /// The repository's one fetch of `remote` for a launch: joined where a
    /// fetch of it began within the floor before the ask, its answer or its
    /// refusal standing; else made, under the lock of the record, and kept
    /// in it. Refused with git's words, or weir-bounded's, and the age of
    /// the copy.
    fn fetched(&self, repository: &str, remote: &str) -> Result<(), String> {
        let common = Reader::at(repository).common_dir()?;
        let path = self.record_of(&common);
        let folder = path.parent().unwrap_or(&self.state);
        std::fs::create_dir_all(folder).map_err(|error| {
            format!(
                "the git fetcher's folder {} could not be made: {error}",
                folder.display()
            )
        })?;
        let asked = (self.clock)();
        let _held = Held::take(&path.with_extension("lock"))?;
        let mut record = read(&path)?;
        let held = record.remotes.get(remote).cloned().unwrap_or_default();
        if held.last.is_some_and(|last| last + FLOOR > asked) {
            return match &held.refused {
                Some(words) => Err(aged(words, remote, &held)),
                None => Ok(()),
            };
        }
        let began = (self.clock)();
        let fetch = self.git(&common).fetch_remote(remote);
        let ended = (self.clock)();
        let kept = record.remotes.entry(remote.to_string()).or_default();
        kept.last = Some(began);
        let answer = match fetch {
            Ok(()) => {
                kept.began = Some(began);
                kept.ended = Some(ended);
                kept.refused = None;
                Ok(())
            }
            Err(words) => {
                kept.refused = Some(words.clone());
                Err(aged(&words, remote, kept))
            }
        };
        write(&path, &record)?;
        answer
    }
}

/// The words of a refusal, with the age of the copy it leaves: when the
/// last fetch the remote answered began, or that none was answered.
fn aged(words: &str, remote: &str, fetched: &Fetched) -> String {
    match fetched.began {
        Some(began) => format!(
            "{words}; the copy of {remote} as fetched at {}",
            rfc3339_of(began)
        ),
        None => format!("{words}; the copy of {remote} never fetched"),
    }
}

/// The record at `path`, none where it was never written.
fn read(path: &Path) -> Result<Record, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => serde_json::from_str(&text).map_err(|error| {
            format!(
                "the git fetcher's record {} could not be read: {error}",
                path.display()
            )
        }),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Record::default()),
        Err(error) => Err(format!(
            "the git fetcher's record {} could not be read: {error}",
            path.display()
        )),
    }
}

/// `record` written at `path` whole, through a file beside it renamed
/// over it, so a read never finds it half written.
fn write(path: &Path, record: &Record) -> Result<(), String> {
    let text = serde_json::to_string(record).map_err(|error| error.to_string())?;
    let beside = path.with_extension(format!("{}.new", std::process::id()));
    std::fs::write(&beside, text)
        .and_then(|()| std::fs::rename(&beside, path))
        .map_err(|error| {
            format!(
                "the git fetcher's record {} could not be written: {error}",
                path.display()
            )
        })
}

impl Fetcher for GitFetcher {
    /// For a launch, the one fetch of `remote`, joined within the floor,
    /// then the copy; for a move, a submit and a take, the copy alone,
    /// with no call. No such remote where the repository names none, and
    /// lacking where the copy holds no such branch.
    fn head(&self, repository: &str, remote: &str, branch: &str, act: HeadFor) -> RemoteHead {
        let reader = Reader::at(repository);
        match reader.remotes() {
            Ok(remotes) if remotes.iter().any(|named| named == remote) => {}
            Ok(_) => return RemoteHead::NoRemote,
            Err(reason) => return RemoteHead::Refused { reason },
        }
        if act == HeadFor::Launch {
            if let Err(reason) = self.fetched(repository, remote) {
                return RemoteHead::Refused { reason };
            }
        }
        match reader.reference(&format!("refs/remotes/{remote}/{branch}")) {
            Ok(Some(revision)) => RemoteHead::At {
                revision: flume_seams::Revision::new(revision),
            },
            Ok(None) => RemoteHead::Lacks,
            Err(reason) => RemoteHead::Refused { reason },
        }
    }

    /// The one fetch of `origin`, joined within the floor, which sets
    /// `origin/HEAD` where it is unset: recorded once it answered, refused
    /// with git's words and the command that records it with no call. A
    /// repository with no `origin` is recorded with no call.
    fn record_default_branch(&self, repository: &str) -> Result<(), String> {
        let reader = Reader::at(repository);
        if !reader.remotes()?.iter().any(|named| named == ORIGIN) {
            return Ok(());
        }
        self.fetched(repository, ORIGIN)
            .map_err(|words| format!("{words}; {} records it with no call", reader.set_head()))
    }

    /// Each remote of the repository's record, when its last answered
    /// fetch began and ended and the words of a refusal that stands, with
    /// no call; none for a repository never fetched.
    fn copies(&self, repository: &str) -> CopiesRead {
        let record = Reader::at(repository)
            .common_dir()
            .and_then(|common| read(&self.record_of(&common)));
        match record {
            Ok(record) => CopiesRead::Read {
                copies: record
                    .remotes
                    .into_iter()
                    .filter(|(_, fetched)| fetched.began.is_some() || fetched.refused.is_some())
                    .map(|(remote, fetched)| RemoteCopy {
                        remote,
                        began: fetched.began.map(rfc3339_of),
                        ended: fetched.ended.map(rfc3339_of),
                        refused: fetched.refused,
                    })
                    .collect(),
            },
            Err(reason) => CopiesRead::CouldNotRead { reason },
        }
    }

    /// None: flume fetches for itself, so an agent's call to a remote goes
    /// (flume-reads-whether-a-host-runs-sluice-from-one-fact).
    fn refresh(&self) -> Option<String> {
        None
    }
}

#[cfg(test)]
mod tests;
