//! The person's round a stage that proposes waits on, read at each settle
//! of its place (a-stage-that-proposes-waits-on-the-persons-round-in-boom,
//! flume-reads-a-proposing-stages-round-at-each-settle-through-its-claims-seam).
//! A place whose current stage hibernates by its round is pending, so the
//! host's watch settles it
//! (a-settle-reads-only-the-places-where-something-is-pending), and its
//! settle reads the round on the place's origin once, on the place's
//! drive, through the claims seam its binding names, waiting for nothing.
//! A round that waits records the versions that wait; a read that could
//! not run records its words, and changes nothing else.

use crate::{Engine, Step};
use flume_seams::*;

/// The index of the place's current stage where it hibernates by the
/// person's round, waiting on it.
pub(crate) fn waits_on_round(held: &HeldState) -> Option<usize> {
    let index = held.current?;
    let stage = &held.stages[index];
    let by_round = stage
        .start
        .as_ref()
        .and_then(|start| start.hibernated.as_ref())
        .is_some_and(|hibernated| hibernated.why == HibernatedBy::Round);
    (held.phase == Phase::Live
        && stage.state == StageState::Hibernating
        && stage.round.is_some()
        && by_round)
        .then_some(index)
}

impl Engine {
    /// One read of the round the stage at `index` waits on. True where it
    /// took the round's end, so the settle steps on; false where the round
    /// goes on or the read could not run, which it records alone.
    pub(crate) fn read_round(&self, id: &PlaceId, index: usize) -> bool {
        let Some(read) = self.store.read(id) else {
            return false;
        };
        let held = read.state;
        if waits_on_round(&held) != Some(index) {
            return false;
        }
        let read = match (&held.place.claims_origin, self.bound(&held.place)) {
            (None, _) => RoundRead::CouldNotRead {
                reason: "the place keeps no origin of its claims".into(),
            },
            (Some(_), Err(reason)) => RoundRead::CouldNotRead { reason },
            (Some(origin), Ok(bound)) => match bound.claims {
                Some(claims) => claims.round(origin, &held.place.drive),
                None => RoundRead::CouldNotRead {
                    reason: format!(
                        "{} binds no claims profile to read the round through",
                        held.place.repository
                    ),
                },
            },
        };
        match read {
            RoundRead::Waiting { versions } if !versions.is_empty() => {
                self.round_noted(id, index, |round| {
                    round.waiting = versions.clone();
                    round.unread = None;
                });
                false
            }
            RoundRead::CouldNotRead { reason } => {
                self.round_noted(id, index, |round| round.unread = Some(reason.clone()));
                false
            }
            RoundRead::Waiting { .. } | RoundRead::Ended { .. } => false,
        }
    }

    /// Notes what a read found on the round the stage at `index` waits on,
    /// in one write that changes nothing else, where it still waits on it
    /// and the note changes it.
    fn round_noted(&self, id: &PlaceId, index: usize, note: impl Fn(&mut RoundHeld)) {
        self.update(id, |held| {
            if waits_on_round(held) != Some(index) {
                return Step::Keep(());
            }
            let Some(round) = held.stages[index].round.as_mut() else {
                return Step::Keep(());
            };
            let before = round.clone();
            note(round);
            if *round == before {
                Step::Keep(())
            } else {
                Step::Write(())
            }
        });
    }
}
