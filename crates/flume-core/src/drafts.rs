//! What a drop takes back of the claim store. When a person drops a place,
//! nothing of it comes back at them later, so flume withdraws each version
//! that the place proposed under its own origin and that still waits, in the
//! name that proposed it (a-waiting-proposal-is-a-card-on-the-rail,
//! the-author-of-a-proposal-withdraws-it). What a person answered stays as it
//! is, and so does what a person proposed.
//!
//! The dropped place's tidy asks it, after the place's end is written, so the
//! drop waits for nothing of it. What the store did not take is owed: the
//! place is kept with words that say so, and each settle asks again, after a
//! restart too, since the place's own state says that it was dropped. A place
//! whose launch goes on at a newer lease, or in a later try of its work, keeps
//! its drafts for the next agent.

use crate::proposed::correlation_of;
use crate::Engine;
use flume_seams::*;

/// The reason that a withdrawal gives the claim store.
const DROPPED: &str = "its place was dropped";

impl Engine {
    /// Withdraws each version that waits on the origin of the dropped place
    /// `held`. Otherwise the words that say what is still owed, while which
    /// the place is not tidied. A round that ended asks nothing.
    pub(crate) fn drafts_owed(&self, held: &HeldState) -> Option<String> {
        let place = &held.place;
        let origin = place.claims_origin.as_ref()?;
        let Some(claims) = self.bound(place).ok()?.claims else {
            self.log(&format!(
                "the place {} was dropped, and what waits on {origin} was not withdrawn: {} binds no claims profile",
                place.id, place.repository
            ));
            return None;
        };
        let owed = |why: &str| {
            Some(format!(
                "the withdrawal of what waits on {origin} is still owed, and the next settle asks it again: {why}"
            ))
        };
        let read = claims.round(origin, correlation_of(held).as_deref(), &place.drive);
        let waits = match &read {
            RoundRead::Ended { .. } => return None,
            RoundRead::Waiting { versions } if versions.is_empty() => return None,
            RoundRead::Waiting { versions } => Ok(versions),
            RoundRead::CouldNotRead { reason } => Err(reason),
        };
        // The next agent of the launch goes on from the drafts, so a store
        // that cannot be read keeps no newer lease waiting either.
        match self.launch_goes_on(place) {
            Ok(true) => return None,
            Ok(false) => {}
            Err(why) => return owed(&why),
        }
        let versions = match waits {
            Ok(versions) => versions,
            Err(reason) => return owed(reason),
        };
        let left: Vec<String> = versions
            .iter()
            .filter_map(
                |version| match claims.withdraw(version, &place.drive, DROPPED) {
                    VersionWithdrawal::Withdrawn
                    | VersionWithdrawal::Closed
                    | VersionWithdrawal::APersons => None,
                    VersionWithdrawal::CouldNot { reason } => Some(format!("{version}: {reason}")),
                },
            )
            .collect();
        match left.is_empty() {
            true => None,
            false => owed(&left.join("; ")),
        }
    }
}
