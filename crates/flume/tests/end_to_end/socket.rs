//! flume host's socket to the cloud of each account the host is attached to:
//! the capacity it carries, read from the core over the fakes as status reads
//! it, and its frames, each held to its version of the socket's schema; the
//! account's drives that the cloud sends, kept in its `host.toml`, and the
//! repositories it sends each drive; and the socket itself, at a stand-in
//! cloud on `127.0.0.1`, on a current-thread runtime with tokio's clock
//! paused, each account's key in a store in memory
//! (the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock,
//! a-gate-test-asserts-no-real-time-bound).

#[path = "cloud_amendments.rs"]
mod amendments;

use crate::common::{cores_of_no_place, relays_of_no_place, stopped, KeyRead};
use flume::commands::Build;
use flume::host::attach::{labels, Accounts, AUTH_SCHEME};
use flume::host::config::HostConfig;
use flume::host::follows::{self, Follows, Heard};
use flume::host::repositories::Repositories;
use flume::host::socket::{self, Attached, Capacities, Ended, Stores};
use flume::resident::Say;
use flume_conformance::engine::kind_sources::{holds, host_locks, packaged};
use flume_conformance::engine::world::{launch, launched, World, REPOSITORY};
use flume_conformance::seams::kinds::hash_of;
use flume_core::{
    Answer, HeldKind, HostCapacity, HostStatus, RoomWanted, StreamCapacity, WaitingStage,
};
use flume_fakes::{kind_identity, FakeDriveStore, FakeInbox, Plan, HOST_LOCK};
use flume_seams::inbox::Inbox;
use flume_seams::*;
use futures::StreamExt as _;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;
use tokio::time::{sleep, Instant};
use tokio_tungstenite::tungstenite::handshake::server::{
    Callback, ErrorResponse, Request, Response,
};
use tokio_tungstenite::tungstenite::http::StatusCode;
use tokio_tungstenite::tungstenite::protocol::CloseFrame;
use tokio_tungstenite::tungstenite::Message;
use weir_attach::{
    read_attachment, write_attachment, Attachment, Drive, HostKey, KeyError, KeyName, KeyStore,
    Origin,
};
use weir_bounded::{Halt, TRY_FOR};
use weir_resident::tasks::Tasks;

/// The host's part of status.
fn host_status(world: &World) -> HostStatus {
    match world.engine().status(None) {
        Answer::Status { host, .. } => host,
        other => panic!("status answered {other:?}"),
    }
}

/// The host declares `name` with `agents` as its bound and `priority`.
fn declare(world: &World, name: &str, agents: Option<u32>, priority: i64) {
    world.host.set_stream(
        name,
        Some(Stream {
            agents,
            priority,
            pool: None,
            ..Stream::default()
        }),
    );
}

/// Fixes launched as `names` in `stream`, each settled once, so each
/// runs its first agent.
fn fixes_in(world: &World, stream: &str, names: &[&str]) {
    for name in names {
        launched(&world.engine.launch(&Launch {
            stream: Some(stream.into()),
            ..launch("fix", name, Some("x"))
        }))
        .unwrap_or_else(|error| panic!("the fix {name}: {error}"));
        world.settle(&World::id("fix", name));
    }
}

/// The host bounded at 4 with 3 agents running: `work` at priority 10
/// runs 2 of its bound of 2, and `default` runs 1 with no bound of its
/// own.
fn a_host_and_its_streams() -> World {
    let world = World::new();
    world.host.set_bound(Some(4));
    declare(&world, "work", Some(2), 10);
    fixes_in(&world, "work", &["one", "two"]);
    fixes_in(&world, DEFAULT_STREAM, &["three"]);
    world
}

/// The capacity holds the host's agents running, its bound and its room,
/// and each stream's name, priority, agents running, bound and room, the
/// numbers and the order of streams that status gives at the same reading
/// (how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it).
#[test]
fn the_capacity_is_the_hosts_as_status_gives_it() {
    let world = a_host_and_its_streams();
    let capacity = world.engine().capacity();
    assert_eq!(
        capacity,
        HostCapacity {
            running: 3,
            bound: Some(4),
            room: Some(1),
            streams: vec![
                StreamCapacity {
                    name: "work".into(),
                    priority: 10,
                    running: 2,
                    bound: Some(2),
                    room: Some(0),
                    waiting: vec![],
                },
                StreamCapacity {
                    name: DEFAULT_STREAM.into(),
                    priority: 0,
                    running: 1,
                    bound: None,
                    room: None,
                    waiting: vec![],
                },
            ],
        },
        "the host's capacity"
    );
    let status = host_status(&world);
    assert_eq!(
        (status.running, status.bound, status.room),
        (capacity.running, capacity.bound, capacity.room),
        "the host's part of status at the same reading"
    );
    let streams: Vec<StreamCapacity> = status
        .streams
        .iter()
        .map(|stream| StreamCapacity {
            name: stream.name.clone(),
            priority: stream.priority,
            running: stream.running,
            bound: stream.bound,
            room: stream.room,
            // Nothing waits for room on this host.
            waiting: vec![],
        })
        .collect();
    assert_eq!(
        streams, capacity.streams,
        "each stream of status at the same reading"
    );
}

/// Fixes of the drive `atlas`, launched as `names` in `stream`, each settled
/// once, so each that finds room runs its first agent and each that does
/// not waits for room.
fn atlas_fixes_in(world: &World, stream: &str, names: &[&str]) {
    for name in names {
        launched(&world.engine.launch(&Launch {
            stream: Some(stream.into()),
            drive: Some("atlas".into()),
            ..launch("fix", name, Some("x"))
        }))
        .unwrap_or_else(|error| panic!("the fix {name}: {error}"));
        world.settle(&World::id("fix", name));
    }
}

/// A host attached to the drive `atlas`, its store open, bounded at 2 and
/// full: `work`, at priority 10 and bounded at 1, runs one fix of `local`,
/// and `default` runs another.
fn a_full_host_of_atlas() -> World {
    let world = World::new();
    world.host.set_attached_drives(&["atlas"]);
    world.drives.open("atlas");
    world.host.set_bound(Some(2));
    declare(&world, "work", Some(1), 10);
    fixes_in(&world, "work", &["one"]);
    fixes_in(&world, DEFAULT_STREAM, &["two"]);
    world
}

/// The core's capacity gives each stream's stages that wait for room in the
/// order that status gives its stream's queue, from the same reading, each
/// with its place's id in flume's store, its drive, its stage and the room
/// status names it short of
/// (the-cloud-shows-flumes-own-start-order-of-the-waiting-stages).
#[test]
fn the_capacity_gives_each_streams_waiting_stages_in_statuss_order() {
    let world = a_full_host_of_atlas();
    atlas_fixes_in(&world, "work", &["three", "four"]);
    atlas_fixes_in(&world, DEFAULT_STREAM, &["five"]);
    let capacity = world.engine().capacity();
    let status = host_status(&world);
    let waiting: usize = capacity
        .streams
        .iter()
        .map(|stream| stream.waiting.len())
        .sum();
    assert_eq!(waiting, 3, "the stages that wait: {capacity:?}");
    for stream in &status.streams {
        let of = capacity
            .streams
            .iter()
            .find(|capacity| capacity.name == stream.name)
            .unwrap_or_else(|| panic!("the capacity gives no stream {}", stream.name));
        let queued: Vec<(PlaceId, String, RoomWanted)> = stream
            .queue
            .iter()
            .map(|queued| {
                (
                    queued.place.clone(),
                    queued.stage.clone(),
                    queued.wants.clone(),
                )
            })
            .collect();
        let given: Vec<(PlaceId, String, RoomWanted)> = of
            .waiting
            .iter()
            .map(|waiting| {
                (
                    waiting.place.clone(),
                    waiting.stage.clone(),
                    waiting.wants.clone(),
                )
            })
            .collect();
        assert_eq!(
            given, queued,
            "{}'s waiting stages, in status's order",
            stream.name
        );
        for waiting in &of.waiting {
            let place = world
                .status(&waiting.place)
                .unwrap_or_else(|why| panic!("{}: {why}", waiting.place));
            assert!(
                place.store_id.is_some(),
                "{} has no id in the store",
                waiting.place
            );
            assert_eq!(
                (waiting.store_id.as_deref(), waiting.drive.as_str()),
                (place.store_id.as_deref(), "atlas"),
                "{}'s id in the store and its drive",
                waiting.place
            );
        }
    }
    let names = |stream: &str| -> Vec<PlaceId> {
        capacity
            .streams
            .iter()
            .find(|capacity| capacity.name == stream)
            .map(|stream| {
                stream
                    .waiting
                    .iter()
                    .map(|waiting| waiting.place.clone())
                    .collect()
            })
            .unwrap_or_default()
    };
    assert_eq!(
        names("work"),
        [World::id("fix", "three"), World::id("fix", "four")],
        "work's waiting places"
    );
    assert_eq!(
        names(DEFAULT_STREAM),
        [World::id("fix", "five")],
        "default's waiting places"
    );
}

/// Each way a frame fails version 1: its object holds `id`, `name` and
/// `args` alone, `id` a string of 1 to 128 characters, `name`
/// `v1.Capacity`, and `args` passes `Capacity.schema.json`.
fn frame_fails(frame: &str) -> Vec<String> {
    frame_fails_as(frame, "v1", "Capacity")
}

/// Each way a frame fails the message `message` of the version `version`:
/// its object holds `id`, `name` and `args` alone, `id` a string of 1 to
/// 128 characters, `name` `<version>.<message>`, and `args` passes the
/// socket's generated check of the message, the one check of a message
/// in flume (each-stores-events-have-one-schema-and-one-generator).
fn frame_fails_as(frame: &str, version: &str, message: &str) -> Vec<String> {
    let value: Value =
        serde_json::from_str(frame).unwrap_or_else(|error| panic!("the frame {frame}: {error}"));
    let mut fails = vec![];
    let keys: Vec<&str> = value
        .as_object()
        .map(|object| object.keys().map(String::as_str).collect())
        .unwrap_or_default();
    let mut sorted = keys.clone();
    sorted.sort_unstable();
    if sorted != ["args", "id", "name"] {
        fails.push(format!("its keys are {keys:?}"));
    }
    let id = value["id"].as_str().unwrap_or_default();
    if !(1..=128).contains(&id.chars().count()) {
        fails.push(format!("its id {:?}", value["id"]));
    }
    if value["name"] != format!("{version}.{message}").as_str() {
        fails.push(format!("its name {}", value["name"]));
    }
    if let Err(refused) = flume_host_socket::check(&format!("{version}.{message}"), &value["args"])
    {
        fails.push(refused.to_string());
    }
    fails
}

/// A stream of the host's capacity named `name`, running 1 of a bound of
/// 2.
fn stream(name: &str, priority: i64) -> StreamCapacity {
    StreamCapacity {
        name: name.into(),
        priority,
        running: 1,
        bound: Some(2),
        room: Some(1),
        waiting: vec![],
    }
}

/// A capacity holds only what version 1 carries: of 17 streams, one named
/// in 65 characters, it holds the first 16 of status's order whose names
/// are of 64 characters or fewer, names each stream it left out and why,
/// and its frame passes version 1's schema
/// (flume-hosts-socket-is-a-hosts-call-with-a-pinned-schema).
#[test]
fn a_capacity_holds_only_what_version_one_carries() {
    let long = "l".repeat(65);
    let mut streams: Vec<StreamCapacity> = (0..16)
        .map(|at| stream(&format!("s{at:02}"), 100 - at))
        .collect();
    streams.insert(3, stream(&long, 97));
    let capacity = HostCapacity {
        running: 17,
        bound: None,
        room: None,
        streams,
    };
    let carried = socket::carried(&capacity);
    let names: Vec<&str> = carried
        .capacity
        .streams
        .iter()
        .map(|stream| stream.name.as_str())
        .collect();
    let first: Vec<String> = (0..16).map(|at| format!("s{at:02}")).collect();
    assert_eq!(names, first, "the streams carried");
    assert_eq!(carried.left_out.len(), 1, "{:?}", carried.left_out);
    assert!(
        carried.left_out[0].contains(&long) && carried.left_out[0].contains("64 characters"),
        "{:?}",
        carried.left_out
    );
    let frame = socket::frame("4d7e3c1a-0b8e-4a6f-9d2c-7e5f1a3b9c08", &carried.capacity);
    assert_eq!(frame_fails(&frame), Vec::<String>::new(), "{frame}");

    // Seventeen streams that each fit: the last of status's order is left
    // out as past the 16, named, and the frame still passes.
    let mut seventeen = capacity.clone();
    seventeen.streams[3].name = "s16".into();
    seventeen
        .streams
        .sort_by(|a, b| b.priority.cmp(&a.priority).then(a.name.cmp(&b.name)));
    let last = seventeen.streams[16].name.clone();
    let carried = socket::carried(&seventeen);
    assert_eq!(carried.capacity.streams.len(), 16);
    assert!(
        carried.left_out.len() == 1
            && carried.left_out[0].contains(&last)
            && carried.left_out[0].contains("16 streams"),
        "{:?}",
        carried.left_out
    );
    let frame = socket::frame("an-id", &carried.capacity);
    assert_eq!(frame_fails(&frame), Vec::<String>::new(), "{frame}");

    // A capacity with no bound and no stream carries as it is.
    let none = socket::carried(&HostCapacity {
        running: 0,
        bound: None,
        room: None,
        streams: vec![],
    });
    assert!(none.left_out.is_empty());
    assert_eq!(
        frame_fails(&socket::frame("x", &none.capacity)),
        Vec::<String>::new()
    );
}

/// The stage `code` of the place numbered `at`, of the drive `drive`,
/// waiting short of `wants`, its id in flume's store `at` in 32 hexadecimal
/// digits.
fn waiting_stage(at: u64, drive: &str, wants: RoomWanted) -> WaitingStage {
    WaitingStage {
        place: PlaceId::new(format!("/places/fix--{at}")),
        store_id: Some(format!("{at:032x}")),
        drive: drive.into(),
        stage: "code".into(),
        wants,
    }
}

/// A full host whose stream `work` waits on `waiting`, and whose stream
/// `default` waits on none.
fn waiting_in_work(waiting: Vec<WaitingStage>) -> HostCapacity {
    HostCapacity {
        running: 2,
        bound: Some(2),
        room: Some(0),
        streams: vec![
            StreamCapacity {
                waiting,
                ..stream("work", 10)
            },
            stream(DEFAULT_STREAM, 0),
        ],
    }
}

/// The drives `drives`, by their ids, as a `host.toml` names them.
fn drives_of(drives: &[&str]) -> std::collections::BTreeSet<String> {
    drives.iter().map(|drive| drive.to_string()).collect()
}

/// Each waiting stage of the stream `stream` of a `v4.Capacity`'s args, as
/// its place, its line and the room it lacks.
fn lines_of(args: &Value, stream: &str) -> Vec<(String, i64, String)> {
    args["streams"]
        .as_array()
        .expect("the streams")
        .iter()
        .find(|of| of["name"] == stream)
        .unwrap_or_else(|| panic!("no stream {stream}: {args}"))["waiting"]
        .as_array()
        .expect("the waiting stages")
        .iter()
        .map(|stage| {
            (
                stage["place"].as_str().expect("a place").to_string(),
                stage["line"].as_i64().expect("a line"),
                stage["lacks"].as_str().expect("a room").to_string(),
            )
        })
        .collect()
}

/// `args` with each stream's waiting stages taken out: the host and the
/// streams.
fn without_waiting(args: &Value) -> Value {
    let mut args = args.clone();
    for stream in args["streams"].as_array_mut().expect("the streams") {
        stream.as_object_mut().expect("a stream").remove("waiting");
    }
    args
}

/// host-socket's "Two accounts and a place of local": an account's
/// `v4.Capacity` names only the waiting stages of its `host.toml`'s drives,
/// each at its line among every stage that waits in its stream, and both
/// accounts read the same host and streams
/// (the-cloud-shows-flumes-own-start-order-of-the-waiting-stages,
/// hosts-are-registered-per-account-and-a-drive-is-served-by-any-host-of-its-stream).
#[test]
fn a_capacity_of_version_four_names_only_the_accounts_stages() {
    let capacity = waiting_in_work(vec![
        waiting_stage(1, "atlas", RoomWanted::Host { bound: Some(2) }),
        waiting_stage(2, LOCAL_DRIVE, RoomWanted::Host { bound: Some(2) }),
        waiting_stage(3, "boreas", RoomWanted::Host { bound: Some(2) }),
        waiting_stage(4, "atlas", RoomWanted::Host { bound: Some(2) }),
    ]);
    let atlas = socket::listed(&capacity, &drives_of(&["atlas"]), "acct-1");
    let boreas = socket::listed(&capacity, &drives_of(&["boreas"]), "acct-2");
    let (atlas, boreas) = (
        serde_json::to_value(&atlas.capacity).unwrap(),
        serde_json::to_value(&boreas.capacity).unwrap(),
    );
    let id = |at: u64| format!("{at:032x}");
    assert_eq!(
        lines_of(&atlas, "work"),
        [(id(1), 1, "host".into()), (id(4), 4, "host".into())],
        "atlas's stages"
    );
    assert_eq!(
        lines_of(&boreas, "work"),
        [(id(3), 3, "host".into())],
        "boreas's stage"
    );
    for args in [&atlas, &boreas] {
        assert!(
            !args.to_string().contains(&id(2)),
            "the stage of local is named: {args}"
        );
        assert_eq!(lines_of(args, DEFAULT_STREAM), [], "default's stages");
        assert_eq!(
            flume_host_socket::check("v4.Capacity", args),
            Ok(()),
            "{args}"
        );
    }
    let carried = serde_json::to_value(socket::carried(&capacity).capacity).unwrap();
    assert_eq!(without_waiting(&atlas), carried, "atlas's host and streams");
    assert_eq!(
        without_waiting(&boreas),
        carried,
        "boreas's host and streams"
    );
}

/// host-socket's "Each room a stage lacks": the room status names a
/// waiting stage short of reads in the decision's words, status's
/// `kept-free` as `label`
/// (the-cloud-shows-flumes-own-start-order-of-the-waiting-stages,
/// a-label-is-a-share-of-its-streams-agents-and-nothing-more).
#[test]
fn each_room_a_waiting_stage_lacks_reads_in_the_decisions_words() {
    let capacity = waiting_in_work(vec![
        waiting_stage(1, "atlas", RoomWanted::Host { bound: Some(2) }),
        waiting_stage(
            2,
            "atlas",
            RoomWanted::Stream {
                stream: "work".into(),
                bound: 2,
            },
        ),
        waiting_stage(
            3,
            "atlas",
            RoomWanted::KeptFree {
                stream: "work".into(),
                labels: vec!["review".into()],
            },
        ),
        waiting_stage(
            4,
            "atlas",
            RoomWanted::Pool {
                pool: "ops".into(),
                until: None,
            },
        ),
    ]);
    let listed = socket::listed(&capacity, &drives_of(&["atlas"]), "acct-1");
    let args = serde_json::to_value(&listed.capacity).unwrap();
    let lacks: Vec<String> = lines_of(&args, "work")
        .into_iter()
        .map(|(_, _, lacks)| lacks)
        .collect();
    assert_eq!(lacks, ["host", "stream", "label", "pool"]);
    assert_eq!(
        flume_host_socket::check("v4.Capacity", &args),
        Ok(()),
        "{args}"
    );
}

/// host-socket's "A turn and a conversation": a stage that status gives
/// waiting its turn, or on a process of its conversation, lacks the
/// host's room, as does one short of the host's at its bound of 2: version
/// 4 names no other room for either
/// (the-cloud-shows-flumes-own-start-order-of-the-waiting-stages).
#[test]
fn a_turn_and_a_conversation_lack_the_host() {
    let capacity = waiting_in_work(vec![
        waiting_stage(1, "atlas", RoomWanted::Turn { ahead: 1 }),
        waiting_stage(
            2,
            "atlas",
            RoomWanted::Conversation {
                processes: vec![flume_seams::LiveProcess {
                    pid: 4242,
                    started: 9000,
                }],
                unread: None,
            },
        ),
        waiting_stage(3, "atlas", RoomWanted::Host { bound: Some(2) }),
    ]);
    let listed = socket::listed(&capacity, &drives_of(&["atlas"]), "acct-1");
    let args = serde_json::to_value(&listed.capacity).unwrap();
    let lacks: Vec<String> = lines_of(&args, "work")
        .into_iter()
        .map(|(_, _, lacks)| lacks)
        .collect();
    assert_eq!(lacks, ["host", "host", "host"]);
    assert_eq!(
        flume_host_socket::check("v4.Capacity", &args),
        Ok(()),
        "{args}"
    );
}

/// host-socket's "Sixty-six stages wait": the account's `v4.Capacity` lists
/// the first 64 of a stream's stages, its words name the account, the
/// stream and the 2 left out, and its frame passes version 4's schema.
#[test]
fn a_capacity_of_version_four_lists_at_most_64_stages_in_a_stream() {
    let capacity = waiting_in_work(
        (1..=66)
            .map(|at| waiting_stage(at, "atlas", RoomWanted::Host { bound: Some(2) }))
            .collect(),
    );
    let listed = socket::listed(&capacity, &drives_of(&["atlas"]), "acct-1");
    let args = serde_json::to_value(&listed.capacity).unwrap();
    let lines: Vec<i64> = lines_of(&args, "work")
        .into_iter()
        .map(|(_, line, _)| line)
        .collect();
    assert_eq!(lines, (1..=64).collect::<Vec<i64>>(), "work's lines");
    let words = listed.left_out.expect("the words of the stages left out");
    assert!(
        words.contains("the account acct-1")
            && words.contains("2 of its stages waiting in the stream work"),
        "{words}"
    );
    let frame = socket::listed_frame("4d7e3c1a-0b8e-4a6f-9d2c-7e5f1a3b9c08", &listed.capacity);
    assert_eq!(
        frame_fails_as(&frame, "v4", "Capacity"),
        Vec::<String>::new(),
        "{frame}"
    );

    // Sixty-four stages leave none out, and say nothing.
    let capacity = waiting_in_work(
        (1..=64)
            .map(|at| waiting_stage(at, "atlas", RoomWanted::Host { bound: Some(2) }))
            .collect(),
    );
    let listed = socket::listed(&capacity, &drives_of(&["atlas"]), "acct-1");
    assert_eq!(listed.left_out, None);
}

/// host-socket's "Three stages wait in one stream": over the fakes, the
/// account's `v4.Capacity` formed from the core's capacity lists the
/// places of `atlas` that wait in `work` in the order status gives `work`'s
/// queue, the place of the higher priority first, each with its place's
/// id in flume's store and its stage, each lacking the host's room
/// (the-cloud-shows-flumes-own-start-order-of-the-waiting-stages).
#[test]
fn three_stages_wait_in_one_stream() {
    let world = World::new();
    world.host.set_attached_drives(&["atlas"]);
    world.drives.open("atlas");
    world.host.set_bound(Some(2));
    declare(&world, "work", None, 0);
    fixes_in(&world, DEFAULT_STREAM, &["one", "two"]);
    for (name, priority) in [("three", 0), ("four", 10), ("five", 0)] {
        launched(&world.engine.launch(&Launch {
            stream: Some("work".into()),
            drive: Some("atlas".into()),
            priority,
            ..launch("fix", name, Some("x"))
        }))
        .unwrap_or_else(|error| panic!("the fix {name}: {error}"));
        world.settle(&World::id("fix", name));
    }
    let listed = socket::listed(&world.engine().capacity(), &drives_of(&["atlas"]), "acct-1");
    let args = serde_json::to_value(&listed.capacity).unwrap();
    assert_eq!(
        flume_host_socket::check("v4.Capacity", &args),
        Ok(()),
        "{args}"
    );
    let stage_of = |args: &Value, at: usize| -> String {
        args["streams"]
            .as_array()
            .and_then(|streams| streams.iter().find(|stream| stream["name"] == "work"))
            .and_then(|work| work["waiting"][at]["stage"].as_str())
            .unwrap_or_else(|| panic!("no stage {at} in work: {args}"))
            .to_string()
    };
    let status = host_status(&world);
    let work = status
        .streams
        .iter()
        .find(|stream| stream.name == "work")
        .expect("work in status");
    let queue: Vec<PlaceId> = work
        .queue
        .iter()
        .map(|queued| queued.place.clone())
        .collect();
    let order = [
        World::id("fix", "four"),
        World::id("fix", "three"),
        World::id("fix", "five"),
    ];
    assert_eq!(queue, order, "work's queue in status");
    let expected: Vec<(String, i64, String)> = order
        .iter()
        .zip(1..)
        .map(|(place, line)| {
            let id = world
                .status(place)
                .unwrap_or_else(|why| panic!("{place}: {why}"))
                .store_id
                .unwrap_or_else(|| panic!("{place} has no id in the store"));
            (id, line, "host".to_string())
        })
        .collect();
    assert_eq!(lines_of(&args, "work"), expected, "work's waiting stages");
    for (at, queued) in work.queue.iter().enumerate() {
        assert_eq!(
            stage_of(&args, at),
            queued.stage,
            "the stage at line {}",
            at + 1
        );
    }
}

/// A store of hosts' keys in memory, `Send` and `Sync`, that records each
/// read and the time of tokio's clock it came at; one that refuses fails
/// the test at any read.
#[derive(Default)]
struct Keys {
    kept: Mutex<BTreeMap<String, HostKey>>,
    reads: Mutex<Vec<(PathBuf, Instant)>>,
    refuses: AtomicBool,
}

impl KeyStore for Keys {
    fn keep(&self, name: &KeyName, key: &HostKey) -> Result<(), KeyError> {
        self.kept
            .lock()
            .unwrap()
            .insert(name.account().to_string(), key.clone());
        Ok(())
    }

    fn read<'a>(&'a self, name: &'a KeyName, _: &'a Halt) -> KeyRead<'a> {
        self.reads
            .lock()
            .unwrap()
            .push((name.path().to_path_buf(), Instant::now()));
        assert!(
            !self.refuses.load(Ordering::SeqCst),
            "the key store was read for {}",
            name.path().display()
        );
        let key = self.kept.lock().unwrap().get(name.account()).cloned();
        Box::pin(std::future::ready(Ok(key)))
    }
}

impl Keys {
    /// The key kept for the `host.toml` at `path`.
    fn of(&self, path: &Path) -> HostKey {
        let name = KeyName::of(path).expect("an absolute path");
        self.kept
            .lock()
            .unwrap()
            .get(name.account())
            .cloned()
            .expect("a key kept")
    }

    /// The times of each read of the key of the `host.toml` at `path`.
    fn reads_of(&self, path: &Path) -> Vec<Instant> {
        self.reads
            .lock()
            .unwrap()
            .iter()
            .filter(|(read, _)| read == path)
            .map(|(_, at)| *at)
            .collect()
    }
}

/// A scratch host: its folder, its accounts folder, its keys in memory,
/// the repositories a client gave it, kept in its own store, the lines
/// it says, and its tasks.
struct ScratchHost {
    root: PathBuf,
    accounts: Accounts,
    keys: Arc<Keys>,
    repositories: Arc<Repositories>,
    /// The computer's own store, which keeps the repositories.
    records: Arc<FakeDriveStore>,
    said: Arc<Mutex<Vec<String>>>,
    tasks: Tasks,
    /// The host's inbox, a fake, which the keeper of the drives' follows
    /// binds wherever the configuration names an inbox.
    inbox: Arc<FakeInbox>,
    /// The connections' end of the keeper of the drives' follows.
    follows: Follows,
    /// The keeper's end, until the keeper starts at the first socket.
    heard: Mutex<Option<Heard>>,
}

impl ScratchHost {
    fn new(label: &str) -> ScratchHost {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "flume-socket-{label}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("the scratch host");
        let keys = Arc::new(Keys::default());
        let records = Arc::new(FakeDriveStore::default());
        let (repositories, unread) = Repositories::over(records.clone());
        assert_eq!(unread, None, "the scratch host's repositories");
        let (follows, heard) = Follows::channel();
        ScratchHost {
            inbox: Arc::new(FakeInbox::new()),
            follows,
            heard: Mutex::new(Some(heard)),
            accounts: Accounts {
                folder: root.join("accounts"),
                keys: keys.clone(),
                labels: labels().expect("the calls' labels"),
            },
            root,
            keys,
            repositories: Arc::new(repositories),
            records,
            said: Arc::default(),
            tasks: Tasks::new(),
        }
    }

    /// Attaches the host to `account` at the cloud of `origin`, as
    /// [`ScratchHost::attach`] does, its `host.toml` naming `drives`, each
    /// by its id and name, and holding the tool's own key `tools`.
    fn attach_with(
        &self,
        account: &str,
        origin: &str,
        drives: &[(&str, Option<&str>)],
        tools: toml::Table,
    ) -> PathBuf {
        let path = self.attach(account, origin);
        let mut attachment = read_attachment(&path)
            .expect("host.toml read")
            .expect("host.toml");
        attachment.drives = drives_named(drives);
        attachment.tools = tools;
        write_attachment(&path, &attachment).expect("host.toml written");
        path
    }

    /// The `host.toml` of `account`.
    fn host_toml(&self, account: &str) -> PathBuf {
        self.accounts.folder.join(account).join("host.toml")
    }

    /// Attaches the host to `account` at the cloud of `origin`: a key made
    /// and kept for the account's `host.toml`, which is written with that
    /// key's id.
    fn attach(&self, account: &str, origin: &str) -> PathBuf {
        let path = self.host_toml(account);
        let key = HostKey::make().expect("a key");
        self.keys
            .keep(&KeyName::of(&path).expect("an absolute path"), &key)
            .expect("kept");
        self.write(account, origin, &key.id());
        path
    }

    /// Writes the `host.toml` of `account` at the cloud of `origin`, naming
    /// the host `host_id`.
    fn write(&self, account: &str, origin: &str, host_id: &str) {
        let path = self.host_toml(account);
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("the account's folder");
        write_attachment(
            &path,
            &Attachment {
                host_id: host_id.into(),
                account_id: account.into(),
                cloud_origin: Origin::read(origin).expect("an origin"),
                drives: vec![],
                tools: toml::Table::new(),
            },
        )
        .expect("host.toml written");
    }

    /// Where the host says its lines.
    fn say(&self) -> Say {
        let said = self.said.clone();
        Arc::new(move |line| said.lock().unwrap().push(line.to_string()))
    }

    fn said(&self) -> Vec<String> {
        self.said.lock().unwrap().clone()
    }

    /// The lines said that name `account`.
    fn said_of(&self, account: &str) -> Vec<String> {
        let named = format!("the account {account}");
        self.said()
            .into_iter()
            .filter(|line| line.contains(&named))
            .collect()
    }

    /// Holds the socket of `account`, carrying what `capacity` holds and no
    /// versions, as flume host holds each account's socket, in a scope of
    /// its own.
    fn hold(
        &self,
        account: &str,
        capacity: watch::Receiver<Option<socket::Sent>>,
    ) -> (Tasks, JoinHandle<Ended>) {
        let (_none, versions) = watch::channel(None);
        self.hold_with(account, capacity, versions)
    }

    /// Holds the socket of `account`, carrying what `capacity` and
    /// `versions` hold and no kinds, as flume host holds each account's
    /// socket, in a scope of its own.
    fn hold_with(
        &self,
        account: &str,
        capacity: watch::Receiver<Option<socket::Sent>>,
        versions: watch::Receiver<Option<socket::SentVersions>>,
    ) -> (Tasks, JoinHandle<Ended>) {
        let (_none, kinds) = watch::channel(None);
        let reports = socket::HostReports {
            versions,
            kinds,
            relays: relays_of_no_place(),
            cores: cores_of_no_place(),
        };
        let scope = self.tasks.scope();
        let attached = Attached::of(&self.accounts, &self.host_toml(account));
        let (on, say) = (scope.clone(), self.say());
        let given = self.repositories.follow();
        let follows = self.keeper();
        let held = scope
            .spawn(move |_| socket::hold(attached, capacity, reports, given, follows, on, say));
        (scope, held)
    }

    /// The managed layer of the host's configuration, which the keeper of
    /// the drives' follows reads at each recording.
    fn config_file(&self) -> PathBuf {
        self.root.join("config").join("config.toml")
    }

    /// Writes the managed layer so that it names the host's inbox and the
    /// drives `sources` as those whose sources the host runs.
    fn runs_sources_of(&self, sources: &[&str]) {
        let path = self.config_file();
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("the config folder");
        let named: Vec<String> = sources.iter().map(|drive| format!("{drive:?}")).collect();
        std::fs::write(
            &path,
            format!(
                "[host]\ninbox = {:?}\nsources = [{}]\n",
                flume::profiles::inbox_profiles()[0],
                named.join(", ")
            ),
        )
        .expect("the managed layer");
    }

    /// The connections' end of the keeper of the drives' follows, which
    /// starts at the first ask: it reads the managed layer
    /// [`ScratchHost::config_file`] at each recording, and binds the fake
    /// inbox wherever it names an inbox.
    fn keeper(&self) -> Follows {
        if let Some(heard) = self.heard.lock().unwrap().take() {
            let path = self.config_file();
            let read: follows::ReadConfig = Arc::new(move || HostConfig::read(&path));
            let inbox = self.inbox.clone();
            let bind: follows::BindInbox =
                Arc::new(move |named| Ok(named.map(|_| inbox.clone() as Arc<dyn Inbox>)));
            let (on, say) = (self.tasks.clone(), self.say());
            self.tasks
                .spawn(move |_| follows::keep(heard, read, bind, on, say));
        }
        self.follows.clone()
    }

    async fn stop(&self) {
        stopped(&self.tasks).await;
    }
}

/// Stops the scope `scope` of one socket, and returns once the socket has
/// ended. A socket waits at most [`TRY_FOR`] for the cloud's close, so the
/// stop's bound is past that, and a test reads for itself how long it took.
async fn end_socket(scope: &Tasks) {
    scope.stop(TRY_FOR * 2).await.expect("the socket's end");
}

/// What the stand-in cloud read, each at the time of tokio's clock.
#[derive(Clone, Debug)]
enum Seen {
    /// An upgrade, by its connection, path and headers, each name in
    /// lowercase.
    Upgrade {
        at: Instant,
        path: String,
        headers: BTreeMap<String, String>,
    },
    Text {
        at: Instant,
        connection: usize,
        text: String,
    },
    Ping {
        at: Instant,
    },
    /// The host's answer to a ping of the stand-in's.
    Pong,
    Close {
        code: Option<u16>,
    },
    /// The connection ended.
    Ended {
        connection: usize,
    },
    /// A TCP connection taken and never answered.
    Taken {
        at: Instant,
    },
}

/// How the stand-in answers each upgrade from now on.
#[derive(Clone, Copy, Debug)]
enum Answering {
    /// It takes the upgrade.
    Takes,
    /// It answers with the status and the body.
    Refuses(u16, &'static str),
    /// It takes the TCP connection and never answers.
    Never,
}

/// What the stand-in does on its newest connection.
#[derive(Clone, Debug)]
enum Act {
    /// Sends the frame on it.
    Send(Message),
    /// Closes it with the code and the words.
    Close(u16, &'static str),
    /// Drops it with no close.
    Drop,
    /// Stops reading it, so it answers no ping.
    Fall,
}

/// How the stand-in takes one upgrade: it records its path and headers,
/// and answers as `answering` says.
struct Upgrading {
    cloud: StandIn,
    answering: Answering,
}

impl Callback for Upgrading {
    fn on_request(self, request: &Request, response: Response) -> Result<Response, ErrorResponse> {
        let headers = request
            .headers()
            .iter()
            .map(|(name, value)| {
                (
                    name.as_str().to_lowercase(),
                    value.to_str().unwrap_or_default().to_string(),
                )
            })
            .collect();
        self.cloud.record(Seen::Upgrade {
            at: Instant::now(),
            path: request.uri().path().to_string(),
            headers,
        });
        match self.answering {
            Answering::Refuses(status, body) => {
                let mut refused = ErrorResponse::new(Some(body.to_string()));
                *refused.status_mut() = StatusCode::from_u16(status).expect("a status");
                Err(refused)
            }
            _ => Ok(response),
        }
    }
}

/// A stand-in cloud on `127.0.0.1`, tokio-tungstenite's server side: it
/// records each upgrade's path and headers and each frame it reads,
/// answers each upgrade as a test asks, sends the frames a test gives it,
/// text or binary, on each connection when it opens and later, and closes
/// as a test asks. Each connection it takes sends with no delay, as flume
/// host's own end does: with Nagle's algorithm on, Linux holds a frame
/// sent after one the host has not answered until the host's delayed
/// acknowledgement, some 40 milliseconds of the system's clock, while
/// tokio's paused clock runs a test's whole wait out.
#[derive(Clone)]
struct StandIn {
    port: u16,
    seen: Arc<Mutex<Vec<Seen>>>,
    answering: Arc<Mutex<Answering>>,
    greeting: Arc<Mutex<Vec<Message>>>,
    connections: Arc<Mutex<Vec<mpsc::UnboundedSender<Act>>>>,
}

impl StandIn {
    async fn start() -> StandIn {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
        let port = listener.local_addr().expect("its address").port();
        let cloud = StandIn {
            port,
            seen: Arc::default(),
            answering: Arc::new(Mutex::new(Answering::Takes)),
            greeting: Arc::default(),
            connections: Arc::default(),
        };
        let serving = cloud.clone();
        tokio::spawn(async move {
            let mut unanswered = vec![];
            while let Ok((stream, _)) = listener.accept().await {
                stream
                    .set_nodelay(true)
                    .expect("a connection with no delay");
                let answering = *serving.answering.lock().unwrap();
                if let Answering::Never = answering {
                    serving.record(Seen::Taken { at: Instant::now() });
                    unanswered.push(stream);
                    continue;
                }
                tokio::spawn(serving.clone().connection(stream, answering));
            }
        });
        cloud
    }

    fn origin(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    fn record(&self, seen: Seen) {
        self.seen.lock().unwrap().push(seen);
    }

    async fn connection(self, stream: TcpStream, answering: Answering) {
        let (act, mut acts) = mpsc::unbounded_channel();
        let connection = {
            let mut connections = self.connections.lock().unwrap();
            connections.push(act);
            connections.len() - 1
        };
        let answer = Upgrading {
            cloud: self.clone(),
            answering,
        };
        let Ok(mut socket) = tokio_tungstenite::accept_hdr_async(stream, answer).await else {
            return;
        };
        let greeting = self.greeting.lock().unwrap().clone();
        for frame in greeting {
            let _ = futures::SinkExt::send(&mut socket, frame).await;
        }
        let mut reading = true;
        loop {
            tokio::select! {
                acted = acts.recv() => match acted {
                    Some(Act::Send(frame)) => {
                        let _ = futures::SinkExt::send(&mut socket, frame).await;
                    }
                    Some(Act::Close(code, words)) => {
                        let _ = socket
                            .close(Some(CloseFrame { code: code.into(), reason: words.into() }))
                            .await;
                    }
                    Some(Act::Drop) | None => return,
                    Some(Act::Fall) => reading = false,
                },
                read = socket.next(), if reading => {
                    let at = Instant::now();
                    match read {
                        Some(Ok(Message::Text(text))) => self.record(Seen::Text { at, connection, text: text.to_string() }),
                        Some(Ok(Message::Ping(_))) => self.record(Seen::Ping { at }),
                        Some(Ok(Message::Pong(_))) => self.record(Seen::Pong),
                        Some(Ok(Message::Close(frame))) => self.record(Seen::Close {
                            code: frame.map(|frame| u16::from(frame.code)),
                        }),
                        Some(Ok(_)) => {}
                        None | Some(Err(_)) => {
                            self.record(Seen::Ended { connection });
                            return;
                        }
                    }
                }
            }
        }
    }

    /// Answers each upgrade from now on as `answering` says.
    fn answer(&self, answering: Answering) {
        *self.answering.lock().unwrap() = answering;
    }

    /// Sends `frames` on each connection from now on, when it opens.
    fn greet(&self, frames: Vec<Message>) {
        *self.greeting.lock().unwrap() = frames;
    }

    /// Does `act` on the newest connection.
    fn act(&self, act: Act) {
        let connections = self.connections.lock().unwrap();
        connections
            .last()
            .expect("a connection")
            .send(act)
            .expect("the connection stands");
    }

    fn seen(&self) -> Vec<Seen> {
        self.seen.lock().unwrap().clone()
    }

    /// Each upgrade, with its time, path and headers.
    fn upgrades(&self) -> Vec<(Instant, String, BTreeMap<String, String>)> {
        self.seen()
            .into_iter()
            .filter_map(|seen| match seen {
                Seen::Upgrade { at, path, headers } => Some((at, path, headers)),
                _ => None,
            })
            .collect()
    }

    /// Each text frame, with its connection and time.
    fn texts(&self) -> Vec<(usize, Instant, String)> {
        self.seen()
            .into_iter()
            .filter_map(|seen| match seen {
                Seen::Text {
                    at,
                    connection,
                    text,
                } => Some((connection, at, text)),
                _ => None,
            })
            .collect()
    }

    /// The time of each ping.
    fn pings(&self) -> Vec<Instant> {
        self.seen()
            .into_iter()
            .filter_map(|seen| match seen {
                Seen::Ping { at } => Some(at),
                _ => None,
            })
            .collect()
    }

    /// How many pings of the stand-in's the host answered.
    fn pongs(&self) -> usize {
        self.seen()
            .iter()
            .filter(|seen| matches!(seen, Seen::Pong))
            .count()
    }

    /// The code of each close the stand-in read.
    fn closes(&self) -> Vec<Option<u16>> {
        self.seen()
            .into_iter()
            .filter_map(|seen| match seen {
                Seen::Close { code } => Some(code),
                _ => None,
            })
            .collect()
    }

    /// The time of each TCP connection taken and never answered.
    fn taken(&self) -> Vec<Instant> {
        self.seen()
            .into_iter()
            .filter_map(|seen| match seen {
                Seen::Taken { at } => Some(at),
                _ => None,
            })
            .collect()
    }

    /// The text frames of the connection `connection`.
    fn texts_of(&self, connection: usize) -> Vec<String> {
        self.texts()
            .into_iter()
            .filter(|(of, _, _)| *of == connection)
            .map(|(_, _, text)| text)
            .collect()
    }

    /// How many connections took an upgrade.
    fn connections(&self) -> usize {
        self.connections.lock().unwrap().len()
    }

    /// Whether the connection `connection` ended.
    fn ended(&self, connection: usize) -> bool {
        self.seen()
            .iter()
            .any(|seen| matches!(seen, Seen::Ended { connection: ended } if *ended == connection))
    }
}

/// Waits on tokio's clock until `check` gives a value, failing the test
/// after `limit`, naming `what`.
async fn until<T>(what: &str, limit: Duration, mut check: impl FnMut() -> Option<T>) -> T {
    let end = Instant::now() + limit;
    loop {
        if let Some(value) = check() {
            return value;
        }
        assert!(Instant::now() < end, "{what} within {limit:?}");
        sleep(Duration::from_millis(10)).await;
    }
}

/// How long [`until_held`] waits on the system's clock: a ceiling that
/// ends a wait that hangs and asserts no speed
/// (a-gate-test-asserts-no-real-time-bound).
const HELD_FOR: Duration = Duration::from_secs(60);

/// Waits until `check` gives a value with tokio's clock held still, failing
/// the test after [`HELD_FOR`] of the system's clock, naming `what`: for
/// frames that go with no timer of the host's or the stand-in's, only over
/// the loopback. [`until`] lets the paused clock move whenever every task
/// waits, and tokio looks at the sockets only for a moment before it moves
/// it, so a host under load can run a whole wait out while a frame is
/// still on its way. A task on the blocking pool holds the paused clock
/// still (weir-residents-kit-makes-a-unit-test-the-easy-test), so the
/// frames take what time they take, and no timer moves.
async fn until_held<T>(what: &str, mut check: impl FnMut() -> Option<T>) -> T {
    let end = std::time::Instant::now() + HELD_FOR;
    loop {
        if let Some(value) = check() {
            return value;
        }
        assert!(
            std::time::Instant::now() < end,
            "{what} within {HELD_FOR:?} of the system's clock"
        );
        tokio::task::spawn_blocking(|| std::thread::sleep(Duration::from_millis(1)))
            .await
            .expect("a step of the system's clock");
    }
}

/// `bytes` in base64url with no padding, as a statement's fields are.
fn base64url(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut text = String::new();
    for chunk in bytes.chunks(3) {
        let word = chunk.iter().enumerate().fold(0u32, |word, (at, byte)| {
            word | u32::from(*byte) << (16 - 8 * at)
        });
        for at in 0..=chunk.len() {
            text.push(char::from(LETTERS[(word >> (18 - 6 * at) & 63) as usize]));
        }
    }
    text
}

/// A capacity of one stream, `default`, running `running` of a bound of 4.
fn running(running: u32) -> HostCapacity {
    HostCapacity {
        running,
        bound: Some(4),
        room: Some(4 - running),
        streams: vec![StreamCapacity {
            name: DEFAULT_STREAM.into(),
            priority: 0,
            running,
            bound: Some(4),
            room: Some(4 - running),
            waiting: vec![],
        }],
    }
}

/// The channel of a capacity read once.
fn read_once(capacity: HostCapacity) -> (Capacities, watch::Receiver<Option<socket::Sent>>) {
    let mut capacities = Capacities::new();
    capacities.read(capacity);
    let follow = capacities.follow();
    (capacities, follow)
}

/// The socket opens as a WebSocket upgrade at `/host/v1/connect` of the
/// cloud's origin with no subprotocol, its `Authorization` the statement
/// weir's attachment crate gives for a connect, under the account's key,
/// with a fresh nonce at each open
/// (a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach,
/// every-connection-of-a-host-dials-out).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn the_socket_opens_as_a_hosts_signed_upgrade() {
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("upgrade");
    let path = host.attach("acct-1", &cloud.origin());
    let (_capacities, follow) = read_once(running(1));
    let _held = host.hold("acct-1", follow);
    let (_, route, headers) = until("the first upgrade", Duration::from_secs(5), || {
        cloud.upgrades().first().cloned()
    })
    .await;
    assert_eq!(route, "/host/v1/connect");
    assert!(
        !headers.contains_key("sec-websocket-protocol"),
        "a subprotocol: {headers:?}"
    );
    let statement = |headers: &BTreeMap<String, String>| -> Vec<String> {
        let authorization = headers.get("authorization").expect("an Authorization");
        let (scheme, fields) = authorization.split_once(' ').expect("a scheme");
        assert_eq!(scheme, AUTH_SCHEME, "{authorization}");
        fields.split('.').map(str::to_string).collect()
    };
    let first = statement(&headers);
    assert_eq!(
        first.len(),
        4,
        "<key>.<time>.<nonce>.<signature>: {first:?}"
    );
    assert_eq!(
        first[0],
        base64url(&host.keys.of(&path).public()),
        "the key"
    );
    assert!(first[1].parse::<i64>().is_ok(), "the time {}", first[1]);
    until("the first capacity", Duration::from_secs(5), || {
        cloud.texts().first().cloned()
    })
    .await;
    cloud.act(Act::Drop);
    let (_, route, headers) = until("the next upgrade", Duration::from_secs(5), || {
        cloud.upgrades().get(1).cloned()
    })
    .await;
    assert_eq!(route, "/host/v1/connect");
    let next = statement(&headers);
    assert_eq!(next[0], first[0], "the same key");
    assert_ne!(next[2], first[2], "a fresh nonce");
    host.stop().await;
}

/// A frame's id and its args.
fn read_frame(text: &str) -> (String, Value) {
    assert_eq!(frame_fails(text), Vec::<String>::new(), "{text}");
    let value: Value = serde_json::from_str(text).expect("a frame");
    (
        value["id"].as_str().expect("an id").to_string(),
        value["args"].clone(),
    )
}

/// Whether `line` starts with its time, RFC 3339 in UTC to the second,
/// then `flume host:`.
fn starts_with_its_time(line: &str) -> bool {
    line.get(..20)
        .is_some_and(|at| at.ends_with('Z') && chrono::DateTime::parse_from_rfc3339(at).is_ok())
        && line[20..].starts_with(" flume host: ")
}

/// Each open stops at the family's limit: an open whose upgrade the cloud
/// never answers fails 30 seconds after it began, and a later open is
/// tried (no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit,
/// weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn an_open_stops_at_the_familys_limit() {
    let cloud = StandIn::start().await;
    cloud.answer(Answering::Never);
    let host = ScratchHost::new("limit");
    let path = host.attach("acct-1", &cloud.origin());
    let (_capacities, follow) = read_once(running(1));
    let _held = host.hold("acct-1", follow);
    until("two opens", Duration::from_secs(40), || {
        (cloud.taken().len() >= 2).then_some(())
    })
    .await;
    // Each open begins with the host's read of its key, and the limit and
    // the pause between are the host's own timers, so no frame on its way
    // stands between the two reads, and a host under load moves neither.
    let opens = host.keys.reads_of(&path);
    let between = opens[1] - opens[0];
    assert!(
        between >= Duration::from_secs(30) + step(0)
            && between < Duration::from_secs(30) + step(0) * 2,
        "the next open came {between:?} after the first"
    );
    let said = host.said_of("acct-1");
    assert!(
        said.len() == 1 && said[0].contains("did not open within 30 seconds"),
        "{said:?}"
    );
    host.stop().await;
}

/// Each connection's first frame is the capacity the channel holds, a
/// text frame of `{id, name, args}` alone whose args pass version 1's
/// schema, and each change of the channel goes again
/// (flume-hosts-socket-is-a-hosts-call-with-a-pinned-schema).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn the_capacity_goes_first_in_a_frame_of_version_one() {
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("first");
    host.attach("acct-1", &cloud.origin());
    let (mut capacities, follow) = read_once(running(1));
    let _held = host.hold("acct-1", follow);
    let first = until("the first frame", Duration::from_secs(5), || {
        cloud.texts_of(0).first().cloned()
    })
    .await;
    let (id, args) = read_frame(&first);
    let carried = serde_json::to_value(socket::carried(&running(1)).capacity).unwrap();
    assert_eq!(args, carried, "the host's capacity");
    capacities.read(running(2));
    let texts = until("the changed capacity", Duration::from_secs(5), || {
        let texts = cloud.texts_of(0);
        (texts.len() >= 2).then_some(texts)
    })
    .await;
    let (next, args) = read_frame(&texts[1]);
    assert_ne!(next, id, "a new id");
    assert_eq!(args["running"], 2);
    host.stop().await;
}

/// A reading that differs from the one before goes once under a new id; a
/// reading equal to it sends nothing; a capacity that returns to an earlier
/// one goes under an id of its own; and on a cloud that sends no
/// `v4.Spoken`, a stage of the account that comes to wait for room on a
/// full host sends nothing, since version 1 carries no waiting stage
/// (flume-host-holds-a-socket-for-each-attached-account-and-sends-each-change-of-its-capacity-once,
/// each-tool-offers-only-schema-versions-the-cloud-speaks).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn the_capacity_goes_again_once_on_each_change() {
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("change");
    host.attach_with(
        "acct-1",
        &cloud.origin(),
        &[("atlas", Some("atlas"))],
        toml::Table::new(),
    );
    let (mut capacities, follow) = read_once(running(1));
    let _held = host.hold("acct-1", follow);
    until("the first frame", Duration::from_secs(5), || {
        cloud.texts_of(0).first().cloned()
    })
    .await;
    // An agent starts.
    assert!(capacities.read(running(2)).is_some(), "a change goes");
    let texts = until("one more capacity", Duration::from_secs(5), || {
        let texts = cloud.texts_of(0);
        (texts.len() >= 2).then_some(texts)
    })
    .await;
    let (first, before) = read_frame(&texts[0]);
    let (second, after) = read_frame(&texts[1]);
    assert_ne!(first, second, "an id not read before");
    assert_eq!(after["running"], before["running"].as_i64().unwrap() + 1);
    assert_eq!(after["room"], before["room"].as_i64().unwrap() - 1);
    // A settle that changes nothing.
    assert!(capacities.read(running(2)).is_none(), "no change goes");
    pass(Duration::from_secs(5)).await;
    assert_eq!(cloud.texts_of(0).len(), 2, "a frame for no change");
    // The agent ends: the capacity is again the one first sent.
    assert!(capacities.read(running(1)).is_some(), "a change goes");
    let texts = until("a third capacity", Duration::from_secs(5), || {
        let texts = cloud.texts_of(0);
        (texts.len() >= 3).then_some(texts)
    })
    .await;
    let (third, again) = read_frame(&texts[2]);
    assert_eq!(again, before, "the capacity first sent");
    let ids: std::collections::BTreeSet<&String> = [&first, &second, &third].into();
    assert_eq!(ids.len(), 3, "each under an id of its own");
    pass(Duration::from_secs(5)).await;
    assert_eq!(cloud.texts_of(0).len(), 3, "three frames");

    // A stage comes to wait on a cloud of version 1: the host is full, and
    // a stage of the account comes to wait for room.
    assert!(capacities.read(running(4)).is_some(), "a change goes");
    until("the full host's capacity", Duration::from_secs(5), || {
        (cloud.texts_of(0).len() >= 4).then_some(())
    })
    .await;
    let mut waits = running(4);
    waits.streams[0].waiting = vec![waiting_stage(
        1,
        "atlas",
        RoomWanted::Host { bound: Some(4) },
    )];
    assert_eq!(
        capacities.read(waits),
        Some(vec![]),
        "the reading goes, and says nothing"
    );
    pass(Duration::from_secs(5)).await;
    assert_eq!(
        names_of(&cloud.texts_of(0)),
        ["v1.Capacity"; 4],
        "no frame for a stage that comes to wait"
    );
    host.stop().await;
}

/// After a reconnect the whole capacity goes again: the same capacity under
/// the same id where nothing changed, and the newer one under its own id
/// where it did, with no frame of the earlier one
/// (sockets-hibernate-and-heartbeats-auto-respond).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn after_a_reconnect_the_whole_capacity_goes_again() {
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("reconnect");
    host.attach("acct-1", &cloud.origin());
    let (mut capacities, follow) = read_once(running(1));
    let _held = host.hold("acct-1", follow);
    let first = until("the first frame", Duration::from_secs(5), || {
        cloud.texts_of(0).first().cloned()
    })
    .await;
    cloud.act(Act::Drop);
    let again = until(
        "the frame of the next socket",
        Duration::from_secs(5),
        || cloud.texts_of(1).first().cloned(),
    )
    .await;
    assert_eq!(again, first, "the same capacity under the same id");
    cloud.act(Act::Drop);
    until("the drop said", Duration::from_secs(5), || {
        (host.said_of("acct-1").len() >= 3).then_some(())
    })
    .await;
    // An agent starts while the socket is closed.
    capacities.read(running(2));
    until(
        "the frame of the third socket",
        Duration::from_secs(5),
        || cloud.texts_of(2).first().cloned(),
    )
    .await;
    pass(Duration::from_secs(1)).await;
    let texts = cloud.texts_of(2);
    let (id, args) = read_frame(&texts[0]);
    assert_ne!(id, read_frame(&first).0, "a new id");
    assert_eq!(args["running"], 2, "the changed capacity");
    assert!(
        texts.iter().all(|text| read_frame(text).1["running"] == 2),
        "a frame of the earlier capacity: {texts:?}"
    );
    host.stop().await;
}

/// An idle socket sends a WebSocket ping every 30 seconds and no text
/// frame of its own, and stays open
/// (flume-host-keeps-its-socket-alive-with-websocket-pings).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn pings_keep_the_socket_alive() {
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("pings");
    host.attach("acct-1", &cloud.origin());
    let (_capacities, follow) = read_once(running(1));
    let (_, held) = host.hold("acct-1", follow);
    let (opened, _, _) = until("the upgrade", Duration::from_secs(5), || {
        cloud.upgrades().first().cloned()
    })
    .await;
    pass_until(opened + Duration::from_secs(95)).await;
    assert_eq!(
        cloud.pings().len(),
        3,
        "the pings in 95 seconds: {:?}",
        cloud
            .pings()
            .iter()
            .map(|at| *at - opened)
            .collect::<Vec<_>>()
    );
    assert_eq!(
        cloud.texts().len(),
        1,
        "the capacity first, and no text since"
    );
    assert!(!cloud.ended(0) && !held.is_finished(), "the socket closed");
    assert_eq!(host.said(), Vec::<String>::new(), "lines of an idle socket");
    host.stop().await;
}

/// Lets tokio's clock pass until `at`, in steps of 10 milliseconds: the
/// paused clock moves to the next timer whenever every task waits, even
/// where a frame on a socket has just woken one, so a test that slept in
/// one step could move it past a frame still on its way.
async fn pass_until(at: Instant) {
    while Instant::now() < at {
        sleep(Duration::from_millis(10)).await;
    }
}

/// Lets tokio's clock pass `span`, in steps of 10 milliseconds.
async fn pass(span: Duration) {
    pass_until(Instant::now() + span).await;
}

/// A cloud that falls silent, reading nothing and answering no ping, has
/// its socket dropped within 60 seconds of its last answer, and the socket
/// is opened again, said in one line when it drops and one when it opens
/// again (flume-host-keeps-its-socket-alive-with-websocket-pings,
/// a-tool-says-one-line-when-the-cloud-goes-and-one-when-it-returns).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn a_silent_cloud_drops_the_socket() {
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("silent");
    let path = host.attach("acct-1", &cloud.origin());
    let (_capacities, follow) = read_once(running(1));
    let _held = host.hold("acct-1", follow);
    let answered = until("the first ping", Duration::from_secs(35), || {
        cloud.pings().first().copied()
    })
    .await;
    cloud.act(Act::Fall);
    let reopened = until("the next open", Duration::from_secs(70), || {
        host.keys.reads_of(&path).get(1).copied()
    })
    .await;
    // Dropped at most 60 seconds after its last answer, then a pause of
    // less than 2 seconds before the next open. The stand-in reads the
    // ping no sooner than the host sent it, so a late read only shortens
    // this.
    assert!(
        reopened - answered < Duration::from_secs(62),
        "opened again {:?} after the last answer",
        reopened - answered
    );
    until("the next socket", Duration::from_secs(5), || {
        (cloud.connections() >= 2).then_some(())
    })
    .await;
    // The line of the return is said once the upgrade is answered, which
    // the read of the key comes before.
    let said = until("the line of the return", Duration::from_secs(5), || {
        let said = host.said_of("acct-1");
        (said.len() >= 2).then_some(said)
    })
    .await;
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(
        said[0].contains("dropped: the cloud gave no frame within 30 seconds of a ping"),
        "{said:?}"
    );
    assert!(said[1].contains("opened again"), "{said:?}");
    host.stop().await;
}

/// The steps of the backoff, in seconds, from the first.
const STEPS: [u64; 6] = [1, 2, 4, 8, 16, 30];

/// The step of the backoff at `at`.
fn step(at: usize) -> Duration {
    Duration::from_secs(STEPS[at.min(STEPS.len() - 1)])
}

/// An open that does not reach the cloud is tried again after a pause of
/// at least its step, the steps 1, 2, 4, 8, 16 and then 30 seconds, and
/// 10 minutes hold more opens than steps with no longest one allow; and
/// the steps begin again once a socket stayed open for 30 seconds
/// (an-unreachable-control-plane-is-tried-again-on-a-bounded-backoff).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn an_unreachable_cloud_is_tried_again_on_a_bounded_backoff() {
    let nothing = TcpListener::bind("127.0.0.1:0").await.expect("a port");
    let port = nothing.local_addr().expect("its address").port();
    drop(nothing);
    let host = ScratchHost::new("unreachable");
    let path = host.attach("acct-1", &format!("http://127.0.0.1:{port}"));
    let (_capacities, follow) = read_once(running(1));
    let _held = host.hold("acct-1", follow);
    // Steps that kept doubling, with no longest one, allow at most 10 opens
    // in 10 minutes, so an 11th shows the longest step.
    let opens = until("11 opens", Duration::from_secs(600), || {
        let opens = host.keys.reads_of(&path);
        (opens.len() >= 11).then_some(opens)
    })
    .await;
    // Each pause is read from below alone: a host under load learns late
    // that a connection was refused, which lengthens a pause and never
    // shortens it (a-gate-test-asserts-no-real-time-bound).
    for (at, pair) in opens.windows(2).enumerate() {
        let between = pair[1] - pair[0];
        assert!(
            between >= step(at),
            "the open {} came {between:?} after the one before, sooner than its step {:?}",
            at + 1,
            step(at)
        );
    }
    let said = host.said_of("acct-1");
    assert_eq!(said.len(), 1, "{said:?}");
    host.stop().await;

    // Three refusals that are tried again step the backoff up; a socket
    // that stays open for 30 seconds begins it again at its first step.
    let cloud = StandIn::start().await;
    cloud.answer(Answering::Refuses(503, "{}"));
    let host = ScratchHost::new("begins-again");
    let path = host.attach("acct-1", &cloud.origin());
    let (_capacities, follow) = read_once(running(1));
    let _held = host.hold("acct-1", follow);
    until("three refusals", Duration::from_secs(20), || {
        (cloud.upgrades().len() >= 3).then_some(())
    })
    .await;
    cloud.answer(Answering::Takes);
    // The host sends the socket's first frame after it opened, so the
    // stand-in reads it no sooner than the host began to count how long
    // the socket stays open.
    let (_, opened, _) = until("the socket's first frame", Duration::from_secs(20), || {
        cloud.texts().first().cloned()
    })
    .await;
    pass_until(opened + Duration::from_secs(31)).await;
    cloud.act(Act::Drop);
    // The host says the drop just before its pause, and the next open
    // begins with its read of the key just after it, so the pause alone
    // stands between the two, with no frame on its way.
    until("the drop said", Duration::from_secs(5), || {
        (host.said_of("acct-1").len() >= 3).then_some(())
    })
    .await;
    let dropped = Instant::now();
    let next = until("the next open", Duration::from_secs(5), || {
        host.keys.reads_of(&path).get(4).copied()
    })
    .await;
    assert!(
        next - dropped < step(0) * 2,
        "opened again {:?} after the drop",
        next - dropped
    );
    host.stop().await;
}

/// A statement refused, a statement weir cannot give and a frame refused
/// each stop the account's socket, in one line naming the account and why,
/// and no other open of it is tried, while each other account's socket
/// stays open.
/// (flume-host-holds-a-socket-for-each-attached-account-and-sends-each-change-of-its-capacity-once)
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn a_refusal_stops_the_accounts_socket() {
    let refusing = StandIn::start().await;
    refusing.answer(Answering::Refuses(401, r#"{"refused":"statement"}"#));
    let unsigned = StandIn::start().await;
    let closing = StandIn::start().await;
    let open = StandIn::start().await;
    let host = ScratchHost::new("refusal");
    host.attach("acct-statement", &refusing.origin());
    let other = HostKey::make().expect("a key");
    host.write("acct-key", &unsigned.origin(), &other.id());
    host.attach("acct-frame", &closing.origin());
    host.attach("acct-open", &open.origin());
    let (_capacities, follow) = read_once(running(1));
    let held: Vec<(&str, JoinHandle<Ended>)> =
        ["acct-statement", "acct-key", "acct-frame", "acct-open"]
            .into_iter()
            .map(|account| (account, host.hold(account, follow.clone()).1))
            .collect();
    until("the frame refused's socket", Duration::from_secs(5), || {
        closing.texts().first().cloned()
    })
    .await;
    closing.act(Act::Close(1008, "the frame is refused"));
    pass(Duration::from_secs(600)).await;
    let statement = host.said_of("acct-statement");
    assert!(
        statement.len() == 1 && statement[0].contains("401 (statement)"),
        "{statement:?}"
    );
    assert_eq!(refusing.upgrades().len(), 1, "opens of the refused account");
    let key = host.said_of("acct-key");
    assert!(
        key.len() == 1 && key[0].contains("weir gave no statement"),
        "{key:?}"
    );
    assert_eq!(
        unsigned.upgrades().len(),
        0,
        "a connection with no statement"
    );
    let frame = host.said_of("acct-frame");
    assert!(frame.len() == 1 && frame[0].contains("1008"), "{frame:?}");
    assert_eq!(closing.upgrades().len(), 1, "opens after a frame refused");
    assert!(host.said_of("acct-open").is_empty());
    assert!(
        !open.ended(0) && open.upgrades().len() == 1,
        "the other account's socket"
    );
    for (account, held) in held {
        match account {
            "acct-open" => assert!(!held.is_finished(), "{account}'s socket ended"),
            _ => assert!(
                matches!(held.await.expect("its task"), Ended::Refused(_)),
                "{account}'s socket"
            ),
        }
    }
    host.stop().await;
}

/// A close with `1000`, as when a newer connection of the host replaced
/// this one, stops the account's socket in one line saying so, and no
/// other open of it is tried, so two machines that share a key do not take
/// the socket from each other in a loop.
/// (flume-host-holds-a-socket-for-each-attached-account-and-sends-each-change-of-its-capacity-once)
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn a_replaced_socket_is_not_opened_again() {
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("replaced");
    host.attach("acct-1", &cloud.origin());
    let (_capacities, follow) = read_once(running(1));
    let (_, held) = host.hold("acct-1", follow);
    until("the socket", Duration::from_secs(5), || {
        cloud.texts().first().cloned()
    })
    .await;
    cloud.act(Act::Close(
        1000,
        "a newer connection of this host replaced this one",
    ));
    pass(Duration::from_secs(600)).await;
    let said = host.said_of("acct-1");
    assert!(
        said.len() == 1 && said[0].contains("a newer connection of the host replaced"),
        "{said:?}"
    );
    assert_eq!(
        cloud.upgrades().len(),
        1,
        "opens after the socket was replaced"
    );
    assert!(matches!(held.await.expect("its task"), Ended::Refused(_)));
    host.stop().await;
}

/// Every failure but a refusal is tried again after the backoff's pause:
/// an upgrade answered 503, and a close with `1011`
/// (an-unreachable-control-plane-is-tried-again-on-a-bounded-backoff).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn a_failure_of_the_cloud_is_tried_again() {
    let cloud = StandIn::start().await;
    cloud.answer(Answering::Refuses(503, r#"{"refused":"unavailable"}"#));
    let host = ScratchHost::new("tried-again");
    host.attach("acct-1", &cloud.origin());
    let (_capacities, follow) = read_once(running(1));
    let _held = host.hold("acct-1", follow);
    let upgrades = until("an upgrade tried again", Duration::from_secs(5), || {
        let upgrades = cloud.upgrades();
        (upgrades.len() >= 2).then_some(upgrades)
    })
    .await;
    // The stand-in reads the first upgrade before it answers 503, and the
    // second after the host's pause, so a host under load only lengthens
    // the time between (a-gate-test-asserts-no-real-time-bound).
    let between = upgrades[1].0 - upgrades[0].0;
    assert!(
        between >= step(0),
        "tried again {between:?} after a 503, sooner than the first step {:?}",
        step(0)
    );
    cloud.answer(Answering::Takes);
    until("the socket", Duration::from_secs(10), || {
        cloud.texts().first().cloned()
    })
    .await;
    let taken = cloud.upgrades().len();
    cloud.act(Act::Close(1011, "the cloud failed"));
    until(
        "an open after a close with 1011",
        Duration::from_secs(10),
        || (cloud.upgrades().len() > taken).then_some(()),
    )
    .await;
    host.stop().await;
}

/// One line when the socket drops and one when it opens again, none for
/// each try between, each starting with its time, RFC 3339 in UTC to the
/// second, then `flume host:`
/// (a-tool-says-one-line-when-the-cloud-goes-and-one-when-it-returns,
/// each-line-of-flume-host-about-the-cloud-starts-with-its-utc-time).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn one_line_when_the_cloud_goes_and_one_when_it_returns() {
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("lines");
    host.attach("acct-1", &cloud.origin());
    let (_capacities, follow) = read_once(running(1));
    let _held = host.hold("acct-1", follow);
    until("the socket", Duration::from_secs(5), || {
        cloud.texts().first().cloned()
    })
    .await;
    cloud.answer(Answering::Refuses(503, "{}"));
    cloud.act(Act::Drop);
    until("five failed opens", Duration::from_secs(60), || {
        (cloud.upgrades().len() >= 6).then_some(())
    })
    .await;
    cloud.answer(Answering::Takes);
    until("the sixth open", Duration::from_secs(60), || {
        (cloud.texts().len() >= 2).then_some(())
    })
    .await;
    assert_eq!(cloud.upgrades().len(), 7, "the opens");
    let said = host.said_of("acct-1");
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(said[0].contains("dropped"), "{said:?}");
    assert!(said[1].contains("opened again"), "{said:?}");
    assert!(
        said.iter().all(|line| starts_with_its_time(line)),
        "{said:?}"
    );
    host.stop().await;
}

/// A socket whose stop token is cancelled sends a close with `1001` and
/// ends, waiting no longer than the family's limit for the cloud's close
/// (no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn a_stopping_flume_host_closes_each_socket() {
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("stops");
    host.attach("acct-1", &cloud.origin());
    let (_capacities, follow) = read_once(running(1));
    let (scope, held) = host.hold("acct-1", follow);
    until("the socket", Duration::from_secs(5), || {
        cloud.texts().first().cloned()
    })
    .await;
    end_socket(&scope).await;
    assert!(matches!(held.await.expect("its task"), Ended::Stopped));
    until("the close", Duration::from_secs(5), || {
        cloud.closes().first().copied()
    })
    .await;
    assert_eq!(cloud.closes(), [Some(1001)], "the closes the cloud read");

    // A cloud that reads nothing more is waited on no longer than the
    // limit.
    let silent = StandIn::start().await;
    host.attach("acct-2", &silent.origin());
    let (_capacities, follow) = read_once(running(1));
    let (scope, held) = host.hold("acct-2", follow);
    until("the socket", Duration::from_secs(5), || {
        silent.texts().first().cloned()
    })
    .await;
    silent.act(Act::Fall);
    pass(Duration::from_millis(100)).await;
    let stopping = Instant::now();
    end_socket(&scope).await;
    assert!(matches!(held.await.expect("its task"), Ended::Stopped));
    assert!(
        stopping.elapsed() <= Duration::from_secs(30),
        "the stop waited {:?}",
        stopping.elapsed()
    );
    host.stop().await;
}

/// Cores over the fakes of `world`, each built afresh at each ask, as
/// flume host builds its cores.
fn cores(world: &Arc<World>) -> Build {
    let world = world.clone();
    Arc::new(move || Ok(world.engine()))
}

impl ScratchHost {
    /// Reads the capacity of cores over `world` and holds a socket for each
    /// account, as flume host does, until the host stops, a flume whose
    /// package names no version; and the sender that moves as a settle
    /// moves `changed`.
    fn carry(&self, world: &Arc<World>) -> (watch::Sender<u64>, JoinHandle<()>) {
        let (changed, carried, _) = self.carry_as(world, None);
        (changed, carried)
    }

    /// Reads the capacity of cores over `world` and holds a socket for each
    /// account, as flume host does, until the host stops, flume's own
    /// version `own`; the sender that moves as a settle moves `changed`,
    /// and the channel of the host's versions that every socket follows.
    fn carry_as(
        &self,
        world: &Arc<World>,
        own: Option<&str>,
    ) -> (
        watch::Sender<u64>,
        JoinHandle<()>,
        watch::Receiver<Option<socket::SentVersions>>,
    ) {
        let (changed, changes) = watch::channel(0u64);
        let versions = socket::HostVersions::of(own.map(str::to_string));
        let follow = versions.follow();
        let (build, accounts, repositories, follows, tasks, say) = (
            cores(world),
            self.accounts.clone(),
            self.repositories.clone(),
            self.keeper(),
            self.tasks.clone(),
            self.say(),
        );
        let carried = self.tasks.spawn(move |_| {
            socket::carry(
                build,
                versions,
                accounts,
                repositories,
                follows,
                relays_of_no_place(),
                changes,
                tasks,
                say,
            )
        });
        (changed, carried, follow)
    }
}

/// A settle as it moves `changed`.
fn settle(changed: &watch::Sender<u64>) {
    changed.send_modify(|moves| *moves = moves.wrapping_add(1));
}

/// Each account the host is attached to holds a socket of its own, signed
/// by its own account's key, and each carries the same capacity
/// (each-account-takes-its-work-from-the-control-plane-it-names,
/// hosts-are-registered-per-account-and-a-drive-is-served-by-any-host-of-its-stream).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn each_account_holds_a_socket_of_its_own() {
    let world = Arc::new(a_host_and_its_streams());
    let (one, two) = (StandIn::start().await, StandIn::start().await);
    let host = ScratchHost::new("two-accounts");
    let first = host.attach("acct-1", &one.origin());
    let second = host.attach("acct-2", &two.origin());
    let (_changed, _carried) = host.carry(&world);
    let read = |cloud: &StandIn| {
        let cloud = cloud.clone();
        until("a capacity", Duration::from_secs(5), move || {
            cloud.texts().first().map(|(_, _, text)| text.clone())
        })
    };
    let (by_one, by_two) = (read(&one).await, read(&two).await);
    assert_eq!(by_one, by_two, "the same capacity under the same id");
    let carried =
        serde_json::to_value(socket::carried(&world.engine().capacity()).capacity).unwrap();
    assert_eq!(read_frame(&by_one).1, carried, "the host's capacity");
    let key = |cloud: &StandIn| -> String {
        let (_, _, headers) = cloud.upgrades().remove(0);
        let authorization = headers["authorization"].clone();
        authorization
            .split_once(' ')
            .and_then(|(_, fields)| fields.split('.').next().map(str::to_string))
            .expect("a key")
    };
    assert_eq!(key(&one), base64url(&host.keys.of(&first).public()));
    assert_eq!(key(&two), base64url(&host.keys.of(&second).public()));
    assert_eq!((one.upgrades().len(), two.upgrades().len()), (1, 1));
    host.stop().await;
}

/// With no accounts folder, or no `host.toml` in it, no socket is held,
/// no connection is made and no key is read, through settles over a
/// minute (no-open-source-tool-needs-the-cloud).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn a_host_with_no_host_toml_opens_no_socket() {
    let world = Arc::new(a_host_and_its_streams());
    let host = ScratchHost::new("no-attachment");
    host.keys.refuses.store(true, Ordering::SeqCst);
    let (changed, carried) = host.carry(&world);
    for _ in 0..6 {
        pass(Duration::from_secs(10)).await;
        settle(&changed);
    }
    // An accounts folder that holds an account's folder with no host.toml.
    std::fs::create_dir_all(host.accounts.folder.join("acct-1")).expect("a folder");
    for _ in 0..6 {
        pass(Duration::from_secs(10)).await;
        settle(&changed);
    }
    pass(Duration::from_secs(1)).await;
    assert!(host.keys.reads.lock().unwrap().is_empty(), "a key read");
    assert_eq!(
        host.said(),
        Vec::<String>::new(),
        "lines with no attachment"
    );
    assert!(!carried.is_finished(), "the task ended");
    host.stop().await;
}

/// A `host.toml` written while flume host runs has its socket by the next
/// settle, and a file that goes stops its socket, which closes
/// (a-host-has-no-runner).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn an_attach_while_flume_host_runs_opens_its_socket() {
    let world = Arc::new(a_host_and_its_streams());
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("attach-while-running");
    let (changed, _carried) = host.carry(&world);
    pass(Duration::from_secs(5)).await;
    host.attach("acct-1", &cloud.origin());
    pass(Duration::from_secs(5)).await;
    assert!(cloud.upgrades().is_empty(), "a socket before the settle");
    settle(&changed);
    until(
        "a socket by the next settle",
        Duration::from_secs(5),
        || cloud.texts().first().cloned(),
    )
    .await;
    std::fs::remove_dir_all(host.accounts.folder.join("acct-1")).expect("the attachment gone");
    settle(&changed);
    until("the close", Duration::from_secs(5), || {
        cloud.closes().first().copied()
    })
    .await;
    assert_eq!(cloud.closes(), [Some(1001)]);
    pass(Duration::from_secs(60)).await;
    assert_eq!(cloud.upgrades().len(), 1, "opens once the file went");
    host.stop().await;
}

/// A socket a refusal stopped is opened again once its `host.toml` is written
/// again, by the next settle, and not before, whatever the settles.
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn a_written_host_toml_opens_a_stopped_socket_again() {
    let world = Arc::new(a_host_and_its_streams());
    let cloud = StandIn::start().await;
    cloud.answer(Answering::Refuses(401, r#"{"refused":"statement"}"#));
    let host = ScratchHost::new("written-again");
    let path = host.attach("acct-1", &cloud.origin());
    let (changed, _carried) = host.carry(&world);
    until("the refusal", Duration::from_secs(5), || {
        host.said_of("acct-1").first().cloned()
    })
    .await;
    for _ in 0..10 {
        pass(Duration::from_secs(30)).await;
        settle(&changed);
    }
    pass(Duration::from_secs(1)).await;
    assert_eq!(cloud.upgrades().len(), 1, "opens of a refused socket");
    cloud.answer(Answering::Takes);
    let key = host.keys.of(&path);
    host.write("acct-1", &cloud.origin(), &key.id());
    let later = std::time::SystemTime::now() + Duration::from_secs(60);
    std::fs::File::options()
        .write(true)
        .open(&path)
        .and_then(|file| file.set_modified(later))
        .expect("host.toml written again");
    settle(&changed);
    until("the socket opened again", Duration::from_secs(5), || {
        cloud.texts().first().cloned()
    })
    .await;
    assert_eq!(cloud.upgrades().len(), 2);
    host.stop().await;
}

/// flume host's own write of an account's `host.toml`, as it keeps the
/// drives of a `v2.Drives` or the registered repositories of a
/// `v3.DriveRepositories` that changes the file, starts no socket again: a
/// close with `1008` or with `1000` after it stops the account's socket,
/// and through settles over 10 minutes no other open of it is tried
/// (flume-host-keeps-each-attachments-drives-the-same-as-its-accounts,
/// flume-host-keeps-each-drives-registered-repositories-in-host-toml,
/// flume-host-holds-a-socket-for-each-attached-account-and-sends-each-change-of-its-capacity-once).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn flume_hosts_own_write_of_host_toml_opens_no_refused_socket_again() {
    let world = Arc::new(a_host_and_its_streams());
    let (framed, replaced, registering) = (
        StandIn::start().await,
        StandIn::start().await,
        StandIn::start().await,
    );
    let host = ScratchHost::new("own-write");
    let drives = [("drv-a", Some("atlas"))];
    // Each file's time a minute back, so flume host's write moves it
    // whatever the precision of the file system's times.
    let earlier = std::time::SystemTime::now() - Duration::from_secs(60);
    let set_back = |path: &Path| {
        std::fs::File::options()
            .write(true)
            .open(path)
            .and_then(|file| file.set_modified(earlier))
            .expect("host.toml's time");
    };
    let files: Vec<PathBuf> = [("acct-frame", &framed), ("acct-replaced", &replaced)]
        .into_iter()
        .map(|(account, cloud)| {
            let path = host.attach(account, &cloud.origin());
            set_back(&path);
            cloud.greet(vec![drives_frame(&drives)]);
            path
        })
        .collect();
    let registered = host.attach_with(
        "acct-registered",
        &registering.origin(),
        &drives,
        toml::Table::new(),
    );
    set_back(&registered);
    registering.greet(vec![registered_frame("drv-a", &["madswan/tools"])]);
    let (changed, _carried) = host.carry(&world);
    let at = |path: &Path| {
        std::fs::metadata(path)
            .and_then(|metadata| metadata.modified())
            .expect("its time")
    };
    for path in &files {
        until("the drives kept", Duration::from_secs(5), || {
            (drives_in(path) == owned(&drives)).then_some(())
        })
        .await;
        assert!(
            at(path) > earlier,
            "flume host's write of {}",
            path.display()
        );
    }
    let tools = registry(&[("drv-a", &["madswan/tools"])]);
    until("the repositories kept", Duration::from_secs(5), || {
        (registered_in(&registered) == tools).then_some(())
    })
    .await;
    assert!(
        at(&registered) > earlier,
        "flume host's write of {}",
        registered.display()
    );
    framed.act(Act::Close(1008, "the frame is refused"));
    replaced.act(Act::Close(
        1000,
        "a newer connection of this host replaced this one",
    ));
    registering.act(Act::Close(1008, "the frame is refused"));
    for _ in 0..20 {
        pass(Duration::from_secs(30)).await;
        settle(&changed);
    }
    pass(Duration::from_secs(1)).await;
    let frame = host.said_of("acct-frame");
    assert!(frame.len() == 1 && frame[0].contains("1008"), "{frame:?}");
    let replacing = host.said_of("acct-replaced");
    assert!(
        replacing.len() == 1 && replacing[0].contains("a newer connection of the host replaced"),
        "{replacing:?}"
    );
    let refused = host.said_of("acct-registered");
    assert!(
        refused.len() == 1 && refused[0].contains("1008"),
        "{refused:?}"
    );
    assert_eq!(
        (
            framed.upgrades().len(),
            replaced.upgrades().len(),
            registering.upgrades().len()
        ),
        (1, 1, 1),
        "opens after a refusal"
    );
    host.stop().await;
}

/// The task flume host's resident starts reads the host's capacity from
/// its cores at each move of `changed`: an agent's start, with `changed`
/// moved as a settle moves it, reaches the cloud as one more capacity
/// (residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop,
/// flume-host-holds-a-socket-for-each-attached-account-and-sends-each-change-of-its-capacity-once).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn the_resident_reads_the_capacity_at_each_change() {
    let world = Arc::new(a_host_and_its_streams());
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("resident");
    host.attach("acct-1", &cloud.origin());
    let (changed, _carried) = host.carry(&world);
    let first = until("the first capacity", Duration::from_secs(5), || {
        cloud.texts().first().map(|(_, _, text)| text.clone())
    })
    .await;
    let (_, before) = read_frame(&first);
    // An agent starts in `default`, and the settle moves `changed`.
    let launched_world = world.clone();
    tokio::task::spawn_blocking(move || fixes_in(&launched_world, DEFAULT_STREAM, &["four"]))
        .await
        .expect("the launch");
    settle(&changed);
    let texts = until("one more capacity", Duration::from_secs(5), || {
        let texts = cloud.texts();
        (texts.len() >= 2).then_some(texts)
    })
    .await;
    let (_, after) = read_frame(&texts[1].2);
    assert_eq!(after["running"], before["running"].as_i64().unwrap() + 1);
    assert_eq!(after["room"], 0, "the host's room");
    settle(&changed);
    pass(Duration::from_secs(5)).await;
    assert_eq!(
        cloud.texts().len(),
        2,
        "a capacity for a settle with no change"
    );
    host.stop().await;
}

/// Drives by their ids and names, as `host.toml` holds them, each with
/// no stores, as `v2.Drives` names none.
fn drives_named(drives: &[(&str, Option<&str>)]) -> Vec<Drive> {
    drives
        .iter()
        .map(|(id, name)| Drive {
            id: id.to_string(),
            name: name.map(str::to_string),
            stores: vec![],
        })
        .collect()
}

/// A text frame of the cloud's, `v2.Drives` naming `drives`, each by its
/// id and, where given, its name.
fn drives_frame(drives: &[(&str, Option<&str>)]) -> Message {
    let drives: Vec<Value> = drives
        .iter()
        .map(|(id, name)| match name {
            Some(name) => serde_json::json!({ "id": id, "name": name }),
            None => serde_json::json!({ "id": id }),
        })
        .collect();
    let frame = serde_json::json!({
        "id": uuid::Uuid::new_v4().to_string(),
        "name": "v2.Drives",
        "args": { "drives": drives },
    });
    Message::text(frame.to_string())
}

/// A text frame of the cloud's, `v8.Drives` naming `drives`, each by its
/// id and its name, with its stores.
fn stores_frame(drives: &[(&str, &str, &[&str])]) -> Message {
    let drives: Vec<Value> = drives
        .iter()
        .map(|(id, name, stores)| serde_json::json!({ "id": id, "name": name, "stores": stores }))
        .collect();
    let frame = serde_json::json!({
        "id": uuid::Uuid::new_v4().to_string(),
        "name": "v8.Drives",
        "args": { "drives": drives },
    });
    Message::text(frame.to_string())
}

/// The drives the `host.toml` at `path` names, by id and name.
fn drives_in(path: &Path) -> Vec<(String, Option<String>)> {
    read_attachment(path)
        .expect("host.toml read")
        .expect("host.toml")
        .drives
        .into_iter()
        .map(|drive| (drive.id, drive.name))
        .collect()
}

/// `drives` as [`drives_in`] gives them.
fn owned(drives: &[(&str, Option<&str>)]) -> Vec<(String, Option<String>)> {
    drives
        .iter()
        .map(|(id, name)| (id.to_string(), name.map(str::to_string)))
        .collect()
}

/// Each file under `root`, with its bytes and its modification time. The
/// host writes a file beside its place and renames it, so a file that is
/// gone between the listing and its reading is left out.
fn files_under(root: &Path) -> BTreeMap<PathBuf, (Vec<u8>, std::time::SystemTime)> {
    let mut found = BTreeMap::new();
    let mut todo = vec![root.to_path_buf()];
    while let Some(folder) = todo.pop() {
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                todo.push(path);
            } else {
                let read = std::fs::read(&path)
                    .and_then(|bytes| Ok((bytes, entry.metadata()?.modified()?)));
                match read {
                    Ok(file) => {
                        found.insert(path, file);
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                    Err(error) => panic!("{}: {error}", path.display()),
                }
            }
        }
    }
    found
}

impl ScratchHost {
    /// The lines said that leave a frame of the cloud's unread.
    fn unread(&self) -> Vec<String> {
        self.said()
            .into_iter()
            .filter(|line| line.contains("is left unread"))
            .collect()
    }

    /// Waits until the host has read every frame the stand-in sent before
    /// this, with tokio's clock held still ([`until_held`]): the stand-in
    /// sends a binary frame on its newest connection, and the host says
    /// the line that leaves it unread, which comes after each frame before
    /// it.
    async fn read_all(&self, cloud: &StandIn) {
        let before = self.unread().len();
        cloud.act(Act::Send(Message::binary(vec![0u8])));
        until_held("the frames read", || {
            (self.unread().len() > before).then_some(())
        })
        .await;
    }
}

/// The account's drives that the cloud sends are kept in its `host.toml`:
/// a drive made on the page, a drive renamed and a drive removed, each
/// written with every other key as it was and no other file written; a
/// drive removed takes its registered repositories, and so does a drive the
/// file no longer names; drives alike, whose registered repositories name
/// no other drive, write nothing
/// (flume-host-keeps-each-attachments-drives-the-same-as-its-accounts,
/// flume-host-keeps-only-the-repositories-its-drives-name,
/// flume-host-attach-writes-only-host-toml).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn the_accounts_drives_are_kept_in_its_host_toml() {
    let cloud = StandIn::start().await;
    let other = StandIn::start().await;
    let host = ScratchHost::new("drives-kept");
    let mut tools = toml::Table::new();
    tools.insert(
        "a-tool".into(),
        toml::Value::Table(toml::Table::from_iter([(
            "pool".to_string(),
            toml::Value::from("fast"),
        )])),
    );
    let path = host.attach_with(
        "acct-1",
        &cloud.origin(),
        &[("drv-a", Some("atlas"))],
        tools,
    );
    let second = host.attach_with(
        "acct-2",
        &other.origin(),
        &[("drv-z", Some("zephyr"))],
        toml::Table::new(),
    );
    let before = read_attachment(&path).unwrap().unwrap();
    let mut untouched = files_under(&host.root);
    untouched.remove(&path);

    // A drive made on the page.
    cloud.greet(vec![drives_frame(&[
        ("drv-a", Some("atlas")),
        ("drv-b", Some("boreas")),
    ])]);
    let (_capacities, follow) = read_once(running(1));
    let _held = host.hold("acct-1", follow);
    let made = owned(&[("drv-a", Some("atlas")), ("drv-b", Some("boreas"))]);
    until("the drive made kept", Duration::from_secs(5), || {
        (drives_in(&path) == made).then_some(())
    })
    .await;
    let after = read_attachment(&path).unwrap().unwrap();
    assert_eq!(
        (
            &after.host_id,
            &after.account_id,
            &after.cloud_origin,
            &after.tools
        ),
        (
            &before.host_id,
            &before.account_id,
            &before.cloud_origin,
            &before.tools
        ),
        "every other key as it was"
    );
    let mut now = files_under(&host.root);
    now.remove(&path);
    assert_eq!(now, untouched, "no other file written");
    assert_eq!(
        drives_in(&second),
        owned(&[("drv-z", Some("zephyr"))]),
        "the second account's file"
    );

    // A drive renamed, and then a drive removed.
    cloud.act(Act::Send(drives_frame(&[
        ("drv-a", Some("Atlas")),
        ("drv-b", Some("boreas")),
    ])));
    let renamed = owned(&[("drv-a", Some("Atlas")), ("drv-b", Some("boreas"))]);
    until("the drive renamed kept", Duration::from_secs(5), || {
        (drives_in(&path) == renamed).then_some(())
    })
    .await;
    // Each drive given its registered repositories.
    cloud.act(Act::Send(registered_frame("drv-a", &["madswan/atlas"])));
    cloud.act(Act::Send(registered_frame("drv-b", &["madswan/web"])));
    let each = registry(&[("drv-a", &["madswan/atlas"]), ("drv-b", &["madswan/web"])]);
    until("the repositories kept", Duration::from_secs(5), || {
        (registered_in(&path) == each).then_some(())
    })
    .await;
    // A drive removed takes its registered repositories.
    cloud.act(Act::Send(drives_frame(&[("drv-a", Some("Atlas"))])));
    let removed = owned(&[("drv-a", Some("Atlas"))]);
    let atlas = registry(&[("drv-a", &["madswan/atlas"])]);
    until("the drive removed kept", Duration::from_secs(5), || {
        (drives_in(&path) == removed).then_some(())
    })
    .await;
    assert_eq!(registered_in(&path), atlas, "boreas's repositories gone");

    // Drives alike, whose registered repositories name no other drive,
    // write nothing.
    let written = files_under(&host.root);
    std::thread::sleep(Duration::from_millis(20));
    cloud.act(Act::Send(drives_frame(&[("drv-a", Some("Atlas"))])));
    host.read_all(&cloud).await;
    assert_eq!(
        files_under(&host.root).get(&path),
        written.get(&path),
        "host.toml written for drives alike"
    );

    // Registered repositories of a drive the file no longer names, as an
    // attach again leaves them, go at the next `v2.Drives`, in one write.
    let mut again = read_attachment(&path).unwrap().unwrap();
    let left = toml::Table::from_iter([
        (
            "drv-a".to_string(),
            toml::Value::Array(vec!["madswan/atlas".into()]),
        ),
        (
            "drv-b".to_string(),
            toml::Value::Array(vec!["madswan/web".into()]),
        ),
    ]);
    again
        .tools
        .insert("registered_repositories".into(), toml::Value::Table(left));
    write_attachment(&path, &again).expect("host.toml attached again");
    let earlier = std::time::SystemTime::now() - Duration::from_secs(60);
    std::fs::File::options()
        .write(true)
        .open(&path)
        .and_then(|file| file.set_modified(earlier))
        .expect("host.toml's time");
    cloud.act(Act::Send(drives_frame(&[("drv-a", Some("Atlas"))])));
    until("the drive's key gone", Duration::from_secs(5), || {
        (registered_in(&path) == atlas).then_some(())
    })
    .await;
    assert_eq!(drives_in(&path), removed, "the drives");
    let once = files_under(&host.root);
    assert!(once[&path].1 > earlier, "host.toml written");
    std::thread::sleep(Duration::from_millis(20));
    cloud.act(Act::Send(drives_frame(&[("drv-a", Some("Atlas"))])));
    host.read_all(&cloud).await;
    assert_eq!(
        files_under(&host.root).get(&path),
        once.get(&path),
        "host.toml written again"
    );
    assert_eq!(cloud.connections(), 1, "the socket stays open");
    host.stop().await;
}

/// Drives by their ids, names and stores, as an attach writes them.
fn drives_storing(drives: &[(&str, &str, &[&str])]) -> Vec<Drive> {
    drives
        .iter()
        .map(|(id, name, stores)| Drive {
            id: id.to_string(),
            name: Some(name.to_string()),
            stores: stores.iter().map(|store| store.to_string()).collect(),
        })
        .collect()
}

/// The account `acct-1`'s `host.toml` under `host`, attached to `origin`,
/// its drives `atlas` and `boreas` each with stores in an order of its
/// own, a tool's own key beside them and its time a minute back, so that
/// each write moves it; and those drives.
fn attached_with_stores(host: &ScratchHost, origin: &str) -> (PathBuf, Vec<Drive>) {
    let drives = drives_storing(&[
        ("drv-a", "atlas", &["timber", "flume", "notes"]),
        ("drv-b", "boreas", &["tasks", "boom"]),
    ]);
    let path = host.attach("acct-1", origin);
    let mut attachment = read_attachment(&path).unwrap().unwrap();
    attachment.drives = drives.clone();
    attachment.tools = toml::Table::from_iter([("a-tool".to_string(), "fast".into())]);
    write_attachment(&path, &attachment).expect("host.toml written");
    a_minute_back(&path);
    (path, drives)
}

/// Sets the time of the file at `path` a minute back, so that each write
/// moves it.
fn a_minute_back(path: &Path) {
    std::fs::File::options()
        .write(true)
        .open(path)
        .and_then(|file| file.set_modified(std::time::SystemTime::now() - Duration::from_secs(60)))
        .expect("host.toml's time");
}

/// A `v2.Drives` names no drive's stores, so one that names the file's
/// drives alike in id, name and order writes nothing, whatever stores the
/// file gives them
/// (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
#[test]
fn drives_alike_leave_each_drives_stores_unwritten() {
    let host = ScratchHost::new("stores-alike");
    let (path, _) = attached_with_stores(&host, "https://cloud.example");
    let before = files_under(&host.root);
    let kept = socket::keep_drives(
        &path,
        drives_named(&[("drv-a", Some("atlas")), ("drv-b", Some("boreas"))]),
        Stores::OfTheFile,
    )
    .expect("the drives kept");
    assert_eq!(kept.written, None, "a write for drives alike");
    assert_eq!(kept.drives, ["drv-a", "drv-b"]);
    assert_eq!(files_under(&host.root), before, "a file written");
}

/// A drive renamed, the drives in another order and a drive new to the
/// file are written once: each drive that the file named keeps its own
/// stores by its id, in the file's order, and the new one has none
/// (a-store-syncs-with-its-object-while-host-toml-names-its-drive,
/// flume-host-keeps-each-attachments-drives-the-same-as-its-accounts).
#[test]
fn drives_changed_keep_each_drives_stores_by_its_id() {
    let host = ScratchHost::new("stores-changed");
    let (path, _) = attached_with_stores(&host, "https://cloud.example");
    let before = read_attachment(&path).unwrap().unwrap();
    let told = drives_named(&[
        ("drv-c", Some("corus")),
        ("drv-b", Some("boreas")),
        ("drv-a", Some("Atlas")),
    ]);
    let kept =
        socket::keep_drives(&path, told.clone(), Stores::OfTheFile).expect("the drives kept");
    assert!(kept.written.is_some(), "no write for drives that differ");
    let after = read_attachment(&path).unwrap().unwrap();
    assert_eq!(
        after.drives,
        drives_storing(&[
            ("drv-c", "corus", &[]),
            ("drv-b", "boreas", &["tasks", "boom"]),
            ("drv-a", "Atlas", &["timber", "flume", "notes"]),
        ])
    );
    assert_eq!(after.tools, before.tools, "the tool's own key");
    let once = files_under(&host.root);
    let again = socket::keep_drives(&path, told, Stores::OfTheFile).expect("the drives kept again");
    assert_eq!(again.written, None, "a second write");
    assert_eq!(files_under(&host.root), once, "host.toml written again");
}

/// A drive that a `v2.Drives` leaves out goes from the file, and each
/// other keeps its stores
/// (a-store-syncs-with-its-object-while-host-toml-names-its-drive,
/// flume-host-keeps-each-attachments-drives-the-same-as-its-accounts).
#[test]
fn a_drive_left_out_goes_and_the_others_keep_their_stores() {
    let host = ScratchHost::new("stores-left-out");
    let (path, _) = attached_with_stores(&host, "https://cloud.example");
    let kept = socket::keep_drives(
        &path,
        drives_named(&[("drv-b", Some("boreas"))]),
        Stores::OfTheFile,
    )
    .expect("the drives kept");
    assert!(kept.written.is_some(), "no write for a drive left out");
    assert_eq!(
        read_attachment(&path).unwrap().unwrap().drives,
        drives_storing(&[("drv-b", "boreas", &["tasks", "boom"])])
    );
}

/// A message that names each drive's stores is the whole answer: a store
/// it adds, a store it leaves out, an empty list it fills and a list it
/// gives empty are each written as the message has them, in its order; the
/// same drives with the same stores write nothing; a drive it leaves out
/// goes with its registered repositories; and a drive of an empty id is
/// refused, the file as it was
/// (a-store-syncs-with-its-object-while-host-toml-names-its-drive,
/// flume-host-keeps-each-attachments-drives-the-same-as-its-accounts).
#[test]
fn a_messages_stores_are_kept_as_it_gives_them() {
    let host = ScratchHost::new("stores-of-the-message");
    let (path, _) = attached_with_stores(&host, "https://cloud.example");
    let mut attachment = read_attachment(&path).unwrap().unwrap();
    attachment.tools.insert(
        "registered_repositories".into(),
        toml::Value::Table(toml::Table::from_iter([
            (
                "drv-a".to_string(),
                toml::Value::Array(vec!["madswan/atlas".into()]),
            ),
            (
                "drv-b".to_string(),
                toml::Value::Array(vec!["madswan/web".into()]),
            ),
        ])),
    );
    write_attachment(&path, &attachment).expect("host.toml written");
    let tools = attachment.tools.clone();
    let boreas: (&str, &str, &[&str]) = ("drv-b", "boreas", &["tasks", "boom"]);
    let cases: [(&str, &[&str]); 4] = [
        ("a store added", &["timber", "flume", "notes", "boom"]),
        ("a store left out", &["flume", "boom"]),
        ("a list given empty", &[]),
        ("an empty list filled", &["flume", "timber"]),
    ];
    for (case, stores) in cases {
        a_minute_back(&path);
        let told = drives_storing(&[("drv-a", "atlas", stores), boreas]);
        let kept = socket::keep_drives(&path, told.clone(), Stores::OfTheMessage)
            .unwrap_or_else(|why| panic!("{case}: {why}"));
        assert!(kept.written.is_some(), "{case}: no write");
        assert_eq!(kept.drives, ["drv-a", "drv-b"], "{case}");
        let after = read_attachment(&path).unwrap().unwrap();
        assert_eq!(after.drives, told, "{case}");
        assert_eq!(after.tools, tools, "{case}: the other keys");

        a_minute_back(&path);
        let once = files_under(&host.root);
        let again = socket::keep_drives(&path, told, Stores::OfTheMessage)
            .unwrap_or_else(|why| panic!("{case}, again: {why}"));
        assert_eq!(again.written, None, "{case}: a write for stores alike");
        assert_eq!(files_under(&host.root), once, "{case}: written again");
    }

    // A drive left out takes its registered repositories with it.
    let atlas = drives_storing(&[("drv-a", "atlas", &["flume", "timber"])]);
    let kept =
        socket::keep_drives(&path, atlas.clone(), Stores::OfTheMessage).expect("the drives kept");
    assert!(kept.written.is_some(), "no write for a drive left out");
    assert_eq!(read_attachment(&path).unwrap().unwrap().drives, atlas);
    assert_eq!(
        registered_in(&path),
        registry(&[("drv-a", &["madswan/atlas"])])
    );

    // A drive of an empty id, which version 8's schema takes.
    let before = files_under(&host.root);
    let empty = drives_storing(&[("", "nameless", &["flume"])]);
    socket::keep_drives(&path, empty, Stores::OfTheMessage)
        .expect_err("a drive of an empty id is refused");
    assert_eq!(files_under(&host.root), before, "a file written");
}

/// Each drive takes its stores from the cloud's `v8.Drives`: an empty list
/// fills at the next connection, every other key as it was and no other
/// file written; a new tool's store comes with no new attach, in one write;
/// a store that the cloud no longer keeps goes, and so does a drive left
/// out, with its registered repositories; and drives and stores alike write
/// nothing, on that connection or the next
/// (a-store-syncs-with-its-object-while-host-toml-names-its-drive,
/// flume-host-keeps-each-attachments-drives-the-same-as-its-accounts).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn each_drive_takes_its_stores_from_the_clouds_drives() {
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("stores-taken");
    let both = [("drv-a", Some("atlas")), ("drv-b", Some("boreas"))];
    let path = host.attach_with("acct-1", &cloud.origin(), &both, a_tools_key());
    let before = read_attachment(&path).unwrap().unwrap();
    let mut untouched = files_under(&host.root);
    untouched.remove(&path);
    let stores_of = || read_attachment(&path).unwrap().unwrap().drives;

    // An empty list fills at the next connection.
    let filled: [(&str, &str, &[&str]); 2] = [
        ("drv-a", "atlas", &["flume", "timber"]),
        ("drv-b", "boreas", &["flume", "timber"]),
    ];
    cloud.greet(vec![drives_frame(&both), stores_frame(&filled)]);
    let (_capacities, follow) = read_once(running(1));
    let _held = host.hold("acct-1", follow);
    until("the lists filled", Duration::from_secs(5), || {
        (stores_of() == drives_storing(&filled)).then_some(())
    })
    .await;
    let after = read_attachment(&path).unwrap().unwrap();
    assert_eq!(
        (
            &after.host_id,
            &after.account_id,
            &after.cloud_origin,
            &after.tools
        ),
        (
            &before.host_id,
            &before.account_id,
            &before.cloud_origin,
            &before.tools
        ),
        "every other key as it was"
    );
    let mut now = files_under(&host.root);
    now.remove(&path);
    assert_eq!(now, untouched, "no other file written");

    // Drives and stores alike, on a socket that opens twice.
    cloud.act(Act::Drop);
    a_minute_back(&path);
    let alike = files_under(&host.root);
    for opened in 2..=3 {
        until("the socket", Duration::from_secs(10), || {
            (cloud.connections() == opened).then_some(())
        })
        .await;
        host.read_all(&cloud).await;
        assert_eq!(files_under(&host.root), alike, "written at open {opened}");
        if opened == 2 {
            cloud.act(Act::Drop);
        }
    }

    // A new tool's store for a drive the host has, in one write.
    let added: [(&str, &str, &[&str]); 2] = [
        ("drv-a", "atlas", &["flume", "boom", "timber"]),
        ("drv-b", "boreas", &["flume", "timber"]),
    ];
    cloud.act(Act::Send(stores_frame(&added)));
    host.read_all(&cloud).await;
    assert_eq!(stores_of(), drives_storing(&added));
    a_minute_back(&path);
    let once = files_under(&host.root);
    cloud.act(Act::Send(stores_frame(&added)));
    host.read_all(&cloud).await;
    assert_eq!(files_under(&host.root), once, "host.toml written again");

    // A store the cloud no longer keeps.
    let fewer: [(&str, &str, &[&str]); 2] = [
        ("drv-a", "atlas", &["flume"]),
        ("drv-b", "boreas", &["flume", "timber"]),
    ];
    cloud.act(Act::Send(stores_frame(&fewer)));
    host.read_all(&cloud).await;
    assert_eq!(stores_of(), drives_storing(&fewer));

    // A drive left out takes its registered repositories.
    cloud.act(Act::Send(registered_frame("drv-a", &["madswan/atlas"])));
    cloud.act(Act::Send(registered_frame("drv-b", &["madswan/web"])));
    cloud.act(Act::Send(stores_frame(&fewer[..1])));
    host.read_all(&cloud).await;
    assert_eq!(stores_of(), drives_storing(&fewer[..1]));
    assert_eq!(
        registered_in(&path),
        registry(&[("drv-a", &["madswan/atlas"])]),
        "boreas's repositories gone"
    );
    host.stop().await;
}

/// The account's one drive `atlas`, attached with stores, and its socket,
/// opened with no drives sent: the file, its time a minute back, and the
/// socket's scope.
async fn atlas_with_stores(
    host: &ScratchHost,
    cloud: &StandIn,
) -> (PathBuf, Capacities, Tasks, JoinHandle<Ended>) {
    let (path, drives) = attached_with_stores(host, &cloud.origin());
    let mut attachment = read_attachment(&path).unwrap().unwrap();
    attachment.drives = drives[..1].to_vec();
    write_attachment(&path, &attachment).expect("host.toml written");
    a_minute_back(&path);
    let (capacities, follow) = read_once(running(1));
    let (scope, held) = host.hold("acct-1", follow);
    until_held("the socket", || cloud.texts().first().cloned()).await;
    (path, capacities, scope, held)
}

/// Waits until the host has read every frame the stand-in sent before this,
/// with tokio's clock held still ([`until_held`]) and no message sent: the
/// stand-in sends a ping on its newest connection, which the host answers
/// only once it has read it, and a ping ends no wait of a `v2.Drives`.
async fn read_with_no_frame(cloud: &StandIn) {
    let before = cloud.pongs();
    cloud.act(Act::Send(Message::Ping(Default::default())));
    until_held("the ping answered", || {
        (cloud.pongs() > before).then_some(())
    })
    .await;
}

/// A drive of a `v2.Drives`, by its id and, where given, its name.
type Named<'a> = (&'a str, Option<&'a str>);

/// A drive of a `v8.Drives`, by its id and its name, with its stores.
type Storing<'a> = (&'a str, &'a str, &'a [&'a str]);

/// A `v2.Drives` and the `v8.Drives` after it are one write: with the clock
/// held still, the file stays as it was after the `v2.Drives` alone, so no
/// drive stands in it before its stores, and holds the drives with their
/// stores after the `v8.Drives`, for a drive made after the host joined and
/// for one assigned again
/// (a-store-syncs-with-its-object-while-host-toml-names-its-drive,
/// flume-host-keeps-each-attachments-drives-the-same-as-its-accounts).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn a_v2_drives_and_the_v8_drives_after_it_are_one_write() {
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("one-write");
    let (path, _capacities, _scope, _held) = atlas_with_stores(&host, &cloud).await;
    let one = [("drv-a", Some("atlas"))];
    let both = [("drv-a", Some("atlas")), ("drv-b", Some("boreas"))];
    let atlas: Storing = ("drv-a", "atlas", &["flume", "timber"]);
    let stored = [atlas, ("drv-b", "boreas", &["flume", "boom"])];
    let steps: [(&str, &[Named], &[Storing]); 3] = [
        ("a drive made", &both, &stored),
        ("a drive taken away", &one, &stored[..1]),
        ("a drive assigned again", &both, &stored),
    ];
    for (case, drives, stores) in steps {
        a_minute_back(&path);
        let before = files_under(&host.root);
        cloud.act(Act::Send(drives_frame(drives)));
        read_with_no_frame(&cloud).await;
        assert_eq!(
            files_under(&host.root),
            before,
            "{case}: written before the stores"
        );
        cloud.act(Act::Send(stores_frame(stores)));
        until_held("the drives with their stores", || {
            (files_under(&host.root).get(&path) != before.get(&path)).then_some(())
        })
        .await;
        assert_eq!(
            read_attachment(&path).unwrap().unwrap().drives,
            drives_storing(stores),
            "{case}: the first write"
        );
        let once = files_under(&host.root);
        host.read_all(&cloud).await;
        assert_eq!(files_under(&host.root), once, "{case}: a second write");
    }
    host.stop().await;
}

/// A `v2.Drives` that no `v8.Drives` follows is kept, each drive with the
/// file's stores: at once where another frame comes next, which is then
/// handled as any other, a `v8.Drives` that does not read among them; and
/// where none comes, once the wait runs out, the connection ends or flume
/// host stops
/// (flume-host-keeps-each-attachments-drives-the-same-as-its-accounts).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn a_v2_drives_with_no_v8_drives_after_it_is_kept() {
    let both = [("drv-a", Some("atlas")), ("drv-b", Some("boreas"))];
    let kept = drives_storing(&[
        ("drv-a", "atlas", &["timber", "flume", "notes"]),
        ("drv-b", "boreas", &[]),
    ]);
    let drives = |path: &Path| read_attachment(path).unwrap().unwrap().drives;

    // Another frame comes next, with the clock held still.
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("v2-then-another");
    let (path, _capacities, _scope, _held) = atlas_with_stores(&host, &cloud).await;
    cloud.act(Act::Send(drives_frame(&both)));
    cloud.act(Act::Send(registered_frame("drv-b", &["madswan/tools"])));
    let tools = registry(&[("drv-b", &["madswan/tools"])]);
    until_held("boreas's repositories", || {
        (registered_in(&path) == tools).then_some(())
    })
    .await;
    assert_eq!(drives(&path), kept, "another frame");
    host.stop().await;

    // The `v8.Drives` after it does not read.
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("v2-then-unread");
    let (path, _capacities, _scope, _held) = atlas_with_stores(&host, &cloud).await;
    cloud.act(Act::Send(drives_frame(&both)));
    cloud.act(Act::Send(stores_frame(&[(
        "drv-b",
        "boreas",
        &["No Store"],
    )])));
    until_held("the frame left unread", || host.unread().first().cloned()).await;
    assert_eq!(drives(&path), kept, "a v8.Drives that does not read");
    let unread = host.unread();
    assert!(
        unread.len() == 1
            && unread[0].contains("the account acct-1")
            && unread[0]
                .contains("`v8.Drives` is not of its schema: /drives/0/stores/0 fails `pattern`"),
        "{unread:?}"
    );
    host.stop().await;

    // Nothing comes next: the clock passes and the socket stays open.
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("v2-then-silence");
    let (path, _capacities, _scope, held) = atlas_with_stores(&host, &cloud).await;
    cloud.act(Act::Send(drives_frame(&both)));
    until("the drives kept", Duration::from_secs(5), || {
        (drives(&path) == kept).then_some(())
    })
    .await;
    assert!(
        cloud.connections() == 1 && !cloud.ended(0) && !held.is_finished(),
        "the socket stays open"
    );
    host.stop().await;

    // The connection's end, by a drop and by a close, with the clock held
    // still, while repositories wait for the cloud's `v2.Drives`: nothing is
    // sent after the end, so a close keeps its own meaning.
    for (case, end) in [
        ("a drop", Act::Drop),
        ("a close", Act::Close(1000, "replaced")),
    ] {
        let cloud = StandIn::start().await;
        let host = ScratchHost::new("v2-then-end");
        host.give(&[("drv-a", &["boomdrivedev/flume"])]);
        let (path, _capacities, _scope, held) = atlas_with_stores(&host, &cloud).await;
        cloud.act(Act::Send(drives_frame(&both)));
        cloud.act(end);
        until_held("the socket's end said", || {
            host.said_of("acct-1").first().cloned()
        })
        .await;
        assert_eq!(drives(&path), kept, "{case}");
        let said = host.said_of("acct-1");
        let replaced = said[0].contains("a newer connection of the host replaced");
        assert_eq!(replaced, case == "a close", "{case}: {said:?}");
        host.stop().await;
        let ended = held.await.expect("the socket's end");
        assert_eq!(
            matches!(ended, Ended::Refused(_)),
            case == "a close",
            "{case}: {ended:?}"
        );
    }

    // A stop, once the host has read the drives.
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("v2-then-stop");
    let (path, _capacities, scope, held) = atlas_with_stores(&host, &cloud).await;
    cloud.act(Act::Send(drives_frame(&both)));
    read_with_no_frame(&cloud).await;
    end_socket(&scope).await;
    assert_eq!(held.await.expect("the socket's end"), Ended::Stopped);
    assert_eq!(drives(&path), kept, "a stop");
    host.stop().await;
}

/// A socket that opens twice, each time on a cloud of version 7, which
/// sends `v2.Drives`, `v3.DriveRepositories` and `v4.Spoken` and no
/// `v8.Drives`, leaves each drive's stores as the attach wrote them, a drive
/// of none among them, and the file unwritten
/// (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn a_socket_opened_again_leaves_each_drives_stores() {
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("stores-reconnect");
    let (path, mut drives) = attached_with_stores(&host, &cloud.origin());
    drives.extend(drives_storing(&[("drv-c", "corus", &[])]));
    let mut attachment = read_attachment(&path).unwrap().unwrap();
    attachment.drives = drives.clone();
    attachment.tools.insert(
        "registered_repositories".into(),
        toml::Value::Table(toml::Table::from_iter([
            (
                "drv-a".to_string(),
                toml::Value::Array(vec!["madswan/atlas".into()]),
            ),
            ("drv-b".to_string(), toml::Value::Array(vec![])),
            (
                "drv-c".to_string(),
                toml::Value::Array(vec!["madswan/web".into()]),
            ),
        ])),
    );
    write_attachment(&path, &attachment).expect("host.toml written");
    a_minute_back(&path);
    let before = files_under(&host.root);
    cloud.greet(vec![
        drives_frame(&[
            ("drv-a", Some("atlas")),
            ("drv-b", Some("boreas")),
            ("drv-c", Some("corus")),
        ]),
        registered_frame("drv-a", &["madswan/atlas"]),
        registered_frame("drv-b", &[]),
        registered_frame("drv-c", &["madswan/web"]),
        spoken_frame(&[1, 2, 3, 4, 5, 6, 7]),
    ]);
    let (_capacities, follow) = read_once(running(1));
    let _held = host.hold("acct-1", follow);
    for opened in 1..=2 {
        until("the socket", Duration::from_secs(5), || {
            (cloud.connections() == opened).then_some(())
        })
        .await;
        host.read_all(&cloud).await;
        assert_eq!(
            read_attachment(&path).unwrap().unwrap().drives,
            drives,
            "the drives at open {opened}"
        );
        if opened == 1 {
            cloud.act(Act::Drop);
        }
    }
    assert_eq!(files_under(&host.root), before, "a file written");
    host.stop().await;
}

/// A `host.toml` that does not begin with the attach's line is a person's:
/// at each `v2.Drives`, each `v8.Drives` and each `v3.DriveRepositories` it
/// stays as the person wrote it, and one line for the connection, whichever message met
/// it first, names the file and says that a person wrote it, starting with
/// its time (flume-host-attach-writes-only-host-toml).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn a_host_toml_a_person_wrote_stays_as_written() {
    let (cloud, other) = (StandIn::start().await, StandIn::start().await);
    let host = ScratchHost::new("person");
    // Each person's file: the attach's own, but for its first line.
    let persons = |account: &str, cloud: &StandIn| -> PathBuf {
        let path = host.attach_with(
            account,
            &cloud.origin(),
            &[("drv-a", Some("atlas"))],
            toml::Table::new(),
        );
        let text = std::fs::read_to_string(&path).expect("host.toml");
        let (first, rest) = text.split_once('\n').expect("the attach's line");
        assert_eq!(first, weir_attach::ATTACH_LINE);
        std::fs::write(&path, format!("# Mine.\n{rest}")).expect("the person's host.toml");
        path
    };
    let path = persons("acct-1", &cloud);
    let second = persons("acct-2", &other);
    let written = files_under(&host.root);

    // The drives meet the first file first, and a drive's registered
    // repositories meet the second first.
    let both = [("drv-a", Some("atlas")), ("drv-b", Some("boreas"))];
    cloud.greet(vec![
        drives_frame(&both),
        drives_frame(&both),
        stores_frame(&[
            ("drv-a", "atlas", &["flume", "timber"]),
            ("drv-b", "boreas", &["flume", "timber"]),
        ]),
        registered_frame("drv-a", &["madswan/tools"]),
    ]);
    other.greet(vec![
        registered_frame("drv-a", &["madswan/tools"]),
        drives_frame(&both),
        registered_frame("drv-a", &["madswan/web"]),
    ]);
    let (_capacities, follow) = read_once(running(1));
    let _held = host.hold("acct-1", follow.clone());
    let _other = host.hold("acct-2", follow);
    for stand_in in [&cloud, &other] {
        until("the socket", Duration::from_secs(5), || {
            stand_in.texts().first().cloned()
        })
        .await;
        host.read_all(stand_in).await;
    }
    assert_eq!(files_under(&host.root), written, "a file written");
    for (account, path) in [("acct-1", &path), ("acct-2", &second)] {
        let person: Vec<String> = host
            .said_of(account)
            .into_iter()
            .filter(|line| line.contains("a person wrote it"))
            .collect();
        assert_eq!(person.len(), 1, "{account}: {:?}", host.said());
        assert!(
            person[0].contains(&path.display().to_string())
                && person[0].contains("registered repositories")
                && starts_with_its_time(&person[0]),
            "{person:?}"
        );
    }
    host.stop().await;
}

/// A frame of the cloud's that flume host does not take, a binary frame, a
/// message it does not take, a `v2.Drives` its schema refuses, a
/// `v3.DriveRepositories` its schema refuses, a `v4.Spoken` its schema
/// refuses and a `v8.Drives` its schema refuses, is left
/// unread in one line naming the account and the check,
/// and no more of the frame than its message's name; a `v8.DrivePhases` is
/// passed over with no line; the socket stays
/// open, and a `v2.Drives`, a `v3.DriveRepositories`, a `v4.Spoken` and a
/// `v8.Drives` after them are read
/// (each-stores-schema-is-closed-json-schema-one-folder-per-version).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn a_frame_flume_host_does_not_take_is_left_unread() {
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("unread");
    let path = host.attach("acct-1", &cloud.origin());
    let newer = serde_json::json!({
        "id": "frame-1",
        "name": "v3.Drives",
        "args": { "drives": [{ "id": "drv-a", "name": "a-marker-of-the-frame" }] },
    });
    let empty_id = serde_json::json!({
        "id": "frame-2",
        "name": "v2.Drives",
        "args": { "drives": [{ "id": "", "name": "a-marker-of-the-frame" }] },
    });
    cloud.greet(vec![
        Message::binary(b"a-marker-of-the-frame".to_vec()),
        Message::text(newer.to_string()),
        Message::text(empty_id.to_string()),
        drives_frame(&[("drv-a", Some("atlas"))]),
    ]);
    let (_capacities, follow) = read_once(running(1));
    let (_, held) = host.hold("acct-1", follow);
    let atlas = owned(&[("drv-a", Some("atlas"))]);
    until("the drives read", Duration::from_secs(5), || {
        (drives_in(&path) == atlas).then_some(())
    })
    .await;
    let unread = host.unread();
    assert_eq!(unread.len(), 3, "{unread:?}");
    assert!(
        unread
            .iter()
            .all(|line| line.contains("the account acct-1") && starts_with_its_time(line)),
        "{unread:?}"
    );
    assert!(unread[0].contains("it is not text"), "{unread:?}");
    assert!(
        unread[1].contains("v3.Drives")
            && unread[1].contains("takes only v2.Drives")
            && unread[1].contains("v8.Drives"),
        "{unread:?}"
    );
    assert!(
        unread[2].contains("`v2.Drives` is not of its schema: /drives/0/id fails `minLength`"),
        "{unread:?}"
    );

    // A drive's repositories that do not read, then ones that do.
    cloud.act(Act::Send(registered_frame("drv-a", &["flume"])));
    cloud.act(Act::Send(registered_frame("drv-a", &["madswan/tools"])));
    let tools = registry(&[("drv-a", &["madswan/tools"])]);
    until("the repositories read", Duration::from_secs(5), || {
        (registered_in(&path) == tools).then_some(())
    })
    .await;
    let unread = host.unread();
    assert_eq!(unread.len(), 4, "{unread:?}");
    assert!(
        unread[3].contains("the account acct-1")
            && starts_with_its_time(&unread[3])
            && unread[3].contains(
                "`v3.DriveRepositories` is not of its schema: /repositories/0 fails `pattern`"
            ),
        "{unread:?}"
    );
    assert!(
        host.said()
            .iter()
            .all(|line| !line.contains("a-marker-of-the-frame")),
        "a line holds the frame's text: {:?}",
        host.said()
    );

    // Spoken versions that do not read, then ones that do.
    cloud.act(Act::Send(spoken_frame(&[0])));
    cloud.act(Act::Send(spoken_frame(&[1, 2, 3, 4])));
    until("the v4.Capacity", Duration::from_secs(5), || {
        listed_of(&cloud.texts_of(0)).first().cloned()
    })
    .await;
    let unread = host.unread();
    assert_eq!(unread.len(), 5, "{unread:?}");
    assert!(
        unread[4].contains("the account acct-1")
            && starts_with_its_time(&unread[4])
            && unread[4].contains("`v4.Spoken` is not of its schema: /versions/0 fails `minimum`"),
        "{unread:?}"
    );

    // Drives with stores that do not read and a drive's phases, the
    // schema's own example, which come again and again, then drives with
    // stores that do.
    let phases = serde_json::json!({
        "drive": "drv-a",
        "defaults": { "inception": "read", "construction": "read", "operation": "act" },
        "exceptions": [],
    });
    assert_eq!(
        flume_host_socket::check("v8.DrivePhases", &phases),
        Ok(()),
        "the phases are the schema's"
    );
    let phases = serde_json::json!({ "id": "frame-3", "name": "v8.DrivePhases", "args": phases });
    let atlas: [(&str, &str, &[&str]); 1] = [("drv-a", "atlas", &["flume", "timber"])];
    cloud.act(Act::Send(stores_frame(&[(
        "drv-a",
        "atlas",
        &["No Store"],
    )])));
    for _ in 0..3 {
        cloud.act(Act::Send(Message::text(phases.to_string())));
    }
    cloud.act(Act::Send(stores_frame(&atlas)));
    until("the stores read", Duration::from_secs(5), || {
        (read_attachment(&path).unwrap().unwrap().drives == drives_storing(&atlas)).then_some(())
    })
    .await;
    let unread = host.unread();
    assert_eq!(unread.len(), 6, "{unread:?}");
    assert!(
        unread[5].contains("the account acct-1") && starts_with_its_time(&unread[5]),
        "{unread:?}"
    );
    assert!(
        unread[5].contains("`v8.Drives` is not of its schema: /drives/0/stores/0 fails `pattern`")
            && !unread[5].contains("No Store"),
        "{unread:?}"
    );
    assert!(
        host.said()
            .iter()
            .all(|line| !line.contains("v8.DrivePhases")),
        "a line names the phases: {:?}",
        host.said()
    );
    pass(Duration::from_secs(1)).await;
    assert!(
        cloud.connections() == 1 && !cloud.ended(0) && !held.is_finished(),
        "the socket stays open"
    );
    host.stop().await;
}

/// A text frame of the cloud's, `v3.DriveRepositories` naming `drive` with
/// `names`, in their order.
fn registered_frame(drive: &str, names: &[&str]) -> Message {
    let frame = serde_json::json!({
        "id": uuid::Uuid::new_v4().to_string(),
        "name": "v3.DriveRepositories",
        "args": { "drive": drive, "repositories": names },
    });
    Message::text(frame.to_string())
}

/// The registered repositories that the `host.toml` at `path` gives each
/// drive, by the drive's id, in the order the file gives them, as weir's
/// attachment crate reads its table.
fn registered_in(path: &Path) -> BTreeMap<String, Vec<String>> {
    let attachment = read_attachment(path)
        .expect("host.toml read")
        .expect("host.toml");
    let Some(table) = attachment.tools.get("registered_repositories") else {
        return BTreeMap::new();
    };
    table
        .as_table()
        .expect("registered_repositories is a table")
        .iter()
        .map(|(drive, names)| {
            let names = names
                .as_array()
                .expect("a drive's names are an array")
                .iter()
                .map(|name| name.as_str().expect("a name").to_string())
                .collect();
            (drive.clone(), names)
        })
        .collect()
}

/// `drives`, each with its names, as [`registered_in`] gives them.
fn registry(drives: &[(&str, &[&str])]) -> BTreeMap<String, Vec<String>> {
    drives
        .iter()
        .map(|(drive, names)| {
            (
                drive.to_string(),
                names.iter().map(|name| name.to_string()).collect(),
            )
        })
        .collect()
}

/// A tool's own key, `a-tool`, as an attach keeps it.
fn a_tools_key() -> toml::Table {
    toml::Table::from_iter([(
        "a-tool".to_string(),
        toml::Value::Table(toml::Table::from_iter([(
            "pool".to_string(),
            toml::Value::from("fast"),
        )])),
    )])
}

/// registered-repositories' "A repository picked on the page", "A
/// repository leaves a drive", "A drive with no repository" and
/// "Repositories alike": the registered repositories of a drive that the
/// account's `host.toml` names are kept in it, each drive's names once and
/// sorted, every other key as it was and no other file written; names alike
/// as a set write nothing
/// (a-connected-host-clones-each-repository-registered-to-its-drives,
/// flume-host-keeps-each-drives-registered-repositories-in-host-toml).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn a_drives_registered_repositories_are_kept_in_its_host_toml() {
    let cloud = StandIn::start().await;
    let other = StandIn::start().await;
    let host = ScratchHost::new("registered-kept");
    let both = [("drv-a", Some("atlas")), ("drv-b", Some("boreas"))];
    let path = host.attach_with("acct-1", &cloud.origin(), &both, a_tools_key());
    let second = host.attach_with(
        "acct-2",
        &other.origin(),
        &[("drv-z", Some("zephyr"))],
        toml::Table::new(),
    );
    let before = read_attachment(&path).unwrap().unwrap();
    let second_before = std::fs::read(&second).expect("the second host.toml");
    let mut untouched = files_under(&host.root);
    untouched.remove(&path);

    // A repository picked on the page, one name given twice.
    cloud.greet(vec![registered_frame(
        "drv-a",
        &["madswan/tools", "madswan/atlas", "madswan/tools"],
    )]);
    let (_capacities, follow) = read_once(running(1));
    let _held = host.hold("acct-1", follow);
    let picked = registry(&[("drv-a", &["madswan/atlas", "madswan/tools"])]);
    until("the repositories kept", Duration::from_secs(5), || {
        (registered_in(&path) == picked).then_some(())
    })
    .await;
    let after = read_attachment(&path).unwrap().unwrap();
    let mut tools = after.tools.clone();
    tools.remove("registered_repositories");
    assert_eq!(
        (
            &after.host_id,
            &after.account_id,
            &after.cloud_origin,
            &after.drives,
            &tools
        ),
        (
            &before.host_id,
            &before.account_id,
            &before.cloud_origin,
            &before.drives,
            &before.tools
        ),
        "every other key as it was"
    );
    let mut now = files_under(&host.root);
    now.remove(&path);
    assert_eq!(now, untouched, "no other file written");
    assert_eq!(
        std::fs::read(&second).expect("the second host.toml"),
        second_before,
        "the second account's file"
    );

    // Another drive's, and then names alike as a set write nothing.
    cloud.act(Act::Send(registered_frame("drv-b", &["madswan/web"])));
    let each = registry(&[
        ("drv-a", &["madswan/atlas", "madswan/tools"]),
        ("drv-b", &["madswan/web"]),
    ]);
    until("boreas's repositories kept", Duration::from_secs(5), || {
        (registered_in(&path) == each).then_some(())
    })
    .await;
    let written = files_under(&host.root);
    std::thread::sleep(Duration::from_millis(20));
    cloud.act(Act::Send(registered_frame(
        "drv-a",
        &["madswan/tools", "madswan/atlas"],
    )));
    host.read_all(&cloud).await;
    assert_eq!(
        files_under(&host.root).get(&path),
        written.get(&path),
        "host.toml written for repositories alike"
    );

    // A repository leaves a drive.
    cloud.act(Act::Send(registered_frame("drv-a", &["madswan/atlas"])));
    let left = registry(&[("drv-a", &["madswan/atlas"]), ("drv-b", &["madswan/web"])]);
    until("the repository gone", Duration::from_secs(5), || {
        (registered_in(&path) == left).then_some(())
    })
    .await;

    // A drive with no repository.
    cloud.act(Act::Send(registered_frame("drv-b", &[])));
    let none = registry(&[("drv-a", &["madswan/atlas"]), ("drv-b", &[])]);
    until("boreas given none", Duration::from_secs(5), || {
        (registered_in(&path) == none).then_some(())
    })
    .await;
    assert_eq!(drives_in(&path), owned(&both), "the drives as they were");
    assert_eq!(cloud.connections(), 1, "the socket stays open");
    host.stop().await;
}

/// registered-repositories' "Read by weir's attachment crate": the table
/// that flume host writes is a tool's own key to weir's attachment crate,
/// which reads the file with no refusal and its drives as before, so each
/// tool of the host reads it (each-key-of-host-toml-names-what-it-holds,
/// flume-host-keeps-each-drives-registered-repositories-in-host-toml).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn the_registered_repositories_read_through_weirs_attachment_crate() {
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("registered-read");
    let both = [("drv-a", Some("atlas")), ("drv-b", Some("boreas"))];
    let path = host.attach_with("acct-1", &cloud.origin(), &both, toml::Table::new());
    cloud.greet(vec![registered_frame("drv-a", &["madswan/atlas"])]);
    let (_capacities, follow) = read_once(running(1));
    let _held = host.hold("acct-1", follow);
    until("the repositories kept", Duration::from_secs(5), || {
        (!registered_in(&path).is_empty()).then_some(())
    })
    .await;
    let attachment = read_attachment(&path)
        .unwrap_or_else(|refused| panic!("weir refuses host.toml: {refused}"))
        .expect("host.toml");
    assert_eq!(attachment.drives, drives_named(&both), "the drives");
    let registered = toml::Table::from_iter([(
        "drv-a".to_string(),
        toml::Value::Array(vec![toml::Value::from("madswan/atlas")]),
    )]);
    assert_eq!(
        attachment.tools,
        toml::Table::from_iter([(
            "registered_repositories".to_string(),
            toml::Value::Table(registered)
        )]),
        "the tools' own keys"
    );
    host.stop().await;
}

/// registered-repositories' "A drive the file does not name": the
/// registered repositories of a drive that the account's `host.toml` does
/// not name are kept nowhere, said in one line for the drive on the
/// connection, starting with its time and naming the account and the
/// drive, and the socket stays open
/// (flume-host-keeps-only-the-repositories-its-drives-name).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn the_repositories_of_a_drive_host_toml_does_not_name_are_kept_nowhere() {
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("registered-unnamed");
    let path = host.attach_with(
        "acct-1",
        &cloud.origin(),
        &[("drv-a", Some("atlas"))],
        toml::Table::new(),
    );
    let written = files_under(&host.root);
    cloud.greet(vec![
        registered_frame("drv-x", &["madswan/tools"]),
        registered_frame("drv-x", &["madswan/tools", "madswan/web"]),
    ]);
    let (_capacities, follow) = read_once(running(1));
    let (_, held) = host.hold("acct-1", follow);
    until("the socket", Duration::from_secs(5), || {
        cloud.texts().first().cloned()
    })
    .await;
    host.read_all(&cloud).await;
    assert_eq!(files_under(&host.root), written, "a file written");
    let unnamed: Vec<String> = host
        .said_of("acct-1")
        .into_iter()
        .filter(|line| line.contains("drv-x"))
        .collect();
    assert_eq!(unnamed.len(), 1, "{:?}", host.said());
    assert!(
        starts_with_its_time(&unnamed[0]) && unnamed[0].contains("does not name"),
        "{unnamed:?}"
    );
    assert_eq!(registered_in(&path), BTreeMap::new());
    pass(Duration::from_secs(1)).await;
    assert!(
        cloud.connections() == 1 && !cloud.ended(0) && !held.is_finished(),
        "the socket stays open"
    );
    host.stop().await;
}

/// registered-repositories' "A folder that takes no file": a write of the
/// registered repositories that fails is said in one line for the drive on
/// the connection, naming the account, the drive and why, and stops
/// nothing: the socket stays open and carries the next capacity
/// (no-drive-delays-another-drives-work).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn a_write_of_the_registered_repositories_that_fails_stops_nothing() {
    use std::os::unix::fs::PermissionsExt as _;
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("registered-unwritten");
    let path = host.attach_with(
        "acct-1",
        &cloud.origin(),
        &[("drv-a", Some("atlas"))],
        toml::Table::new(),
    );
    let folder = path.parent().expect("the account's folder").to_path_buf();
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o555))
        .expect("a folder that takes no file");
    let written = files_under(&host.root);
    cloud.greet(vec![
        registered_frame("drv-a", &["madswan/tools"]),
        registered_frame("drv-a", &["madswan/tools"]),
    ]);
    let (mut capacities, follow) = read_once(running(1));
    let (_, held) = host.hold("acct-1", follow);
    until("the socket", Duration::from_secs(5), || {
        cloud.texts().first().cloned()
    })
    .await;
    host.read_all(&cloud).await;
    let unkept: Vec<String> = host
        .said_of("acct-1")
        .into_iter()
        .filter(|line| line.contains("are not kept"))
        .collect();
    assert_eq!(unkept.len(), 1, "{:?}", host.said());
    assert!(
        starts_with_its_time(&unkept[0])
            && unkept[0].contains("drv-a")
            && unkept[0].contains(&path.display().to_string()),
        "{unkept:?}"
    );
    assert_eq!(files_under(&host.root), written, "a file written");

    // The host's room changes, and the socket carries it.
    capacities.read(running(2));
    until("one more capacity", Duration::from_secs(5), || {
        let capacities = names_of(&cloud.texts_of(0))
            .into_iter()
            .filter(|name| name == "v1.Capacity")
            .count();
        (capacities == 2).then_some(())
    })
    .await;
    assert!(
        cloud.connections() == 1 && !cloud.ended(0) && !held.is_finished(),
        "the socket stays open"
    );
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o755))
        .expect("the account's folder");
    host.stop().await;
}

impl ScratchHost {
    /// A client gives the host `drives`, each with its repositories, as the
    /// `repositories` ask gives them.
    fn give(&self, drives: &[(&str, &[&str])]) {
        self.repositories
            .give(
                drives
                    .iter()
                    .map(|(drive, names)| {
                        (
                            drive.to_string(),
                            names.iter().map(|name| name.to_string()).collect(),
                        )
                    })
                    .collect(),
            )
            .expect("the repositories taken");
    }
}

/// The name of the message of each text frame of `texts`.
fn names_of(texts: &[String]) -> Vec<String> {
    texts
        .iter()
        .map(|text| {
            let value: Value = serde_json::from_str(text).expect("a frame");
            value["name"].as_str().expect("a name").to_string()
        })
        .collect()
}

/// Each `v2.Repositories` of `texts`, each held to version 2's
/// `Repositories.schema.json`, as its id, its drive and its repositories.
fn repositories_of(texts: &[String]) -> Vec<(String, String, Vec<String>)> {
    texts
        .iter()
        .filter(|text| text.contains("\"v2.Repositories\""))
        .map(|text| {
            assert_eq!(
                frame_fails_as(text, "v2", "Repositories"),
                Vec::<String>::new(),
                "{text}"
            );
            let value: Value = serde_json::from_str(text).expect("a frame");
            let names = value["args"]["repositories"]
                .as_array()
                .expect("repositories")
                .iter()
                .map(|name| name.as_str().expect("a name").to_string())
                .collect();
            (
                value["id"].as_str().expect("an id").to_string(),
                value["args"]["drive"]
                    .as_str()
                    .expect("a drive")
                    .to_string(),
                names,
            )
        })
        .collect()
}

/// `repositories_of` without the ids.
fn reported(texts: &[String]) -> Vec<(String, Vec<String>)> {
    repositories_of(texts)
        .into_iter()
        .map(|(_, drive, names)| (drive, names))
        .collect()
}

/// A drive and its repositories, as [`reported`] gives them.
fn report(drive: &str, names: &[&str]) -> (String, Vec<String>) {
    (
        drive.to_string(),
        names.iter().map(|name| name.to_string()).collect(),
    )
}

/// Once the cloud sent `v2.Drives`, each connection sends one
/// `v2.Repositories` for each drive of the account's `host.toml`, in its
/// order, after the capacity: the repositories given, each once, or none,
/// each frame under an id of its own and passing version 2's schema; and a
/// host that was never given repositories sends none
/// (a-connected-host-registers-the-repositories-its-configuration-gives-each-drive).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn each_connection_sends_the_repositories_of_its_host_toml() {
    // Two drives, one given.
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("two-drives");
    let both = [("drv-a", Some("atlas")), ("drv-b", Some("boreas"))];
    host.attach_with("acct-1", &cloud.origin(), &both, toml::Table::new());
    host.give(&[("drv-a", &["boomdrivedev/flume", "boomdrivedev/boom"])]);
    cloud.greet(vec![
        drives_frame(&both),
        registered_frame("drv-a", &["boomdrivedev/flume"]),
    ]);
    let (_capacities, follow) = read_once(running(1));
    let _held = host.hold("acct-1", follow);
    let texts = until_held("two repositories", || {
        let texts = cloud.texts_of(0);
        (texts.len() >= 3).then_some(texts)
    })
    .await;
    assert_eq!(
        names_of(&texts),
        ["v1.Capacity", "v2.Repositories", "v2.Repositories"]
    );
    let sent = repositories_of(&texts);
    assert_eq!(
        reported(&texts),
        [
            report("drv-a", &["boomdrivedev/boom", "boomdrivedev/flume"]),
            report("drv-b", &[]),
        ]
    );
    assert_ne!(sent[0].0, sent[1].0, "each under an id of its own");
    assert_ne!(sent[0].0, read_frame(&texts[0]).0, "an id of its own");
    host.read_all(&cloud).await;
    assert_eq!(cloud.texts_of(0).len(), 3, "{:?}", cloud.texts_of(0));
    host.stop().await;

    // A name given twice goes once.
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("given-twice");
    let atlas = [("drv-a", Some("atlas"))];
    host.attach_with("acct-1", &cloud.origin(), &atlas, toml::Table::new());
    host.give(&[("drv-a", &["boomdrivedev/flume", "boomdrivedev/flume"])]);
    cloud.greet(vec![
        drives_frame(&atlas),
        registered_frame("drv-a", &["boomdrivedev/flume"]),
    ]);
    let (_capacities, follow) = read_once(running(1));
    let _held = host.hold("acct-1", follow);
    let texts = until_held("the repositories", || {
        let texts = cloud.texts_of(0);
        (texts.len() >= 2).then_some(texts)
    })
    .await;
    assert_eq!(reported(&texts), [report("drv-a", &["boomdrivedev/flume"])]);
    host.stop().await;

    // No repositories ever given, and no record of them.
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("never-given");
    host.attach_with("acct-1", &cloud.origin(), &atlas, toml::Table::new());
    cloud.greet(vec![drives_frame(&atlas)]);
    let (_capacities, follow) = read_once(running(1));
    let _held = host.hold("acct-1", follow);
    until_held("the socket", || cloud.texts().first().cloned()).await;
    host.read_all(&cloud).await;
    pass(Duration::from_secs(1)).await;
    assert_eq!(names_of(&cloud.texts_of(0)), ["v1.Capacity"]);
    assert!(host.records.records().is_empty());
    host.stop().await;
}

/// A computer with no runner, whose client never gave repositories, tells
/// its drive those it has a clone of, once the cloud registers them, and on
/// a connection opened again tells them under the id they had
/// (drive-repositories' "A repository registered while the socket is open"
/// and "A connection opened again").
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn a_computer_with_no_runner_tells_the_repositories_it_has() {
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("no-runner");
    let atlas = [("drv-a", Some("atlas"))];
    host.attach_with("acct-1", &cloud.origin(), &atlas, toml::Table::new());
    let clones = host.root.join("clones");
    let bare = clones.join("example/atlas/atlas.git");
    for folder in ["objects", "refs"] {
        std::fs::create_dir_all(bare.join(folder)).expect("a bare repository");
    }
    std::fs::write(bare.join("HEAD"), "ref: refs/heads/main\n").expect("HEAD");
    let accounts = host.accounts.folder.clone();
    flume::host::repositories::finder(
        host.repositories.clone(),
        Arc::new(move || Ok((Some(clones.clone()), accounts.clone()))),
        &host.tasks,
        host.say(),
    );
    cloud.greet(vec![
        drives_frame(&atlas),
        registered_frame("drv-a", &["example/atlas", "example/tools"]),
    ]);
    let world = Arc::new(a_host_and_its_streams());
    let (_changed, _carried) = host.carry(&world);
    let first = until_held("the repositories found", || {
        repositories_of(&cloud.texts_of(0)).first().cloned()
    })
    .await;
    assert_eq!(
        (first.1.clone(), first.2.clone()),
        report("drv-a", &["example/atlas"])
    );
    assert!(host.records.records().is_empty(), "no client gave any");

    cloud.act(Act::Drop);
    let again = until("the repositories again", Duration::from_secs(60), || {
        repositories_of(&cloud.texts_of(1)).first().cloned()
    })
    .await;
    assert_eq!(again, first, "the same list under the same id");
    host.stop().await;
}

/// A cloud that sends no `v2.Drives` reads no frame of version 2, though
/// repositories were given for a drive the account's `host.toml` names and
/// given again while the socket is open: it reads `v1.Capacity` alone
/// (each-tool-offers-only-schema-versions-the-cloud-speaks).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn a_cloud_of_version_one_reads_no_frame_of_version_two() {
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("version-one");
    host.attach_with(
        "acct-1",
        &cloud.origin(),
        &[("drv-a", Some("atlas"))],
        toml::Table::new(),
    );
    host.give(&[("drv-a", &["boomdrivedev/flume"])]);
    let (mut capacities, follow) = read_once(running(1));
    let _held = host.hold("acct-1", follow);
    until_held("the first capacity", || cloud.texts_of(0).first().cloned()).await;
    host.give(&[("drv-a", &["boomdrivedev/flume", "boomdrivedev/boom"])]);
    capacities.read(running(2));
    until_held("the changed capacity", || {
        (cloud.texts_of(0).len() >= 2).then_some(())
    })
    .await;
    pass(Duration::from_secs(5)).await;
    assert_eq!(names_of(&cloud.texts_of(0)), ["v1.Capacity", "v1.Capacity"]);
    host.stop().await;
}

/// Waits until the stand-in's first connection has read `count` text
/// frames, with tokio's clock held still ([`until_held`]), then gives the
/// repositories of those after the first `after`, once the host has read
/// every frame since and sent no more.
async fn reported_after(
    host: &ScratchHost,
    cloud: &StandIn,
    after: usize,
    count: usize,
) -> Vec<(String, Vec<String>)> {
    until_held("the repositories", || {
        (cloud.texts_of(0).len() >= count).then_some(())
    })
    .await;
    host.read_all(cloud).await;
    pass(Duration::from_secs(1)).await;
    let texts = cloud.texts_of(0);
    assert_eq!(texts.len(), count, "{texts:?}");
    reported(&texts[after..])
}

/// While a connection is open, each change of the repositories given, and
/// each `v2.Drives`, alone or with the `v8.Drives` after it, that makes the
/// account's `host.toml` name another drive, sends one `v2.Repositories` for each drive whose repositories
/// differ from those last sent on it, and none for any other; the same ask
/// again sends nothing
/// (a-connected-host-registers-the-repositories-its-configuration-gives-each-drive).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn the_repositories_go_again_at_each_change() {
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("each-change");
    let first = [("drv-a", Some("atlas")), ("drv-c", Some("ceres"))];
    host.attach_with("acct-1", &cloud.origin(), &first, toml::Table::new());
    host.give(&[
        ("drv-a", &["boomdrivedev/flume"]),
        ("drv-b", &["boomdrivedev/boom"]),
    ]);
    cloud.greet(vec![
        drives_frame(&first),
        registered_frame("drv-a", &["boomdrivedev/flume"]),
    ]);
    let (_capacities, follow) = read_once(running(1));
    let _held = host.hold("acct-1", follow);
    assert_eq!(
        reported_after(&host, &cloud, 1, 3).await,
        [
            report("drv-a", &["boomdrivedev/flume"]),
            report("drv-c", &[])
        ]
    );

    // A repository added.
    host.give(&[
        ("drv-a", &["boomdrivedev/flume", "boomdrivedev/weir"]),
        ("drv-b", &["boomdrivedev/boom"]),
    ]);
    assert_eq!(
        reported_after(&host, &cloud, 3, 4).await,
        [report(
            "drv-a",
            &["boomdrivedev/flume", "boomdrivedev/weir"]
        )]
    );

    // A drive made on the page, whose repositories were given before.
    cloud.act(Act::Send(drives_frame(&[
        ("drv-a", Some("atlas")),
        ("drv-b", Some("boreas")),
        ("drv-c", Some("ceres")),
    ])));
    cloud.act(Act::Send(registered_frame("drv-b", &["boomdrivedev/boom"])));
    assert_eq!(
        reported_after(&host, &cloud, 4, 5).await,
        [report("drv-b", &["boomdrivedev/boom"])]
    );

    // A drive the client no longer gives.
    host.give(&[("drv-b", &["boomdrivedev/boom"])]);
    assert_eq!(
        reported_after(&host, &cloud, 5, 6).await,
        [report("drv-a", &[])]
    );

    // The same ask again.
    host.give(&[("drv-b", &["boomdrivedev/boom"])]);
    assert_eq!(reported_after(&host, &cloud, 6, 6).await, []);

    // A drive made on the page, with its stores, whose repositories were
    // given before.
    host.give(&[
        ("drv-b", &["boomdrivedev/boom"]),
        ("drv-d", &["boomdrivedev/timber"]),
    ]);
    assert_eq!(reported_after(&host, &cloud, 6, 6).await, []);
    cloud.act(Act::Send(drives_frame(&[
        ("drv-a", Some("atlas")),
        ("drv-b", Some("boreas")),
        ("drv-c", Some("ceres")),
        ("drv-d", Some("dione")),
    ])));
    cloud.act(Act::Send(stores_frame(&[
        ("drv-a", "atlas", &["flume"]),
        ("drv-b", "boreas", &["flume"]),
        ("drv-c", "ceres", &["flume"]),
        ("drv-d", "dione", &["flume"]),
    ])));
    assert_eq!(
        reported_after(&host, &cloud, 6, 7).await,
        [report("drv-d", &["boomdrivedev/timber"])]
    );
    host.stop().await;
}

/// A drive's repositories go only on the socket of the account whose
/// `host.toml` names the drive, and a drive that no `host.toml` names gets
/// none, over `carry` as flume host's resident runs it
/// (a-connected-host-registers-the-repositories-its-configuration-gives-each-drive).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn a_drives_repositories_go_only_to_its_account() {
    let world = Arc::new(a_host_and_its_streams());
    let (one, two) = (StandIn::start().await, StandIn::start().await);
    let host = ScratchHost::new("only-its-account");
    let a = [("drv-a", Some("atlas"))];
    let b = [("drv-b", Some("boreas"))];
    host.attach_with("acct-1", &one.origin(), &a, toml::Table::new());
    host.attach_with("acct-2", &two.origin(), &b, toml::Table::new());
    host.give(&[
        ("drv-a", &["boomdrivedev/flume"]),
        ("drv-b", &["boomdrivedev/boom"]),
        ("drv-c", &["boomdrivedev/weir"]),
    ]);
    one.greet(vec![
        drives_frame(&a),
        registered_frame("drv-a", &["boomdrivedev/flume"]),
    ]);
    two.greet(vec![
        drives_frame(&b),
        registered_frame("drv-b", &["boomdrivedev/boom"]),
    ]);
    let (_changed, _carried) = host.carry(&world);
    for (cloud, drive, name) in [
        (&one, "drv-a", "boomdrivedev/flume"),
        (&two, "drv-b", "boomdrivedev/boom"),
    ] {
        until_held("the repositories", || {
            (cloud.texts_of(0).len() >= 2).then_some(())
        })
        .await;
        host.read_all(cloud).await;
        pass(Duration::from_secs(1)).await;
        let texts = cloud.texts_of(0);
        assert_eq!(names_of(&texts), ["v1.Capacity", "v2.Repositories"]);
        assert_eq!(reported(&texts), [report(drive, &[name])], "{drive}");
    }
    let every: Vec<String> = [&one, &two]
        .iter()
        .flat_map(|cloud| cloud.texts())
        .map(|(_, _, text)| text)
        .collect();
    assert_eq!(reported(&every).len(), 2, "{every:?}");
    assert!(
        every.iter().all(|text| !text.contains("drv-c")),
        "a frame names drv-c: {every:?}"
    );
    host.stop().await;
}

/// The repositories a client gave before flume host stopped go on the
/// first connection after it starts again, from the holder its resident
/// makes over the computer's own store at its start
/// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn the_repositories_given_before_a_restart_go_on_the_first_connection() {
    let world = Arc::new(a_host_and_its_streams());
    let cloud = StandIn::start().await;
    let mut host = ScratchHost::new("restart");
    let a = [("drv-a", Some("atlas"))];
    host.attach_with("acct-1", &cloud.origin(), &a, toml::Table::new());
    host.give(&[("drv-a", &["boomdrivedev/flume"])]);
    // flume host stops, and starts again: its holder made again over the
    // computer's own store, as its resident makes it at its start.
    let (again, unread) = Repositories::over(host.records.clone());
    assert_eq!(unread, None);
    host.repositories = Arc::new(again);
    cloud.greet(vec![
        drives_frame(&a),
        registered_frame("drv-a", &["boomdrivedev/flume"]),
    ]);
    let (_changed, _carried) = host.carry(&world);
    let texts = until_held("the repositories", || {
        let texts = cloud.texts_of(0);
        (texts.len() >= 2).then_some(texts)
    })
    .await;
    assert_eq!(reported(&texts), [report("drv-a", &["boomdrivedev/flume"])]);
    host.stop().await;
}

/// A text frame of the cloud's, `v4.Spoken` naming `versions`, in their
/// order.
fn spoken_frame(versions: &[i64]) -> Message {
    let frame = serde_json::json!({
        "id": uuid::Uuid::new_v4().to_string(),
        "name": "v4.Spoken",
        "args": { "versions": versions },
    });
    Message::text(frame.to_string())
}

/// The drive `atlas`, as a `host.toml` names it.
const ATLAS: [(&str, Option<&str>); 1] = [("atlas", Some("atlas"))];

/// A full host, bounded at 4 and running `running`, whose stream `default`
/// waits on the stage of the place numbered 1, of `atlas`, short of the
/// host's room.
fn waits_on_atlas(running: u32) -> HostCapacity {
    let mut capacity = self::running(running);
    capacity.streams[0].waiting = vec![waiting_stage(
        1,
        "atlas",
        RoomWanted::Host { bound: Some(4) },
    )];
    capacity
}

impl ScratchHost {
    /// Whether every line that leaves a frame unread left a binary frame
    /// unread, as [`ScratchHost::read_all`] sends: no frame of the cloud's
    /// but those was left unread.
    fn left_only_probes_unread(&self) -> bool {
        self.unread()
            .iter()
            .all(|line| line.contains("it is not text"))
    }
}

/// host-socket's "Versions spoken over a connection", "A cloud that speaks
/// version 4", "A cloud that sends no v4.Spoken", "A v4.Spoken that does
/// not name version 4" and "A frame of version 4 read by its schema": a
/// connection sends the account's `v4.Capacity` only once the cloud named
/// version 4 in a `v4.Spoken` on it, and from then on `v4.Capacity` alone;
/// the versions each `v4.Spoken` names stay spoken for the rest of the
/// connection, and none writes a file
/// (each-tool-offers-only-schema-versions-the-cloud-speaks,
/// flume-hosts-socket-version-4-carries-each-accounts-waiting-stages-and-the-clouds-spoken-versions).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn a_capacity_of_version_four_goes_only_where_the_cloud_spoke_version_four() {
    // Versions spoken over a connection.
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("spoken");
    host.attach_with("acct-1", &cloud.origin(), &ATLAS, toml::Table::new());
    let (mut capacities, follow) = read_once(running(1));
    let _held = host.hold("acct-1", follow);
    until_held("the first capacity", || cloud.texts_of(0).first().cloned()).await;
    let files = files_under(&host.root);
    cloud.act(Act::Send(spoken_frame(&[1, 2, 3])));
    host.read_all(&cloud).await;
    assert_eq!(names_of(&cloud.texts_of(0)), ["v1.Capacity"]);
    cloud.act(Act::Send(spoken_frame(&[1, 2, 3, 4])));
    until_held("the first v4.Capacity", || {
        (cloud.texts_of(0).len() >= 2).then_some(())
    })
    .await;
    assert_eq!(names_of(&cloud.texts_of(0)), ["v1.Capacity", "v4.Capacity"]);
    cloud.act(Act::Send(spoken_frame(&[1, 2, 3])));
    host.read_all(&cloud).await;
    // An agent starts.
    capacities.read(running(2));
    until_held("the start's v4.Capacity", || {
        (cloud.texts_of(0).len() >= 3).then_some(())
    })
    .await;
    host.read_all(&cloud).await;
    assert_eq!(
        names_of(&cloud.texts_of(0)),
        ["v1.Capacity", "v4.Capacity", "v4.Capacity"]
    );
    assert!(host.left_only_probes_unread(), "{:?}", host.unread());
    assert_eq!(files_under(&host.root), files, "a file written");
    host.stop().await;

    // A cloud that speaks version 4, each frame of version 4 read by its
    // schema.
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("speaks-four");
    host.attach_with("acct-1", &cloud.origin(), &ATLAS, toml::Table::new());
    cloud.greet(vec![drives_frame(&ATLAS), spoken_frame(&[1, 2, 3, 4])]);
    let (mut capacities, follow) = read_once(running(1));
    let _held = host.hold("acct-1", follow);
    until_held("the v4.Capacity", || {
        (cloud.texts_of(0).len() >= 2).then_some(())
    })
    .await;
    // An agent starts.
    capacities.read(running(2));
    until_held("the start's v4.Capacity", || {
        (cloud.texts_of(0).len() >= 3).then_some(())
    })
    .await;
    host.read_all(&cloud).await;
    let texts = cloud.texts_of(0);
    assert_eq!(
        names_of(&texts),
        ["v1.Capacity", "v4.Capacity", "v4.Capacity"]
    );
    for text in &texts[1..] {
        assert_eq!(
            frame_fails_as(text, "v4", "Capacity"),
            Vec::<String>::new(),
            "{text}"
        );
    }
    let running_of = |text: &str| -> Value {
        serde_json::from_str::<Value>(text).expect("a frame")["args"]["running"].clone()
    };
    assert_eq!(
        (running_of(&texts[1]), running_of(&texts[2])),
        (1.into(), 2.into()),
        "the capacities before and after the start"
    );
    host.stop().await;

    // A cloud that sends no v4.Spoken, while a stage of the account waits.
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("no-spoken");
    host.attach_with("acct-1", &cloud.origin(), &ATLAS, toml::Table::new());
    cloud.greet(vec![
        drives_frame(&ATLAS),
        registered_frame("atlas", &["boomdrivedev/flume"]),
    ]);
    let (mut capacities, follow) = read_once(waits_on_atlas(4));
    let _held = host.hold("acct-1", follow);
    until_held("the first capacity", || cloud.texts_of(0).first().cloned()).await;
    host.read_all(&cloud).await;
    // The host's room changes once.
    capacities.read(waits_on_atlas(3));
    until_held("the changed capacity", || {
        (cloud.texts_of(0).len() >= 2).then_some(())
    })
    .await;
    host.read_all(&cloud).await;
    assert_eq!(names_of(&cloud.texts_of(0)), ["v1.Capacity", "v1.Capacity"]);
    host.stop().await;

    // A v4.Spoken that does not name version 4.
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("spoken-three");
    host.attach_with("acct-1", &cloud.origin(), &ATLAS, toml::Table::new());
    cloud.greet(vec![spoken_frame(&[1, 2, 3])]);
    let (mut capacities, follow) = read_once(waits_on_atlas(4));
    let _held = host.hold("acct-1", follow);
    until_held("the first capacity", || cloud.texts_of(0).first().cloned()).await;
    host.read_all(&cloud).await;
    capacities.read(waits_on_atlas(3));
    until_held("the changed capacity", || {
        (cloud.texts_of(0).len() >= 2).then_some(())
    })
    .await;
    host.read_all(&cloud).await;
    assert_eq!(names_of(&cloud.texts_of(0)), ["v1.Capacity", "v1.Capacity"]);
    assert!(host.left_only_probes_unread(), "{:?}", host.unread());
    host.stop().await;
}

/// Each `v4.Capacity` of `texts`, held to version 4's
/// `Capacity.schema.json`, as its id and its args.
fn listed_of(texts: &[String]) -> Vec<(String, Value)> {
    texts
        .iter()
        .filter(|text| text.contains("\"v4.Capacity\""))
        .map(|text| {
            assert_eq!(
                frame_fails_as(text, "v4", "Capacity"),
                Vec::<String>::new(),
                "{text}"
            );
            let value: Value = serde_json::from_str(text).expect("a frame");
            (
                value["id"].as_str().expect("an id").to_string(),
                value["args"].clone(),
            )
        })
        .collect()
}

/// host-socket's "A stage of the account starts" and "A stage of another
/// drive comes to wait behind": where the cloud spoke version 4, each
/// reading that changes the account's `v4.Capacity` sends it once under a
/// new id, one that does not change it sends nothing, and one that leaves
/// stages out is said in one line that starts with its time
/// (flume-host-holds-a-socket-for-each-attached-account-and-sends-each-change-of-its-capacity-once,
/// each-line-of-flume-host-about-the-cloud-starts-with-its-utc-time).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn the_accounts_capacity_of_version_four_goes_again_once_on_each_change() {
    // A stage of the account starts.
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("four-starts");
    host.attach_with("acct-1", &cloud.origin(), &ATLAS, toml::Table::new());
    cloud.greet(vec![spoken_frame(&[1, 2, 3, 4])]);
    let (mut capacities, follow) = read_once(waiting_in_work(vec![
        waiting_stage(1, "atlas", RoomWanted::Host { bound: Some(2) }),
        waiting_stage(2, "atlas", RoomWanted::Host { bound: Some(2) }),
    ]));
    let _held = host.hold("acct-1", follow);
    until_held("the v4.Capacity", || {
        (cloud.texts_of(0).len() >= 2).then_some(())
    })
    .await;
    // Room frees for the first.
    capacities.read(waiting_in_work(vec![waiting_stage(
        2,
        "atlas",
        RoomWanted::Host { bound: Some(2) },
    )]));
    until_held("one more v4.Capacity", || {
        (cloud.texts_of(0).len() >= 3).then_some(())
    })
    .await;
    host.read_all(&cloud).await;
    let listed = listed_of(&cloud.texts_of(0));
    assert_eq!(listed.len(), 2, "{:?}", cloud.texts_of(0));
    assert_ne!(listed[1].0, listed[0].0, "an id not read before");
    assert_eq!(
        lines_of(&listed[1].1, "work"),
        [(format!("{:032x}", 2), 1, "host".to_string())],
        "work's waiting stage"
    );
    host.stop().await;

    // A stage of another drive comes to wait behind.
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("four-behind");
    host.attach_with("acct-1", &cloud.origin(), &ATLAS, toml::Table::new());
    cloud.greet(vec![spoken_frame(&[1, 2, 3, 4])]);
    let (mut capacities, follow) = read_once(waiting_in_work(vec![waiting_stage(
        1,
        "atlas",
        RoomWanted::Host { bound: Some(2) },
    )]));
    let _held = host.hold("acct-1", follow);
    until_held("the v4.Capacity", || {
        (cloud.texts_of(0).len() >= 2).then_some(())
    })
    .await;
    assert_eq!(
        capacities.read(waiting_in_work(vec![
            waiting_stage(1, "atlas", RoomWanted::Host { bound: Some(2) }),
            waiting_stage(2, "boreas", RoomWanted::Host { bound: Some(2) }),
        ])),
        Some(vec![]),
        "the reading goes"
    );
    host.read_all(&cloud).await;
    pass(Duration::from_secs(1)).await;
    assert_eq!(
        names_of(&cloud.texts_of(0)),
        ["v1.Capacity", "v4.Capacity"],
        "a frame for another drive's stage"
    );

    // Sixty-six stages of the account wait: the capacity goes, and one line
    // says what it left out.
    capacities.read(waiting_in_work(
        (1..=66)
            .map(|at| waiting_stage(at, "atlas", RoomWanted::Host { bound: Some(2) }))
            .collect(),
    ));
    until_held("the v4.Capacity of 66 stages", || {
        (cloud.texts_of(0).len() >= 3).then_some(())
    })
    .await;
    let said: Vec<String> = host
        .said_of("acct-1")
        .into_iter()
        .filter(|line| line.contains("leaves out"))
        .collect();
    assert!(
        said.len() == 1
            && starts_with_its_time(&said[0])
            && said[0].contains("2 of its stages waiting in the stream work"),
        "{said:?}"
    );
    host.stop().await;
}

/// host-socket's "A reconnect with no change" and "A reconnect after a
/// change": at the `v4.Spoken` of a connection opened again, the account's
/// whole `v4.Capacity` goes, under the id it was last sent with where its
/// waiting stages did not change while the socket was closed, and under a
/// new id where they did
/// (flume-host-keeps-its-socket-alive-with-websocket-pings).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn after_a_reconnect_the_accounts_capacity_of_version_four_goes_again_whole() {
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("four-reconnect");
    host.attach_with("acct-1", &cloud.origin(), &ATLAS, toml::Table::new());
    cloud.greet(vec![spoken_frame(&[1, 2, 3, 4])]);
    let (mut capacities, follow) = read_once(waiting_in_work(vec![waiting_stage(
        1,
        "atlas",
        RoomWanted::Host { bound: Some(2) },
    )]));
    let _held = host.hold("acct-1", follow);
    let first = until("the v4.Capacity", Duration::from_secs(5), || {
        listed_of(&cloud.texts_of(0)).first().cloned()
    })
    .await;

    // A reconnect with no change.
    cloud.act(Act::Drop);
    let again = until(
        "the v4.Capacity of the next socket",
        Duration::from_secs(5),
        || listed_of(&cloud.texts_of(1)).first().cloned(),
    )
    .await;
    assert_eq!(again, first, "the capacity last sent, under the same id");

    // A reconnect after a change: a stage of the account comes to wait
    // while the socket is closed.
    cloud.act(Act::Drop);
    until("the drop said", Duration::from_secs(5), || {
        (host
            .said_of("acct-1")
            .iter()
            .filter(|line| line.contains("dropped"))
            .count()
            >= 2)
            .then_some(())
    })
    .await;
    capacities.read(waiting_in_work(vec![
        waiting_stage(1, "atlas", RoomWanted::Host { bound: Some(2) }),
        waiting_stage(2, "atlas", RoomWanted::Host { bound: Some(2) }),
    ]));
    let changed = until(
        "the v4.Capacity of the third socket",
        Duration::from_secs(5),
        || listed_of(&cloud.texts_of(2)).first().cloned(),
    )
    .await;
    assert_ne!(changed.0, first.0, "a new id");
    assert_eq!(
        lines_of(&changed.1, "work"),
        [
            (format!("{:032x}", 1), 1, "host".to_string()),
            (format!("{:032x}", 2), 2, "host".to_string()),
        ],
        "work's waiting stages"
    );
    host.read_all(&cloud).await;
    assert_eq!(
        names_of(&cloud.texts_of(2)),
        ["v1.Capacity", "v4.Capacity"],
        "the third socket's frames"
    );
    host.stop().await;
}

/// The id of a follow of the tests: a lowercase UUID of version 4.
const FOLLOW_A: &str = "4f1c2a9e-8b3d-4c5e-9a7f-1b2c3d4e5f60";
/// The id of another follow of the tests.
const FOLLOW_B: &str = "5a2d3b0f-9c4e-4d6f-8b80-2c3d4e5f6071";

/// A follow on `stable` of `id`, reading each of `repositories` with its
/// one package, as `v7.DriveFollows` gives it.
fn told_follow(id: &str, repositories: &[&str]) -> Value {
    let repositories: Vec<Value> = repositories
        .iter()
        .map(|name| serde_json::json!({ "name": name, "packages": [format!("pkg:github/{name}")] }))
        .collect();
    serde_json::json!({ "id": id, "channel": "stable", "repositories": repositories })
}

/// The same follow, as the seams carry it.
fn seam_follow(id: &str, repositories: &[&str]) -> Follow {
    Follow {
        id: id.into(),
        channel: "stable".into(),
        repositories: repositories
            .iter()
            .map(|name| FollowedRepository {
                name: (*name).into(),
                packages: vec![format!("pkg:github/{name}")],
            })
            .collect(),
    }
}

/// A text frame of the cloud's, `v7.DriveFollows` naming `drive` with
/// `follows`, in their order.
fn follows_frame(drive: &str, follows: Vec<Value>) -> Message {
    let frame = serde_json::json!({
        "id": uuid::Uuid::new_v4().to_string(),
        "name": "v7.DriveFollows",
        "args": { "drive": drive, "follows": follows },
    });
    Message::text(frame.to_string())
}

impl ScratchHost {
    /// Hands the keeper of the drives' follows the follows of `drive`, as
    /// the socket of `acct-1` heard them.
    fn hand(&self, drive: &str, follows: Vec<Follow>) {
        self.keeper().hand("acct-1", drive, follows);
    }

    /// The lines said of the follows of `drive`.
    fn follows_said(&self, drive: &str) -> Vec<String> {
        let named = format!("the follows of the drive {drive} ");
        self.said()
            .into_iter()
            .filter(|line| line.contains(&named))
            .collect()
    }

    /// The lines that say a recording of the follows of `drive`.
    fn recordings(&self, drive: &str) -> Vec<String> {
        self.follows_said(drive)
            .into_iter()
            .filter(|line| line.contains("are recorded"))
            .collect()
    }

    /// The lines that say a failed recording of the follows of `drive`.
    fn failures(&self, drive: &str) -> Vec<String> {
        self.follows_said(drive)
            .into_iter()
            .filter(|line| line.contains("are not recorded"))
            .collect()
    }
}

/// host-socket's "Follows that do not read, and follows of version 6": a
/// `v7.DriveFollows` its schema refuses and a `v6.DriveFollows`, which the
/// cloud sends no more, are each left unread in one line naming the
/// account and the check, the socket stays open, and the inbox is asked
/// once, of the follow of the `v7.DriveFollows` that reads.
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn follows_that_do_not_read_are_left_unread() {
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("follows-unread");
    host.runs_sources_of(&["atlas"]);
    host.attach_with(
        "acct-1",
        &cloud.origin(),
        &[("atlas", Some("atlas"))],
        toml::Table::new(),
    );
    let six = serde_json::json!({
        "id": "frame-6",
        "name": "v6.DriveFollows",
        "args": {
            "drive": "atlas",
            "follows": [{ "id": FOLLOW_A, "followed": "boreas", "channel": "stable" }],
        },
    });
    cloud.greet(vec![
        follows_frame("atlas", vec![told_follow("FOLLOW-1", &["madswan/web"])]),
        Message::text(six.to_string()),
        follows_frame("atlas", vec![told_follow(FOLLOW_A, &["madswan/web"])]),
    ]);
    let (_capacities, follow) = read_once(running(1));
    let (_, held) = host.hold("acct-1", follow);
    until("the socket", Duration::from_secs(5), || {
        cloud.texts().first().cloned()
    })
    .await;
    host.read_all(&cloud).await;
    let unread = host.unread();
    assert_eq!(unread.len(), 3, "the two frames and read_all's: {unread:?}");
    assert!(
        unread[..2]
            .iter()
            .all(|line| line.contains("the account acct-1") && starts_with_its_time(line)),
        "{unread:?}"
    );
    assert!(
        unread[0].contains("`v7.DriveFollows` is not of its schema: /follows/0/id fails `pattern`"),
        "{unread:?}"
    );
    assert!(
        unread[1].contains("v6.DriveFollows") && unread[1].contains("takes only"),
        "{unread:?}"
    );
    until_held("the inbox's ask", || {
        (!host.recordings("atlas").is_empty()).then_some(())
    })
    .await;
    assert_eq!(
        host.inbox.asks(),
        [(
            "atlas".to_string(),
            vec![seam_follow(FOLLOW_A, &["madswan/web"])]
        )]
    );
    pass(Duration::from_secs(1)).await;
    assert!(
        cloud.connections() == 1 && !cloud.ended(0) && !held.is_finished(),
        "the socket stays open"
    );
    host.stop().await;
}

/// standing-follows' "A drive the file does not name": the follows of a
/// drive that the account's `host.toml` does not name are handed nowhere,
/// whatever `[host] sources` names, said in one line naming the account
/// and the drive, and the socket stays open.
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn the_follows_of_a_drive_host_toml_does_not_name_are_kept_nowhere() {
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("follows-unnamed");
    host.runs_sources_of(&["drv-x"]);
    host.attach_with(
        "acct-1",
        &cloud.origin(),
        &[("atlas", Some("atlas"))],
        toml::Table::new(),
    );
    cloud.greet(vec![
        follows_frame("drv-x", vec![told_follow(FOLLOW_A, &["madswan/web"])]),
        follows_frame("drv-x", vec![told_follow(FOLLOW_B, &["madswan/api"])]),
    ]);
    let (_capacities, follow) = read_once(running(1));
    let (_, held) = host.hold("acct-1", follow);
    until("the socket", Duration::from_secs(5), || {
        cloud.texts().first().cloned()
    })
    .await;
    host.read_all(&cloud).await;
    let unnamed: Vec<String> = host
        .said_of("acct-1")
        .into_iter()
        .filter(|line| line.contains("drv-x"))
        .collect();
    assert_eq!(unnamed.len(), 1, "{:?}", host.said());
    assert!(
        starts_with_its_time(&unnamed[0]) && unnamed[0].contains("does not name"),
        "{unnamed:?}"
    );
    pass(Duration::from_secs(1)).await;
    assert_eq!(host.inbox.asks(), vec![], "the inbox was asked");
    assert!(
        cloud.connections() == 1 && !cloud.ended(0) && !held.is_finished(),
        "the socket stays open"
    );
    host.stop().await;
}

/// standing-follows' "A drive the host runs the sources of" and "A drive
/// whose sources another host runs": the inbox is asked of the follows of
/// the drive that `[host] sources` names, each follow with its id, its
/// channel, its repository and its package, and not of the drive it does
/// not name, of which nothing is said; no file of the host is written.
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn a_drives_follows_go_to_the_inbox_of_the_host_that_runs_its_sources() {
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("follows-sources");
    host.runs_sources_of(&["atlas"]);
    host.attach_with(
        "acct-1",
        &cloud.origin(),
        &[("atlas", Some("atlas")), ("boreas", Some("boreas"))],
        toml::Table::new(),
    );
    let written = files_under(&host.root);
    cloud.greet(vec![
        follows_frame("boreas", vec![told_follow(FOLLOW_B, &["madswan/api"])]),
        follows_frame("atlas", vec![told_follow(FOLLOW_A, &["madswan/web"])]),
    ]);
    let (_capacities, follow) = read_once(running(1));
    let (_, _held) = host.hold("acct-1", follow);
    until("the socket", Duration::from_secs(5), || {
        cloud.texts().first().cloned()
    })
    .await;
    host.read_all(&cloud).await;
    // boreas's set came first, so the recording of atlas's comes after
    // boreas's is passed over.
    until_held("atlas's recording", || {
        (!host.recordings("atlas").is_empty()).then_some(())
    })
    .await;
    assert_eq!(
        host.inbox.asks(),
        [(
            "atlas".to_string(),
            vec![Follow {
                id: FOLLOW_A.into(),
                channel: "stable".into(),
                repositories: vec![FollowedRepository {
                    name: "madswan/web".into(),
                    packages: vec!["pkg:github/madswan/web".into()],
                }],
            }]
        )]
    );
    assert!(
        host.said().iter().all(|line| !line.contains("boreas")),
        "a line names boreas: {:?}",
        host.said()
    );
    assert_eq!(files_under(&host.root), written, "a file written");
    host.stop().await;
}

/// standing-follows' "A recording that holds": while the inbox holds its
/// ask, the socket reads on, keeping a drive's registered repositories,
/// and the ask then ends recorded.
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn the_socket_reads_on_while_the_inbox_records() {
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("follows-reads-on");
    host.runs_sources_of(&["atlas"]);
    let path = host.attach_with(
        "acct-1",
        &cloud.origin(),
        &[("atlas", Some("atlas"))],
        toml::Table::new(),
    );
    host.inbox.hold("atlas");
    cloud.greet(vec![follows_frame(
        "atlas",
        vec![told_follow(FOLLOW_A, &["madswan/web"])],
    )]);
    let (_capacities, follow) = read_once(running(1));
    let (_, _held) = host.hold("acct-1", follow);
    until_held("the held ask", || {
        (host.inbox.waiting("atlas") == 1).then_some(())
    })
    .await;
    cloud.act(Act::Send(registered_frame("atlas", &["madswan/tools"])));
    let tools = registry(&[("atlas", &["madswan/tools"])]);
    until_held("the repositories read", || {
        (registered_in(&path) == tools).then_some(())
    })
    .await;
    assert_eq!(host.inbox.waiting("atlas"), 1, "the ask is held still");
    host.inbox.let_go("atlas");
    until_held("the recording", || {
        (!host.recordings("atlas").is_empty()).then_some(())
    })
    .await;
    host.stop().await;
}

/// standing-follows' "Three sets while one records": the sets that come
/// while a drive's recording runs wait as the newest alone, so the inbox
/// is asked of the first set and then the third, never the second.
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn the_newest_set_of_a_drive_is_recorded_after_the_one_that_runs() {
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("follows-newest");
    host.runs_sources_of(&["atlas"]);
    host.attach_with(
        "acct-1",
        &cloud.origin(),
        &[("atlas", Some("atlas"))],
        toml::Table::new(),
    );
    host.inbox.hold("atlas");
    cloud.greet(vec![follows_frame(
        "atlas",
        vec![told_follow(FOLLOW_A, &["madswan/web"])],
    )]);
    let (_capacities, follow) = read_once(running(1));
    let (_, _held) = host.hold("acct-1", follow);
    until_held("the held ask", || {
        (host.inbox.waiting("atlas") == 1).then_some(())
    })
    .await;
    cloud.act(Act::Send(follows_frame(
        "atlas",
        vec![told_follow(FOLLOW_A, &["madswan/web"])],
    )));
    cloud.act(Act::Send(follows_frame(
        "atlas",
        vec![
            told_follow(FOLLOW_A, &["madswan/web"]),
            told_follow(FOLLOW_B, &["madswan/api"]),
        ],
    )));
    host.read_all(&cloud).await;
    host.inbox.let_go("atlas");
    until_held("the second recording", || {
        (host.recordings("atlas").len() == 2).then_some(())
    })
    .await;
    assert_eq!(
        host.inbox.asks_of("atlas"),
        [
            vec![seam_follow(FOLLOW_A, &["madswan/web"])],
            vec![
                seam_follow(FOLLOW_A, &["madswan/web"]),
                seam_follow(FOLLOW_B, &["madswan/api"]),
            ],
        ]
    );
    host.stop().await;
}

/// The words the fake inbox refuses with in the tests of a failure.
const HELD: &str = "the store of atlas is held";

/// standing-follows' "A recording, then alike" and "The same failure
/// twice": one line, starting with its time, at a recording, none at an
/// answer alike, one at a failure and none at the same failure again, and
/// one at the recording after it.
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn each_recording_and_each_failure_is_said_once() {
    let host = ScratchHost::new("follows-said");
    host.runs_sources_of(&["atlas"]);
    host.hand("atlas", vec![seam_follow(FOLLOW_A, &["madswan/web"])]);
    until_held("the recording", || {
        (host.recordings("atlas").len() == 1).then_some(())
    })
    .await;
    host.hand("atlas", vec![seam_follow(FOLLOW_A, &["madswan/web"])]);
    until_held("the ask alike", || {
        (host.inbox.asks_of("atlas").len() == 2).then_some(())
    })
    .await;

    host.inbox.refuse_times("atlas", HELD, 2);
    let both = vec![
        seam_follow(FOLLOW_A, &["madswan/web"]),
        seam_follow(FOLLOW_B, &["madswan/api"]),
    ];
    host.hand("atlas", both);
    until_held("the failure", || {
        (host.failures("atlas").len() == 1).then_some(())
    })
    .await;
    pass(Duration::from_secs(61)).await;
    until_held("the second failure", || {
        (host.inbox.asks_of("atlas").len() == 4).then_some(())
    })
    .await;
    pass(Duration::from_secs(121)).await;
    until_held("the recording after the failures", || {
        (host.recordings("atlas").len() == 2).then_some(())
    })
    .await;

    let said = host.follows_said("atlas");
    assert_eq!(said.len(), 3, "{said:?}");
    assert!(
        said.iter().all(|line| starts_with_its_time(line)),
        "{said:?}"
    );
    assert!(
        said[0].contains("are recorded") && said[0].contains("1 follow"),
        "{said:?}"
    );
    assert!(
        said[1].contains("are not recorded") && said[1].contains(HELD),
        "{said:?}"
    );
    assert!(
        said[2].contains("are recorded") && said[2].contains("2 follows"),
        "{said:?}"
    );
    assert_eq!(host.inbox.asks_of("atlas").len(), 5);
    host.stop().await;
}

/// standing-follows' "Tried again after its pause": a recording that
/// fails is tried again 1 minute after the failure, of the same set.
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn a_failed_recording_is_tried_again_after_its_pause() {
    let host = ScratchHost::new("follows-pause");
    host.runs_sources_of(&["atlas"]);
    host.inbox.refuse_times("atlas", HELD, 1);
    let set = vec![seam_follow(FOLLOW_A, &["madswan/web"])];
    host.hand("atlas", set.clone());
    until_held("the failure", || {
        (host.failures("atlas").len() == 1).then_some(())
    })
    .await;
    pass(Duration::from_secs(59)).await;
    assert_eq!(
        host.inbox.asks_of("atlas").len(),
        1,
        "an ask before its pause"
    );
    pass(Duration::from_secs(2)).await;
    until_held("the ask after its pause", || {
        (host.inbox.asks_of("atlas").len() == 2).then_some(())
    })
    .await;
    assert_eq!(host.inbox.asks_of("atlas"), [set.clone(), set]);
    until_held("the recording", || {
        (host.recordings("atlas").len() == 1).then_some(())
    })
    .await;
    host.stop().await;
}

/// standing-follows' "A drive taken out of sources": a drive that
/// `[host] sources` no longer names when its set's turn comes is passed
/// over, its set dropped, and nothing is said of it.
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn a_drive_taken_out_of_sources_is_passed_over() {
    let host = ScratchHost::new("follows-passed-over");
    host.runs_sources_of(&["atlas", "boreas"]);
    host.inbox.hold("atlas");
    host.hand("atlas", vec![seam_follow(FOLLOW_A, &["madswan/web"])]);
    until_held("the held ask", || {
        (host.inbox.waiting("atlas") == 1).then_some(())
    })
    .await;
    host.hand("boreas", vec![seam_follow(FOLLOW_B, &["madswan/api"])]);
    host.runs_sources_of(&["atlas"]);
    // A newer set of atlas, after boreas's, so its ask comes once boreas's
    // turn has passed.
    host.hand(
        "atlas",
        vec![
            seam_follow(FOLLOW_A, &["madswan/web"]),
            seam_follow(FOLLOW_B, &["madswan/api"]),
        ],
    );
    host.inbox.let_go("atlas");
    until_held("atlas's newer set", || {
        (host.inbox.asks_of("atlas").len() == 2).then_some(())
    })
    .await;
    assert_eq!(host.inbox.asks_of("boreas"), Vec::<Vec<Follow>>::new());
    assert!(
        host.said().iter().all(|line| !line.contains("boreas")),
        "a line names boreas: {:?}",
        host.said()
    );
    host.stop().await;
}

/// The set at `version` with each tool of `tools` at its version, as the
/// managed layer's `[set]` reads.
fn a_set(version: &str, tools: &[(&str, &str)]) -> SetVersions {
    SetVersions {
        version: version.into(),
        tools: tools
            .iter()
            .map(|(name, version)| (name.to_string(), version.to_string()))
            .collect(),
    }
}

/// The core gives the host's set as the host gives it: none where the
/// fake host gives none, and the fake host's set where it gives one
/// (flume-reads-the-sets-versions-from-its-managed-layers-set-table,
/// code-outside-a-profile-names-no-tool).
#[test]
fn the_core_gives_the_hosts_set() {
    let world = World::new();
    assert_eq!(world.engine().set_versions(), None, "no set");
    let set = a_set("0.55.4", &[("weir", "0.125.0"), ("boom", "0.38.0")]);
    world.host.set_set_versions(Some(set.clone()));
    assert_eq!(world.engine().set_versions(), Some(set), "the host's set");
}

/// The tools of the host's versions `args`, each its name and its version,
/// in their order.
fn tools_of(args: &Value) -> Vec<(String, String)> {
    args["tools"]
        .as_array()
        .expect("the tools")
        .iter()
        .map(|tool| {
            (
                tool["name"].as_str().expect("a name").to_string(),
                tool["version"].as_str().expect("a version").to_string(),
            )
        })
        .collect()
}

/// `tools` as [`tools_of`] gives them.
fn owned_tools(tools: &[(&str, &str)]) -> Vec<(String, String)> {
    tools
        .iter()
        .map(|(name, version)| (name.to_string(), version.to_string()))
        .collect()
}

/// host-socket's "A host of a set", "A flume installed alone", "A set
/// that names flume" and "A flume with no version of its own": the set's
/// version, or null, and each tool the set names but `flume`, with `flume`
/// at its own version where its package names one, each once and sorted
/// by name, each message passing version 5's schema in its frame
/// (flume-hosts-socket-version-5-carries-the-hosts-set-and-tool-versions,
/// flume-reads-the-sets-versions-from-its-managed-layers-set-table).
#[test]
fn the_hosts_versions_are_the_sets_and_each_tools() {
    let of_a_set = a_set("0.55.4", &[("weir", "0.125.0"), ("boom", "0.38.0")]);
    let names_flume = a_set("0.55.4", &[("flume", "0.1.0")]);
    let unversioned = a_set("0.55.4", &[("flume", "0.51.4"), ("weir", "0.125.0")]);
    for (case, set, own, given, tools) in [
        (
            "a host of a set",
            Some(&of_a_set),
            Some("0.51.4"),
            Value::from("0.55.4"),
            vec![("boom", "0.38.0"), ("flume", "0.51.4"), ("weir", "0.125.0")],
        ),
        (
            "a flume installed alone",
            None,
            Some("0.51.4"),
            Value::Null,
            vec![("flume", "0.51.4")],
        ),
        (
            "a set that names flume",
            Some(&names_flume),
            Some("0.51.4"),
            Value::from("0.55.4"),
            vec![("flume", "0.51.4")],
        ),
        (
            "a flume with no version of its own",
            Some(&unversioned),
            None,
            Value::from("0.55.4"),
            vec![("weir", "0.125.0")],
        ),
    ] {
        let versions = socket::versions(set, own).unwrap_or_else(|| panic!("{case}: none"));
        let frame = socket::versions_frame("v-1", &versions);
        assert_eq!(
            frame_fails_as(&frame, "v5", "Versions"),
            Vec::<String>::new(),
            "{case}: {frame}"
        );
        let args = serde_json::to_value(&versions).expect("the versions");
        assert_eq!(args["set"], given, "{case}");
        assert_eq!(tools_of(&args), owned_tools(&tools), "{case}");
    }
}

/// The host's versions that the channel `follow` holds: their id and their
/// args, none where it holds none.
fn versions_held(
    follow: &watch::Receiver<Option<socket::SentVersions>>,
) -> Option<(String, Value)> {
    follow.borrow().as_ref().map(|sent| {
        assert_eq!(
            frame_fails_as(&sent.frame, "v5", "Versions"),
            Vec::<String>::new(),
            "{}",
            sent.frame
        );
        let value: Value = serde_json::from_str(&sent.frame).expect("a frame");
        assert_eq!(value["id"], sent.id.as_str(), "the frame's id");
        (sent.id.clone(), value["args"].clone())
    })
}

/// The task flume host's resident starts reads the host's set with the
/// capacity at each reading, and forms the host's versions into a channel
/// of their own: at the first reading, again under a new id after the
/// set changes and a settle, and under the same id after a settle that
/// changes no version
/// (flume-hosts-socket-version-5-carries-the-hosts-set-and-tool-versions,
/// residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn the_resident_reads_the_hosts_versions_at_each_change() {
    let world = Arc::new(a_host_and_its_streams());
    world
        .host
        .set_set_versions(Some(a_set("0.55.4", &[("weir", "0.125.0")])));
    let host = ScratchHost::new("versions");
    let (changed, _carried, follow) = host.carry_as(&world, Some("0.51.4"));
    let (first, args) = until("the first versions", Duration::from_secs(5), || {
        versions_held(&follow)
    })
    .await;
    assert_eq!(args["set"], "0.55.4");
    assert_eq!(
        tools_of(&args),
        owned_tools(&[("flume", "0.51.4"), ("weir", "0.125.0")])
    );

    world
        .host
        .set_set_versions(Some(a_set("0.56.0", &[("weir", "0.126.0")])));
    settle(&changed);
    let (moved, args) = until(
        "the versions after the set moved",
        Duration::from_secs(5),
        || versions_held(&follow).filter(|(id, _)| *id != first),
    )
    .await;
    assert_eq!(args["set"], "0.56.0");
    assert_eq!(
        tools_of(&args),
        owned_tools(&[("flume", "0.51.4"), ("weir", "0.126.0")])
    );

    let mut watching = follow.clone();
    watching.borrow_and_update();
    settle(&changed);
    pass(Duration::from_secs(5)).await;
    assert!(
        !watching.has_changed().expect("the channel stands"),
        "the channel moved for a settle that changes no version"
    );
    assert_eq!(
        versions_held(&follow).map(|(id, _)| id),
        Some(moved),
        "the same id"
    );
    host.stop().await;
}

/// The channel of the host's versions formed once of `set` and flume's own
/// version `own`.
fn versions_once(
    set: Option<&SetVersions>,
    own: Option<&str>,
) -> (
    socket::HostVersions,
    watch::Receiver<Option<socket::SentVersions>>,
) {
    let mut versions = socket::HostVersions::of(own.map(str::to_string));
    versions.read(set);
    let follow = versions.follow();
    (versions, follow)
}

/// The set of the tests' hosts: `0.55.4`, with `weir` and `boom`.
fn the_set() -> SetVersions {
    a_set("0.55.4", &[("weir", "0.125.0"), ("boom", "0.38.0")])
}

/// Each `v5.Versions` of `texts`, held to version 5's
/// `Versions.schema.json`, as its id and its args.
fn versions_of(texts: &[String]) -> Vec<(String, Value)> {
    texts
        .iter()
        .filter_map(|text| {
            let value: Value = serde_json::from_str(text).expect("a frame");
            (value["name"] == "v5.Versions").then(|| {
                assert_eq!(
                    frame_fails_as(text, "v5", "Versions"),
                    Vec::<String>::new(),
                    "{text}"
                );
                (
                    value["id"].as_str().expect("an id").to_string(),
                    value["args"].clone(),
                )
            })
        })
        .collect()
}

/// Whether any frame of `texts` is of version 5.
fn any_of_version_five(texts: &[String]) -> bool {
    names_of(texts).iter().any(|name| name.starts_with("v5."))
}

/// host-socket's "A cloud that speaks version 5", "A cloud that does not
/// name version 5", "Version 5 named later on the connection" and "A frame
/// of version 5 read by its schema": a connection sends the host's
/// versions only once the cloud named version 5 in a `v4.Spoken` on it,
/// after the account's `v4.Capacity`, each frame passing version 5's
/// schema (each-tool-offers-only-schema-versions-the-cloud-speaks,
/// flume-hosts-socket-version-5-carries-the-hosts-set-and-tool-versions).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn the_hosts_versions_go_only_where_the_cloud_spoke_version_five() {
    // A cloud that speaks version 5, its frame of version 5 read by its
    // schema.
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("speaks-five");
    host.attach_with("acct-1", &cloud.origin(), &ATLAS, toml::Table::new());
    cloud.greet(vec![drives_frame(&ATLAS), spoken_frame(&[1, 2, 3, 4, 5])]);
    let (_capacities, follow) = read_once(running(1));
    let (_versions, versioned) = versions_once(Some(&the_set()), Some("0.51.4"));
    let _held = host.hold_with("acct-1", follow, versioned);
    until_held("the v5.Versions", || {
        (cloud.texts_of(0).len() >= 3).then_some(())
    })
    .await;
    host.read_all(&cloud).await;
    let texts = cloud.texts_of(0);
    assert_eq!(
        names_of(&texts),
        ["v1.Capacity", "v4.Capacity", "v5.Versions"]
    );
    let sent = versions_of(&texts);
    assert_eq!(sent[0].1["set"], "0.55.4");
    assert_eq!(
        tools_of(&sent[0].1),
        owned_tools(&[("boom", "0.38.0"), ("flume", "0.51.4"), ("weir", "0.125.0")])
    );
    host.stop().await;

    // A cloud that does not name version 5, and the host's versions then
    // change.
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("speaks-four-not-five");
    host.attach_with("acct-1", &cloud.origin(), &ATLAS, toml::Table::new());
    cloud.greet(vec![spoken_frame(&[1, 2, 3, 4])]);
    let (_capacities, follow) = read_once(running(1));
    let (mut versions, versioned) = versions_once(Some(&the_set()), Some("0.51.4"));
    let _held = host.hold_with("acct-1", follow, versioned);
    until_held("the v4.Capacity", || {
        (cloud.texts_of(0).len() >= 2).then_some(())
    })
    .await;
    assert!(versions.read(Some(&a_set("0.56.0", &[("weir", "0.126.0")]))));
    host.read_all(&cloud).await;
    pass(Duration::from_secs(5)).await;
    host.read_all(&cloud).await;
    let texts = cloud.texts_of(0);
    assert_eq!(names_of(&texts), ["v1.Capacity", "v4.Capacity"]);
    assert!(!any_of_version_five(&texts), "{texts:?}");
    host.stop().await;

    // Version 5 named later on the connection.
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("five-later");
    host.attach_with("acct-1", &cloud.origin(), &ATLAS, toml::Table::new());
    cloud.greet(vec![spoken_frame(&[1, 2, 3, 4])]);
    let (_capacities, follow) = read_once(running(1));
    let (_versions, versioned) = versions_once(Some(&the_set()), Some("0.51.4"));
    let _held = host.hold_with("acct-1", follow, versioned);
    until_held("the v4.Capacity", || {
        (cloud.texts_of(0).len() >= 2).then_some(())
    })
    .await;
    host.read_all(&cloud).await;
    assert!(!any_of_version_five(&cloud.texts_of(0)));
    cloud.act(Act::Send(spoken_frame(&[1, 2, 3, 4, 5])));
    until_held("the v5.Versions", || {
        (!versions_of(&cloud.texts_of(0)).is_empty()).then_some(())
    })
    .await;
    cloud.act(Act::Send(spoken_frame(&[1, 2, 3, 4, 5])));
    host.read_all(&cloud).await;
    assert_eq!(
        names_of(&cloud.texts_of(0)),
        ["v1.Capacity", "v4.Capacity", "v5.Versions"],
        "one v5.Versions alone, after the second v4.Spoken"
    );
    host.stop().await;
}

/// host-socket's "No version and no set": a flume whose package names no
/// version, on a host whose configuration gives no `[set]`, has no tool to
/// name, so no `v5.Versions` goes, since version 5 carries at least one;
/// the first reading that gives a tool to name sends the host's versions
/// (flume-hosts-socket-version-5-carries-the-hosts-set-and-tool-versions,
/// each-machine-tells-the-cloud-its-sets-version-and-each-tools).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn no_versions_go_where_flume_host_has_no_tool_to_name() {
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("no-tool");
    host.attach_with("acct-1", &cloud.origin(), &ATLAS, toml::Table::new());
    cloud.greet(vec![spoken_frame(&[1, 2, 3, 4, 5])]);
    let (_capacities, follow) = read_once(running(1));
    let (mut versions, versioned) = versions_once(None, None);
    let _held = host.hold_with("acct-1", follow, versioned);
    until_held("the v4.Capacity", || {
        (cloud.texts_of(0).len() >= 2).then_some(())
    })
    .await;
    host.read_all(&cloud).await;
    let texts = cloud.texts_of(0);
    assert_eq!(names_of(&texts), ["v1.Capacity", "v4.Capacity"]);
    assert!(!any_of_version_five(&texts), "{texts:?}");

    // The set is written, and the next reading gives a tool to name.
    assert!(versions.read(Some(&the_set())));
    let sent = until_held("the v5.Versions", || {
        versions_of(&cloud.texts_of(0)).first().cloned()
    })
    .await;
    assert_eq!(sent.1["set"], "0.55.4");
    assert_eq!(
        tools_of(&sent.1),
        owned_tools(&[("boom", "0.38.0"), ("weir", "0.125.0")])
    );
    host.stop().await;
}

/// host-socket's "The set moves" and "A settle that changes no version":
/// flume host reads the host's versions with the capacity at each reading,
/// and sends `v5.Versions` again, once and under a new id, only where they
/// changed, so the cloud holds the versions the host runs now with no
/// reconnect
/// (flume-hosts-socket-version-5-carries-the-hosts-set-and-tool-versions,
/// flume-host-holds-a-socket-for-each-attached-account-and-sends-each-change-of-its-capacity-once).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn the_hosts_versions_go_again_once_on_each_change() {
    let world = Arc::new(a_host_and_its_streams());
    world.host.set_set_versions(Some(the_set()));
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("versions-change");
    host.attach_with("acct-1", &cloud.origin(), &ATLAS, toml::Table::new());
    cloud.greet(vec![spoken_frame(&[1, 2, 3, 4, 5])]);
    let (changed, _carried, _follow) = host.carry_as(&world, Some("0.51.4"));
    let first = until("the first v5.Versions", Duration::from_secs(5), || {
        versions_of(&cloud.texts_of(0)).first().cloned()
    })
    .await;
    assert_eq!(first.1["set"], "0.55.4");

    // The set moves.
    world.host.set_set_versions(Some(a_set(
        "0.56.0",
        &[("weir", "0.125.0"), ("boom", "0.38.0")],
    )));
    settle(&changed);
    let moved = until("the moved v5.Versions", Duration::from_secs(5), || {
        versions_of(&cloud.texts_of(0)).get(1).cloned()
    })
    .await;
    assert_ne!(moved.0, first.0, "a new id");
    assert_eq!(moved.1["set"], "0.56.0");
    host.read_all(&cloud).await;
    assert_eq!(versions_of(&cloud.texts_of(0)).len(), 2, "one more alone");

    // A settle that changes no version: an agent starts.
    let listed = listed_of(&cloud.texts_of(0)).len();
    let launched_world = world.clone();
    tokio::task::spawn_blocking(move || fixes_in(&launched_world, DEFAULT_STREAM, &["four"]))
        .await
        .expect("the launch");
    settle(&changed);
    until("the start's v4.Capacity", Duration::from_secs(5), || {
        (listed_of(&cloud.texts_of(0)).len() > listed).then_some(())
    })
    .await;
    pass(Duration::from_secs(5)).await;
    host.read_all(&cloud).await;
    assert_eq!(
        versions_of(&cloud.texts_of(0)).len(),
        2,
        "a v5.Versions for a settle that changes no version"
    );
    host.stop().await;
}

/// host-socket's "A reconnect with no change" and "A reconnect after a
/// change": at the `v4.Spoken` naming 5 of a connection opened again, the
/// host's versions go whole, under the id they were last sent with where
/// they did not change while the socket was closed, and under a new id
/// where they did (flume-host-keeps-its-socket-alive-with-websocket-pings,
/// the-host-object-keeps-each-hosts-last-versions).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn after_a_reconnect_the_hosts_versions_go_again_whole() {
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("five-reconnect");
    host.attach_with("acct-1", &cloud.origin(), &ATLAS, toml::Table::new());
    cloud.greet(vec![spoken_frame(&[1, 2, 3, 4, 5])]);
    let (_capacities, follow) = read_once(running(1));
    let (mut versions, versioned) = versions_once(Some(&the_set()), Some("0.51.4"));
    let _held = host.hold_with("acct-1", follow, versioned);
    let first = until("the v5.Versions", Duration::from_secs(5), || {
        versions_of(&cloud.texts_of(0)).first().cloned()
    })
    .await;

    // A reconnect with no change.
    cloud.act(Act::Drop);
    let again = until(
        "the v5.Versions of the next socket",
        Duration::from_secs(5),
        || versions_of(&cloud.texts_of(1)).first().cloned(),
    )
    .await;
    assert_eq!(again, first, "the versions last sent, under the same id");

    // A reconnect after a change: the set moves while the socket is
    // closed.
    cloud.act(Act::Drop);
    until("the drop said", Duration::from_secs(5), || {
        (host
            .said_of("acct-1")
            .iter()
            .filter(|line| line.contains("dropped"))
            .count()
            >= 2)
            .then_some(())
    })
    .await;
    assert!(versions.read(Some(&a_set(
        "0.56.0",
        &[("weir", "0.125.0"), ("boom", "0.38.0")]
    ))));
    let changed = until(
        "the v5.Versions of the third socket",
        Duration::from_secs(5),
        || versions_of(&cloud.texts_of(2)).first().cloned(),
    )
    .await;
    assert_ne!(changed.0, first.0, "a new id");
    assert_eq!(changed.1["set"], "0.56.0");
    host.read_all(&cloud).await;
    assert_eq!(
        names_of(&cloud.texts_of(2)),
        ["v1.Capacity", "v4.Capacity", "v5.Versions"],
        "the third socket's frames"
    );
    host.stop().await;
}

/// host-socket's "Two accounts": the host's versions are the host's, so
/// each account's socket carries the same `v5.Versions` under the same id
/// (flume-hosts-socket-version-5-carries-the-hosts-set-and-tool-versions,
/// each-host-has-one-host-object).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn each_account_carries_the_same_versions() {
    let world = Arc::new(a_host_and_its_streams());
    world.host.set_set_versions(Some(the_set()));
    let (one, two) = (StandIn::start().await, StandIn::start().await);
    for cloud in [&one, &two] {
        cloud.greet(vec![spoken_frame(&[1, 2, 3, 4, 5])]);
    }
    let host = ScratchHost::new("two-accounts-versions");
    host.attach_with("acct-1", &one.origin(), &ATLAS, toml::Table::new());
    host.attach_with("acct-2", &two.origin(), &ATLAS, toml::Table::new());
    let (_changed, _carried, _follow) = host.carry_as(&world, Some("0.51.4"));
    let read = |cloud: &StandIn| {
        let cloud = cloud.clone();
        until("the v5.Versions", Duration::from_secs(5), move || {
            versions_of(&cloud.texts_of(0)).first().cloned()
        })
    };
    let (by_one, by_two) = (read(&one).await, read(&two).await);
    assert_eq!(by_one, by_two, "the same versions under the same id");
    assert_eq!(by_one.1["set"], "0.55.4");
    host.read_all(&one).await;
    host.read_all(&two).await;
    assert_eq!(
        (
            versions_of(&one.texts_of(0)).len(),
            versions_of(&two.texts_of(0)).len()
        ),
        (1, 1),
        "one v5.Versions on each socket"
    );
    host.stop().await;
}

/// The entry of a lock for `<source>/<name>@<version>` at the hash of
/// `digit`.
fn entry(source: &str, name: &str, version: u32, digit: char) -> LockEntry {
    LockEntry {
        kind: kind_identity(source, name, version),
        hash: hash_of(digit),
    }
}

/// The directory of the source `acme` of the tests' hosts.
const ACME: &str = "/kinds/acme";

/// A host whose source `acme` holds `review@1`, labelled `a review`, and
/// `sweep@1`, with no label, and whose lock records `review@1` alone.
fn a_host_that_holds_review() -> World {
    let world = a_host_and_its_streams();
    holds(&world, "acme", ACME, &[("sweep", 1, '2')]);
    let mut review = packaged("review", 1);
    review.label = Some("a review".into());
    world.kinds.set_package(ACME, review, &hash_of('1'));
    host_locks(&world, vec![entry("acme", "review", 1, '1')]);
    world
}

/// Each `v9.Kinds` of `texts`, held to version 9's `Kinds.schema.json`, as
/// its id and its args.
fn kinds_of(texts: &[String]) -> Vec<(String, Value)> {
    texts
        .iter()
        .filter_map(|text| {
            let value: Value = serde_json::from_str(text).expect("a frame");
            (value["name"] == "v9.Kinds").then(|| {
                assert_eq!(
                    frame_fails_as(text, "v9", "Kinds"),
                    Vec::<String>::new(),
                    "{text}"
                );
                (
                    value["id"].as_str().expect("an id").to_string(),
                    value["args"].clone(),
                )
            })
        })
        .collect()
}

/// `review@1` of `acme` as `v9.Kinds` carries it.
fn review_held() -> Value {
    serde_json::json!({ "kind": "acme/review@1", "hash": hash_of('1'), "label": "a review" })
}

/// host-socket's "The host's lock whole", "A kind that only a repository
/// declares", "A package that is not the lock's" and "An empty lock": the
/// core gives each entry of the host's own lock with its package's label,
/// and nothing of any repository's
/// (nothing-starts-on-a-kind-no-host-holds,
/// a-kinds-content-matches-its-locks-hash-at-each-launch).
#[test]
fn the_kinds_held_are_the_hosts_own_locks() {
    let world = a_host_that_holds_review();
    let read = |known: Option<&[LockEntry]>| world.engine().kinds_held(known);
    // The repository declares a kind, and its lock records one that the
    // host's does not.
    world
        .kinds
        .set_kinds(REPOSITORY, vec![packaged("secret", 1)]);
    world
        .kinds
        .set_lock(REPOSITORY, vec![entry("acme", "sweep", 1, '2')]);
    let review = entry("acme", "review", 1, '1');
    let held = read(None).expect("the lock reads").expect("a first read");
    assert_eq!(held.entries, std::slice::from_ref(&review));
    assert_eq!(
        held.kinds,
        [HeldKind {
            entry: review.clone(),
            label: Some("a review".into()),
        }]
    );
    assert_eq!(read(Some(&held.entries)), Ok(None), "the same lock");

    // A kind of no label, one whose package is at another hash, one that
    // the host holds no package of, and one of a repository's source.
    let entries = vec![
        entry("acme", "review", 1, '3'),
        entry("acme", "sweep", 1, '2'),
        entry("other", "gone", 4, '4'),
        entry(REPO_SOURCE, "secret", 1, '5'),
    ];
    host_locks(&world, entries.clone());
    let held = read(Some(&[review]))
        .expect("the lock reads")
        .expect("a lock that changed");
    assert_eq!(held.entries, entries);
    let unlabelled = |entry: &LockEntry| HeldKind {
        entry: entry.clone(),
        label: None,
    };
    let expected: Vec<HeldKind> = entries[..3].iter().map(unlabelled).collect();
    assert_eq!(held.kinds, expected);

    host_locks(&world, vec![]);
    let held = read(Some(&entries))
        .expect("the lock reads")
        .expect("moved");
    assert_eq!(held.kinds, [], "an empty lock");

    world.kinds.unreadable_lock_file(HOST_LOCK, "it is no TOML");
    let why = read(None).expect_err("an unreadable lock");
    assert!(
        why.contains(HOST_LOCK) && why.contains("it is no TOML"),
        "{why}"
    );
}

/// host-socket's "More than version 9 carries": the message holds what
/// version 9 takes, and the words name each kind and each label left out,
/// so no frame closes the socket.
#[test]
fn the_kinds_carried_are_what_version_nine_takes() {
    let held = |entry: LockEntry, label: Option<String>| HeldKind { entry, label };
    let long = "n".repeat(65);
    let mut kinds = vec![
        held(entry("acme", "review", 1, '1'), Some("l".repeat(65))),
        held(entry("acme", &long, 1, '2'), None),
    ];
    kinds.extend((1..=256).map(|version| held(entry("acme", "sweep", version, '3'), None)));
    let carried = socket::kinds_carried(&kinds);
    let args = serde_json::to_value(&carried.kinds).expect("the kinds");
    flume_host_socket::check("v9.Kinds", &args).unwrap_or_else(|refused| panic!("{refused}"));
    assert_eq!(carried.kinds.kinds.len(), socket::KINDS_LIMIT);
    assert_eq!(args["kinds"][0]["label"], Value::Null);
    let [label, name, past] = carried.left_out.as_slice() else {
        panic!("left out: {:?}", carried.left_out);
    };
    assert!(
        label.contains("the label of the kind acme/review@1"),
        "{label}"
    );
    assert!(name.contains(&long), "{name}");
    assert!(past.contains("acme/sweep@256"), "{past}");
}

/// host-socket's "A cloud that speaks version 9", "The lock changes", "A
/// settle that changes no kind", "A lock that empties", "A lock that cannot
/// be read" and "A reconnect": a connection sends the host's kinds whole at
/// the `v4.Spoken` that names 9, after the versions, and again under a new
/// id at each change of the lock
/// (each-tool-offers-only-schema-versions-the-cloud-speaks).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn the_hosts_kinds_go_whole_at_the_connection_and_at_each_change() {
    let world = Arc::new(a_host_that_holds_review());
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("speaks-nine");
    host.attach_with("acct-1", &cloud.origin(), &ATLAS, toml::Table::new());
    cloud.greet(vec![spoken_frame(&[1, 2, 3, 4, 5, 6, 7, 8, 9])]);
    let (changed, _carried, _follow) = host.carry_as(&world, Some("0.51.4"));
    let nth = |connection: usize, n: usize| {
        let cloud = cloud.clone();
        until("a v9.Kinds", Duration::from_secs(5), move || {
            kinds_of(&cloud.texts_of(connection)).get(n).cloned()
        })
    };
    let first = nth(0, 0).await;
    assert_eq!(first.1, serde_json::json!({ "kinds": [review_held()] }));
    host.read_all(&cloud).await;
    assert_eq!(
        names_of(&cloud.texts_of(0)),
        ["v1.Capacity", "v4.Capacity", "v5.Versions", "v9.Kinds"]
    );

    // The lock changes: the whole list goes, under a new id.
    host_locks(
        &world,
        vec![
            entry("acme", "review", 1, '1'),
            entry("acme", "sweep", 1, '2'),
        ],
    );
    settle(&changed);
    let second = nth(0, 1).await;
    assert_ne!(second.0, first.0, "a new id");
    let sweep = serde_json::json!({ "kind": "acme/sweep@1", "hash": hash_of('2'), "label": null });
    assert_eq!(
        second.1,
        serde_json::json!({ "kinds": [review_held(), sweep] })
    );

    // A settle that changes no kind, and a lock that cannot be read, which
    // is said once: neither sends any.
    settle(&changed);
    pass(Duration::from_secs(5)).await;
    world.kinds.unreadable_lock_file(HOST_LOCK, "it is no TOML");
    for _ in 0..2 {
        settle(&changed);
        pass(Duration::from_secs(5)).await;
    }
    host.read_all(&cloud).await;
    assert_eq!(kinds_of(&cloud.texts_of(0)).len(), 2, "no more kinds");
    let said = host.said();
    let unread = said.iter().filter(|line| line.contains("it is no TOML"));
    assert_eq!(unread.count(), 1, "{said:?}");

    // A lock that empties sends an empty list.
    host_locks(&world, vec![]);
    settle(&changed);
    let third = nth(0, 2).await;
    assert_eq!(third.1, serde_json::json!({ "kinds": [] }));

    // The next connection reads the kinds whole again, under an id of its
    // own.
    cloud.act(Act::Drop);
    let again = nth(1, 0).await;
    assert_eq!(again.1, third.1);
    assert_ne!(again.0, third.0, "a new id");
    host.stop().await;
}

/// host-socket's "A cloud that does not name version 9" and "Version 9
/// named later on the connection": no kinds go before a `v4.Spoken` names
/// 9, whatever changes, and then the ones held now go once.
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn no_kinds_go_where_the_cloud_did_not_speak_version_nine() {
    let world = Arc::new(a_host_that_holds_review());
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("nine-later");
    host.attach_with("acct-1", &cloud.origin(), &ATLAS, toml::Table::new());
    cloud.greet(vec![spoken_frame(&[1, 2, 3, 4, 5, 6, 7, 8])]);
    let (changed, _carried, _follow) = host.carry_as(&world, Some("0.51.4"));
    until("the v5.Versions", Duration::from_secs(5), || {
        versions_of(&cloud.texts_of(0)).first().cloned()
    })
    .await;
    host_locks(&world, vec![]);
    settle(&changed);
    pass(Duration::from_secs(5)).await;
    host.read_all(&cloud).await;
    assert_eq!(
        kinds_of(&cloud.texts_of(0)),
        [],
        "no kinds before 9 is named"
    );

    for _ in 0..2 {
        cloud.act(Act::Send(spoken_frame(&[1, 2, 3, 4, 5, 6, 7, 8, 9])));
    }
    until("the v9.Kinds", Duration::from_secs(5), || {
        kinds_of(&cloud.texts_of(0)).first().cloned()
    })
    .await;
    host.read_all(&cloud).await;
    let sent = kinds_of(&cloud.texts_of(0));
    assert_eq!(sent.len(), 1, "once: {sent:?}");
    assert_eq!(sent[0].1, serde_json::json!({ "kinds": [] }));
    host.stop().await;
}

/// host-socket's "A cloud that speaks version 10" and "A cloud that does not
/// name version 10": a connection says once that the computer relays
/// terminals, at the first `v4.Spoken` that names 10, by the key that signed
/// its upgrade, and answers an ask in the form's words
/// (each-tool-offers-only-schema-versions-the-cloud-speaks,
/// a-launchs-terminal-is-relayed-encrypted-end-to-end).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn a_computer_says_once_that_it_relays_terminals() {
    let world = Arc::new(a_host_that_holds_review());
    let cloud = StandIn::start().await;
    let host = ScratchHost::new("speaks-ten");
    host.attach_with("acct-1", &cloud.origin(), &ATLAS, toml::Table::new());
    cloud.greet(vec![spoken_frame(&[1, 2, 3, 4, 5, 6, 7, 8, 9])]);
    let (_changed, _carried, _follow) = host.carry_as(&world, Some("0.51.4"));
    until("the v9.Kinds", Duration::from_secs(5), || {
        kinds_of(&cloud.texts_of(0)).first().cloned()
    })
    .await;
    host.read_all(&cloud).await;
    let named = |texts: &[String], name: &str| -> Vec<Value> {
        texts
            .iter()
            .map(|text| serde_json::from_str::<Value>(text).expect("a frame"))
            .filter(|frame| frame["name"] == name)
            .map(|frame| {
                flume_host_socket::check(name, &frame["args"])
                    .unwrap_or_else(|refused| panic!("{refused}"));
                frame["args"].clone()
            })
            .collect()
    };
    assert_eq!(
        named(&cloud.texts_of(0), "v10.Terminals"),
        Vec::<Value>::new(),
        "version 10 is not named yet"
    );

    for _ in 0..2 {
        cloud.act(Act::Send(spoken_frame(&[4, 10])));
    }
    let mut asked: Value = flume_host_socket::v10::SCHEMA
        .files
        .iter()
        .find(|(name, _)| *name == "RelayAsked")
        .map(|(_, file)| serde_json::from_str::<Value>(file).expect("the file's JSON"))
        .map(|file| file["examples"][0].clone())
        .expect("an ask");
    asked["touched_at"] = "2020-01-01T00:00:00Z".into();
    let left = serde_json::json!({ "relay": asked["relay"] });
    for (id, name, args) in [
        ("a", "v10.RelayAsked", &asked),
        ("b", "v10.RelayLeft", &left),
    ] {
        let frame = serde_json::json!({ "id": id, "name": name, "args": args });
        cloud.act(Act::Send(Message::text(frame.to_string())));
        if name == "v10.RelayAsked" {
            let refused = until("the refusal", Duration::from_secs(5), || {
                named(&cloud.texts_of(0), "v10.RelayRefused")
                    .first()
                    .cloned()
            })
            .await;
            assert_eq!(
                refused,
                serde_json::json!({ "relay": asked["relay"], "reason": "touch" })
            );
        }
    }
    host.read_all(&cloud).await;
    assert_eq!(
        named(&cloud.texts_of(0), "v10.Terminals"),
        [serde_json::json!({ "relays": true })],
        "once"
    );
    let reads = host.keys.reads_of(&host.host_toml("acct-1"));
    assert_eq!(reads.len(), 1, "the upgrade alone reads the key: {reads:?}");
    let said = host.said();
    assert!(!said.iter().any(|line| line.contains("v10.")), "{said:?}");
    host.stop().await;
}
