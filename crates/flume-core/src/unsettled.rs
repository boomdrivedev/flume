//! A start whose agent began without its settings (35, 135, 161;
//! core.10): where the agent program's own word at its start, or at its
//! start's first prompt for a mode its program names only with a prompt,
//! shows it began otherwise than its start recorded, the start is
//! recorded so on the place by its variables' names alone and its mode,
//! its agent is sent no prompt, or none again, and once quiet it is ended
//! and its stage started afresh under the settings resolved then, counted
//! toward no bound of the kind's and waiting on no caller (31, 112). A
//! fresh start whose agent begins so again is never begun, its end naming
//! the same. A start that carried its stage's conversation and began so
//! is followed by a fresh start after the one whose agent stopped at its
//! account's usage limit, carrying nothing (146, 179).

use crate::start::StartReason;
use crate::uncarried::{after_uncarried, carries, words_after};
use crate::{Commit, Engine};
use flume_seams::*;

impl Engine {
    /// The starting start `start` of the stage at `index` read begun as
    /// `unsettled` says: recorded on the place once; once its agent is
    /// quiet, the agent ended and, where the stage's start before it
    /// began so too, the start never begun with its end naming how,
    /// else the stage started afresh with [`StartReason::Unsettled`]'s
    /// words, then the words `start` was given and each answer it took in
    /// its session (42), or, where the start carried its stage's conversation, with
    /// [`StartReason::Spent`]'s after the start whose agent stopped,
    /// carrying nothing; true when the stage moved (31, 35, 37, 43, 112,
    /// 146, 161, 179).
    pub(crate) fn read_unsettled(
        &self,
        id: &PlaceId,
        index: usize,
        start: &StartHeld,
        unsettled: Unsettled,
    ) -> bool {
        let now = self.host.now();
        let _ = now;
        let Some(again) = self.act_on(id, |held| {
            let stage = held.stages[index].name.clone();
            let again = held
                .unsettled
                .iter()
                .any(|read| read.stage == stage && read.start + 1 == start.n);
            if held
                .unsettled
                .iter()
                .any(|read| read.stage == stage && read.start == start.n)
            {
                return (again, vec![]);
            }
            (
                again,
                vec![Commit::of("v1.StartUnsettled")
                    .of_start(held, index)
                    .with("unsettled", &unsettled)],
            )
        }) else {
            return false;
        };
        let Some(held) = self.held(id) else {
            return false;
        };
        let reading = self.read_agent(id, start);
        if !reading.quiet() {
            return false;
        }
        let identity = &start.identity;
        // A close of the start open runs on: its end was read before it.
        if crate::close::closing(&held, &held.stages[index].name, start.n).is_some() {
            return false;
        }
        // What the terminal shows of a start never begun, read before its
        // close ends it, so the step after the close reads it.
        if again {
            let mut end = self.read_out(&held, start, true);
            end.unsettled = Some(Box::new(unsettled));
            self.on_start(id, identity, |held, at| {
                vec![Commit::of("v1.StageEndRead")
                    .of_stage(held, at)
                    .with("end", &end)]
            });
        }
        if reading.state != AgentState::Stopped {
            return self.close_for(id, start, CloseFor::Unsettled).is_ok();
        }
        self.unsettled_closed(id, index, start);
        true
    }

    /// The start `start` of the stage at `index` read begun without its
    /// settings, its agent closed or read stopped: where the stage's start
    /// before it began so too, never begun with the end read before its
    /// close; else the stage started afresh, as [`Engine::read_unsettled`]
    /// says.
    pub(crate) fn unsettled_closed(&self, id: &PlaceId, index: usize, start: &StartHeld) {
        let identity = &start.identity;
        let Some(held) = self.held(id) else {
            return;
        };
        let stage = held.stages[index].name.clone();
        let again = held
            .unsettled
            .iter()
            .any(|read| read.stage == stage && read.start + 1 == start.n);
        let Some(unsettled) = held
            .unsettled
            .iter()
            .find(|read| read.stage == stage && read.start == start.n)
            .map(|read| read.unsettled.clone())
        else {
            return;
        };
        if again {
            let end = held.stages[index].end.clone().unwrap_or_else(|| {
                let mut end = self.read_out(&held, start, true);
                end.unsettled = Some(Box::new(unsettled.clone()));
                end
            });
            self.on_start(id, identity, |held, at| {
                vec![Commit::of("v1.AgentNeverBegun")
                    .of_start(held, at)
                    .with("stopped", true)
                    .with("end", &end)]
            });
            return;
        }
        let (words, carry) = if carries(start) {
            let why = format!(
                "the start that carried its conversation began {}",
                unsettled.words()
            );
            (words_after(start), after_uncarried(start, why))
        } else {
            (Some(StartReason::Unsettled.after(&held, start)), None)
        };
        {
            let _room = self.host.room();
            let order = self.queue().next_order();
            self.on_start(id, identity, |held, at| {
                vec![Commit::of("v1.StageRequeued").of_start(held, at).with(
                    "room",
                    RoomWait {
                        order,
                        words: words.clone(),
                        carry: carry.clone(),
                        ..RoomWait::default()
                    },
                )]
            });
        }
        self.start_stage(id, index, words);
    }
}
