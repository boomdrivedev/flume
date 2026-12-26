//! flume host stops beside an act of a place, once before the act's event is
//! written, once before the act runs and once before its end is written, and
//! starts again. Each kind of act that a place does is one row of [`ACTS`]
//! (an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated,
//! an-act-is-done-only-after-its-event-is-committed).

use super::base_places::{forecast_conflict, mend_fix, spring_mended, take, takes};
use super::command_stages::{launched_update, the_move};
use super::hibernation::{closed, research, talk_of};
use super::launch_ids::fix_of;
use super::open_sessions::asking;
use super::settling::{deliver_fix, fix_begun};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::Retry;
use flume_fakes::ActKind;
use flume_fakes::{FakeAgent, Plan, StopAt, STOPS};
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "stops: a settle and a second retry of a place whose setup a retry runs start no agent and no second setup, the second retry refused, and the first starts one agent once the setup passed",
            cites: &["77"],
            run: a_settle_beside_a_retrys_setup,
        },
        Scenario {
            name: "stops: a retry's setup that still runs once the computer slept past its limit is not begun again, and a drop removes nothing beside it",
            cites: &["77"],
            run: a_setup_across_a_sleep,
        },
        Scenario {
            name: "stops: a setup that a stop cut off begins no more while its place's seams do not bind, and once they bind",
            cites: &["77"],
            run: a_cut_off_setup_with_no_seams,
        },
        Scenario {
            name: "stops: a retry of a later stage of a place whose setup failed sets the place up before it starts",
            cites: &["77"],
            run: a_retry_of_a_later_stage,
        },
        Scenario {
            name: "stops: a retry of a statechart's command in a place whose setup failed sets the place up before the command runs",
            cites: &["77"],
            run: a_retry_of_a_command,
        },
        Scenario {
            name: "stops: a drop of a place that is kept, while a retry's setup runs, has no agent started once the setup passed",
            cites: &["77"],
            run: a_drop_beside_a_retrys_setup,
        },
        Scenario {
            name: "stops: a lost conversation of a kind that starts unready opens no agent while its retry's setup runs",
            cites: &["77"],
            run: a_lost_conversation_beside_its_setup,
        },
        Scenario {
            name: "stops: a retry's setup whose end the store refuses is refused to its asker in the store's words, and the next settle runs it again",
            cites: &["77"],
            run: a_setups_end_that_the_store_refuses,
        },
        Scenario {
            name: "stops: each act of a place that a stop of flume host cuts off is looked at when it comes back, done once, or again where a repeat changes nothing, and leaves the place as the act with no stop does",
            cites: &["77"],
            run: each_act_cut_off_is_done_once,
        },
        Scenario {
            name: "stops: each act of a place is done at most once, and its place stands as with no refusal or waits on its caller, whichever one of its writes the drive's store refuses while flume host goes on",
            cites: &["77"],
            run: each_act_whose_write_is_refused_is_done_once,
        },
    ]
}

/// Who does an act again whose event stands and which never ran.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Again {
    /// flume, at the place's next settle.
    Flume,
    /// Whoever asked for it, since flume cannot tell that it never ran: the
    /// place says so and waits for them.
    ItsAsker,
}

struct Act {
    name: &'static str,
    kind: ActKind,
    /// The place, up to the act.
    before: fn(&World) -> Result<PlaceId, String>,
    /// Has flume do the act.
    act: fn(&World, &PlaceId),
    /// Asks for the act again, as whoever waits on the place does.
    ask_again: fn(&World, &PlaceId),
    again: Again,
    /// Whether a repeat of the act changes nothing. Such an act runs again,
    /// whole, where a stop left it with no recorded end.
    repeats: bool,
    /// How often the outside had the act done to it.
    done: fn(&World, &PlaceId) -> usize,
}

/// An agent opened, whose place is set up and has that end on record.
const OPENED: Act = Act {
    name: "an agent opened",
    kind: ActKind::OpenAgent,
    before: |_| Ok(World::id("fix", "one")),
    act: |world, _| {
        world.engine().launch(&fix_of("nightly-7", "one"));
    },
    ask_again: |world, id| {
        // A launch cut off before its first stage's start leaves no
        // place, and one cut off after it leaves the stage to a retry.
        world.engine().launch(&fix_of("nightly-7", "one"));
        world
            .engine()
            .retry(id, Retry::Stage("code".into()), None, false);
    },
    again: Again::ItsAsker,
    repeats: false,
    done: |world, _| world.terminal.log.count("open"),
};

const ACTS: &[Act] = &[
    Act {
        name: "a worktree made",
        kind: ActKind::CreatePlace,
        before: |_| Ok(World::id("fix", "one")),
        act: |world, _| {
            world.engine().launch(&fix_of("nightly-7", "one"));
        },
        ask_again: |world, _| {
            world.engine().launch(&fix_of("nightly-7", "one"));
        },
        again: Again::Flume,
        repeats: false,
        done: |world, _| world.place.log.count("make"),
    },
    Act {
        name: "a base place's fix set up",
        kind: ActKind::RunSetup,
        before: |world| {
            spring_mended(world, None)?;
            world.commit("main", &["README.md"]);
            forecast_conflict(world, &[])?;
            Ok(mend_fix(1))
        },
        act: |world, _| world.settle(&World::id("train", "spring")),
        ask_again: |world, _| world.settle(&World::id("train", "spring")),
        again: Again::Flume,
        repeats: true,
        done: setups,
    },
    Act {
        name: "a setup that a retry runs again",
        kind: ActKind::RunSetup,
        before: waits_on_setup,
        act: |world, id| {
            world.engine().retry(id, construct(), None, false);
        },
        ask_again: |world, id| {
            world.engine().retry(id, construct(), None, false);
        },
        again: Again::Flume,
        repeats: true,
        done: setups,
    },
    OPENED,
    Act {
        name: "an agent opened in a place whose setup failed",
        before: |world| {
            let failed = [("setup", false, "it cannot")];
            world.place.set_readiness(REPOSITORY, &failed);
            Ok(World::id("fix", "one"))
        },
        ..OPENED
    },
    Act {
        name: "an answer handed over",
        kind: ActKind::HandWords,
        before: |world| {
            let (id, _) = asking(world, "one")?;
            let code = World::identity("fix", "one", "code", 1);
            world.agent.receives_at(&code, Some(1));
            Ok(id)
        },
        act: |world, id| {
            world.engine().message(id, ANSWER);
        },
        ask_again: |world, id| {
            // The take that the stop cut off is let go once its words could
            // have been read.
            world.host.advance(flume_core::RECEIVED_WITHIN);
            world.engine().message(id, ANSWER);
        },
        again: Again::ItsAsker,
        repeats: false,
        done: |world, _| {
            let sent = world
                .terminal
                .sent_to(&World::identity("fix", "one", "code", 1));
            sent.iter().filter(|text| text.contains(ANSWER)).count()
        },
    },
    Act {
        name: "an agent hibernated",
        kind: ActKind::CloseAgent,
        before: |world| {
            let session = "s-1".to_string();
            world
                .agent
                .carry_to(FakeAgent::LOGIN, Carry::Yes { session });
            let id = research(world, "one")?;
            world.agent.set_own_work(&talk_of("one", 1), Reading::No);
            Ok(id)
        },
        act: |world, id| {
            world.engine().hibernate(id, false);
        },
        ask_again: |world, id| {
            world.engine().hibernate(id, false);
        },
        again: Again::Flume,
        repeats: false,
        done: |world, _| closed(world).len(),
    },
    Act {
        name: "a branch given to the merge queue",
        kind: ActKind::Submit,
        before: |world| {
            world.queue.plan_submits(vec![Plan::Hold]);
            let id = fix_begun(world, "one")?;
            deliver_fix(world, &id);
            Ok(id)
        },
        act: World::settle,
        ask_again: World::settle,
        again: Again::Flume,
        repeats: false,
        done: |world, _| world.queue.log.count("submit"),
    },
    Act {
        name: "a base taken in",
        kind: ActKind::TakeBase,
        before: |world| {
            world.queue.plan_takes(vec![Plan::Hold]);
            spring_mended(world, None)
        },
        act: |world, id| {
            take(world, id);
        },
        ask_again: |world, id| {
            take(world, id);
        },
        again: Again::ItsAsker,
        repeats: false,
        done: |world, _| takes(world).len(),
    },
    Act {
        name: "a dropped place removed",
        kind: ActKind::RemovePlace,
        before: |world| fix_begun(world, "one"),
        act: |world, id| {
            world.engine().drop_place(id, true);
        },
        ask_again: |world, id| {
            world.engine().drop_place(id, true);
        },
        again: Again::Flume,
        repeats: true,
        done: |world, _| world.place.log.count("remove"),
    },
];

/// The words that a caller answers the fix's question in.
const ANSWER: &str = "forty-two";

/// A change whose setup failed, so that its first stage waits on it, and
/// passes from now on.
fn waits_on_setup(world: &World) -> Result<PlaceId, String> {
    let step = |passed| [("setup", passed, "it said so")];
    world.place.set_readiness(REPOSITORY, &step(false));
    launched(&world.engine().launch(&launch("change", "plan", Some("x"))))?;
    let id = World::id("change", "plan");
    ensure_eq!(
        world.stage_state(&id, "construct"),
        Some(StageState::WaitingOnReadiness),
        "the first stage"
    );
    world.place.set_readiness(REPOSITORY, &step(true));
    Ok(id)
}

fn construct() -> Retry {
    Retry::Stage("construct".into())
}

/// Asks a retry of the stage `stage` of the place, whose setup waits at a
/// gate, and does `beside` while it runs: the place set up again once and
/// nothing opened meanwhile. It gives what the retry was answered and the
/// agents and commands opened after it.
fn beside_a_setup(
    world: &World,
    id: &PlaceId,
    stage: &str,
    beside: impl FnOnce(&World) + Send,
) -> Result<(flume_core::Answer, usize), String> {
    let began = || world.terminal.log.count("open") + world.terminal.log.count("run");
    let opened = began();
    let gate = world.place.hold_readiness();
    let pause = || std::thread::sleep(std::time::Duration::from_millis(5));
    let (during, retried) = std::thread::scope(|scope| {
        let retry = scope.spawn(|| {
            let stage = Retry::Stage(stage.to_string());
            world.engine().retry(id, stage, None, true)
        });
        while gate.waiting() == 0 && !retry.is_finished() {
            pause();
        }
        let ran = gate.waiting();
        // One that sets the place up too waits at the gate, and is told by it.
        let beside = scope.spawn(|| beside(world));
        while gate.waiting() == ran && !beside.is_finished() {
            pause();
        }
        let during = (ran, gate.waiting(), began() - opened);
        gate.open();
        (during, retry.join())
    });
    let retried = retried.map_err(|_| "the retry panicked")?;
    ensure_eq!(during, (1, 1, 0), "the setups that ran and what was opened");
    Ok((retried, began() - opened))
}

const RUNS: &str = "and nothing of the place starts or is retried before it ends";

fn a_settle_beside_a_retrys_setup(_: &()) -> Outcome {
    let world = World::new();
    let id = waits_on_setup(&world)?;
    let mut second = None;
    let (retried, opened) = beside_a_setup(&world, &id, "construct", |world| {
        world.engine().settle(Some(&id));
        second = Some(world.engine().retry(&id, construct(), None, false));
    })?;
    ensure!(retried.refusal().is_none(), "the retry: {retried:?}");
    let second = second.and_then(|answer| answer.refusal().map(str::to_string));
    let refused = second.ok_or("the second retry was taken")?;
    ensure!(refused.contains(RUNS), "the second retry: {refused}");
    ensure_eq!(setups(&world, &id), 2, "the setups of the place");
    ensure_eq!(opened, 1, "the agents opened");
    Ok(())
}

fn a_setup_across_a_sleep(_: &()) -> Outcome {
    let world = World::new();
    let id = waits_on_setup(&world)?;
    let mut second = None;
    let (_, opened) = beside_a_setup(&world, &id, "construct", |world| {
        world.host.advance(2 * 60 * 60);
        second = Some(world.engine().retry(&id, construct(), None, false));
        world.engine().drop_place(&id, true);
        second = second.take().filter(|_| world.place.exists(&id.0));
    })?;
    let second = second.ok_or("the worktree went while its setup ran")?;
    let refused = second.refusal().ok_or("the second retry was taken")?;
    ensure!(refused.contains(RUNS), "the second retry: {refused}");
    ensure_eq!(opened, 0, "the agents opened in a place that was dropped");
    Ok(())
}

fn a_cut_off_setup_with_no_seams(_: &()) -> Outcome {
    let world = World::new();
    let id = waits_on_setup(&world)?;
    world
        .drive
        .stop_beside(ActKind::RunSetup, StopAt::BeforeItsRun);
    let retry = || world.engine().retry(&id, construct(), None, false);
    ensure_eq!(halted(retry)?, STOPS, "why it ended");
    world.restart_after_a_halt();
    let begun = || {
        let events = world.drive.events();
        let setup = |event: &&Event| matches!(event, Event::ActStarted(of) if matches!(of.kind, ActKind::RunSetup));
        events.iter().filter(setup).count()
    };
    let before = begun();
    world.resolver.unbind_place("trees");
    rests(&world, &id);
    ensure_eq!(begun(), before, "the setups begun with no seams");
    world.resolver.bind_place("trees", world.place.clone());
    rests(&world, &id);
    ensure_eq!(begun(), before + 1, "the setups begun once they bind");
    ensure_eq!(world.terminal.log.count("open"), 1, "the agents opened");
    Ok(())
}

fn a_retry_of_a_later_stage(_: &()) -> Outcome {
    let world = World::new();
    let id = waits_on_setup(&world)?;
    let settle = |world: &World| world.settle(&id);
    let (retried, opened) = beside_a_setup(&world, &id, "code", settle)?;
    ensure!(retried.refusal().is_none(), "the retry: {retried:?}");
    ensure_eq!(opened, 1, "the agents opened once the place was ready");
    let code = world.stage_state(&id, "code");
    ensure!(code.is_some_and(StageState::running), "code reads {code:?}");
    Ok(())
}

fn a_retry_of_a_command(_: &()) -> Outcome {
    let world = World::new();
    let step = |passed| [("setup", passed, "it said so")];
    world.place.set_readiness(REPOSITORY, &step(false));
    let id = launched_update(&world, "a")?;
    let waits = the_move(&world, "a", 1)?.state;
    ensure_eq!(waits, StageState::WaitingOnReadiness, "the command");
    world.place.set_readiness(REPOSITORY, &step(true));
    let settle = |world: &World| world.settle(&id);
    let (retried, _) = beside_a_setup(&world, &id, "main.move#1/1", settle)?;
    ensure!(retried.refusal().is_none(), "the retry: {retried:?}");
    ensure_eq!(world.terminal.log.count("run"), 1, "the commands run");
    Ok(())
}

fn a_drop_beside_a_retrys_setup(_: &()) -> Outcome {
    let world = World::new();
    let id = waits_on_setup(&world)?;
    let holds = Holds {
        uncommitted: vec!["notes.md".into()],
        ..Holds::default()
    };
    world.place.set_holds(&id.0, holds);
    let (retried, opened) = beside_a_setup(&world, &id, "construct", |world| {
        world.engine().drop_place(&id, true);
    })?;
    ensure!(retried.refusal().is_some(), "the retry: {retried:?}");
    rests(&world, &id);
    ensure!(world.held(&id).is_some(), "the place is not kept");
    ensure_eq!(opened, 0, "the agents opened in a place that was dropped");
    ensure_eq!(world.terminal.log.count("open"), 0, "those opened after");
    Ok(())
}

/// A conversation of a kind that starts in an unready place, lost: its start
/// waits for room as the setup runs, and none opens beside it.
fn a_lost_conversation_beside_its_setup(_: &()) -> Outcome {
    let world = World::new();
    let kind = Kind {
        starts_unready: true,
        ..research_that_hibernates()
    };
    world.kinds.set_kinds(REPOSITORY, vec![kind]);
    let failed = [("setup", false, "it cannot")];
    world.place.set_readiness(REPOSITORY, &failed);
    launched(&world.engine().launch(&launch("research", "one", Some("x"))))?;
    let id = World::id("research", "one");
    rests(&world, &id);
    let stage = world.held(&id).ok_or("no place")?.stages[0].name.clone();
    world.terminal.kill(&talk_of("one", 1));
    rests(&world, &id);
    ensure_eq!(world.stage_state(&id, &stage), Some(StageState::Lost), "it");
    let settle = |world: &World| world.settle(&id);
    let (retried, opened) = beside_a_setup(&world, &id, &stage, settle)?;
    ensure!(retried.refusal().is_none(), "the retry: {retried:?}");
    ensure_eq!(opened, 1, "the agents opened once the setup ended");
    Ok(())
}

fn a_setups_end_that_the_store_refuses(_: &()) -> Outcome {
    let world = World::new();
    let id = waits_on_setup(&world)?;
    let no = "the disk is full";
    let refuses = |words| {
        world
            .drive
            .refuse_holding("v10.ReadinessStepFinished", words)
    };
    refuses(Some(no));
    let retried = world.engine().retry(&id, construct(), None, false);
    let why = retried.refusal().ok_or("the retry was taken")?;
    ensure!(why.contains(no), "the retry's refusal: {why}");
    ensure_eq!(world.terminal.log.count("open"), 0, "the agents opened");
    refuses(None);
    world.settle(&id);
    ensure_eq!(setups(&world, &id), 3, "the setups of the place");
    ensure_eq!(
        world.terminal.log.count("open"),
        1,
        "the agents opened after"
    );
    Ok(())
}

/// How often the setup of the place at `id` ran.
fn setups(world: &World, id: &PlaceId) -> usize {
    let of_place = format!("ready {} ", id.0);
    let ran = world.place.log.of("ready");
    ran.iter().filter(|one| one.starts_with(&of_place)).count()
}

/// What a place comes to that a stop may not change.
type Came = (
    Option<Phase>,
    Vec<StageState>,
    Vec<String>,
    bool,
    bool,
    bool,
);

fn came(world: &World, id: &PlaceId) -> Came {
    let held = world.held(id);
    let held = held.as_ref();
    (
        held.map(|held| held.phase.clone()),
        held.map_or(vec![], |held| {
            held.stages.iter().map(|stage| stage.state).collect()
        }),
        held.map_or(vec![], |held| {
            let over = held.ends.iter();
            over.filter(|end| matches!(end.of, EndOf::Over { .. }))
                .map(|end| format!("{:?}", end.of))
                .collect()
        }),
        held.is_some_and(|held| held.submission.id.is_some()),
        held.is_some_and(|held| held.take.id.is_some()),
        world.place.exists(&id.0),
    )
}

fn each_act_cut_off_is_done_once(_: &()) -> Outcome {
    let mut failed = vec![];
    for act in ACTS {
        let through = World::new();
        let id = (act.before)(&through).map_err(|why| format!("{}: {why}", act.name))?;
        let already = (act.done)(&through, &id);
        (act.act)(&through, &id);
        rests(&through, &id);
        let due = (came(&through, &id), setups(&through, &id));
        if (act.done)(&through, &id) != already + 1 {
            let done = (act.done)(&through, &id) - already;
            failed.push(format!("{}, with no stop: done {done} times", act.name));
        }
        for at in [
            StopAt::BeforeItsEvent,
            StopAt::BeforeItsRun,
            StopAt::BeforeItsEnd,
        ] {
            if let Err(why) = cut_off(act, at, &due) {
                failed.push(format!("{}, stopped {at:?}: {why}", act.name));
            }
        }
    }
    ensure!(failed.is_empty(), "{}", failed.join("\n"));
    Ok(())
}

/// The act cut off at `at` is done once, or a second time where it repeats
/// and ran with no recorded end. The place then comes to `due`, and
/// flume by itself sets it up no more often than the `set_up` times of the
/// act with no stop, since a setup with a recorded end never runs again.
fn cut_off(act: &Act, at: StopAt, (due, set_up): &(Came, usize)) -> Outcome {
    let world = World::new();
    let id = (act.before)(&world)?;
    let already = (act.done)(&world, &id);
    let done = || (act.done)(&world, &id) - already;
    world.drive.stop_beside(act.kind.clone(), at);
    ensure_eq!(halted(|| (act.act)(&world, &id))?, STOPS, "why it ended");
    let ran = usize::from(at == StopAt::BeforeItsEnd);
    ensure_eq!(done(), ran, "how often it was done before the stop");
    world.restart_after_a_halt();
    rests(&world, &id);
    let again = usize::from(act.repeats && at == StopAt::BeforeItsEnd);
    let ran = setups(&world, &id);
    if !matches!(act.kind, ActKind::RunSetup) {
        ensure!(ran <= *set_up, "it was set up {ran} times by itself");
    }
    let asked = match at {
        StopAt::BeforeItsEvent => done() == 0,
        StopAt::BeforeItsRun => act.again == Again::ItsAsker,
        StopAt::BeforeItsEnd => false,
    };
    if asked {
        ensure_eq!(done(), 0, "how often flume did it with nobody asking");
        (act.ask_again)(&world, &id);
        rests(&world, &id);
    }
    ensure_eq!(done(), 1 + again, "how often it was done");
    ensure_eq!(came(&world, &id), *due, "the place");
    Ok(())
}

fn each_act_whose_write_is_refused_is_done_once(_: &()) -> Outcome {
    let mut failed = vec![];
    for act in ACTS {
        let through = World::new();
        let id = (act.before)(&through).map_err(|why| format!("{}: {why}", act.name))?;
        (act.act)(&through, &id);
        rests(&through, &id);
        let due = came(&through, &id);
        for write in 0.. {
            ensure!(write < 100, "{} never stops writing", act.name);
            match refused_at(act, write, &due) {
                Ok(true) => {}
                Ok(false) => break,
                Err(why) => failed.push(format!("{}, its write {write}: {why}", act.name)),
            }
        }
    }
    ensure!(failed.is_empty(), "{}", failed.join("\n"));
    Ok(())
}

/// The act is done once and the place stands as `due` says, or its caller is
/// waited for, though the drive's store refuses the one of its writes that
/// `write` come before. Whether the
/// act came to that write.
fn refused_at(act: &Act, write: usize, due: &Came) -> Result<bool, String> {
    let world = World::new();
    let id = (act.before)(&world)?;
    let already = (act.done)(&world, &id);
    let done = || (act.done)(&world, &id) - already;
    world.drive.refuse_after(write, Some("the disk is full"));
    (act.act)(&world, &id);
    if world.drive.refuse_after(0, None) {
        return Ok(false);
    }
    rests(&world, &id);
    if done() == 0 {
        (act.ask_again)(&world, &id);
        rests(&world, &id);
    }
    if done() == 0 {
        // The refusal of a base place's fix is held on the base place, whose
        // caller answers it.
        let spring = world.held(&World::id("train", "spring"));
        let waits = spring.is_some_and(|held| held.submission.waiting.is_some());
        ensure!(waits, "it was not done, and nobody is waited for");
        return Ok(true);
    }
    let again = act.repeats && done() == 2;
    ensure!(done() == 1 || again, "it was done {} times", done());
    // An act whose end was refused is no act of a stop: its stage, its submit
    // or its take waits for the act's limit, which a queue alone counts.
    let stands = |of: &Came| (of.0.clone(), of.2.clone(), of.5);
    ensure_eq!(stands(&came(&world, &id)), stands(due), "the place");
    Ok(true)
}

/// Settles until nothing of the place moves.
fn rests(world: &World, id: &PlaceId) {
    for _ in 0..3 {
        world.engine().settle(Some(id));
        world.host.advance(1);
    }
}
