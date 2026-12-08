//! The versions of the schema of flume host's socket, read through weir's
//! own reader in the store form: each message with its one permission and
//! the fields it requires
//! (a-stores-schema-holds-one-file-for-each-event-with-its-permission).

use std::path::PathBuf;
use weir_schema::{check_schema, read_schema, Event, Version};

/// The schema's versions, read and checked by weir, from the lowest.
fn versions() -> Vec<Version> {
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
    assert_eq!(numbers, [1, 2, 3, 4], "the schema's versions");
    schema.versions
}

/// The version `number` of the schema.
fn version(number: u32) -> Version {
    versions()
        .into_iter()
        .find(|version| version.number == number)
        .unwrap_or_else(|| panic!("version {number}"))
}

/// The fields a schema requires.
fn required(schema: &serde_json::Value) -> Vec<&str> {
    schema["required"]
        .as_array()
        .map(|required| required.iter().filter_map(|name| name.as_str()).collect())
        .unwrap_or_default()
}

/// The message `name` of a version.
fn message<'a>(version: &'a Version, name: &str) -> &'a Event {
    version
        .events
        .iter()
        .find(|message| message.name == name)
        .unwrap_or_else(|| panic!("version {} holds no {name}", version.number))
}

#[test]
fn version_one_holds_the_capacity_alone() {
    let version = version(1);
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

#[test]
fn version_two_holds_the_drives_and_the_repositories() {
    let version = version(2);
    let names: Vec<String> = version.events.iter().map(Event::event_name).collect();
    assert_eq!(
        names,
        ["v2.Drives", "v2.Repositories"],
        "version 2's messages"
    );

    let drives = message(&version, "Drives");
    assert_eq!(
        drives.permission.as_deref(),
        Some("boomdrive.account.write"),
        "Drives' permission"
    );
    assert_eq!(
        required(&drives.schema),
        ["drives"],
        "Drives' required fields"
    );
    let shared = version.shared.as_ref().expect("version 2's shared file");
    assert_eq!(
        required(&shared["$defs"]["drive"]),
        ["id"],
        "a drive's required fields"
    );

    let repositories = message(&version, "Repositories");
    assert_eq!(
        repositories.permission.as_deref(),
        Some("boomdrive.host.report"),
        "Repositories' permission"
    );
    assert_eq!(
        required(&repositories.schema),
        ["drive", "repositories"],
        "Repositories' required fields"
    );
}

/// host-socket-schema's "The message and its permission": version 3 holds
/// one drive's registered repositories alone, which the cloud sends
/// (flume-hosts-socket-version-3-carries-each-drives-registered-repositories).
#[test]
fn version_three_holds_the_drives_repositories() {
    let version = version(3);
    let names: Vec<String> = version.events.iter().map(Event::event_name).collect();
    assert_eq!(names, ["v3.DriveRepositories"], "version 3's messages");

    let repositories = message(&version, "DriveRepositories");
    assert_eq!(
        repositories.permission.as_deref(),
        Some("boomdrive.account.write"),
        "DriveRepositories' permission"
    );
    assert_eq!(
        required(&repositories.schema),
        ["drive", "repositories"],
        "DriveRepositories' required fields"
    );
}

/// host-socket-schema's "The two messages and their permissions": version 4
/// holds the capacity, each stream with the account's stages that wait for
/// room in it, which flume host sends, and the versions that the cloud
/// speaks, which the cloud sends
/// (flume-hosts-socket-version-4-carries-each-accounts-waiting-stages-and-the-clouds-spoken-versions).
#[test]
fn version_four_holds_the_capacity_and_the_spoken_versions() {
    let version = version(4);
    let names: Vec<String> = version.events.iter().map(Event::event_name).collect();
    assert_eq!(names, ["v4.Capacity", "v4.Spoken"], "version 4's messages");

    let capacity = message(&version, "Capacity");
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
    let shared = version.shared.as_ref().expect("version 4's shared file");
    assert_eq!(
        required(&shared["$defs"]["stream"]),
        ["name", "priority", "running", "bound", "room", "waiting"],
        "a stream's required fields"
    );

    let spoken = message(&version, "Spoken");
    assert_eq!(
        spoken.permission.as_deref(),
        Some("boomdrive.account.write"),
        "Spoken's permission"
    );
    assert_eq!(
        required(&spoken.schema),
        ["versions"],
        "Spoken's required fields"
    );
}

/// host-socket-schema's "The socket's versions and names": the versions
/// and the names that flume-host-socket gives are weir's generated ones,
/// by version and then by name
/// (each-stores-events-have-one-schema-and-one-generator).
#[test]
fn the_sockets_versions_and_names_are_weirs() {
    assert_eq!(flume_host_socket::VERSIONS, [1, 2, 3, 4]);
    assert_eq!(
        flume_host_socket::NAMES,
        [
            "v1.Capacity",
            "v2.Drives",
            "v2.Repositories",
            "v3.DriveRepositories",
            "v4.Capacity",
            "v4.Spoken"
        ]
    );
}
