//! What a settle reads of a start's agent, the ends of the stages, their
//! holds and their hibernation, and what the place's caller is shown.

use super::on_start;
use crate::chart::is_at;
use crate::held::read_stall;
use crate::hibernate::hibernation_ending;
use crate::live::LiveRead;
use crate::machine::decide::{Decides, Step};
use crate::open_sessions::last_answer;
use crate::reading::lines_from;
use crate::start::Starts;
use crate::talk_round::{sleeps, talks};
use flume_seams::*;
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};

/// What a settle read of the running stage of the start under `identity`,
/// whose agent it read at `at`, against the stage's `limit`: since when its
/// agent asks, is unread, waits on its own work or is quiet, whether the
/// stage is stuck, and whether its agent works past the limit
/// (a-quiet-stage-is-reported-stuck-and-a-long-one-working-past-its-limit-and-neither-is-ended,
/// each-place-is-one-trace-and-no-telemetry-carries-words-or-paths).
#[derive(Clone, Debug)]
pub(crate) struct AgentRead {
    pub identity: Identity,
    pub at: Seconds,
    pub limit: Seconds,
    pub asking: bool,
    pub unread: bool,
    pub on_own_work: bool,
    pub quiet: bool,
    pub working: bool,
    /// The head of the place's branch, unread where it gave none.
    pub head: Revision,
    pub delivered: bool,
    /// When the agent took its last answer in its session.
    pub answered: Option<Seconds>,
}

/// Whether a branch whose last head was `was` moved to `now`: not where
/// `now` was not read, nor where the first head read is the `base`.
fn moved(was: &Revision, now: &Revision, base: &Revision) -> bool {
    was != now && !now.is_unread() && !(was.is_unread() && now == base)
}

impl Decides for AgentRead {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        let at = self.at;
        let base = held.place.base_revision.clone();
        let was = held.index_of(&self.identity).and_then(|index| {
            let start = held.stages[index].start.as_ref()?;
            Some((index, start.last_head.clone()))
        });
        let step = on_start(held, &self.identity, |start, state| {
            since(&mut start.asking_since, self.asking, at);
            since(&mut start.unread_since, self.unread, at);
            since(&mut start.own_work_since, self.on_own_work, at);
            if moved(&start.last_head, &self.head, &base) {
                start.last_head = self.head.clone();
                start.last_head_move = at;
                start.first_quiet = None;
            }
            if self.delivered {
                start.first_quiet = None;
                start.past_limit = false;
                if *state == StageState::Stuck {
                    *state = StageState::Begun;
                }
                return;
            }
            if self.quiet {
                let since = *start.first_quiet.get_or_insert(at);
                if at.saturating_sub(since) >= self.limit {
                    *state = StageState::Stuck;
                }
            } else {
                start.first_quiet = None;
                if *state == StageState::Stuck {
                    *state = StageState::Begun;
                }
                if self.working {
                    start.past_limit =
                        at.saturating_sub(working_from(start, self.answered)) >= self.limit;
                }
            }
        });
        if let Some((index, was)) = was {
            if moved(&was, &self.head, &base) {
                word_lapses(held, index, &self.head, at);
            }
        }
        step
    }
}

/// Keeps in `kept` since when a settle read something so: from `at` where
/// it was not, and none where it is not.
fn since(kept: &mut Option<Seconds>, so: bool, at: Seconds) {
    match (so, *kept) {
        (true, None) => *kept = Some(at),
        (false, Some(_)) => *kept = None,
        _ => {}
    }
}

/// Since when a start's agent counts toward its stage's working limit: the
/// latest of the stage's beginning, `answered`, the last answer its agent
/// took in its session, and the head's last move
/// (a-quiet-stage-is-reported-stuck-and-a-long-one-working-past-its-limit-and-neither-is-ended).
fn working_from(start: &StartHeld, answered: Option<Seconds>) -> Seconds {
    start
        .begun_at
        .unwrap_or(start.started_at)
        .max(start.last_head_move)
        .max(answered.unwrap_or_default())
}

/// The conversation under `identity` was read idle no more.
#[derive(Clone, Debug)]
pub(crate) struct IdleOver {
    pub identity: Identity,
}

impl Decides for IdleOver {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        on_start(held, &self.identity, |start, _| start.first_quiet = None)
    }
}

/// The conversation under `identity` was read idle, first now where it was
/// not already
/// (a-stage-that-hibernates-ends-its-agent-and-keeps-its-session-for-a-resume).
#[derive(Clone, Debug)]
pub(crate) struct IdleBegun {
    pub identity: Identity,
}

impl Decides for IdleBegun {
    type Told = ();

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<()> {
        on_start(held, &self.identity, |start, _| {
            start.first_quiet.get_or_insert(now);
        })
    }
}

/// What a stuck agent said last, or that it goes on, was read.
#[derive(Clone, Debug)]
pub(crate) struct ReadOut {
    /// The stage's index.
    pub stage: usize,
    pub end: Option<StageEnd>,
}

impl Decides for ReadOut {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        held.stages[self.stage].end.clone_from(&self.end);
        Step::Write(())
    }
}

/// Whether each live start's agent, whose profile does not build own work,
/// was read waiting now: since when is kept, and any other reading clears
/// it.
#[derive(Clone, Debug)]
pub(crate) struct AgentsWaiting {
    pub readings: Vec<(Identity, bool)>,
}

impl Decides for AgentsWaiting {
    type Told = ();

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<()> {
        let mut changed = false;
        for (identity, waiting) in &self.readings {
            let Some(index) = held.index_of(identity) else {
                continue;
            };
            let Some(start) = held.stages[index]
                .start
                .as_mut()
                .filter(|start| !start.exited())
            else {
                continue;
            };
            let read = waiting.then(|| WaitingRead {
                since: start.waiting_read.map_or(now, |kept| kept.since),
                at: now,
            });
            if read != start.waiting_read {
                start.waiting_read = read;
                changed = true;
            }
        }
        if changed {
            Step::Write(())
        } else {
            Step::Keep(())
        }
    }
}

/// What was observed of each start whose record holds no exit. It answers
/// those that it recorded: each that differs from the record by its kind or
/// why, never by its time alone
/// (flumes-record-of-an-agent-follows-what-it-reads-of-the-agent-now).
#[derive(Clone, Debug)]
pub(crate) struct ObservationsRecorded {
    pub seen: Vec<(Identity, Observation)>,
}

impl Decides for ObservationsRecorded {
    type Told = Vec<(Identity, Observation)>;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<Self::Told> {
        let mut written = vec![];
        for (identity, observation) in &self.seen {
            let Some(index) = held.index_of(identity) else {
                continue;
            };
            // An exit a step still reads to take its close is that
            // step's to write: the record holds it once no step does.
            if observation.exited() && awaits_close(&held.stages[index]) {
                continue;
            }
            let Some(start) = held.stages[index]
                .start
                .as_mut()
                .filter(|start| !start.exited())
            else {
                continue;
            };
            if start
                .observed
                .as_ref()
                .is_none_or(|kept| kept.observation.differs(observation))
            {
                start.observed = Some(Observed {
                    observation: observation.clone(),
                    at: now,
                });
                written.push((identity.clone(), observation.clone()));
            }
        }
        if written.is_empty() {
            Step::Keep(written)
        } else {
            Step::Write(written)
        }
    }
}

/// Whether a step of a settle still reads the exit of `stage`'s start to
/// take the close it implies, so the record does not hold it yet: while the
/// stage runs, read lost, delivered or never begun by the step that reads
/// its exit.
fn awaits_close(stage: &StageHeld) -> bool {
    stage.state.running()
}

/// The agent under `identity` was read unread at `at`. Once, past its
/// stage's working `limit`, that is an end of the place, naming what flume
/// could not read
/// (a-quiet-stage-is-reported-stuck-and-a-long-one-working-past-its-limit-and-neither-is-ended,
/// flume-never-ends-an-agent-that-is-not-quiet-unless-forced,
/// each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
#[derive(Clone, Debug)]
pub(crate) struct UnreadReported {
    pub identity: Identity,
    pub at: Seconds,
    pub limit: Seconds,
    pub unread: Vec<String>,
}

impl Decides for UnreadReported {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        let Some(index) = held.index_of(&self.identity) else {
            return Step::Keep(());
        };
        let stage = &held.stages[index];
        let Some(start) = stage.start.as_ref().filter(|start| !start.exited()) else {
            return Step::Keep(());
        };
        let Some(since) = start.unread_since else {
            return Step::Keep(());
        };
        let from = working_from(start, last_answer(held, index, start));
        if self.at.saturating_sub(from) < self.limit {
            return Step::Keep(());
        }
        let of = EndOf::Unread {
            stage: stage.name.clone(),
            start: start.n,
            since,
            unread: self.unread.clone(),
        };
        report_once(held, of, self.at)
    }
}

/// The agent under `identity` was read waiting on its own work, `tasks`, at
/// `at`. Once, past its stage's working `limit` counted from that wait at
/// the earliest, that is an end of the place
/// (the-stop-check-sends-back-an-agent-that-would-go-quiet-with-nothing-done-and-nothing-said,
/// a-quiet-stage-is-reported-stuck-and-a-long-one-working-past-its-limit-and-neither-is-ended,
/// each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
#[derive(Clone, Debug)]
pub(crate) struct OwnWorkReported {
    pub identity: Identity,
    pub at: Seconds,
    pub limit: Seconds,
    pub tasks: Vec<OwnTask>,
}

impl Decides for OwnWorkReported {
    /// Whether the end was recorded now.
    type Told = bool;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<bool> {
        let Some(index) = held.index_of(&self.identity) else {
            return Step::Keep(false);
        };
        let stage = &held.stages[index];
        let Some(start) = stage.start.as_ref().filter(|start| !start.exited()) else {
            return Step::Keep(false);
        };
        let Some(since) = start.own_work_since else {
            return Step::Keep(false);
        };
        let from = working_from(start, last_answer(held, index, start)).max(since);
        if self.at.saturating_sub(from) < self.limit {
            return Step::Keep(false);
        }
        let of = EndOf::OwnWork {
            stage: stage.name.clone(),
            start: start.n,
            since,
            tasks: self.tasks.clone(),
        };
        match report_once(held, of, self.at) {
            Step::Write(()) => Step::Write(true),
            Step::Keep(()) => Step::Keep(false),
        }
    }
}

/// Records the end `of`, read at `at`, unless the place holds it already.
fn report_once(held: &mut HeldState, of: EndOf, at: Seconds) -> Step<()> {
    if held.ends.iter().any(|end| end.same(&of)) {
        return Step::Keep(());
    }
    held.ends.push(end_read(of, at));
    Step::Write(())
}

/// The end `of`, read at `at`, that no one has answered or been told.
fn end_read(of: EndOf, at: Seconds) -> EndHeld {
    EndHeld {
        of,
        read_at: at,
        delivery_recorded: false,
        answer: None,
        claim: None,
    }
}

/// The agent under `identity`, of a stage closed never begun, was first read
/// not quiet, or not read. It answers whether this recorded since when.
#[derive(Clone, Debug)]
pub(crate) struct OutlivesBegun {
    pub identity: Identity,
}

impl Decides for OutlivesBegun {
    type Told = bool;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<bool> {
        let Some(start) = held
            .index_of(&self.identity)
            .and_then(|index| held.stages[index].start.as_mut())
            .filter(|start| !start.exited() && start.outlives_since.is_none())
        else {
            return Step::Keep(false);
        };
        start.outlives_since = Some(now);
        Step::Write(true)
    }
}

/// The agent under `identity`, of a stage closed never begun, still stands
/// past the stage's working limit: the place's one end of it is `of`. It
/// answers whether this recorded it
/// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it,
/// flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
#[derive(Clone, Debug)]
pub(crate) struct OutlivesReported {
    pub identity: Identity,
    pub of: EndOf,
}

impl Decides for OutlivesReported {
    type Told = bool;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<bool> {
        let stands = held
            .index_of(&self.identity)
            .and_then(|index| held.stages[index].start.as_ref())
            .is_some_and(|start| !start.exited() && start.ended_quiet_at.is_none());
        if !stands || held.ends.iter().any(|end| end.same(&self.of)) {
            return Step::Keep(false);
        }
        held.ends.push(end_read(self.of.clone(), now));
        Step::Write(true)
    }
}

/// What holds the stage at `index`, which waits for room, was read again:
/// none where nothing holds it any more
/// (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
#[derive(Clone, Debug)]
pub(crate) struct SessionReadAgain {
    pub index: usize,
    pub session: Option<LiveRead>,
}

impl Decides for SessionReadAgain {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        if held.phase != Phase::Live || held.stages[self.index].state != StageState::WaitingForRoom
        {
            return Step::Keep(());
        }
        if let Some(room) = held.stages[self.index].room.as_mut() {
            self.session.clone().unwrap_or_default().hold(room);
        }
        Step::Write(())
    }
}

/// The context of the stage at `index`, which waits to start, was asked
/// again: why it is `unread`, none once each source answered. A source that
/// fails as it did writes nothing
/// (each-wait-names-whom-or-what-it-waits-on).
#[derive(Clone, Debug)]
pub(crate) struct ContextReadAgain {
    pub index: usize,
    pub unread: Option<String>,
}

impl Decides for ContextReadAgain {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        let live = held.phase == Phase::Live;
        let stage = &mut held.stages[self.index];
        let waits = live && stage.state == StageState::WaitingForRoom;
        match stage.room.as_mut().filter(|_| waits) {
            Some(room) if room.context != self.unread => {
                room.context.clone_from(&self.unread);
                Step::Write(())
            }
            _ => Step::Keep(()),
        }
    }
}

/// The command's run under `identity` began.
#[derive(Clone, Debug)]
pub(crate) struct RunBegun {
    pub identity: Identity,
}

impl Decides for RunBegun {
    type Told = ();

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<()> {
        on_start(held, &self.identity, |start, state| {
            if !start.exited() {
                *state = StageState::Begun;
                start.begun_at.get_or_insert(now);
            }
        })
    }
}

/// The command's run under `identity` failed with `words`, as its start
/// stopped with no exit recorded.
#[derive(Clone, Debug)]
pub(crate) struct RunFailed {
    pub identity: Identity,
    pub words: String,
    /// The path of its output.
    pub output: String,
}

impl Decides for RunFailed {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        if let Some(index) = held.index_of(&self.identity) {
            let stage = &mut held.stages[index];
            stage.state = StageState::Failed;
            stage.end = Some(StageEnd {
                words: Some(self.words.clone()),
                ran: Some(Ran {
                    exit: None,
                    output: self.output.clone(),
                    went_to: None,
                }),
                ..StageEnd::default()
            });
            held.failures.push(self.words.clone());
        }
        Step::Write(())
    }
}

/// How a start's stage closes once its agent, or its command's run, ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum StartEnds {
    /// Its agent is gone, with nothing delivered.
    Lost,
    /// Its prompt was never begun, and any dialog it showed is gone. It ends
    /// so only while its open stands as whoever says it read it.
    NeverBegun(OpenSeen),
    /// Its agent began without its settings, as the start before it did.
    Unsettled,
    /// It was stopped: a stage that starts or runs reads stopped.
    Stopped,
    /// Its caller stopped it: a stage that starts reads never begun, and one
    /// that runs reads stopped.
    StoppedByCaller,
    /// Its place's work is over: a stage that starts, runs or hibernates
    /// reads stopped, since nothing goes on with it.
    PlaceOver,
    /// Its command's run ended so, unless its record holds its exit.
    Ran(StageState),
}

/// What a read finds of the open of a start's agent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct OpenSeen {
    opening: Option<String>,
    named: bool,
}

impl OpenSeen {
    pub(crate) fn of(start: &StartHeld) -> OpenSeen {
        OpenSeen {
            opening: start.opening.clone(),
            named: start.named,
        }
    }
}

/// The start under `identity` ended so, with `end` as its stage's end where
/// one is given: the end is recorded whole with what was read of it.
#[derive(Clone, Debug)]
pub(crate) struct StartEnded {
    pub identity: Identity,
    pub ended: StartEnds,
    pub end: Option<StageEnd>,
}

impl Decides for StartEnded {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        if let Some(index) = held.index_of(&self.identity) {
            let stage = &mut held.stages[index];
            if let (StartEnds::NeverBegun(seen), Some(start)) = (&self.ended, &stage.start) {
                // Its agent opened since, so the next settle reads it again.
                if *seen != OpenSeen::of(start) {
                    return Step::Keep(());
                }
            }
            let started = stage.state == StageState::Starting;
            if let Some(start) = stage.start.as_mut() {
                self.ended.close(start, &mut stage.state);
            }
            // What its caller read of an agent that starts is the end of a
            // stage that still starts now. One that said it started, or that
            // the settle of its agent's exit ended first, reads stopped, which
            // has no such end.
            let ends = self.ended != StartEnds::StoppedByCaller || started;
            if let Some(end) = self.end.as_ref().filter(|_| ends) {
                stage.end = Some(end.clone());
            }
            // A command's delivery lets go of its stage's count, as an
            // agent's does.
            if stage.state == StageState::Delivered {
                stage.counts = None;
            }
        }
        Step::Write(())
    }
}

/// How long a computer's stop, or a sign-out, can take from the first
/// process that it ends to the end of flume host, at the most: systemd kills
/// what still runs 90 seconds after it asked it to end, for the system and
/// for a user alike, and macOS sooner, since its login window gives an app 45
/// seconds and launchd a service 20.
pub(crate) const STOP_TAKES: Seconds = 90;

/// flume host's last run ended at `ended`, and the computer stopped or its
/// user signed out after it, `by`. So the end of the start under `identity`,
/// which that run recorded in its last moments, is judged once more
/// (a-lost-stage-waits-for-its-caller).
#[derive(Clone, Debug)]
pub(crate) struct CutOffFound {
    pub identity: Identity,
    pub ended: Seconds,
    /// When the computer had started again, or its user signed in: what was
    /// recorded from then on is a later run's.
    pub until: Seconds,
    pub by: CutOff,
}

/// Why a start was not opened, where the terminal refused it for `reason`.
pub(crate) fn open_refused(identity: &Identity, reason: &str) -> String {
    format!("the terminal did not open {identity}: {reason}")
}

/// Why a start got no prompt, where the terminal refused it for `reason`.
pub(crate) fn send_refused(identity: &Identity, reason: &str) -> String {
    format!("the terminal did not send {identity} its prompt: {reason}")
}

impl CutOffFound {
    /// Whether the place waits on its caller for the stage at `index`, and
    /// nothing but the stop explains how that stage ended: its command's run
    /// failed as one that a stop ends does, or it is lost or never begun, no end of its own words, no act of somebody's
    /// and no close of flume's ended its agent, and in the last moments of that
    /// run its agent's exit was recorded, which does not say why it came, or
    /// its terminal failed to open it or to give it its prompt.
    pub(crate) fn explains(&self, held: &HeldState, index: usize) -> bool {
        let stage = &held.stages[index];
        let (Some(start), Some(end)) = (&stage.start, &stage.end) else {
            return false;
        };
        let waits = held.waiting.as_ref().map(|waiting| &waiting.on);
        let waited_on = waits.is_some_and(|on| on.stage.as_ref() == Some(&stage.name));
        if !waited_on || start.stop_asked || end.unsettled.is_some() {
            return false;
        }
        let judged = match stage.state {
            StageState::Lost | StageState::NeverBegun => terminal_failed(held, stage),
            // A command tells its exit itself, so its end holds what its
            // watch would have given.
            StageState::Failed if run_stopped(stage) => true,
            _ => return false,
        };
        if judged {
            return stage.since.is_some_and(|at| self.in_the_last_moments(at));
        }
        let by_itself =
            end.words.is_none() && start.ended_quiet_at.is_none() && start.outlives_since.is_none();
        by_itself
            && start
                .observed
                .as_ref()
                .is_some_and(|of| stop_can_end(&of.observation) && self.in_the_last_moments(of.at))
    }

    /// Whether `at` is at most [`STOP_TAKES`] before that run ended, and
    /// before the next one could begin.
    fn in_the_last_moments(&self, at: Seconds) -> bool {
        at.saturating_add(STOP_TAKES) >= self.ended && at < self.until
    }
}

/// Whether a stop can give a program the exit `code`: that of a signal that a
/// stop sends, SIGHUP, SIGKILL or SIGTERM, 128 and the signal's number. A
/// program that exits with any other code ended by itself.
pub(crate) fn stop_gives(code: i32) -> bool {
    matches!(code, 129 | 137 | 143)
}

/// How a failure begins of a run whose session `session` began otherwise than
/// its start recorded.
pub(crate) fn began_otherwise(session: &str) -> String {
    format!("`{session}` began otherwise than its start recorded")
}

/// Why a command was not run, where its script was not written for `failure`.
pub(crate) fn script_unwritten(identity: &Identity, failure: &str) -> String {
    format!("{identity}'s script was not written: {failure}")
}

/// Whether the run of the command stage `stage`, which failed, ended as one
/// that a stop ends does: with no exit told, its terminal's failure to run it
/// among them, or with a signal's. One that flume did not run, since its script
/// was not written or it began otherwise than recorded, did not.
fn run_stopped(stage: &StageHeld) -> bool {
    let (Some(start), Some(end)) = (&stage.start, &stage.end) else {
        return false;
    };
    let Some(ran) = &end.ran else {
        return false;
    };
    let others = [
        began_otherwise(&stage.name),
        script_unwritten(&start.identity, ""),
    ];
    let words = end.words.as_deref().unwrap_or_default();
    ran.exit.is_none_or(stop_gives)
        && CutOff::of_words(words).is_none()
        && !others.iter().any(|other| words.starts_with(other))
}

/// Whether a stop can have made the exit `of`: a signal that a stop sends ended
/// its program, or nothing gives its code.
fn stop_can_end(of: &Observation) -> bool {
    match of {
        Observation::Exited { exit } => match exit {
            Exit::Code { code } => stop_gives(*code),
            Exit::Ended | Exit::Gone => true,
            _ => false,
        },
        _ => false,
    }
}

/// Whether the terminal failed the start of `stage`, which never began, as one
/// that is ending does: it refused the open, gave no answer to it, never
/// brought the agent up, or refused the prompt. A file of the start that was
/// not written is no failure of the terminal's.
fn terminal_failed(held: &HeldState, stage: &StageHeld) -> bool {
    let (Some(start), Some(end)) = (&stage.start, &stage.end) else {
        return false;
    };
    if stage.state != StageState::NeverBegun {
        return false;
    }
    let begins = |words: &str, by: String| words.starts_with(&by);
    if start.named {
        let sends = |failure: &String| begins(failure, send_refused(&start.identity, ""));
        return end.words.is_none() && held.failures.iter().any(sends);
    }
    let refused = |words: &String| begins(words, open_refused(&start.identity, ""));
    start.unanswered.is_some() || end.words.as_ref().is_none_or(refused)
}

impl Decides for CutOffFound {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        let live = held.phase == Phase::Live;
        let Some(index) = held.index_of(&self.identity).filter(|_| live) else {
            return Step::Keep(());
        };
        // Its caller may have retried it since it was read.
        if !self.explains(held, index) {
            return Step::Keep(());
        }
        let stage = &mut held.stages[index];
        let (work, begun) = match stage.state {
            StageState::Failed => {
                let start = stage.start.as_ref();
                (
                    StageWork::Command,
                    start.is_some_and(|start| start.begun_at.is_some()),
                )
            }
            state => (StageWork::Agent, state == StageState::Lost),
        };
        if let Some(end) = &mut stage.end {
            end.words = Some(self.by.words(work, begun).to_string());
        }
        Step::Write(())
    }
}

impl StartEnds {
    fn close(&self, start: &mut StartHeld, state: &mut StageState) {
        match self {
            StartEnds::Lost => *state = StageState::Lost,
            StartEnds::NeverBegun(_) => {
                start.dialog = None;
                *state = StageState::NeverBegun;
            }
            StartEnds::Unsettled => *state = StageState::NeverBegun,
            // A stopped stage hibernates no more, though its agent's close
            // for that was claimed and its exit is not heard yet.
            StartEnds::Stopped => {
                if *state == StageState::Starting || state.running() {
                    start.hibernated = None;
                    *state = StageState::Stopped;
                }
            }
            StartEnds::StoppedByCaller => {
                if *state == StageState::Starting {
                    *state = StageState::NeverBegun;
                } else if state.running() {
                    start.hibernated = None;
                    *state = StageState::Stopped;
                }
            }
            StartEnds::PlaceOver => {
                if state.running() || *state == StageState::Hibernating {
                    start.hibernated = None;
                    *state = StageState::Stopped;
                }
            }
            StartEnds::Ran(ran) => {
                if !start.exited() {
                    *state = *ran;
                }
            }
        }
    }
}

/// The stage of the start under `identity` ended as `state`, with what it
/// delivered
/// (a-stage-records-what-it-makes-and-flume-carries-it-as-written). It
/// answers false where the stage had ended.
#[derive(Clone, Debug)]
pub(crate) struct StageEnded {
    pub identity: Identity,
    pub state: StageState,
    pub head: Revision,
    pub report: Option<String>,
    /// The last words of its agent, as the agent's own record holds them;
    /// none where it holds none.
    pub last_words: Option<String>,
    /// The end's own words, which its event closes with in place of its
    /// agent's: those of [`owes_nothing_words`], or none.
    pub words: Option<String>,
    /// The lines that `made.jsonl` holds.
    pub lines: Vec<String>,
    /// The entry of the newest act of the person's round that ended it,
    /// which is taken in the same write. The stage does not end where that
    /// round is taken already.
    pub round: Option<u64>,
}

impl Decides for StageEnded {
    type Told = bool;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<bool> {
        let state = self.state;
        let Some(index) = held.index_of(&self.identity) else {
            return Step::Keep(false);
        };
        if let Some(entry) = self.round {
            if !crate::round::take_at_the_end(held, index, entry, now) {
                return Step::Keep(false);
            }
        }
        let stage = &mut held.stages[index];
        // A lost or hibernating stage has no agent to end, and ends at
        // its caller's finish (a-conversation-ends-only-on-its-callers-finish).
        // A stage ends once: only while it runs, waits on its answer, or
        // is lost or hibernating, never again once ended.
        let lost = matches!(stage.state, StageState::Lost | StageState::Hibernating);
        let ends = lost || stage.state.running() || stage.state == StageState::EndedShort;
        let Some(start) = stage.start.as_mut().filter(|_| ends) else {
            return Step::Keep(false);
        };
        start.first_quiet = None;
        start.past_limit = false;
        stage.state = state;
        stage.untaken = None;
        // They go into the end's event alone: a delivered end gives its
        // place's recipients and status none of its agent's words.
        if let Some(words) = &self.last_words {
            held.asks.push(CallerAsk::LastWords {
                stage: index,
                words: words.clone(),
            });
        }
        // A repetition that delivered its group with a task still unticked
        // records no end, and keeps its count, so the stage's end carries
        // every repetition's lines in order
        // (a-repeating-stage-works-one-task-group-at-a-time).
        if state == StageState::Repeating {
            if moved(&start.last_head, &self.head, &held.place.base_revision) {
                start.last_head = self.head.clone();
                start.last_head_move = now;
            }
            stage.end = None;
            return Step::Write(true);
        }
        let from = stage
            .start
            .as_ref()
            .map_or(0, |start| lines_from(Some(&*stage), start));
        stage.made_from = None;
        let made = self
            .lines
            .iter()
            .skip(from)
            .map(|line| Made::read(line))
            .collect();
        stage.end = Some(StageEnd {
            head: Some(self.head.clone()).filter(|head| !head.is_unread()),
            report: self.report.clone(),
            words: self.words.clone(),
            made,
            ..StageEnd::default()
        });
        ended_by_word(held, index);
        let stage = &mut held.stages[index];
        // The stage's delivery, or its caller's finish, lets go of
        // its count, so its next start counts afresh; any other end
        // keeps it (a-deliverable-counts-only-when-made-since-its-stage-started).
        if matches!(state, StageState::Delivered | StageState::Finished) {
            stage.counts = None;
        }
        // A statechart place is submitted once its run is over, never
        // at a session's delivery. A manual last stage that delivered owes
        // its caller's word first ([`WordGiven`])
        // (a-stages-end-takes-the-policy-auto-or-manual).
        let last = crate::elaborations::next_stage(held, index).is_none();
        if last && held.place.kind.lands && held.chart.is_none() && !owes_word(held, index) {
            held.submission.due = true;
            held.submission.cut_off = false;
            held.submission.unanswered = None;
        }
        // So is the run that was over already, where its caller had its manual
        // last stage run again and finished it on its question.
        let again = held.chart.is_some() && crate::amendments::works_again(held, index);
        if again
            && state == StageState::Finished
            && held.declared(index).waits_for_word()
            && held.place.kind.lands
            && owed_before_submission(held).is_none()
        {
            submission_due(held);
        }
        Step::Write(true)
    }
}

/// What the words of [`owes_nothing_words`] start with.
const NO_DELIVERABLE: &str = "no deliverable was made: ";

/// What they end with, after who said it.
const OWES_NOTHING: &str = " said that this stage owes nothing";

/// The words of the end of a stage that its caller finished with no
/// deliverable made, `by` who said that it owes nothing, where that is known
/// (a-stage-that-needs-an-answer-waits-for-one-answer-and-goes-on-in-its-agents-session-while-kept-open).
pub(crate) fn owes_nothing_words(by: Option<&str>) -> String {
    format!(
        "{NO_DELIVERABLE}{}{OWES_NOTHING}",
        by.unwrap_or("its caller")
    )
}

/// Whether `words`, which the event of a finished stage closes with, are
/// those of [`owes_nothing_words`] and not its agent's last. flume's store
/// holds such an end as any finished one, so its words alone say it.
pub(crate) fn says_it_owes_nothing(words: &str) -> bool {
    words.starts_with(NO_DELIVERABLE) && words.ends_with(OWES_NOTHING)
}

/// The stage of the start under `identity`, stuck with its agent quiet
/// since `since`, ends short in flume's words, `end`. It answers false where
/// the stage moved, or its agent was read otherwise, since
/// (a-stuck-stage-ends-short-in-flumes-words-with-one-notice).
#[derive(Clone, Debug)]
pub(crate) struct StageIdled {
    pub identity: Identity,
    pub since: Seconds,
    /// How long after this end the agent is kept open for its answer; none
    /// where it is not kept open.
    pub keep_open: Option<Seconds>,
    pub end: StageEnd,
}

impl Decides for StageIdled {
    type Told = bool;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<bool> {
        let Some(index) = held.index_of(&self.identity) else {
            return Step::Keep(false);
        };
        let stage = &mut held.stages[index];
        let same = stage.state == StageState::Stuck
            && stage
                .start
                .as_ref()
                .is_some_and(|start| !start.exited() && start.first_quiet == Some(self.since));
        if !same {
            return Step::Keep(false);
        }
        stage.state = StageState::EndedShort;
        stage.end = Some(StageEnd {
            open_until: self.keep_open.map(|of| now.saturating_add(of)),
            ..self.end.clone()
        });
        Step::Write(true)
    }
}

/// The newest end of the run `n` of `stage`, as `ends` owes it.
pub(crate) fn owed_end<'a>(
    ends: &'a mut [EndHeld],
    stage: &str,
    n: u32,
) -> Option<&'a mut StageEnd> {
    ends.iter_mut().rev().find_map(|held| match &mut held.of {
        EndOf::Stage {
            stage: of,
            start,
            end,
            ..
        } if of == stage && *start == n => Some(&mut **end),
        _ => None,
    })
}

/// What the terminal brought back in the pane of the never-begun
/// conversation under `identity` is left there for a person. It answers
/// whether this said so first
/// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
#[derive(Clone, Debug)]
pub(crate) struct LeftInPane {
    pub identity: Identity,
}

impl Decides for LeftInPane {
    type Told = bool;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<bool> {
        let Some(index) = held.index_of(&self.identity) else {
            return Step::Keep(false);
        };
        let stage = &mut held.stages[index];
        if stage.state != StageState::NeverBegun {
            return Step::Keep(false);
        }
        let start = self.identity.start;
        let name = stage.name.clone();
        match stage.end.as_mut() {
            Some(end) if !end.left_in_pane => end.left_in_pane = true,
            _ => return Step::Keep(false),
        }
        if let Some(end) = owed_end(&mut held.ends, &name, start) {
            end.left_in_pane = true;
        }
        Step::Write(true)
    }
}

/// The agent under `identity`, of a stage closed never begun, was ended
/// quiet, and its exit is not heard yet
/// (a-start-holds-room-only-while-its-agent-lives).
#[derive(Clone, Debug)]
pub(crate) struct EndedQuiet {
    pub identity: Identity,
}

impl Decides for EndedQuiet {
    type Told = ();

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<()> {
        on_start(held, &self.identity, |start, _| {
            start.ended_quiet_at.get_or_insert(now);
        })
    }
}

/// The run of a place whose kind lands nothing reached its kind's end, its
/// agent ended, and is done with no caller's word. A place whose kind lands
/// is submitted instead. It answers whether this ended it
/// (a-places-work-is-over-only-when-its-own-branch-landed-or-its-caller-dropped-it-or-declared-it-done).
#[derive(Clone, Debug)]
pub(crate) struct RunOver {
    /// The head of the branch that flume keeps of the place.
    pub head: Option<Revision>,
}

/// The words of the end of a place that is over by itself at its kind's end.
pub(crate) const RUN_OVER: &str = "its run reached its kind's end, and its kind lands nothing";

/// How the words of the end of such a place begin where a command's run that
/// failed took it there: the failure's own words follow, and no word before
/// them says that the run is done.
pub(crate) const RUN_FAILED: &str = "its run failed: ";

/// The words of the end of `held` at its kind's end: the failure of the run
/// that a top region of its statechart ran last, where one failed and its
/// kind took `failed` to its end, else [`RUN_OVER`].
fn words_at_the_end(held: &HeldState) -> String {
    let failed = last_sessions(held)
        .into_iter()
        .map(|index| &held.stages[index])
        .find(|stage| stage.state == StageState::Failed);
    let Some(stage) = failed else {
        return RUN_OVER.into();
    };
    let words = stage.end.as_ref().and_then(|end| end.words.as_deref());
    let line = words
        .and_then(|words| words.lines().find(|line| !line.trim().is_empty()))
        .map_or_else(
            || format!("{} failed", stage.name),
            |line| line.trim().into(),
        );
    format!("{RUN_FAILED}{line}")
}

/// Whether `held` is over at its kind's end by a run that failed, as the
/// words of its end say.
pub(crate) fn over_failed(held: &HeldState) -> bool {
    held.ends.iter().any(|end| {
        matches!(&end.of, EndOf::Over { over: Over::Done, words: Some(words), .. }
            if words.starts_with(RUN_FAILED))
    })
}

/// Makes the work of `held` over by itself, at `now`, with `head`, that of
/// the branch that flume keeps of it.
pub(crate) fn end_run(held: &mut HeldState, head: Option<Revision>, now: Seconds) {
    let words = words_at_the_end(held);
    held.ends.push(EndHeld {
        of: EndOf::Over {
            over: Over::Done,
            words: Some(words),
            head,
        },
        read_at: now,
        delivery_recorded: false,
        answer: None,
        claim: None,
    });
    held.phase = Phase::Over {
        over: Over::Done,
        kept: None,
    };
}

/// Whether `held` is a live place whose kind lands nothing and stands at its
/// kind's end, with no word of a person owed there: a final state in each top
/// region of a statechart kind with no decision standing, or the last stage of
/// a simple kind delivered or finished. A manual last stage owes the caller's
/// word, unless its caller finished it
/// (a-stages-end-takes-the-policy-auto-or-manual).
pub(crate) fn at_its_end(held: &HeldState) -> bool {
    if held.phase != Phase::Live || held.place.kind.lands {
        return false;
    }
    if let Some(chart) = &held.chart {
        return chart.over && chart.decisions.is_empty() && !manual_at_the_end(held);
    }
    held.current
        .filter(|current| crate::elaborations::next_stage(held, *current).is_none())
        .is_some_and(|last| match held.stages[last].state {
            StageState::Delivered | StageState::Finished => !owes_word(held, last),
            _ => false,
        })
}

/// Whether the place owes its caller's word before it goes on from the stage
/// at `index`, once that ended: one that its caller finished has it
/// (a-stages-end-takes-the-policy-auto-or-manual).
pub(super) fn owes_word(held: &HeldState, index: usize) -> bool {
    held.declared(index).waits_for_word() && held.stages[index].state != StageState::Finished
}

/// Whether the stage that a top region of the statechart of `held` ran last
/// still owes its caller's word.
pub(crate) fn manual_at_the_end(held: &HeldState) -> bool {
    last_sessions(held)
        .into_iter()
        .any(|index| owes_word(held, index))
}

/// The session that each top region of the statechart of `held` ran last, by
/// its index among the stages; none for a simple kind.
fn last_sessions(held: &HeldState) -> Vec<usize> {
    let mut last: BTreeMap<&str, usize> = BTreeMap::new();
    for (index, stage) in held.stages.iter().enumerate() {
        if let Some(session) = &stage.session {
            let region = session.stage.split('.').next().unwrap_or_default();
            last.insert(region, index);
        }
    }
    last.into_values().collect()
}

/// Whether the work of `held` is over by itself now: it stands at its kind's
/// end ([`at_its_end`]), no agent of it runs, and an agent has each of its
/// amendments.
pub(crate) fn run_over(held: &HeldState) -> bool {
    at_its_end(held) && held.live_start().is_none() && !crate::amendments::holds_the_end(held)
}

/// The stage whose word the live place `held` owes before it is submitted: the
/// manual last stage of a kind that lands, delivered or at work, that its
/// caller did not finish. It is the last to run of a simple kind, or the one
/// that a top region of a statechart whose run is over ran last. None for any
/// other place
/// (a-stages-end-takes-the-policy-auto-or-manual).
pub(crate) fn owed_before_submission(held: &HeldState) -> Option<usize> {
    if held.phase != Phase::Live || !held.place.kind.lands {
        return None;
    }
    let last = match &held.chart {
        Some(chart) if chart.over => last_sessions(held),
        Some(_) => vec![],
        None => held
            .current
            .filter(|current| crate::elaborations::next_stage(held, *current).is_none())
            .into_iter()
            .collect(),
    };
    last.into_iter().find(|index| owes_word(held, *index))
}

/// The stage whose word the place `held` waits for now, delivered with nothing
/// due: [`owed_before_submission`], once that stage stands so.
pub(crate) fn waits_for_finish(held: &HeldState) -> Option<usize> {
    owed_before_submission(held).filter(|index| {
        held.stages[*index].state == StageState::Delivered
            && !held.submission.due
            && !held.submission.submitting
    })
}

/// Whether the statechart of `held` stands at the manual stage of the session at
/// `index`, which delivered, until its caller finishes it. A stage whose pass
/// ends its region passes first, and the place waits for its word at the run's
/// end ([`waits_for_finish`], [`at_its_end`])
/// (a-stages-end-takes-the-policy-auto-or-manual).
pub(crate) fn holds_for_word(held: &HeldState, index: usize) -> bool {
    let stage = &held.stages[index];
    let (Some(chart), Some(session)) = (&held.chart, &stage.session) else {
        return false;
    };
    held.phase == Phase::Live
        && !chart.over
        && stage.state == StageState::Delivered
        && owes_word(held, index)
        && !chart.last.contains(&session.stage)
        && crate::chart::works(held, index)
}

/// The stage whose finish the place `held` waits for now, before the stage
/// after it or before its submission.
pub(crate) fn waits_for_word(held: &HeldState) -> Option<usize> {
    (0..held.stages.len())
        .find(|index| holds_for_word(held, *index))
        .or_else(|| waits_for_finish(held))
}

/// Whether the run of `held` is over and waits for its caller's word of the
/// session at `index`, an agent's, which its caller can have run again in place
/// of that word.
pub(crate) fn waits_at_the_end(held: &HeldState, index: usize) -> bool {
    let stage = &held.stages[index];
    let over = held.chart.as_ref().is_some_and(|chart| chart.over);
    let agents = stage
        .session
        .as_ref()
        .is_some_and(|of| of.command.is_empty());
    over && agents
        && held.phase == Phase::Live
        && stage.state == StageState::Delivered
        && owes_word(held, index)
        && last_sessions(held).contains(&index)
        && !held.submission.due
        && !held.submission.submitting
}

/// Gives the word of the stage at `index` of `held`, which its caller finished.
/// It holds for the head that the stage's start stands at ([`stands_at`]). The
/// event of the finish is read back by the same function.
pub(crate) fn give_word(held: &mut HeldState, index: usize) {
    held.stages[index].state = StageState::Finished;
    if let Some(start) = held.stages[index].start.as_mut() {
        start.word_at = Some(start.last_head.clone()).filter(|head| !head.is_unread());
    }
}

/// The start of the stage at `index` stands at `head`, read at `now`; nothing
/// where that is known or `head` was not read.
pub(crate) fn stands_at(held: &mut HeldState, index: usize, head: Option<&Revision>, now: Seconds) {
    if let Some((start, head)) = held.stages[index].start.as_mut().zip(head) {
        if start.last_head != *head {
            start.last_head = head.clone();
            start.last_head_move = now;
        }
    }
}

/// The word of the manual stage at `index`, which its caller's finish ended,
/// holds for the head at that end. None of a stage that delivers claims, whose
/// word is the person's round.
pub(crate) fn ended_by_word(held: &mut HeldState, index: usize) {
    let declared = held.declared(index);
    let word = declared.waits_for_word() && !declared.proposes();
    let stage = &mut held.stages[index];
    if let Some(start) = stage.start.as_mut() {
        let at = stage.end.as_ref().and_then(|end| end.head.clone());
        start.word_at = at.filter(|_| word && stage.state == StageState::Finished);
    }
}

/// The branch stands at `head` since `now`, so the word that the manual stage
/// at `index` was finished with holds no more where it was given at another
/// commit: the stage waits for its caller's finish again, and nothing is due.
/// False where no word lapsed, as where the place went on from the stage
/// ([`goes_by_word_of`])
/// (a-stages-end-takes-the-policy-auto-or-manual).
pub(crate) fn word_lapses(
    held: &mut HeldState,
    index: usize,
    head: &Revision,
    now: Seconds,
) -> bool {
    if !goes_by_word_of(held, index) || word_of(held, index).is_none_or(|given| given == head) {
        return false;
    }
    let stage = &mut held.stages[index];
    stage.state = StageState::Delivered;
    stage.since = Some(now);
    let submission = &mut held.submission;
    submission.due = false;
    submission.cut_off = false;
    submission.unanswered = None;
    submission.waiting = None;
    true
}

/// Whether what the place `held` does next goes by the word of the stage at
/// `index`: the stage after it in a statechart that still works there, or the
/// submission. What a later stage commits asks nothing of an earlier word.
pub(crate) fn goes_by_word_of(held: &HeldState, index: usize) -> bool {
    let before_another = || {
        let (chart, session) = held
            .chart
            .as_ref()
            .zip(held.stages[index].session.as_ref())?;
        let goes_on = !chart.over && !chart.last.contains(&session.stage);
        Some(goes_on && crate::chart::works(held, index))
    };
    word_given(held).is_some_and(|(given, _)| given == index) || before_another() == Some(true)
}

/// The stage whose word the submission of `held` goes by, and the commit that
/// the word holds for: the last to run of a simple kind, or the one of a
/// statechart whose run is over that ended last. None where that one needed no
/// word, so that what a later stage commits asks for none again.
pub(crate) fn word_given(held: &HeldState) -> Option<(usize, &Revision)> {
    let last = match &held.chart {
        Some(chart) if chart.over => last_sessions(held)
            .into_iter()
            .max_by_key(|index| held.stages[*index].since),
        Some(_) => None,
        None => held
            .current
            .filter(|current| crate::elaborations::next_stage(held, *current).is_none()),
    }?;
    word_of(held, last).map(|given| (last, given))
}

/// The stage whose word the live place `held` owes again before it is
/// submitted, since a commit came after the one that it was given at, and that
/// one. None once another is given.
pub(crate) fn word_lapsed(held: &HeldState) -> Option<(usize, &Revision)> {
    let index = owed_before_submission(held)?;
    let stage = &held.stages[index];
    let start = stage.start.as_ref()?;
    let given = start.word_at.as_ref()?;
    (stage.state == StageState::Delivered && *given != start.last_head).then_some((index, given))
}

/// The commit that the last word before the submission of `held` was given at,
/// whether that word stands or a later commit passed it.
pub(crate) fn last_word(held: &HeldState) -> Option<&Revision> {
    let word = word_given(held).or_else(|| word_lapsed(held));
    word.map(|(_, given)| given)
}

/// The commit of the place's own submission where the word that it was sent on
/// lapsed and it holds another commit, and the one of that word.
pub(crate) fn sent_past_word(held: &HeldState) -> Option<(&Revision, &Revision)> {
    let (_, given) = word_lapsed(held)?;
    let sent = held.submission.sent.as_ref()?;
    (held.submission.id.is_some() && sent != given).then_some((sent, given))
}

/// What became of the place's submission of a commit that its caller's word
/// does not hold for, as the wait for another word says it, and what that word
/// does then; none where the merge queue has none such.
fn past_word_words(held: &HeldState) -> Option<(String, bool)> {
    let (sent, _) = sent_past_word(held)?;
    let ours = &held.submission;
    let id = ours.id.as_deref().unwrap_or_default();
    let came = match &ours.verdict {
        None => "is in the merge queue still, and can land until it is withdrawn there".into(),
        Some(Verdict::Landed { commit, .. }) => {
            format!("landed as {commit} with no word for it, which ended nothing here")
        }
        Some(Verdict::Withdrawn) => "was taken out of the merge queue by flume".into(),
        Some(Verdict::Failed { .. } | Verdict::Conflict { .. }) => "failed there".into(),
        Some(Verdict::Refused { .. }) => return None,
    };
    let landed = matches!(ours.verdict, Some(Verdict::Landed { .. }));
    Some((format!(" Submission #{id}, of {sent}, {came}."), landed))
}

/// What the notice of the place's submission says where flume had it withdrawn
/// for its caller's word: that flume took it out, its commit and the one of the
/// word, why, and the command that submits it. None for any other end.
pub(crate) fn taken_out_words(held: &HeldState) -> Option<String> {
    let (index, _) = word_lapsed(held)?;
    let (sent, given) = sent_past_word(held)?;
    let ours = &held.submission;
    let id = ours
        .id
        .as_ref()
        .filter(|_| ours.verdict == Some(Verdict::Withdrawn))?;
    Some(format!(
        "flume took submission #{id} out of the merge queue: it was of {sent}, and {} was finished at {given}. A commit came after your word, and flume submits none that you have not finished. Look at what came since, then submit it: flume finish {}",
        held.stages[index].name,
        held.place.short()
    ))
}

/// The commit that the word of the finished stage at `index` holds for.
pub(crate) fn word_of(held: &HeldState, index: usize) -> Option<&Revision> {
    let stage = &held.stages[index];
    let start = stage.start.as_ref()?;
    start
        .word_at
        .as_ref()
        .filter(|_| stage.state == StageState::Finished)
}

/// The branch was read at `head`, past the commit that the word of the stage at
/// `index` holds for. It answers whether the word lapsed now.
#[derive(Clone, Debug)]
pub(crate) struct WordPassed {
    pub index: usize,
    pub head: Revision,
}

impl Decides for WordPassed {
    type Told = bool;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<bool> {
        if held.phase != Phase::Live || !word_lapses(held, self.index, &self.head, now) {
            return Step::Keep(false);
        }
        stands_at(held, self.index, Some(&self.head), now);
        Step::Write(true)
    }
}

/// The caller finishes the manual stage named `stage`, whose deliverable
/// stands. A statechart's with another stage after it passes, and the run goes
/// on. After the last one of a kind that lands, the place is submitted, at
/// `head`, the one that its branch has then and that the word alone holds for;
/// a statechart with another such stage waits for that one's word first. It
/// answers false where the place waits for no such word
/// (a-stages-end-takes-the-policy-auto-or-manual).
#[derive(Clone, Debug)]
pub(crate) struct WordGiven {
    pub stage: String,
    pub by: Option<String>,
    pub forced: bool,
    /// The head of the place's branch, none where the branch is gone.
    pub head: Option<Revision>,
}

impl Decides for WordGiven {
    type Told = bool;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<bool> {
        let waits = waits_for_word(held);
        let Some(index) = waits.filter(|index| held.stages[*index].name == self.stage) else {
            return Step::Keep(false);
        };
        held.asks.push(CallerAsk::Finish {
            stage: Some(index),
            words: None,
            by: self.by.clone(),
            forced: self.forced,
            close: None,
            head: self.head.clone(),
        });
        let at_the_end = waits_for_finish(held).is_some();
        stands_at(held, index, self.head.as_ref(), now);
        give_word(held, index);
        if at_the_end && owed_before_submission(held).is_none() {
            submission_due(held);
        }
        Step::Write(true)
    }
}

/// Has the place `held` submitted by its next settle.
pub(crate) fn submission_due(held: &mut HeldState) {
    let submission = &mut held.submission;
    submission.due = true;
    submission.cut_off = false;
    submission.unanswered = None;
    submission.waiting = None;
    submission.landing_refused = false;
}

/// The words of the wait for the word of the stage at `index` of `held`, with
/// the command that gives it.
pub(crate) fn finish_words(held: &HeldState, index: usize) -> String {
    let (before, does) = match holds_for_word(held, index) {
        true => ("the place goes on", "has it go on"),
        false => ("anything is submitted", "submits it"),
    };
    let (stage, place) = (&held.stages[index], held.place.short());
    let passed = stage.start.as_ref().and_then(|start| {
        let given = start.word_at.as_ref()?;
        (*given != start.last_head).then_some((given, &start.last_head))
    });
    match passed {
        Some((given, head)) => {
            let (came, landed) = past_word_words(held).unwrap_or_default();
            let does = match landed {
                true => "ends the place where nothing more is left, and else submits it",
                false => does,
            };
            format!(
                "a commit came after your word: {} was finished at {given}, and the branch {} stands at {head}.{came} Look at what came since, and give the word again before {before}: flume finish {place} {does}",
                stage.name, held.place.branch
            )
        }
        None => format!(
            "{} delivered, and its kind has its caller look at it before {before}: flume finish {place} {does}",
            stage.name
        ),
    }
}

impl Decides for RunOver {
    type Told = bool;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<bool> {
        if !run_over(held) {
            return Step::Keep(false);
        }
        end_run(held, self.head.clone(), now);
        Step::Write(true)
    }
}

/// The holds of the place to end now: those of each start whose record holds
/// its agent's exit, or that its stage's next start replaced
/// (every-process-of-a-stages-agent-ends-with-the-agent).
#[derive(Clone, Debug)]
pub(crate) struct HoldsDue {
    /// Whether a place that is not live is left as it is.
    pub live_only: bool,
    /// The holds whose end was asked already.
    pub asked: BTreeSet<Identity>,
}

impl Decides for HoldsDue {
    type Told = Vec<(Identity, Secret)>;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<Self::Told> {
        // A tidied place's tidy ended every hold of it.
        if matches!(held.phase, Phase::Tidied { .. })
            || (self.live_only && held.phase != Phase::Live)
        {
            return Step::Keep(vec![]);
        }
        let live: Vec<Identity> = held
            .live_starts()
            .map(|(_, start)| start.identity.clone())
            .collect();
        let due = held
            .start_holds
            .iter()
            .filter(|hold| {
                hold.ended_at.is_none()
                    && !live.contains(&hold.identity)
                    && !self.asked.contains(&hold.identity)
            })
            .map(|hold| (hold.identity.clone(), hold.secret.clone()))
            .collect();
        Step::Keep(due)
    }
}

/// The host answered the end of each of these holds. One that left a
/// process is named once among the place's failures
/// (every-process-of-a-stages-agent-ends-with-the-agent).
#[derive(Clone, Debug)]
pub(crate) struct HoldsEnded {
    pub answered: Vec<(Identity, HoldEnded)>,
}

impl Decides for HoldsEnded {
    type Told = ();

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<()> {
        for (identity, ended) in &self.answered {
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
                    let failure = crate::holds::left_words(identity, words);
                    if held.failures.last() != Some(&failure) {
                        held.failures.push(failure);
                    }
                }
            }
        }
        Step::Write(())
    }
}

/// The start under `identity` of the stage at `index`, which the place is
/// at, as a decision takes it: none where the place moved on.
fn current_start<'a>(
    held: &'a mut HeldState,
    index: usize,
    identity: &Identity,
) -> Option<&'a mut StartHeld> {
    if held.phase != Phase::Live || !is_at(held, index) {
        return None;
    }
    held.stages[index]
        .start
        .as_mut()
        .filter(|start| &start.identity == identity)
}

/// A turn of the place's agent ended: a running conversation that flume
/// hibernates has its quiet started again.
#[derive(Clone, Debug)]
pub(crate) struct TurnEnded;

impl Decides for TurnEnded {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        let Some(index) = held.current else {
            return Step::Keep(());
        };
        if !(talks(held, index) && sleeps(held, index)) {
            return Step::Keep(());
        }
        match held.stages[index].start.as_mut() {
            Some(start) if !start.exited() && start.first_quiet.is_some() => {
                start.first_quiet = None;
                Step::Write(())
            }
            _ => Step::Keep(()),
        }
    }
}

/// The hibernation of the live start under `identity`, of the current stage
/// at `index`, is claimed for `why`, before its agent is closed. It answers
/// false where another claimed it or the place moved on
/// (a-stage-that-hibernates-ends-its-agent-and-keeps-its-session-for-a-resume).
#[derive(Clone, Debug)]
pub(crate) struct HibernationClaimed {
    pub index: usize,
    pub identity: Identity,
    pub why: HibernatedBy,
}

impl Decides for HibernationClaimed {
    type Told = bool;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<bool> {
        let Some(start) = current_start(held, self.index, &self.identity) else {
            return Step::Keep(false);
        };
        if start.exited() || start.hibernated.is_some() {
            return Step::Keep(false);
        }
        start.hibernated = Some(HibernationHeld {
            since: now,
            why: self.why,
            account: start.account.as_ref().map(|account| account.name.clone()),
        });
        let stage = &mut held.stages[self.index];
        if stage.state == StageState::EndedShort {
            if let Some(end) = stage.end.as_mut().filter(|end| end.closed.is_none()) {
                end.closed = Some(SessionClosed {
                    at: now,
                    by: ClosedBy::Hibernated,
                    ended_at: None,
                    left_in_pane: false,
                });
            }
        }
        Step::Write(true)
    }
}

/// The agent under `identity` refused its end, as `failure` says, so the
/// claim of its hibernation is let go of. The same failure again, right after
/// itself, is not repeated.
#[derive(Clone, Debug)]
pub(crate) struct HibernationLetGo {
    pub index: usize,
    pub identity: Identity,
    pub failure: String,
}

impl Decides for HibernationLetGo {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        match current_start(held, self.index, &self.identity) {
            Some(start) if !start.exited() => start.hibernated = None,
            _ => return Step::Keep(()),
        }
        if let Some(end) = held.stages[self.index].end.as_mut() {
            if end
                .closed
                .is_some_and(|closed| closed.by == ClosedBy::Hibernated)
            {
                end.closed = None;
            }
        }
        if held.failures.last() != Some(&self.failure) {
            held.failures.push(self.failure.clone());
        }
        Step::Write(())
    }
}

/// The exit of the agent under `identity`, whose hibernation is claimed, was
/// observed: its stage hibernates, or, ended short, its close is over. One
/// ended short that waits on the person's round hibernates too. It answers
/// whether this recorded it.
#[derive(Clone, Debug)]
pub(crate) struct HibernationEnded {
    pub index: usize,
    pub identity: Identity,
    pub observation: Observation,
}

impl Decides for HibernationEnded {
    type Told = bool;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<bool> {
        if !hibernation_ending(&held.stages[self.index]) {
            return Step::Keep(false);
        }
        let Some(start) = current_start(held, self.index, &self.identity) else {
            return Step::Keep(false);
        };
        if start.hibernated.is_none() {
            return Step::Keep(false);
        }
        if !start.exited() {
            start.observed = Some(Observed {
                observation: self.observation.clone(),
                at: now,
            });
        }
        start.first_quiet = None;
        start.past_limit = false;
        start.handing = None;
        let by_round = start
            .hibernated
            .as_ref()
            .is_some_and(|hibernated| hibernated.why == HibernatedBy::Round);
        let stage = &mut held.stages[self.index];
        if stage.state == StageState::EndedShort && !by_round {
            if let Some(closed) = stage.end.as_mut().and_then(|end| end.closed.as_mut()) {
                closed.ended_at.get_or_insert(now);
            }
        } else {
            stage.state = StageState::Hibernating;
            stage.end = None;
        }
        Step::Write(true)
    }
}

/// The stage at `index`, which proposes, waits on the person's round in
/// place of its end, or of the state it stood still in, and its agent under
/// `identity` hibernates. Where `observation` reads that agent exited, the
/// stage hibernates at once. One ended short whose agent is kept open has it
/// let go of first. It answers whether this recorded it
/// (a-stage-that-proposes-waits-on-the-persons-round-in-boom,
/// a-stage-that-hibernates-ends-its-agent-and-keeps-its-session-for-a-resume).
#[derive(Clone, Debug)]
pub(crate) struct RoundWaited {
    pub index: usize,
    pub identity: Identity,
    pub observation: Observation,
    /// When the start that proposed began, or its last resume did;
    /// [`crate::round::CUT_OFF`] where its agent was lost before it came to
    /// the stage's end.
    pub began: Seconds,
}

impl Decides for RoundWaited {
    type Told = bool;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<bool> {
        let live = !self.observation.exited();
        let ended_short = held
            .stages
            .get(self.index)
            .is_some_and(|stage| stage.state == StageState::EndedShort);
        let Some(start) = current_start(held, self.index, &self.identity) else {
            return Step::Keep(false);
        };
        // One that found no round of its own ended short, and keeps that it
        // hibernated by its round.
        let by_round = start
            .hibernated
            .as_ref()
            .is_some_and(|hibernated| hibernated.why == HibernatedBy::Round);
        let waits = by_round && !ended_short;
        if (live && start.exited()) || waits || (live && start.hibernated.is_some()) {
            return Step::Keep(false);
        }
        if !live && !start.exited() {
            start.observed = Some(Observed {
                observation: self.observation.clone(),
                at: now,
            });
        }
        if !by_round {
            start.hibernated = Some(HibernationHeld {
                since: now,
                why: HibernatedBy::Round,
                account: start.account.as_ref().map(|account| account.name.clone()),
            });
        }
        if !live {
            start.first_quiet = None;
            start.past_limit = false;
            start.handing = None;
        }
        let stage = &mut held.stages[self.index];
        // A wait of the same start that no end closed goes on.
        let goes_on = |round: &RoundHeld| round.began == self.began;
        if !stage.round.as_ref().is_some_and(goes_on) {
            let taken = stage.round.as_ref().and_then(|round| round.taken);
            stage.round = Some(RoundHeld {
                began: self.began,
                since: now,
                taken,
                ..RoundHeld::default()
            });
        } else if let Some(round) = stage.round.as_mut() {
            round.ended = None;
        }
        if !live {
            stage.state = StageState::Hibernating;
            stage.end = None;
        } else if let Some(end) = stage.end.as_mut().filter(|_| ended_short) {
            end.closed.get_or_insert(SessionClosed {
                at: now,
                by: ClosedBy::Hibernated,
                ended_at: None,
                left_in_pane: false,
            });
        }
        Step::Write(true)
    }
}

/// The move that a live place waits on its caller for, recorded stalled once
/// its bound has passed
/// (a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes).
/// It answers true, and nothing is written, where the stall needs its
/// answerer and none was read.
#[derive(Clone, Debug)]
pub(crate) struct StallRead {
    /// How many live places stand on a base place's branch.
    pub on_branch: Option<usize>,
    /// Whom the stall reaches behind the place's stream, once read, none
    /// where no role stands there
    /// (the-answerer-behind-a-stream-gets-each-stall-of-its-places).
    pub answerer: Option<Option<String>>,
}

impl Decides for StallRead {
    type Told = bool;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<bool> {
        if held.phase != Phase::Live {
            return Step::Keep(false);
        }
        let unread = Cell::new(false);
        read_stall(held, now, self.on_branch, &|_| {
            unread.set(self.answerer.is_none());
            self.answerer.clone().flatten()
        });
        if unread.get() {
            Step::Keep(true)
        } else {
            Step::Write(false)
        }
    }
}

/// The place's terminal shows the clues that `key` names.
#[derive(Clone, Debug)]
pub(crate) struct CluesShown {
    pub key: String,
}

impl Decides for CluesShown {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        held.shown = Some(self.key.clone());
        Step::Write(())
    }
}
