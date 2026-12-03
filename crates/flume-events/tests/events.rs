//! Each event reads back from its name and its JSON, and a name that is no
//! event's is refused, named.

use flume_events::Event;
use serde_json::Value;
use std::path::PathBuf;

/// Each example of each event of version 1, with the event's name.
fn examples() -> Vec<(String, Value)> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("schema/v1");
    let mut found = vec![];
    for entry in std::fs::read_dir(&dir).expect("version 1's folder") {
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
            found.push((format!("v1.{event}"), example));
        }
    }
    found.sort_by(|a, b| a.0.cmp(&b.0));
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
    for (name, json) in examples {
        let event = Event::read(&name, json.clone()).unwrap_or_else(|why| panic!("{why}"));
        assert_eq!(event.name(), name);
        assert_eq!(event.json(), json, "{name}");
        assert_eq!(event.version(), 1);
        let again = Event::read(event.name(), event.json()).expect("read again");
        assert_eq!(again, event, "{name}");
        let input = event.input();
        assert_eq!((input.name(), input.args()), (name.as_str(), &json));
        let written = serde_json::to_value(&event).expect("written whole");
        assert_eq!(written["name"], Value::from(name.as_str()));
        let whole: Event = serde_json::from_value(written).expect("read whole");
        assert_eq!(whole, event);
    }
    let refused = Event::read("v1.PlaceMoved", serde_json::json!({})).unwrap_err();
    assert!(refused.contains("v1.PlaceMoved"), "{refused}");
}

#[test]
fn a_runs_events_name_their_run() {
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
    let launched = read(
        "v1.PlaceLaunched",
        serde_json::json!({
            "place": "0af7651916cd43dd8448eb211c80319c",
            "lease": null,
            "name": "store-drives",
            "kind": "flume/fix@2",
            "repository": null,
            "branch": "fix/store-drives",
            "base": "main",
            "launched_at": "2026-11-30T09:15:00Z",
        }),
    );
    assert_eq!(
        (started.run(), started.place()),
        (Some(run), Some("0af7651916cd43dd8448eb211c80319c"))
    );
    assert_eq!((ended.run(), ended.place()), (Some(run), None));
    assert_eq!(launched.run(), None);
}
