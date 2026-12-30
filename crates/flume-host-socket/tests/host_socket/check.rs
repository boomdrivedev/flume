//! `check`, the one that weir's generator writes, holds a message's args
//! to its version's JSON Schema, each version's files held in the build
//! and nothing fetched, and refuses naming each place and keyword and no
//! value (each-stores-schema-is-closed-json-schema-one-folder-per-version,
//! each-stores-events-have-one-schema-and-one-generator).

use crate::pinned;
use flume_host_socket::{check, Failure, Refused};
use serde_json::{json, Value};

/// Each message of every version's folder of the pinned copy's
/// `sockets/flume-host/`, by its full name, with its examples; `marks.json`,
/// which is no version, aside.
fn examples() -> Vec<(String, Vec<Value>)> {
    let schema = pinned::pinned().unwrap_or_else(|why| panic!("{why}"));
    let mut found = Vec::new();
    for version in std::fs::read_dir(&schema).expect("the schema") {
        let version = version.expect("a version").path();
        if !version.is_dir() {
            continue;
        }
        for file in std::fs::read_dir(&version).expect("a version's folder") {
            let path = file.expect("a file").path();
            let Some(name) = path
                .file_name()
                .and_then(|name| name.to_str())
                .and_then(|name| name.strip_suffix(".schema.json"))
                .filter(|name| *name != "shared")
                .map(str::to_string)
            else {
                continue;
            };
            let schema: Value =
                serde_json::from_slice(&std::fs::read(&path).expect("a message's file"))
                    .expect("a message's JSON");
            let version = version
                .file_name()
                .and_then(|name| name.to_str())
                .expect("a version's name")
                .to_string();
            let examples = schema["examples"].as_array().cloned().unwrap_or_default();
            found.push((format!("{version}.{name}"), examples));
        }
    }
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

#[test]
fn check_holds_a_message_to_its_schema() {
    let messages = examples();
    let names: Vec<&str> = messages.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        names,
        [
            "v1.Capacity",
            "v10.Amendment",
            "v10.AmendmentAnswered",
            "v10.Amendments",
            "v10.RelayAsked",
            "v10.RelayEnded",
            "v10.RelayKeys",
            "v10.RelayLeft",
            "v10.RelayOffered",
            "v10.RelayRefused",
            "v10.RelayScreen",
            "v10.Terminals",
            "v2.Drives",
            "v2.Repositories",
            "v3.DriveRepositories",
            "v4.Capacity",
            "v4.Spoken",
            "v5.Versions",
            "v6.DriveFollows",
            "v7.DriveFollows",
            "v8.DrivePhases",
            "v8.Drives",
            "v9.Kinds"
        ]
    );
    for (name, examples) in &messages {
        assert!(!examples.is_empty(), "{name} gives no example");
        for example in examples {
            assert_eq!(check(name, example), Ok(()), "{name}: {example}");
        }
    }

    let empty_id = json!({ "drives": [{ "id": "", "name": "atlas" }] });
    let refused = check("v2.Drives", &empty_id).expect_err("an empty id is refused");
    assert_eq!(
        refused,
        Refused::Failed {
            name: "v2.Drives".into(),
            failures: vec![Failure {
                at: "/drives/0/id".into(),
                keyword: "minLength".into(),
            }],
        }
    );
    let words = refused.to_string();
    assert!(
        words.contains("v2.Drives")
            && words.contains("/drives/0/id")
            && words.contains("minLength"),
        "{refused}"
    );
    assert!(!words.contains("atlas"), "{refused}");

    let no_owner = json!({ "drive": "drv-a", "repositories": ["flume"] });
    let refused =
        check("v3.DriveRepositories", &no_owner).expect_err("a name of no owner is refused");
    assert_eq!(
        refused,
        Refused::Failed {
            name: "v3.DriveRepositories".into(),
            failures: vec![Failure {
                at: "/repositories/0".into(),
                keyword: "pattern".into(),
            }],
        }
    );
    let words = refused.to_string();
    assert!(
        words.contains("v3.DriveRepositories")
            && words.contains("/repositories/0")
            && words.contains("pattern"),
        "{refused}"
    );

    let line_of_none = json!({
        "running": 1,
        "bound": 1,
        "room": 0,
        "streams": [{
            "name": "work",
            "priority": 0,
            "running": 1,
            "bound": null,
            "room": null,
            "waiting": [{
                "place": "0af7651916cd43dd8448eb211c80319c",
                "stage": "code",
                "line": 0,
                "lacks": "host"
            }]
        }]
    });
    let refused = check("v4.Capacity", &line_of_none).expect_err("a line of 0 is refused");
    assert_eq!(
        refused,
        Refused::Failed {
            name: "v4.Capacity".into(),
            failures: vec![Failure {
                at: "/streams/0/waiting/0/line".into(),
                keyword: "minimum".into(),
            }],
        }
    );
    let words = refused.to_string();
    assert!(
        words.contains("v4.Capacity")
            && words.contains("/streams/0/waiting/0/line")
            && words.contains("minimum"),
        "{refused}"
    );
    assert!(!words.contains("0af76519"), "{refused}");

    let refused = check("v3.Drives", &json!({ "drives": [] })).expect_err("v3 is refused");
    assert_eq!(
        refused,
        Refused::Unknown {
            name: "v3.Drives".into()
        }
    );
    assert!(refused.to_string().contains("v3.Drives"), "{refused}");
}
