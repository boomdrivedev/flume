//! What keeps a place's copy of its repository: its merge queue, where
//! that names the command that brings the host's copy up, with the age of
//! each copy as status gives it; or nothing, where flume fetches for
//! itself. The guard refuses an agent's call to a remote only where the
//! merge queue keeps the copy, and names the refresh in its words
//! (an-agent-in-a-place-calls-no-git-remote-where-sluice-runs). It reads
//! the place's held state and its binding, and the copies from the merge
//! queue's resident with no call to a remote
//! (a-host-fetches-only-for-an-act-even-under-load).

use crate::{CopiesStatus, Engine};
use flume_seams::PlaceId;
use serde::{Deserialize, Serialize};

/// What keeps a place's copy of its repository.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Refresh {
    /// The place's merge queue keeps the copy: `command` brings it up, and
    /// `copies` gives each remote's copy at the host's clock, or why they
    /// could not be read.
    Kept {
        command: String,
        copies: CopiesStatus,
    },
    /// The place's binding names no merge queue, or its merge queue names
    /// no refresh: flume fetches for itself.
    NotKept,
    /// The place or its binding could not be read, and why.
    CouldNotRead { reason: String },
}

impl Engine {
    /// What keeps `place`'s copy of its repository, from its held state and
    /// the binding its launch resolved
    /// (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them).
    pub fn refresh(&self, place: &PlaceId) -> Refresh {
        let Some(read) = self.held(place) else {
            return Refresh::CouldNotRead {
                reason: format!("no place {place} stands on this host"),
            };
        };
        let record = &read.state.place;
        if record.binding.merge_queue.is_none() {
            return Refresh::NotKept;
        }
        let queue = match self.bound(record) {
            Ok(bound) => bound.merge_queue,
            Err(reason) => return Refresh::CouldNotRead { reason },
        };
        let Some((queue, command)) =
            queue.and_then(|queue| queue.refresh(&record.place_ref()).map(|line| (queue, line)))
        else {
            return Refresh::NotKept;
        };
        Refresh::Kept {
            command,
            copies: CopiesStatus::of(queue.copies(&record.repository), self.host.now()),
        }
    }
}
