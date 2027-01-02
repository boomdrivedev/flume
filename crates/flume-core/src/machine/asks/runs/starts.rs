//! A place's making, and the starts of its stages: their claims, what their
//! opens came to, their prompts, and the stages that start afresh or resume.

use super::ends::owes_word;
use super::on_start;
use crate::chart::is_at;
use crate::context::ContextUnread;
use crate::joined::known;
use crate::live::LiveRead;
use crate::machine::decide::{Decides, Step};
use crate::machine::words::{clean, Known};
use crate::parted::Parted;
use crate::question_moves::{take_move, MemberMove};
use crate::start::{end_wait, holding, Start, Starts};
use flume_seams::*;
use std::collections::BTreeMap;

/// The making of a place whose maker is gone goes on, by the command `by`.
/// It answers whether the place is still being made. No event says who
/// makes a place, so another process reads the maker as gone.
#[derive(Clone, Debug)]
pub(crate) struct MakingClaimed {
    pub by: String,
}

impl Decides for MakingClaimed {
    type Told = bool;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<bool> {
        let Phase::Making { by } = &mut held.phase else {
            return Step::Keep(false);
        };
        by.clone_from(&self.by);
        Step::Write(true)
    }
}

/// The readiness of a statechart place was read: the place is live, and its
/// first stage starts at its first tick
/// (flume-runs-a-statechart-kind-on-the-familys-engine-and-decides-no-transition).
#[derive(Clone, Debug)]
pub(crate) struct ReadyAndLive {
    pub readiness: Readiness,
}

impl Decides for ReadyAndLive {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        held.readiness = self.readiness.clone();
        held.asks.push(CallerAsk::Ended(PlaceAct::Setup));
        held.phase = Phase::Live;
        Step::Write(())
    }
}

/// The readiness of a place that its launch makes was read.
#[derive(Clone, Debug)]
pub(crate) struct PlaceReadied {
    pub readiness: Readiness,
    /// Whether its first stage waits on it: it failed, and the kind starts
    /// no stage in an unready place.
    pub waits: bool,
}

impl Decides for PlaceReadied {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        held.readiness = self.readiness.clone();
        held.asks.push(CallerAsk::Ended(PlaceAct::Setup));
        if self.waits {
            held.stages[0].state = StageState::WaitingOnReadiness;
        }
        Step::Write(())
    }
}

/// The launch made the place whole.
#[derive(Clone, Debug)]
pub(crate) struct PlaceLive;

impl Decides for PlaceLive {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        held.phase = Phase::Live;
        Step::Write(())
    }
}

/// What the state holds that a start's prompt is filled from. A prompt read
/// from another state than the one decided is read again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PromptOf {
    pub place: PlaceRecord,
    priority: i64,
    readiness: Readiness,
    session: Option<ChartSession>,
    sent_back: Option<String>,
    /// How many amendments the place keeps, which end the prompt.
    amendments: usize,
    /// The stage's last start, which its next one is numbered after.
    last: Option<Identity>,
}

impl PromptOf {
    pub fn of(held: &HeldState, index: usize) -> PromptOf {
        let stage = &held.stages[index];
        PromptOf {
            place: held.place.clone(),
            priority: held.priority,
            readiness: held.readiness.clone(),
            session: stage.session.clone(),
            sent_back: stage.sent_back.clone(),
            amendments: held.amendments.len(),
            last: stage.start.as_ref().map(|start| start.identity.clone()),
        }
    }
}

/// The prompt that a start is sent, as flume read it for one state.
#[derive(Clone, Debug)]
pub(crate) struct PromptRead {
    pub of: PromptOf,
    /// The start's identity.
    pub identity: Identity,
    /// The branch's head.
    pub head: Revision,
    /// The task group that a repetition is given.
    pub group: Option<GroupHeld>,
    /// The start's standing prompt; none where no part of it is there.
    pub standing: Option<String>,
    /// The parts of the standing prompt that the agent's program takes apart
    /// from its prompt; none where the prompt begins with it.
    pub standing_parts: Vec<PartHeld>,
    /// The prompt's text and the words that the start keeps as its own, or
    /// the part that nothing fills
    /// (a-prompt-is-filled-whole-and-never-sent-with-a-blank).
    pub filled: Result<(Parted, Option<String>), PromptPart>,
    /// The amendments that the text ends with, by their ids.
    pub amendments: Vec<String>,
    /// Whether the host's room, as read under its lock, has a stage due to
    /// start wait.
    pub waits: bool,
}

/// What an agent opens with, as flume read it for its start.
#[derive(Clone, Debug)]
pub(crate) struct AgentOpening {
    pub secret: Secret,
    pub hold: StartHold,
    /// The command of flume's that opens it.
    pub by: String,
    pub program: String,
    pub settings: Settings,
    /// Where each setting came from, by names only: the values reach the
    /// agent's command and nothing keeps them.
    pub from: BTreeMap<String, Given>,
    pub own: Option<OwnHeld>,
    pub account: Option<AccountHeld>,
    /// The stage's move from the account that its last start ran under.
    pub moved: Option<AccountMove>,
    pub start_record: StartRecord,
    /// What its session is started with, as its profile found it.
    pub holds: Option<Held>,
    pub may_name: Vec<String>,
    pub conversation: Option<Conversation>,
    pub session: Option<SessionHeld>,
    pub label: Option<LabelHeld>,
    pub terminal: ProfileHeld,
}

/// A stage's start is claimed, under the lock of the host's room. The claim
/// refuses the start, leaves its stage waiting for room, or writes it as
/// live
/// (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one,
/// how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it).
///
/// Its prompt and what its agent opens with are read only once the state
/// allows the start, so the claim is asked first with neither, and says
/// which it wants read ([`Claimed`]).
#[derive(Clone, Debug)]
pub(crate) struct StageClaimed {
    pub index: usize,
    /// The order that a stage due to start takes where it comes to wait;
    /// none for a stage that the queue admits from waiting for room.
    pub order: Option<u64>,
    /// What holds the start from opening: a process that runs its
    /// conversation, or an agent that the terminal brought back.
    pub session: Option<LiveRead>,
    /// The start's own words.
    pub words: Option<String>,
    /// The start whose conversation it would carry.
    pub after: Option<CarryFrom>,
    /// Why its settings, its account or its terminal refuse it.
    pub refused: Option<String>,
    /// Whether no account of its pool is usable now.
    pub no_account: bool,
    /// The hibernated start that it resumes, and who resumed it.
    pub resumes: Option<StartHeld>,
    pub resumed_by: ResumedBy,
    /// How many lines `made.jsonl` holds, and Boom's last log entry for a
    /// stage that proposes
    /// (a-deliverable-counts-only-when-made-since-its-stages-last-ask).
    pub made_from: usize,
    pub boom: Option<BoomEntry>,
    /// Whether a command gives part of the start's context, and its session
    /// does not hold it from its own start.
    pub wants_context: bool,
    /// Whether that context was read for this start, or why not; none where
    /// no read was made yet.
    pub context: Option<Result<(), ContextUnread>>,
    pub prompt: Option<PromptRead>,
    pub opening: Option<AgentOpening>,
}

/// What the claim of a start came to.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Claimed {
    /// Nothing is written: the claim wants the prompt read for the state as
    /// it stands now.
    ReadPrompt,
    /// Nothing is written: nothing else refuses the start or has it wait,
    /// and the claim wants its stage's context read.
    ReadContext,
    /// Nothing is written: the claim wants what the start opens with read.
    ReadOpening,
    /// The start is not made, for this.
    Not(Start),
    /// The start is written as live.
    Live,
}

impl StageClaimed {
    /// The stage waits for room from now on, as a stage that takes `order`.
    fn wait(&self, stage: &mut StageHeld, order: u64) {
        stage.state = StageState::WaitingForRoom;
        stage.room = Some(RoomWait {
            order,
            words: self.words.clone(),
            carry: self.after.clone(),
            ..RoomWait::default()
        });
    }
}

impl Decides for StageClaimed {
    type Told = Claimed;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<Claimed> {
        let index = self.index;
        let waits = || Step::Write(Claimed::Not(Start::WaitingForRoom));
        // Nothing starts in a place whose work ended while its start was made
        // ready (a-drop-or-a-done-makes-the-work-over).
        let waited = held.stages[index].state == StageState::WaitingForRoom;
        let stands = matches!(held.phase, Phase::Making { .. } | Phase::Live);
        if !stands || self.order.is_none() && !(waited && held.phase == Phase::Live) {
            return Step::Keep(Claimed::Not(Start::NoPlace));
        }
        match (&self.session, self.order) {
            (Some(session), None) => {
                let room = held.stages[index]
                    .room
                    .get_or_insert_with(RoomWait::default);
                session.hold(room);
                return waits();
            }
            (Some(session), Some(order)) => {
                let stage = &mut held.stages[index];
                let left = stage.room.as_ref().and_then(|room| room.left.clone());
                self.wait(stage, order);
                if let Some(room) = stage.room.as_mut() {
                    room.left = left;
                    session.hold(room);
                }
                held.current = Some(index);
                return waits();
            }
            (None, _) => {
                // Read no longer running: the wait holds no process.
                if let Some(room) = held.stages[index].room.as_mut() {
                    LiveRead::default().hold(room);
                }
            }
        }
        // A simple kind's place has one run at a time, a run that waits
        // for room among them; a statechart kind's runs one per session,
        // never two of the same. A start beside it is refused, naming
        // the run that holds the place, and a wait for room that is not
        // that run ends, so no wait outlives the start it would make
        // (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
        // A statechart session beside an unanswered start of its stage
        // waits for its exit instead, as beside an over entry's agent.
        let chart = held.place.kind.is_statechart();
        let holder = holding(held, index);
        let beside = chart && holder.as_ref().is_some_and(|(holder, _)| *holder != index);
        if let Some((holder, words)) = holder.filter(|_| !beside) {
            if holder != index {
                end_wait(&mut held.stages[index]);
            }
            return Step::Write(Claimed::Not(Start::Holds(words)));
        }
        // A statechart session waits while the agent of a session whose
        // entry is over stands, read not quiet when it was to be ended
        // before the claim. Its count has not begun, so nothing that agent
        // commits counts as this session's
        // (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one,
        // a-deliverable-counts-only-when-made-since-its-stage-started).
        if beside
            || chart
                && held
                    .live_starts()
                    .any(|(at, _)| !crate::chart::works(held, at))
        {
            if let Some(order) = self.order {
                self.wait(&mut held.stages[index], order);
                held.current = Some(index);
            }
            return waits();
        }
        if let Some(reason) = &self.refused {
            return Step::Write(Claimed::Not(refuse_setting(held, index, reason)));
        }
        let Some(prompt) = self
            .prompt
            .as_ref()
            .filter(|prompt| prompt.of == PromptOf::of(held, index))
        else {
            return Step::Keep(Claimed::ReadPrompt);
        };
        let (text, started_with) = match &prompt.filled {
            Ok(filled) => filled.clone(),
            Err(part) => {
                let stage = &mut held.stages[index];
                stage.state = StageState::Refused;
                stage.refused_part = Some(part.name().into());
                stage.refused_setting = None;
                stage.room = None;
                held.current = Some(index);
                return Step::Write(Claimed::Not(Start::Refused(*part)));
            }
        };
        let (identity, head) = (&prompt.identity, &prompt.head);
        // No agent starts short of what a source of its context gives: the
        // stage waits, as one with no usable account does
        // (a-stage-that-plans-designs-or-judges-starts-with-every-rule-of-its-repository).
        let unread = self.context.as_ref().and_then(|read| read.as_ref().err());
        let unread = unread.map(ContextUnread::words);
        let short = self.no_account || unread.is_some();
        match self.order {
            None if short => {
                if let Some(room) = held.stages[index].room.as_mut() {
                    room.context = unread;
                }
                return waits();
            }
            Some(order) if short || prompt.waits => {
                let stage = &mut held.stages[index];
                self.wait(stage, order);
                if let Some(room) = stage.room.as_mut() {
                    room.context = unread;
                }
                if self.resumes.is_none() {
                    entered(
                        stage,
                        identity.start,
                        now,
                        (head, self.made_from, self.boom.as_ref()),
                    );
                }
                held.current = Some(index);
                return waits();
            }
            _ => {}
        }
        if self.wants_context && self.context.is_none() {
            return Step::Keep(Claimed::ReadContext);
        }
        let Some(opening) = &self.opening else {
            return Step::Keep(Claimed::ReadOpening);
        };
        if let Some(moved) = &opening.moved {
            held.moves.push(AccountMove {
                at: now,
                ..moved.clone()
            });
        }
        // A resume takes over its start's number, its head and lines,
        // its group, its answers and the ask of the newest it took, and
        // appends itself to its resumes; every other start begins with
        // no ask (a-deliverable-counts-only-when-made-since-its-stages-last-ask).
        let (n, start_head, made_from, answered, group, resumed) = match &self.resumes {
            Some(from) => {
                let mut resumed = from.resumes.clone();
                // A bare resume's words are flume's own, and none are
                // kept of it, so no fresh start after it repeats them.
                resumed.push(ResumeHeld {
                    at: now,
                    by: self.resumed_by,
                    identity: identity.clone(),
                    words: self
                        .words
                        .clone()
                        .filter(|_| self.resumed_by != ResumedBy::Caller)
                        .filter(|words| !crate::hibernate::wakes_asking(words)),
                    conversation: opening.conversation.clone().unwrap_or(Conversation {
                        from: from.n,
                        cause: CarryCause::Hibernated,
                        carried: true,
                        why: None,
                    }),
                });
                (
                    from.n,
                    from.start_head.clone(),
                    from.made_from,
                    from.answered,
                    from.group.clone(),
                    resumed,
                )
            }
            None => (
                identity.start,
                head.clone(),
                self.made_from,
                0,
                prompt.group.clone(),
                vec![],
            ),
        };
        let carries = match &self.resumes {
            Some(from) => crate::amendments::resumed(from, opening.conversation.as_ref()),
            None => crate::amendments::carried(
                held.stages[index].start.as_ref(),
                opening.conversation.as_ref(),
            ),
        };
        let stage = &mut held.stages[index];
        // A resume goes on with its start, so its deliverable counts
        // from where that start's counted
        // (a-deliverable-counts-only-when-made-since-its-stage-started).
        let counts = match &self.resumes {
            Some(from) => Some(from.counted()),
            None => carried_count(
                stage,
                group.as_ref(),
                Counted {
                    start: identity.start,
                    at: now,
                    head: head.clone(),
                    made_from,
                    boom: self.boom.clone(),
                },
            ),
        };
        let start = StartHeld {
            command: false,
            n,
            started_at: now,
            start_head,
            made_from,
            words: started_with,
            identity: identity.clone(),
            secret: opening.secret.clone(),
            program: opening.program.clone(),
            settings: opening.settings.clone(),
            from: opening.from.clone(),
            account: opening.account.clone(),
            start_record: opening.start_record.clone(),
            holds: opening.holds.clone(),
            standing: Some(StandingHeld {
                text: prompt.standing.clone(),
            }),
            parts: [
                prompt.standing_parts.clone(),
                text.parts_of(PromptKind::Prompt),
            ]
            .concat(),
            record: None,
            prompt: Prompt {
                text: text.text,
                ..Prompt::default()
            },
            begun_at: None,
            inbox: None,
            first_quiet: None,
            last_head: head.clone(),
            last_head_move: now,
            past_limit: false,
            printed: None,
            group,
            may_name: opening.may_name.clone(),
            opening: Some(opening.by.clone()),
            dialog: None,
            conversation: opening.conversation.clone(),
            session: opening.session.clone(),
            label: opening.label.clone(),
            terminal: Some(opening.terminal.clone()),
            stream: Some(held.place.stream.name.clone()),
            own: opening.own.clone(),
            answered,
            amendments: prompt.amendments.clone(),
            carries,
            hibernated: None,
            resumes: resumed,
            handing: None,
            counts,
            boom: match &self.resumes {
                Some(from) => from.boom.clone(),
                None => self.boom.clone(),
            },
            asked: self.resumes.as_ref().and_then(|from| from.asked.clone()),
            span: None,
            asking_since: None,
            waiting_read: None,
            unread_since: None,
            own_work_since: None,
            named: false,
            unanswered: None,
            observed: None,
            outlives_since: None,
            ended_quiet_at: None,
            stop_asked: false,
            word_at: None,
        };
        live(held, index, start, &opening.terminal, &opening.hold);
        Step::Write(Claimed::Live)
    }
}

/// What the state holds that a command stage's run is given. What it opens
/// with, read for another state than the one decided, is read again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RunOf {
    pub place: PlaceRecord,
    /// The command's words, one at least.
    pub words: Vec<String>,
    /// The place's id in flume's store
    /// (a-place-is-named-in-flumes-store-by-its-trace).
    pub place_id: String,
    /// The base's revision that the merge queue tested against, where the
    /// place's newest submission stands in conflict
    /// (a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound).
    /// The place's own address, none where it has none.
    pub address: Option<String>,
    pub conflict: Option<Revision>,
    /// The stage's last start, which its next one is numbered after.
    last: Option<Identity>,
}

impl RunOf {
    /// None where the stage at `index` declares no command, or where the
    /// place names no trace.
    pub fn of(held: &HeldState, index: usize) -> Option<RunOf> {
        Some(RunOf {
            place: held.place.clone(),
            words: command_words(held, index)?,
            place_id: crate::drive::store_id(held.trace.as_ref())?,
            address: crate::Engine::address_of(held),
            conflict: held.submission.conflict_revision().cloned(),
            last: held.stages[index]
                .start
                .as_ref()
                .map(|start| start.identity.clone()),
        })
    }
}

/// The words of the command that the stage at `index` runs, none for a
/// stage that runs none.
fn command_words(held: &HeldState, index: usize) -> Option<Vec<String>> {
    held.stages[index]
        .session
        .as_ref()
        .map(|session| session.command.clone())
        .filter(|words| !words.is_empty())
}

/// What a command's run opens with, as flume read it for one state.
#[derive(Clone, Debug)]
pub(crate) struct RunOpening {
    pub of: RunOf,
    pub identity: Identity,
    /// The branch's head.
    pub head: Revision,
    pub secret: Secret,
    pub hold: StartHold,
    /// The command of flume's that opens it.
    pub by: String,
    pub program: String,
    pub start_record: StartRecord,
    pub session: Option<SessionHeld>,
    pub terminal: ProfileHeld,
}

/// A command stage's run is claimed
/// (a-command-stage-runs-one-declared-command-in-place-of-an-agent). What it
/// opens with is read only once the state allows the run, so the claim is
/// asked first without it.
#[derive(Clone, Debug)]
pub(crate) struct RunClaimed {
    pub index: usize,
    /// Why its stream's terminal or its session refuses it.
    pub refused: Option<String>,
    /// How many lines `made.jsonl` holds.
    pub made_from: usize,
    pub opening: Option<RunOpening>,
}

impl Decides for RunClaimed {
    type Told = Claimed;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<Claimed> {
        let index = self.index;
        if held.phase != Phase::Live {
            return Step::Keep(Claimed::Not(Start::NoPlace));
        }
        if let Some((_, words)) = holding(held, index) {
            return Step::Keep(Claimed::Not(Start::Holds(words)));
        }
        if command_words(held, index).is_none() {
            return Step::Keep(Claimed::Not(Start::NoPlace));
        }
        if let Some(reason) = &self.refused {
            return Step::Write(Claimed::Not(refuse_setting(held, index, reason)));
        }
        let Some(of) = RunOf::of(held, index) else {
            return Step::Keep(Claimed::Not(Start::Unrecorded(format!(
                "the place {} names no trace; the run starts again at the next settle",
                held.place.id
            ))));
        };
        let Some(opening) = self.opening.as_ref().filter(|opening| opening.of == of) else {
            return Step::Keep(Claimed::ReadOpening);
        };
        let (identity, head) = (&opening.identity, &opening.head);
        let counts = carried_count(
            &mut held.stages[index],
            None,
            Counted {
                start: identity.start,
                at: now,
                head: head.clone(),
                made_from: self.made_from,
                boom: None,
            },
        );
        let start = StartHeld {
            command: true,
            n: identity.start,
            started_at: now,
            start_head: head.clone(),
            made_from: self.made_from,
            words: None,
            identity: identity.clone(),
            secret: opening.secret.clone(),
            program: opening.program.clone(),
            settings: Settings::default(),
            from: BTreeMap::new(),
            account: None,
            start_record: opening.start_record.clone(),
            holds: None,
            standing: None,
            parts: vec![],
            record: None,
            prompt: Prompt::default(),
            begun_at: None,
            inbox: None,
            first_quiet: None,
            last_head: head.clone(),
            last_head_move: now,
            past_limit: false,
            printed: None,
            group: None,
            may_name: vec![],
            opening: Some(opening.by.clone()),
            dialog: None,
            conversation: None,
            session: opening.session.clone(),
            label: None,
            terminal: Some(opening.terminal.clone()),
            stream: Some(held.place.stream.name.clone()),
            own: None,
            answered: 0,
            amendments: vec![],
            carries: vec![],
            hibernated: None,
            resumes: vec![],
            handing: None,
            counts,
            boom: None,
            asked: None,
            span: None,
            asking_since: None,
            waiting_read: None,
            unread_since: None,
            own_work_since: None,
            named: false,
            unanswered: None,
            observed: None,
            outlives_since: None,
            ended_quiet_at: None,
            stop_asked: false,
            word_at: None,
        };
        live(held, index, start, &opening.terminal, &opening.hold);
        Step::Write(Claimed::Live)
    }
}

/// The stage at `index` refused for `reason`, until a retry.
fn refuse_setting(held: &mut HeldState, index: usize, reason: &str) -> Start {
    let stage = &mut held.stages[index];
    stage.state = StageState::Refused;
    stage.refused_part = None;
    stage.refused_setting = Some(reason.to_string());
    stage.room = None;
    held.current = Some(index);
    Start::Unresolved(reason.to_string())
}

/// Writes `start` as the live start of the stage at `index`, in `terminal`,
/// with its `hold` recorded before the terminal opens it
/// (every-process-of-a-stages-agent-ends-with-the-agent).
fn live(
    held: &mut HeldState,
    index: usize,
    start: StartHeld,
    terminal: &ProfileHeld,
    hold: &StartHold,
) {
    let recorded = hold_held(held, &start, hold);
    let stage = &mut held.stages[index];
    stage.state = StageState::Starting;
    stage.starts = stage.starts.max(start.n);
    stage.refused_part = None;
    stage.refused_setting = None;
    stage.room = None;
    stage.end = None;
    // A resume goes on with its start, and so with the round that it waited
    // on. A fresh start holds none.
    if start.identity.resume == 0 {
        stage.round = None;
    }
    stage.start = Some(start);
    if !held
        .terminals
        .iter()
        .any(|opened| opened.profile == terminal.profile)
    {
        held.terminals.push(terminal.clone());
    }
    held.start_holds.push(recorded);
    held.current = Some(index);
}

/// The place's record of a start's hold, recorded in the write that
/// records the start, before its terminal opens it, and not ended, with
/// why the host made no scope where it says why
/// (every-process-of-a-stages-agent-ends-with-the-agent,
/// a-memory-kill-ends-only-the-work-it-kills-in). That why can name a path
/// of the computer, which no store takes in an event's words, so it is held
/// cleaned, as the event says it.
fn hold_held(held: &HeldState, start: &StartHeld, hold: &StartHold) -> HoldHeld {
    let known = known(held, &Known::default());
    HoldHeld {
        identity: start.identity.clone(),
        secret: start.secret.clone(),
        scope: hold.scope.clone(),
        unscoped: hold.unscoped.as_ref().map(|why| clean(why, &known).words),
        ended_at: None,
    }
}

/// Begins the count of `stage` at its entry where it holds none: a stage
/// that waits to make the start `start`, at `at`, the branch's head then
/// `head`, `made_from` lines of `made.jsonl` held then and, for a stage
/// that proposes, Boom's last log entry then, `boom`. So what is made in
/// the place while the stage waits for room counts as its own, and a
/// stage that started at once counts from that start, as
/// [`carried_count`] begins it
/// (a-deliverable-counts-only-when-made-since-its-stages-last-ask).
fn entered(
    stage: &mut StageHeld,
    start: u32,
    at: Seconds,
    (head, made_from, boom): (&Revision, usize, Option<&BoomEntry>),
) {
    if stage.counts.is_none() {
        stage.counts = Some(Counted {
            start,
            at,
            head: head.clone(),
            made_from,
            boom: boom.cloned(),
        });
    }
}

/// The count a start of `stage` carries, its own point `own` where it
/// begins one: a stage with no count, never started, delivered since or
/// sent back to by a fix round, begins its count at this start, which
/// carries none, unless it waited for room since, which began its count at
/// its entry; a repetition given a group
/// carries the count of the stage's last start where that start was given
/// the same group, by number and title, and counts from itself otherwise;
/// every other start, a repetition given no group among them, carries the
/// stage's count. Nothing asks why the stage starts.
fn carried_count(
    stage: &mut StageHeld,
    group: Option<&GroupHeld>,
    own: Counted,
) -> Option<Counted> {
    let Some(counts) = stage.counts.clone() else {
        stage.counts = Some(own);
        return None;
    };
    match group {
        Some(group) => stage
            .start
            .as_ref()
            .filter(|last| {
                last.group
                    .as_ref()
                    .is_some_and(|given| same_group(given, group))
            })
            .map(StartHeld::counted),
        None => Some(counts),
    }
}

/// Whether two repetitions were given the same group, by its number and
/// its title, as a group is read at the head.
fn same_group(one: &GroupHeld, other: &GroupHeld) -> bool {
    one.number == other.number && one.title == other.title
}

/// The stage to start after the current one ended, none where nothing
/// starts: the next, or the same again after a repetition with a task still
/// unticked (a-repeating-stage-works-one-task-group-at-a-time). Where the
/// ended stage is manual, the next waits on its caller's word instead
/// (a-stages-end-takes-the-policy-auto-or-manual,
/// a-delivered-stage-ends-once-its-agent-is-quiet-and-the-next-stage-follows).
#[derive(Clone, Debug)]
pub(crate) struct NextStage;

impl Decides for NextStage {
    type Told = Option<usize>;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<Option<usize>> {
        let Some(index) = held.current else {
            return Step::Keep(None);
        };
        let ended = &held.stages[index];
        let ends = matches!(
            ended.state,
            StageState::Delivered | StageState::Finished | StageState::Repeating
        );
        if !ends || ended.start.as_ref().is_some_and(|start| !start.exited()) {
            return Step::Keep(None);
        }
        if ended.state == StageState::Repeating {
            return Step::Keep(Some(index));
        }
        let next = crate::elaborations::next_stage(held, index);
        let Some(next) = next.filter(|next| held.stages[*next].state == StageState::NotReached)
        else {
            return Step::Keep(None);
        };
        if owes_word(held, index) {
            held.stages[next].state = StageState::WaitingOnCaller;
            return Step::Write(None);
        }
        Step::Keep(Some(next))
    }
}

/// The command that was to open the start under `identity` opens it no more.
#[derive(Clone, Debug)]
pub(crate) struct OpeningEnded {
    pub identity: Identity,
}

impl Decides for OpeningEnded {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        on_start(held, &self.identity, |start, _| start.opening = None)
    }
}

/// The terminal answered the open of the agent under `identity`. It names
/// the agent where it opened it or holds it at its program's question; from
/// then on its watch says whether it lives
/// (one-observation-says-whether-a-starts-agent-lives).
#[derive(Clone, Debug)]
pub(crate) struct AgentOpened {
    pub identity: Identity,
    pub opened: Opened,
    /// How its command passed its program's own settings.
    pub passed: Option<String>,
}

impl Decides for AgentOpened {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        on_start(held, &self.identity, |start, _| {
            start.opening = None;
            start.named = matches!(self.opened, Opened::Opened { .. } | Opened::Held { .. });
            if let Some(own) = start.own.as_mut() {
                own.passed.clone_from(&self.passed);
            }
            if let Opened::Opened { carried, printed } = &self.opened {
                start.prompt.carried = *carried;
                start.printed.clone_from(printed);
            }
        })
    }
}

/// The terminal answered the open of the command's run under `identity`.
#[derive(Clone, Debug)]
pub(crate) struct RunOpened {
    pub identity: Identity,
    pub opened: Opened,
}

impl Decides for RunOpened {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        on_start(held, &self.identity, |start, _| {
            start.opening = None;
            start.named = matches!(self.opened, Opened::Opened { .. } | Opened::Held { .. });
            if let Opened::Opened { printed, .. } = &self.opened {
                start.printed.clone_from(printed);
            }
        })
    }
}

/// The terminal holds the start under `identity` at a question that its
/// program asks a person, in `words`.
#[derive(Clone, Debug)]
pub(crate) struct DialogHeld {
    pub identity: Identity,
    pub words: String,
}

impl Decides for DialogHeld {
    type Told = ();

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<()> {
        on_start(held, &self.identity, |start, _| {
            start.dialog = Some(Dialog {
                words: self.words.clone(),
                since: now,
            });
        })
    }
}

/// The dialog that the program of the start under `identity` was read to
/// show a person, since when it was first read so; none where it shows none.
#[derive(Clone, Debug)]
pub(crate) struct DialogKept {
    pub identity: Identity,
    pub dialog: Option<Dialog>,
}

impl Decides for DialogKept {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        on_start(held, &self.identity, |start, _| {
            start.dialog.clone_from(&self.dialog);
        })
    }
}

/// The terminal gave the open or the run under `identity` no answer in
/// time: its stage is closed as `state` at once, and the start is not over
/// (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one,
/// one-observation-says-whether-a-starts-agent-lives).
#[derive(Clone, Debug)]
pub(crate) struct OpenUnanswered {
    pub identity: Identity,
    pub state: StageState,
    pub words: String,
    /// How its command passed its program's own settings.
    pub passed: Option<String>,
    /// What a command's run came to.
    pub ran: Option<Ran>,
}

impl Decides for OpenUnanswered {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        let Some(index) = held.index_of(&self.identity) else {
            return Step::Keep(());
        };
        let stage = &mut held.stages[index];
        let Some(start) = stage.start.as_mut() else {
            return Step::Keep(());
        };
        start.opening = None;
        start.unanswered = Some(self.words.clone());
        if let Some(own) = start.own.as_mut() {
            own.passed.clone_from(&self.passed);
        }
        stage.state = self.state;
        stage.end = Some(StageEnd {
            words: Some(self.words.clone()),
            ran: self.ran.clone(),
            ..StageEnd::default()
        });
        held.failures.push(self.words.clone());
        Step::Write(())
    }
}

/// The start under `identity` was not opened, for `failure`: it is never
/// begun, which frees its room.
#[derive(Clone, Debug)]
pub(crate) struct NotOpened {
    pub identity: Identity,
    pub failure: String,
}

impl Decides for NotOpened {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        if let Some(index) = held.index_of(&self.identity) {
            let stage = &mut held.stages[index];
            stage.state = StageState::NeverBegun;
            stage.end = Some(StageEnd {
                words: Some(self.failure.clone()),
                ..StageEnd::default()
            });
            held.failures.push(self.failure.clone());
        }
        Step::Write(())
    }
}

/// The agent under `identity` said it started. The word is taken only while
/// its start still starts.
#[derive(Clone, Debug)]
pub(crate) struct AgentStarted {
    pub identity: Identity,
}

impl Decides for AgentStarted {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        on_start(held, &self.identity, |start, state| {
            if !start.exited() && *state == StageState::Starting {
                start.dialog = None;
                *state = StageState::Started;
            }
        })
    }
}

/// The agent under `identity` received its prompt, in `record` where its
/// profile names one. The receipt is recorded only while the start still
/// runs, so it never writes the stage begun over an end.
#[derive(Clone, Debug)]
pub(crate) struct PromptReceived {
    pub identity: Identity,
    pub record: Option<String>,
    /// Whether its session has an inbox.
    pub inbox: bool,
}

impl Decides for PromptReceived {
    type Told = ();

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<()> {
        let step = on_start(held, &self.identity, |start, state| {
            if !start.exited() && matches!(*state, StageState::Starting | StageState::Started) {
                received(start, self.record.as_deref(), self.inbox, now);
                *state = StageState::Begun;
            }
        });
        prompted(held, &self.identity, now);
        begun_asking(held, &self.identity, now);
        step
    }
}

/// Where the start under `identity` received its prompt, its agent has each
/// amendment that the prompt held.
fn prompted(held: &mut HeldState, identity: &Identity, now: Seconds) {
    let start = held.index_of(identity).and_then(|index| {
        let start = held.stages[index].start.as_ref()?;
        start.prompt.received_at?;
        Some((start.n, start.amendments.clone()))
    });
    if let Some((n, ids)) = start {
        let run = (identity.stage.as_str(), n);
        crate::amendments::received(held, run, &ids, AmendmentBy::Prompt, now);
    }
}

/// Where the start under `identity` has begun with its question still open,
/// it waits on its answer again.
fn begun_asking(held: &mut HeldState, identity: &Identity, now: Seconds) {
    let index = held.index_of(identity);
    if let Some(index) = index.filter(|&at| held.stages[at].state == StageState::Begun) {
        crate::open_sessions::asks_still(held, index, now);
    }
}

/// The start's prompt read received at `now`, in the agent's `record`
/// where its profile names one, and the start begun then, its session with
/// an `inbox` or none, any dialog it showed gone.
pub(crate) fn received(start: &mut StartHeld, record: Option<&str>, inbox: bool, now: Seconds) {
    start.prompt.received_at = Some(now);
    if let Some(record) = record {
        start.record = Some(record.to_string());
    }
    // The event that the agent started says it, and one that began before
    // has no second.
    if start.begun_at.is_none() {
        start.inbox = Some(inbox);
    }
    start.begun_at = Some(now);
    start.dialog = None;
}

/// The agent under `identity`, of a stage read never begun, started after
/// all, or received its prompt: its stage goes on. It answers whether the
/// stage changed.
#[derive(Clone, Debug)]
pub(crate) struct BegunAfter {
    pub identity: Identity,
    /// Whether its prompt was received, with the record that its agent
    /// keeps where its profile names one.
    pub received: Option<Option<String>>,
    /// Whether its session has an inbox.
    pub inbox: bool,
}

impl Decides for BegunAfter {
    type Told = bool;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<bool> {
        let Some(index) = held.index_of(&self.identity) else {
            return Step::Keep(false);
        };
        let stage = &mut held.stages[index];
        if stage.state != StageState::NeverBegun {
            return Step::Keep(false);
        }
        let Some(start) = stage.start.as_mut().filter(|start| !start.exited()) else {
            return Step::Keep(false);
        };
        start.dialog = None;
        stage.end = None;
        match &self.received {
            Some(record) => {
                received(start, record.as_deref(), self.inbox, now);
                stage.begun();
            }
            None => stage.state = StageState::Started,
        }
        prompted(held, &self.identity, now);
        begun_asking(held, &self.identity, now);
        Step::Write(true)
    }
}

/// A sending of the prompt of the start under `identity` is about to be
/// made, after the `made` that it has. It answers false where another act
/// made it first.
#[derive(Clone, Debug)]
pub(crate) struct SendingClaimed {
    pub identity: Identity,
    pub made: usize,
}

impl Decides for SendingClaimed {
    type Told = bool;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<bool> {
        let Some(index) = held.index_of(&self.identity) else {
            return Step::Keep(false);
        };
        let Some(start) = held.stages[index].start.as_mut() else {
            return Step::Keep(false);
        };
        if start.prompt.sendings.len() != self.made {
            return Step::Keep(false);
        }
        start.prompt.sendings.push(now);
        // A sending starts the agent's waiting afresh.
        start.waiting_read = None;
        Step::Write(true)
    }
}

/// The terminal took the sending made after the first `made` of the start
/// under `identity`, or its bound passed with no answer. It is recorded
/// where that sending is still the start's last.
#[derive(Clone, Debug)]
pub(crate) struct SendingTaken {
    pub identity: Identity,
    pub made: usize,
}

impl Decides for SendingTaken {
    type Told = ();

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<()> {
        let Some(start) = held
            .index_of(&self.identity)
            .and_then(|index| held.stages[index].start.as_mut())
        else {
            return Step::Keep(());
        };
        // Its receipt was read, or its agent began, while it was sent.
        if start.prompt.received_at.or(start.begun_at).is_some() {
            return Step::Keep(());
        }
        let sendings = &mut start.prompt.sendings;
        if sendings.len() != self.made + 1 {
            return Step::Keep(());
        }
        if let Some(last) = sendings.last_mut() {
            *last = now;
        }
        Step::Write(())
    }
}

/// `failure` happened to the place.
#[derive(Clone, Debug)]
pub(crate) struct FailureAdded {
    pub failure: String,
}

impl Decides for FailureAdded {
    type Told = ();

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<()> {
        held.failures.push(self.failure.clone());
        Step::Write(())
    }
}

/// The stage of the start under `identity`, whose agent ended with nothing
/// delivered, waits for room to start again: after a spent account
/// (a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another),
/// a carried start that did not begin, or an agent that began without its
/// settings
/// (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
/// It answers whether the stage waits so: not where another start took its
/// stage, where the caller asked to stop the start, or where the stage waits
/// or ended since.
#[derive(Clone, Debug)]
pub(crate) struct WaitsAgain {
    pub identity: Identity,
    /// Whether the start no longer reads past its working limit.
    pub limit_over: bool,
    pub order: u64,
    pub words: Option<String>,
    pub carry: Option<CarryFrom>,
}

impl Decides for WaitsAgain {
    type Told = bool;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<bool> {
        let Some(at) = held.index_of(&self.identity) else {
            return Step::Keep(false);
        };
        let stage = &mut held.stages[at];
        let stands = matches!(held.phase, Phase::Making { .. } | Phase::Live);
        let closed = matches!(stage.state, StageState::NeverBegun | StageState::Lost);
        let stopped = stage.start.as_ref().is_some_and(|start| start.stop_asked);
        if !stands || stopped || !(closed || stage.state.running()) {
            return Step::Keep(false);
        }
        if let Some(start) = stage.start.as_mut() {
            start.first_quiet = None;
            if self.limit_over {
                start.past_limit = false;
            }
        }
        // The end of a start already closed stands until the next start.
        if !closed {
            stage.end = None;
        }
        stage.state = StageState::WaitingForRoom;
        stage.room = Some(RoomWait {
            order: self.order,
            words: self.words.clone(),
            carry: self.carry.clone(),
            ..RoomWait::default()
        });
        Step::Write(true)
    }
}

/// The carried start `start` of the stage at `index` was read as not begun,
/// as `words` say. It is recorded once, and the answer is the words that it
/// was recorded with.
#[derive(Clone, Debug)]
pub(crate) struct UncarriedRead {
    pub index: usize,
    pub start: StartHeld,
    pub words: String,
}

impl Decides for UncarriedRead {
    type Told = String;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<String> {
        if let Some(read) = crate::uncarried::uncarried(held, &self.start) {
            return Step::Keep(read.to_string());
        }
        held.uncarried.push(UncarriedStart {
            stage: held.stages[self.index].name.clone(),
            start: self.start.n,
            at: now,
            words: self.words.clone(),
        });
        Step::Write(self.words.clone())
    }
}

/// The session of the talk at `index`, which waits for room to go on after
/// `after`, does not go on: it ends short as `end` says
/// (a-lost-stage-waits-for-its-caller). It answers whether it was ended now.
#[derive(Clone, Debug)]
pub(crate) struct SessionGone {
    pub index: usize,
    pub after: CarryFrom,
    pub end: StageEnd,
}

impl Decides for SessionGone {
    type Told = bool;

    fn decide(&self, held: &mut HeldState, _: Seconds) -> Step<bool> {
        let ends: Vec<EndKey> = held.ends.iter().map(|end| end.of.end_key()).collect();
        let stage = &mut held.stages[self.index];
        let carry = stage.room.as_ref().and_then(|room| room.carry.as_ref());
        if stage.state != StageState::WaitingForRoom || carry != Some(&self.after) {
            return Step::Keep(false);
        }
        // An end of its own beside the question that the same start stopped with.
        if let Some(start) = stage.start.as_mut() {
            let key = |answered| EndKey::Stage {
                stage: stage.name.clone(),
                start: start.n,
                state: StageState::EndedShort,
                answered,
            };
            while ends.contains(&key(start.answered)) {
                start.answered += 1;
            }
        }
        stage.room = None;
        stage.wait_recorded = None;
        stage.untaken = None;
        stage.state = StageState::EndedShort;
        stage.end = Some(self.end.clone());
        Step::Write(true)
    }
}

/// The agent of the start numbered `start`, of the stage at `index`, was
/// read begun without its settings, as `unsettled` says. It is recorded
/// once. The answer is the place's state then, and whether the stage's
/// start before it began so too
/// (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
#[derive(Clone, Debug)]
pub(crate) struct UnsettledRead {
    pub index: usize,
    pub start: u32,
    pub unsettled: Unsettled,
}

impl Decides for UnsettledRead {
    type Told = (HeldState, bool);

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<Self::Told> {
        let stage = held.stages[self.index].name.clone();
        let again = held
            .unsettled
            .iter()
            .any(|read| read.stage == stage && read.start + 1 == self.start);
        if held
            .unsettled
            .iter()
            .any(|read| read.stage == stage && read.start == self.start)
        {
            return Step::Keep((held.clone(), again));
        }
        held.unsettled.push(UnsettledStart {
            stage,
            start: self.start,
            at: now,
            unsettled: self.unsettled.clone(),
        });
        Step::Write((held.clone(), again))
    }
}

/// What a resume records in the write that has its stage wait for room. The
/// resume is not made where it records nothing.
#[derive(Clone, Debug)]
pub(crate) enum Resuming {
    /// Nothing, whatever the stage waits on.
    Any,
    /// Nothing, only while the stage hibernates.
    Hibernating,
    /// The member's move that asked for it.
    Moved(MemberMove),
    /// The answer to the stop-short that the hibernated agent waits on.
    Answered(Box<HibernatedAnswer>),
    /// The person's round that sent the stage back, taken at `entry`, its
    /// newest act's.
    Round { entry: u64 },
    /// The person's round that accepted what the stage's agent had `proposed`
    /// before it was cut off, taken at `entry`, its newest act's. The stage
    /// goes on in its own session alone.
    CutOff { entry: u64, proposed: String },
}

/// The answer to the stop-short under `key`, whose agent hibernated.
#[derive(Clone, Debug)]
pub(crate) struct HibernatedAnswer {
    pub key: EndKey,
    pub answer: AnswerHeld,
    /// The member's move that gave it.
    pub made: Option<MemberMove>,
    /// The answer's ask, which the resumed start counts from
    /// (a-deliverable-counts-only-when-made-since-its-stages-last-ask).
    pub ask: flume_seams::Ask,
    pub question: String,
}

impl Resuming {
    /// Records it for the stage at `index`; false where it does not stand.
    fn record(&self, held: &mut HeldState, index: usize, now: Seconds) -> bool {
        match self {
            Resuming::Any => true,
            Resuming::Hibernating => held.stages[index].state == StageState::Hibernating,
            Resuming::Moved(made) => {
                take_move(held, Some(made));
                true
            }
            Resuming::Answered(answered) => answered.record(held, index),
            Resuming::Round { entry } | Resuming::CutOff { entry, .. } => {
                crate::round::take(held, index, *entry, now)
            }
        }
    }

    /// What the agent had proposed, for a stage that goes on in its own
    /// session alone.
    fn alone(&self) -> Option<String> {
        match self {
            Resuming::CutOff { proposed, .. } => Some(proposed.clone()),
            _ => None,
        }
    }
}

impl HibernatedAnswer {
    fn record(&self, held: &mut HeldState, index: usize) -> bool {
        let AnswerHeld { act, words, .. } = &self.answer;
        let words = crate::acts::given_words(held, &self.key, *act, words);
        let Some(end) = held
            .ends
            .iter_mut()
            .find(|end| end.answer.is_none() && end.of.end_key() == self.key)
        else {
            return false;
        };
        crate::machine::asks::requests::answered(end, &self.answer);
        take_move(held, self.made.as_ref());
        if let Some(start) = held.stages[index].start.as_mut() {
            start.answered += 1;
            if !self.answer.asks_back() {
                start.asked = Some(self.ask.clone());
            }
        }
        // Kept until an agent has read it, as any retry's words are.
        held.stages[index].untaken = Some(Untaken {
            question: Some(self.question.clone()),
            words: Some(words),
        });
        true
    }
}

/// The hibernated stage at `index` waits for room to carry its start's
/// conversation, with `words` as the resume's
/// (a-resume-goes-on-with-the-hibernating-stages-own-session). It answers
/// false where the place moved on.
#[derive(Clone, Debug)]
pub(crate) struct ResumeWaits {
    pub index: usize,
    pub by: ResumedBy,
    pub order: u64,
    pub words: Option<String>,
    pub with: Resuming,
}

impl Decides for ResumeWaits {
    type Told = bool;

    fn decide(&self, held: &mut HeldState, now: Seconds) -> Step<bool> {
        let index = self.index;
        if held.phase != Phase::Live
            || !is_at(held, index)
            || !matches!(
                held.stages[index].state,
                StageState::Hibernating | StageState::EndedShort
            )
        {
            return Step::Keep(false);
        }
        if !self.with.record(held, index, now) {
            return Step::Keep(false);
        }
        let stage = &mut held.stages[index];
        let Some(start) = stage.start.as_ref().filter(|start| start.exited()) else {
            return Step::Keep(false);
        };
        let carry = CarryFrom {
            start: start.identity.clone(),
            cause: CarryCause::Hibernated,
            carry: true,
            why: self.with.alone(),
            resumed_by: Some(self.by),
        };
        stage.state = StageState::WaitingForRoom;
        stage.room = Some(RoomWait {
            order: self.order,
            words: self.words.clone(),
            carry: Some(carry),
            ..RoomWait::default()
        });
        held.current = Some(index);
        Step::Write(true)
    }
}
