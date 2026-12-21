//! flume's store's schema, read through weir's own reader: each event of
//! each version with its one permission and the fields it requires
//! (a-stores-schema-holds-one-file-for-each-event-with-its-permission).

use std::path::PathBuf;
use weir_schema::{check_schema, read_schema, Event, Form};

/// The events of version `number` of the schema, as weir reads it whole.
fn version(number: u32) -> Vec<Event> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("schema");
    let tree = read_schema(&dir).unwrap_or_else(|error| panic!("the schema: {error}"));
    let schema = check_schema(&tree, Form::Store).unwrap_or_else(|refusals| {
        let lines: Vec<String> = refusals.iter().map(ToString::to_string).collect();
        panic!("weir refuses the schema:\n{}", lines.join("\n"))
    });
    let numbers: Vec<u32> = schema
        .versions
        .iter()
        .map(|version| version.number)
        .collect();
    assert_eq!(numbers, [1, 2, 3, 4, 5], "the schema's versions");
    schema
        .versions
        .into_iter()
        .find(|version| version.number == number)
        .unwrap_or_else(|| panic!("version {number}"))
        .events
}

fn version_one() -> Vec<Event> {
    version(1)
}

/// The fields an event's file requires.
fn required(event: &Event) -> Vec<&str> {
    event.schema["required"]
        .as_array()
        .map(|required| required.iter().filter_map(|name| name.as_str()).collect())
        .unwrap_or_default()
}

#[test]
fn version_one_holds_each_event_with_its_permission() {
    let events = version_one();
    let named = |name: &str| {
        events
            .iter()
            .find(|event| event.name == name)
            .unwrap_or_else(|| panic!("version 1 holds no {name}"))
    };
    let expected: [(&str, &str, &[&str]); 16] = [
        (
            "PlaceLaunched",
            "boomdrive.host.report",
            &["place", "lease"],
        ),
        ("PlaceEnded", "boomdrive.host.report", &["place", "lease"]),
        (
            "StageStarted",
            "boomdrive.host.report",
            &["run_id", "place", "lease"],
        ),
        ("StageEnded", "boomdrive.host.report", &["run_id", "lease"]),
        (
            "QuestionAsked",
            "boomdrive.host.report",
            &["place", "lease"],
        ),
        (
            "QuestionAnswered",
            "boomdrive.host.report",
            &["place", "lease", "question"],
        ),
        (
            "QuestionHeld",
            "boomdrive.host.report",
            &["place", "lease", "question", "words", "by"],
        ),
        (
            "QuestionHoldEnded",
            "boomdrive.host.report",
            &["place", "lease", "question", "at"],
        ),
        (
            "QuestionMovesChanged",
            "boomdrive.host.report",
            &["place", "lease", "question", "moves"],
        ),
        (
            "QuestionWordsChanged",
            "boomdrive.host.report",
            &["place", "lease", "question", "words"],
        ),
        (
            "LaunchOffered",
            "boomdrive.launch.offer",
            &["launch", "lease", "expires_at"],
        ),
        (
            "LeaseTaken",
            "boomdrive.host.report",
            &["launch", "lease", "place"],
        ),
        (
            "LiveControlAsked",
            "boomdrive.hosts.manage",
            &["id", "control"],
        ),
        (
            "LiveControlAnswered",
            "boomdrive.host.report",
            &["id", "done"],
        ),
        (
            "MoveMade",
            "boomdrive.rail.answer",
            &["id", "place", "lease", "question"],
        ),
        (
            "MoveAnswered",
            "boomdrive.host.report",
            &["id", "place", "lease"],
        ),
    ];
    let mut names: Vec<&str> = events.iter().map(|event| event.name.as_str()).collect();
    names.sort_unstable();
    let mut listed: Vec<&str> = expected.iter().map(|(name, _, _)| *name).collect();
    listed.sort_unstable();
    assert_eq!(names, listed, "version 1's events");
    for (name, permission, fields) in expected {
        let event = named(name);
        assert_eq!(
            event.permission.as_deref(),
            Some(permission),
            "{name}'s permission"
        );
        assert_eq!(event.event_name(), format!("v1.{name}"));
        let required = required(event);
        for field in fields {
            assert!(required.contains(field), "{name} requires no {field}");
        }
    }
    assert!(
        !required(named("StageEnded")).contains(&"place"),
        "StageEnded requires a place"
    );
    for gone in [
        "PlacePhaseChanged",
        "PlaceRemoved",
        "StageChanged",
        "EndRecorded",
    ] {
        assert!(
            events.iter().all(|event| event.name != gone),
            "version 1 still holds {gone}"
        );
    }
}

#[test]
fn version_two_holds_a_failed_runs_end_alone() {
    let events = version(2);
    let names: Vec<&str> = events.iter().map(|event| event.name.as_str()).collect();
    assert_eq!(names, ["StageEnded"]);
    assert_eq!(
        events[0].permission.as_deref(),
        Some("boomdrive.host.report")
    );
}

/// drive-store-schema's "Version 3's events and their permission": version
/// 3 holds a place's launch with its stream and priority, a change of its
/// priority, and a wait for room's begin and end, each reported by the host
/// and each naming its place and lease; versions 1 and 2 keep the events
/// they held (flumes-store-records-each-wait-for-room-and-each-priority,
/// a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it).
#[test]
fn version_three_holds_each_event_with_its_permission() {
    let events = version(3);
    let mut names: Vec<&str> = events.iter().map(|event| event.name.as_str()).collect();
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "PlaceLaunched",
            "PlacePriorityChanged",
            "RoomWaitBegan",
            "RoomWaitEnded"
        ]
    );
    for event in &events {
        let name = &event.name;
        assert_eq!(
            event.permission.as_deref(),
            Some("boomdrive.host.report"),
            "{name}'s permission"
        );
        assert_eq!(event.event_name(), format!("v3.{name}"));
        let required = required(event);
        for field in ["place", "lease"] {
            assert!(required.contains(&field), "{name} requires no {field}");
        }
    }
    assert_eq!(version_one().len(), 16, "version 1's events");
    let two: Vec<String> = version(2).into_iter().map(|event| event.name).collect();
    assert_eq!(two, ["StageEnded"], "version 2's events");
}

/// drive-store-schema's "Version 4's events and their permission": version
/// 4 holds a delivery's four events, each reported by the host and each
/// requiring `format`, none naming a place or a lease; versions 1, 2 and 3
/// keep the events they held
/// (a-deliverys-records-name-four-formats,
/// a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it).
#[test]
fn version_four_holds_a_deliverys_four_events() {
    let events = version(4);
    let mut names: Vec<&str> = events.iter().map(|event| event.name.as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, ["Confirmation", "Delivery", "Handover", "Known"]);
    for event in &events {
        let name = &event.name;
        assert_eq!(
            event.permission.as_deref(),
            Some("boomdrive.host.report"),
            "{name}'s permission"
        );
        assert_eq!(event.event_name(), format!("v4.{name}"));
        let required = required(event);
        assert!(required.contains(&"format"), "{name} requires no format");
        let properties = event.schema["properties"]
            .as_object()
            .unwrap_or_else(|| panic!("{name}'s properties"));
        for field in ["place", "lease", "number"] {
            assert!(!properties.contains_key(field), "{name} names {field}");
        }
    }
    assert_eq!(version_one().len(), 16, "version 1's events");
    let two: Vec<String> = version(2).into_iter().map(|event| event.name).collect();
    assert_eq!(two, ["StageEnded"], "version 2's events");
    let mut three: Vec<String> = version(3).into_iter().map(|event| event.name).collect();
    three.sort_unstable();
    assert_eq!(
        three,
        [
            "PlaceLaunched",
            "PlacePriorityChanged",
            "RoomWaitBegan",
            "RoomWaitEnded"
        ],
        "version 3's events"
    );
}

/// drive-store-schema's "Version 5's event and its permission": version 5
/// holds `LaunchDeclined` alone, reported by the host and naming no place;
/// versions 1, 2, 3 and 4 keep the events they held
/// (a-launch-is-offered-only-to-hosts-that-can-take-it,
/// a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it).
#[test]
fn version_five_holds_a_hosts_decline() {
    let events = version(5);
    let names: Vec<&str> = events.iter().map(|event| event.name.as_str()).collect();
    assert_eq!(names, ["LaunchDeclined"]);
    let declined = &events[0];
    assert_eq!(
        declined.permission.as_deref(),
        Some("boomdrive.host.report"),
        "LaunchDeclined's permission"
    );
    assert_eq!(declined.event_name(), "v5.LaunchDeclined");
    let properties = declined.schema["properties"]
        .as_object()
        .expect("LaunchDeclined's properties");
    assert!(
        !properties.contains_key("place"),
        "LaunchDeclined names place"
    );
    assert!(!required(declined).contains(&"place"));
    assert_eq!(version_one().len(), 16, "version 1's events");
    let two: Vec<String> = version(2).into_iter().map(|event| event.name).collect();
    assert_eq!(two, ["StageEnded"], "version 2's events");
    let mut three: Vec<String> = version(3).into_iter().map(|event| event.name).collect();
    three.sort_unstable();
    assert_eq!(
        three,
        [
            "PlaceLaunched",
            "PlacePriorityChanged",
            "RoomWaitBegan",
            "RoomWaitEnded"
        ],
        "version 3's events"
    );
    let mut four: Vec<String> = version(4).into_iter().map(|event| event.name).collect();
    four.sort_unstable();
    assert_eq!(
        four,
        ["Confirmation", "Delivery", "Handover", "Known"],
        "version 4's events"
    );
}

/// drive-store-schema's "The spoken versions and the maker of a move":
/// flume writes versions 1, 2, 4 and 5, each one of the schema's and each
/// one that the cloud speaks, the version of a delivery's events and the
/// version of a decline among them and version 3 not, the version of a
/// host's decline is 5, and the one event that names its maker is
/// `v1.MoveMade`, by its field `by`, which its schema requires
/// (each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published,
/// flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds,
/// an-event-that-names-its-maker-is-pushed-by-its-maker).
#[test]
fn the_store_as_the_cloud_speaks_it() {
    assert_eq!(flume_events::SPOKEN, [1, 2, 4, 5]);
    assert_eq!(flume_events::DELIVERIES, 4);
    assert!(flume_events::VERSIONS.contains(&flume_events::DELIVERIES));
    assert!(flume_events::SPOKEN.contains(&flume_events::DELIVERIES));
    assert!(!flume_events::SPOKEN.contains(&3));
    assert_eq!(flume_events::DECLINES, 5);
    assert!(flume_events::VERSIONS.contains(&flume_events::DECLINES));
    assert!(flume_events::SPOKEN.contains(&flume_events::DECLINES));
    for spoken in flume_events::SPOKEN {
        assert!(
            flume_events::VERSIONS.contains(spoken),
            "the schema holds no version {spoken}"
        );
    }
    assert_eq!(flume_events::MAKERS, [("v1.MoveMade", "by")]);
    for (name, field) in flume_events::MAKERS {
        let (number, event) = name
            .strip_prefix('v')
            .and_then(|rest| rest.split_once('.'))
            .unwrap_or_else(|| panic!("{name} is no v<N>.<Name>"));
        let number: u32 = number.parse().expect("a version's number");
        let events = version(number);
        let file = events
            .iter()
            .find(|held| held.name == event)
            .unwrap_or_else(|| panic!("the schema holds no {name}"));
        assert!(
            required(file).contains(field),
            "{name}'s schema requires no {field}"
        );
    }
}

/// drive-store-schema's "The makers held to the definition": the one maker
/// is `v1.MoveMade`'s field `by`, and the check of the makers' events as
/// read answers nothing
/// (an-event-that-names-its-maker-is-pushed-by-its-maker,
/// a-reader-names-each-event-by-its-stores-generated-definition).
#[test]
fn the_makers_are_held_to_the_definition() {
    assert_eq!(flume_events::MAKERS, [("v1.MoveMade", "by")]);
    let read: Vec<&str> = flume_events::MAKERS.iter().map(|(name, _)| *name).collect();
    assert_eq!(flume_events::unclassed(&read, &[]), Vec::<&str>::new());
}

/// drive-store-schema's "The versions and the names": the versions that
/// flume-events gives are the folders of `schema/`, 1, 2, 3, 4 and 5, and
/// its names are `v<N>.<Name>` of each file of each version but its shared
/// definitions, by version and then by name, as weir's generator writes
/// them, version 3's and version 4's four events and version 5's decline
/// among them
/// (each-stores-events-have-one-schema-and-one-generator).
#[test]
fn the_schemas_versions_and_names_are_weirs() {
    let schema = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("schema");
    let mut versions: Vec<u32> = std::fs::read_dir(&schema)
        .expect("the schema's folder")
        .filter_map(|entry| {
            let name = entry.expect("an entry").file_name();
            name.to_str()?.strip_prefix('v')?.parse().ok()
        })
        .collect();
    versions.sort_unstable();
    assert_eq!(versions, [1, 2, 3, 4, 5]);
    assert_eq!(flume_events::VERSIONS, versions.as_slice());
    let mut names = vec![];
    for version in versions {
        let mut files: Vec<String> = std::fs::read_dir(schema.join(format!("v{version}")))
            .expect("a version's folder")
            .filter_map(|entry| {
                let file = entry.expect("an entry").file_name();
                let event = file.to_str()?.strip_suffix(".schema.json")?;
                (event != "shared").then(|| event.to_string())
            })
            .collect();
        files.sort_unstable();
        names.extend(files.iter().map(|event| format!("v{version}.{event}")));
    }
    assert_eq!(flume_events::NAMES, names.as_slice());
    assert_eq!(flume_events::Event::NAMES, flume_events::NAMES);
    for name in [
        "v3.PlaceLaunched",
        "v3.PlacePriorityChanged",
        "v3.RoomWaitBegan",
        "v3.RoomWaitEnded",
        "v4.Confirmation",
        "v4.Delivery",
        "v4.Handover",
        "v4.Known",
        "v5.LaunchDeclined",
    ] {
        assert!(flume_events::NAMES.contains(&name), "{name}");
    }
}
