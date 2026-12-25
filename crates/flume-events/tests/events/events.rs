//! Each event reads back from its name and its arguments, and a name that
//! is no event's is refused, named.

use super::examples::as_written;
use crate::pinned;
use flume_events::{name_of, unclassed, v1, v3, v5, Event, Failure, Refused, NAMES};
use serde_json::Value;

/// drive-store-schema's "The names of three types": each type gives the
/// name that weir's generator writes for it, among the definition's names
/// (a-reader-names-each-event-by-its-stores-generated-definition).
#[test]
fn each_type_gives_its_generated_name() {
    let names = [
        name_of::<v1::LaunchOffered>(),
        name_of::<v3::PlaceLaunched>(),
        name_of::<v5::LaunchDeclined>(),
    ];
    assert_eq!(
        names,
        ["v1.LaunchOffered", "v3.PlaceLaunched", "v5.LaunchDeclined"]
    );
    for name in names {
        assert!(NAMES.contains(&name), "the definition holds no {name}");
    }
}

/// drive-store-schema's "Selections held to the definition": the check
/// answers another version of an event read, unless a list holds it, and a
/// name that the definition lacks
/// (a-reader-names-each-event-by-its-stores-generated-definition).
#[test]
fn a_selection_is_held_to_the_definition() {
    assert_eq!(
        unclassed(&["v1.StageEnded"], &[]),
        ["v2.StageEnded", "v10.StageEnded"]
    );
    assert_eq!(
        unclassed(&["v1.StageEnded"], &["v2.StageEnded", "v10.StageEnded"]),
        Vec::<&str>::new()
    );
    assert_eq!(unclassed(&["v1.PlaceMoved"], &[]), ["v1.PlaceMoved"]);
    assert_eq!(
        unclassed(&["v1.PlaceLaunched", "v1.PlaceEnded"], &[]),
        [
            "v3.PlaceLaunched",
            "v9.PlaceEnded",
            "v9.PlaceLaunched",
            "v10.PlaceEnded",
            "v10.PlaceLaunched"
        ]
    );
}

/// Each example of each event of every version, with the event's name.
fn examples() -> Vec<(String, Value)> {
    let mut found = vec![];
    for version in flume_events::VERSIONS {
        found.extend(examples_of(*version));
    }
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

/// Each example of each event of version `version` of the pinned copy, with
/// the event's name.
fn examples_of(version: u32) -> Vec<(String, Value)> {
    let dir = pinned::DRIVE
        .pinned()
        .unwrap_or_else(|why| panic!("{why}"))
        .join(format!("v{version}"));
    let mut found = vec![];
    for entry in std::fs::read_dir(&dir).expect("a version's folder") {
        let name = entry
            .expect("an entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        let Some(event) = name.strip_suffix(".schema.json") else {
            continue;
        };
        if event == "shared" {
            continue;
        }
        let schema: Value =
            serde_json::from_slice(&std::fs::read(dir.join(&name)).expect("the file")).unwrap();
        for example in schema["examples"].as_array().cloned().unwrap_or_default() {
            found.push((format!("v{version}.{event}"), example));
        }
    }
    found
}

#[test]
fn each_event_reads_back_from_its_name_and_its_json() {
    let examples = examples();
    let mut names: Vec<&str> = examples.iter().map(|(name, _)| name.as_str()).collect();
    names.dedup();
    let mut every: Vec<&str> = Event::NAMES.to_vec();
    every.sort_unstable();
    assert_eq!(names, every, "an example of every event");
    for name in [
        "v2.StageEnded",
        "v3.PlaceLaunched",
        "v3.RoomWaitBegan",
        "v8.StageStarted",
        "v9.MoveSigned",
    ] {
        assert!(names.contains(&name), "{names:?}");
    }
    for (name, json) in examples {
        let event = Event::read(&name, json.clone()).unwrap_or_else(|why| panic!("{why}"));
        assert_eq!(event.name(), name);
        let args = event.args();
        assert_eq!(args, as_written(&json, &args), "{name}");
        let version: u32 = name[1..name.find('.').expect("v<N>.<Name>")]
            .parse()
            .expect("a version's number");
        assert_eq!(event.version(), version, "{name}");
        let again = Event::read(event.name(), event.args()).expect("read again");
        assert_eq!(again, event, "{name}");
        let input = event.input().unwrap_or_else(|why| panic!("{why}"));
        assert_eq!((input.name(), input.args()), (name.as_str(), &json));
        let written = serde_json::to_value(&event).expect("written whole");
        assert_eq!(written["name"], Value::from(name.as_str()));
        let whole: Event = serde_json::from_value(written).expect("read whole");
        assert_eq!(whole, event);
    }
    // A name no version holds is refused, named: an event version 1 never
    // held, one of version 1 that version 2 does not hold, and one of
    // version 2 that version 3 does not hold.
    for name in ["v1.PlaceMoved", "v2.PlaceLaunched", "v3.StageEnded"] {
        let refused = Event::read(name, serde_json::json!({})).unwrap_err();
        assert_eq!(refused, Refused::Unknown { name: name.into() });
        assert!(refused.to_string().contains(name), "{refused}");
    }
}

/// drive-store-schema's "Arguments past a limit are refused at the read":
/// a question's words of 8001 characters, past the 8000 its schema allows,
/// and a move made `soon`, which is no date-time, are each refused naming
/// the event, the place and the keyword that fails, and neither refusal
/// holds the value it refuses
/// (each-stores-schema-is-closed-json-schema-one-folder-per-version).
#[test]
fn an_event_past_its_schema_is_refused_at_its_read() {
    let words = "w".repeat(8001);
    let cases = [
        (
            "v1.QuestionAsked",
            serde_json::json!({
                "id": "019ad3a4-5b00-7a3c-9e21-4f0d6b7c8a91",
                "place": "0af7651916cd43dd8448eb211c80319c",
                "lease": null,
                "question": "code#1",
                "stage": "code",
                "words": words,
                "addressee": null,
                "asked_at": "2026-11-30T09:20:00Z",
                "moves": [],
            }),
            "/words",
            "maxLength",
            words.as_str(),
        ),
        (
            "v1.MoveMade",
            serde_json::json!({
                "id": "019ad3b0-1a00-7b11-8c22-3d44e55f6071",
                "place": "0af7651916cd43dd8448eb211c80319c",
                "lease": null,
                "question": "019ad3a4-5b00-7a3c-9e21-4f0d6b7c8a91",
                "move": "retry",
                "words": null,
                "by": "member-7f3a",
                "made_at": "soon",
            }),
            "/made_at",
            "format",
            "soon",
        ),
    ];
    for (name, args, at, keyword, value) in cases {
        let refused = Event::read(name, args).expect_err(name);
        assert_eq!(
            refused,
            Refused::Failed {
                name: name.into(),
                failures: vec![Failure {
                    at: at.into(),
                    keyword: keyword.into(),
                }],
            },
            "{name}"
        );
        let words = refused.to_string();
        assert!(
            words.contains(name) && words.contains(at) && words.contains(keyword),
            "{words}"
        );
        assert!(!words.contains(value), "{name}'s refusal holds its value");
        assert!(
            !format!("{refused:?}").contains(value),
            "{name}'s refusal holds its value"
        );
    }
}

#[test]
fn a_runs_end_names_no_place() {
    let read = |name: &str, json: Value| Event::read(name, json).expect("the event reads");
    let run = "019ad4a2-7c3e-7b10-8f2a-3c5d6e7f8a9b";
    let started = read(
        "v1.StageStarted",
        serde_json::json!({
            "run_id": run,
            "place": "0af7651916cd43dd8448eb211c80319c",
            "lease": null,
            "stage": "code",
            "run": 1,
            "started_at": "2026-11-30T09:20:00Z",
        }),
    );
    let ended = read(
        "v1.StageEnded",
        serde_json::json!({
            "run_id": run,
            "lease": null,
            "end": 1,
            "outcome": "delivered",
            "ended_at": "2026-11-30T09:40:00Z",
        }),
    );
    let newest = read(
        "v8.StageStarted",
        serde_json::json!({
            "run_id": run,
            "place": "0af7651916cd43dd8448eb211c80319c",
            "lease": null,
            "stage": "code",
            "run": 1,
            "started_at": "2026-11-30T09:20:00Z",
            "runs": "agent",
        }),
    );
    assert_eq!(started.place(), Some("0af7651916cd43dd8448eb211c80319c"));
    assert_eq!(newest.place(), started.place());
    assert_eq!(ended.place(), None);
}
