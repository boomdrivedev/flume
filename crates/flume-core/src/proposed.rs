//! What names the versions that the agents of a place propose, by which
//! flume finds them in the store of claims. A place keeps one opaque id for
//! them (a-version-carries-the-correlation-id-of-the-place-that-proposed-it).
//! A store that takes a correlation id reads it from a variable of the
//! agent, and takes no origin of an elaboration beside it. An older store
//! knows no such variable, and names each version by an origin that the
//! agent gives, which the store's profile makes from the same id
//! (a-version-names-the-intents-it-serves-beside-its-correlation-id).
//!
//! The store's profile says which it is, by the variables that it gives for
//! an id, [`ClaimStore::variables`], and this module alone turns that into the
//! words that an agent is told, so the two agree. The claims profile turns it
//! into the calls that read a round. A store can be updated while a place
//! goes on, so a round is read by both.
//!
//! A place that an earlier flume launched keeps the origin itself in place of
//! the id. Its correlation id is then the elaboration that it runs, else its
//! own id.

use crate::context::ReadingContext;
use crate::subject::refused_elaboration;
use crate::Engine;
use flume_seams::*;
use std::collections::BTreeMap;

/// What names the versions of one place: its origin, and the correlation id
/// where its store takes one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProposedBy {
    /// The origin that an older store finds them by.
    pub origin: String,
    /// The correlation id, none where the store takes none.
    pub correlation: Option<Correlation>,
}

/// A correlation id, and the variable of an agent's environment that holds
/// it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Correlation {
    pub id: String,
    pub variable: String,
}

impl ProposedBy {
    /// How an agent names a version that it proposes, after `propose`. An
    /// agent that runs since before its store took the id lacks the
    /// variable, and names the origin still.
    pub(crate) fn how(&self) -> String {
        let origin = &self.origin;
        match &self.correlation {
            Some(Correlation { variable, .. }) => format!(
                "named by `{variable}` of your environment, with `--origin {origin}` only where your environment holds none,"
            ),
            None => format!("under the origin {origin}"),
        }
    }

    /// What a version of the place is found under.
    pub(crate) fn under(&self) -> String {
        match &self.correlation {
            Some(Correlation { id, .. }) => format!("under the correlation id {id}"),
            None => format!("under the origin {}", self.origin),
        }
    }

    /// What the words of a round name it by.
    pub(crate) fn named(&self) -> &str {
        let correlation = self.correlation.as_ref();
        correlation.map_or(&self.origin, |correlation| &correlation.id)
    }
}

/// Whether what a place keeps as the origin of its claims is an id, and not
/// the origin that an earlier flume kept.
pub(crate) fn is_id(kept: &str) -> bool {
    refused_elaboration(kept).is_none()
}

/// The correlation id of what the agents of the place `held` propose: the id
/// that it keeps, or for one that an earlier flume launched the elaboration
/// that it runs, else the place's own id in flume's store. None for a place
/// that keeps no origin
/// (a-version-carries-the-correlation-id-of-the-place-that-proposed-it).
pub(crate) fn correlation_of(held: &HeldState) -> Option<String> {
    let kept = held.place.claims_origin.as_ref()?;
    if is_id(kept) {
        return Some(kept.clone());
    }
    let place = || crate::drive::store_id(held.trace.as_ref());
    held.place.elaboration.clone().or_else(place)
}

/// The origin that an older store finds by what a place of `repository` keeps
/// as `kept`. It is the id itself where the store does not serve the
/// repository, which finds nothing. Or why the store could not be asked.
pub(crate) fn origin_of(
    claims: &dyn ClaimStore,
    repository: &str,
    drive: &str,
    kept: &str,
) -> Result<String, String> {
    let made = match is_id(kept) {
        true => claims.origin(repository, drive, kept)?,
        false => None,
    };
    Ok(made.unwrap_or_else(|| kept.to_string()))
}

/// What names, in the store `claims`, the versions of a place of `repository`
/// that keeps `kept`, whose correlation id is `correlation`. Or why the store
/// could not be asked.
pub(crate) fn proposed_by(
    claims: &dyn ClaimStore,
    repository: &str,
    drive: &str,
    kept: &str,
    correlation: Option<String>,
) -> Result<ProposedBy, String> {
    let correlation = correlation.and_then(|id| {
        let variable = claims.variables(&id).into_keys().next()?;
        Some(Correlation { id, variable })
    });
    Ok(ProposedBy {
        origin: origin_of(claims, repository, drive, kept)?,
        correlation,
    })
}

/// What a start is given of the claim store.
#[derive(Clone, Debug)]
pub(crate) struct StartClaims {
    /// The variables that carry the place's correlation id to its agent.
    pub variables: BTreeMap<String, String>,
    /// What names the claims of a stage whose agent is told so, or why
    /// nothing does.
    pub by: Result<ProposedBy, String>,
    /// The store's last entry, for a stage that proposes.
    pub entry: Option<BoomEntry>,
}

impl Engine {
    /// Whether a start of a place that `held` holds is given anything of the
    /// claim store.
    pub(crate) fn asks_for_claims(&self, held: &HeldState) -> bool {
        held.place.claims_origin.is_some() && held.place.binding.claims.is_some()
    }

    /// Begins the read of what the claim store gives the start of the stage at
    /// `index` of `held`, by which status says what the start waits on; none
    /// where a read for it runs.
    pub(crate) fn begins_claims(
        &self,
        held: &HeldState,
        index: usize,
    ) -> Option<ReadingContext<'_>> {
        let of = (held.place.id.clone(), index);
        let store = held.place.binding.claims.clone().unwrap_or_default();
        self.unread_contexts.begin(&of, store, self.host.now())
    }

    /// What a start of the stage at `index` of `held` is given of the claim
    /// store. A store can stay silent for as long as it likes, so it is asked
    /// under no lock that another place waits for: neither the host's room's
    /// nor a status's (a-call-that-can-wait-never-holds-a-queue).
    pub(crate) fn start_claims(&self, held: &HeldState, index: usize) -> StartClaims {
        let bound = self.bound(&held.place).ok();
        let claims = bound.and_then(|bound| bound.claims);
        let variables = match (claims, correlation_of(held)) {
            (Some(claims), Some(id)) => claims.variables(&id),
            _ => BTreeMap::new(),
        };
        let stage = held.declared(index);
        let by = match stage.proposes() || stage.talk() {
            true => self.proposed_by(held),
            false => Err("no agent of the stage is told what names its claims".into()),
        };
        StartClaims {
            variables,
            by,
            entry: self.boom_entry(held, index),
        }
    }

    /// What the words of a round of the place `held` name it by.
    pub(crate) fn round_named(&self, held: &HeldState) -> String {
        let by = self.proposed_by(held);
        by.ok()
            .map(|by| by.named().to_string())
            .or_else(|| held.place.claims_origin.clone())
            .unwrap_or_default()
    }

    /// What names the versions of the place `held`, for the words that its
    /// agents are told. Or why nothing does: the place keeps no origin, its
    /// repository binds no store of claims, or that store could not be asked.
    pub(crate) fn proposed_by(&self, held: &HeldState) -> Result<ProposedBy, String> {
        let place = &held.place;
        let kept = place.claims_origin.as_deref();
        let kept = kept.ok_or("the place keeps no origin of its claims")?;
        let claims = self.bound(place)?.claims;
        let claims =
            claims.ok_or_else(|| format!("{} binds no claims profile", place.repository))?;
        let correlation = correlation_of(held);
        proposed_by(
            claims.as_ref(),
            &place.repository,
            &place.drive,
            kept,
            correlation,
        )
    }
}

/// What names the versions that the notes sent on `origin` ask new versions of,
/// after `propose`, for an agent that goes on under the same id.
pub(crate) fn same(by: &ProposedBy) -> &'static str {
    match by.correlation {
        Some(_) => "under this same correlation id",
        None => "under this same origin",
    }
}

/// The person's round on what a place of `repository` that keeps `kept`
/// proposed, whose correlation id is `correlation`, read once in the store
/// `claims`.
pub(crate) fn round_of(
    claims: &dyn ClaimStore,
    repository: &str,
    drive: &str,
    kept: &str,
    correlation: Option<&str>,
) -> RoundRead {
    match origin_of(claims, repository, drive, kept) {
        Ok(origin) => claims.round(&origin, correlation, drive),
        Err(reason) => RoundRead::CouldNotRead { reason },
    }
}

/// The person's round on what the place `held` proposed, read once in the
/// store `claims`; none where the place keeps no origin.
pub(crate) fn round_on(claims: &dyn ClaimStore, held: &HeldState) -> Option<RoundRead> {
    let place = &held.place;
    let kept = place.claims_origin.as_deref()?;
    let correlation = correlation_of(held);
    Some(round_of(
        claims,
        &place.repository,
        &place.drive,
        kept,
        correlation.as_deref(),
    ))
}

#[cfg(test)]
#[path = "tests/proposed.rs"]
mod tests;
