//! What one settle of one place and one restart of a stage read and ask,
//! counted over the stores that flume host opens and the fakes of the
//! terminal and the merge queue. Each counts reads and calls, and asserts no
//! time (a-settle-reads-only-the-places-where-something-is-pending).

use crate::real_stores::RealStores;
use flume_conformance::engine::settling::deliver_fix;
use flume_conformance::engine::world::{kind, launch, launched, World, REPOSITORY};
use flume_core::{Engine, Retry};
use flume_fakes::Plan;
use flume_seams::{
    AgentState, DriveStore, Event, HostRecords, Launch, PlaceId, StageState, SubmissionState,
    LOCAL_DRIVE,
};
use serde_json::json;
use weir_resident::kit::{self, Setup};

/// The branches of the repository, but those of its places.
const BRANCHES: usize = 700;

/// The branch of the base place, which each other place is cut from.
const BASE: &str = "train/spring";

/// A branch of the repository that a hand submits, no place's.
const BY_HAND: &str = "topic/n000";

/// The merge queue's calls that ask for the records of a base or a branch.
const OF_RECORDS: [&str; 4] = ["status", "read_submission", "read_entry", "read_taken"];

/// What a store read of its log and gave out in one act.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Read {
    rows: u64,
    read_before: u64,
    checked: u64,
    given: u64,
}

/// What one act read of the drive's store and the computer's, and each call
/// that it made of the terminal and of the merge queue, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Cost {
    drive: Read,
    host: Read,
    terminal: Vec<String>,
    queue: Vec<String>,
}

impl Cost {
    /// The calls of the merge queue whose name is one of `names`.
    fn asked(&self, names: &[&str]) -> usize {
        let named = |call: &&String| {
            names
                .iter()
                .any(|name| call.split(' ').next() == Some(name))
        };
        self.queue.iter().filter(named).count()
    }

    /// The agents whose state the terminal was asked for.
    fn states(&self) -> Vec<&str> {
        let calls = self.terminal.iter();
        calls
            .filter_map(|call| call.strip_prefix("state "))
            .collect()
    }

    /// Nothing that was read before is read again, and each row once.
    fn reads_the_new_alone(&self, what: &str) {
        for (store, read) in [("drive", self.drive), ("host", self.host)] {
            assert_eq!(read.read_before, 0, "{what}: old rows of the {store}");
            assert_eq!(read.rows, read.checked, "{what}: the rows of the {store}");
        }
    }
}

/// What `act` costs over `real`.
fn cost(real: &RealStores, act: impl FnOnce()) -> Cost {
    let counts = || {
        [real.drive.counts(), real.host.counts()].map(|of| Read {
            rows: of.rows,
            read_before: of.read_before,
            checked: of.checked,
            given: of.given,
        })
    };
    real.world.terminal.log.clear();
    real.world.queue.log.clear();
    let before = counts();
    act();
    let after = counts();
    let of = |at: usize| Read {
        rows: after[at].rows - before[at].rows,
        read_before: after[at].read_before - before[at].read_before,
        checked: after[at].checked - before[at].checked,
        given: after[at].given - before[at].given,
    };
    Cost {
        drive: of(0),
        host: of(1),
        terminal: real.world.terminal.log.calls(),
        queue: real.world.queue.log.calls(),
    }
}

/// A fix named `name` on the base place's branch, its code begun and its
/// agent at work.
fn at_work(world: &World, engine: &Engine, name: &str) -> PlaceId {
    let given = Launch {
        base: BASE.into(),
        ..launch("fix", name, Some("x"))
    };
    launched(&engine.launch(&given)).expect("the launch");
    let id = World::id("fix", name);
    engine.settle(Some(&id));
    let held = engine.held(&id).expect("the fix").state;
    assert_eq!(held.stages[0].state, StageState::Begun, "{name}'s code");
    let code = World::identity("fix", name, "code", 1);
    world.terminal.set_state(&code, AgentState::Working);
    id
}

/// Changes the priority of the place at `id` with an event that the store
/// takes past the core, so that no act reads beside the settle after it.
fn one_event(real: &RealStores, engine: &Engine, id: &PlaceId) {
    assert_eq!(engine.priority(id, 4).refusal(), None);
    engine.settle(Some(id));
    let places = real.drive.places().expect("the places");
    let of = places
        .iter()
        .find(|of| id.0.ends_with(&format!("--{}", of.launch.name)))
        .expect("the place in the store");
    let events = real.drive.events_of(&of.id).expect("its events");
    let changed = events
        .iter()
        .rfind(|event| event.name().ends_with("PlacePriorityChanged"))
        .expect("the change of the priority");
    let mut args = changed.args();
    args["priority"] = json!(7);
    let event = Event::read(changed.name(), args).expect("the event");
    assert_eq!(real.drive.commit(&[event]), Ok(1));
}

/// The cost of each settle that the proof counts, by its name, with `among`
/// fixes on the base place's branch in a repository of 700 branches.
fn settles(real: &RealStores, among: usize) -> Vec<(&'static str, Cost)> {
    let world = &real.world;
    let engine = real.engine();
    // As flume host starts, after which its acts know the places from memory.
    engine.on_host_start();
    world.keep_watch();
    world.queue.moves_on_its_own();
    let main = world.git.branch_head(REPOSITORY, "main").expect("main");
    for n in 0..BRANCHES {
        let branch = format!("topic/n{n:03}");
        world.git.set_branch(REPOSITORY, &branch, &main);
    }

    world
        .kinds
        .set_kinds(REPOSITORY, vec![kind("train", true, vec![])]);
    launched(&engine.launch(&launch("train", "spring", None))).expect("the base place");
    let base = World::id("train", "spring");
    let working = at_work(world, &engine, "working");
    let submitted = at_work(world, &engine, "submitted");
    world.queue.plan_submits(vec![Plan::Hold]);
    deliver_fix(world, &submitted);
    let code = World::identity("fix", "submitted", "code", 1);
    world.terminal.set_state(&code, AgentState::Waiting);
    for n in 2..among {
        at_work(world, &engine, &format!("n{n:03}"));
    }
    // Each settles until nothing is left for it to do.
    for _ in 0..3 {
        for id in [&working, &submitted, &base] {
            engine.settle(Some(id));
        }
    }
    let submits = world.queue.log.count("submit");
    assert_eq!(submits, 1, "the submission");
    let places = engine.places_of_drive(LOCAL_DRIVE).expect("the places");
    assert_eq!(places.len(), among + 1, "the places");

    let settle = |id: &PlaceId| cost(real, || drop(engine.settle(Some(id))));
    let mut costs = vec![];
    one_event(real, &engine, &working);
    costs.push(("a place at work", settle(&working)));
    world
        .queue
        .hand_submission(REPOSITORY, BY_HAND, BASE, SubmissionState::Waiting);
    costs.push(("a submitted place, its base moved", settle(&submitted)));
    costs.push(("a submitted place", settle(&submitted)));
    one_event(real, &engine, &base);
    costs.push(("a base place", settle(&base)));
    costs
}

/// [`settles`] over stores of their own.
fn settles_among(among: usize) -> Vec<(&'static str, Cost)> {
    kit::run(Setup::default(), move |kit| async move {
        let real = RealStores::open(&kit).await;
        kit.tasks().core(move |_| settles(&real, among)).await
    })
}

/// settling's "One among 20 and one among 200", "A submitted place" and "A
/// base place".
#[test]
fn one_settle_costs_the_same_among_20_places_and_200() {
    let few = settles_among(20);
    for (what, cost) in &few {
        cost.reads_the_new_alone(what);
        assert!(cost.asked(&OF_RECORDS) <= 1, "{what}: {:?}", cost.queue);
    }
    let [working, moved, unmoved, base] = &few[..] else {
        panic!("four settles are counted: {few:?}");
    };
    let code = World::identity("fix", "working", "code", 1).to_string();
    assert_eq!(working.1.states(), [code.as_str()], "the agents asked for");
    assert!(working.1.drive.rows >= 1, "the event is read");
    assert_eq!(working.1.asked(&["inbox"]), 0, "nothing is submitted");
    assert_eq!(moved.1.asked(&OF_RECORDS), 1, "{:?}", moved.1.queue);
    assert_eq!(unmoved.1.asked(&OF_RECORDS), 0, "{:?}", unmoved.1.queue);
    for (what, cost) in [moved, unmoved] {
        assert_eq!(cost.asked(&["inbox"]), 1, "{what}: {:?}", cost.queue);
    }
    assert_eq!(base.1.states(), Vec::<&str>::new(), "it has no agent");
    assert!(base.1.drive.rows >= 1, "the event is read");

    assert_eq!(settles_among(200), few, "among 200 places and among 20");
}

/// What each read that a settle makes of one place gives out, by its name,
/// with `among` places on one base, and what that place's settle gives out
/// after one new event of it. Nobody keeps watch over the stores, so each
/// launch settles every place first, as a watch does over time.
fn given_of_one(real: &RealStores, among: usize) -> Vec<(&'static str, [u64; 2])> {
    let world = &real.world;
    let engine = real.engine();
    engine.on_host_start();
    world.queue.moves_on_its_own();
    world
        .kinds
        .set_kinds(REPOSITORY, vec![kind("train", true, vec![])]);
    launched(&engine.launch(&launch("train", "spring", None))).expect("the base place");
    let id = at_work(world, &engine, "one");
    for n in 1..among {
        at_work(world, &engine, &format!("n{n:03}"));
    }
    engine.settle(Some(&id));

    let (drive, host) = (&real.drive, &real.host);
    let of = host.registered_at(&id.0).expect("the registration");
    let of = of.expect("the place's id");
    let events = drive.events_of(&of).expect("its events");
    assert!(events.iter().all(|event| event.place() == Some(&of)));
    let records = host.records_of(&of).expect("its records");
    assert!(records.iter().all(|record| record.place() == Some(&of)));

    let given = |act: &dyn Fn()| {
        let cost = cost(real, act);
        [cost.drive.given, cost.host.given]
    };
    let mut every = vec![
        ("its events", given(&|| drop(drive.events_of(&of)))),
        ("its facts", given(&|| drop(drive.place(&of)))),
        ("its records", given(&|| drop(host.records_of(&of)))),
        ("its path", given(&|| drop(host.registered_at(&id.0)))),
    ];
    one_event(real, &engine, &id);
    every.push(("its settle", given(&|| drop(engine.settle(Some(&id))))));
    every
}

/// settling's "One among 3 and one among 30".
#[test]
fn a_place_is_given_as_much_among_3_places_as_among_30() {
    let among = |among| {
        kit::run(Setup::default(), move |kit| async move {
            let real = RealStores::open(&kit).await;
            let given = kit.tasks().core(move |_| given_of_one(&real, among));
            given.await
        })
    };
    assert_eq!(among(30), among(3), "among 30 places and among 3");
}

/// settling's "Nine restarts of one stage".
#[test]
fn the_ninth_restart_reads_no_more_old_rows_than_the_first() {
    kit::run(Setup::default(), |kit| async move {
        let real = RealStores::open(&kit).await;
        let restarts = kit.tasks().core(move |_| {
            let (world, engine) = (&real.world, real.engine());
            world.keep_watch();
            launched(&engine.launch(&launch("fix", "one", Some("x")))).expect("the launch");
            let id = World::id("fix", "one");
            engine.settle(Some(&id));
            let restart = |start: u32| {
                world
                    .terminal
                    .kill(&World::identity("fix", "one", "code", start));
                engine.settle(Some(&id));
                cost(&real, || {
                    let answer = engine.retry(&id, Retry::Current, None, false);
                    assert_eq!(answer.refusal(), None, "restart {start}");
                    engine.settle(Some(&id));
                })
            };
            (1..=9).map(restart).collect::<Vec<_>>()
        });
        for (n, cost) in restarts.await.iter().enumerate() {
            let what = format!("restart {}", n + 1);
            cost.reads_the_new_alone(&what);
            assert!(cost.drive.rows >= 1, "{what} is read");
            let opened = cost
                .terminal
                .iter()
                .filter(|call| call.starts_with("open "));
            assert_eq!(opened.count(), 1, "{what}: {:?}", cost.terminal);
        }
    });
}
