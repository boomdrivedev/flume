//! An act that runs past its limit, and a turn that a stop cuts, over the
//! queues that flume host gives the places of a drive and the stores that it
//! opens. The conformance suite's engine has no queue, and only a queue
//! counts an act's limit and cuts a turn as flume host's does, so these stand
//! here.
//!
//! It runs through weir-resident's kit, on a clock that is paused, so the
//! limit's 600 seconds pass at once
//! (weir-residents-kit-makes-a-unit-test-the-easy-test,
//! an-act-is-done-only-after-its-event-is-committed).

use flume::commands::Build;
use flume::kept_status::{Changes, Named};
use flume::profiles::{drive_store, host_store, OpenDrive, PlaceQueues};
use flume::resident::Opened;
use flume_conformance::engine::settling::deliver_fix;
use flume_conformance::engine::world::{halted, launch, launched, World, REPOSITORY};
use flume_core::{Engine, HeldStates, Retry};
use flume_fakes::Plan;
use flume_seams::{
    DriveStore, Event, Halted, Holds, HostRecords, Launch, MakeOutcome, Place, StageState,
    LOCAL_DRIVE,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use weir_resident::kit::{self, Kit, Setup};
use weir_resident::store::Folders;
use weir_resident::tasks::Tasks;

/// The seconds that the merge queue has to take a branch.
const LIMIT: u64 = 600;

/// The seconds that the queue gives an agent to open.
const OPENS: u64 = 150;

/// The words that a call ends in that records no end of its act: the
/// merge queue's, and the terminal's.
const NEVER_ANSWERS: &str = "the call never answers";

/// An act: its id, its limit, and its end's result and words, or none while
/// no end stands.
pub(super) type Acted = (String, u64, Option<(String, String)>);

/// The acts of the kind `kind` that `events` begin, in order.
pub(super) fn acts(events: &[Event], kind: &str) -> Vec<Acted> {
    let named = |name: &str| {
        let named = events.iter().filter(move |event| event.name() == name);
        named.map(Event::args).collect::<Vec<_>>()
    };
    let text = |value: &serde_json::Value| value.as_str().unwrap_or_default().to_string();
    let ends = named("v10.ExternalCallFinished");
    named("v10.ExternalCallStarted")
        .iter()
        .filter(|act| act["call_type"] == kind)
        .map(|act| {
            let end = ends.iter().find(|end| end["call_id"] == act["call_id"]);
            (
                text(&act["call_id"]),
                act["limit_seconds"].as_u64().unwrap_or_default(),
                end.map(|end| {
                    (
                        text(&end["outcome"]),
                        text(&end["external_message"]["text"]),
                    )
                }),
            )
        })
        .collect()
}

/// A world whose places have their turns in flume host's queues, over the
/// stores that flume host opens.
pub(super) struct Queued {
    kit: Kit,
    pub(super) world: Arc<World>,
    pub(super) queues: Arc<PlaceQueues>,
    opened: Arc<Opened>,
    reads: Build,
    states: Arc<HeldStates>,
    pub(super) drive: Arc<OpenDrive>,
    host: Arc<OpenDrive>,
    /// Told of each event of a place that stands, and of what `states`
    /// remembers of it.
    pub(super) changes: Changes,
    tasks: Tasks,
}

/// What gives an engine of `world` over the stores `opened`, which remembers
/// in `states`.
fn reads_of(world: Arc<World>, opened: Arc<Opened>, states: Arc<HeldStates>) -> Build {
    Arc::new(move || {
        let engine = world.engine().with_drives(opened.clone());
        Ok(engine.with_held_states(states.clone()))
    })
}

impl Queued {
    pub(super) async fn open(kit: Kit) -> Queued {
        Queued::open_as(kit, "host").await
    }

    /// The host `name`, whose stores are its own.
    pub(super) async fn open_as(kit: Kit, name: &str) -> Queued {
        let folders = Folders {
            data: kit.data().join(name),
            state: kit.state().join(name),
        };
        let tasks = kit.tasks().scope();
        let changes = Changes::default();
        let states = Arc::new(changes.memory());
        let drive = drive_store(&folders, LOCAL_DRIVE, None, &tasks, states.live_secrets());
        let drive = Arc::new(drive.await.expect("the drive's store"));
        let host = host_store(&folders, &tasks, states.live_secrets());
        let host = Arc::new(host.await.expect("the store of the host"));
        let opened = Arc::new(Opened::default());
        opened.fill(LOCAL_DRIVE, Ok(drive.clone()));
        opened.fill_host(host.clone());

        let world = Arc::new(World::new());
        let reads = reads_of(world.clone(), opened.clone(), states.clone());
        let queued = Queued {
            kit,
            world,
            queues: Arc::new(PlaceQueues::default()),
            opened,
            reads,
            states,
            drive,
            host,
            changes,
            tasks,
        };
        queued.open_queues().await;
        queued
    }

    /// Opens the queues, as flume host does each time that it opens the
    /// drive's store.
    pub(super) async fn open_queues(&self) {
        let changes = self.changes.clone();
        let (states, reads) = (self.states.clone(), self.reads.clone());
        let opened = self.queues.open(
            LOCAL_DRIVE,
            (&self.drive, &self.host),
            states,
            reads,
            changes,
            &self.tasks,
        );
        opened.await.expect("the queues");
    }

    /// Another run of flume host over the same stores: it remembers nothing of
    /// the acts that the one before began, and lets go of what a cut left
    /// before its queues open, as flume host does.
    pub(super) async fn starts_again(&mut self) {
        self.queues.shut(LOCAL_DRIVE).await;
        self.states = Arc::new(HeldStates::default());
        let (world, opened, states) =
            (self.world.clone(), self.opened.clone(), self.states.clone());
        self.reads = reads_of(world, opened, states);
        let reads = self.reads.clone();
        let left = self
            .kit
            .tasks()
            .core(move |_| reads().expect("an engine").let_go_left(LOCAL_DRIVE));
        left.await;
        self.open_queues().await;
    }

    /// Runs `call` with the world and what gives an engine over the queues.
    pub(super) async fn core<T: Send + 'static>(
        &self,
        call: impl FnOnce(&World, &(dyn Fn() -> Engine + Sync)) -> T + Send + 'static,
    ) -> T {
        let (world, queues, reads) = (self.world.clone(), self.queues.clone(), self.reads.clone());
        let engine = move || reads().expect("an engine").with_turns(queues.clone());
        self.kit.tasks().core(move |_| call(&world, &engine)).await
    }

    /// The acts of the kind `kind` of the one place.
    pub(super) async fn acts(&self, kind: &'static str) -> Vec<Acted> {
        let drive = self.drive.clone();
        self.core(move |_, engine| {
            let places = engine().places_of_drive(LOCAL_DRIVE).expect("the places");
            assert_eq!(places.len(), 1, "the places: {places:?}");
            acts(&drive.events_of(&places[0]).expect("the events"), kind)
        })
        .await
    }

    pub(super) async fn shut(self) {
        self.queues.shut(LOCAL_DRIVE).await;
        self.drive.shut().await.expect("the drive's store shuts");
        self.host.shut().await.expect("the store of the host shuts");
    }
}

/// place-decisions' "Each act has an event before it and one after it" and
/// "Each try of an act has an id of its own": a submit that has no answer at
/// its limit ends timed out, and the place's next settle submits again by an
/// act of its own.
#[test]
fn an_act_past_its_limit_ends_timed_out_and_the_next_try_is_an_act_of_its_own() {
    kit::run(Setup::default(), |kit| async move {
        let queued = Queued::open(kit).await;

        // The fix delivers, and the merge queue gives no answer to its
        // submit.
        let asked = queued.core(|of, engine| {
            let id = World::id("fix", "one");
            of.queue.plan_submits(vec![Plan::Hold]);
            launched(&engine().launch(&launch("fix", "one", Some("x")))).expect("the launch");
            engine().settle(Some(&id));
            deliver_fix(of, &id);
            of.queue.hold_submits().halt(NEVER_ANSWERS);
            halted(|| engine().settle(Some(&id))).expect("the submit is asked")
        });
        assert_eq!(asked.await, NEVER_ANSWERS);
        let begun = queued.acts("submit").await;
        let [(first, LIMIT, None)] = &begun[..] else {
            panic!("no one submit is open, with its limit: {begun:?}");
        };

        tokio::time::sleep(Duration::from_secs(LIMIT - 10)).await;
        let before = queued.acts("submit").await;
        assert_eq!(before, begun, "the submit before its limit");
        tokio::time::sleep(Duration::from_secs(20)).await;
        let mut past = queued.acts("submit").await;
        for _ in 0..100 {
            if past != begun {
                break;
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
            past = queued.acts("submit").await;
        }
        let words = format!("it took more than {LIMIT} s");
        let timed_out = (first.clone(), LIMIT, Some(("timed_out".to_string(), words)));
        assert_eq!(past, vec![timed_out.clone()], "the submit past its limit");

        // The merge queue answers again.
        let again = queued.core(|of, engine| {
            let id = World::id("fix", "one");
            of.queue.hold_none();
            // flume asks again a minute after a submit that got no answer.
            for _ in 0..3 {
                engine().settle(Some(&id));
                of.host.advance(60);
            }
        });
        again.await;
        let both = queued.acts("submit").await;
        assert_eq!(both.len(), 2, "the submits: {both:?}");
        assert_eq!(both[0], timed_out, "the first submit after the second");
        assert_ne!(both[1].0, *first, "the two tries are one act");
        let result = both[1].2.as_ref().map(|(result, _)| result.as_str());
        assert_eq!(result, Some("done"), "how the second submit ended");
        assert_eq!(
            queued.world.queue.log.count("submit"),
            1,
            "the branches that the merge queue took"
        );
        queued.shut().await;
    });
}

/// An agent that takes longer to open than the queue's limit still opens: its
/// stage is not read never begun, and a retry opens no second agent beside it
/// (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
#[test]
fn an_agent_that_opens_past_its_limit_is_the_stages_one_agent() {
    kit::run(Setup::default(), |kit| async move {
        let queued = Queued::open(kit).await;

        // The stage waits for room. Once it has room, the terminal gives no
        // answer to its open.
        let asked = queued.core(|of, engine| {
            let id = World::id("fix", "one");
            of.host.set_bound(Some(0));
            launched(&engine().launch(&launch("fix", "one", Some("x")))).expect("the launch");
            of.host.set_bound(Some(2));
            of.terminal.before_next_open(|| Halted::end(NEVER_ANSWERS));
            halted(|| engine().settle(Some(&id))).expect("the open is asked")
        });
        assert_eq!(asked.await, NEVER_ANSWERS);
        let begun = queued.acts("open_agent").await;
        let [(_, OPENS, None)] = &begun[..] else {
            panic!("no one open runs, with its limit: {begun:?}");
        };

        for _ in 0..2 {
            tokio::time::sleep(Duration::from_secs(2 * OPENS)).await;
            let state = queued.core(|of, engine| {
                let id = World::id("fix", "one");
                engine().settle(Some(&id));
                engine().retry(&id, Retry::Stage("code".into()), None, false);
                assert_eq!(of.terminal.log.count("open"), 0, "the second agents");
                engine().held(&id).expect("the place").state.stages[0].state
            });
            assert_eq!(
                state.await,
                StageState::Starting,
                "the stage past the limit"
            );
            assert_eq!(
                queued.acts("open_agent").await,
                begun,
                "the open past its limit"
            );
            queued.queues.shut(LOCAL_DRIVE).await;
            queued.open_queues().await;
        }
        queued.shut().await;
    });
}

/// An agent opens and the store does not take what the terminal answered,
/// since the drive's store shut meanwhile: whoever asked for the start is
/// told that it is not known, in the store's words, and never that it was
/// done. Once the store is open again a settle ends the open, and no second
/// agent is opened beside the first
/// (an-act-is-done-only-after-its-event-is-committed,
/// each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
#[test]
fn an_open_whose_record_the_store_refused_is_not_told_as_done() {
    kit::run(Setup::default(), |kit| async move {
        let queued = Queued::open(kit).await;
        let queues = queued.queues.clone();
        let retried = queued.core(move |of, engine| {
            let id = World::id("fix", "one");
            launched(&engine().launch(&launch("fix", "one", Some("x")))).expect("the launch");
            engine().settle(Some(&id));
            let stopped = engine().stop(&id, true);
            assert!(stopped.refusal().is_none(), "{stopped:?}");
            let runtime = tokio::runtime::Handle::current();
            of.terminal
                .before_next_open(move || runtime.block_on(queues.shut(LOCAL_DRIVE)));
            let retry = Retry::Stage("code".into());
            let answer = engine().retry(&id, retry, None, false);
            assert_eq!(of.terminal.log.count("open"), 2, "the agents opened");
            answer.refusal().map(str::to_string)
        });
        let why = retried.await.expect("the retry was told as done");
        assert!(
            why.contains("was not recorded") && why.contains("is not open"),
            "{why}"
        );

        queued.open_queues().await;
        let (opening, opened) = queued
            .core(|of, engine| {
                let id = World::id("fix", "one");
                engine().settle(Some(&id));
                let held = engine().held(&id).expect("the place").state;
                let start = held.stages[0].start.clone().expect("the start");
                (start.opening, of.terminal.log.count("open"))
            })
            .await;
        assert_eq!((opening, opened), (None, 2), "the open, and the agents");
        queued.shut().await;
    });
}

/// An agent's close is an act that the queue records before the terminal is
/// asked and ends with what the terminal answered, a refusal's words too
/// (an-act-is-done-only-after-its-event-is-committed).
#[test]
fn a_close_begins_before_the_terminal_is_asked_and_ends_with_its_answer() {
    kit::run(Setup::default(), |kit| async move {
        let queued = Arc::new(Queued::open(kit).await);
        let started = queued.core(|of, engine| {
            launched(&engine().launch(&launch("fix", "one", Some("x")))).expect("the launch");
            of.terminal
                .refuse_close(&World::identity("fix", "one", "code", 1));
        });
        started.await;
        let stops = || {
            queued.core(|_, engine| {
                engine().stop(&World::id("fix", "one"), true);
                let held = engine().held(&World::id("fix", "one")).expect("the place");
                held.state.failures.len()
            })
        };
        assert_eq!(stops().await, 1, "the failures after a refused close");
        assert_eq!(stops().await, 1, "the same failure is said once");
        let refused = queued.acts("close_agent").await;
        assert_eq!(refused.len(), 2, "each try is an act: {refused:?}");
        for (_, limit, end) in &refused {
            assert_eq!(*limit, 60, "the limit of a close");
            let (outcome, words) = end.as_ref().expect("the close's end");
            assert_eq!(outcome, "failed");
            assert!(words.contains("did not end when closed"), "{words}");
        }

        // What stands as the terminal is asked.
        let (seen, sees) = std::sync::mpsc::channel();
        let drive = queued.drive.clone();
        let closed = queued.core(move |of, engine| {
            let code = World::identity("fix", "one", "code", 1);
            of.terminal.allow_close(&code);
            let place = engine().places_of_drive(LOCAL_DRIVE).expect("the places")[0].clone();
            of.terminal.during_next_close(move || {
                let events = drive.events_of(&place).expect("the events");
                let _ = seen.send(acts(&events, "close_agent"));
            });
            engine().stop(&World::id("fix", "one"), true);
            sees.try_recv().expect("the terminal was asked")
        });
        let during = closed.await;
        assert_eq!(during.len(), 3, "the closes as the terminal is asked");
        assert_eq!(during[2].2, None, "the close ended before it was asked");
        let ended = queued.acts("close_agent").await;
        let done = Some(("done".to_string(), String::new()));
        assert_eq!(ended[2].2, done, "how the close ended");
        let queued = Arc::into_inner(queued).expect("nobody else holds it");
        queued.shut().await;
    });
}

/// place-decisions' "An act that a stop cut off": the queues of the next run
/// of flume host look at what the act changes, and record what they find
/// (an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated).
#[test]
fn an_act_that_an_earlier_run_began_ends_as_a_look_finds_it() {
    for ran in [true, false] {
        kit::run(Setup::default(), move |kit| async move {
            let mut queued = Queued::open(kit).await;
            // flume host ends while the terminal is asked to close the
            // agent, which it did or did not do.
            let asked = queued.core(move |of, engine| {
                launched(&engine().launch(&launch("fix", "one", Some("x")))).expect("the launch");
                let (terminal, code) = (
                    of.terminal.clone(),
                    World::identity("fix", "one", "code", 1),
                );
                of.terminal.during_next_close(move || {
                    if ran {
                        terminal.kill(&code);
                    }
                    Halted::end(NEVER_ANSWERS)
                });
                halted(|| engine().stop(&World::id("fix", "one"), true)).expect("the close")
            });
            assert_eq!(asked.await, NEVER_ANSWERS);
            let begun = queued.acts("close_agent").await;
            assert_eq!(begun.len(), 1, "the closes: {begun:?}");
            assert_eq!(begun[0].2, None, "the close that was cut off");

            queued.starts_again().await;
            let mut looked = queued.acts("close_agent").await;
            for _ in 0..100 {
                if looked != begun {
                    break;
                }
                tokio::time::sleep(Duration::from_secs(1)).await;
                looked = queued.acts("close_agent").await;
            }
            let (outcome, words) = looked[0].2.clone().expect("the close's end");
            let (is, says) = match ran {
                true => ("done", "its agent does not run"),
                false => ("failed", "its agent runs"),
            };
            assert_eq!(outcome, is, "how the look ended it: {words}");
            assert!(words.contains(says), "{words}");
            queued.shut().await;
        });
    }
}

/// What a look reads of an agent, such as its exit, is an event of the
/// computer's own store alone. Whoever waits for a place to change hears each
/// such event from the queue, as it hears those of the drive's store
/// (flume-host-decides-each-places-events-in-turn).
#[test]
fn each_event_of_a_place_wakes_whoever_waits_for_it_to_change() {
    kit::run(Setup::default(), |kit| async move {
        let queued = Queued::open(kit).await;
        let (drive, host) = (queued.drive.clone(), queued.host.clone());
        let written = move |place: &str| {
            let own = host.records_of(place).expect("the records").len();
            (own, drive.events_of(place).expect("the events").len())
        };
        let wrote = written.clone();
        let place = queued.core(move |_, engine| {
            launched(&engine().launch(&launch("fix", "one", Some("x")))).expect("the launch");
            let place = engine().places_of_drive(LOCAL_DRIVE).expect("the places")[0].clone();
            (wrote(&place), place)
        });
        let (before, place) = place.await;
        tokio::time::sleep(Duration::from_secs(5)).await;
        let heard = *queued.changes.subscribe().borrow();

        let after = queued.core(move |of, engine| {
            of.terminal.kill(&World::identity("fix", "one", "code", 1));
            engine().settle(Some(&World::id("fix", "one")));
            written(&place)
        });
        let after = after.await;
        assert!(after.0 > before.0, "the exit is in the computer's store");
        let events = (after.0 - before.0 + after.1 - before.1) as u64;
        let mut hears = queued.changes.subscribe();
        let all = hears.wait_for(|count| *count >= heard + events);
        let came = tokio::time::timeout(Duration::from_secs(60), all).await;
        let came = matches!(came, Ok(Ok(_)));
        assert!(
            came,
            "of {events} events, {} were heard",
            *queued.changes.subscribe().borrow() - heard
        );
        queued.shut().await;
    });
}

/// A turn of a place names it before its asker is answered, so an ask of
/// status that follows reads it again, and a settle that moved only what
/// flume host remembers of the place names it too
/// (a-read-holds-each-change-before-its-ask-and-waits-for-no-pass).
#[test]
fn a_turn_names_its_place_before_its_answer() {
    kit::run(Setup::default(), |kit| async move {
        let queued = Queued::open(kit).await;
        let changes = queued.changes.clone();
        let drive = queued.drive.clone();
        let asked = queued.core(move |of, engine| {
            let id = World::id("fix", "one");
            launched(&engine().launch(&launch("fix", "one", Some("x")))).expect("the launch");
            let place = engine().places_of_drive(LOCAL_DRIVE).expect("the places")[0].clone();
            let named = Named::Place(place.clone());
            for priority in 1..=5 {
                let mark = changes.mark();
                assert_eq!(engine().priority(&id, priority).refusal(), None);
                let named_now = changes.since(mark);
                assert!(named_now.contains(&named), "{priority}: {named_now:?}");
            }

            // The merge queue takes the fix's work, and then cannot be read,
            // which no event says.
            of.queue.plan_submits(vec![Plan::Hold]);
            engine().settle(Some(&id));
            deliver_fix(of, &id);
            engine().settle(Some(&id));
            engine().settle(Some(&id));
            of.queue.unreadable("the merge queue is down");
            let events = || drive.events_of(&place).expect("the events").len();
            let (before, mark) = (events(), changes.mark());
            engine().settle(Some(&id));
            assert_eq!(events(), before, "an event says it");
            let named_now = changes.since(mark);
            assert!(named_now.contains(&named), "{named_now:?}");
        });
        asked.await;
        queued.shut().await;
    });
}

/// The seconds that the queue gives a setup.
const SETS_UP: u64 = 60 * 60;

/// A setup that ran past its limit has its end on record, so it does not run
/// again by itself once flume host starts again: its stage waits as one whose
/// setup failed, whether a launch or a retry ran it.
#[test]
fn a_setup_past_its_limit_waits_on_a_retry_after_a_stop() {
    for retried in [false, true] {
        kit::run(Setup::default(), move |kit| async move {
            let mut queued = Queued::open(kit).await;
            let asked = queued.core(move |of, engine| {
                let id = World::id("change", "plan");
                let launch = Launch {
                    id: Some("nightly-7".into()),
                    ..launch("change", "plan", Some("x"))
                };
                if retried {
                    let failed = [("toolchain", false, "offline")];
                    of.place.set_readiness(REPOSITORY, &failed);
                    launched(&engine().launch(&launch)).expect("the launch");
                }
                of.place.hold_readiness().halt(NEVER_ANSWERS);
                halted(|| match retried {
                    true => engine().retry(&id, Retry::Current, None, false),
                    false => engine().launch(&launch),
                })
                .expect("the setup is asked")
            });
            assert_eq!(asked.await, NEVER_ANSWERS);
            let open = |acts: &[Acted]| acts.last().is_some_and(|(_, _, end)| end.is_none());
            assert!(open(&queued.acts("run_setup").await), "no setup runs");
            tokio::time::sleep(Duration::from_secs(SETS_UP + 10)).await;
            for _ in 0..100 {
                if !open(&queued.acts("run_setup").await) {
                    break;
                }
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
            let ended = queued.acts("run_setup").await;
            let words = format!("it took more than {SETS_UP} s");
            let past = Some(("timed_out".to_string(), words.clone()));
            assert_eq!(ended.last().map(|act| act.2.clone()), Some(past));

            queued.world.host.restart();
            queued.starts_again().await;
            let after = queued.core(|of, engine| {
                let id = World::id("change", "plan");
                of.place
                    .set_readiness(REPOSITORY, &[("toolchain", true, "")]);
                of.place.hold_readiness().open();
                let before = of.place.log.count("ready");
                for _ in 0..3 {
                    engine().settle(Some(&id));
                    of.host.advance(1);
                }
                let held = engine().held(&id).expect("the place").state;
                let ran = of.place.log.count("ready") - before;
                let failed = held.readiness.failed().map(|step| step.words.clone());
                let waits = (held.stages[0].state, failed);
                let retried = engine().retry(&id, Retry::Current, None, false);
                assert!(retried.refusal().is_none(), "the retry: {retried:?}");
                (ran, waits, of.terminal.log.count("open"))
            });
            let (ran, waits, opened) = after.await;
            assert_eq!(ran, 0, "the setups that flume ran by itself");
            assert_eq!(waits, (StageState::WaitingOnReadiness, Some(words)));
            assert_eq!(opened, 1, "the agents opened once it was retried");
            queued.shut().await;
        });
    }
}

/// A make of a worktree that a stop cut off half done, with git's lock on it
/// and no file, is no made place, and flume clears it: a launch with an id makes
/// its worktree anew and goes on, and one with none is undone whole, so its
/// name can be launched again. A clean worktree that somebody else made at the
/// place's location since is no made place either, and it stays: nothing is set
/// up and no agent runs there, and the launch ends refused
/// (a-launch-makes-one-place-whole-or-leaves-nothing).
#[test]
fn a_make_that_a_stop_cut_off_is_no_made_place() {
    let cases = [
        (false, Some("try-1")),
        (false, None),
        (true, Some("try-1")),
        (true, None),
    ];
    for (theirs, id) in cases {
        kit::run(Setup::default(), move |kit| async move {
            let mut queued = Queued::open(kit).await;
            let asked = queued.core(move |of, engine| {
                let launch = Launch {
                    id: id.map(Into::into),
                    ..launch("fix", "one", Some("x"))
                };
                of.place.hold_makes().halt(NEVER_ANSWERS);
                let asked = halted(|| engine().launch(&launch)).expect("the make is asked");
                of.place.hold_makes().open();
                let held = engine().held(&World::id("fix", "one")).expect("the place");
                let place = &held.state.place;
                let branch = if theirs { "theirs" } else { &place.branch };
                let (at, from) = (&place.location, &place.base_revision);
                let made = of.place.make(REPOSITORY, from, branch, at);
                assert_eq!(made, MakeOutcome::Made);
                if !theirs {
                    let holds = Holds {
                        uncommitted: vec!["README.md".into()],
                        lock: Some("initializing".into()),
                        ..Holds::default()
                    };
                    of.place.set_holds(at, holds);
                }
                asked
            });
            assert_eq!(asked.await, NEVER_ANSWERS);
            queued.world.host.restart();
            queued.starts_again().await;
            let mut looked = queued.acts("create_worktree").await;
            for _ in 0..100 {
                if looked[0].2.is_some() {
                    break;
                }
                tokio::time::sleep(Duration::from_secs(1)).await;
                looked = queued.acts("create_worktree").await;
            }
            let (outcome, words) = looked[0].2.clone().expect("the make's end");
            assert_eq!(outcome, "failed", "{words}");
            let after = queued.core(|of, engine| {
                let id = World::id("fix", "one");
                for _ in 0..3 {
                    engine().settle(Some(&id));
                    of.host.advance(1);
                }
                let counts = [of.place.log.count("ready"), of.terminal.log.count("open")];
                // Nothing made such a place ready, so no teardown runs.
                assert_eq!(of.place.log.count("remove"), 0, "teardowns");
                let removes = of.place.log.count("let_go");
                let held = engine().held(&id).is_some();
                let said = match held {
                    true => format!("{:?}", engine().status(Some(&id))),
                    false => format!("{:?}", engine().launch(&launch("fix", "one", Some("x")))),
                };
                (of.place.exists(&id.0), counts, removes, held, said)
            });
            let (stands, counts, removes, held, said) = after.await;
            let goes_on = !theirs && id.is_some();
            let once = usize::from(goes_on);
            assert_eq!(counts, [once, once], "the setups and the agents");
            assert_eq!(held, goes_on, "whether the launch goes on");
            assert_eq!(removes > 0, !theirs, "whether a removal was asked");
            // Somebody else's, the launch's made anew, or the next launch's.
            assert!(stands, "nothing stands at the location");
            assert!(!said.contains("a make was cut off there"), "{said}");
            assert_eq!(said.contains("already stands"), theirs, "{said}");
            queued.shut().await;
        });
    }
}

/// place-decisions' turn that a stop cut: flume host stops as the turn that
/// claims a submit has decided and commits, so nothing of the turn stands.
/// The same request asked again of the next flume host is taken once.
#[test]
fn a_submits_turn_cut_before_its_commit_does_not_count() {
    kit::run(Setup::default(), |kit| async move {
        let mut queued = Queued::open(kit).await;
        queued
            .core(|of, engine| {
                let id = World::id("fix", "one");
                of.queue
                    .plan_submits(vec![Plan::Refuse("not now".into()), Plan::Hold]);
                launched(&engine().launch(&launch("fix", "one", Some("x")))).expect("the launch");
                engine().settle(Some(&id));
                deliver_fix(of, &id);
                engine().settle(Some(&id));
            })
            .await;
        let before = queued.acts("submit").await;
        assert_eq!(before.len(), 1, "the submit that was refused: {before:?}");

        // The claim of a submit writes the one text that its act is given,
        // and no turn before it in this retry writes any.
        let cut = Arc::new(AtomicBool::new(false));
        let reached = cut.clone();
        let asked = queued.core(move |of, engine| {
            of.store.files.before_next_material(move || {
                reached.store(true, Ordering::SeqCst);
                Halted::end("flume host stops in the turn")
            });
            let id = World::id("fix", "one");
            engine()
                .retry(&id, Retry::Submission, None, false)
                .refusal()
                .is_some()
        });
        assert!(asked.await, "the retry whose turn was cut was answered");
        assert!(cut.load(Ordering::SeqCst), "no turn was cut");

        queued.world.host.restart();
        queued.starts_again().await;
        assert_eq!(queued.acts("submit").await, before, "the turn that was cut");
        assert_eq!(
            queued.world.queue.log.count("submit"),
            1,
            "the submits asked"
        );
        queued
            .core(|of, engine| {
                let id = World::id("fix", "one");
                let retried = engine().retry(&id, Retry::Submission, None, false);
                assert!(retried.refusal().is_none(), "the retry: {retried:?}");
                for _ in 0..3 {
                    engine().settle(Some(&id));
                    of.host.advance(1);
                }
            })
            .await;
        let after = queued.acts("submit").await;
        assert_eq!(after.len(), 2, "the submits: {after:?}");
        let result = after[1].2.as_ref().map(|(result, _)| result.as_str());
        assert_eq!(result, Some("done"), "how the second submit ended");
        assert_eq!(
            queued.world.queue.log.count("submit"),
            2,
            "the submits asked"
        );
        queued.shut().await;
    });
}

/// merge-queue-profile's "Asked twice, its first answer lost": flume host
/// ends while the merge queue has a submit that it gave no answer to. The
/// next flume host asks for the same submission by the same number, which is
/// the one that the event of the answer holds. A refused submission is
/// counted, so the one after it has a number of its own.
#[test]
fn a_submission_asked_twice_carries_one_number() {
    kit::run(Setup::default(), |kit| async move {
        let mut queued = Queued::open(kit).await;
        let asked = queued.core(|of, engine| {
            let id = World::id("fix", "one");
            of.queue
                .plan_submits(vec![Plan::Refuse("not now".into()), Plan::Hold]);
            launched(&engine().launch(&launch("fix", "one", Some("x")))).expect("the launch");
            engine().settle(Some(&id));
            deliver_fix(of, &id);
            engine().settle(Some(&id));
            of.queue.hold_submits().halt(NEVER_ANSWERS);
            halted(|| engine().retry(&id, Retry::Submission, None, false))
                .expect("the submit is asked")
        });
        assert_eq!(asked.await, NEVER_ANSWERS);

        queued.world.host.restart();
        queued.starts_again().await;
        let drive = queued.drive.clone();
        let queued_as = queued.core(move |of, engine| {
            let id = World::id("fix", "one");
            of.queue.hold_none();
            for _ in 0..3 {
                engine().settle(Some(&id));
                of.host.advance(1);
            }
            let places = engine().places_of_drive(LOCAL_DRIVE).expect("the places");
            let events = drive.events_of(&places[0]).expect("the events");
            let queued = events
                .iter()
                .filter(|event| event.name() == "v10.SubmissionQueued");
            queued
                .map(|event| event.args()["submission_number"].clone())
                .collect::<Vec<_>>()
        });
        assert_eq!(queued_as.await, [2], "the number that its event holds");
        let asked = queued.world.queue.asked_as();
        let numbers: Vec<u32> = asked.iter().map(|of| of.number).collect();
        assert_eq!(numbers, [1, 2, 2], "the submits asked: {asked:?}");
        assert_eq!(asked[1], asked[2], "the one submission's two asks");
        queued.shut().await;
    });
}

/// merge-queue-profile's "A commit made after a submit that a stop cut off":
/// the merge queue made an entry of the submit, and nobody heard its answer.
/// The branch has a commit more once flume host starts again, whether the
/// entry is queued or landed by then. The next submission has that commit,
/// under the next number, and the earlier entry's landing ends nothing.
#[test]
fn a_commit_after_a_cut_off_submit_is_submitted_under_the_next_number() {
    for landed in [false, true] {
        kit::run(Setup::default(), move |kit| async move {
            let mut queued = Queued::open(kit).await;
            let asked = queued.core(|of, engine| {
                let id = World::id("fix", "one");
                of.queue.reads_numbers();
                of.queue.plan_submits(vec![Plan::Hold, Plan::Hold]);
                launched(&engine().launch(&launch("fix", "one", Some("x")))).expect("the launch");
                engine().settle(Some(&id));
                deliver_fix(of, &id);
                of.queue.halted_makes_its_entry(true);
                of.queue.hold_submits().halt(NEVER_ANSWERS);
                halted(|| engine().settle(Some(&id))).expect("the submit is asked")
            });
            assert_eq!(asked.await, NEVER_ANSWERS);

            queued.world.host.restart();
            queued.starts_again().await;
            let drive = queued.drive.clone();
            let after = queued.core(move |of, engine| {
                let id = World::id("fix", "one");
                of.queue.hold_none();
                // The queue lands the head that the branch has by then.
                if landed {
                    of.queue.decide(REPOSITORY, "fix/one", Plan::Land);
                }
                let head = of.commit("fix/one", &["src/later.rs"]);
                for _ in 0..3 {
                    engine().settle(Some(&id));
                    of.host.advance(1);
                }
                let held = engine().held(&id).expect("the place").state;
                let own = held.submission.id.clone().expect("its submission");
                let entries = of.queue.submissions(REPOSITORY, "fix/one");
                let at = entries.iter().find(|entry| entry.id == own);
                assert_eq!(entries.len(), 2, "the entries: {entries:?}");
                assert_eq!(at.and_then(|entry| entry.head.clone()), Some(head));
                assert_eq!(held.submission.submits, 2, "the submission's number");
                let places = engine().places_of_drive(LOCAL_DRIVE).expect("the places");
                let events = drive.events_of(&places[0]).expect("the events");
                let queued = events
                    .iter()
                    .filter(|event| event.name() == "v10.SubmissionQueued");
                queued
                    .map(|event| event.args()["submission_number"].clone())
                    .collect::<Vec<_>>()
            });
            assert_eq!(after.await, [2], "the number that its event holds");
            let asked = queued.world.queue.asked_as();
            let numbers: Vec<u32> = asked.iter().map(|of| of.number).collect();
            assert_eq!(numbers, [1, 1, 2], "the submits asked: {asked:?}");
            queued.shut().await;
        });
    }
}
