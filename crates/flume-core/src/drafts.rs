//! What a drop takes back of the claim store. When somebody drops a piece of
//! work on purpose, nothing of it comes back at them later, so flume withdraws
//! each version that the place proposed under its own id and that still waits,
//! in the name that proposed it (a-waiting-proposal-is-a-card-on-the-rail,
//! the-author-of-a-proposal-withdraws-it). What a person did anything on stays
//! as it is, and so does what a person proposed: an answer ends a version's
//! wait, and a note, sent or not, hangs on the version that it is on. Of a
//! place whose elaboration stays open, the drop takes back the drafts alone:
//! what the place never waited with for the person's round
//! ([`Engine::drafts_of`]). What waits there waits on with the elaboration. A
//! place that another launch of the same work took
//! over takes nothing back either, since the work goes on
//! (a-lease-replaced-drops-its-old-place), and so does one whose kind was
//! launched again for the person's notes, under the same id.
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

/// What a drop of a place takes back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TakesBack {
    /// Each version that waits: it carries the place's own id.
    Its,
    /// The drafts alone, since the place's elaboration stays open.
    Drafts,
}

/// What a drop of the place `held` takes back: nothing where nobody dropped it
/// on purpose, or where what it proposed carries another place's id.
fn takes_back(held: &HeldState) -> Option<TakesBack> {
    let on_purpose = held.ends.iter().any(|end| {
        matches!(&end.of, EndOf::Over { over: Over::Dropped, words: Some(words), .. }
            if words == BY_ITS_CALLER || words == BY_A_MEMBER)
    });
    if !on_purpose {
        return None;
    }
    if held.place.elaboration.is_some() {
        return Some(TakesBack::Drafts);
    }
    let own = crate::drive::store_id(held.trace.as_ref());
    let its = held.place.notes_of.is_none() && own.is_some() && correlation_of(held) == own;
    its.then_some(TakesBack::Its)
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
        let takes = takes_back(held);
        if !closed && takes.is_none() {
            return None;
        }
        let drafts = !closed && takes == Some(TakesBack::Drafts);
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
            let goes_on = match self.launch_goes_on(place) {
                Ok(false) if drafts => self.elaboration_goes_on(place),
                Ok(false) => self.notes_go_on(held),
                read => read,
            };
            match goes_on {
                Ok(false) => {}
                Ok(true) => return None,
                Err(why) => return owed(&why),
            }
        }
        let versions = match waits {
            Ok(versions) if drafts => match self.drafts_of(held, claims.as_ref(), versions) {
                Ok(versions) => versions,
                Err(why) => return owed(&why),
            },
            Ok(versions) => versions.clone(),
            Err(reason) => return owed(reason),
        };
        let reason = match closed {
            true => CLOSED.to_string(),
            false => format!("The {} {} was dropped.", place.kind.name, place.name),
        };
        let (mut taken, mut left) = (vec![], vec![]);
        for version in &versions {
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
                drafts,
            });
        }
        match left.is_empty() {
            true => None,
            false => owed(&left.join("; ")),
        }
    }

    /// Whether another place runs the elaboration of the dropped `place`, or is
    /// to run it, so what stands in the claim store is that one's to go on
    /// from; or why the drive's offers cannot be read. One whose work is over runs
    /// nothing, also where its document is kept for ends that nobody read.
    fn elaboration_goes_on(&self, place: &PlaceRecord) -> Result<bool, String> {
        if place.elaboration.is_none() {
            return Ok(false);
        }
        let stands = self.known().iter().any(|held| {
            held.place.id != place.id
                && held.place.drive == place.drive
                && held.place.elaboration == place.elaboration
                && matches!(held.phase, Phase::Making { .. } | Phase::Live)
        });
        Ok(stands || self.elaboration_moves_on(place)?)
    }

    /// Whether the kind of the dropped place `held` was launched again for the
    /// notes sent on what it proposed. The new place proposes under the same
    /// id, so nothing under it is the dropped one's to take back, also once the
    /// new one is over and its proposals wait
    /// (flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work). Or
    /// why the drive's store cannot be read. The store is read last, since only
    /// it holds a place whose document is gone.
    fn notes_go_on(&self, held: &HeldState) -> Result<bool, String> {
        let place = &held.place;
        let Some(own) = correlation_of(held) else {
            return Ok(false);
        };
        let answers = |of: &HeldState| {
            let notes = of.place.notes_of.as_ref();
            of.place.drive == place.drive && notes.is_some_and(|of| of.origin == own)
        };
        if self.known().iter().any(|of| answers(of)) {
            return Ok(true);
        }
        let store = self.drives.store(&place.drive);
        for facts in store.places()? {
            if facts.id == own || facts.launch.repository != place.address {
                continue;
            }
            let launched_for = |event: &Event| {
                matches!(event, Event::V10PlaceLaunched(of)
                    if of.claims_origin.0.as_deref() == Some(own.as_str()))
            };
            if store.events_of(&facts.id)?.iter().any(launched_for) {
                return Ok(true);
            }
        }
        Ok(false)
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
