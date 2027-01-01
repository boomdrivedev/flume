//! What becomes of a place's making, its stages, their starts and agents.

pub(crate) mod ends;
mod starts;

pub(crate) use ends::*;
pub(crate) use starts::*;

use crate::machine::decide::{family, Step};
use crate::start::Starts;
use flume_seams::{HeldState, Identity, StageState, StartHeld};

family!(
    Runs:
    // A place's making.
    MakingClaimed, ReadyAndLive, PlaceReadied, PlaceLive,
    // A stage's start.
    StageClaimed, RunClaimed, NextStage,
    // What its open came to.
    OpeningEnded, AgentOpened, RunOpened, DialogHeld, DialogKept, OpenUnanswered, NotOpened,
    // Its prompt.
    AgentStarted, PromptReceived, BegunAfter, SendingClaimed, SendingTaken, FailureAdded,
    // A stage that starts afresh, or resumes.
    WaitsAgain, UncarriedRead, SessionGone, UnsettledRead, ResumeWaits,
    // What a settle reads of its agent.
    AgentRead, IdleOver, IdleBegun, ReadOut, AgentsWaiting, ObservationsRecorded, UnreadReported,
    OwnWorkReported, OutlivesBegun, OutlivesReported, SessionReadAgain, ContextReadAgain,
    // Its end.
    RunBegun, RunFailed, StartEnded, CutOffFound, StageEnded, StageIdled, LeftInPane, EndedQuiet,
    WordGiven, WordPassed, RunOver, HoldsDue, HoldsEnded,
    // Its hibernation.
    TurnEnded, HibernationClaimed, HibernationLetGo, HibernationEnded, RoundWaited,
    // What its caller is shown.
    StallRead, CluesShown,
);

/// Changes the start under `identity`, if it is still the stage's. A start
/// read begun has read what its stage's retry gave it.
fn on_start(
    held: &mut HeldState,
    identity: &Identity,
    change: impl FnOnce(&mut StartHeld, &mut StageState),
) -> Step<()> {
    if let Some(index) = held.index_of(identity) {
        let stage = &mut held.stages[index];
        if let Some(start) = stage.start.as_mut() {
            change(start, &mut stage.state);
        }
        if stage.state == StageState::Begun {
            stage.begun();
        }
    }
    Step::Write(())
}
