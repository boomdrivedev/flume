//! Version 1 of the schema of flume host's socket, read through weir's own
//! reader in the store form: its one message with its one permission and
//! the fields it requires
//! (a-stores-schema-holds-one-file-for-each-event-with-its-permission).

use std::path::PathBuf;
use weir_schema::{check_schema, read_schema, Version};

/// The schema's one version, read and checked by weir.
fn version_one() -> Version {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("schema");
    let tree = read_schema(&dir).unwrap_or_else(|error| panic!("the schema: {error}"));
    let schema = check_schema(&tree, weir_schema::Form::Store).unwrap_or_else(|refusals| {
        let lines: Vec<String> = refusals.iter().map(ToString::to_string).collect();
        panic!("weir refuses the schema:\n{}", lines.join("\n"))
    });
    let numbers: Vec<u32> = schema
        .versions
        .iter()
        .map(|version| version.number)
        .collect();
    assert_eq!(numbers, [1], "the schema's versions");
    schema.versions.into_iter().next().expect("version 1")
}

/// The fields a schema requires.
fn required(schema: &serde_json::Value) -> Vec<&str> {
    schema["required"]
        .as_array()
        .map(|required| required.iter().filter_map(|name| name.as_str()).collect())
        .unwrap_or_default()
}

#[test]
fn version_one_holds_the_capacity_alone() {
    let version = version_one();
    let names: Vec<&str> = version
        .events
        .iter()
        .map(|message| message.name.as_str())
        .collect();
    assert_eq!(names, ["Capacity"], "version 1's messages");
    let capacity = &version.events[0];
    assert_eq!(capacity.event_name(), "v1.Capacity");
    assert_eq!(
        capacity.permission.as_deref(),
        Some("boomdrive.host.report"),
        "Capacity's permission"
    );
    assert_eq!(
        required(&capacity.schema),
        ["running", "bound", "room", "streams"],
        "Capacity's required fields"
    );
    let shared = version.shared.as_ref().expect("version 1's shared file");
    assert_eq!(
        required(&shared["$defs"]["stream"]),
        ["name", "priority", "running", "bound", "room"],
        "a stream's required fields"
    );
}
