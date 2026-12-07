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
    assert_eq!(numbers, [1, 2], "the schema's versions");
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

/// drive-store-schema's "The spoken versions and the maker of a move": the
/// cloud speaks versions 1 and 2, each one of the schema's, and the one
/// event that names its maker is `v1.MoveMade`, by its field `by`, which
/// its schema requires
/// (flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds,
/// an-event-that-names-its-maker-is-pushed-by-its-maker).
#[test]
fn the_store_as_the_cloud_speaks_it() {
    assert_eq!(flume_events::SPOKEN, [1, 2]);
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

#[test]
fn each_file_of_the_schema_is_built_in() {
    let mut on_disk: Vec<(u32, String, String)> = vec![];
    for version in [1, 2] {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("schema/v{version}"));
        for entry in std::fs::read_dir(&dir).expect("a version's folder") {
            let file = entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned();
            let text = std::fs::read_to_string(dir.join(&file)).expect("the file");
            on_disk.push((version, file, text));
        }
    }
    on_disk.sort();
    let mut built_in: Vec<(u32, String, String)> = flume_events::schema::FILES
        .iter()
        .map(|held| (held.version, held.file.to_string(), held.text.to_string()))
        .collect();
    built_in.sort();
    assert_eq!(built_in, on_disk);
    for name in flume_events::Event::NAMES {
        assert!(flume_events::schema::event_schema(name).is_some(), "{name}");
    }
}
