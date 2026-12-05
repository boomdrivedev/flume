//! flume host's socket to the cloud of each account the host is attached
//! to (host-socket spec): the capacity it carries, read from the core over
//! the fakes as status reads it, and its frames, each held to version 1 of
//! the socket's schema.

use flume::host::socket;
use flume_conformance::engine::world::{launch, launched, World};
use flume_core::{Answer, HostCapacity, HostStatus, StreamCapacity};
use flume_seams::*;
use jsonschema::{Retrieve, Uri};
use serde_json::Value;
use std::path::PathBuf;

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
/// (how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it;
/// the spec's scenario "A host and its streams").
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
                },
                StreamCapacity {
                    name: DEFAULT_STREAM.into(),
                    priority: 0,
                    running: 1,
                    bound: None,
                    room: None,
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
        })
        .collect();
    assert_eq!(
        streams, capacity.streams,
        "each stream of status at the same reading"
    );
}

/// The folder of version 1 of the socket's schema.
fn version_one() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../flume-host-socket/schema/v1")
}

fn schema_file(file: &str) -> Value {
    let path = version_one().join(file);
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// Gives version 1's `shared.schema.json` for the references to it, and
/// fetches nothing.
struct Shared(Value);

impl Retrieve for Shared {
    fn retrieve(
        &self,
        uri: &Uri<String>,
    ) -> Result<Value, Box<dyn std::error::Error + Send + Sync>> {
        if uri.path().as_str().ends_with("/shared.schema.json") {
            Ok(self.0.clone())
        } else {
            Err(format!("{uri} is no file of version 1").into())
        }
    }
}

/// Each way a frame fails version 1: its object holds `id`, `name` and
/// `args` alone, `id` a string of 1 to 128 characters, `name`
/// `v1.Capacity`, and `args` passes `Capacity.schema.json`.
fn frame_fails(frame: &str) -> Vec<String> {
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
    if value["name"] != "v1.Capacity" {
        fails.push(format!("its name {}", value["name"]));
    }
    let validator = jsonschema::options()
        .with_draft(jsonschema::Draft::Draft202012)
        .with_retriever(Shared(schema_file("shared.schema.json")))
        .build(&schema_file("Capacity.schema.json"))
        .unwrap_or_else(|error| panic!("Capacity's schema: {error}"));
    fails.extend(
        validator
            .iter_errors(&value["args"])
            .map(|error| format!("{error} at {}", error.instance_path())),
    );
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
    }
}

/// A capacity holds only what version 1 carries: of 17 streams, one named
/// in 65 characters, it holds the first 16 of status's order whose names
/// are of 64 characters or fewer, names each stream it left out and why,
/// and its frame passes version 1's schema
/// (flume-hosts-socket-is-a-hosts-call-with-a-pinned-schema; the spec's
/// scenario "Seventeen streams and a long name").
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
