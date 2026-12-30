//! How a place goes while another act of it runs, over the queues that flume
//! host gives its places and the stores that it opens. The conformance suite's
//! engine has no queue, so this stands here
//! (flume-host-decides-each-places-events-in-turn,
//! an-act-is-done-only-after-its-event-is-committed).

use super::act_limits::{acts, Acted, Queued};
use flume_conformance::engine::world::{halted, kind, launch, launched, World, REPOSITORY};
use flume_core::{Answer, Engine, Retry};
use flume_fakes::{Gate, Plan};
use flume_seams::{BranchOpened, Event, Launch, PlaceId, LOCAL_DRIVE};
use std::time::{Duration, Instant};
use weir_resident::kit::{self, Setup};

/// Waits until `so` holds.
fn until(what: &str, so: impl Fn() -> bool) {
    let began = Instant::now();
    while !so() {
        assert!(
            began.elapsed() < Duration::from_secs(20),
            "it never came to this: {what}"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// The one place of `engine`, by its id in the stores.
fn only_place(engine: &Engine) -> String {
    let places = engine.places_of_drive(LOCAL_DRIVE).expect("the places");
    assert_eq!(places.len(), 1, "the places: {places:?}");
    places[0].clone()
}

/// The events of the place `id`: those of its drive's store by name, and
/// those of the computer's own.
fn events(engine: &Engine, id: &str) -> (Vec<Event>, Vec<String>) {
    let drives = engine.drives_given();
    let own = drives.store(LOCAL_DRIVE).events_of(id).expect("the events");
    let host = drives.host_records().records_of(id).expect("the records");
    (
        own,
        host.iter().map(|event| event.name().to_string()).collect(),
    )
}

/// Where the one event of `events` that `holds` is true of stands.
fn at(events: &[Event], what: &str, holds: impl Fn(&Event) -> bool) -> usize {
    let found: Vec<_> = events
        .iter()
        .enumerate()
        .filter(|(_, event)| holds(event))
        .map(|(at, _)| at)
        .collect();
    assert_eq!(found.len(), 1, "how often {what} stands");
    found[0]
}

/// How the act that `kind` names ended after its place was dropped.
struct Late {
    /// The act.
    kind: &'static str,
    /// What the fakes were asked that removes the place.
    removes: fn(&World) -> usize,
    /// How the act came to its end.
    outcome: &'static str,
}

/// Opens the gate as its test ends, a failed one's too, so that no thread
/// waits at it for ever.
struct Opens<'a>(&'a Gate);

impl Drop for Opens<'_> {
    fn drop(&mut self) {
        self.0.open();
    }
}

/// Has `ask` begin the act, drops the place while `gate` holds the act, and
/// then lets it end: its end is recorded after the drop, and before the
/// removal begins.
fn dropped_during(
    world: &World,
    engine: &(dyn Fn() -> Engine + Sync),
    (id, late): (&PlaceId, &Late),
    gate: &Gate,
    ask: impl Fn(&Engine) + Sync,
) {
    let place = only_place(&engine());
    let ends = |events: &[Event]| {
        let of = events
            .iter()
            .filter(|event| event.name() == "v10.PlaceEnded");
        of.count()
    };
    let ended = |act: &Acted| act.2.is_some();
    std::thread::scope(|scope| {
        let _opens = Opens(gate);
        let asks = scope.spawn(|| ask(&engine()));
        until("the act runs", || gate.waiting() == 1);
        let drops = scope.spawn(|| engine().drop_place(id, true));
        until("the drop is written", || {
            ends(&events(&engine(), &place).0) == 1
        });
        // A removal that did not wait for the act has time to come here.
        std::thread::sleep(Duration::from_millis(300));
        let during = events(&engine(), &place).0;
        let removes = (late.removes)(world);
        let open = acts(&during, late.kind);
        gate.open();
        asks.join().expect("the act's asker");
        let dropped = drops.join().expect("the drop");
        assert!(dropped.refusal().is_none(), "the drop: {dropped:?}");
        assert_eq!(removes, 0, "the removes while the {} ran", late.kind);
        assert_eq!(
            acts(&during, "remove_worktree"),
            vec![],
            "the removals begun"
        );
        assert!(
            open.last().is_some_and(|act| !ended(act)),
            "the {} was not open as the place was dropped: {open:?}",
            late.kind
        );
    });
    // The computer lets go of a place once its caller confirms its ends.
    for _ in 0..3 {
        engine().settle(None);
        engine().inbox("ops", None, true);
    }
    engine().settle(None);

    assert!(engine().held(id).is_none(), "the place still stands");
    assert_eq!((late.removes)(world), 1, "the removes");
    let (own, host) = events(&engine(), &place);
    let act = acts(&own, late.kind).pop().expect("the act");
    let (outcome, words) = act.2.clone().expect("the act's end");
    assert_eq!(outcome, late.outcome, "how it ended: {words}");
    let dropped = at(&own, "the place's end", |event| {
        event.name() == "v10.PlaceEnded"
    });
    let over = at(&own, "the act's end", |event| {
        event.name() == "v10.ExternalCallFinished" && event.args()["call_id"] == act.0.as_str()
    });
    let removal = at(&own, "the removal's start", |event| {
        event.name() == "v10.ExternalCallStarted" && event.args()["call_type"] == "remove_worktree"
    });
    assert!(
        dropped < over && over < removal,
        "the drop, the act's end and the removal stand at {dropped}, {over} and {removal}"
    );
    let removals = acts(&own, "remove_worktree");
    let done = Some(("done".to_string(), String::new()));
    assert_eq!(removals.len(), 1, "the removals: {removals:?}");
    assert_eq!(removals[0].2, done, "how the removal ended");
    assert_eq!(
        host.last().map(String::as_str),
        Some("v1.PlaceUnregistered"),
        "the computer's last word of the place: {host:?}"
    );
}

/// place-decisions' "A drop during an act", of a take that its caller asked:
/// the take ends after the drop, and its end is recorded before the place
/// goes.
#[test]
fn a_take_that_ends_after_a_drop_is_recorded_before_the_place_goes() {
    kit::run(Setup::default(), |kit| async move {
        let queued = Queued::open(kit).await;
        let ran = queued.core(|of, engine| {
            let id = World::id("train", "spring");
            of.kinds
                .set_kinds(REPOSITORY, vec![kind("train", true, vec![])]);
            of.queue.plan_takes(vec![Plan::Hold]);
            launched(&engine().launch(&Launch {
                recipients: vec!["ops".into()],
                ..launch("train", "spring", None)
            }))
            .expect("the launch");
            of.commit("main", &["CHANGELOG.md"]);
            let gate = of.queue.hold_takes();
            let late = Late {
                kind: "merge_base_branch",
                removes: |world| world.queue.log.count("close"),
                outcome: "done",
            };
            dropped_during(of, engine, (&id, &late), &gate, |engine| {
                engine.take_base(&id);
            });
        });
        ran.await;
        queued.shut().await;
    });
}

/// place-decisions' "A drop during an act", of a setup that a retry runs
/// again.
#[test]
fn a_setup_that_ends_after_a_drop_is_recorded_before_the_place_goes() {
    kit::run(Setup::default(), |kit| async move {
        let queued = Queued::open(kit).await;
        let ran = queued.core(|of, engine| {
            let id = World::id("change", "plan");
            of.place
                .set_readiness(REPOSITORY, &[("toolchain", false, "offline")]);
            launched(&engine().launch(&Launch {
                recipients: vec!["ops".into()],
                ..launch("change", "plan", Some("x"))
            }))
            .expect("the launch");
            of.place
                .set_readiness(REPOSITORY, &[("toolchain", true, "installed")]);
            let gate = of.place.hold_readiness();
            let late = Late {
                kind: "run_setup",
                removes: |world| world.place.log.count("remove"),
                outcome: "done",
            };
            dropped_during(of, engine, (&id, &late), &gate, |engine| {
                engine.retry(&id, Retry::Stage("construct".into()), None, false);
            });
            assert_eq!(of.terminal.log.count("open"), 0, "the agents opened");
        });
        ran.await;
        queued.shut().await;
    });
}

/// The ends that wait for `ops`, by their keys.
fn waiting(engine: &Engine) -> Vec<String> {
    match engine.inbox("ops", None, false) {
        Answer::Inbox { ends, .. } => {
            let keys = ends.iter().map(|end| end.end.key.to_string());
            keys.collect()
        }
        other => panic!("the inbox: {other:?}"),
    }
}

/// A place that went keeps its registration while an end of it waits for its
/// caller, also over another run of flume host, and goes from this computer
/// once its caller confirms it.
#[test]
fn an_end_that_nobody_confirmed_is_found_after_its_place_went_and_flume_host_began_anew() {
    kit::run(Setup::default(), |kit| async move {
        let mut queued = Queued::open(kit).await;
        let (place, before) = queued
            .core(|of, engine| {
                let id = World::id("train", "spring");
                of.kinds
                    .set_kinds(REPOSITORY, vec![kind("train", true, vec![])]);
                launched(&engine().launch(&Launch {
                    recipients: vec!["ops".into()],
                    ..launch("train", "spring", None)
                }))
                .expect("the launch");
                let place = only_place(&engine());
                let dropped = engine().drop_place(&id, true);
                assert!(dropped.refusal().is_none(), "the drop: {dropped:?}");
                engine().settle(None);
                let removals = acts(&events(&engine(), &place).0, "remove_worktree");
                assert_eq!(removals.len(), 1, "the removals: {removals:?}");
                assert!(removals[0].2.is_some(), "the removal did not end");
                (place, waiting(&engine()))
            })
            .await;
        assert!(!before.is_empty(), "no end waits for the caller");

        queued.starts_again().await;
        let ran = queued.core(move |_, engine| {
            engine().settle(None);
            assert_eq!(waiting(&engine()), before, "the ends that wait");
            let last = |engine: &Engine| events(engine, &place).1.pop();
            let word = last(&engine());
            assert_eq!(word.as_deref(), Some("v1.PlaceRegistered"), "unconfirmed");
            engine().inbox("ops", None, true);
            engine().settle(None);
            let word = last(&engine());
            assert_eq!(word.as_deref(), Some("v1.PlaceUnregistered"), "confirmed");
            assert_eq!(waiting(&engine()), Vec::<String>::new(), "what waits after");
        });
        ran.await;
        queued.shut().await;
    });
}

/// place-decisions' "A launch that ends as refused": the refused end and a
/// drop asked at one moment are two turns of one queue, so the place ends
/// once, as refused, and is let go of once, and a launch at its path stands.
#[test]
fn a_refused_launch_and_a_drop_at_one_moment_end_the_place_once() {
    kit::run(Setup::default(), |kit| async move {
        let queued = Queued::open(kit).await;
        let ran = queued.core(|of, engine| {
            let id = World::id("train", "spring");
            of.kinds
                .set_kinds(REPOSITORY, vec![kind("train", true, vec![])]);
            let refused = "the forge is closed";
            let ask = Launch {
                recipients: vec!["ops".into()],
                ..launch("train", "spring", None)
            };
            for round in 0..20 {
                let reason = refused.to_string();
                let answer = BranchOpened::Refused { reason };
                of.queue.answer_open(REPOSITORY, "train/spring", answer);
                let before = engine().places_of_drive(LOCAL_DRIVE).expect("the places");
                assert_eq!(before, Vec::<String>::new(), "the places before");
                let mut seen = None;
                std::thread::scope(|scope| {
                    let launches = scope.spawn(|| engine().launch(&ask));
                    while !launches.is_finished() {
                        let places = engine().places_of_drive(LOCAL_DRIVE);
                        if let Some(place) = places.expect("the places").pop() {
                            seen = Some(place);
                            engine().drop_place(&id, true);
                        }
                    }
                    let answer = launches.join().expect("the launch");
                    let words = answer.refusal().unwrap_or_default();
                    assert!(words.contains(refused), "round {round}: {words}");
                });
                engine().settle(Some(&id));
                assert!(engine().held(&id).is_none(), "round {round}: a place");
                let Some(place) = seen else {
                    continue;
                };
                let (own, host) = events(&engine(), &place);
                let end = at(&own, "the place's end", |event| {
                    event.name() == "v10.PlaceEnded"
                });
                assert_eq!(own[end].args()["outcome"], "refused", "how it ended");
                let made = acts(&own, "create_worktree");
                let outcome = made[0].2.as_ref().map(|(outcome, _)| outcome.as_str());
                assert_eq!(outcome, Some("failed"), "how the making ended");
                let gone = host.iter().filter(|name| *name == "v1.PlaceUnregistered");
                assert_eq!(gone.count(), 1, "round {round}: how often it is let go of");
            }
        });
        ran.await;
        queued.shut().await;
    });
}

/// place-decisions' "Each act has an event before it and one after it", of a
/// making that gives no answer: the launch began it beside the queue, and the
/// queue ends it at its limit all the same.
#[test]
fn a_making_past_its_limit_ends_timed_out() {
    const NEVER_ANSWERS: &str = "the call never answers";
    const MAKES: u64 = 600;
    kit::run(Setup::default(), |kit| async move {
        let queued = Queued::open(kit).await;
        let ran = queued.core(|of, engine| {
            of.place.hold_makes().halt(NEVER_ANSWERS);
            halted(|| engine().launch(&launch("fix", "one", Some("x")))).expect("the make is asked")
        });
        assert_eq!(ran.await, NEVER_ANSWERS);
        let begun = queued.acts("create_worktree").await;
        let [(_, MAKES, None)] = &begun[..] else {
            panic!("no one making is open, with its limit: {begun:?}");
        };
        tokio::time::sleep(Duration::from_secs(MAKES - 10)).await;
        assert_eq!(
            queued.acts("create_worktree").await,
            begun,
            "before its limit"
        );
        tokio::time::sleep(Duration::from_secs(20)).await;
        let mut past = queued.acts("create_worktree").await;
        for _ in 0..100 {
            if past != begun {
                break;
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
            past = queued.acts("create_worktree").await;
        }
        let ended = past[0].2.as_ref().map(|(outcome, _)| outcome.as_str());
        assert_eq!(ended, Some("timed_out"), "the making past its limit");
        queued.shut().await;
    });
}
