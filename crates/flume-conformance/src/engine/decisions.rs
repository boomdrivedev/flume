//! How flume decides each change of a place, over the fakes: which launches
//! and writes a store refuses, which places a host acts for, what time an
//! end has, and the events that stand before and after each act. Each
//! scenario reads the events that the stores hold and what the fakes were
//! asked
//! (the-state-of-each-thing-comes-from-its-events-and-one-function-decides-it,
//! an-act-is-done-only-after-its-event-is-committed).

use super::live_controls::{answer as answer_controls, ask, control};
use super::question_moves::{
    answered_not_done, asking_key, fix_asking, fix_lost, make, make_on, question, store_id,
};
use super::settling::{deliver_fix, fix_begun};
use super::world::*;
use crate::scenario::sample_held;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Retry, RECIPIENT_VARIABLE};
use flume_fakes::{CallType, FakeDriveStore, Plan, StopAt, STOPS};
use flume_seams::*;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "decisions: a launch on a drive whose store takes versions 1 to 9 alone is refused naming the drive and version 10, nothing is made, and a launch on another drive makes its place",
            cites: &["7", "30", "102"],
            run: a_launch_on_a_store_that_is_behind,
        },
        Scenario {
            name: "decisions: a drop of a place whose drive's store no longer takes version 10 is refused naming the drive and the version, writes nothing and closes no agent, and a place of another drive is dropped",
            cites: &["7", "30", "102"],
            run: a_write_to_a_store_that_is_behind,
        },
        Scenario {
            name: "decisions: a host reads the events of the places that another host made on its drive, and does no act, writes no event and counts no run of them",
            cites: &["102"],
            run: two_hosts_on_one_drive,
        },
        Scenario {
            name: "decisions: a move and a live control of an ended place are answered once, by the host that registered it, also after it let the place go, and a host that never registered it writes nothing",
            cites: &["102"],
            run: an_ended_place_of_another_host,
        },
        Scenario {
            name: "decisions: a launch that names recipients and not where they come from, or a base and not where it was read, is refused naming the fact, and no store holds an event of it",
            cites: &["75", "103"],
            run: a_launch_that_lacks_a_source,
        },
        Scenario {
            name: "decisions: a run's end that a settle reads at one second and writes at a later one has the time of the write, in the event and in the place's state",
            cites: &["75", "103"],
            run: an_end_read_earlier_in_a_pass,
        },
        Scenario {
            name: "decisions: a fix dropped while the merge queue takes its branch holds that act's end after the place's end, and is removed only after it",
            cites: &["77"],
            run: a_drop_during_an_act,
        },
        Scenario {
            name: "decisions: the start of a run and the start of its agent's open stand in the store before the terminal is asked, and the open's end after it",
            cites: &["30", "48", "102"],
            run: a_start_of_an_agent,
        },
        Scenario {
            name: "decisions: the start of a remove stands in the store before the worktree is asked to go",
            cites: &["66", "81"],
            run: a_remove_starts_by_its_event,
        },
        Scenario {
            name: "decisions: a remove that is refused ends failed with the words of the refusal, and the place stands",
            cites: &["66", "81"],
            run: a_teardown_that_is_refused,
        },
        Scenario {
            name: "decisions: a remove refused once and tried again is two acts, the first failed and the second done",
            cites: &["62", "66", "76", "81"],
            run: a_remove_tried_again,
        },
        Scenario {
            name: "decisions: a launch registers its place with its drive before the drive's store holds the launch, and lets go of it once the place's end stands in that store and its folder went, while an end that nobody confirmed is still found",
            cites: &["66", "81"],
            run: a_registration_around_a_place,
        },
        Scenario {
            name: "decisions: a launch that the drive's store refused is let go of at once, and one that a stop cut off between the two stores at flume host's next start",
            cites: &["7"],
            run: a_registration_with_no_launch,
        },
        Scenario {
            name: "decisions: an agent's open that a stop cut off is not made again by itself, its place waits on its caller, and a retry opens one agent",
            cites: &["77"],
            run: an_open_that_may_have_run,
        },
        Scenario {
            name: "decisions: a second place's agent, started while flume runs in the environment of the first's, is given its own place's address",
            cites: &["161", "32", "56"],
            run: two_starts_of_two_places,
        },
    ]
}

/// A drive that an attachment of the host names.
const ATTACHED: &str = "drv-a";

/// The versions that a store which is behind takes.
const BEHIND: std::ops::RangeInclusive<u32> = 1..=9;

const ACT_STARTED: &str = "v10.ExternalCallStarted";
const ACT_ENDED: &str = "v10.ExternalCallFinished";
const PLACE_ENDED: &str = "v10.PlaceEnded";
const PLACE_REMOVED: &str = "v10.WorktreeRemoved";
const PLACE_LAUNCHED: &str = "v10.PlaceLaunched";
const REGISTERED: &str = "v1.PlaceRegistered";
const UNREGISTERED: &str = "v1.PlaceUnregistered";
const STAGE_ENDED: &str = "v10.StageEnded";
const STAGE_STARTED: &str = "v10.StageStarted";

/// The words that the worktree's teardown refuses in.
const REFUSED: &str = "the stop step exited 7";

/// An act as its events say it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Did {
    id: String,
    /// Its result and its words, or none while no end of it stands.
    ended: Option<(String, String)>,
}

fn text(event: &Event, field: &str) -> String {
    event.args()[field].as_str().unwrap_or_default().to_string()
}

/// Each act of `kind` that `events` begin, in order.
fn acts(events: &[Event], kind: &str) -> Vec<Did> {
    let begun = events
        .iter()
        .filter(|event| event.name() == ACT_STARTED && text(event, "call_type") == kind);
    begun
        .map(|event| {
            let id = text(event, "call_id");
            let end = events
                .iter()
                .find(|event| event.name() == ACT_ENDED && text(event, "call_id") == id);
            Did {
                ended: end.map(|end| {
                    let words = end.args()["external_message"]["text"].clone();
                    (
                        text(end, "outcome"),
                        words.as_str().unwrap_or_default().to_string(),
                    )
                }),
                id,
            }
        })
        .collect()
}

/// Where the one event that `of` picks stands among `events`.
fn one_at(events: &[Event], what: &str, of: impl Fn(&Event) -> bool) -> Result<usize, String> {
    let at: Vec<usize> = (0..events.len()).filter(|at| of(&events[*at])).collect();
    match at[..] {
        [one] => Ok(one),
        _ => Err(format!("{} events are {what}, not one", at.len())),
    }
}

/// Waits, for 10 seconds of the test's own, until `so`.
pub(super) fn until(what: &str, so: impl Fn() -> bool) -> Outcome {
    let began = Instant::now();
    while !so() {
        ensure!(
            began.elapsed() < Duration::from_secs(10),
            "it never came to this: {what}"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    Ok(())
}

/// What the terminal, the worktrees and the merge queue were asked to change.
fn asked(world: &World) -> Vec<(&'static str, usize)> {
    vec![
        ("open", world.terminal.log.count("open")),
        ("close", world.terminal.log.count("close")),
        ("make", world.place.log.count("make")),
        ("remove", world.place.log.count("remove")),
        ("submit", world.queue.log.count("submit")),
    ]
}

/// A world whose host serves [`ATTACHED`] beside `local`, with its store.
fn attached() -> (World, Arc<FakeDriveStore>) {
    let world = World::new();
    world.host.set_attached_drives(&[ATTACHED]);
    let store = world.drives.open(ATTACHED);
    (world, store)
}

/// A launch of the fix `name` on [`ATTACHED`].
fn on_attached(name: &str) -> Launch {
    Launch {
        drive: Some(ATTACHED.into()),
        ..launch("fix", name, Some("x"))
    }
}

/// `why` says that the store of [`ATTACHED`] does not take version 10.
fn says_it_is_behind(why: &str) -> Outcome {
    ensure!(
        why.contains(ATTACHED) && why.contains("does not take version 10 of flume's events"),
        "the refusal does not name the drive and the version: {why}"
    );
    Ok(())
}

/// drive-stores' "A store that is behind".
fn a_launch_on_a_store_that_is_behind(_: &()) -> Outcome {
    let (world, store) = attached();
    store.speak(&BEHIND.collect::<Vec<_>>());
    let recorded = world.drives.host().records().len();

    let why = refused(&world.engine.launch(&on_attached("one")))?;
    says_it_is_behind(&why)?;
    ensure!(store.events().is_empty(), "the store holds an event");
    ensure_eq!(
        world.drives.host().records().len(),
        recorded,
        "the events of the store of the host"
    );
    ensure!(
        world.held(&World::id("fix", "one")).is_none(),
        "a place stands"
    );
    ensure!(
        asked(&world).iter().all(|(_, times)| *times == 0),
        "something was made: {:?}",
        asked(&world)
    );

    let other = fix_begun(&world, "two")?;
    ensure_eq!(
        world.stage_state(&other, "code"),
        Some(StageState::Begun),
        "the code stage of the other drive's place"
    );
    Ok(())
}

/// drive-stores' "each write of a place" on a store that is behind.
fn a_write_to_a_store_that_is_behind(_: &()) -> Outcome {
    let (world, store) = attached();
    launched(&world.engine.launch(&on_attached("one")))?;
    let one = World::id("fix", "one");
    world.settle(&one);
    let two = fix_begun(&world, "two")?;
    store.speak(&BEHIND.collect::<Vec<_>>());
    let (events, before) = (store.events(), asked(&world));

    let why = refused(&world.engine.drop_place(&one, true))?;
    says_it_is_behind(&why)?;
    ensure_eq!(store.events(), events, "the events of the store behind");
    ensure_eq!(asked(&world), before, "what the drop asked of the outside");

    let dropped = world.engine.drop_place(&two, true);
    ensure!(dropped.refusal().is_none(), "the other drop: {dropped:?}");
    ensure!(
        !world.place.exists(&two.0),
        "the other drive's place was not removed"
    );
    Ok(())
}

/// place-decisions' "A host acts only for the places that it registered".
fn two_hosts_on_one_drive(_: &()) -> Outcome {
    // The first host has an agent at work, a stop-short that a member
    // answers, and an open that a stop cut off.
    let first = World::new();
    fix_begun(&first, "runs")?;
    let asks = fix_asking(&first, "asks")?;
    let made = make_on(&first, &asks, &asking_key().to_string(), "drop", None, 1)?;
    first
        .drive
        .stop_beside(CallType::OpenAgent, StopAt::BeforeItsRun);
    let cut = halted(|| first.engine().launch(&launch("fix", "cut", Some("x"))))?;
    ensure_eq!(cut, STOPS, "why the launch ended");
    let theirs = first.drive.events();
    ensure!(
        acts(&theirs, "open_agent")
            .iter()
            .any(|act| act.ended.is_none()),
        "the first host left no open act"
    );

    // The second has room for one agent, and gets those events by its sync.
    let second = World::new();
    second.host.set_bound(Some(1));
    // Each fake host numbers its secrets, of which each id is made, from 1.
    // The second's go on past the first's, so no id of theirs is one.
    for _ in 0..10_000 {
        second.host.secret();
    }
    second.drive.commit_as_another_host(&theirs);
    second.engine().end_acts_left();
    second.engine().settle(None);
    let done = second.engine().answer_moves(LOCAL_DRIVE, None)?;
    second.engine().settle(None);
    ensure_eq!(done.left, vec![made], "the moves left to the first host");
    ensure_eq!(
        second.drive.events(),
        theirs,
        "the events after the second host's settles"
    );
    ensure!(
        asked(&second).iter().all(|(_, times)| *times == 0),
        "the second host acted: {:?}",
        asked(&second)
    );

    // Its one room is free, whatever runs on the first.
    let own = fix_begun(&second, "own")?;
    ensure_eq!(
        second.stage_state(&own, "code"),
        Some(StageState::Begun),
        "the second host's own code stage"
    );
    let of_first: Vec<&str> = theirs.iter().filter_map(Event::place).collect();
    ensure!(
        second.drive.events()[theirs.len()..]
            .iter()
            .filter_map(Event::place)
            .all(|place| !of_first.contains(&place)),
        "the second host wrote an event of a place of the first"
    );
    Ok(())
}

/// The hosts of one drive, and a place of the first whose work is over: the
/// second leaves its move and its control to the first, which answers each
/// once, though it registers the place no more.
fn an_ended_place_of_another_host(_: &()) -> Outcome {
    let first = World::new();
    let id = fix_lost(&first, "one")?;
    let place = store_id(&first, &id)?;
    let asked = question(&first, &id, "wait/lost/code/")?;
    let dropped = first.engine().drop_place(&id, true);
    ensure!(dropped.refusal().is_none(), "the drop: {dropped:?}");
    first.engine().settle(None);
    first.confirm_all();
    first.engine().settle(None);
    ensure!(
        first
            .drives
            .host()
            .records()
            .iter()
            .any(|record| matches!(record, host_store::Event::PlaceUnregistered(of) if *of.place == place)),
        "the first host did not let the place go"
    );
    let made = make(&first, &place, &asked.id, "retry", None, 1)?;
    let reprioritise = ControlActFacts::Reprioritise {
        place: place.clone(),
        priority: 5,
    };
    let controlled = control("ctl-priority", reprioritise);
    ask(&first.drive, &[&controlled])?;
    let theirs = first.drive.events();

    let second = World::new();
    second.drive.commit_as_another_host(&theirs);
    for _ in 0..2 {
        let moves = second.engine().answer_moves(LOCAL_DRIVE, None)?;
        ensure_eq!(moves.left, vec![made.clone()], "the moves left");
        let controls = answer_controls(&second, LOCAL_DRIVE)?;
        ensure_eq!(
            controls.left,
            vec![controlled.id.clone()],
            "the controls left"
        );
    }
    ensure_eq!(second.drive.events(), theirs, "the second host's events");

    for _ in 0..2 {
        first.engine().answer_moves(LOCAL_DRIVE, None)?;
        answer_controls(&first, LOCAL_DRIVE)?;
    }
    answered_not_done(&first, &made, &["is over"])?;
    let events = first.drive.events();
    let answers = &events[theirs.len()..];
    let names: Vec<&str> = answers.iter().map(Event::name).collect();
    ensure_eq!(
        names,
        vec!["v1.MoveAnswered", "v1.LiveControlAnswered"],
        "the first host's answers"
    );
    let controls = first.drive.controls()?;
    ensure!(
        controls[0].answers.iter().all(|answer| !answer.done),
        "the control was done: {controls:?}"
    );

    // The answers reach the second, which has nothing left to leave.
    second.drive.commit_as_another_host(answers);
    let moves = second.engine().answer_moves(LOCAL_DRIVE, None)?;
    let controls = answer_controls(&second, LOCAL_DRIVE)?;
    ensure!(
        moves.left.is_empty() && controls.left.is_empty(),
        "left: {moves:?}, {controls:?}"
    );
    ensure_eq!(second.drive.events(), events, "the second host's events");
    Ok(())
}

/// place-decisions' "A launch that lacks a source".
fn a_launch_that_lacks_a_source(_: &()) -> Outcome {
    let id = World::id("fix", "one");
    let whole = sample_held(&id, REPOSITORY);
    World::new().engine.create(&whole)?;

    let mut no_recipients_source = whole.clone();
    no_recipients_source.place.recipients = vec!["ops".into()];
    no_recipients_source.place.recipients_from = None;
    let mut no_base_source = whole;
    no_base_source.place.base_from = None;
    for (held, fact) in [
        (no_recipients_source, "where its recipients come from"),
        (no_base_source, "where its base was read"),
    ] {
        let world = World::new();
        let why = match world.engine.create(&held) {
            Ok(_) => return Err(format!("a launch that does not say {fact} was taken")),
            Err(why) => why,
        };
        ensure!(why.contains(fact), "the refusal does not say {fact}: {why}");
        ensure!(
            world.drive.events().is_empty() && world.drives.host().records().is_empty(),
            "a store holds an event of the launch that does not say {fact}"
        );
        ensure!(world.held(&id).is_none(), "a place stands");
    }
    Ok(())
}

/// place-decisions' "An end read earlier in a pass": the settle reads that
/// the fix delivered, closes its agent, which takes 7 seconds, and writes the
/// run's end, whose time is the write's.
fn an_end_read_earlier_in_a_pass(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_begun(&world, "one")?;
    deliver_fix(&world, &id);
    world.host.advance(5);
    let read = rfc3339_of(world.host.now());
    let host = world.host.clone();
    world.terminal.during_next_close(move || host.advance(7));
    world.settle(&id);
    ensure!(
        rfc3339_of(world.host.now()) > read,
        "no time went by as the agent closed"
    );

    let events = world.drive.events();
    let end = one_at(&events, "the run's end", |event| {
        event.name() == STAGE_ENDED
    })?;
    let at = text(&events[end], "at");
    ensure!(
        at > read && at <= rfc3339_of(world.host.now()),
        "the run's end was read at {read} and written at {at}"
    );
    let held = world.held(&id).ok_or("the place holds no state")?;
    let given = held.stages.iter().find(|stage| stage.name == "code");
    ensure_eq!(
        given.and_then(|stage| stage.since).map(rfc3339_of),
        Some(at),
        "since when the place's state gives the stage as it ended"
    );
    Ok(())
}

/// place-decisions' "A drop during an act".
fn a_drop_during_an_act(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_begun(&world, "one")?;
    // A caller keeps watch, so a drop settles nothing first.
    world.engine().settle_every(60);
    deliver_fix(&world, &id);
    let gate = world.queue.hold_submits();
    let holds = |name: &str| {
        let events = world.drive.events();
        events.iter().any(|event| event.name() == name)
    };
    let during = std::thread::scope(|scope| {
        let submits = scope.spawn(|| world.settle(&id));
        let held = until("the merge queue is asked", || gate.waiting() == 1);
        let drops = scope.spawn(|| world.engine().drop_place(&id, true));
        let ended = held.and_then(|()| until("the drop is written", || holds(PLACE_ENDED)));
        // A removal that did not wait for the act has time to come here.
        std::thread::sleep(Duration::from_millis(200));
        let removed = world.place.log.count("remove");
        let open = acts(&world.drive.events(), "submit");
        gate.open();
        submits.join().map_err(|_| "the settle panicked")?;
        let dropped = drops.join().map_err(|_| "the drop panicked")?;
        ended?;
        ensure!(dropped.refusal().is_none(), "the drop: {dropped:?}");
        Ok::<_, String>((removed, open))
    })?;
    let (removed, open) = during;
    ensure_eq!(removed, 0, "the removes while the act ran");
    ensure!(
        open.len() == 1 && open[0].ended.is_none(),
        "the submit was not open as the place was dropped: {open:?}"
    );
    world.settle(&id);

    let events = world.drive.events();
    let ended = one_at(&events, "the place's end", |event| {
        event.name() == PLACE_ENDED
    })?;
    let act = one_at(&events, "the submit's end", |event| {
        event.name() == ACT_ENDED && text(event, "call_id") == open[0].id
    })?;
    let gone = one_at(&events, "the place's removal", |event| {
        event.name() == PLACE_REMOVED
    })?;
    ensure!(
        ended < act && act < gone,
        "the place's end, the act's end and the removal stand at {ended}, {act} and {gone}"
    );
    ensure_eq!(world.place.log.count("remove"), 1, "the removes");
    Ok(())
}

/// place-decisions' "A start of an agent".
fn a_start_of_an_agent(_: &()) -> Outcome {
    let world = World::new();
    let seen: Arc<Mutex<Vec<Event>>> = Arc::default();
    let (drive, at_open) = (world.drive.clone(), seen.clone());
    world.terminal.before_next_open(move || {
        *at_open.lock().expect("the events") = drive.events();
    });
    fix_begun(&world, "one")?;
    let seen = seen.lock().expect("the events").clone();
    one_at(
        &seen,
        "the run's start, as the terminal is asked",
        |event| event.name() == STAGE_STARTED,
    )?;
    let opening = acts(&seen, "open_agent");
    ensure!(
        opening.len() == 1 && opening[0].ended.is_none(),
        "the open's act as the terminal is asked: {opening:?}"
    );
    let opened = acts(&world.drive.events(), "open_agent");
    ensure_eq!(opened.len(), 1, "the acts that open an agent");
    ensure_eq!(opened[0].id, opening[0].id, "the act that ended");
    ensure_eq!(
        opened[0].ended.as_ref().map(|(result, _)| result.as_str()),
        Some("done"),
        "how the open ended"
    );
    Ok(())
}

/// place-decisions' "Each act has an event before it and one after it", of a
/// remove.
fn a_remove_starts_by_its_event(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let gate = world.place.hold_removals();
    let during = std::thread::scope(|scope| {
        let drops = scope.spawn(|| world.engine().drop_place(&id, true));
        let held = until("the worktree is asked to go", || gate.waiting() == 1);
        let during = acts(&world.drive.events(), "remove_worktree");
        gate.open();
        let dropped = drops.join().map_err(|_| "the drop panicked")?;
        held?;
        ensure!(dropped.refusal().is_none(), "the drop: {dropped:?}");
        Ok::<_, String>(during)
    })?;
    ensure!(
        during.len() == 1 && during[0].ended.is_none(),
        "the remove's act as the worktree is asked to go: {during:?}"
    );
    let after = acts(&world.drive.events(), "remove_worktree");
    ensure_eq!(
        after,
        vec![Did {
            id: during[0].id.clone(),
            ended: Some(("done".into(), String::new())),
        }],
        "the remove's act once the worktree went"
    );
    Ok(())
}

/// place-decisions' "A teardown that is refused".
fn a_teardown_that_is_refused(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    world.place.fail_teardown(&id.0, "stop", REFUSED);
    world.engine.drop_place(&id, true);
    ensure!(world.place.exists(&id.0), "the place went");
    ensure!(world.held(&id).is_some(), "no place is held");
    let removes = acts(&world.drive.events(), "remove_worktree");
    let Some(Did {
        ended: Some((result, words)),
        ..
    }) = removes.first()
    else {
        return Err(format!("no remove ended: {removes:?}"));
    };
    ensure_eq!(result.as_str(), "failed", "how the remove ended");
    ensure!(
        words.contains(REFUSED),
        "the remove's end does not say the refusal: {words}"
    );
    Ok(())
}

/// place-decisions' "A remove tried again".
fn a_remove_tried_again(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    world.place.fail_teardown(&id.0, "stop", REFUSED);
    world.engine.drop_place(&id, true);
    let first = acts(&world.drive.events(), "remove_worktree");
    world.place.mend_teardown(&id.0);
    world.settle(&id);
    ensure!(!world.place.exists(&id.0), "the place stands");
    let both = acts(&world.drive.events(), "remove_worktree");
    let results: Vec<_> = both
        .iter()
        .map(|act| act.ended.as_ref().map(|(result, _)| result.as_str()))
        .collect();
    ensure_eq!(
        results,
        vec![Some("failed"), Some("done")],
        format!("how the removes ended: {both:?}")
    );
    ensure!(both[0].id != both[1].id, "the two tries are one act");
    ensure_eq!(both[..1], first[..], "the first act after the second");
    Ok(())
}

/// The events of the computer's own store that register a place or let go of
/// one, each by its name.
fn registrations(world: &World) -> Vec<String> {
    let records = world.drives.host().records().into_iter();
    let names = records.map(|event| event.name().to_string());
    names
        .filter(|name| [REGISTERED, UNREGISTERED].contains(&name.as_str()))
        .collect()
}

fn a_registration_around_a_place(_: &()) -> Outcome {
    let world = World::new();
    let at_launch = Arc::new(Mutex::new(None));
    {
        let (seen, drives) = (at_launch.clone(), world.drives.clone());
        world.drive.before_next_commit(move || {
            let registered = drives.host().records().into_iter().find_map(|event| {
                (event.name() == REGISTERED).then(|| event.args()["drive_id"].clone())
            });
            let launched = drives.local().events().len();
            *seen.lock().expect("what the launch met") = Some((registered, launched));
        });
    }
    let id = fix_begun(&world, "one")?;
    ensure_eq!(
        at_launch.lock().expect("what the launch met").take(),
        Some((Some(LOCAL_DRIVE.into()), 0)),
        "the registration's drive and the drive's events before the launch"
    );
    ensure_eq!(
        world.drive.events().first().map(Event::name),
        Some(PLACE_LAUNCHED),
        "the drive's first event"
    );

    let folder = world.store.files.folder(&id);
    let made = format!("{folder}/made.jsonl");
    ensure!(world.store.file(&made).is_some(), "no folder of the place");
    let at_the_end = Arc::new(Mutex::new(None));
    {
        let (seen, id) = (at_the_end.clone(), id.clone());
        let (place, files) = (world.place.clone(), world.store.files.clone());
        let drive = world.drive.clone();
        world
            .drives
            .host()
            .before_next_record(UNREGISTERED, move || {
                let ended = drive
                    .events()
                    .iter()
                    .any(|event| event.name() == PLACE_ENDED);
                let stands = (ended, place.exists(&id.0), files.file(&made).is_some());
                *seen.lock().expect("what the end met") = Some(stands);
            });
    }
    // The first remove is refused until the caller has read the drop's end,
    // so no end that waits keeps the place after the second.
    world.place.fail_teardown(&id.0, "stop", REFUSED);
    let dropped = world.engine().drop_place(&id, true);
    ensure!(dropped.refusal().is_none(), "the drop: {dropped:?}");
    world.reads(CALLER);
    ensure_eq!(registrations(&world), [REGISTERED], "while it is kept");
    world.place.mend_teardown(&id.0);
    world.settle(&id);
    ensure_eq!(
        at_the_end.lock().expect("what the end met").take(),
        Some((true, false, false)),
        "whether the place's end, its worktree and its folder stand when it is let go of"
    );
    ensure_eq!(
        registrations(&world),
        [REGISTERED, UNREGISTERED],
        "the registrations"
    );
    let removes = acts(&world.drive.events(), "remove_worktree");
    let ends: Vec<_> = removes
        .iter()
        .map(|act| act.ended.as_ref().map(|(outcome, _)| outcome.as_str()))
        .collect();
    let (last, before) = ends.split_last().ok_or("no remove began")?;
    ensure!(
        *last == Some("done") && before.iter().all(|end| *end == Some("failed")),
        "how the removes ended: {ends:?}"
    );

    // The end of another drop waits for its caller through a start of flume
    // host, whatever this computer registers by then.
    let two = fix_begun(&world, "two")?;
    let dropped = world.engine().drop_place(&two, true);
    ensure!(dropped.refusal().is_none(), "the second drop: {dropped:?}");
    world.restart();
    world.engine().let_go_left(LOCAL_DRIVE);
    world.engine().settle(None);
    let waits = format!("{:?}", world.engine().inbox(CALLER, None, false));
    ensure!(
        waits.contains("fix--two") && waits.contains("over/dropped"),
        "the end that nobody confirmed: {waits}"
    );
    Ok(())
}

fn a_registration_with_no_launch(_: &()) -> Outcome {
    let world = World::new();
    let no = "the disk is full";
    world.drive.refuse_holding(PLACE_LAUNCHED, Some(no));
    let why = refused(&world.engine().launch(&launch("fix", "one", Some("x"))))?;
    ensure!(why.contains(no), "the launch's refusal: {why}");
    let gone = [REGISTERED, UNREGISTERED];
    ensure_eq!(registrations(&world), gone, "after the refusal");

    let world = World::new();
    world
        .drive
        .before_next_commit(|| Halted::end("flume host stops between the stores"));
    let cut = halted(|| world.engine().launch(&launch("fix", "one", Some("x"))));
    ensure!(cut.is_ok(), "the launch was not cut off: {cut:?}");
    ensure_eq!(registrations(&world), [REGISTERED], "after the stop");
    world.restart();
    world.engine().let_go_left(LOCAL_DRIVE);
    ensure_eq!(registrations(&world), gone, "after flume host's next start");
    ensure_eq!(world.drive.events().len(), 0, "the drive's events");
    ensure_eq!(world.place.log.count("make"), 0, "the worktrees made");
    Ok(())
}

/// place-decisions' "An open that may have run".
fn an_open_that_may_have_run(_: &()) -> Outcome {
    let world = World::new();
    // A launch that is cut off leaves no place, so a retry opens the agent.
    let id = fix_begun(&world, "one")?;
    let opened = world.terminal.log.count("open");
    world.terminal.set_state(
        &World::identity("fix", "one", "code", 1),
        AgentState::Stopped,
    );
    world.settle(&id);
    world
        .drive
        .stop_beside(CallType::OpenAgent, StopAt::BeforeItsRun);
    let cut = halted(|| {
        world
            .engine()
            .retry(&id, Retry::Stage("code".into()), None, false)
    })?;
    ensure_eq!(cut, STOPS, "why the retry ended");
    world.restart_after_a_halt();
    for _ in 0..3 {
        world.settle(&id);
        world.host.advance(1);
    }
    ensure_eq!(world.terminal.log.count("open"), opened, "opens by itself");
    ensure!(
        world.status(&id)?.waits_on.is_some(),
        "the place does not say that it waits on its caller"
    );
    let retried = world
        .engine()
        .retry(&id, Retry::Stage("code".into()), None, false);
    ensure!(retried.refusal().is_none(), "the retry: {retried:?}");
    world.settle(&id);
    ensure_eq!(
        world.terminal.log.count("open"),
        opened + 1,
        "opens after the retry"
    );
    Ok(())
}

/// start-integrity's "Two starts of two places", of the agents.
fn two_starts_of_two_places(_: &()) -> Outcome {
    let world = World::new();
    let one = fix_begun(&world, "one")?;
    let first = world.address(&one)?;
    world.host.set_recipient(Some(&first));
    let two = fix_begun(&world, "two")?;
    let second = world.address(&two)?;
    ensure!(first != second, "the two places have one address: {first}");
    for (name, address) in [("one", first), ("two", second)] {
        let agent = World::identity("fix", name, "code", 1);
        let (command, _) = world
            .terminal
            .opened(&agent)
            .ok_or_else(|| format!("no agent of {name} was opened"))?;
        ensure_eq!(
            command.env.get(RECIPIENT_VARIABLE),
            Some(&address),
            format!("the recipient that the agent of {name} acts as")
        );
    }
    Ok(())
}
