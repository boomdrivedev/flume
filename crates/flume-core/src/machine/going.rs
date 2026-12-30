//! How a place goes, decided in its queue: a launch that ends as refused, the
//! removal of a place whose work is over, and the end of what this computer
//! keeps of it. Each is one turn of the place, so none of them comes between
//! an act of the place and its end
//! (flume-host-decides-each-places-events-in-turn).

use super::queue::Standing;
use super::state::OpenAct;
use super::turn::Turn;
use crate::joined::Changed;
use flume_events::v10::{CallOutcome, CallType};
use flume_seams::{Phase, Revision};

/// How long the removal of a place may run.
const REMOVES: u64 = 60 * 60;

/// The kind of the act that removes a place.
const REMOVAL: &str = "remove_worktree";

/// One step of a place's going.
#[derive(Clone, Debug)]
pub(crate) enum Going {
    /// The launch made no place, for `why`: it ends as refused, once, with
    /// `head`, that of the branch that flume keeps. The place stands until
    /// what was made of it is removed.
    /// It is of the place whose id is `id` alone, never of a later place at
    /// its path.
    Refused {
        id: String,
        why: String,
        head: Option<Revision>,
    },
    /// What the place stands on is made: its worktree, its checkouts or its
    /// branch. An undo of the launch removes that alone, and nothing that
    /// stood there before.
    Made,
    /// The removal of the place, whose work is over, begins. It is refused
    /// while another act of the place runs, so the end of that act is
    /// recorded before anything goes.
    Begins,
    /// The removal went no further, for `why`, and a later settle begins one
    /// of its own.
    Stopped { why: String },
    /// What was made of the place is gone, and its folders go now: the
    /// removal is over. It is a turn of its own, before the folders go, so no
    /// stop and no refusal leaves a removal that nobody can end.
    Ended,
    /// The place's folders went: this computer registers the place no more.
    LetGo,
}

impl Standing {
    /// The change that `going` makes of the place, or none where it was made
    /// already. Or why the place does not take it.
    pub(crate) fn going(&self, cause: &str, going: &Going) -> Result<Option<Changed>, String> {
        let state = self.at.state();
        let place = &state.held.place.id;
        let changed = match going {
            Going::Refused { id, .. } if *id != self.at.id => {
                return Err(format!(
                    "another place stands at {place} than the one whose launch is refused"
                ))
            }
            Going::Refused { .. } if state.refused => return Ok(None),
            Going::Refused { why, head, .. } => {
                if !matches!(state.held.phase, Phase::Making { .. }) {
                    return Err(format!(
                        "the place {place} is made, so its launch is not refused"
                    ));
                }
                self.turned(cause, |turn| {
                    for act in &state.acts {
                        turn.act_ended(&act.id, CallOutcome::Failed, Some(why));
                    }
                    turn.refuse(why, head.as_ref());
                })
            }
            Going::Made if state.made.is_some() => return Ok(None),
            Going::Made => self.turned(cause, |turn| {
                turn.made();
            }),
            Going::Begins => {
                if !matches!(state.held.phase, Phase::Over { .. } | Phase::Gone { .. }) {
                    return Err(format!("the work of the place {place} is not over"));
                }
                if let Some(act) = state.acts.iter().find(|act| self.runs(act)) {
                    return Err(format!(
                        "the place {place} is not removed while its act {} runs",
                        act.kind
                    ));
                }
                // One whose end the store did not take goes on.
                let ours = |act: &&OpenAct| self.begun.contains(&act.id) && !self.past(act);
                if state
                    .acts
                    .iter()
                    .filter(ours)
                    .any(|act| act.kind == REMOVAL)
                {
                    return Ok(None);
                }
                self.turned(cause, |turn| {
                    self.end_left(turn, &state.acts);
                    turn.act_started(CallType::RemoveWorktree, None, REMOVES);
                })
            }
            Going::Stopped { why } => {
                let Some(act) = state.open_act(REMOVAL, None) else {
                    return Ok(None);
                };
                self.turned(cause, |turn| {
                    turn.act_ended(&act.id, CallOutcome::Failed, Some(why));
                })
            }
            Going::Ended if state.acts.is_empty() => {
                self.may_go()?;
                return Ok(None);
            }
            Going::Ended => {
                self.may_go()?;
                self.turned(cause, |turn| {
                    let (removal, left): (Vec<_>, Vec<_>) =
                        (state.acts.iter().cloned()).partition(|act| act.kind == REMOVAL);
                    self.end_left(turn, &left);
                    for act in removal {
                        turn.act_ended(&act.id, CallOutcome::Done, None);
                    }
                })
            }
            Going::LetGo => {
                self.may_go()?;
                self.turned(cause, |turn| turn.unregistered())
            }
        };
        Ok(Some(changed))
    }

    /// Or why nothing of the place may go yet: only a place whose launch was
    /// refused, or whose worktree is gone, does.
    pub(crate) fn may_go(&self) -> Result<(), String> {
        let state = self.at.state();
        let gone = matches!(state.held.phase, Phase::Gone { .. } | Phase::Tidied { .. });
        match state.refused || gone {
            true => Ok(()),
            false => Err(format!(
                "the place {} is not let go of before it is removed",
                state.held.place.id
            )),
        }
    }

    /// Whether whoever asked for `act` still does it: this run of flume host
    /// began it, and its time is not over. A removal is the settle's own,
    /// which holds the place's settle. A setup runs until its end is on
    /// record, whatever the clock says: its own bound pauses while the
    /// computer sleeps, and the clock does not.
    pub(super) fn runs(&self, act: &OpenAct) -> bool {
        act.kind != REMOVAL
            && self.begun.contains(&act.id)
            && (act.kind == super::setup::SETUP || !self.past(act))
    }

    fn past(&self, act: &OpenAct) -> bool {
        self.now > act.at + act.limit
    }

    /// Ends each of `acts`, which nobody does any more.
    fn end_left(&self, turn: &mut Turn, acts: &[OpenAct]) {
        for act in acts {
            let (result, words) = match self.past(act) {
                true => (
                    CallOutcome::TimedOut,
                    format!("it took more than {} s", act.limit),
                ),
                false => (
                    CallOutcome::Failed,
                    "nobody was left to say how it ended".to_string(),
                ),
            };
            turn.act_ended(&act.id, result, Some(&words));
        }
    }
}

#[cfg(test)]
#[path = "../tests/goings.rs"]
mod tests;
