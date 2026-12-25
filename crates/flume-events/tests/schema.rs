//! flume's store's schema, read through weir's own reader: each event of
//! each version with its one permission and the fields it requires
//! (a-stores-schema-holds-one-file-for-each-event-with-its-permission).

// The example's check, whole: this test reads the pinned copy through it.
#[allow(dead_code)]
#[path = "../examples/schema-generated/check.rs"]
mod pinned;

use weir_schema::{check_schema, read_schema, Event, Form};

/// The events of version `number` of the schema, as weir reads it whole.
fn version(number: u32) -> Vec<Event> {
    let dir = pinned::pinned().unwrap_or_else(|why| panic!("{why}"));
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
    assert_eq!(
        numbers,
        [1, 2, 3, 4, 5, 6, 7, 8, 9],
        "the schema's versions"
    );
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

/// The number of each version folder of the pinned copy, rising.
fn folders() -> Vec<u32> {
    let schema = pinned::pinned().unwrap_or_else(|why| panic!("{why}"));
    let mut versions: Vec<u32> = std::fs::read_dir(&schema)
        .expect("the schema's folder")
        .filter_map(|entry| {
            let name = entry.expect("an entry").file_name();
            name.to_str()?.strip_prefix('v')?.parse().ok()
        })
        .collect();
    versions.sort_unstable();
    versions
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
/// flume writes each version whose folder the pinned copy holds, the
/// version of a delivery's events and that of a decline among them, and
/// the events that name their maker are `v1.MoveMade` and `v9.MoveSigned`,
/// each by its field `by`, which its schema requires
/// (a-tool-builds-each-schema-only-from-its-pinned-set,
/// flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds,
/// an-event-that-names-its-maker-is-pushed-by-its-maker).
#[test]
fn the_store_as_the_cloud_speaks_it() {
    assert_eq!(flume_events::VERSIONS, folders().as_slice());
    assert_eq!(flume_events::DELIVERIES, 4);
    assert!(flume_events::VERSIONS.contains(&flume_events::DELIVERIES));
    assert_eq!(flume_events::DECLINES, 5);
    assert!(flume_events::VERSIONS.contains(&flume_events::DECLINES));
    assert_eq!(
        flume_events::MAKERS,
        [("v1.MoveMade", "by"), ("v9.MoveSigned", "by")]
    );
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

/// drive-store-schema's "The makers held to the definition": the makers
/// are the field `by` of `v1.MoveMade` and of `v9.MoveSigned`, and the check
/// of the makers' events as read answers nothing
/// (an-event-that-names-its-maker-is-pushed-by-its-maker,
/// a-reader-names-each-event-by-its-stores-generated-definition).
#[test]
fn the_makers_are_held_to_the_definition() {
    assert_eq!(
        flume_events::MAKERS,
        [("v1.MoveMade", "by"), ("v9.MoveSigned", "by")]
    );
    let read: Vec<&str> = flume_events::MAKERS.iter().map(|(name, _)| *name).collect();
    assert_eq!(flume_events::unclassed(&read, &[]), Vec::<&str>::new());
}

/// drive-store-schema's "The versions and the names": the versions that
/// flume-events gives are the version folders of the pinned copy, 1 to 9,
/// and its names are `v<N>.<Name>` of each file of each version but its shared
/// definitions, by version and then by name, as weir's generator writes
/// them
/// (each-stores-events-have-one-schema-and-one-generator).
#[test]
fn the_schemas_versions_and_names_are_weirs() {
    let schema = pinned::pinned().unwrap_or_else(|why| panic!("{why}"));
    let versions = folders();
    assert_eq!(versions, [1, 2, 3, 4, 5, 6, 7, 8, 9]);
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
        "v6.ReadingTaken",
        "v7.LaunchOffered",
        "v8.StageStarted",
        "v9.MoveSigned",
    ] {
        assert!(flume_events::NAMES.contains(&name), "{name}");
    }
}
