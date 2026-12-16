//! What keeps a place's copy of its repository. The guard reads it from
//! the engine's host's fetcher, the one that reads each act's base, so
//! one fact of the host says whether the host runs sluice: where the
//! fetcher names a refresh, a resident other than flume keeps the copy,
//! whatever the place's binding names; where it names none, flume fetches
//! for itself (flume-reads-whether-a-host-runs-sluice-from-one-fact). The
//! guard refuses an agent's call to a remote only where the copy is kept,
//! and names the refresh in its words: the place's merge queue's, with its
//! copies, where its binding names a merge queue that names one; else the
//! host's fetcher's, with its copies
//! (an-agent-in-a-place-calls-no-git-remote-where-sluice-runs). It reads
//! the place's held state and its binding, and the copies with no call to
//! a remote (a-host-fetches-only-for-an-act-even-under-load).

use crate::{CopiesStatus, Engine};
use flume_seams::PlaceId;
use serde::{Deserialize, Serialize};

/// What keeps a place's copy of its repository.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Refresh {
    /// The host's fetcher names a refresh, so a resident other than flume
    /// keeps the copy: `command` brings it up, and `copies` gives each
    /// remote's copy at the host's clock, or why they could not be read.
    /// Both are the place's merge queue's where its binding names a merge
    /// queue that names a refresh, else the host's fetcher's
    /// (flume-reads-whether-a-host-runs-sluice-from-one-fact).
    Kept {
        command: String,
        copies: CopiesStatus,
    },
    /// The host's fetcher names no refresh: it is flume's own, and flume
    /// fetches for itself, whatever the place's merge queue names.
    NotKept,
    /// The engine was built with no host's fetcher, and why.
    CouldNotRead { reason: String },
}

impl Engine {
    /// What keeps `place`'s copy of its repository: first the engine's
    /// host's fetcher, then the place's held state and the binding its
    /// launch resolved
    /// (flume-reads-whether-a-host-runs-sluice-from-one-fact,
    /// a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them).
    pub fn refresh(&self, place: &PlaceId) -> Refresh {
        let fetcher = match self.fetcher() {
            Ok(fetcher) => fetcher,
            Err(reason) => return Refresh::CouldNotRead { reason },
        };
        let Some(command) = fetcher.refresh() else {
            return Refresh::NotKept;
        };
        let now = self.host.now();
        let Some(read) = self.held(place) else {
            return Refresh::Kept {
                command,
                copies: CopiesStatus::CouldNotRead(format!("no place {place} stands on this host")),
            };
        };
        let record = &read.state.place;
        // The place's merge queue's refresh and copies, where its binding
        // names a bound merge queue that names a refresh.
        let queue = record
            .binding
            .merge_queue
            .as_ref()
            .and_then(|_| self.bound(record).ok())
            .and_then(|bound| bound.merge_queue)
            .and_then(|queue| queue.refresh(&record.place_ref()).map(|line| (queue, line)));
        match queue {
            Some((queue, command)) => Refresh::Kept {
                command,
                copies: CopiesStatus::of(queue.copies(&record.repository), now),
            },
            None => Refresh::Kept {
                command,
                copies: CopiesStatus::of(fetcher.copies(&record.repository), now),
            },
        }
    }
}
