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

use crate::machine::asks::runs::{HoldsDue, HoldsEnded};
use crate::Engine;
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
            .ask(
                id,
                HoldsDue {
                    live_only,
                    asked: asked.clone(),
                },
            )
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
        self.ask(
            id,
            HoldsEnded {
                answered: answered.clone(),
            },
        );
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
pub(crate) fn left_words(identity: &Identity, words: &str) -> String {
    format!("the processes of {identity} did not all end: {words}")
}
