//! The submitter seam: the four acts a place's submitter makes, a claim
//! of its worktree, a submit, the take of a base and the release of the
//! claim. flume host makes each act in its own engine, and every other
//! process of flume, a command or a hook, asks flume host for it, so the
//! merge queue takes a place's work only from flume host
//! (a-worktree-names-its-one-submitter). It names no tool.

use std::fmt;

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

/// Why an act of a place's submitter is not known to be made, with the
/// words: refused, so it was not made, or given no answer, so whether it
/// was made is not known yet
/// (flume-confirms-an-outcome-only-once-it-acted-on-it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotMade {
    Refused(String),
    Unanswered(String),
}

impl NotMade {
    /// The words, as they were given.
    pub fn words(&self) -> &str {
        match self {
            NotMade::Refused(words) | NotMade::Unanswered(words) => words,
        }
    }
}

/// A refusal's words as they are, and those of no answer saying that
/// whether the act was made is not known yet.
impl fmt::Display for NotMade {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NotMade::Refused(words) => f.write_str(words),
            NotMade::Unanswered(words) => {
                write!(f, "whether it was made is not known yet: {words}")
            }
        }
    }
}

/// The submitter seam. flume host's client asks flume host's socket for
/// each act, and the fakes record each act; flume host's own engine holds
/// none and makes each act itself.
pub trait Submitter: Send + Sync {
    /// `act` made by flume host, with the checks the core makes for it,
    /// answered once it is made, or refused with the words why it was
    /// not, or unanswered, never one for the other.
    fn act(&self, act: &SubmitterAct) -> Result<(), NotMade>;
}
