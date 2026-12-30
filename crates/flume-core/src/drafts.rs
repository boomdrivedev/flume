//! What a drop takes back of the claim store. When somebody drops a piece of
//! work on purpose, nothing of it comes back at them later, so flume withdraws
//! each version that the place proposed under its own id and that still waits,
//! in the name that proposed it (a-waiting-proposal-is-a-card-on-the-rail,
//! the-author-of-a-proposal-withdraws-it). What a person did anything on stays
//! as it is, and so does what a person proposed: an answer ends a version's
//! wait, and a note, sent or not, hangs on the version that it is on. The
//! versions of an elaboration carry its id and not the place's
//! (a-version-carries-the-correlation-id-of-the-place-that-proposed-it), so
//! they wait on with it. A place that another launch of the same work took
//! over takes nothing back either, since the work goes on
//! (a-lease-replaced-drops-its-old-place).
//!
//! The close of a place's elaboration withdraws each version of it that waits
//! once the agent of its talk ended, and holds back no later stage
//! (an-elaboration-stays-open-until-it-is-closed).
//!
//! The dropped place's tidy asks it, after the place's end is written, so the
//! drop waits for nothing of it. What the store did not take is owed: the
//! place is kept with words that say so, and each settle asks again, after a
//! restart too, since the place's own state says that it was dropped.

use crate::proposed::{correlation_of, round_on};
use crate::{Engine, TakenBack, Tidied};
use flume_seams::*;

/// The words of a place's end that its caller dropped.
pub(crate) const BY_ITS_CALLER: &str = "its caller dropped it";

/// The words of a place's end that a member dropped.
pub(crate) const BY_A_MEMBER: &str = "a member dropped it";

/// The reason of a withdrawal where the place's elaboration was closed.
const CLOSED: &str = "its elaboration was closed";

/// Whether a drop of the place `held` takes back what waits of it: somebody
/// dropped it on purpose, and what it proposed carries its own id.
fn takes_back(held: &HeldState) -> bool {
    let on_purpose = held.ends.iter().any(|end| {
        matches!(&end.of, EndOf::Over { over: Over::Dropped, words: Some(words), .. }
            if words == BY_ITS_CALLER || words == BY_A_MEMBER)
    });
    let place = &held.place;
    let own = crate::drive::store_id(held.trace.as_ref());
    on_purpose
        && place.elaboration.is_none()
        && place.notes_of.is_none()
        && own.is_some()
        && correlation_of(held) == own
}

impl Engine {
    /// Withdraws each version that the dropped place `held` takes back, or
    /// each that waits where its elaboration was closed, and tells `tidied` of
    /// a drop's. Otherwise the words that say what is still owed, while which
    /// the place is not tidied. A round that ended asks nothing.
    pub(crate) fn drafts_owed(&self, held: &HeldState, tidied: &mut Tidied) -> Option<String> {
        let place = &held.place;
        let origin = place.claims_origin.as_ref()?;
        let closed = held.closed.is_some();
        if closed && self.withdrew_at_the_close(&place.id) {
            return None;
        }
        if !closed && !takes_back(held) {
            return None;
        }
        let Some(claims) = self.bound(place).ok()?.claims else {
            self.log(&format!(
                "the place {} was {}, and what waits on {origin} was not withdrawn: {} binds no claims profile",
                place.id,
                if closed { "closed" } else { "dropped" },
                place.repository
            ));
            return None;
        };
        let owed = |why: &str| {
            Some(format!(
                "the withdrawal of what waits on {origin} is still owed, and the next settle asks it again: {why}"
            ))
        };
        let read = round_on(claims.as_ref(), held)?;
        let waits = match &read {
            RoundRead::Ended { .. } => return None,
            RoundRead::Waiting { versions } if versions.is_empty() => return None,
            RoundRead::Waiting { versions } => Ok(versions),
            RoundRead::CouldNotRead { reason } => Err(reason),
        };
        // The next agent of the launch goes on from the drafts, so a store
        // that cannot be read keeps no newer lease waiting either.
        // An elaboration that was closed has no next agent.
        if !closed {
            match self.launch_goes_on(place) {
                Ok(false) => {}
                Ok(true) => return None,
                Err(why) => return owed(&why),
            }
        }
        let versions = match waits {
            Ok(versions) => versions,
            Err(reason) => return owed(reason),
        };
        let reason = match closed {
            true => CLOSED.to_string(),
            false => format!("The {} {} was dropped.", place.kind.name, place.name),
        };
        let (mut taken, mut left) = (vec![], vec![]);
        for version in versions {
            if !closed {
                match claims.noted(version, &place.drive) {
                    Ok(false) => {}
                    Ok(true) => {
                        self.stays_noted(place, version);
                        continue;
                    }
                    Err(why) => {
                        left.push(format!("{version}: {why}"));
                        continue;
                    }
                }
            }
            match claims.withdraw(version, &place.drive, &reason) {
                VersionWithdrawal::Withdrawn => taken.push(version.clone()),
                VersionWithdrawal::Closed | VersionWithdrawal::APersons => {}
                VersionWithdrawal::CouldNot { reason } => left.push(format!("{version}: {reason}")),
            }
        }
        if !closed && !taken.is_empty() {
            tidied.taken_back.push(TakenBack {
                place: place.id.clone(),
                versions: taken,
            });
        }
        match left.is_empty() {
            true => None,
            false => owed(&left.join("; ")),
        }
    }

    /// Says once in flume's log that `version`, which the dropped `place`
    /// proposed, waits on with a person's note.
    fn stays_noted(&self, place: &PlaceRecord, version: &str) {
        let stays = format!(
            "the place {} was dropped, and {version} waits still, since a person wrote a note on it",
            place.id
        );
        if self.store.newly_waits(&stays) {
            self.log(&stays);
        }
    }
}
