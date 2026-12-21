//! Each start's hold ended once its start's record holds its agent's exit:
//! an agent that stopped by itself or was ended, a start its stage's next
//! start replaced, and a start
//! written before any hold was recorded, which is ended by its secret and
//! recorded with no scope
//! (every-process-of-a-stages-agent-ends-with-the-agent). An end the host
//! answers ended is recorded and never asked again; one that left a
//! process is named once among the place's failures and asked again at
//! each later settle and tidy until the host answers it ended, never twice
//! in one settle. The host's end runs outside every write of held state,
//! since it may wait on processes to end, and asking it again finds nothing
//! and returns at once (every-act-of-flume-is-safe-to-repeat).

use crate::start::Starts;
use crate::{Engine, Step};
use flume_seams::*;
use std::collections::BTreeSet;

impl Engine {
    /// The settle's ends of holds: those of a live place alone, since a
    /// place whose work is over has its holds ended by its tidy, which
    /// keeps it while an end leaves a process. `asked` holds each identity
    /// whose end this settle already asked, so a settle that ends holds
    /// after each of its steps asks each hold's end once.
    pub(crate) fn end_live_holds(
        &self,
        id: &PlaceId,
        asked: &mut BTreeSet<Identity>,
    ) -> Vec<String> {
        self.end_holds_of(id, true, asked)
    }

    /// The tidy's ends of holds, before anything of the place is removed.
    pub(crate) fn end_holds(&self, id: &PlaceId) -> Vec<String> {
        self.end_holds_of(id, false, &mut BTreeSet::new())
    }

    /// Ends the hold of each start of the place whose record holds its
    /// agent's exit, or that its stage's next start replaced, and whose end
    /// the place does not record, first giving a stage's start whose record
    /// holds its exit and has no hold recorded one with no scope. It records
    /// each end the host answers ended at the host's clock, and names each
    /// that left a process among the place's failures where the last
    /// failure is not the same. It gives the words of each end that left
    /// one, none where every end ended. Where `live_only` says so, a place
    /// that is not live is left as it is. A hold whose identity `asked`
    /// holds is not asked again, and each hold asked is added to it.
    fn end_holds_of(
        &self,
        id: &PlaceId,
        live_only: bool,
        asked: &mut BTreeSet<Identity>,
    ) -> Vec<String> {
        let due = self
            .update(id, |held| {
                // A tidied place's tidy ended every hold of it.
                if matches!(held.phase, Phase::Tidied { .. })
                    || (live_only && held.phase != Phase::Live)
                {
                    return Step::Keep(vec![]);
                }
                let written_before: Vec<HoldHeld> = held
                    .stages
                    .iter()
                    .filter_map(|stage| stage.start.as_ref())
                    .filter(|start| {
                        start.exited()
                            && !held
                                .start_holds
                                .iter()
                                .any(|hold| hold.identity == start.identity)
                    })
                    .map(|start| HoldHeld {
                        identity: start.identity.clone(),
                        secret: start.secret.clone(),
                        scope: None,
                        unscoped: None,
                        ended_at: None,
                    })
                    .collect();
                held.start_holds.extend(written_before);
                let live: Vec<Identity> = held
                    .live_starts()
                    .map(|(_, start)| start.identity.clone())
                    .collect();
                let due: Vec<(Identity, Secret)> = held
                    .start_holds
                    .iter()
                    .filter(|hold| {
                        hold.ended_at.is_none()
                            && !live.contains(&hold.identity)
                            && !asked.contains(&hold.identity)
                    })
                    .map(|hold| (hold.identity.clone(), hold.secret.clone()))
                    .collect();
                Step::Write(due)
            })
            .unwrap_or_default();
        if due.is_empty() {
            return vec![];
        }
        asked.extend(due.iter().map(|(identity, _)| identity.clone()));
        let answered: Vec<(Identity, HoldEnded)> = due
            .into_iter()
            .map(|(identity, secret)| {
                let ended = self.host.end_hold(&secret);
                (identity, ended)
            })
            .collect();
        let now = self.host.now();
        self.update(id, |held| {
            for (identity, ended) in &answered {
                match ended {
                    HoldEnded::Ended => {
                        if let Some(hold) = held
                            .start_holds
                            .iter_mut()
                            .find(|hold| &hold.identity == identity && hold.ended_at.is_none())
                        {
                            hold.ended_at = Some(now);
                        }
                    }
                    HoldEnded::Left { words } => {
                        let failure = left_words(identity, words);
                        if held.failures.last() != Some(&failure) {
                            held.failures.push(failure);
                        }
                    }
                }
            }
            Step::Write(())
        });
        answered
            .iter()
            .filter_map(|(identity, ended)| match ended {
                HoldEnded::Left { words } => Some(left_words(identity, words)),
                HoldEnded::Ended => None,
            })
            .collect()
    }
}

/// What an end of `identity`'s hold left, in the host's words.
fn left_words(identity: &Identity, words: &str) -> String {
    format!("the processes of {identity} did not all end: {words}")
}
