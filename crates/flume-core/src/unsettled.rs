//! A start whose agent began without its settings. The agent program's
//! own word at its start may show that it began otherwise than its start
//! recorded. For a mode that its program names only with a prompt, that
//! word comes at the start's first prompt. Then the start is recorded so
//! on the place, by its variables' names alone and its mode, and its
//! agent is sent no prompt, or none again
//! (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
//! Once the agent is quiet, it is ended, and its stage starts afresh under
//! the settings resolved then
//! (flume-never-ends-an-agent-that-is-not-quiet-unless-forced). That start
//! counts toward no bound of the kind's and waits on no caller. When a
//! fresh start's agent begins so again, the start is never begun, and its
//! end names the same. When a start that carried its stage's conversation
//! begins so, a fresh start follows, after the start it carried from and
//! for the same cause, and carries nothing.

use crate::start::{StartReason, Starts};
use crate::uncarried::{after_uncarried, carries, words_after};
use crate::{Engine, Step};
use flume_seams::*;

impl Engine {
    /// Reads the starting start `start` of the stage at `index` as begun
    /// the way `unsettled` says. It records that on the place once. Once
    /// the start's agent is quiet, it ends the agent. When the stage's
    /// start before it began so too, the start is never begun, and its end
    /// names how. Else the stage starts afresh with
    /// [`StartReason::Unsettled`]'s words, then the words `start` was given
    /// and each answer it took in its session. When the start carried its
    /// stage's conversation, the fresh start carries nothing, and takes the
    /// words its carry's cause gives, as `words_after` says. True when
    /// the stage moved.
    pub(crate) fn read_unsettled(
        &self,
        id: &PlaceId,
        index: usize,
        start: &StartHeld,
        unsettled: Unsettled,
    ) -> bool {
        let now = self.host.now();
        let Some(written) = self.update(id, |held| {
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
                return Step::Keep((held.clone(), again));
            }
            held.unsettled.push(UnsettledStart {
                stage,
                start: start.n,
                at: now,
                unsettled: unsettled.clone(),
            });
            Step::Write((held.clone(), again))
        }) else {
            return false;
        };
        let (held, again) = written;
        let reading = self.read_agent(id, start);
        if !reading.quiet() {
            return false;
        }
        let identity = &start.identity;
        if reading.state != AgentState::Stopped {
            if let Closed::Refused { reason } = self.agent_on(start).close() {
                self.failed_end(id, identity, &reason);
                return false;
            }
        }
        if again {
            let mut end = self.read_out(&held, start, true);
            end.unsettled = Some(Box::new(unsettled));
            self.end_start(
                id,
                identity,
                |_, state| {
                    *state = StageState::NeverBegun;
                },
                Some(end),
            );
            return true;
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
            self.wait_or_due(id, index, |held| {
                let Some(at) = held.index_of(identity) else {
                    return Step::Keep(());
                };
                let stage = &mut held.stages[at];
                if let Some(start) = stage.start.as_mut() {
                    start.first_quiet = None;
                }
                stage.state = StageState::WaitingForRoom;
                stage.end = None;
                stage.room = Some(RoomWait {
                    order,
                    words: words.clone(),
                    carry: carry.clone(),
                    ..RoomWait::default()
                });
                Step::Write(())
            });
        }
        // The ended agent's exit its watch heard is written once its stage
        // no longer runs it, so it holds no room and no place.
        self.record_of(id, Some(identity));
        self.start_stage(id, index, words);
        true
    }
}
