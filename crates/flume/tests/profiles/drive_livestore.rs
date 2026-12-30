//! The drive store's profile through LiveStore's Rust client
//! (each-tool-keeps-its-own-store-for-each-drive): the drive store seam's
//! scenarios against it, a store's folder with no backend, an attached
//! drive's store synced at its `host.toml`'s origin as its host and
//! refusing a move that another made, that store's sync once it reaches
//! no cloud, a store opened
//! again, a second leader refused, the store ended by its token, its
//! tables held to the fold of the same events, version 3's among them, one
//! place read by its id,
//! a launch, an end of a run and an answer of a move committed again, and
//! the wait on the moves with no answer.
//!
//! Each test runs through weir-resident's kit, on a runtime of one thread
//! with its clock paused: the store opened by `profiles::drive_store` in
//! the kit's state folder, and each call of the seam on the kit's blocking
//! pool through `Tasks::core`, as flume host's core calls run
//! (weir-residents-kit-makes-a-unit-test-the-easy-test,
//! the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock). A
//! store that a test shuts is opened on tasks of its own, as flume host
//! opens it on its own, and ends with their stop, as flume host's does.

use crate::common::{stopped, KeyRead};
use flume::profiles::drive::livestore::LiveStoreDrive;
use flume::profiles::{drive_store, host_store as open_host};
use flume_conformance::scenario::pass_all;
use flume_conformance::seams::drive::{self, launch_of, runs_of, DriveStoreHarness, RUN};
use flume_fakes::made_up_work_id;
use flume_seams::*;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use tokio::runtime::Handle;
use weir_resident::kit::{self, Setup};
use weir_resident::store::{CLIENT_ID, LEADER_LOCK, STORES};
use weir_resident::sync::Backend;
use weir_resident::tasks::Tasks;

/// A place's launch, version 3's, which the tests below search the store's
/// event log for, as each name they search for is its generated type's
/// (a-reader-names-each-event-by-its-stores-generated-definition).
const LAUNCHED: &str = name_of::<v3::PlaceLaunched>();

/// A run's end, version 1's.
const STAGE_ENDED: &str = name_of::<v1::StageEnded>();

/// A run's end that failed, version 2's.
const FAILED_END: &str = name_of::<v2::StageEnded>();

/// A move's answer.
const MOVE_ANSWERED: &str = name_of::<v1::MoveAnswered>();

/// A live control's answer.
const CONTROL_ANSWERED: &str = name_of::<v1::LiveControlAnswered>();

/// Each name that the tests below search the store's event log for.
const SEARCHED: [&str; 5] = [
    LAUNCHED,
    STAGE_ENDED,
    FAILED_END,
    MOVE_ANSWERED,
    CONTROL_ANSWERED,
];

/// drive-store-profile's "The names searched held to the definition": the
/// names that the tests search the event log for, and the check of them as
/// read answers nothing
/// (a-reader-names-each-event-by-its-stores-generated-definition).
#[test]
fn the_logs_searches_are_held_to_the_definition() {
    assert_eq!(
        SEARCHED,
        [
            "v3.PlaceLaunched",
            "v1.StageEnded",
            "v2.StageEnded",
            "v1.MoveAnswered",
            "v1.LiveControlAnswered",
        ]
    );
    // The tests that search for a launch or for a run's end commit version
    // 3's launch and the ends of versions 1 and 2, so no other version's is
    // ever in their log.
    let passed_over = [
        name_of::<v1::PlaceLaunched>(),
        name_of::<v9::PlaceLaunched>(),
        name_of::<v10::PlaceLaunched>(),
        name_of::<v10::StageEnded>(),
    ];
    assert_eq!(unclassed(&SEARCHED, &passed_over), Vec::<&str>::new());
}

/// flume's folders under the scratch folder `state`: `state` as its
/// state folder, and `data/` of it as its data folder, as weir-resident's
/// kit gives them.
fn folders(state: &Path) -> weir_resident::store::Folders {
    weir_resident::store::Folders {
        data: state.join("data"),
        state: state.to_path_buf(),
    }
}

/// flume's store, opened on tasks of its own as flume host opens it.
struct Opened {
    drive: Arc<LiveStoreDrive>,
    tasks: Tasks,
}

impl Opened {
    /// flume's store in the state folder `state`, as `profiles::drive_store`
    /// opens it.
    async fn at(state: &Path) -> Opened {
        let tasks = Tasks::new();
        let drive = drive_store(&folders(state), LOCAL_DRIVE, None, &tasks, Arc::default())
            .await
            .expect("the store opens");
        Opened {
            drive: Arc::new(drive),
            tasks,
        }
    }

    /// The store's end, as flume host's stop ends it: its tasks stopped,
    /// and returned once each has ended, the store's end among them.
    async fn stop(self) {
        stopped(&self.tasks).await;
    }
}

/// The conformance suite's harness, on a thread of the kit's blocking
/// pool: each opens flume's store in a folder of its own in the kit's
/// state folder, through the kit's runtime.
struct Harness {
    state: PathBuf,
    runtime: Handle,
    opened: Mutex<Option<Opened>>,
    /// The fresh store a case of weir's pack last ran over, and how many
    /// were opened, each in a scratch folder of its own.
    fresh: Mutex<(Option<Opened>, usize)>,
}

impl DriveStoreHarness for Harness {
    fn seam(&self) -> Arc<dyn DriveStore> {
        let opened = self.opened.lock().expect("the store");
        opened.as_ref().expect("the store is open").drive.clone()
    }

    /// A store of LiveStore's refuses no commit its schema takes, and the
    /// profile has no mode that refuses one for a test.
    fn refuse_commits(&self, _refuse: bool) -> bool {
        false
    }

    fn open_again(&self) {
        let mut held = self.opened.lock().expect("the store");
        let opened = held.take().expect("the store is open");
        self.runtime.block_on(opened.stop());
        *held = Some(self.runtime.block_on(Opened::at(&self.state)));
    }

    /// A store of its own in a fresh scratch state folder; the one
    /// before it stopped.
    fn fresh(&self) -> Arc<dyn DriveStore> {
        let mut fresh = self.fresh.lock().expect("the fresh store");
        if let Some(before) = fresh.0.take() {
            self.runtime.block_on(before.stop());
        }
        fresh.1 += 1;
        let state = self.state.join(format!("fresh-{}", fresh.1));
        let opened = self.runtime.block_on(Opened::at(&state));
        let drive = opened.drive.clone();
        fresh.0 = Some(opened);
        drive
    }
}

/// The drive store seam's scenarios over the profile, drive-store-profile's
/// "A store as it opens",
/// `offers_takes_and_declines_in_settled_order` and
/// `launch_and_end_events_after_a_number` among them: the harness opens
/// each store in a scratch state folder of its own through
/// `profiles::drive_store`, which speaks versions 1 to 10, and takes a
/// `v3.PlaceLaunched`, a `v4.Delivery`, a `v10.LaunchDeclined` and a
/// `v8.StageStarted`.
#[test]
fn the_drive_store_profile_passes_the_drive_store_scenarios() {
    kit::run(Setup::default(), |kit| async move {
        let runtime = Handle::current();
        let state = kit.state().to_path_buf();
        let made = AtomicUsize::new(0);
        kit.tasks()
            .core(move |_| {
                pass_all("drive store", &drive::scenarios(), || {
                    let state =
                        state.join(format!("harness-{}", made.fetch_add(1, Ordering::Relaxed)));
                    let opened = runtime.block_on(Opened::at(&state));
                    Harness {
                        state,
                        runtime: runtime.clone(),
                        opened: Mutex::new(Some(opened)),
                        fresh: Mutex::new((None, 0)),
                    }
                })
            })
            .await;
    });
}

/// A place launched on the branch `branch`, as `PlaceFacts` gives it.
fn launched_on(id: &str, branch: &str) -> PlaceFacts {
    PlaceFacts::launched(
        id,
        None,
        LaunchFacts {
            name: "store-drives".into(),
            kind: "flume/fix@2".into(),
            repository: Some("madswan/atlas".into()),
            branch: branch.into(),
            base: "main".into(),
            launched_at: "2026-11-30T09:15:00Z".into(),
            stream: Some(DEFAULT_STREAM.into()),
            priority: Some(0),
            launch_id: None,
            elaboration: None,
        },
    )
}

/// A place launched, as `PlaceFacts` gives it.
fn a_place(id: &str) -> PlaceFacts {
    launched_on(id, "fix/store-drives")
}

const PLACE: &str = "0af7651916cd43dd8448eb211c80319c";

/// A place that version 10's events launch and end.
const DECIDED_PLACE: &str = "7c1d9be2a4f04c6fb0e35d28916a7f43";

/// A delivery event of version 4 holding `event`.
fn delivery_event(event: weir_delivery::Event) -> Event {
    event_of_delivery(&event).expect("a delivery's event")
}

/// drive-store-profile's "Delivery events of a store of local" and "Read
/// again after an opening": a store of `local`
/// gives the delivery events its own copy committed after a
/// number, each with its number in the store's order, the confirmation's
/// past the delivery's, and no event of version 1; read after the
/// delivery's number, the confirmation alone; and once shut and opened
/// again, the same two with the same numbers
/// (a-reader-keeps-its-own-position).
#[test]
fn the_profile_reads_its_delivery_events_after_a_number() {
    kit::run(Setup::default(), |kit| async move {
        let opened = Opened::at(kit.state()).await;
        let key = "fix--store-drives/0a1b2c3d/over/dropped";
        let weir_delivery::Recorded::Add(delivery) = weir_delivery::record(
            &[],
            key,
            "fix--store-drives dropped",
            &["ops"],
            "2026-11-30T09:20:00Z",
            604_800,
        )
        .expect("recorded") else {
            panic!("a first record held its key");
        };
        let weir_delivery::Confirmed::Add(confirmed) = weir_delivery::confirm(
            &[weir_delivery::Numbered {
                number: weir_delivery::Number::new(1).expect("a number"),
                writer: "here".into(),
                event: delivery.clone().into(),
            }],
            key,
            "ops",
            "2026-11-30T09:30:00Z",
        )
        .expect("confirmed") else {
            panic!("a first confirm was before the position");
        };
        let mut place = a_place(PLACE);
        place.ended = Some(EndedFacts {
            outcome: "dropped".into(),
            commit: None,
            ended_at: "2026-11-30T09:25:00Z".into(),
            launch_id: None,
            reason: None,
            head: None,
        });
        let events = vec![
            launch_of(&place),
            delivery_event(delivery.into()),
            place.ended_event().expect("its end"),
            delivery_event(confirmed[0].clone()),
        ];
        let drive = opened.drive.clone();
        let (first, after) = kit
            .tasks()
            .core(move |_| {
                for event in &events {
                    drive
                        .commit(std::slice::from_ref(event))
                        .unwrap_or_else(|why| panic!("{}: {why}", event.name()));
                }
                let first = drive.deliveries(0).expect("read after 0");
                let after = drive
                    .deliveries(first.events[0].number.get())
                    .expect("read after the delivery");
                (first, after)
            })
            .await;
        let events = &first.events;
        let read: Vec<&str> = events
            .iter()
            .map(|numbered| numbered.event.name())
            .collect();
        assert_eq!(read, ["Delivery", "Confirmation"]);
        assert!(events[0].number < events[1].number, "{first:?}");
        assert_eq!(first.settled, events[1].number.get(), "the settled order");
        assert_eq!(
            (after.events, after.settled),
            (events[1..].to_vec(), first.settled),
            "read after the delivery's number"
        );
        opened.stop().await;
        let again = Opened::at(kit.state()).await;
        let drive = again.drive.clone();
        let reread = kit
            .tasks()
            .core(move |_| drive.deliveries(0).expect("read after 0 again"))
            .await;
        assert_eq!(reread, first, "read again after an opening");
        again.stop().await;
    });
}

/// drive-store-profile's "Launch and end events of a store of local" and
/// "Read again after an opening": a store of `local`
/// gives the launch and end events of every writer after a number,
/// each with its number in the store's settled order, the numbers rising,
/// and no delivery; read after the first end's number, the second place's
/// launch and then the launch and the end of a place of version 10, which
/// the store gives with both; and once shut and opened again, the same five
/// with the same numbers (a-reader-keeps-its-own-position).
#[test]
fn the_profile_reads_its_launch_and_end_events_after_a_number() {
    kit::run(Setup::default(), |kit| async move {
        let opened = Opened::at(kit.state()).await;
        let weir_delivery::Recorded::Add(delivery) = weir_delivery::record(
            &[],
            "fix--store-drives/0a1b2c3d/stage/code/1/delivered",
            "fix--store-drives delivered",
            &["ops"],
            "2026-11-30T09:20:00Z",
            604_800,
        )
        .expect("recorded") else {
            panic!("a first record held its key");
        };
        let mut place = a_place(PLACE);
        place.ended = Some(EndedFacts {
            outcome: "dropped".into(),
            commit: None,
            ended_at: "2026-11-30T09:25:00Z".into(),
            launch_id: None,
            reason: None,
            head: None,
        });
        let mut second = launched_on("4bf92f3577b34da6a3ce929d0e0e4736", "fix/other-drives");
        second.launch.stream = Some("work".into());
        second.launch.priority = Some(5);
        let launches = vec![
            launch_of(&place),
            place.ended_event().expect("its end"),
            launch_of(&second),
        ];
        // A place of version 10, by its launch and its end as the schema's
        // examples give them.
        let of_version_ten = |event: &str| {
            let mut example = examples_in(10, event).remove(0);
            example["place_id"] = DECIDED_PLACE.into();
            Event::read(&format!("v10.{event}"), example).expect("an event of version 10")
        };
        let launches: Vec<Event> = launches
            .into_iter()
            .chain([
                of_version_ten("PlaceLaunched"),
                of_version_ten("PlaceEnded"),
            ])
            .collect();
        let mut events = launches.clone();
        events.insert(1, delivery_event(delivery.into()));
        let drive = opened.drive.clone();
        let (first, after, decided) = kit
            .tasks()
            .core(move |_| {
                for event in &events {
                    drive
                        .commit(std::slice::from_ref(event))
                        .unwrap_or_else(|why| panic!("{}: {why}", event.name()));
                }
                let first = drive.launches(0).expect("read after 0");
                let after = drive.launches(first[1].number).expect("read after the end");
                let decided = drive.place(DECIDED_PLACE).expect("the place's read");
                (first, after, decided)
            })
            .await;
        let read: Vec<Event> = first
            .iter()
            .map(|numbered| numbered.event.clone())
            .collect();
        assert_eq!(read, launches, "read after 0");
        let decided = decided.expect("the store holds the place of version 10");
        assert_eq!(Some(decided.launch), launches[3].launch(), "its launch");
        assert_eq!(decided.ended, launches[4].end(), "its end");
        assert!(
            first.windows(2).all(|pair| pair[0].number < pair[1].number),
            "{first:?}"
        );
        assert_eq!(after, first[2..].to_vec(), "read after the end's number");
        opened.stop().await;
        let again = Opened::at(kit.state()).await;
        let drive = again.drive.clone();
        let reread = kit
            .tasks()
            .core(move |_| drive.launches(0).expect("read after 0 again"))
            .await;
        assert_eq!(reread, first, "read again after an opening");
        again.stop().await;
    });
}

/// Planning's offer of `LAUNCH` at `lease`, expiring at `expires_at`.
fn offered(lease: i64, expires_at: &str) -> Event {
    Event::read(
        "v1.LaunchOffered",
        serde_json::json!({
            "launch": LAUNCH,
            "lease": lease,
            "expires_at": expires_at,
            "repository": "acme/atlas",
            "kind": "flume/fix@2",
            "name": "store-drives",
            "brief": "Give each drive its store.",
            "base": "main",
            "stream": null,
            "priority": 0,
            "intent": null,
            "hold_submission": false,
        }),
    )
    .expect("an offer")
}

const LAUNCH: &str = "c0ffee00-1234-4abc-9def-0123456789ab";

/// The place of another host's take.
const OTHER: &str = "4bf92f3577b34da6a3ce929d0e0e4736";

/// drive-store-profile's "Offers, takes and declines of a store of local"
/// and "Read again after an opening": a store of `local` has no backend,
/// so its whole log is settled and every writer's event in it is given,
/// planning's offers and another host's take as its sync would bring
/// them, and the host's own decline; and the store opened again gives
/// the same (one-host-at-a-time-holds-a-launchs-numbered-lease).
#[test]
fn the_profile_reads_offers_takes_and_declines_in_settled_order() {
    kit::run(Setup::default(), |kit| async move {
        let opened = Opened::at(kit.state()).await;
        let at = "2026-12-11T09:30:00Z";
        let brought = vec![
            offered(1, "2026-12-11T10:00:00Z"),
            lease_taken_event(LAUNCH, 1, OTHER, Some("hst-other"), at),
            offered(2, "2026-12-11T11:00:00Z"),
        ];
        let declined = launch_declined_event(
            LAUNCH,
            2,
            "hst-this",
            "room",
            "a stage waits for room in the stream work",
            at,
        );
        let drive = opened.drive.clone();
        let offers = kit
            .tasks()
            .core(move |_| {
                for event in &brought {
                    drive
                        .commit(std::slice::from_ref(event))
                        .unwrap_or_else(|why| panic!("{}: {why}", event.name()));
                }
                drive.commit(&[declined]).expect("the decline");
                let offers = drive.offers().expect("the offers");
                let of = |launch: &str| drive.offer_of(launch).expect("the launch's offer");
                assert_eq!(of(LAUNCH).as_ref(), offers.first(), "the launch's alone");
                assert_eq!(of(OTHER), None, "a launch that nothing offers");
                offers
            })
            .await;
        assert_eq!(offers.len(), 1, "{offers:?}");
        let offer = &offers[0];
        assert_eq!(offer.lease, 2);
        assert_eq!(offer.expires_at(2), Some("2026-12-11T11:00:00Z"));
        let first = offer.number(1).expect("lease 1");
        let takes: Vec<(&str, Option<&str>)> = first
            .takes
            .iter()
            .map(|take| (take.place.as_str(), take.host.as_deref()))
            .collect();
        assert_eq!(takes, [(OTHER, Some("hst-other"))]);
        let second = offer.number(2).expect("lease 2");
        let declines: Vec<(&str, &str, &str)> = second
            .declines
            .iter()
            .map(|decline| {
                (
                    decline.host.as_str(),
                    decline.reason.as_str(),
                    decline.words.as_str(),
                )
            })
            .collect();
        assert_eq!(
            declines,
            [(
                "hst-this",
                "room",
                "a stage waits for room in the stream work"
            )]
        );
        opened.stop().await;
        let again = Opened::at(kit.state()).await;
        let drive = again.drive.clone();
        let reread = kit
            .tasks()
            .core(move |_| drive.offers().expect("the offers again"))
            .await;
        assert_eq!(reread, offers, "read again after an opening");
        again.stop().await;
    });
}

/// drive-store-profile's "An offer of version 7": it takes its launch's
/// row, by which the wait on the offers wakes, and is given with its
/// parameters byte for byte, also by the store opened again, as an offer
/// written before flume host started is.
#[test]
fn an_offer_of_version_7_is_given_with_its_parameters() {
    const PARAMETERS: &str = "{\"unit\": \"it's one\"}\r\n{{brief}} $HOME\n\n";
    kit::run(Setup::default(), |kit| async move {
        let mut args = offered(2, "2026-12-11T11:00:00Z").args();
        args["parameters"] = PARAMETERS.into();
        let brought = [
            offered(1, "2026-12-11T10:00:00Z"),
            Event::read("v7.LaunchOffered", args).expect("an offer of version 7"),
        ];
        let opened = Opened::at(kit.state()).await;
        let drive = opened.drive.clone();
        kit.tasks()
            .core(move |_| drive.commit(&brought).expect("the offers taken"))
            .await;
        opened.stop().await;
        let again = Opened::at(kit.state()).await;
        assert_eq!(
            offers_and_takes(&again.drive).await,
            [format!("{LAUNCH} 2 2026-12-11T11:00:00Z")]
        );
        let drive = again.drive.clone();
        let offers = kit
            .tasks()
            .core(move |_| drive.offers().expect("the offers"))
            .await;
        assert_eq!(offers.len(), 1, "{offers:?}");
        assert_eq!(offers[0].lease, 2);
        assert_eq!(offers[0].offer.parameters.as_deref(), Some(PARAMETERS));
        again.stop().await;
    });
}

/// drive-store-profile's "An offer of version 9": it takes its launch's row
/// too, and is given with its planned work, also by the store opened again.
#[test]
fn an_offer_of_version_9_is_given_with_its_planned_work() {
    kit::run(Setup::default(), |kit| async move {
        let mut args = offered(2, "2026-12-11T11:00:00Z").args();
        let fields = args.as_object_mut().expect("an object");
        fields.remove("hold_submission");
        args["parameters"] = serde_json::Value::Null;
        args["planned_work"] = serde_json::json!({"type": "unit", "id": made_up_work_id("u-1")});
        let brought = [
            offered(1, "2026-12-11T10:00:00Z"),
            Event::read("v9.LaunchOffered", args).expect("an offer of version 9"),
        ];
        let opened = Opened::at(kit.state()).await;
        let drive = opened.drive.clone();
        kit.tasks()
            .core(move |_| drive.commit(&brought).expect("the offers taken"))
            .await;
        opened.stop().await;
        let again = Opened::at(kit.state()).await;
        assert_eq!(
            offers_and_takes(&again.drive).await,
            [format!("{LAUNCH} 2 2026-12-11T11:00:00Z")]
        );
        let drive = again.drive.clone();
        let offers = kit
            .tasks()
            .core(move |_| {
                let offers = drive.offers().expect("the offers");
                let alone = drive.offer_of(LAUNCH).expect("the launch's offer");
                assert_eq!(alone.as_ref(), offers.first(), "the launch's alone");
                offers
            })
            .await;
        assert_eq!(offers.len(), 1, "{offers:?}");
        assert_eq!(offers[0].lease, 2);
        let work = offers[0].offer.planned_work.as_ref().expect("its work");
        assert_eq!(
            (work.type_.as_str(), &work.id),
            ("unit", &made_up_work_id("u-1"))
        );
        again.stop().await;
    });
}

/// drive-store-profile's "A store of version 9's names": the events that a
/// flume before version 10 wrote keep the names that they have there, so a
/// store that holds them gives its place, the place's waits for room, and
/// its launch's offer with the decline, also once it is opened again.
#[test]
fn a_store_of_version_9_with_the_older_names_still_reads() {
    kit::run(Setup::default(), |kit| async move {
        let place = launched_on(PLACE, "fix/store-drives");
        let mut offer = offered(1, "2026-12-11T11:00:00Z").args();
        let fields = offer.as_object_mut().expect("an object");
        fields.remove("hold_submission");
        offer["parameters"] = Value::Null;
        offer["planned_work"] = Value::Null;
        let declined = serde_json::json!({
            "launch": LAUNCH,
            "lease": 1,
            "host": "hst-this",
            "lack": "room",
            "words": "a stage waits for room in the stream work",
            "at": "2026-12-11T10:01:00Z",
        });
        let held = [
            launch_of(&place),
            place.wait_began_event("code", "2026-12-11T10:02:00Z"),
            place.wait_ended_event("code", "2026-12-11T10:03:00Z"),
            place.wait_began_event("verify", "2026-12-11T10:04:00Z"),
            Event::read("v9.LaunchOffered", offer).expect("an offer of version 9"),
            Event::read("v5.LaunchDeclined", declined).expect("a decline of version 5"),
        ];
        let names: Vec<&str> = held.iter().map(Event::name).collect();
        assert_eq!(
            names,
            [
                "v3.PlaceLaunched",
                "v3.RoomWaitBegan",
                "v3.RoomWaitEnded",
                "v3.RoomWaitBegan",
                "v9.LaunchOffered",
                "v5.LaunchDeclined",
            ]
        );
        let folded = Places::of(&held).places();
        let opened = Opened::at(kit.state()).await;
        let drive = opened.drive.clone();
        kit.tasks()
            .core(move |_| {
                for event in held {
                    assert_eq!(drive.commit(&[event]), Ok(1));
                }
            })
            .await;
        opened.stop().await;
        let again = Opened::at(kit.state()).await;
        let drive = again.drive.clone();
        kit.tasks()
            .core(move |_| {
                let places = drive.places().expect("the places");
                assert_eq!(places, folded);
                let waits = places[0].waits.iter();
                let waits: Vec<(&str, bool)> = waits
                    .map(|wait| (wait.stage.as_str(), wait.ended_at.is_some()))
                    .collect();
                assert_eq!(waits, [("code", true), ("verify", false)]);
                let offers = drive.offers().expect("the offers");
                let declines = &offers[0].number(1).expect("lease 1").declines;
                let said: Vec<&str> = declines.iter().map(|of| of.reason.as_str()).collect();
                assert_eq!(said, ["room"]);
            })
            .await;
        again.stop().await;
    });
}

/// The place of the host's own take.
const OURS: &str = "00f067aa0ba902b7a3ce929d0e0e4736";

/// The rows that the wait on `drive`'s offers follows, as they stand.
async fn offers_and_takes(drive: &LiveStoreDrive) -> Vec<String> {
    let stop = tokio_util::sync::CancellationToken::new();
    drive
        .follow_offers()
        .expect("the wait on the offers")
        .until(&stop, |rows| Some(rows.clone()))
        .await
        .expect("the rows of the offers and takes")
}

/// drive-store-profile's "Two takes of one lease in a store of local" and
/// "Two takes read again after an opening": a store of `local` has no
/// backend, so its log is its settled order. Of another host's take of a
/// lease, brought as its sync would bring it, and the host's own take
/// after it, the `leases` table keeps the first, and so does the store
/// opened again (a-lease-goes-to-the-first-take-in-the-stores-order).
#[test]
fn the_leases_table_keeps_the_first_take_of_each_lease() {
    kit::run(Setup::default(), |kit| async move {
        let opened = Opened::at(kit.state()).await;
        let brought = vec![
            offered(1, "2026-12-11T10:00:00Z"),
            lease_taken_event(LAUNCH, 1, OTHER, Some("hst-other"), "2026-12-11T09:30:00Z"),
        ];
        let ours = lease_taken_event(LAUNCH, 1, OURS, Some("hst-this"), "2026-12-11T09:30:01Z");
        let drive = opened.drive.clone();
        let taken = kit
            .tasks()
            .core(move |_| {
                for event in &brought {
                    drive
                        .commit(std::slice::from_ref(event))
                        .unwrap_or_else(|why| panic!("{}: {why}", event.name()));
                }
                drive.commit(&[ours]).expect("the host's own take")
            })
            .await;
        assert_eq!(taken, 1, "the host's own take is committed");
        let rows = offers_and_takes(&opened.drive).await;
        assert_eq!(
            rows,
            [
                format!("{LAUNCH} 1 2026-12-11T10:00:00Z"),
                format!("{LAUNCH} 1 {OTHER} hst-other"),
            ],
            "the offer's row and its lease's one row, the first take's"
        );
        opened.stop().await;
        let again = Opened::at(kit.state()).await;
        let reread = offers_and_takes(&again.drive).await;
        assert_eq!(reread, rows, "read again after an opening");
        again.stop().await;
    });
}

/// The store's folder: the store of `local`, opened with no attachment,
/// has no backend (an-unattached-host-keeps-one-drive-of-its-own-named-local).
#[test]
fn a_drives_store_is_a_folder_with_no_backend() {
    kit::run(Setup::default(), |kit| async move {
        let opened = Opened::at(kit.state()).await;
        assert_eq!(opened.drive.backend(), &Backend::None);
        let committing = opened.drive.clone();
        kit.tasks()
            .core(move |_| {
                committing
                    .commit(&[launch_of(&a_place(PLACE))])
                    .expect("the commit")
            })
            .await;
        let folder = kit.data().join(STORES).join("flume_local");
        let mut files: Vec<String> = std::fs::read_dir(&folder)
            .expect("the store's folder")
            .map(|entry| {
                entry
                    .expect("an entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        files.sort();
        assert!(files.contains(&"eventlog.db".to_string()), "{files:?}");
        assert!(
            files
                .iter()
                .any(|file| file.starts_with("state") && file.ends_with(".db")),
            "{files:?}"
        );
        assert!(files.contains(&LEADER_LOCK.to_string()), "{files:?}");
        assert!(files.contains(&CLIENT_ID.to_string()), "{files:?}");
        // No backend: nothing of the store is anywhere but its folder, and
        // the event it took is in its event log.
        opened.stop().await;
        let log = std::fs::read(folder.join("eventlog.db")).expect("the event log");
        assert!(
            memchr::memmem::find(&log, LAUNCHED.as_bytes()).is_some(),
            "the event log holds no PlaceLaunched"
        );
    });
}

/// A key store in memory that holds no key, so no sync can be given a
/// token and nothing of the store leaves the host.
struct NoKeys;

impl weir_attach::KeyStore for NoKeys {
    fn keep(
        &self,
        _: &weir_attach::KeyName,
        _: &weir_attach::HostKey,
    ) -> Result<(), weir_attach::KeyError> {
        Ok(())
    }

    fn read<'a>(&'a self, _: &'a weir_attach::KeyName, _: &'a weir_bounded::Halt) -> KeyRead<'a> {
        Box::pin(std::future::ready(Ok(None)))
    }
}

/// The host that a scratch `host.toml` attaches its drive as, an id of
/// the cloud's form.
const HOST: &str = "hst-21fe31dfa154a261626bf854046fd227";

/// A scratch `host.toml` of the account `acct-1` in the accounts folder of
/// `state`, which attaches the drive `drive` as [`HOST`] at an origin where
/// nothing answers. It gives the file's origin, and what the file attaches
/// the drive's store by, read as flume host reads it with a key store that
/// holds no key.
fn attached_by_a_scratch_host_toml(
    state: &Path,
    drive: &str,
) -> (weir_attach::Origin, weir_resident::sync::Attached) {
    let accounts = state.join("accounts");
    let file = flume::host::attach::account_file(&accounts, "acct-1").expect("a file");
    std::fs::create_dir_all(file.parent().expect("a folder")).expect("the folder");
    let origin = weir_attach::Origin::of_address("http://127.0.0.1:9").expect("an origin");
    weir_attach::write_attachment(
        &file,
        &weir_attach::Attachment {
            host_id: HOST.into(),
            account_id: "acct-1".into(),
            cloud_origin: origin.clone(),
            drives: vec![weir_attach::Drive {
                id: drive.into(),
                name: None,
                stores: vec!["flume".into()],
            }],
            tools: Default::default(),
        },
    )
    .expect("host.toml");
    let attached = flume::host::attach::Accounts {
        folder: accounts,
        keys: Arc::new(NoKeys),
        labels: flume::host::attach::labels().expect("the calls' labels"),
    }
    .attached(drive)
    .expect("the file reads")
    .expect("the file names the drive");
    assert_eq!(attached.host_toml, file);
    (origin, attached)
}

/// The drive that the attached drive's tests attach.
const ATTACHED: &str = "drv-a";

/// flume's store of [`ATTACHED`] in the kit's state folder, opened on tasks
/// of its own with a scratch `host.toml` that attaches the drive as
/// [`HOST`] at an origin where nothing answers, and a key store that holds
/// no key; with the file's origin.
async fn attached_store(kit: &kit::Kit) -> (Arc<LiveStoreDrive>, Tasks, weir_attach::Origin) {
    let (origin, attached) = attached_by_a_scratch_host_toml(kit.state(), ATTACHED);
    let tasks = Tasks::new();
    let drive = Arc::new(
        drive_store(
            &folders(kit.state()),
            ATTACHED,
            Some(attached),
            &tasks,
            Arc::default(),
        )
        .await
        .expect("the store opens"),
    );
    (drive, tasks, origin)
}

/// An attached drive's store: the store of a drive that a scratch
/// `host.toml` names at an origin where nothing answers, opened with that
/// file and a key store that holds no key, syncs with the cloud at the
/// file's origin as the file's host, and its commit returns with no
/// network
/// (a-drives-store-syncs-through-the-first-accounts-host-toml-that-names-it).
#[test]
fn an_attached_drives_store_syncs_at_its_files_origin() {
    kit::run(Setup::default(), |kit| async move {
        let (drive, tasks, origin) = attached_store(&kit).await;
        assert_eq!(
            drive.backend(),
            &Backend::Cloud {
                origin,
                host: HOST.into(),
            }
        );
        assert_eq!(drive.id(), "flume_drv-a");
        let committing = drive.clone();
        let taken = kit
            .tasks()
            .core(move |_| committing.commit(&[launch_of(&a_place(PLACE))]))
            .await;
        assert_eq!(taken, Ok(1), "the commit returns with no network");
        drop(drive);
        stopped(&tasks).await;
        let log = std::fs::read(
            kit.state()
                .join(STORES)
                .join("flume_drv-a")
                .join("eventlog.db"),
        )
        .expect("the event log");
        assert!(
            memchr::memmem::find(&log, LAUNCHED.as_bytes()).is_some(),
            "the event log holds no PlaceLaunched"
        );
    });
}

/// drive-store-profile's "A move made by another on an attached drive":
/// the store opens with the makers of its events, so the commit of a `v1.MoveMade`
/// whose `by` names a member, not the host that `host.toml` attaches, is
/// refused naming the event and the field, and the store holds no move
/// (a-refused-push-waits-on-its-copy-and-is-shown,
/// an-event-that-names-its-maker-is-pushed-by-its-maker).
#[test]
fn a_move_made_by_another_is_refused_at_the_commit() {
    kit::run(Setup::default(), |kit| async move {
        let (drive, tasks, origin) = attached_store(&kit).await;
        assert_eq!(
            drive.backend(),
            &Backend::Cloud {
                origin,
                host: HOST.into(),
            }
        );
        let place = a_place(PLACE);
        let question = QuestionFacts {
            key: "code#1".into(),
            id: "019ad3a4-5b00-7a3c-9e21-4f0d6b7c8a91".into(),
            stage: Some("code".into()),
            words: Some("Which base does this fix land on?".into()),
            addressee: None,
            asked_at: "2026-11-30T09:20:00Z".into(),
            moves: vec!["retry".into()],
            hold: None,
            answer: None,
            set: None,
            asked_back: None,
        };
        let made = MoveFacts {
            id: "019ad3b0-1a00-7b11-8c22-3d44e55f6071".into(),
            place: PLACE.into(),
            question: question.id.clone(),
            r#move: "retry".into(),
            words: None,
            by: "member-7f3a".into(),
            made_at: "2026-11-30T09:30:00Z".into(),
            answer: None,
            answers: None,
            picked: None,
            said: vec![],
        };
        let committing = drive.clone();
        let (asked, refused, unanswered) = kit
            .tasks()
            .core(move |_| {
                (
                    committing.commit(&[launch_of(&place), place.asked_event(&question)]),
                    committing.commit(&[place.made_event(&made)]),
                    committing.unanswered(),
                )
            })
            .await;
        assert_eq!(asked, Ok(2));
        let refused = refused.expect_err("the move is refused");
        assert!(
            refused.contains("v1.MoveMade") && refused.contains("`by`"),
            "{refused}"
        );
        assert_eq!(unanswered, Ok(vec![]), "the store holds a move");
        drop(drive);
        stopped(&tasks).await;
    });
}

/// An attached drive's store that reaches no cloud: once it commits one
/// event, its sync is the cloud's, not connected, with the event waiting,
/// a last error in its own words and no refusal of its token, since no
/// cloud answered (a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend).
/// The test reads the sync through the seam on the kit's blocking pool
/// every 100 ms of the paused clock, which LiveStore's backoff advances,
/// for at most a minute of it.
#[test]
fn an_attached_drives_store_gives_its_sync() {
    const WAITS: std::time::Duration = std::time::Duration::from_secs(60);
    kit::run(Setup::default(), |kit| async move {
        let (drive, tasks, _) = attached_store(&kit).await;
        let committing = drive.clone();
        let taken = kit
            .tasks()
            .core(move |_| committing.commit(&[launch_of(&a_place(PLACE))]))
            .await;
        assert_eq!(taken, Ok(1), "the commit returns with no network");
        let read = || {
            let reading = drive.clone();
            kit.tasks().core(move |_| reading.sync())
        };
        let mut seen = read().await;
        let errs = tokio::time::timeout(WAITS, async {
            loop {
                if let Ok(StoreSync::Cloud(CloudSync {
                    last_error: Some(_),
                    ..
                })) = &seen
                {
                    return;
                }
                tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                seen = read().await;
            }
        })
        .await;
        assert!(
            errs.is_ok(),
            "the store's sync held no last error within {WAITS:?}: {seen:?}"
        );
        let Ok(StoreSync::Cloud(cloud)) = &seen else {
            panic!("the sync is not the cloud's: {seen:?}");
        };
        assert!(!cloud.connected, "{seen:?}");
        assert_eq!(cloud.waiting, 1, "{seen:?}");
        let failure = cloud.last_error.as_ref().expect("a last error");
        assert!(!failure.words.trim().is_empty(), "{seen:?}");
        assert_eq!(cloud.token_refusal, None, "{seen:?}");
        drop(drive);
        stopped(&tasks).await;
    });
}

#[test]
fn a_store_opened_again_keeps_its_places() {
    kit::run(Setup::default(), |kit| async move {
        let opened = Opened::at(kit.state()).await;
        let mut place = drive::run(a_place(PLACE), RUN, &["ended-short", "delivered"]);
        place.ended = Some(EndedFacts {
            outcome: "dropped".into(),
            commit: None,
            ended_at: "2026-11-30T09:55:00Z".into(),
            launch_id: None,
            reason: None,
            head: None,
        });
        let mut events = vec![launch_of(&place)];
        events.extend(runs_of(&place));
        events.push(place.ended_event().expect("its end"));
        let asked = opened.drive.clone();
        let before = kit
            .tasks()
            .core(move |_| {
                asked.commit(&events).expect("the commit");
                asked.places().expect("the places")
            })
            .await;
        assert_eq!(before, vec![place]);
        opened.stop().await;
        let again = Arc::new(
            drive_store(
                &folders(kit.state()),
                LOCAL_DRIVE,
                None,
                kit.tasks(),
                Arc::default(),
            )
            .await
            .expect("the store opens again"),
        );
        let after = kit
            .tasks()
            .core(move |_| again.places().expect("the places again"))
            .await;
        assert_eq!(after, before);
    });
}

#[test]
fn the_store_of_the_host_gives_the_computers_own_records_after_a_number() {
    // Each event of the computer's own, never a place's, in the order
    // recorded and under a number that stands once the store opens again,
    // so a read after a number gives those that came since
    // (a-hosts-own-bookkeeping-stays-apart-from-every-drive).
    kit::run(Setup::default(), |kit| async move {
        let kept = |head: char| {
            host_store::Event::from(host_store::v1::BranchKept {
                at: "2026-11-30T09:55:00Z".to_string().into(),
                branch: "fix/one".to_string().into(),
                cause: "test".to_string().into(),
                head: head.to_string().repeat(40).into(),
                kind: "fix".to_string().into(),
                name: "one".to_string().into(),
                repository_path: "/r".to_string().into(),
            })
        };
        let gone = host_store::Event::from(host_store::v1::PlaceUnregistered {
            at: "2026-11-30T09:55:00Z".to_string().into(),
            cause: "test".to_string().into(),
            place: "0".repeat(32).into(),
        });
        let args = |read: Vec<(u64, host_store::Event)>| -> Vec<(u64, String)> {
            let read = read.into_iter();
            read.map(|(number, event)| (number, event.args().to_string()))
                .collect()
        };
        let tasks = Tasks::new();
        let folders = folders(kit.state());
        let store = open_host(&folders, &tasks, Arc::default()).await;
        let store = Arc::new(store.expect("the store of the host opens"));
        let (first, later) = (kept('a'), kept('b'));
        let before = kit
            .tasks()
            .core(move |_| {
                store.record(&[first, gone]).expect("the first records");
                let first = store.own_records(0).expect("the records");
                assert_eq!(first.len(), 1, "the place's record is among them");
                let last = first[0].0;
                store.record(&[later]).expect("the later record");
                let since = store.own_records(last).expect("the records since");
                assert_eq!(since.len(), 1);
                assert!(since[0].0 > last);
                store.own_records(0).expect("every record")
            })
            .await;
        assert_eq!(before.len(), 2);
        stopped(&tasks).await;
        let store = open_host(&folders, kit.tasks(), Arc::default()).await;
        let store = store.expect("the store of the host opens again");
        let after = kit
            .tasks()
            .core(move |_| store.own_records(0).expect("the records again"))
            .await;
        assert_eq!(args(after), args(before));
    });
}

#[test]
fn a_second_leader_is_refused() {
    kit::run(Setup::default(), |kit| async move {
        let first = Arc::new(
            drive_store(
                &folders(kit.state()),
                LOCAL_DRIVE,
                None,
                kit.tasks(),
                Arc::default(),
            )
            .await
            .expect("the store opens"),
        );
        let refused = drive_store(
            &folders(kit.state()),
            LOCAL_DRIVE,
            None,
            kit.tasks(),
            Arc::default(),
        )
        .await
        .err()
        .expect("a second leader is refused");
        let folder = kit.data().join(STORES).join("flume_local");
        assert!(refused.contains(&folder.display().to_string()), "{refused}");
        let asked = first.clone();
        let places = kit
            .tasks()
            .core(move |_| {
                asked
                    .commit(&[launch_of(&a_place(PLACE))])
                    .expect("the first still commits");
                asked.places().expect("the places")
            })
            .await;
        assert_eq!(places.len(), 1);
    });
}

#[test]
fn the_store_ends_with_its_token_and_lets_its_lock_go() {
    kit::run(Setup::default(), |kit| async move {
        let opened = Opened::at(kit.state()).await;
        let drive = opened.drive.clone();
        let asked = drive.clone();
        kit.tasks()
            .core(move |_| {
                asked
                    .commit(&[launch_of(&a_place(PLACE))])
                    .expect("the commit")
            })
            .await;
        // flume host's stop: the token of the tasks the store was opened
        // on cancelled, and each of their tasks waited on, while a handle
        // to the store is still held.
        opened.stop().await;
        let shut = kit.tasks().core(move |_| drive.places()).await;
        assert!(
            shut.as_ref().is_err_and(|why| why.contains("is shut")),
            "{shut:?}"
        );
        // Its lock went with it, and the store opened again holds the
        // place.
        let again = Arc::new(
            drive_store(
                &folders(kit.state()),
                LOCAL_DRIVE,
                None,
                kit.tasks(),
                Arc::default(),
            )
            .await
            .expect("the store opens again once its end ran"),
        );
        let places = kit
            .tasks()
            .core(move |_| again.places().expect("the places"))
            .await;
        assert_eq!(places.len(), 1);
    });
}

/// The examples of the event `event` of version `version`, by its name,
/// read from its file in the pinned copy of the published schemas, which the
/// devenv shell names
/// (a-tool-builds-each-schema-only-from-its-pinned-set).
fn examples_in(version: u32, event: &str) -> Vec<Value> {
    let pinned = std::env::var_os("FLUME_PUBLISHED_SCHEMAS")
        .expect("FLUME_PUBLISHED_SCHEMAS names the pinned schemas: run this in the devenv shell");
    let file = PathBuf::from(pinned)
        .join(format!("stores/flume/v{version}"))
        .join(format!("{event}.schema.json"));
    let text =
        std::fs::read_to_string(&file).unwrap_or_else(|why| panic!("{}: {why}", file.display()));
    let schema: Value = serde_json::from_str(&text).expect("its JSON");
    schema["examples"].as_array().cloned().unwrap_or_default()
}

/// drive-store-profile's "Each event of version 3", "A place beside its
/// deliveries", "A place with a move answered not done" and "A place with
/// a move answered done": through the profile
/// and through the fold, the examples of each event of a
/// place, versions 3's and 8's among them, and of each of version 4's, which
/// make no table, then a change of priority, the begin of two waits, the end of
/// one, and a move of a place answered not done give the same places, the
/// place asked to move in its launch's stream; a second move of it answered
/// done gives the same places, the place in the move's stream and its
/// launch keeping its own; and the places' ends give the same places
/// (each-event-of-a-place-holds-its-own-facts,
/// a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents).
/// Then drive-store-profile's "Events that change no table": the store takes
/// each example of versions 6, 7 and 9 that a host writes, and gives the
/// places, offers and moves it gave before them. A `v9.MoveSigned` is the
/// cloud's alone to write, so [`a_signed_move_that_the_sync_brings`] holds it.
#[test]
fn the_tables_give_what_the_events_mean() {
    kit::run(Setup::default(), |kit| async move {
        let drive = Arc::new(
            drive_store(
                &folders(kit.state()),
                LOCAL_DRIVE,
                None,
                kit.tasks(),
                Arc::default(),
            )
            .await
            .expect("the store opens"),
        );
        // The examples of each event, in an order the fold reads: the
        // places launched first, then what changes them, and their ends.
        // Before the examples of a run, the run before the second's; before
        // the examples of a run's end, the end before the second's. Version
        // 3's launches are of places of their own, which version 1's do not
        // launch.
        let read = |name: &str, json: Value| Event::read(name, json).expect("an event");
        let mut events = vec![];
        for (version, event) in [
            (1, "PlaceLaunched"),
            (3, "PlaceLaunched"),
            (1, "StageStarted"),
            (8, "StageStarted"),
            (1, "StageEnded"),
            (1, "QuestionAsked"),
            (1, "QuestionAnswered"),
            (1, "QuestionHeld"),
            (1, "QuestionHoldEnded"),
            (1, "QuestionWordsChanged"),
            (1, "QuestionMovesChanged"),
            (1, "MoveMade"),
            (1, "MoveAnswered"),
            (3, "PlacePriorityChanged"),
            (3, "RoomWaitBegan"),
            (3, "RoomWaitEnded"),
            (1, "PlaceEnded"),
            (1, "LaunchOffered"),
            (1, "LeaseTaken"),
            (1, "LiveControlAsked"),
            (1, "LiveControlAnswered"),
            (4, "Delivery"),
            (4, "Handover"),
            (4, "Confirmation"),
            (4, "Known"),
            (5, "LaunchDeclined"),
        ] {
            let mut examples = examples_in(version, event);
            match (version, event) {
                (1, "StageStarted") => {
                    let mut first = examples[1].clone();
                    first["run"] = 1.into();
                    first["run_id"] = "019ad4b0-0000-7c3d-9e4f-5a6b7c8d9e0f".into();
                    examples.insert(1, first);
                }
                (1, "StageEnded") => {
                    let mut first = examples[1].clone();
                    first["end"] = 1.into();
                    examples.insert(1, first);
                }
                (3, "PlaceLaunched") => {
                    for (example, place) in examples.iter_mut().zip(STREAMED) {
                        example["place"] = place.into();
                    }
                }
                (8, "StageStarted") => {
                    for example in &mut examples {
                        example["place"] = STREAMED[0].into();
                        example["lease"] = Value::Null;
                    }
                }
                _ => {}
            }
            for example in examples {
                events.push(read(&format!("v{version}.{event}"), example));
            }
        }
        // The first place of version 3 changes its priority, waits on two
        // stages, ends the first wait, and ends; the second ends.
        let streamed = |name: &str, fields: Value| {
            let mut fields = fields;
            fields["place"] = STREAMED[0].into();
            fields["lease"] = Value::Null;
            read(name, fields)
        };
        events.extend([
            streamed(
                "v3.PlacePriorityChanged",
                serde_json::json!({ "priority": 9, "changed_at": "2026-12-08T09:30:00Z" }),
            ),
            streamed(
                "v3.RoomWaitBegan",
                serde_json::json!({ "stage": "code", "began_at": "2026-12-08T09:31:00Z" }),
            ),
            streamed(
                "v3.RoomWaitBegan",
                serde_json::json!({ "stage": "verify", "began_at": "2026-12-08T09:32:00Z" }),
            ),
            streamed(
                "v3.RoomWaitEnded",
                serde_json::json!({ "stage": "code", "ended_at": "2026-12-08T09:35:00Z" }),
            ),
            streamed(
                "v1.PlaceEnded",
                serde_json::json!({ "outcome": "dropped", "commit": null,
                                    "ended_at": "2026-12-08T09:40:00Z" }),
            ),
        ]);
        // drive-store-profile's "A place with a move answered not done": the
        // second place of version 3, launched in work, is asked to move to
        // personal, which a host answers not done.
        let personal = ControlFacts {
            id: "ctl-personal".into(),
            act: ControlActFacts::Move {
                place: STREAMED[1].into(),
                stream: "personal".into(),
            },
            at: "2026-12-08T09:36:00Z".into(),
            answers: vec![],
        };
        let refused = ControlAnswerFacts {
            done: false,
            words: Some("the stream personal drains for this drive".into()),
            host: Some("hst-a".into()),
            at: "2026-12-08T09:37:00Z".into(),
        };
        events.extend([personal.asked_event(), personal.answered_event(&refused)]);
        let not_done = events.len();
        // drive-store-profile's "A place with a move answered done": a
        // second move of the place to personal, which a host answers done.
        let again = ControlFacts {
            id: "ctl-personal-again".into(),
            at: "2026-12-08T09:38:00Z".into(),
            ..personal.clone()
        };
        let moved = ControlAnswerFacts {
            done: true,
            words: Some("the place runs in personal now".into()),
            host: Some("hst-a".into()),
            at: "2026-12-08T09:39:00Z".into(),
        };
        events.extend([again.asked_event(), again.answered_event(&moved)]);
        let done = events.len();
        let mut second = examples_in(1, "PlaceEnded")[1].clone();
        second["place"] = STREAMED[1].into();
        events.push(read("v1.PlaceEnded", second));
        // An answer to a question never asked, which the store refuses.
        let never = read(
            "v1.QuestionAnswered",
            serde_json::json!({
                "place": PLACE, "lease": null,
                "question": "019ad3ff-0000-7000-8000-000000000000", "words": "retry",
                "by": null, "at": "2026-11-30T09:31:00Z"
            }),
        );
        let each = events.clone();
        let asked = drive.clone();
        let (read_back, places, refused) = kit
            .tasks()
            .core(move |_| {
                let mut read_back = vec![];
                for (at, event) in each.iter().enumerate() {
                    asked
                        .commit(std::slice::from_ref(event))
                        .unwrap_or_else(|why| panic!("{}: {why}", event.name()));
                    if [not_done, done].contains(&(at + 1)) {
                        read_back.push(asked.places().expect("the places"));
                    }
                }
                let refused = asked.commit(&[never]);
                (read_back, asked.places().expect("the places"), refused)
            })
            .await;
        let refused = refused.expect_err("an answer to a question never asked");
        assert!(
            refused.contains("019ad3ff-0000-7000-8000-000000000000"),
            "{refused}"
        );
        // After the move answered not done, and after the one answered
        // done, the tables give the fold's places.
        let streams = |places: &[PlaceFacts]| {
            let place = places
                .iter()
                .find(|place| place.id == STREAMED[1])
                .expect("the place asked to move");
            (place.launch.stream.clone(), place.stream.clone())
        };
        for (upto, stream) in [(not_done, "work"), (done, "personal")] {
            let folded = Places::of(&events[..upto]).places();
            assert_eq!(
                streams(&folded),
                (Some("work".into()), Some(stream.into())),
                "the place's launch's stream and its stream after {upto} events"
            );
            let at = usize::from(upto == done);
            assert_eq!(
                read_back[at], folded,
                "the tables and the fold after {upto} events"
            );
        }
        let folded = Places::of(&events).places();
        assert!(
            folded.iter().all(|place| place.ended.is_some()),
            "{folded:?}"
        );
        assert_eq!(
            folded
                .iter()
                .map(|place| place
                    .stages
                    .iter()
                    .map(|stage| stage.runs.len())
                    .sum::<usize>())
                .collect::<Vec<_>>(),
            vec![1, 2, 2, 0],
            "each place's runs"
        );
        assert_eq!(
            folded
                .iter()
                .map(|place| (place.questions.len(), place.moves.len()))
                .collect::<Vec<_>>(),
            vec![(2, 3), (1, 2), (0, 0), (0, 0)],
            "each place's questions and moves"
        );
        // One of them answers a set, by its parts and in no words.
        let set = folded[0].moves.iter().filter(|made| made.answers.is_some());
        assert_eq!(
            set.map(|made| (made.r#move.as_str(), made.words.as_deref()))
                .collect::<Vec<_>>(),
            [("answer", None)],
            "the moves that hold the answers of a set"
        );
        assert_eq!(
            folded
                .iter()
                .map(|place| (
                    place.launch.stream.as_deref(),
                    place.stream.as_deref(),
                    place.priority,
                    place.waits.len()
                ))
                .collect::<Vec<_>>(),
            vec![
                (None, None, Some(7), 1),
                (None, None, Some(-2), 1),
                (Some("default"), Some("default"), Some(9), 2),
                (Some("work"), Some("personal"), Some(5), 0)
            ],
            "each place's launch's stream, its stream, its priority and its waits, \
             the moved place in personal"
        );
        let waits: Vec<(&str, Option<&str>)> = folded[2]
            .waits
            .iter()
            .map(|wait| (wait.stage.as_str(), wait.ended_at.as_deref()))
            .collect();
        assert_eq!(
            waits,
            [
                ("code", Some("2026-12-08T09:35:00Z")),
                ("verify", Some("2026-12-08T09:40:00Z"))
            ],
            "the first wait ended at its own end, the second at its place's"
        );
        assert_eq!(places, folded, "the tables and the fold");

        let mut idle = vec![];
        for (version, event) in [
            (6, "ReadingTaken"),
            (9, "Delivery"),
            (9, "Handover"),
            (9, "Confirmation"),
            (9, "Known"),
        ] {
            for example in examples_in(version, event) {
                idle.push(read(&format!("v{version}.{event}"), example));
            }
        }
        kit.tasks()
            .core(move |_| {
                let given = || {
                    (
                        drive.places().expect("the places"),
                        drive.offers().expect("the offers"),
                        drive.unanswered().expect("the moves with no answer"),
                    )
                };
                let before = given();
                for event in &idle {
                    let taken = drive.commit(std::slice::from_ref(event));
                    assert_eq!(taken, Ok(1), "{}", event.name());
                }
                assert_eq!(given(), before, "what the store gives after them");
            })
            .await;
    });
}

/// drive-store-profile's "Events that change no table", of `v9.MoveSigned`:
/// the store's object writes it, after the `v1.MoveMade` that it names, and
/// no host does, so it reaches the store by its sync and by no commit. The
/// store of a drive that syncs with weir's fake cloud takes each signed move,
/// and gives the places, offers and moves of the events before them. The
/// launch written after them says that the store took them, since a sync
/// takes its events in their order. The fake cloud answers over a real
/// socket, so the test runs on the system's clock.
#[test]
fn a_signed_move_that_the_sync_brings() {
    const WAITS: std::time::Duration = std::time::Duration::from_secs(60);
    let scratch = crate::common::Scratch::new("signed-moves");
    let folders = folders(&scratch.root);
    std::fs::create_dir_all(&folders.data).expect("the data folder");
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("a runtime");
    runtime.block_on(async {
        let cloud = kit::Cloud::serve().await;
        let attached = cloud.attached(&scratch.root, "acct-1");
        let mut file = weir_attach::read_attachment(&attached.host_toml)
            .expect("the file reads")
            .expect("the fake cloud's host.toml");
        file.drives.push(weir_attach::Drive {
            id: ATTACHED.into(),
            name: None,
            stores: vec!["flume".into()],
        });
        weir_attach::write_attachment(&attached.host_toml, &file).expect("host.toml");
        let tasks = Tasks::new();
        let drive = Arc::new(
            drive_store(&folders, ATTACHED, Some(attached), &tasks, Arc::default())
                .await
                .expect("the store opens"),
        );

        let given = || {
            let reading = drive.clone();
            tasks.core(move |_| {
                (
                    reading.places().expect("the places"),
                    reading.offers().expect("the offers"),
                    reading.unanswered().expect("the moves with no answer"),
                )
            })
        };
        let holds = |count: usize| async move {
            let read = async {
                loop {
                    let held = given().await;
                    if held.0.len() == count {
                        return held;
                    }
                    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                }
            };
            tokio::time::timeout(WAITS, read)
                .await
                .unwrap_or_else(|_| panic!("the store held no {count} places within {WAITS:?}"))
        };
        let write = |name: &str, example: Value| {
            Event::read(name, example.clone()).expect("an event");
            cloud.write(name, example);
        };

        // The last launch of each part is what the test waits for.
        let launches = examples_in(1, "PlaceLaunched");
        let (last, first) = launches.split_last().expect("the launches");
        write("v1.PlaceLaunched", first[0].clone());
        for event in ["QuestionAsked", "MoveMade"] {
            for example in examples_in(1, event) {
                if example["place"] == first[0]["place"] {
                    write(&format!("v1.{event}"), example);
                }
            }
        }
        write("v1.PlaceLaunched", last.clone());
        let before = holds(2).await;
        assert!(!before.2.is_empty(), "no move waits: {before:?}");

        let signed = examples_in(9, "MoveSigned");
        assert!(
            signed.iter().any(|signed| before
                .2
                .iter()
                .any(|made| signed["move"] == made.id.as_str())),
            "no signed move is of a move that waits"
        );
        for example in signed {
            write("v9.MoveSigned", example);
        }
        let mut after = examples_in(3, "PlaceLaunched").remove(0);
        after["place"] = STREAMED[0].into();
        write("v3.PlaceLaunched", after);
        let mut then = holds(3).await;
        then.0.retain(|place| place.id != STREAMED[0]);
        assert_eq!(then, before, "what the store gives after them");
        drop(drive);
        stopped(&tasks).await;
    });
}

/// drive-store-profile's "A place of the older forms through its next acts":
/// a place whose launch is `v1.PlaceLaunched` and whose run 1 is
/// `v1.StageStarted` takes that run's end, a change of its priority, a wait
/// for room, its run 2 as `v8.StageStarted`, an amendment that its agent
/// has, and its end, and after each the
/// tables give the fold's place
/// (a-stages-runs-and-their-ends-are-facts-of-flumes-store-alone).
#[test]
fn a_place_of_the_older_forms_takes_its_next_acts() {
    kit::run(Setup::default(), |kit| async move {
        let drive = Arc::new(
            drive_store(
                &folders(kit.state()),
                LOCAL_DRIVE,
                None,
                kit.tasks(),
                Arc::default(),
            )
            .await
            .expect("the store opens"),
        );
        let mut place = drive::run(a_place(PLACE), RUN, &["delivered"]);
        place.ended = Some(EndedFacts {
            outcome: "dropped".into(),
            commit: None,
            ended_at: "2026-11-30T11:00:00Z".into(),
            launch_id: None,
            reason: None,
            head: None,
        });
        let first = place.stages[0].runs[0].clone();
        let second = RunFacts {
            run: 2,
            run_id: "019ad4b0-0000-7c3d-9e4f-5a6b7c8d9e0f".into(),
            ends: vec![],
            ..first.clone()
        };
        // An event in the form of version 1, without the fields `gone`.
        let earlier = |name: &str, event: Event, gone: &[&str]| {
            let mut args = event.args();
            for field in gone {
                args.as_object_mut().expect("its fields").remove(*field);
            }
            Event::read(name, args).expect("the event in its older form")
        };
        // An event of an amendment, of this place and its run 2.
        let run_id = second.run_id.clone();
        let amended = |name: &str| {
            let mut example = examples_in(10, name).remove(0);
            example["place_id"] = PLACE.into();
            if name == "AmendmentReceived" {
                example["run_id"] = run_id.clone().into();
            }
            Event::read(&format!("v10.{name}"), example).expect("an event")
        };
        let events = [
            earlier(
                name_of::<v1::PlaceLaunched>(),
                launch_of(&place),
                &["stream", "priority"],
            ),
            earlier(
                name_of::<v1::StageStarted>(),
                place.started_event("code", &first, Runs::Agent),
                &["runs"],
            ),
            place.run_ended_event(&first, &first.ends[0]),
            place.priority_changed_event(7, "2026-11-30T10:00:00Z"),
            place.wait_began_event("code", "2026-11-30T10:01:00Z"),
            place.started_event("code", &second, Runs::Agent),
            place.wait_ended_event("code", "2026-11-30T10:02:00Z"),
            amended("AmendmentKept"),
            amended("AmendmentReceived"),
            place.ended_event().expect("its end"),
        ];
        let given = kit
            .tasks()
            .core(move |_| {
                for upto in 1..=events.len() {
                    let event = &events[upto - 1];
                    let taken = drive.commit(std::slice::from_ref(event));
                    assert_eq!(taken, Ok(1), "{}", event.name());
                    assert_eq!(
                        drive.places().expect("the places"),
                        Places::of(&events[..upto]).places(),
                        "the tables and the fold after {}",
                        event.name()
                    );
                }
                drive.place(PLACE).expect("the place").expect("it stands")
            })
            .await;
        assert_eq!(
            (given.launch.stream, given.priority, given.waits.len()),
            (None, Some(7), 1),
            "its launch's stream, its priority and its waits"
        );
        assert_eq!(
            given.waits[0].ended_at.as_deref(),
            Some("2026-11-30T10:02:00Z")
        );
        let runs: Vec<(i64, usize)> = given.stages[0]
            .runs
            .iter()
            .map(|run| (run.run, run.ends.len()))
            .collect();
        assert_eq!(runs, [(1, 1), (2, 0)], "its runs, each with its ends");
        assert_eq!(given.amendments.len(), 1, "its amendment");
        assert_eq!(given.ended, place.ended, "its end");
    });
}

/// The events of version 10 that the fold reads of a place, in an order that
/// it reads them in, between its launch and its end.
const FOLDED: [&str; 9] = [
    "PlacePriorityChanged",
    "PlaceStreamChanged",
    "AmendmentKept",
    "StageStartDelayed",
    "StageStartDelayEnded",
    "StageStarted",
    "StageEnded",
    "QuestionAsked",
    "QuestionAnswered",
];

/// The places of version 10's examples: the first takes each event, the
/// second, an elaboration's, is launched alone, the third is launched and
/// ends, and the fourth is launched alone.
const DECIDED: [&str; 4] = [
    PLACE,
    "2c6f8e0b4d1a4f739b5e7d2a8c0f1e36",
    "4bf92f3577b34da6a3ce929d0e0e4736",
    "7d3e1f5a92b84c06a1d9e4f7c2b85036",
];

/// Every example of version 10, as one history of [`DECIDED`] in parts: the
/// launches, each event that the fold reads, every other event, and the
/// ends. Examples that name one run or one question name two here, and the
/// ends of the first run are numbered in turn.
fn of_version_10() -> Vec<Vec<Event>> {
    let pinned = std::env::var_os("FLUME_PUBLISHED_SCHEMAS")
        .expect("FLUME_PUBLISHED_SCHEMAS names the pinned schemas: run this in the devenv shell");
    let files = std::fs::read_dir(PathBuf::from(pinned).join("stores/flume/v10"));
    let read_apart = ["shared", "PlaceLaunched", "PlaceEnded"];
    let mut others: Vec<String> = files
        .expect("version 10's schemas")
        .filter_map(|file| {
            let file = file.expect("a file").file_name();
            let name = file.to_string_lossy();
            name.strip_suffix(".schema.json").map(str::to_string)
        })
        .filter(|name| !read_apart.contains(&&**name) && !FOLDED.contains(&&**name))
        .collect();
    others.sort();
    let read = |name: &str| {
        let mut examples = examples_in(10, name);
        assert!(!examples.is_empty(), "{name} has no example");
        match name {
            "StageStarted" => examples[1]["run_id"] = "019b5405-0011-7a3c-9e21-4f0d6b7c8a91".into(),
            "StageEnded" => {
                for (end, example) in (1..).zip(&mut examples) {
                    example["end_number"] = end.into();
                }
            }
            "QuestionAsked" | "QuestionAnswered" => {
                examples[1]["question_id"] = "019b5404-0011-7a3c-9e21-4f0d6b7c8a91".into();
            }
            "PlaceEnded" => examples[1]["place_id"] = DECIDED[2].into(),
            _ => {}
        }
        let read = examples.into_iter().map(|example| {
            Event::read(&format!("v10.{name}"), example)
                .unwrap_or_else(|why| panic!("the example of {name} does not read: {why:?}"))
        });
        read.collect::<Vec<_>>()
    };
    let mut parts = vec![read("PlaceLaunched")];
    parts.extend(FOLDED.map(read));
    parts.push(others.iter().flat_map(|name| read(name)).collect());
    parts.push(read("PlaceEnded"));
    parts
}

/// drive-store-profile's events of version 10: after each part of their
/// history the tables give the places that the fold gives, and in the end
/// each event stands whole under its place.
#[test]
fn the_tables_give_what_the_events_mean_in_version_10() {
    kit::run(Setup::default(), |kit| async move {
        let opened = Opened::at(kit.state()).await;
        let drive = opened.drive.clone();
        kit.tasks()
            .core(move |_| {
                let mut events = vec![];
                for part in of_version_10() {
                    let name = part[0].name();
                    let taken = drive.commit(&part);
                    assert_eq!(taken, Ok(part.len() as u64), "{name}");
                    events.extend(part);
                    assert_eq!(
                        drive.places().expect("the places"),
                        Places::of(&events).places(),
                        "the tables and the fold after {name}"
                    );
                }
                for place in DECIDED {
                    let of_place = events.iter().filter(|event| event.place() == Some(place));
                    assert_eq!(
                        drive.events_of(place).expect("the place's events"),
                        of_place.cloned().collect::<Vec<_>>(),
                        "the events of {place}"
                    );
                }
            })
            .await;
        opened.stop().await;
    });
}

/// The places that version 3's examples launch, in place of the examples'
/// own, which version 1's examples launch.
const STREAMED: [&str; 2] = [
    "8d2f6c1e9a7b4c3d8e5f6a7b8c9d0e1f",
    "9e3a7d2f0b8c4d5e9f6a7b8c9d0e1f2a",
];

#[test]
fn a_place_reads_as_places_gives_it() {
    kit::run(Setup::default(), |kit| async move {
        let drive = Arc::new(
            drive_store(
                &folders(kit.state()),
                LOCAL_DRIVE,
                None,
                kit.tasks(),
                Arc::default(),
            )
            .await
            .expect("the store opens"),
        );
        let first = a_place(PLACE);
        let mut second = drive::run(
            launched_on("4bf92f3577b34da6a3ce929d0e0e4736", "fix/other"),
            RUN,
            &["delivered"],
        );
        second.ended = Some(EndedFacts {
            outcome: "landed".into(),
            commit: Some("3213e81e".into()),
            ended_at: "2026-11-30T09:50:00Z".into(),
            launch_id: None,
            reason: None,
            head: None,
        });
        let mut events = vec![launch_of(&first), launch_of(&second)];
        events.extend(runs_of(&second));
        events.push(second.ended_event().expect("its end"));
        let asked = drive.clone();
        let (places, read, none) = kit
            .tasks()
            .core(move |_| {
                asked.commit(&events).expect("the commit");
                let places = asked.places().expect("the places");
                let read: Vec<Option<PlaceFacts>> = places
                    .iter()
                    .map(|place| asked.place(&place.id).expect("the place"))
                    .collect();
                let none = asked
                    .place("ffffffffffffffffffffffffffffffff")
                    .expect("a place it does not hold");
                (places, read, none)
            })
            .await;
        assert_eq!(places, vec![first, second]);
        assert_eq!(read, places.into_iter().map(Some).collect::<Vec<_>>());
        assert_eq!(none, None);
    });
}

/// The same of version 10: its launch, stream, priority, waits, runs,
/// questions and end.
#[test]
fn a_place_reads_as_places_gives_it_in_version_10() {
    kit::run(Setup::default(), |kit| async move {
        let opened = Opened::at(kit.state()).await;
        let drive = opened.drive.clone();
        let events = of_version_10().concat();
        let folded = Places::of(&events).places();
        let read = kit
            .tasks()
            .core(move |_| {
                drive.commit(&events).expect("the commit");
                DECIDED.map(|place| drive.place(place).expect("the place").expect("it stands"))
            })
            .await;
        assert_eq!(read.to_vec(), folded, "the places read and the fold");
        let [first, second, third, fourth] = read;
        assert_eq!(
            (first.launch.stream.as_deref(), first.stream.as_deref()),
            (Some("default"), Some("work")),
            "its launch's stream and its own"
        );
        assert_eq!(
            (first.launch.priority, first.priority),
            (Some(0), Some(-5)),
            "its launch's priority and its own"
        );
        let waits: Vec<_> = first
            .waits
            .iter()
            .map(|wait| (wait.stage.as_str(), wait.ended_at.is_some()))
            .collect();
        assert_eq!(
            waits,
            [("code", true), ("propose", true)],
            "its waits, each with its end"
        );
        let runs: Vec<_> = first
            .stages
            .iter()
            .flat_map(|stage| &stage.runs)
            .map(|run| (run.run, run.ends.len()))
            .collect();
        assert_eq!(runs, [(1, 4), (2, 0)], "its runs, each with its ends");
        let follows = first.amendments.iter().map(|of| of.follows.as_deref());
        assert_eq!(
            follows.collect::<Vec<_>>(),
            [None, Some(first.amendments[0].id.as_str())],
            "its amendments, in their order"
        );
        let questions: Vec<_> = first
            .questions
            .iter()
            .map(|question| {
                let answer = question.answer.as_ref();
                (
                    question.key.as_str(),
                    question.words.as_deref(),
                    answer.map(|answer| answer.words.as_str()),
                )
            })
            .collect();
        assert_eq!(
            questions,
            [
                (
                    "code/1/ended-short",
                    Some("Which of the two forms do you want?"),
                    Some("Use the second form.")
                ),
                (
                    "code/1/lost",
                    None,
                    Some("Yes, once these three are there.")
                ),
                ("main#1", Some("Does the work go on?"), None),
            ],
            "its questions and their answers"
        );
        let ends = [&first, &second, &third, &fourth]
            .map(|place| place.ended.as_ref().map(|ended| ended.outcome.as_str()));
        assert_eq!(
            ends,
            [Some("landed"), None, Some("dropped"), None],
            "the ends"
        );
        opened.stop().await;
    });
}

#[test]
fn a_repeated_launch_commits_nothing() {
    kit::run(Setup::default(), |kit| async move {
        let opened = Opened::at(kit.state()).await;
        let asked = opened.drive.clone();
        let (taken, refused) = kit
            .tasks()
            .core(move |_| {
                let launch = launch_of(&a_place(PLACE));
                let taken = [
                    asked.commit(std::slice::from_ref(&launch)),
                    asked.commit(std::slice::from_ref(&launch)),
                ];
                let elsewhere = launch_of(&launched_on(PLACE, "fix/elsewhere"));
                (taken, asked.commit(&[elsewhere]))
            })
            .await;
        assert_eq!(taken, [Ok(1), Ok(0)]);
        let refused = refused.expect_err("a launch with another branch is refused");
        assert!(refused.contains(PLACE), "{refused}");
        opened.stop().await;
        let folder = kit.data().join(STORES).join("flume_local");
        let log = std::fs::read(folder.join("eventlog.db")).expect("the event log");
        assert_eq!(
            memchr::memmem::find_iter(&log, LAUNCHED.as_bytes()).count(),
            1,
            "the PlaceLaunched events the event log holds"
        );
    });
}

#[test]
fn a_repeated_end_of_a_run_commits_nothing() {
    kit::run(Setup::default(), |kit| async move {
        let opened = Opened::at(kit.state()).await;
        let asked = opened.drive.clone();
        let place = drive::run(a_place(PLACE), RUN, &["delivered"]);
        let (started, ended, third, place_read) = kit
            .tasks()
            .core(move |_| {
                let run = &place.stages[0].runs[0];
                let started = asked.commit(&[
                    launch_of(&place),
                    place.started_event("code", run, Runs::Agent),
                ]);
                // The run's end alone twice, the second with another outcome:
                // the store reads the place of its run, and takes the second
                // as a repeat.
                let end = place.run_ended_event(run, &run.ends[0]);
                let mut other = drive::run(a_place(PLACE), RUN, &["ended-short"]);
                other.stages[0].runs[0].ends[0].ended_at = "2026-11-30T10:00:00Z".into();
                let again = &other.stages[0].runs[0];
                let ended = [
                    asked.commit(std::slice::from_ref(&end)),
                    asked.commit(&[other.run_ended_event(again, &again.ends[0])]),
                ];
                // Its end 3, out of turn after its one end.
                let third = place.run_ended_event(
                    run,
                    &RunEndFacts {
                        end: 3,
                        outcome: "delivered".into(),
                        ended_at: "2026-11-30T10:20:00Z".into(),
                    },
                );
                (
                    started,
                    ended,
                    asked.commit(&[third]),
                    asked.place(PLACE).expect("the place"),
                )
            })
            .await;
        assert_eq!(started, Ok(2));
        assert_eq!(ended, [Ok(1), Ok(0)]);
        let refused = third.expect_err("end 3 of a run with one end is refused");
        assert!(
            refused.contains(RUN),
            "the refusal names the run: {refused}"
        );
        assert_eq!(
            place_read,
            Some(drive::run(a_place(PLACE), RUN, &["delivered"])),
            "the run with its one end"
        );
        opened.stop().await;
        let folder = kit.data().join(STORES).join("flume_local");
        let log = std::fs::read(folder.join("eventlog.db")).expect("the event log");
        assert_eq!(
            memchr::memmem::find_iter(&log, STAGE_ENDED.as_bytes()).count(),
            1,
            "the StageEnded events the event log holds"
        );
    });
}

#[test]
fn a_failed_runs_end_of_version_two_is_kept() {
    // A command stage's run, then its end `failed` as `v2.StageEnded`: the
    // store's `stage_ends` table keeps `failed`, the place reads back with
    // that end, and the end again commits nothing
    // (a-failed-command-run-ends-in-version-two-of-flumes-store).
    kit::run(Setup::default(), |kit| async move {
        let opened = Opened::at(kit.state()).await;
        let asked = opened.drive.clone();
        let place = drive::run(a_place(PLACE), RUN, &["failed"]);
        let (started, ended, again, place_read) = kit
            .tasks()
            .core(move |_| {
                let run = &place.stages[0].runs[0];
                let started = asked.commit(&[
                    launch_of(&place),
                    place.started_event("code", run, Runs::Agent),
                ]);
                let end = place.run_ended_event(run, &run.ends[0]);
                assert_eq!(end.name(), "v2.StageEnded");
                (
                    started,
                    asked.commit(std::slice::from_ref(&end)),
                    asked.commit(std::slice::from_ref(&end)),
                    asked.place(PLACE).expect("the place"),
                )
            })
            .await;
        assert_eq!(started, Ok(2));
        assert_eq!((ended, again), (Ok(1), Ok(0)));
        assert_eq!(
            place_read,
            Some(drive::run(a_place(PLACE), RUN, &["failed"])),
            "the run with its one end, failed"
        );
        opened.stop().await;
        let folder = kit.data().join(STORES).join("flume_local");
        let log = std::fs::read(folder.join("eventlog.db")).expect("the event log");
        assert_eq!(
            memchr::memmem::find_iter(&log, FAILED_END.as_bytes()).count(),
            1,
            "the {FAILED_END} events the event log holds"
        );
    });
}

#[test]
fn a_repeated_answer_of_a_move_commits_nothing() {
    kit::run(Setup::default(), |kit| async move {
        let opened = Opened::at(kit.state()).await;
        let asked = opened.drive.clone();
        let made = flume_seams::MoveFacts {
            id: "019ad3b0-1a00-7b11-8c22-3d44e55f6071".into(),
            place: PLACE.into(),
            question: "019ad3a4-5b00-7a3c-9e21-4f0d6b7c8a91".into(),
            r#move: "drop".into(),
            words: None,
            by: "member-7f3a".into(),
            made_at: "2026-11-30T09:30:00Z".into(),
            answer: None,
            answers: None,
            picked: None,
            said: vec![],
        };
        let answer = |done: bool, words: Option<&str>| flume_seams::MoveAnswerFacts {
            done,
            words: words.map(str::to_string),
            host: None,
            at: "2026-11-30T09:30:02Z".into(),
        };
        let id = made.id.clone();
        let place = a_place(PLACE);
        let (taken, unanswered, read) = kit
            .tasks()
            .core(move |_| {
                let taken = [
                    asked.commit(&[launch_of(&place), place.made_event(&made)]),
                    asked.commit(&[place.move_answered_event(&id, &answer(true, None))]),
                    asked.commit(&[place.move_answered_event(
                        &id,
                        &answer(false, Some("the place's work is over")),
                    )]),
                ];
                (
                    taken,
                    asked.unanswered().expect("the moves with no answer"),
                    asked.place(PLACE).expect("the place"),
                )
            })
            .await;
        assert_eq!(taken, [Ok(2), Ok(1), Ok(0)]);
        assert_eq!(unanswered, vec![]);
        let held = read.expect("the place");
        assert_eq!(held.moves.len(), 1);
        let answer = held.moves[0].answer.as_ref().expect("its answer");
        assert_eq!((answer.done, answer.words.as_deref()), (true, None));
        opened.stop().await;
        let folder = kit.data().join(STORES).join("flume_local");
        let log = std::fs::read(folder.join("eventlog.db")).expect("the event log");
        assert_eq!(
            memchr::memmem::find_iter(&log, MOVE_ANSWERED.as_bytes()).count(),
            1,
            "the MoveAnswered events the event log holds"
        );
    });
}

/// A move committed wakes the wait on the moves at once. The store of
/// `local` has no backend, so it checks no maker and takes a move that a
/// member made, as drive-store-profile's "A store with no backend checks
/// no maker" says.
#[test]
fn a_move_committed_wakes_the_wait_on_the_moves() {
    kit::run(Setup::default(), |kit| async move {
        let drive = Arc::new(
            drive_store(
                &folders(kit.state()),
                LOCAL_DRIVE,
                None,
                kit.tasks(),
                Arc::default(),
            )
            .await
            .expect("the store opens"),
        );
        let stop = tokio_util::sync::CancellationToken::new();
        let mut wait = drive.follow_moves().expect("the wait on the moves");
        assert_eq!(wait.seen(), Vec::<String>::new());
        let place = a_place(PLACE);
        let made = flume_seams::MoveFacts {
            id: "019ad3b0-1a00-7b11-8c22-3d44e55f6071".into(),
            place: PLACE.into(),
            question: "019ad3a4-5b00-7a3c-9e21-4f0d6b7c8a91".into(),
            r#move: "retry".into(),
            words: None,
            by: "member-7f3a".into(),
            made_at: "2026-11-30T09:30:00Z".into(),
            answer: None,
            answers: None,
            picked: None,
            said: vec![],
        };
        let commit = |events: Vec<Event>| {
            let asked = drive.clone();
            kit.tasks().core(move |_| {
                asked.commit(&events).expect("the commit");
                asked.unanswered().expect("the moves with no answer")
            })
        };
        // The move wakes the wait at once, not at its minute, and the
        // profile gives it as a move with no answer.
        let before = tokio::time::Instant::now();
        let unanswered = commit(vec![launch_of(&place), place.made_event(&made)]).await;
        wait.changed(&stop).await.expect("the wait wakes");
        assert_eq!(
            tokio::time::Instant::now(),
            before,
            "the wait woke at its minute"
        );
        assert_eq!(wait.seen(), vec![made.id.clone()]);
        assert_eq!(unanswered, vec![made.clone()]);
        // Its answer wakes it again, and the profile gives no move.
        let answer = flume_seams::MoveAnswerFacts {
            done: true,
            words: None,
            host: None,
            at: "2026-11-30T09:30:02Z".into(),
        };
        let unanswered = commit(vec![place.move_answered_event(&made.id, &answer)]).await;
        wait.changed(&stop).await.expect("the wait wakes");
        assert_eq!(
            tokio::time::Instant::now(),
            before,
            "the wait woke at its minute"
        );
        assert_eq!(wait.seen(), Vec::<String>::new());
        assert_eq!(unanswered, vec![]);
    });
}

/// drive-store-profile's "Controls and their answers": a store of `local`
/// takes a `pause` `ctl-1`, a `reprioritise`
/// `ctl-2`, an answer of `ctl-1` naming `hst-a` and one naming no host,
/// and gives `ctl-1` and then `ctl-2` in the store's settled order,
/// `ctl-1` with its two answers and `ctl-2` with none
/// (flume-host-does-each-live-control-and-each-host-answers-it).
#[test]
fn the_profile_gives_the_live_controls_in_settled_order() {
    kit::run(Setup::default(), |kit| async move {
        let opened = Opened::at(kit.state()).await;
        let asked = opened.drive.clone();
        let control = |id: &str, act: ControlActFacts| ControlFacts {
            id: id.into(),
            act,
            at: "2026-12-11T09:00:00Z".into(),
            answers: vec![],
        };
        let answer = |host: Option<&str>| ControlAnswerFacts {
            done: true,
            words: None,
            host: host.map(str::to_string),
            at: "2026-12-11T09:00:05Z".into(),
        };
        let mut pause = control(
            "ctl-1",
            ControlActFacts::Pause {
                stream: "work".into(),
            },
        );
        let priority = control(
            "ctl-2",
            ControlActFacts::Reprioritise {
                place: PLACE.into(),
                priority: 5,
            },
        );
        pause.answers = vec![answer(Some("hst-a")), answer(None)];
        let events = vec![
            pause.asked_event(),
            priority.asked_event(),
            pause.answered_event(&pause.answers[0]),
            pause.answered_event(&pause.answers[1]),
        ];
        let controls = kit
            .tasks()
            .core(move |_| {
                for event in &events {
                    asked
                        .commit(std::slice::from_ref(event))
                        .unwrap_or_else(|why| panic!("{}: {why}", event.name()));
                }
                asked.controls().expect("the controls")
            })
            .await;
        assert_eq!(controls, vec![pause, priority]);
        opened.stop().await;
    });
}

/// drive-store-profile's "An answer committed twice": a `pause`, its answer
/// done naming `hst-a`, its answer not done naming `hst-a`, then a
/// `reprioritise` with its answer done and an answer of it naming `hst-b`:
/// the store's event log holds one answer of each, and the profile gives
/// the pause answered done by `hst-a`
/// (every-act-of-flume-is-safe-to-repeat,
/// flume-host-does-each-live-control-and-each-host-answers-it).
#[test]
fn a_repeated_answer_of_a_control_commits_nothing() {
    kit::run(Setup::default(), |kit| async move {
        let opened = Opened::at(kit.state()).await;
        let asked = opened.drive.clone();
        let control = |id: &str, act: ControlActFacts| ControlFacts {
            id: id.into(),
            act,
            at: "2026-12-11T09:00:00Z".into(),
            answers: vec![],
        };
        let answer = |done: bool, host: &str| ControlAnswerFacts {
            done,
            words: (!done).then(|| "flume host runs no stream work".to_string()),
            host: Some(host.into()),
            at: "2026-12-11T09:00:05Z".into(),
        };
        let pause = control(
            "ctl-pause",
            ControlActFacts::Pause {
                stream: "work".into(),
            },
        );
        let priority = control(
            "ctl-priority",
            ControlActFacts::Reprioritise {
                place: PLACE.into(),
                priority: 5,
            },
        );
        let (taken, controls) = kit
            .tasks()
            .core(move |_| {
                let taken = [
                    asked.commit(&[pause.asked_event()]),
                    asked.commit(&[pause.answered_event(&answer(true, "hst-a"))]),
                    asked.commit(&[pause.answered_event(&answer(false, "hst-a"))]),
                    asked.commit(&[
                        priority.asked_event(),
                        priority.answered_event(&answer(true, "hst-a")),
                    ]),
                    asked.commit(&[priority.answered_event(&answer(true, "hst-b"))]),
                ];
                (taken, asked.controls().expect("the controls"))
            })
            .await;
        assert_eq!(taken, [Ok(1), Ok(1), Ok(0), Ok(2), Ok(0)]);
        let answers: Vec<Vec<(bool, Option<&str>)>> = controls
            .iter()
            .map(|control| {
                control
                    .answers
                    .iter()
                    .map(|answer| (answer.done, answer.host.as_deref()))
                    .collect()
            })
            .collect();
        assert_eq!(
            answers,
            [vec![(true, Some("hst-a"))], vec![(true, Some("hst-a"))]]
        );
        opened.stop().await;
        let folder = kit.data().join(STORES).join("flume_local");
        let log = std::fs::read(folder.join("eventlog.db")).expect("the event log");
        assert_eq!(
            memchr::memmem::find_iter(&log, CONTROL_ANSWERED.as_bytes()).count(),
            2,
            "the LiveControlAnswered events the event log holds"
        );
    });
}

/// drive-store-profile's "A control committed and answered": the wait on
/// the controls that no host named `hst-a` answered wakes at once at a
/// `pause` committed to the open store and gives it, gives it still after
/// its answer by `hst-b`, and gives none after its answer by `hst-a`
/// (a-wait-follows-one-things-rows-and-wakes-on-its-commits-and-each-minute).
#[test]
fn a_control_committed_wakes_the_wait_on_the_controls() {
    kit::run(Setup::default(), |kit| async move {
        let drive = Arc::new(
            drive_store(
                &folders(kit.state()),
                LOCAL_DRIVE,
                None,
                kit.tasks(),
                Arc::default(),
            )
            .await
            .expect("the store opens"),
        );
        let stop = tokio_util::sync::CancellationToken::new();
        let mut wait = drive
            .follow_controls(Some("hst-a"))
            .expect("the wait on the controls");
        assert_eq!(wait.seen(), Vec::<String>::new());
        let pause = ControlFacts {
            id: "ctl-pause".into(),
            act: ControlActFacts::Pause {
                stream: "work".into(),
            },
            at: "2026-12-11T09:00:00Z".into(),
            answers: vec![],
        };
        let answer = |host: &str| ControlAnswerFacts {
            done: true,
            words: None,
            host: Some(host.into()),
            at: "2026-12-11T09:00:05Z".into(),
        };
        let commit = |events: Vec<Event>| {
            let asked = drive.clone();
            kit.tasks().core(move |_| {
                asked.commit(&events).expect("the commit");
            })
        };
        // The control wakes the wait at once, not at its minute.
        let before = tokio::time::Instant::now();
        commit(vec![pause.asked_event()]).await;
        wait.changed(&stop).await.expect("the wait wakes");
        assert_eq!(
            tokio::time::Instant::now(),
            before,
            "the wait woke at its minute"
        );
        assert_eq!(wait.seen(), vec![pause.id.clone()]);
        // Another host's answer leaves it the host's to do.
        commit(vec![pause.answered_event(&answer("hst-b"))]).await;
        assert_eq!(wait.seen(), vec![pause.id.clone()]);
        // The host's own answer wakes the wait, and it gives none.
        commit(vec![pause.answered_event(&answer("hst-a"))]).await;
        wait.changed(&stop).await.expect("the wait wakes");
        assert_eq!(
            tokio::time::Instant::now(),
            before,
            "the wait woke at its minute"
        );
        assert_eq!(wait.seen(), Vec::<String>::new());
    });
}

/// A status of the request 1 of `lch-1` to merge the place [`PLACE`].
fn merge_status(status: MergeStatusWord, at: &str) -> MergeStatusFacts {
    MergeStatusFacts {
        status,
        place: Some(PLACE.into()),
        active_places: vec![],
        head: None,
        reason: None,
        at: at.into(),
    }
}

const FIRST_HEAD: &str = "056c3fe5cfcbc85096f914c1e68d74ea88856225";
const SECOND_HEAD: &str = "1c6bd02e5cb1ce3f3f6f1c0fe8a2b1b0b40a1c55";

/// drive-store-profile's "A request, a status and a request again": a store
/// of `local` takes request 1, its status `blocked` and request 1 at another
/// head, and gives one request, open, at the second head, with its one
/// status.
#[test]
fn the_profile_gives_the_merge_requests_in_the_stores_order() {
    kit::run(Setup::default(), |kit| async move {
        let opened = Opened::at(kit.state()).await;
        let asked = opened.drive.clone();
        let blocked = merge_status(MergeStatusWord::Blocked, "2026-12-27T10:01:00Z");
        let events = [
            merge_requested_event("lch-1", 1, FIRST_HEAD, "2026-12-27T10:00:00Z"),
            blocked.event("lch-1", 1),
            merge_requested_event("lch-1", 1, SECOND_HEAD, "2026-12-27T10:02:00Z"),
        ];
        let requests = kit
            .tasks()
            .core(move |_| {
                for event in &events {
                    asked
                        .commit(std::slice::from_ref(event))
                        .unwrap_or_else(|why| panic!("{}: {why}", event.name()));
                }
                asked.merge_requests().expect("the requests")
            })
            .await;
        assert_eq!(
            requests,
            [MergeRequestFacts {
                launch: "lch-1".into(),
                request_number: 1,
                head: Some(SECOND_HEAD.into()),
                at: "2026-12-27T10:02:00Z".into(),
                canceled: false,
                open: true,
                statuses: vec![blocked],
            }]
        );
        opened.stop().await;
    });
}

/// drive-store-profile's "A status committed twice": request 1 and its
/// status `queued`, and then that status again with a later time, which
/// commits nothing (every-act-of-flume-is-safe-to-repeat).
#[test]
fn a_repeated_status_of_a_merge_request_commits_nothing() {
    kit::run(Setup::default(), |kit| async move {
        let opened = Opened::at(kit.state()).await;
        let asked = opened.drive.clone();
        let (taken, requests) = kit
            .tasks()
            .core(move |_| {
                let queued = |at| merge_status(MergeStatusWord::Queued, at).event("lch-1", 1);
                let request = merge_requested_event("lch-1", 1, FIRST_HEAD, "2026-12-27T10:00:00Z");
                let taken = [
                    asked.commit(&[request, queued("2026-12-27T10:01:00Z")]),
                    asked.commit(&[queued("2026-12-27T10:02:00Z")]),
                ];
                (taken, asked.merge_requests().expect("the requests"))
            })
            .await;
        assert_eq!(taken, [Ok(2), Ok(0)]);
        let statuses: Vec<_> = requests.iter().flat_map(|held| &held.statuses).collect();
        assert_eq!(
            statuses,
            [&merge_status(
                MergeStatusWord::Queued,
                "2026-12-27T10:01:00Z"
            )]
        );
        opened.stop().await;
    });
}

/// drive-store-profile's "A request asked, answered and canceled": the wait
/// on the open requests wakes at once at request 1, its status `queued`, its
/// cancel and its status `canceled`, and gives the request, none, the
/// request and none
/// (a-wait-follows-one-things-rows-and-wakes-on-its-commits-and-each-minute).
#[test]
fn a_merge_request_committed_wakes_the_wait_on_them() {
    kit::run(Setup::default(), |kit| async move {
        let drive = Arc::new(
            drive_store(
                &folders(kit.state()),
                LOCAL_DRIVE,
                None,
                kit.tasks(),
                Arc::default(),
            )
            .await
            .expect("the store opens"),
        );
        let stop = tokio_util::sync::CancellationToken::new();
        let mut wait = drive
            .follow_merge_requests()
            .expect("the wait on the requests");
        assert_eq!(wait.seen(), Vec::<String>::new());
        let status = |word, at| merge_status(word, at).event("lch-1", 1);
        let open = vec!["lch-1 1".to_string()];
        let steps = [
            (
                merge_requested_event("lch-1", 1, FIRST_HEAD, "2026-12-27T10:00:00Z"),
                open.clone(),
            ),
            (
                status(MergeStatusWord::Queued, "2026-12-27T10:01:00Z"),
                vec![],
            ),
            (
                merge_cancel_requested_event("lch-1", 1, "2026-12-27T10:02:00Z"),
                open,
            ),
            (
                status(MergeStatusWord::Canceled, "2026-12-27T10:03:00Z"),
                vec![],
            ),
        ];
        let before = tokio::time::Instant::now();
        for (event, given) in steps {
            let name = event.name();
            let asked = drive.clone();
            kit.tasks()
                .core(move |_| {
                    asked.commit(&[event]).expect("the commit");
                })
                .await;
            wait.changed(&stop).await.expect("the wait wakes");
            assert_eq!(
                tokio::time::Instant::now(),
                before,
                "the wait woke at its minute after {name}"
            );
            assert_eq!(wait.seen(), given, "after {name}");
        }
    });
}
