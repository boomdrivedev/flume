//! What each request does in each state of a place, as today's checks
//! answer it: the cases of the table that one function takes over, each run
//! against the engine before a check of it moves.

use super::live_controls::moved_by_control as moved;
use super::open_sessions::stops_short;
use super::selected::STAGE_STARTED;
use super::statecharts::to_decision;
use super::world::*;
use crate::ensure;
use flume_core::{Answer, Answering, Engine, Retry};
use flume_fakes::{FakeHost, Plan};
use flume_seams::*;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The place every case asks of: its kind, and what its one stage is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Of {
    /// One stage of commits that its kind hibernates, landing nothing.
    Patch,
    /// The same, of a kind that lands.
    Mend,
    /// One conversation that its kind hibernates, landing nothing.
    Talk,
    /// A base place.
    Base,
    /// A statechart's.
    Chart,
}

/// The state that a case's place stands in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Creating,
    /// Stopped by its caller, or a decision or a base place that waits.
    Waiting,
    /// A base place with a live place on its branch.
    OnWork,
    Queued,
    /// Its agent runs and is quiet.
    Quiet,
    /// Its agent runs and works.
    Working,
    /// It stopped short needing an answer, its agent kept open.
    Short,
    /// The same, its agent ended and its session kept for the answer.
    ShortHibernated,
    /// A conversation whose agent was lost.
    Lost,
    Hibernating,
    Submitted,
    /// Its work is over, and what it holds keeps it.
    Over,
    Tidied,
}

impl Of {
    fn kind(self) -> &'static str {
        match self {
            Of::Patch => "patch",
            Of::Mend => "mend",
            Of::Talk => "research",
            Of::Base => "train",
            Of::Chart => "decide",
        }
    }

    fn stage(self) -> &'static str {
        match self {
            Of::Talk => "talk",
            _ => "code",
        }
    }
}

/// What today's checks make of a request.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Given {
    /// Taken, and the place's state or its events changed.
    Taken,
    /// Taken, and nothing of the place changed.
    Same,
    /// Refused, in these words, and nothing was written.
    Refused(String),
    /// Refused, in these words, and something of the place changed: the
    /// events that were written.
    RefusedAndWrote(String, Vec<String>),
}

/// A place `one` of `of` in `state`, in a world of its own.
fn standing(of: Of, state: State) -> Result<(World, PlaceId), String> {
    let world = World::new();
    if of == Of::Chart {
        let id = to_decision(&world)?;
        return Ok((world, id));
    }
    let mend = Kind {
        name: "mend".into(),
        branch_prefix: "mend".into(),
        lands: true,
        ..ends_by_itself(patch_that_hibernates())
    };
    world.kinds.set_kinds(
        REPOSITORY,
        vec![
            patch_that_hibernates(),
            research_that_hibernates(),
            mend,
            kind("train", true, vec![]),
        ],
    );
    let id = World::id(of.kind(), "one");
    let agent = World::identity(of.kind(), "one", of.stage(), 1);
    if matches!(state, State::Queued | State::Creating) {
        world.host.set_bound(Some(1));
        launched(&world.engine.launch(&launch("patch", "other", Some("x"))))?;
        world.settle(&World::id("patch", "other"));
    }
    let brief = (of != Of::Base).then_some("do it");
    launched(&world.engine.launch(&launch(of.kind(), "one", brief)))?;
    world.settle(&id);
    let taken = |answer: Answer| match answer.refusal() {
        Some(why) => Err(format!("{of:?} did not come to {state:?}: {why}")),
        None => Ok(()),
    };
    match state {
        State::Quiet | State::Queued => {}
        State::Waiting if of == Of::Base => {}
        State::Creating => {
            let by = world.host.another_command();
            world.store.again(&id, |held| {
                for stage in &mut held.stages {
                    stage.state = StageState::NotReached;
                    stage.room = None;
                    stage.wait_recorded = None;
                    stage.since = None;
                    stage.counts = None;
                }
                held.current = None;
                held.waiting = None;
                held.phase = Phase::Making { by };
            });
        }
        State::Waiting => taken(world.engine.stop(&id, true))?,
        State::OnWork => {
            launched(&world.engine.launch(&Launch {
                base: "train/one".into(),
                ..launch("mend", "unit", Some("x"))
            }))?;
            world.settle(&World::id("mend", "unit"));
        }
        State::Working => world.terminal.set_state(&agent, AgentState::Working),
        State::Short => {
            stops_short(&world, &id, 0, &agent, "Which?", StopKind::NeedsAnswer)?;
        }
        State::ShortHibernated => {
            stops_short(&world, &id, 0, &agent, "Which?", StopKind::NeedsAnswer)?;
            taken(world.engine.hibernate(&id, false))?;
        }
        State::Lost => world.terminal.kill(&agent),
        State::Hibernating => taken(world.engine.hibernate(&id, false))?,
        State::Submitted => {
            world.queue.plan_submits(vec![Plan::Hold]);
            if of == Of::Base {
                taken(world.engine.retry(&id, Retry::Submission, None, false))?;
            } else {
                world.commit(&format!("{}/one", of.kind()), &["code.rs"]);
                world.settle(&id);
            }
        }
        State::Over => {
            let location = world.held(&id).ok_or("no place")?.place.location;
            world.place.set_holds(
                &location,
                Holds {
                    uncommitted: vec!["notes.md".into()],
                    ..Holds::default()
                },
            );
            taken(world.engine.drop_place(&id, true))?;
        }
        State::Tidied => taken(world.engine.drop_place(&id, true))?,
    }
    // What a settle reads by itself is read, so a case sees its request
    // alone.
    world.settle(&id);
    let stands = world.held(&id).map(|held| {
        (
            held.phase.clone(),
            held.stages.first().map(|stage| stage.state),
        )
    });
    use StageState::*;
    let right = match (state, &stands) {
        (State::Tidied, None) => true,
        (State::Creating, Some((Phase::Making { .. }, _))) => true,
        (State::Over, Some((Phase::Over { kept: Some(_), .. }, _))) => true,
        (_, Some((Phase::Live, None))) => of == Of::Base,
        (_, Some((Phase::Live, Some(stage)))) => match state {
            State::Waiting => *stage == Stopped,
            State::Queued => *stage == WaitingForRoom,
            State::Quiet | State::Working => *stage == Begun,
            State::Short | State::ShortHibernated => *stage == EndedShort,
            State::Lost => *stage == StageState::Lost,
            State::Hibernating => *stage == StageState::Hibernating,
            State::Submitted => *stage == Delivered,
            _ => false,
        },
        _ => false,
    };
    ensure!(right, "{of:?} in {state:?} stands as {stands:?}");
    Ok((world, id))
}

/// The requests of one place, by name, a forced one with `!`.
fn asked(world: &World, engine: &Engine, id: &PlaceId, of: Of, request: &str) -> Option<String> {
    let (name, force) = match request.strip_suffix('!') {
        Some(name) => (name, true),
        None => (request, false),
    };
    let words = || Some("this".to_string());
    let answering = Answering {
        key: Some(EndKey::Stage {
            stage: of.stage().into(),
            start: 1,
            state: StageState::EndedShort,
            answered: 0,
        }),
        ..Answering::default()
    };
    let answer = match name {
        "launch" => engine.launch(&launch(
            of.kind(),
            id.0.rsplit("--").next().unwrap_or_default(),
            (of != Of::Base).then_some("do it"),
        )),
        "retry" => engine.retry(id, Retry::Current, None, force),
        "retry with words" => engine.retry(id, Retry::Current, words(), force),
        "retry the submission" => engine.retry(id, Retry::Submission, None, force),
        "stop" => engine.stop(id, force),
        "drop" => engine.drop_place(id, force),
        "done" => engine.done(id, force),
        "finish" => engine.finish(id, force),
        "message" => engine.message(id, "this"),
        "answer" => engine.message_answering(id, "this", &answering),
        "answer by a retry" => {
            engine.retry_answering(id, Retry::Current, words(), force, &answering)
        }
        "needs" => {
            let agent = World::identity(of.kind(), "one", of.stage(), 1).to_string();
            let secret = world
                .held(id)
                .and_then(|held| held.stages.first()?.start.clone())
                .map_or_else(String::new, |start| start.secret.0);
            engine.needs(&agent, &secret, "And?", StopKind::NeedsAnswer)
        }
        "priority" => engine.priority(id, 5),
        "priority as it stands" => engine.priority(id, 0),
        "decide" => engine.answer_decision(id, "main", "retry", "ops"),
        "hibernate" => engine.hibernate(id, force),
        "resume" => engine.resume(id),
        "take" => engine.take_base(id),
        "move" => return moved(world, id),
        other => return Some(format!("no request is named {other}")),
    };
    answer.refusal().map(str::to_string)
}

/// All that a request can change of a place: its state, its events in the
/// drive's store, the messages and ends that wait, and what the merge queue
/// was asked. The host's own store takes its part of a turn first, so what
/// the drive's then refuses can stand there. A live control's ask and its answer are
/// the control's own record, which a refusal is written in.
fn stands(world: &World, id: &PlaceId) -> impl PartialEq {
    let control = |event: &Event| {
        matches!(
            event,
            Event::LiveControlAsked(_) | Event::LiveControlAnswered(_)
        )
    };
    let mut events = world.drive.events();
    events.retain(|event| !control(event));
    let mut held = world.held(id);
    if let Some(held) = &mut held {
        held.answered_controls.clear();
        // The open spans of its trace, which no store holds.
        held.waits.clear();
    }
    (
        held,
        events,
        world.deliveries().len(),
        world.queue.log.count("submit"),
    )
}

/// The name of each event that the drive's store and the host's own hold.
fn names(world: &World) -> [Vec<&'static str>; 2] {
    let (drive, host) = (world.drive.events(), world.drives.host().records());
    [
        drive.iter().map(Event::name).collect(),
        host.iter().map(host_store::Event::name).collect(),
    ]
}

/// Asks `request` of the place and reads what it was given. A drop and a
/// done are taken where they ended the place's work, whatever a settle
/// beside them read.
fn answered(world: &World, engine: &Engine, id: &PlaceId, of: Of, request: &str) -> Given {
    let ends = || {
        let of_a_place = |event: &Event| matches!(event, Event::V10PlaceEnded(_));
        world
            .drive
            .events()
            .iter()
            .filter(|event| of_a_place(event))
            .count()
    };
    let (before, had, ended) = (stands(world, id), names(world), ends());
    let refused = asked(world, engine, id, of, request);
    let of_host = |names: &[Vec<&'static str>; 2]| names[1].len();
    let same = stands(world, id) == before && of_host(&names(world)) == of_host(&had);
    match refused {
        Some(why) if same => Given::Refused(why),
        Some(why) => {
            let new = names(world).into_iter().zip(&had);
            let new = new.flat_map(|(now, had)| now.into_iter().skip(had.len()));
            Given::RefusedAndWrote(why, new.map(str::to_string).collect())
        }
        None if matches!(request.trim_end_matches('!'), "drop" | "done") => {
            if ends() > ended {
                Given::Taken
            } else {
                Given::Same
            }
        }
        None if same => Given::Same,
        None => Given::Taken,
    }
}

/// What `request` is given on a place of `of` in `state`.
fn given(request: &str, of: Of, state: State) -> Result<Given, String> {
    let (world, id) = standing(of, state)?;
    Ok(answered(&world, &world.engine, &id, of, request))
}

/// An act of a place that waits, while which a request is asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Act {
    RunSetup,
    OpenAgent,
    CloseAgent,
    HandWords,
    Submit,
    TakeBase,
    RemovePlace,
}

/// How long a test waits for what always comes, before it fails.
const NEVER: Duration = Duration::from_secs(120);

/// The request's answer where it comes while the act waits. None where the
/// request waits for the lock over the place's settle, which the act holds
/// until its end.
fn at_once(host: &FakeHost, answer: &Receiver<Given>) -> Option<Given> {
    let began = Instant::now();
    while began.elapsed() < NEVER {
        match answer.recv_timeout(Duration::from_millis(5)) {
            Ok(given) => return Some(given),
            Err(RecvTimeoutError::Disconnected) => return None,
            Err(RecvTimeoutError::Timeout) if host.settles_waiting() > 0 => return None,
            Err(RecvTimeoutError::Timeout) => {}
        }
    }
    None
}

/// The mend `id`, its stage at work, delivers, and the merge queue refuses
/// its submission, so it waits on its caller to submit it again.
fn refused_once(world: &World, id: &PlaceId) {
    world
        .queue
        .plan_submits(vec![Plan::Refuse("not now".into())]);
    world.commit("mend/one", &["code.rs"]);
    world.settle(id);
}

/// What `request` is given while `act` of its place runs, and whether it
/// waited for the act's end.
fn given_during(request: &'static str, act: Act) -> Result<(Given, bool), String> {
    let (of, state) = match act {
        Act::RunSetup | Act::OpenAgent => (Of::Patch, State::Tidied),
        Act::CloseAgent | Act::RemovePlace => (Of::Patch, State::Quiet),
        Act::HandWords => (Of::Patch, State::Short),
        Act::Submit => (Of::Mend, State::Quiet),
        Act::TakeBase => (Of::Base, State::Waiting),
    };
    let (world, mut id) = standing(of, state)?;
    if state == State::Tidied {
        id = World::id(of.kind(), "two");
    }
    if act == Act::Submit {
        refused_once(&world, &id);
    }
    let world = Arc::new(world);
    let (tell, told) = channel();
    let ask = {
        let (world, id) = (world.clone(), id.clone());
        move || {
            let (say, answer) = channel();
            let host = world.host.clone();
            std::thread::spawn(move || {
                let engine = world.engine();
                // What a settle reads by itself is read, as in each state.
                engine.settle(Some(&id));
                let given = answered(&world, &engine, &id, of, request);
                let _ = say.send(given);
            });
            let at_once = at_once(&host, &answer);
            let _ = tell.send((at_once, answer));
        }
    };
    let gate = match act {
        Act::RunSetup => Some(world.place.hold_readiness()),
        Act::RemovePlace => Some(world.place.hold_removals()),
        Act::Submit => Some(world.queue.hold_submits()),
        Act::TakeBase => Some(world.queue.hold_takes()),
        Act::OpenAgent => {
            world.terminal.before_next_open(ask.clone());
            None
        }
        Act::CloseAgent => {
            world.terminal.during_next_close(ask.clone());
            None
        }
        Act::HandWords => {
            // The agent works until the request was asked.
            let agent = World::identity(of.kind(), "one", of.stage(), 1);
            world.terminal.set_state(&agent, AgentState::Working);
            let terminal = world.terminal.clone();
            world.host.at_next_sleep(move || {
                ask();
                terminal.set_state(&agent, AgentState::Waiting);
            });
            return ended(act, world, id, told);
        }
    };
    if let Some(gate) = &gate {
        let gate = gate.clone();
        let asked = std::thread::spawn(move || {
            while gate.waiting() == 0 {
                std::thread::sleep(Duration::from_millis(5));
            }
            ask();
            gate.open();
        });
        let given = ended(act, world, id, told);
        asked
            .join()
            .map_err(|_| "the request panicked".to_string())?;
        return given;
    }
    ended(act, world, id, told)
}

/// Does `act` of the place to its end, and gives what the request asked
/// while it ran was given.
fn ended(
    act: Act,
    world: Arc<World>,
    id: PlaceId,
    told: Receiver<Asked>,
) -> Result<(Given, bool), String> {
    let engine = world.engine();
    let _ = match act {
        Act::RunSetup | Act::OpenAgent => engine.launch(&launch("patch", "two", Some("do it"))),
        Act::CloseAgent => engine.stop(&id, false),
        Act::HandWords => engine.message(&id, "the answer"),
        Act::Submit => engine.retry(&id, Retry::Submission, None, false),
        Act::TakeBase => engine.take_base(&id),
        Act::RemovePlace => engine.drop_place(&id, false),
    };
    let (at_once, later) = told
        .try_recv()
        .map_err(|_| format!("nothing was asked while {act:?} ran"))?;
    match at_once {
        Some(given) => Ok((given, false)),
        None => later
            .recv_timeout(NEVER)
            .map(|given| (given, true))
            .map_err(|_| format!("the request asked during {act:?} was never answered")),
    }
}

/// The answer a request got at once, if it did, and where it comes later.
type Asked = (Option<Given>, Receiver<Given>);

/// What an act that fails leaves of its place.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Left {
    /// Whether its asker was refused with the act's words.
    refused: bool,
    /// The place's work is over, and it is kept.
    kept: bool,
    stage: Option<StageState>,
    /// Whether the place waits on its caller.
    waits: bool,
}

/// What `act` leaves where it fails.
fn failed(act: Act) -> Result<Left, String> {
    let no = "it cannot";
    let (of, state) = match act {
        Act::RunSetup | Act::OpenAgent => (Of::Patch, State::Tidied),
        Act::CloseAgent | Act::RemovePlace => (Of::Patch, State::Quiet),
        Act::HandWords => (Of::Patch, State::Short),
        Act::Submit => (Of::Mend, State::Quiet),
        Act::TakeBase => (Of::Base, State::Waiting),
    };
    let (world, mut id) = standing(of, state)?;
    let agent = World::identity(of.kind(), "one", of.stage(), 1);
    let answer = match act {
        Act::RunSetup => {
            id = World::id("patch", "two");
            world
                .place
                .set_readiness(REPOSITORY, &[("setup", false, no)]);
            world.engine.launch(&launch("patch", "two", Some("do it")))
        }
        Act::OpenAgent => {
            id = World::id("patch", "two");
            world.terminal.refuse_opens(no);
            world.engine.launch(&launch("patch", "two", Some("do it")))
        }
        Act::CloseAgent => {
            world.terminal.refuse_close(&agent);
            world.engine.stop(&id, false)
        }
        Act::HandWords => {
            world.agent.receives_at(&agent, None);
            world.engine.message(&id, "the answer")
        }
        Act::Submit => {
            refused_once(&world, &id);
            world.queue.plan_submits(vec![Plan::Refuse(no.into())]);
            world.engine.retry(&id, Retry::Submission, None, false)
        }
        Act::TakeBase => {
            world.queue.plan_takes(vec![Plan::Refuse(no.into())]);
            world.engine.take_base(&id)
        }
        Act::RemovePlace => {
            world.place.fail_teardown(&id.0, "stop", no);
            world.engine.drop_place(&id, false)
        }
    };
    let held = world.held(&id).ok_or("no place stands")?;
    let waits = world.status(&id)?.waits_on.is_some();
    Ok(Left {
        refused: answer.refusal().is_some(),
        kept: matches!(held.phase, Phase::Over { kept: Some(_), .. }),
        stage: held.stages.first().map(|stage| stage.state),
        waits,
    })
}

/// A row of the table: a request of a place of one of `of`, and in which
/// states it is taken, changes nothing or is refused, a refusal by a part
/// of its words. Each state of the kind stands in a row once.
struct Row {
    request: &'static str,
    of: &'static [Of],
    taken: &'static [State],
    same: &'static [State],
    refused: &'static [(&'static str, &'static [State])],
}

/// The states that a place of `of` can stand in.
fn states(of: Of) -> &'static [State] {
    use State::*;
    match of {
        Of::Patch => &[
            Creating,
            Waiting,
            Queued,
            Quiet,
            Working,
            Short,
            ShortHibernated,
            Hibernating,
            Over,
            Tidied,
        ],
        Of::Mend => &[
            Creating,
            Waiting,
            Queued,
            Quiet,
            Working,
            Short,
            ShortHibernated,
            Hibernating,
            Submitted,
            Over,
            Tidied,
        ],
        Of::Talk => &[
            Creating,
            Waiting,
            Lost,
            Queued,
            Quiet,
            Working,
            Short,
            ShortHibernated,
            Hibernating,
            Over,
            Tidied,
        ],
        Of::Base => &[Creating, Waiting, OnWork, Submitted, Tidied],
        Of::Chart => &[Waiting],
    }
}

const OVER: &str = "is over";
const NONE_STANDS: &str = "stands on this host";
const NO_AGENT: &str = "has no live agent";
const NOT_QUIET: &str = "is not quiet; ask again forced";
const WORKING: &str = "a retry never ends a working session";
const NO_SUCH_WAIT: &str = "waits on no answer to the stop-short";
const AGENTS: &[Of] = &[Of::Patch, Of::Mend, Of::Talk];
const EVERY: &[Of] = &[Of::Patch, Of::Mend, Of::Talk, Of::Base];

/// The table of the change's design, `The states of a place`, as today's
/// checks give it.
fn table() -> Vec<Row> {
    use State::*;
    const LIVE: &[State] = &[
        Waiting,
        Lost,
        OnWork,
        Queued,
        Quiet,
        Working,
        Short,
        ShortHibernated,
        Hibernating,
        Submitted,
    ];
    const NOT_WORKING: &[State] = &[
        Waiting,
        Lost,
        Queued,
        Quiet,
        Short,
        ShortHibernated,
        Hibernating,
        Submitted,
    ];
    const NOT_RUNNING: &[State] = &[
        Waiting,
        Lost,
        Queued,
        Short,
        ShortHibernated,
        Hibernating,
        Submitted,
    ];
    let row = |request, of, taken, same, refused| Row {
        request,
        of,
        taken,
        same,
        refused,
    };
    let mut rows = vec![
        row(
            "launch",
            EVERY,
            &[Tidied],
            &[],
            &[(
                "already stands",
                &[
                    Creating,
                    Waiting,
                    Lost,
                    OnWork,
                    Queued,
                    Quiet,
                    Working,
                    Short,
                    ShortHibernated,
                    Hibernating,
                    Submitted,
                    Over,
                ],
            )],
        ),
        row(
            "drop",
            AGENTS,
            NOT_WORKING,
            &[Creating, Over],
            &[
                (NOT_QUIET, &[Working]),
                ("its ends stand pending", &[Tidied]),
            ],
        ),
        row(
            "drop!",
            AGENTS,
            LIVE,
            &[Creating, Over],
            &[("its ends stand pending", &[Tidied])],
        ),
        row(
            "drop",
            &[Of::Base],
            &[Waiting, Submitted],
            &[Creating],
            &[
                ("which is live; drop it first", &[OnWork]),
                ("its ends stand pending", &[Tidied]),
            ],
        ),
        row(
            "done",
            &[Of::Patch, Of::Talk],
            NOT_WORKING,
            &[Creating, Over, Tidied],
            &[(NOT_QUIET, &[Working])],
        ),
        row(
            "done!",
            &[Of::Patch, Of::Talk],
            LIVE,
            &[Creating, Over, Tidied],
            &[],
        ),
        row(
            "done",
            &[Of::Mend, Of::Base],
            &[],
            &[Tidied],
            &[(
                "kind lands, so it is never done",
                &[
                    Creating,
                    Waiting,
                    OnWork,
                    Queued,
                    Quiet,
                    Working,
                    Short,
                    ShortHibernated,
                    Hibernating,
                    Submitted,
                    Over,
                ],
            )],
        ),
        // A talk ends after its caller's finish
        // (a-conversation-ends-only-on-its-callers-finish), and so does a
        // stage that stopped short on a question, a talk's too, its agent
        // kept open or hibernated
        // (a-stage-that-needs-an-answer-waits-for-one-answer-and-goes-on-in-its-agents-session-while-kept-open).
        // A talk owes no deliverable, so none is missing at its finish.
        row(
            "finish",
            &[Of::Talk],
            &[Lost, Quiet, Short, ShortHibernated, Hibernating],
            &[],
            &[
                (NOT_QUIET, &[Working]),
                ("runs no conversation", &[Creating, Waiting, Queued, Over]),
                (NONE_STANDS, &[Tidied]),
            ],
        ),
        row(
            "finish!",
            &[Of::Talk],
            &[Lost, Quiet, Working, Short, ShortHibernated, Hibernating],
            &[],
            &[
                ("runs no conversation", &[Creating, Waiting, Queued, Over]),
                (NONE_STANDS, &[Tidied]),
            ],
        ),
        // A stage that is no talk is finished only while it waits on its
        // question (finish). These stages committed nothing since their
        // entry, so the finish is refused and names what is missing
        // (a-stage-that-needs-an-answer-waits-for-one-answer-and-goes-on-in-its-agents-session-while-kept-open,
        // a-deliverable-counts-only-when-made-since-its-stages-last-ask).
        row(
            "finish",
            &[Of::Patch, Of::Mend, Of::Base],
            &[],
            &[],
            &[
                ("its deliverable does not exist", &[Short, ShortHibernated]),
                (
                    "runs no conversation",
                    &[
                        Creating,
                        Waiting,
                        OnWork,
                        Queued,
                        Quiet,
                        Working,
                        Hibernating,
                        Submitted,
                        Over,
                    ],
                ),
                (NONE_STANDS, &[Tidied]),
            ],
        ),
        row(
            "message",
            AGENTS,
            &[
                Creating,
                Waiting,
                Lost,
                Queued,
                Quiet,
                Working,
                Short,
                ShortHibernated,
                Hibernating,
                Submitted,
            ],
            &[],
            &[(OVER, &[Over, Tidied])],
        ),
        row(
            "message",
            &[Of::Base],
            &[],
            &[],
            &[
                (
                    "runs no agent to message",
                    &[Creating, Waiting, OnWork, Submitted],
                ),
                (OVER, &[Tidied]),
            ],
        ),
        row(
            "answer",
            EVERY,
            &[Short, ShortHibernated],
            &[],
            &[
                (
                    NO_SUCH_WAIT,
                    &[
                        Creating,
                        Waiting,
                        Lost,
                        OnWork,
                        Queued,
                        Quiet,
                        Working,
                        Hibernating,
                        Submitted,
                        Over,
                    ],
                ),
                (OVER, &[Tidied]),
            ],
        ),
        row(
            "answer by a retry",
            AGENTS,
            &[Short, ShortHibernated],
            &[],
            &[
                (
                    NO_SUCH_WAIT,
                    &[
                        Waiting,
                        Lost,
                        Queued,
                        Quiet,
                        Working,
                        Hibernating,
                        Submitted,
                    ],
                ),
                (OVER, &[Creating, Over]),
                (NONE_STANDS, &[Tidied]),
            ],
        ),
        row(
            "needs",
            EVERY,
            &[Quiet, Working, Short],
            &[],
            &[(
                "no live agent of a place's current stage",
                &[
                    Creating,
                    Waiting,
                    Lost,
                    OnWork,
                    Queued,
                    ShortHibernated,
                    Hibernating,
                    Submitted,
                    Over,
                    Tidied,
                ],
            )],
        ),
        row(
            "priority",
            EVERY,
            LIVE,
            &[],
            &[(OVER, &[Creating, Over]), (NONE_STANDS, &[Tidied])],
        ),
        row(
            "priority as it stands",
            EVERY,
            &[],
            LIVE,
            &[(OVER, &[Creating, Over]), (NONE_STANDS, &[Tidied])],
        ),
        row(
            "move",
            EVERY,
            LIVE,
            &[],
            &[(OVER, &[Creating, Over, Tidied])],
        ),
        row(
            "decide",
            EVERY,
            &[],
            &[],
            &[
                (OVER, &[Creating, Over]),
                ("is no statechart kind", LIVE),
                (NONE_STANDS, &[Tidied]),
            ],
        ),
        row("decide", &[Of::Chart], &[Waiting], &[], &[]),
        row(
            "retry",
            &[Of::Chart],
            &[],
            &[],
            &[("which is over", &[Waiting])],
        ),
        row(
            "hibernate",
            AGENTS,
            &[Quiet, Short],
            &[],
            &[
                (NOT_QUIET, &[Working]),
                (
                    NO_AGENT,
                    &[
                        Waiting,
                        Lost,
                        Queued,
                        ShortHibernated,
                        Hibernating,
                        Submitted,
                    ],
                ),
                (OVER, &[Creating, Over]),
                (NONE_STANDS, &[Tidied]),
            ],
        ),
        row(
            "hibernate!",
            AGENTS,
            &[Quiet, Working, Short],
            &[],
            &[
                (
                    NO_AGENT,
                    &[
                        Waiting,
                        Lost,
                        Queued,
                        ShortHibernated,
                        Hibernating,
                        Submitted,
                    ],
                ),
                (OVER, &[Creating, Over]),
                (NONE_STANDS, &[Tidied]),
            ],
        ),
        row(
            "resume",
            EVERY,
            &[ShortHibernated, Hibernating],
            &[],
            &[
                (
                    "nothing to resume",
                    &[
                        Creating, Waiting, Lost, OnWork, Queued, Quiet, Working, Short, Submitted,
                        Over,
                    ],
                ),
                (NONE_STANDS, &[Tidied]),
            ],
        ),
        row(
            "take",
            &[Of::Base],
            &[Waiting, OnWork],
            &[],
            &[
                (OVER, &[Creating]),
                ("is open, so it takes nothing in", &[Submitted]),
                (NONE_STANDS, &[Tidied]),
            ],
        ),
        row(
            "take",
            AGENTS,
            &[],
            &[],
            &[
                (
                    "is no base place",
                    &[
                        Creating,
                        Waiting,
                        Lost,
                        Queued,
                        Quiet,
                        Working,
                        Short,
                        ShortHibernated,
                        Hibernating,
                        Submitted,
                        Over,
                    ],
                ),
                (NONE_STANDS, &[Tidied]),
            ],
        ),
        row(
            "retry the submission",
            &[Of::Patch, Of::Talk],
            &[],
            &[],
            &[
                ("so it has no submission", LIVE),
                (OVER, &[Creating, Over]),
                (NONE_STANDS, &[Tidied]),
            ],
        ),
        row(
            "retry the submission",
            &[Of::Base],
            &[Waiting, Submitted],
            &[],
            &[
                (OVER, &[Creating]),
                ("once no place on its branch", &[OnWork]),
                (NONE_STANDS, &[Tidied]),
            ],
        ),
        row(
            "retry",
            &[Of::Base],
            &[],
            &[],
            &[
                (OVER, &[Creating]),
                (
                    "has no stage; a retry names its submission",
                    &[Waiting, OnWork, Submitted],
                ),
                (NONE_STANDS, &[Tidied]),
            ],
        ),
        row(
            "stop",
            EVERY,
            &[Quiet, Short, ShortHibernated, Hibernating],
            &[],
            &[
                (
                    NO_AGENT,
                    &[Creating, Waiting, Lost, OnWork, Queued, Submitted, Over],
                ),
                (NOT_QUIET, &[Working]),
                (NONE_STANDS, &[Tidied]),
            ],
        ),
        row(
            "stop!",
            EVERY,
            &[Quiet, Working, Short, ShortHibernated, Hibernating],
            &[],
            &[
                (
                    NO_AGENT,
                    &[Creating, Waiting, Lost, OnWork, Queued, Submitted, Over],
                ),
                (NONE_STANDS, &[Tidied]),
            ],
        ),
    ];
    // Forced or not, and with words or none, a retry leaves an agent that
    // has begun. The quiet talk here owes no answer to notes: one that does is
    // sent them again.
    let of_a_stage = ["retry", "retry!", "retry with words"].map(|request| (request, AGENTS));
    for request in ["retry the submission", "retry the submission!"] {
        rows.push(row(
            request,
            &[Of::Mend],
            &[Submitted],
            &[],
            &[
                (
                    "not submitted: code is still to come",
                    &[
                        Waiting,
                        Queued,
                        Quiet,
                        Working,
                        Short,
                        ShortHibernated,
                        Hibernating,
                    ],
                ),
                (OVER, &[Creating, Over]),
                (NONE_STANDS, &[Tidied]),
            ],
        ));
    }
    for (request, of) in of_a_stage {
        rows.push(row(
            request,
            of,
            NOT_RUNNING,
            &[],
            &[
                (WORKING, &[Quiet, Working]),
                (OVER, &[Creating, Over]),
                (NONE_STANDS, &[Tidied]),
            ],
        ));
    }
    rows
}

/// What a request asked while an act runs is given: taken, nothing
/// changed, or refused by a part of its words.
enum While {
    Taken,
    Same,
    Refused(&'static str),
    /// It waits for the act's end, and is then refused by these words.
    WaitsThenRefused(&'static str),
}

/// The table of the change's design of the requests asked while an act
/// runs, as today's checks give it.
fn during() -> Vec<(Act, &'static str, While)> {
    use While::*;
    const TAKING: &str = "is being taken";
    vec![
        (Act::RunSetup, "drop", Same),
        (Act::RunSetup, "stop", Refused(NO_AGENT)),
        (Act::RunSetup, "retry", Refused(OVER)),
        (Act::RunSetup, "message", Taken),
        (Act::RunSetup, "priority", Refused(OVER)),
        (Act::OpenAgent, "drop", Same),
        (Act::OpenAgent, "stop", Refused(NOT_QUIET)),
        (Act::OpenAgent, "stop!", Taken),
        (Act::OpenAgent, "retry", Refused(OVER)),
        (Act::OpenAgent, "message", Taken),
        (Act::CloseAgent, "drop", Taken),
        (Act::CloseAgent, "stop", Taken),
        (Act::CloseAgent, "retry", Refused(WORKING)),
        (Act::CloseAgent, "message", Taken),
        (Act::HandWords, "drop", Refused(NOT_QUIET)),
        (Act::HandWords, "drop!", Taken),
        (Act::HandWords, "stop!", Taken),
        (
            Act::HandWords,
            "retry",
            Refused("is not quiet, and a retry ends each agent"),
        ),
        (Act::HandWords, "retry!", Taken),
        (Act::HandWords, "message", Refused(TAKING)),
        (Act::HandWords, "answer by a retry", Refused(TAKING)),
        (Act::HandWords, "priority", Taken),
        (Act::Submit, "drop", Taken),
        (Act::Submit, "stop", Refused(NO_AGENT)),
        (Act::Submit, "retry", Taken),
        (Act::Submit, "message", Taken),
        (Act::TakeBase, "drop", Taken),
        (
            Act::TakeBase,
            "retry the submission",
            Refused("is decided, and it is open"),
        ),
        (Act::TakeBase, "take", Same),
        (Act::RemovePlace, "retry", WaitsThenRefused(NONE_STANDS)),
        (Act::RemovePlace, "message", WaitsThenRefused(OVER)),
    ]
}

/// What each act that fails leaves, as today's checks give it.
fn failures() -> Vec<(Act, Left)> {
    let left = |refused, stage, waits| Left {
        refused,
        kept: false,
        stage,
        waits,
    };
    vec![
        (
            Act::RunSetup,
            left(false, Some(StageState::WaitingOnReadiness), true),
        ),
        (
            Act::OpenAgent,
            left(false, Some(StageState::NeverBegun), true),
        ),
        (Act::CloseAgent, left(true, Some(StageState::Begun), false)),
        (
            Act::HandWords,
            left(true, Some(StageState::EndedShort), true),
        ),
        (Act::Submit, left(true, Some(StageState::Delivered), true)),
        (Act::TakeBase, left(false, None, true)),
        (
            Act::RemovePlace,
            Left {
                kept: true,
                ..left(false, Some(StageState::Stopped), false)
            },
        ),
    ]
}

/// Asks each request of the design's tables of today's engine, and gives
/// every answer that is not the table's.
pub fn differences() -> Vec<String> {
    let mut cases: Vec<Box<dyn FnOnce() -> Option<String> + Send>> = vec![];
    for row in table() {
        for &of in row.of {
            for &state in states(of) {
                let case = format!("{} of a {of:?} in {state:?}", row.request);
                let refused: Vec<&str> = row
                    .refused
                    .iter()
                    .filter(|(_, states)| states.contains(&state))
                    .map(|(words, _)| *words)
                    .collect();
                let (taken, same) = (row.taken.contains(&state), row.same.contains(&state));
                let request = row.request;
                cases.push(Box::new(move || {
                    if usize::from(taken) + usize::from(same) + refused.len() != 1 {
                        return Some(format!("{case}: the table has not one answer"));
                    }
                    let given = given(request, of, state);
                    let right = match &given {
                        Ok(Given::Taken) => taken,
                        Ok(Given::Same) => same,
                        Ok(Given::Refused(why)) => refused.iter().any(|words| why.contains(words)),
                        Ok(Given::RefusedAndWrote(..)) | Err(_) => false,
                    };
                    (!right).then(|| format!("{case}: {given:?}"))
                }));
            }
        }
    }
    for (act, request, answer) in during() {
        cases.push(Box::new(move || {
            let given = given_during(request, act);
            let right = match (&given, answer) {
                (Ok((Given::Taken, false)), While::Taken)
                | (Ok((Given::Same, false)), While::Same) => true,
                (Ok((Given::Refused(why), false)), While::Refused(words)) => why.contains(words),
                // What was written while it waited is the act's.
                (
                    Ok((Given::Refused(why) | Given::RefusedAndWrote(why, _), true)),
                    While::WaitsThenRefused(words),
                ) => why.contains(words),
                _ => false,
            };
            (!right).then(|| format!("{request} while {act:?} runs: {given:?}"))
        }));
    }
    for (act, left) in failures() {
        cases.push(Box::new(move || {
            let given = failed(act);
            (given.as_ref() != Ok(&left)).then(|| format!("{act:?} that fails: {given:?}"))
        }));
    }
    each_at_once(cases)
}

/// The words that the store refuses a commit in.
const FULL: &str = "the store's disk is full";

/// Asks each request in each state of a place that takes it, while the store
/// refuses every commit, and gives each case that comes to anything but this:
/// the asker is refused with the store's words, the place and its events
/// stand as they stood, and no act of the request ran. A member's move is no
/// case here, since its answer is an event of its own.
pub fn refused_by_the_store() -> Vec<String> {
    let mut cases: Vec<Box<dyn FnOnce() -> Option<String> + Send>> = vec![];
    for row in table().into_iter().filter(|row| row.request != "move") {
        for &of in row.of {
            for &state in row.taken.iter().filter(|state| states(of).contains(state)) {
                let request = row.request;
                cases.push(Box::new(move || {
                    let found = refused_whole(request, of, state);
                    found
                        .err()
                        .map(|why| format!("{request} of a {of:?} in {state:?}: {why}"))
                }));
            }
        }
    }
    each_at_once(cases)
}

/// How often each call that acts for a place was made: the terminal's open,
/// close and send, the merge queue's submit and take, and the place's make
/// and remove.
fn acts(world: &World) -> [usize; 7] {
    [
        world.terminal.log.count("open"),
        world.terminal.log.count("close"),
        world.terminal.log.count("send"),
        world.queue.log.count("submit"),
        world.queue.log.count("take"),
        world.place.log.count("make"),
        world.place.log.count("remove"),
    ]
}

/// Asks `request` of a place of `of` in `state` while the stores refuse every
/// commit, and says what of [`refused_by_the_store`] did not hold.
fn refused_whole(request: &str, of: Of, state: State) -> Result<(), String> {
    let (world, id) = standing(of, state)?;
    world.drive.refuse_every(Some(FULL));
    // A message is an entry of the host's own store.
    world.drives.host().refuse_every(Some(FULL));
    let (stood, ran) = (stands(&world, &id), acts(&world));
    let why = asked(&world, &world.engine, &id, of, request);
    in_the_stores_words(why.clone())?;
    let now = acts(&world);
    ensure!(now == ran, "it acted {now:?} and not {ran:?}: {why:?}");
    ensure!(
        stands(&world, &id) == stood,
        "the place stands otherwise: {why:?}"
    );
    Ok(())
}

/// Whether words say that an end is recorded, and only its close's is not.
const CLOSE_ALONE: fn(&str) -> bool =
    |why| why.contains(" ended, which is recorded, but not the end of its close: ");

/// The event that ends an act of a place.
const ACT_ENDED: &str = "v10.ExternalCallFinished";

/// Asks each request whose act runs before the store refuses its record, and
/// gives each whose asker is not refused with the store's words.
pub fn refused_after_the_act() -> Vec<String> {
    let mut cases: Vec<Box<dyn FnOnce() -> Option<String> + Send>> = vec![];
    let of_a_place = [
        ("launch", Of::Base, State::Tidied, false),
        ("retry", Of::Patch, State::Waiting, false),
        ("retry the submission", Of::Base, State::Waiting, false),
        ("take", Of::Base, State::Waiting, false),
        ("answer", Of::Patch, State::Short, false),
        ("hibernate", Of::Patch, State::Quiet, false),
        ("stop", Of::Patch, State::Quiet, true),
        ("finish", Of::Talk, State::Quiet, true),
        // The store refuses that the close is over, and takes the rest.
        ("stop", Of::Patch, State::Quiet, false),
        ("finish", Of::Talk, State::Quiet, false),
        ("retry", Of::Patch, State::Short, false),
    ];
    for (request, of, state, once_closed) in of_a_place {
        cases.push(Box::new(move || {
            let found = standing(of, state).and_then(|(world, id)| {
                if once_closed {
                    let drive = world.drive.clone();
                    let refuses = move || drive.refuse_every(Some(FULL));
                    world.terminal.during_next_close(refuses);
                } else {
                    world.drive.refuse_holding(ACT_ENDED, Some(FULL));
                }
                // A submission that landed at once would end the place's work.
                world.queue.plan_submits(vec![Plan::Hold]);
                let ran = acts(&world);
                let why = asked(&world, &world.engine, &id, of, request);
                ensure!(
                    acts(&world) != ran || request == "launch",
                    "no act ran: {why:?}"
                );
                // The stage's end stands where the store refuses the close's
                // alone.
                let ends = matches!(request, "stop" | "finish");
                ensure!(
                    !ends || why.as_deref().is_some_and(CLOSE_ALONE) != once_closed,
                    "what is recorded is not told right: {why:?}"
                );
                in_the_stores_words(why)
            });
            let found = found.err();
            found.map(|why| format!("{request} of a {of:?} in {state:?}: {why}"))
        }));
    }
    cases.push(Box::new(|| {
        let found = a_commands_close_unrecorded().err();
        found.map(|why| format!("a stop of a command's run: {why}"))
    }));
    cases.push(Box::new(|| {
        let found = a_readiness_unrecorded().err();
        found.map(|why| format!("a retry that makes its place ready: {why}"))
    }));
    for (refused, made) in [(STAGE_STARTED, 0), (ACT_ENDED, 1)] {
        cases.push(Box::new(move || {
            let found = a_commands_run_unrecorded(refused, made).err();
            found.map(|why| format!("a retry of a command's run, {refused} refused: {why}"))
        }));
    }
    each_at_once(cases)
}

/// Asks each request that ends an agent before the store refuses what comes
/// after, and gives each whose asker is not told that the agent ended.
pub fn refused_after_an_end() -> Vec<String> {
    type Case = (&'static str, fn() -> Result<(), String>);
    let cases: [Case; 6] = [
        ("a retry", a_retry_unrecorded),
        ("a stop", a_second_stop_unrecorded),
        ("a stop over a full store", a_stop_over_a_full_store),
        ("a drop of an agent let go", a_drop_of_an_agent_let_go),
        ("a stop of an agent left in a pane", a_stop_of_an_agent_left),
        ("an answer to a decision", a_decision_unrecorded),
    ];
    let of = |(name, case): Case| -> Box<dyn FnOnce() -> Option<String> + Send> {
        Box::new(move || case().err().map(|why| format!("{name}: {why}")))
    };
    each_at_once(cases.into_iter().map(of).collect())
}

/// A request refused in the words `why` says that `agent` ended, and then why
/// it was refused.
fn names_the_end(why: Option<String>, agent: &Identity) -> Result<(), String> {
    let why = why.ok_or("it was taken")?;
    ensure!(
        why.contains(&format!("the agent {agent} ended, and then: ")),
        "it does not say that {agent} ended: {why}"
    );
    Ok(())
}

/// A retry with no words of a stage whose agent is kept open for its answer.
fn a_retry_unrecorded() -> Result<(), String> {
    let (world, id) = standing(Of::Patch, State::Short)?;
    let refused = "v10.RetryRequested";
    world.drive.refuse_holding(refused, Some(FULL));
    let why = asked(&world, &world.engine, &id, Of::Patch, "retry");
    in_the_stores_words(why.clone())?;
    names_the_end(why, &World::identity("patch", "one", "code", 1))
}

/// A patch whose agent was let go to hibernate and still works.
fn let_go() -> Result<(World, PlaceId, Identity), String> {
    let (world, id) = standing(Of::Patch, State::Short)?;
    let agent = World::identity("patch", "one", "code", 1);
    world.terminal.set_state(&agent, AgentState::Working);
    world.host.advance(flume_core::KEEP_OPEN + 60);
    world.settle(&id);
    Ok((world, id, agent))
}

/// A stop of an agent that was let go to hibernate, over a store that takes
/// nothing from its close on: its hibernation stands, so the asker hears why
/// the stop of that is refused, and never that the end is recorded.
fn a_stop_over_a_full_store() -> Result<(), String> {
    let (world, id, agent) = let_go()?;
    let drive = world.drive.clone();
    let refuses = move || drive.refuse_every(Some(FULL));
    world.terminal.during_next_close(refuses);
    let why = asked(&world, &world.engine, &id, Of::Patch, "stop!");
    in_the_stores_words(why.clone())?;
    names_the_end(why, &agent)
}

/// A drop of an agent that was let go to hibernate, where the store refuses
/// how its close ended: no other write says that it ended.
fn a_drop_of_an_agent_let_go() -> Result<(), String> {
    let (world, id, agent) = let_go()?;
    world.drive.refuse_holding(ACT_ENDED, Some(FULL));
    let why = asked(&world, &world.engine, &id, Of::Patch, "drop!");
    nothing_says_the_end(why, &agent)
}

/// A stop of an agent that the terminal brought back and flume left in its
/// conversation's pane, where the store refuses how its close ended.
fn a_stop_of_an_agent_left() -> Result<(), String> {
    let world = World::new();
    let id = super::restart::brought_back_bare(&world)?;
    world.drive.refuse_holding(ACT_ENDED, Some(FULL));
    let why = asked(&world, &world.engine(), &id, Of::Talk, "stop");
    nothing_says_the_end(why, &World::identity("research", "one", "talk", 1))
}

/// The words `why` say that `agent` ended and that this was not recorded.
fn nothing_says_the_end(why: Option<String>, agent: &Identity) -> Result<(), String> {
    in_the_stores_words(why.clone())?;
    let says = format!("the agent {agent} ended, which was not recorded: ");
    ensure!(
        why.as_deref().is_some_and(|why| why.contains(&says)),
        "what is recorded is not told right: {why:?}"
    );
    Ok(())
}

/// A stop of an agent that was let go to hibernate and still works: the stop
/// is recorded, the agent ends, and the stop of its hibernation is refused.
fn a_second_stop_unrecorded() -> Result<(), String> {
    let (world, id, agent) = let_go()?;
    let drive = world.drive.clone();
    world.terminal.during_next_close(move || {
        drive.refuse_holding("v10.StopRequested", Some(FULL));
    });
    let why = asked(&world, &world.engine, &id, Of::Patch, "stop!");
    in_the_stores_words(why.clone())?;
    names_the_end(why, &agent)
}

/// An answer to a decision that stands while the stopped stage's agent runs.
fn a_decision_unrecorded() -> Result<(), String> {
    let world = World::new();
    world
        .kinds
        .set_kinds(REPOSITORY, vec![super::statecharts::decide()]);
    launched(&world.engine.launch(&launch("decide", "a", None)))?;
    let id = World::id("decide", "a");
    world.settle(&id);
    let session = "main.work#1/1";
    let place = ("decide", "a");
    super::statecharts::stops_short(&world, place, session, "Stuck.", StopKind::FoundWork)?;
    let agent = World::identity("decide", "a", session, 1);
    world.terminal.set_state(&agent, AgentState::Working);
    world.settle(&id);
    world.settle(&id);
    // A caller's watch, so the answer's own settle ends no agent.
    world.keep_watch();
    world.terminal.set_state(&agent, AgentState::Waiting);
    let refused = "v10.DecisionAnswered";
    world.drive.refuse_holding(refused, Some(FULL));
    let why = asked(&world, &world.engine, &id, Of::Chart, "decide");
    in_the_stores_words(why.clone())?;
    names_the_end(why, &agent)
}

/// A request refused in the words `why` was refused with the store's.
fn in_the_stores_words(why: Option<String>) -> Result<(), String> {
    let why = why.ok_or("it was taken")?;
    ensure!(
        why.contains(FULL),
        "it was refused without the store's words: {why}"
    );
    Ok(())
}

/// A stop of a command's run, where the store refuses its close's end alone.
fn a_commands_close_unrecorded() -> Result<(), String> {
    let world = World::new();
    let id = super::command_stages::begun_move(&world, "a")?;
    world.drive.refuse_holding(ACT_ENDED, Some(FULL));
    let answer = world.engine.stop(&id, false);
    let why = answer.refusal().map(str::to_string);
    ensure!(
        why.as_deref().is_some_and(CLOSE_ALONE),
        "what is recorded is not told right: {why:?}"
    );
    in_the_stores_words(why)
}

/// A retry whose readiness ran, where the store refuses its end.
fn a_readiness_unrecorded() -> Result<(), String> {
    let world = World::new();
    world.stands_unready(REPOSITORY, "fix");
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world.stands_ready(REPOSITORY);
    world.drive.refuse_holding(ACT_ENDED, Some(FULL));
    let id = World::id("fix", "one");
    let answer = world.engine.retry(&id, Retry::Current, None, false);
    ensure!(world.terminal.log.count("open") == 0, "an agent opened");
    in_the_stores_words(answer.refusal().map(str::to_string))
}

/// A retry of a command's run, where the store refuses each `refused`: the
/// new run's start, before which none is `made`, or what became of its open.
fn a_commands_run_unrecorded(refused: &str, made: usize) -> Result<(), String> {
    let world = World::new();
    let id = super::command_stages::begun_move(&world, "a")?;
    // The end of the first run's close is an act's too, so that run ends
    // before the store refuses one.
    let stops = made > 0;
    if stops {
        let stopped = world.engine.stop(&id, false);
        ensure!(stopped.refusal().is_none(), "the stop: {stopped:?}");
    }
    let runs = world.terminal.log.count("run");
    world.drive.refuse_holding(refused, Some(FULL));
    let answer = world.engine.retry(&id, Retry::Current, None, false);
    let now = world.terminal.log.count("run");
    ensure!(now == runs + made, "{} runs were made", now - runs);
    let ended = |why: &str| why.starts_with("the run flume:") && why.contains(" ended, and");
    ensure!(
        stops || answer.refusal().is_some_and(ended),
        "it does not say that the first run ended: {answer:?}"
    );
    in_the_stores_words(answer.refusal().map(str::to_string))
}

/// What each of `cases` answers, in their order. Each has a world of its own,
/// so several run at once.
fn each_at_once(cases: Vec<Box<dyn FnOnce() -> Option<String> + Send>>) -> Vec<String> {
    let threads = std::thread::available_parallelism().map_or(1, |each| each.get().min(8));
    let cases = Mutex::new(cases.into_iter().enumerate());
    let mut found: Vec<(usize, String)> = std::thread::scope(|scope| {
        let each: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut found = vec![];
                    loop {
                        let next = cases.lock().expect("no case holds the list").next();
                        let Some((at, case)) = next else {
                            return found;
                        };
                        found.extend(case().map(|words| (at, words)));
                    }
                })
            })
            .collect();
        each.into_iter()
            .flat_map(|thread| thread.join().expect("a case panicked"))
            .collect()
    });
    found.sort();
    found.into_iter().map(|(_, words)| words).collect()
}
