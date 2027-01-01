//! The close of an agent as an act of its place: the queue records that it
//! begins before the terminal is asked, and how it ended after
//! (an-act-is-done-only-after-its-event-is-committed). The close of an agent
//! for its stage to hibernate is recorded with the hibernation that asks for
//! it.

use super::changes::CLOSES;
use super::queue::{ActCame, Asks, Standing};
use super::state::{OpenAct, PlaceState};
use crate::joined::Changed;
use crate::start::Starts;
use crate::Engine;
use flume_events::v10::{CallOutcome, CallType};
use flume_seams::{AgentState, Closed, Identity, PlaceId, PlaceRead, StartHeld};

const CLOSE: &str = "close_agent";

/// One step of the close of an agent.
#[derive(Clone, Debug)]
pub(crate) enum Closing {
    /// The agent under `identity` is about to be closed.
    Begins { identity: Identity },
    /// The close `act` is over: the agent ended, or it did not, for
    /// `refused`.
    Came {
        act: String,
        refused: Option<String>,
    },
}

impl Standing {
    /// The change that `closing` makes of the place, or none: a close that
    /// begins while another of the same agent runs is that one, and it ends
    /// once.
    pub(crate) fn closing(&self, cause: &str, closing: &Closing) -> Option<Changed> {
        let state = self.at.state();
        let (index, open) = match closing {
            Closing::Begins { identity } => {
                (state.held.index_of(identity), close_of(state, identity))
            }
            Closing::Came { act, .. } => (None, state.acts.iter().find(|open| open.id == *act)),
        };
        match (closing, open) {
            (Closing::Begins { .. }, None) => Some(self.turned(cause, |turn| {
                turn.act_started(CallType::CloseAgent, index, CLOSES);
            })),
            (Closing::Came { refused, .. }, Some(act)) => {
                let result = match refused {
                    Some(_) => CallOutcome::Failed,
                    None => CallOutcome::Done,
                };
                Some(self.turned(cause, |turn| {
                    turn.act_ended(&act.id, result, refused.as_deref());
                }))
            }
            (Closing::Begins { .. }, Some(_)) | (Closing::Came { .. }, None) => None,
        }
    }
}

/// The close of the agent under `identity` that is open.
fn close_of<'a>(state: &'a PlaceState, identity: &Identity) -> Option<&'a OpenAct> {
    let index = state.held.index_of(identity);
    let run = index.and_then(|index| state.current_run(index));
    let mut acts = state.acts.iter();
    acts.find(|act| act.kind == CLOSE && !act.given && act.run_id.as_deref() == run)
}

/// What flume says of an agent under `identity` that did not take its end,
/// for `reason`.
pub(crate) fn not_ended(identity: &Identity, reason: &str) -> String {
    format!("{identity} did not end when closed: {reason}")
}

impl Engine {
    /// Closes the agent of `start` as an act of its place. One that already
    /// stopped has ended, whatever its terminal answers. Or why
    /// the agent did not end, which the place records as a failure
    /// (flume-never-ends-an-agent-that-is-not-quiet-unless-forced). An agent
    /// that this settle read is read anew first: one that began to work since
    /// is not closed, and nothing is recorded of it. Where the
    /// act's start cannot be recorded, the terminal is not asked and flume's
    /// log says why. An end that the store does not take is said again at the
    /// place's next settle, and whoever waits on the close is given the
    /// store's words.
    pub(crate) fn close_agent(
        &self,
        place: &PlaceId,
        start: &StartHeld,
    ) -> Result<Option<String>, String> {
        let identity = start.identity.clone();
        // A command's run is no agent: it has no quiet to wait for.
        if !start.command && !self.agent_on(start).still_ends() {
            return Err(format!("{identity} is not quiet now"));
        }
        let begins = Closing::Begins {
            identity: identity.clone(),
        };
        let begun = self
            .told(place, Asks::Closing(begins))
            .and_then(|told| told.ok_or_else(|| self.no_place(place)))
            .and_then(|_| {
                let state = self.store.place_state(place);
                let act =
                    state.and_then(|state| close_of(&state, &identity).map(|act| act.id.clone()));
                act.ok_or_else(|| format!("its close is not among the acts of {place}"))
            });
        let act = match begun {
            Ok(act) => act,
            Err(why) => {
                self.log(&format!("the agent {identity} was not closed: {why}"));
                return Err(why);
            }
        };
        let agent = self.agent_on(start);
        let refused = match agent.close() {
            Closed::Refused { .. } if self.stands(place, start) == AgentState::Stopped => None,
            Closed::Refused { reason } => Some(reason),
            _ => None,
        };
        let came = Closing::Came {
            refused: refused.as_deref().map(|why| not_ended(&identity, why)),
            act,
        };
        match (refused, self.closed(place, came)) {
            (None, unrecorded) => Ok(unrecorded),
            (Some(reason), None) => Err(reason),
            (Some(reason), Some(why)) => Err(format!("{reason}, which was not recorded: {why}")),
        }
    }

    /// Records `came`, how a close of the place ended, or keeps it for the
    /// place's next settle where the store does not take it, whose words it
    /// gives then.
    fn closed(&self, place: &PlaceId, came: Closing) -> Option<String> {
        let why = self.told(place, Asks::Closing(came.clone())).err()?;
        self.log(&why);
        self.store.owes_close(place, came);
        Some(why)
    }

    /// Records the end of each close of the place that its store did not take.
    pub(crate) fn end_closes_owed(&self, place: &PlaceId) {
        for came in self.store.closes_owed(place) {
            self.closed(place, came);
        }
    }

    /// Looks what became of `act` of the place `id`, which an earlier run of
    /// flume host began and nobody saw end
    /// (an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated). It
    /// changes nothing. An act that no single read tells the truth of is not
    /// known, and the place's settle reads it from what the act was to
    /// change.
    pub fn look_at(&self, id: &str, act: &OpenAct) -> ActCame {
        let ended = format!("flume host ended before the act {} did", act.kind);
        let standing = match self.standing_of(id) {
            Ok(Some(standing)) => standing,
            Ok(None) => return ActCame::NotKnown(ended),
            Err(why) => return ActCame::NotKnown(format!("{ended}: {why}")),
        };
        let state = standing.at.state();
        let found = match act.kind.as_str() {
            CLOSE | "open_agent" => {
                let run = act.run_id.as_deref();
                let index = (0..state.held.stages.len())
                    .find(|index| run.is_some() && state.current_run(*index) == run);
                let start = index.and_then(|index| state.held.stages[index].start.as_ref());
                let closes = act.kind == CLOSE;
                match start.map(|start| self.agent_on(start).state()) {
                    None => None,
                    Some(AgentState::Unknown) => Some((None, "its agent could not be read")),
                    Some(AgentState::Stopped) => Some((Some(closes), "its agent does not run")),
                    Some(_) => Some((Some(!closes), "its agent runs")),
                }
            }
            "create_worktree" | "remove_worktree" => {
                let place = &state.held.place;
                let makes = act.kind == "create_worktree";
                let bound = self.bound(place).ok();
                let read = bound.map(|bound| bound.place.read(&place.place_ref()));
                match read {
                    None => None,
                    Some(PlaceRead::CouldNotRead { .. }) => {
                        Some((None, "its worktree could not be read"))
                    }
                    Some(PlaceRead::Gone) => Some((Some(!makes), "its worktree does not stand")),
                    // A make that a stop cut off leaves a locked worktree with
                    // no files, and somebody else's can stand there since.
                    Some(PlaceRead::Live { branch, holds, .. })
                        if makes && (branch != place.branch || holds.any()) =>
                    {
                        Some((
                            Some(false),
                            "what stands there is no worktree as a make leaves it",
                        ))
                    }
                    Some(PlaceRead::Live { .. }) => Some((Some(makes), "its worktree stands")),
                }
            }
            _ => None,
        };
        match found {
            Some((Some(done), words)) => ActCame::Found {
                done,
                words: format!("{ended}, and {words}"),
            },
            Some((None, words)) => ActCame::NotKnown(format!("{ended}, and {words}")),
            None => ActCame::NotKnown(ended),
        }
    }
}
