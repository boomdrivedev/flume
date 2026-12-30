//! What names the versions that the agents of a place propose, by which
//! flume finds them in the store of claims. A store that takes a
//! correlation id names each version by the one of `BOOM_CORRELATION`, and
//! takes no origin of an elaboration beside it. An older store names each
//! by the place's origin, which its agent gives, and knows no such variable
//! (a-version-names-the-intents-it-serves-beside-its-correlation-id,
//! a-version-carries-the-correlation-id-of-the-place-that-proposed-it).
//!
//! The store says which it is, [`ClaimStore::takes_correlation`], and this
//! module alone turns that into the variable that an agent is given and the
//! words that it is told, so the two agree. The claims profile turns it into
//! the calls that read a round. A place that began under the older store
//! keeps versions of its origin, so a round is read by both.

use crate::Engine;
use flume_seams::*;

/// What names the versions of one place: its origin, and the correlation id
/// where its store takes one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProposedBy {
    /// The origin that the place's launch kept.
    pub origin: String,
    /// The correlation id, none where the store takes none.
    pub correlation: Option<String>,
}

impl ProposedBy {
    /// How an agent names a version that it proposes, after `propose`. An
    /// agent that runs since before its store took the id lacks the
    /// variable, and names the origin still.
    pub(crate) fn how(&self) -> String {
        let origin = &self.origin;
        match self.correlation {
            Some(_) => format!(
                "named by `{}` of your environment, with `--origin {origin}` only where your environment holds none,",
                crate::CORRELATION_VARIABLE
            ),
            None => format!("under the origin {origin}"),
        }
    }

    /// What a version of the place is found under.
    pub(crate) fn under(&self) -> String {
        match &self.correlation {
            Some(id) => format!("under the correlation id {id}"),
            None => format!("under the origin {}", self.origin),
        }
    }
}

/// The correlation id of what the agents of the place `held` propose: the
/// elaboration that it runs, else the place's own id in flume's store. None
/// for a place that names no trace, which the store does not hold
/// (a-version-carries-the-correlation-id-of-the-place-that-proposed-it).
pub(crate) fn correlation_of(held: &HeldState) -> Option<String> {
    let place = || crate::drive::store_id(held.trace.as_ref());
    held.place.elaboration.clone().or_else(place)
}

impl Engine {
    /// The correlation id that a start of an agent of the place `held` is
    /// given. None where the store of claims that its repository binds takes
    /// none, since that store's agent could not use it. A repository that
    /// binds no store says nothing of the one its agent may find, so its
    /// agent is given the id.
    pub(crate) fn correlation_given(&self, held: &HeldState) -> Option<String> {
        let claims = self.bound(&held.place).ok().and_then(|bound| bound.claims);
        correlation_of(held).filter(|_| claims.is_none_or(|claims| claims.takes_correlation()))
    }

    /// What names the versions of the place `held`, for the words that its
    /// agents are told; none where the place keeps no origin.
    pub(crate) fn proposed_by(&self, held: &HeldState) -> Option<ProposedBy> {
        Some(ProposedBy {
            origin: held.place.claims_origin.clone()?,
            correlation: self.correlation_given(held),
        })
    }
}

#[cfg(test)]
#[path = "tests/proposed.rs"]
mod tests;
