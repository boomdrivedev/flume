//! flume host stops beside an act of a place, once before the act's event is
//! written, once before the act runs and once before its end is written, and
//! starts again. Each kind of act that a place does is one row of [`ACTS`]
//! (an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated,
//! an-act-is-done-only-after-its-event-is-committed).

use super::base_places::{forecast_conflict, mend_fix, spring_mended, take, takes};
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
    vec![Scenario {
        name: "stops: each act of a place is done at most once, and its place stands as with no refusal or waits on its caller, whichever one of its writes the drive's store refuses while flume host goes on",
        cites: &["77"],
        run: each_act_whose_write_is_refused_is_done_once,
    }, Scenario {
        name: "stops: each act of a place that a stop of flume host cuts off is looked at when it comes back, done once, and leaves the place as the act with no stop does",
        cites: &["77"],
        run: each_act_cut_off_is_done_once,
    }]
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
    /// How often the outside had the act done to it.
    done: fn(&World, &PlaceId) -> usize,
}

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
        // A setup whose end is not written is run again, and may be.
        done: |world, id| {
            let fix = format!("ready {} ", id.0);
            let ran = world.place.log.of("ready");
            usize::from(ran.iter().any(|one| one.starts_with(&fix)))
        },
    },
    Act {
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
        done: |world, _| world.terminal.log.count("open"),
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
        // A remove of what is gone changes nothing, and may be made again.
        done: |world, id| usize::from(!world.place.exists(&id.0)),
    },
];

/// The words that a caller answers the fix's question in.
const ANSWER: &str = "forty-two";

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
        let due = came(&through, &id);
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

/// The act cut off at `at` is done once, and the place then comes to `due`.
fn cut_off(act: &Act, at: StopAt, due: &Came) -> Outcome {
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
    ensure_eq!(done(), 1, "how often it was done");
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
    ensure_eq!(done(), 1, "how often it was done");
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
