//! What is pending on a place
//! (a-settle-reads-only-the-places-where-something-is-pending): something
//! is pending while a change that calls flume nothing may have moved the
//! place. flume alone reads it, from the place's held state, the host's
//! deliveries as one read of them gives them and the host's clock, and for
//! a base place from what the pass read of it ([`BaseRead`]), asking
//! no seam: no merge queue, terminal, agent program, place or change. A
//! watch's settle, and the settle an acting command or a wait runs first
//! where none keeps watch, settle only the places it reads pending.
//!
//! Each reason mirrors the step of the settle that acts on it, and tests
//! what that step tests before it acts: `step` for the phases, a live
//! start and the submission, `settle_takes` for a take on a stop-short's
//! answer, `collect_take`, `contested` and `forecast_base` for a base
//! place, the stall's reading for the
//! times, and the recording of an end's delivery and of a notice's claim
//! for the hand-overs. Handing a recipient its
//! batch, and waking a role's address an end stands pending for, are the
//! settle's own steps for the host, taken whether or not a place is
//! pending, so a place whose end waits only on its recipient is not read.
//! A live place whose move, read again, waits on no caller, with no stage
//! waiting for room, is pending too, so a state no reason foresaw is
//! settled as before rather than left.

use crate::base::{base_place, on_branch_in, submission_in_flight};
use crate::fixes::fix_standing_in;
use crate::held::{read_stall, wait_moved};
use crate::joined::SharedState;
use crate::start::Starts;
use crate::status::waiting_on;
use flume_seams::{
    is_address, EndHeld, EndOf, FixEnded, HeldState, Owing, Phase, Seconds, StageState,
};

/// What a pass read of a live base place from its one reading of the
/// places.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BaseRead {
    /// How many places are being made or live on its branch.
    pub on_branch: usize,
    /// Whether a fix of it is written live and no place stands for it.
    pub unlaunched: bool,
}

impl BaseRead {
    /// What `every`, one reading of the places, says of the live base place
    /// `held`.
    pub(crate) fn of<'a>(
        held: &HeldState,
        every: impl Iterator<Item = &'a SharedState> + Clone,
    ) -> BaseRead {
        BaseRead {
            on_branch: on_branch_in(every.clone(), &held.place).len(),
            unlaunched: held.fixes.iter().any(|fix| {
                fix.ended == FixEnded::Live
                    && fix_standing_in(every.clone(), &held.place.id, fix.number).is_none()
            }),
        }
    }
}

/// Why something is pending on a place, one of a closed set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Pending {
    /// It is being made.
    Making,
    /// Its work is over, and it is not yet tidied away.
    Over,
    /// Its document, kept once tidied for its ends, is to be written
    /// again or let go: the recipients its ends stand pending for differ
    /// from those it holds, or none are.
    Kept,
    /// A stage of it starts or runs: a start held live, whose agent may
    /// have ended with no word, never received its prompt, worked past
    /// its limit or spent its account; or an agent kept open for its
    /// answer whose letting go is not yet recorded whole. A start whose
    /// record holds no exit holds room, in any state, a never-begun or
    /// lost stage's among them, and makes its place pending whatever the
    /// place waits on, its caller's retry among them: this reason is read
    /// before every reason the place waits on
    /// (a-settle-reads-only-the-places-where-something-is-pending,
    /// every-step-of-a-start-reads-whether-its-agent-lives-first).
    Runs,
    /// Its submission is in flight: made with no outcome held, refused
    /// while it waits on its caller, so the base's records may still
    /// decide it, or due with no hold on it and no live start; or a submit
    /// of it was cut off by flume host's end, whatever holds it, so the
    /// base's records say whether the merge queue made it.
    Submission,
    /// It is a base place whose base, branch or wait may have moved: nobody
    /// hears its merge queue; a take of it is open or its fix
    /// waited for a branch that is now free; it waits on the entries a
    /// conflict named; a fix of it is written live and does not stand; or
    /// the wait it holds is not the one its branch's places give now.
    Base,
    /// A time it waits on has come: the move it waits on its caller for
    /// waited its stall's bound.
    Time,
    /// An end of it waits to be handed on by its place's settle: an end
    /// with recipients whose delivery the host's deliveries do not hold
    /// yet, or a notice answered sent whose hand-over they lack.
    Handing,
    /// It waits on nothing: a live place whose move, read again, waits on
    /// no caller and no room, so a step is the settle's to take.
    Nothing,
    /// It holds a stall of a move that it waits on no more, as a place does
    /// that an earlier version of flume left stalled at a kind's end where
    /// this one ends it.
    StallOver,
    /// A stage of it hibernates by the person's round, which each
    /// settle reads once, or it proposes and stands still, and its round may
    /// have ended all the same, or it is a talk that goes on, whose agent a
    /// send back is to reach
    /// (a-stage-that-proposes-waits-on-the-persons-round-in-boom).
    Round,
    /// An answer is being taken for a stop-short of it, whose command may
    /// have ended or whose take may have lapsed, which the settle's
    /// settling of takes reads.
    Taken,
}

/// Why something is pending on `held` at `now`, as `owing` reads the
/// host's deliveries and, for a live base place, `base` the places. Where
/// `hears`, a subscription tells of each change of its merge queue, so a
/// submission in flight and a base are no reason of themselves. None
/// where it waits only on an answer, its caller's
/// word or a drop, its current stage hibernating among them, on room
/// the host's settle starts host-wide, or on the places on its branch.
pub(crate) fn pending(
    held: &HeldState,
    owing: &Owing,
    now: Seconds,
    base: Option<&BaseRead>,
    hears: bool,
) -> Option<Pending> {
    match &held.phase {
        Phase::Making { .. } => return Some(Pending::Making),
        Phase::Over { .. } | Phase::Gone { .. } => return Some(Pending::Over),
        Phase::Tidied { pending_for, .. } if held.pending_for(owing) != *pending_for => {
            return Some(Pending::Kept);
        }
        Phase::Tidied { .. } | Phase::Live => {}
    }
    if held.ends.iter().any(|end| handing(held, end, owing)) {
        return Some(Pending::Handing);
    }
    if held.phase != Phase::Live {
        return None;
    }
    if held.live_start().is_some() || kept_open_unclosed(held) {
        return Some(Pending::Runs);
    }
    if held.ends.iter().any(|end| end.claim.is_some()) {
        return Some(Pending::Taken);
    }
    let submission = &held.submission;
    let in_queue = submission_in_flight(held) || !submission.earlier.is_empty();
    let due = submission.due && !crate::amendments::holds_the_end(held);
    if (in_queue && !hears) || submission.cut_off || (due && held.live_start().is_none()) {
        return Some(Pending::Submission);
    }
    if base.is_some_and(|base| !hears || base_moved(held, base, now)) {
        return Some(Pending::Base);
    }
    let on_branch = base.map(|base| base.on_branch);
    match stall_read(held, now, on_branch) {
        Some(StallNow::Comes) => return Some(Pending::Time),
        Some(StallNow::Over) => return Some(Pending::StallOver),
        None => {}
    }
    // A stage that hibernates by the person's round has its round read at
    // each settle of its place, and so has one that proposes and stands
    // still, and a talk that goes on.
    if crate::round::reads_round(held) {
        return Some(Pending::Round);
    }
    // Any other hibernating stage takes no step and waits on no move of
    // its caller's: its caller's resume, a message, its answer or a
    // delivery at its role's address wakes it, each by an act or the
    // host's own steps, never by its place's settle.
    if held
        .current
        .is_some_and(|index| held.stages[index].state == StageState::Hibernating)
    {
        return None;
    }
    let room = held
        .stages
        .iter()
        .any(|stage| stage.state == StageState::WaitingForRoom);
    // A base place with places on its branch waits on them.
    let places = on_branch.is_some_and(|places| places > 0);
    // A submission that is heard waits for its merge queue's change.
    let queue = in_queue && hears;
    if waiting_on(held, on_branch).is_none() && !room && !places && !queue {
        return Some(Pending::Nothing);
    }
    None
}

/// Whether the base, the branch or the wait of the live base place `held`
/// may have moved, as `base` reads it: what `collect_take`, `contested`,
/// `live_fix`, `forecast_base` and the stall's reading each test.
fn base_moved(held: &HeldState, base: &BaseRead, now: Seconds) -> bool {
    let take = &held.take;
    base.unlaunched
        || take.open()
        || take.cut_off
        || (take.fix_waits && base.on_branch == 0)
        || held.contested.is_some()
        || wait_moved(held, base.on_branch, now)
}

/// Whether `end` of `held` waits to be handed on by a settle of its
/// place, as `owing` reads the stores' deliveries: its delivery not yet
/// recorded though it has recipients, where the store of its place's drive
/// speaks the version of deliveries and was read, so the settle's write
/// commits it; a stall whose answerer could not be read has none
/// (an-ends-delivery-is-committed-with-the-write-that-records-the-end). An
/// end recorded and pending for a recipient nothing handed it to is no reason to read its place: the settle of the pending
/// places hands every recipient's batch, and wakes each role's address
/// such an end stands pending for, host-wide, once the places are
/// settled, so it moves no later than a settle of every place would and
/// reads no seam of the place
/// (a-settle-reads-only-the-places-where-something-is-pending).
fn handing(held: &HeldState, end: &EndHeld, owing: &Owing) -> bool {
    let earlier = matches!(
        end.of,
        EndOf::Stall {
            answerer_read: false,
            ..
        }
    );
    let drive = crate::drive::drive_of(&held.place);
    !earlier
        && !end.delivery_recorded
        && end.delivery(&held.place, owing).is_none()
        && held.place.delivery_key(&end.of).is_some()
        && !end.recipients(&held.place.recipients).is_empty()
        && owing.lasts.contains_key(drive)
}

/// Whether a role's address an end of `held` stands pending for waits on
/// a wake, as the settle's wake step reads it: an address that has not
/// read that end, a notice aside, of a place not being made. The settle of the pending
/// places wakes these for the places it did not read.
pub(crate) fn waits_on_a_wake(held: &HeldState, owing: &Owing) -> bool {
    !matches!(held.phase, Phase::Making { .. })
        && held.ends.iter().any(|end| {
            end.pending(&held.place, owing)
                .iter()
                .any(|address| is_address(address) && !end.read_by(&held.place, owing, address))
        })
}

/// Whether the place `held` rests: no agent of it can write to its tree or
/// move its branch, nothing of it is on its way in the merge queue, and its
/// stage is delivered or finished, or waits on a person's word with its agent
/// gone. So is a place whose work is over, landed or dropped. What moves it is
/// an event of it: a submission's end, a message, an answer, a resume, a retry
/// or a drop. So a round over the host reads nothing of its branch and its
/// tree, and an ask that shows the place does
/// (flume-host-answers-status-from-the-status-it-keeps).
pub(crate) fn at_rest(held: &HeldState) -> bool {
    if held.live_start().is_some() {
        return false;
    }
    match held.phase {
        Phase::Over { .. } => return true,
        Phase::Live => {}
        Phase::Making { .. } | Phase::Gone { .. } | Phase::Tidied { .. } => return false,
    }
    let submission = &held.submission;
    if submission_in_flight(held)
        || !submission.earlier.is_empty()
        || submission.due
        || submission.submitting
        || submission.cut_off
    {
        return false;
    }
    match (&held.chart, held.current) {
        (Some(chart), _) => chart.over,
        (None, Some(index)) => matches!(
            held.stages[index].state,
            StageState::Delivered
                | StageState::Finished
                | StageState::EndedShort
                | StageState::Hibernating
        ),
        (None, None) => false,
    }
}

/// Whether the agent of the place's current stage, ended short needing an
/// answer and kept open for it, has its letting go or its end still to
/// record: none recorded, or recorded with no time it ended, as the
/// settle's close of a kept session tests.
fn kept_open_unclosed(held: &HeldState) -> bool {
    let Some(index) = held.current else {
        return false;
    };
    let stage = &held.stages[index];
    if stage.state != StageState::EndedShort || stage.start.is_none() {
        return false;
    }
    stage
        .end
        .as_ref()
        .filter(|end| end.open_until.is_some())
        .is_some_and(|end| {
            end.closed
                .as_ref()
                .is_none_or(|closed| closed.ended_at.is_none())
        })
}

/// What a settle's reading of the stall would change of a place.
enum StallNow {
    /// Its time has come: the move it waits on its caller for is recorded
    /// stalled.
    Comes,
    /// The move that it holds stalled is not the one that it waits on now, if
    /// it waits on any. No clock tells of it, since its time came long ago.
    Over,
}

/// What the settle's reading of the stall at `now` would change: the move
/// the place waits on its caller for is read again at the clock, a base
/// place's with `on_branch` places on its branch. Read on a copy, so nothing
/// is written and no answerer is asked.
fn stall_read(held: &HeldState, now: Seconds, on_branch: Option<usize>) -> Option<StallNow> {
    let mut next = held.clone();
    read_stall(&mut next, now, on_branch, &|_| None);
    let stalled = |held: &HeldState| held.waiting.as_ref().is_some_and(|waiting| waiting.stalled);
    match (stalled(held), stalled(&next)) {
        (true, false) => Some(StallNow::Over),
        (false, true) => Some(StallNow::Comes),
        _ => (next.ends != held.ends).then_some(StallNow::Comes),
    }
}

/// Whether a change in `held`'s merge queue can move it: a live place
/// whose submission is in flight, a refused one its caller waits on
/// among them, or that keeps an earlier one whose end is not read, or a
/// base place, whose base may move. A watch that hears
/// its merge queue follows the repository of each such place
/// (flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription).
pub(crate) fn moved_by_its_merge_queue(held: &HeldState) -> bool {
    held.phase == Phase::Live
        && (submission_in_flight(held)
            || !held.submission.earlier.is_empty()
            || base_place(&held.place.kind))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::telemetry::tests::World;
    use flume_seams::{AgentState, Exit, Host, Observation, Observed, Over, Reading};

    /// What a place at rest is, by what its held state says of its agent, its
    /// submission, its stage and its phase.
    #[test]
    fn a_place_rests_once_its_agent_is_gone_and_nothing_of_it_is_on_its_way() {
        let world = World::new();
        let id = world.launch("one");
        world.engine().settle(Some(&id));
        let begun = world.store.held(&id).expect("the place");
        assert_eq!(begun.stages[0].state, StageState::Begun, "{begun:?}");
        let with = |change: &dyn Fn(&mut HeldState)| {
            let mut held = begun.clone();
            change(&mut held);
            held
        };
        let gone = |held: &mut HeldState, state: StageState| {
            held.stages[0].state = state;
            let start = held.stages[0].start.as_mut().expect("its start");
            start.observed = Some(Observed {
                observation: Observation::Exited { exit: Exit::Ended },
                at: 1,
            });
        };
        assert!(!at_rest(&begun), "its agent works");
        let quiet = with(&|held| held.stages[0].state = StageState::Delivered);
        assert!(!at_rest(&quiet), "its agent's exit is not heard");
        for state in [
            StageState::Delivered,
            StageState::Finished,
            StageState::EndedShort,
            StageState::Hibernating,
        ] {
            assert!(at_rest(&with(&|held| gone(held, state))), "{state:?}");
        }
        for state in [StageState::WaitingForRoom, StageState::Repeating] {
            assert!(!at_rest(&with(&|held| gone(held, state))), "{state:?}");
        }
        let due = with(&|held| {
            gone(held, StageState::Delivered);
            held.submission.due = true;
        });
        assert!(!at_rest(&due), "its submission is to be made");
        let submitting = with(&|held| {
            gone(held, StageState::Delivered);
            held.submission.submitting = true;
        });
        assert!(!at_rest(&submitting), "its submission is being made");
        let over = with(&|held| {
            gone(held, StageState::Lost);
            held.phase = Phase::Over {
                over: Over::Dropped,
                kept: None,
            };
        });
        assert!(at_rest(&over), "its work is over");
    }

    /// The settling spec's scenario "A never-begun start whose agent
    /// still runs".
    #[test]
    fn a_start_that_holds_room_is_pending_whatever_its_place_waits_on() {
        let world = World::new();
        let identity = flume_seams::Identity {
            repository: crate::repository_id(&format!(
                "{}/.git",
                crate::telemetry::tests::REPOSITORY
            )),
            place: "fix--one".into(),
            stage: "code".into(),
            start: 1,
            resume: 0,
        };
        world.agent.receives_at(&identity, None);
        world.agent.set_started(&identity, Reading::Yes);
        // A settle ends a never-begun start's agent once quiet, and its
        // start holds room until that exit is heard.
        world.terminal.hold_exit(&identity);
        let id = world.launch("one");
        world.engine().settle(Some(&id));
        let held = world.store.held(&id).expect("the place");
        let start = held.stages[0].start.clone().expect("its start");
        assert_eq!(held.stages[0].state, StageState::NeverBegun, "{held:?}");
        assert_eq!(start.prompt.sendings.len(), 2, "two sendings");
        assert!(!start.exited(), "its exit is not heard");
        world.terminal.set_state(&identity, AgentState::Working);
        assert!(
            waiting_on(&held, None).is_some(),
            "the place waits on its caller's retry"
        );
        let engine = world.engine();
        let now = world.host.now();
        assert_eq!(
            pending(&held, &engine.owing(), now, None, false),
            Some(Pending::Runs),
            "pending while its start's record holds no exit"
        );
        world.terminal.send_exit(&identity, Exit::Ended);
        world.engine().settle(Some(&id));
        let held = world.store.held(&id).expect("the place");
        assert!(
            held.stages[0]
                .start
                .as_ref()
                .is_some_and(|start| start.exited()),
            "the exit written"
        );
        assert_ne!(
            pending(
                &held,
                &world.engine().owing(),
                world.host.now(),
                None,
                false
            ),
            Some(Pending::Runs),
            "pending no more for its start"
        );
    }
}
