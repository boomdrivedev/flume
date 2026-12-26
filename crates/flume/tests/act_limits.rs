//! An act that runs past its limit, over the queues that flume host gives
//! the places of a drive and the stores that it opens. The conformance
//! suite's engine has no queue, and only a queue counts an act's limit, so
//! this stands here. It is a test program of its own, since it needs none of
//! what the binary's other tests share.
//!
//! It runs through weir-resident's kit, on a clock that is paused, so the
//! limit's 600 seconds pass at once
//! (weir-residents-kit-makes-a-unit-test-the-easy-test,
//! an-act-is-done-only-after-its-event-is-committed).

use flume::commands::Build;
use flume::profiles::{drive_store, host_store, PlaceQueues};
use flume::resident::Opened;
use flume_conformance::engine::settling::deliver_fix;
use flume_conformance::engine::world::{halted, launch, launched, World};
use flume_core::HeldStates;
use flume_fakes::Plan;
use flume_seams::{DriveStore, Event, LOCAL_DRIVE};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::watch;
use weir_resident::kit::{self, Setup};
use weir_resident::store::Folders;

/// The seconds that the merge queue has to take a branch.
const LIMIT: u64 = 600;

/// The words that the merge queue's call ends in, which records no end of
/// its act.
const NEVER_ANSWERS: &str = "the merge queue never answers";

/// A submit's act: its id, its limit, and its end's result and words, or
/// none while no end stands.
type Submit = (String, u64, Option<(String, String)>);

/// The submits that `events` begin, in order.
fn submits(events: &[Event]) -> Vec<Submit> {
    let named = |name: &str| {
        let named = events.iter().filter(move |event| event.name() == name);
        named.map(Event::args).collect::<Vec<_>>()
    };
    let text = |value: &serde_json::Value| value.as_str().unwrap_or_default().to_string();
    let ends = named("v10.ActEnded");
    named("v10.ActStarted")
        .iter()
        .filter(|act| act["kind"] == "submit")
        .map(|act| {
            let end = ends.iter().find(|end| end["act"] == act["act"]);
            (
                text(&act["act"]),
                act["limit_seconds"].as_u64().unwrap_or_default(),
                end.map(|end| (text(&end["result"]), text(&end["words"]["words"]))),
            )
        })
        .collect()
}

/// place-decisions' "Each act has an event before it and one after it" and
/// "Each try of an act has an id of its own": a submit that has no answer at
/// its limit ends timed out, and the place's next settle submits again by an
/// act of its own.
#[test]
fn an_act_past_its_limit_ends_timed_out_and_the_next_try_is_an_act_of_its_own() {
    kit::run(Setup::default(), |kit| async move {
        let folders = Folders {
            data: kit.data().to_path_buf(),
            state: kit.state().to_path_buf(),
        };
        let tasks = kit.tasks().scope();
        let states = Arc::new(HeldStates::default());
        let drive = drive_store(&folders, LOCAL_DRIVE, None, &tasks, states.live_secrets());
        let drive = Arc::new(drive.await.expect("the drive's store"));
        let host = host_store(&folders, &tasks, states.live_secrets());
        let host = Arc::new(host.await.expect("the store of the host"));
        let opened = Arc::new(Opened::default());
        opened.fill(LOCAL_DRIVE, Ok(drive.clone()));
        opened.fill_host(host.clone());

        let world = Arc::new(World::new());
        let reads: Build = {
            let (world, opened, states) = (world.clone(), opened.clone(), states.clone());
            Arc::new(move || {
                let engine = world.engine().with_drives(opened.clone());
                Ok(engine.with_held_states(states.clone()))
            })
        };
        let queues = Arc::new(PlaceQueues::default());
        let (changed, _) = watch::channel(0);
        queues
            .open(
                LOCAL_DRIVE,
                (&drive, &host),
                states,
                reads.clone(),
                changed,
                &tasks,
            )
            .await
            .expect("the queues");
        let engine = {
            let queues = queues.clone();
            move || reads().expect("an engine").with_turns(queues.clone())
        };

        // The fix delivers, and the merge queue gives no answer to its
        // submit.
        let (acting, of) = (engine.clone(), world.clone());
        let place = kit.tasks().core(move |_| {
            let id = World::id("fix", "one");
            of.queue.plan_submits(vec![Plan::Hold]);
            launched(&acting().launch(&launch("fix", "one", Some("x")))).expect("the launch");
            acting().settle(Some(&id));
            deliver_fix(&of, &id);
            of.queue.hold_submits().halt(NEVER_ANSWERS);
            let why = halted(|| acting().settle(Some(&id))).expect("the submit is asked");
            assert_eq!(why, NEVER_ANSWERS);
            let mut places = acting().places_of_drive(LOCAL_DRIVE).expect("the places");
            assert_eq!(places.len(), 1, "the places: {places:?}");
            places.remove(0)
        });
        let place = place.await;
        let read = || {
            let (drive, place) = (drive.clone(), place.clone());
            kit.tasks()
                .core(move |_| submits(&drive.events_of(&place).expect("the events")))
        };
        let begun = read().await;
        let [(first, LIMIT, None)] = &begun[..] else {
            panic!("no one submit is open, with its limit: {begun:?}");
        };

        tokio::time::sleep(Duration::from_secs(LIMIT - 10)).await;
        assert_eq!(read().await, begun, "the submit before its limit");
        tokio::time::sleep(Duration::from_secs(20)).await;
        let mut past = read().await;
        for _ in 0..100 {
            if past != begun {
                break;
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
            past = read().await;
        }
        let words = format!("it took more than {LIMIT} s");
        let timed_out = (
            first.clone(),
            LIMIT,
            Some(("timed_out".to_string(), words)),
        );
        assert_eq!(past, vec![timed_out.clone()], "the submit past its limit");

        // The merge queue answers again.
        let of = world.clone();
        let again = kit.tasks().core(move |_| {
            let id = World::id("fix", "one");
            of.queue.hold_none();
            for _ in 0..3 {
                engine().settle(Some(&id));
                of.host.advance(1);
            }
        });
        again.await;
        let both = read().await;
        assert_eq!(both.len(), 2, "the submits: {both:?}");
        assert_eq!(both[0], timed_out, "the first submit after the second");
        assert_ne!(both[1].0, *first, "the two tries are one act");
        let result = both[1].2.as_ref().map(|(result, _)| result.as_str());
        assert_eq!(result, Some("done"), "how the second submit ended");
        assert_eq!(
            world.queue.log.count("submit"),
            1,
            "the branches that the merge queue took"
        );

        queues.shut(LOCAL_DRIVE).await;
        drive.shut().await.expect("the drive's store shuts");
        host.shut().await.expect("the store of the host shuts");
    });
}
