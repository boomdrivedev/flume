//! `check` holds a message's args to its version's JSON Schema, with the
//! files embedded in the crate and nothing fetched
//! (each-stores-schema-is-closed-json-schema-one-folder-per-version).

use flume_host_socket::{check, Failure, Refused};
use serde_json::{json, Value};
use std::path::PathBuf;

/// Each message of every version's folder, by its full name, with its
/// examples.
fn examples() -> Vec<(String, Vec<Value>)> {
    let schema = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("schema");
    let mut found = Vec::new();
    for version in std::fs::read_dir(&schema).expect("the schema") {
        let version = version.expect("a version").path();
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
    assert_eq!(names, ["v1.Capacity", "v2.Drives", "v2.Repositories"]);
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
        Refused::Failed(vec![Failure {
            at: "/drives/0/id".into(),
            check: "minLength".into(),
        }])
    );
    assert!(refused.to_string().contains("id"), "{refused}");

    let refused = check("v3.Drives", &json!({ "drives": [] })).expect_err("v3 is refused");
    assert_eq!(refused, Refused::Unknown("v3.Drives".into()));
    assert!(refused.to_string().contains("v3.Drives"), "{refused}");
}
