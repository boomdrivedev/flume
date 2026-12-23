use crate::{lock, FakeGit, FakeHost, Log};
use flume_seams::{
    rfc3339_of, CopiesBy, CopiesRead, Fetcher, HeadFor, Host, RemoteCopy, RemoteHead, Seconds,
    ORIGIN,
};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// The host's fetcher over the fake git: each head answered from the fake
/// git's state of the remote, the host's copy of it brought up as a fetch
/// would bring it, and each record of a default branch made as a fetch of
/// `origin` sets `origin/HEAD`. A test scripts a remote's refusal, which
/// stands until it is answered again, and the copies; and reads back each
/// ask in order, `head <repository> <remote> <branch> <act>` or
/// `record_default_branch <repository>`, and `copies <repository>`, which
/// makes no call; and the bound of each read of copies for status, apart
/// from that log. Where no copies are scripted, it gives each remote it
/// fetched, when the last fetch the remote answered began and ended on
/// the fake host's clock, and the words of a refusal that stands since
/// (flume-reads-whether-a-host-runs-sluice-from-one-fact).
///
/// It gives its refresh as `fetcher-refresh`, naming no tool, until a
/// test sets it to fetch for flume itself, after which it gives none; it
/// logs no ask for either, since forming a command is no act
/// (flume-reads-whether-a-host-runs-sluice-from-one-fact).
pub struct FakeFetcher {
    git: Arc<FakeGit>,
    host: Arc<FakeHost>,
    state: Mutex<FetcherState>,
    pub log: Log,
}

#[derive(Default)]
struct FetcherState {
    /// The words each remote of a repository is refused with, by the
    /// repository and the remote.
    refused: BTreeMap<(String, String), String>,
    /// The copies scripted for each repository.
    scripted: BTreeMap<String, CopiesRead>,
    /// Each remote's copy as its fetches left it, by the repository and
    /// the remote.
    fetched: BTreeMap<(String, String), Fetched>,
    /// Whether it is set to fetch for flume itself, naming no refresh.
    for_itself: bool,
    /// Each read of copies for status, by its repository and its bound.
    bounds: Vec<(String, Instant)>,
}

/// When a remote's last answered fetch began and ended, and the words of
/// a refusal that stands since.
#[derive(Clone, Default)]
struct Fetched {
    answered: Option<Seconds>,
    refused: Option<String>,
}

impl FakeFetcher {
    pub fn new(git: Arc<FakeGit>, host: Arc<FakeHost>) -> FakeFetcher {
        FakeFetcher {
            git,
            host,
            state: Mutex::default(),
            log: Log::default(),
        }
    }

    /// Each head of `remote` of `repository`, and each record that fetches
    /// it, refused with `words` until [`FakeFetcher::answer`].
    pub fn refuse(&self, repository: &str, remote: &str, words: &str) {
        lock(&self.state)
            .refused
            .insert((repository.into(), remote.into()), words.into());
    }

    /// `remote` of `repository` answered again, as the fake git holds it.
    pub fn answer(&self, repository: &str, remote: &str) {
        lock(&self.state)
            .refused
            .remove(&(repository.to_string(), remote.to_string()));
    }

    /// The copies of `repository` it keeps, as copies answers them, in
    /// place of those its fetches left.
    pub fn set_copies(&self, repository: &str, answer: CopiesRead) {
        lock(&self.state).scripted.insert(repository.into(), answer);
    }

    /// Each read of copies for status it was asked, in order: its
    /// repository, and the moment it was to answer by.
    pub fn bounds(&self) -> Vec<(String, Instant)> {
        lock(&self.state).bounds.clone()
    }

    /// It fetches for flume itself from now on, as flume's own git fetcher
    /// does: refresh names none.
    pub fn fetch_for_itself(&self) {
        lock(&self.state).for_itself = true;
    }

    /// The head as the fake git's remote holds it, or the scripted
    /// refusal; each fetch kept with the clock's now.
    fn fetch(&self, repository: &str, remote: &str, branch: &str) -> RemoteHead {
        let scripted = lock(&self.state)
            .refused
            .get(&(repository.to_string(), remote.to_string()))
            .cloned();
        let head = match scripted {
            Some(reason) if self.git.has_remote(repository, remote) => {
                RemoteHead::Refused { reason }
            }
            _ => self.git.remote_head(repository, remote, branch),
        };
        self.keep(repository, remote, &head);
        head
    }

    /// The fetch of `remote` that answered `head` kept, at the clock's now.
    fn keep(&self, repository: &str, remote: &str, head: &RemoteHead) {
        let now = self.host.now();
        let mut state = lock(&self.state);
        let fetched = state
            .fetched
            .entry((repository.into(), remote.into()))
            .or_default();
        match head {
            RemoteHead::At { .. } | RemoteHead::Lacks => {
                fetched.answered = Some(now);
                fetched.refused = None;
            }
            RemoteHead::Refused { reason } => fetched.refused = Some(reason.clone()),
            RemoteHead::NoRemote => {
                state
                    .fetched
                    .remove(&(repository.to_string(), remote.to_string()));
            }
        }
    }
}

impl Fetcher for FakeFetcher {
    fn head(&self, repository: &str, remote: &str, branch: &str, act: HeadFor) -> RemoteHead {
        self.log
            .push(format!("head {repository} {remote} {branch} {act}"));
        self.fetch(repository, remote, branch)
    }

    fn record_default_branch(&self, repository: &str) -> Result<(), String> {
        self.log.push(format!("record_default_branch {repository}"));
        if !self.git.has_remote(repository, ORIGIN) {
            return Ok(());
        }
        let scripted = lock(&self.state)
            .refused
            .get(&(repository.to_string(), ORIGIN.to_string()))
            .cloned();
        let recorded = match scripted {
            Some(reason) => Err(reason),
            None => self.git.record_default_branch(repository),
        };
        let head = match &recorded {
            Ok(()) => RemoteHead::Lacks,
            Err(reason) => RemoteHead::Refused {
                reason: reason.clone(),
            },
        };
        self.keep(repository, ORIGIN, &head);
        recorded
    }

    fn copies(&self, repository: &str) -> CopiesRead {
        self.log.push(format!("copies {repository}"));
        let state = lock(&self.state);
        if let Some(scripted) = state.scripted.get(repository) {
            return scripted.clone();
        }
        CopiesRead::Read {
            copies: state
                .fetched
                .iter()
                .filter(|((named, _), _)| named == repository)
                .map(|((_, remote), fetched)| RemoteCopy {
                    remote: remote.clone(),
                    began: fetched.answered.map(rfc3339_of),
                    ended: fetched.answered.map(rfc3339_of),
                    refused: fetched.refused.clone(),
                })
                .collect(),
        }
    }

    /// The seam's own form: the copies it holds, whatever the bound, which
    /// it keeps for the test.
    fn read_copies(&self, repository: &str, until: Instant) -> CopiesBy {
        lock(&self.state).bounds.push((repository.into(), until));
        CopiesBy {
            copies: self.copies(repository),
            last_read: None,
        }
    }

    fn refresh(&self) -> Option<String> {
        (!lock(&self.state).for_itself).then(|| "fetcher-refresh".to_string())
    }
}
