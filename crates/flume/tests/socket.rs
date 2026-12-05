//! flume host's socket to the cloud of each account the host is attached
//! to (host-socket spec): the capacity it carries, read from the core over
//! the fakes as status reads it.

use flume_conformance::engine::world::{launch, launched, World};
use flume_core::{Answer, HostCapacity, HostStatus, StreamCapacity};
use flume_seams::*;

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
