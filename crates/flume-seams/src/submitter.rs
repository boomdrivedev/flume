//! The submitter seam: the four acts a place's submitter makes, a claim
//! of its worktree, a submit, the take of a base and the release of the
//! claim. flume host makes each act in its own engine, and every other
//! process of flume, a command or a hook, asks flume host for it, so the
//! merge queue takes a place's work only from flume host
//! (a-worktree-names-its-one-submitter). It names no tool.

use serde::{Deserialize, Serialize};

use crate::PlaceId;

/// One act of a place's submitter, naming its place by its id: its
/// worktree claimed, its work submitted, with whether a caller's retry
/// asked it, its base taken into its branch, or its worktree's claim
/// released.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "act", rename_all = "snake_case")]
pub enum SubmitterAct {
    Claim {
        place: PlaceId,
    },
    Submit {
        place: PlaceId,
        #[serde(default)]
        retried: bool,
    },
    Take {
        place: PlaceId,
    },
    Release {
        place: PlaceId,
    },
}

impl SubmitterAct {
    /// The place the act is made for.
    pub fn place(&self) -> &PlaceId {
        match self {
            SubmitterAct::Claim { place }
            | SubmitterAct::Submit { place, .. }
            | SubmitterAct::Take { place }
            | SubmitterAct::Release { place } => place,
        }
    }

    /// The act's word: `claim`, `submit`, `take` or `release`.
    pub fn word(&self) -> &'static str {
        match self {
            SubmitterAct::Claim { .. } => "claim",
            SubmitterAct::Submit { .. } => "submit",
            SubmitterAct::Take { .. } => "take",
            SubmitterAct::Release { .. } => "release",
        }
    }
}

/// The submitter seam. flume host's client asks flume host's socket for
/// each act, and the fakes record each act; flume host's own engine holds
/// none and makes each act itself.
pub trait Submitter: Send + Sync {
    /// `act` made by flume host, with the checks the core makes for it,
    /// answered once it is made, or with the words why it was not.
    fn act(&self, act: &SubmitterAct) -> Result<(), String>;
}
