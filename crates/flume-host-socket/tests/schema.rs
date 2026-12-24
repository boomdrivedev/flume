//! The versions of the schema of flume host's socket, the version folders
//! of the pinned copy's `sockets/flume-host/`, read through weir's own
//! reader in the store form: each message with its one permission and the
//! fields it requires
//! (a-stores-schema-holds-one-file-for-each-event-with-its-permission,
//! a-tool-builds-each-schema-only-from-its-pinned-set).

// The example's check, whole: this test reads the pinned copy through it.
#[allow(dead_code)]
#[path = "../examples/schema-generated/check.rs"]
mod check;

use serde_json::Value;
use std::path::PathBuf;
use std::sync::OnceLock;
use weir_schema::{check_schema, read_schema, Event, Version};

/// The pinned copy's `sockets/flume-host/`, as the devenv shell names it.
fn socket() -> PathBuf {
    check::pinned().unwrap_or_else(|why| panic!("{why}"))
}

/// The version folders of the pinned copy, copied once for this test
/// binary into a scratch folder under the target folder, as the example's
/// check copies them: weir-schema at flume's revision refuses `marks.json`.
fn schema() -> &'static PathBuf {
    static SCHEMA: OnceLock<PathBuf> = OnceLock::new();
    SCHEMA.get_or_init(|| {
        let into = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("host-socket-schema-versions");
        check::versions(&socket(), &into).unwrap_or_else(|why| panic!("{why}"))
    })
}

/// The schema's versions, read and checked by weir, from the lowest.
fn versions() -> Vec<Version> {
    let tree = read_schema(schema()).unwrap_or_else(|error| panic!("the schema: {error}"));
    let schema = check_schema(&tree, weir_schema::Form::Store).unwrap_or_else(|refusals| {
        let lines: Vec<String> = refusals.iter().map(ToString::to_string).collect();
        panic!("weir refuses the schema:\n{}", lines.join("\n"))
    });
    let numbers: Vec<u32> = schema
        .versions
        .iter()
        .map(|version| version.number)
        .collect();
    assert_eq!(numbers, [1, 2, 3, 4, 5, 6, 7, 8], "the schema's versions");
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
    assert_eq!(flume_host_socket::VERSIONS, [1, 2, 3, 4, 5, 6, 7, 8]);
    assert_eq!(
        flume_host_socket::NAMES,
        [
            "v1.Capacity",
            "v2.Drives",
            "v2.Repositories",
            "v3.DriveRepositories",
            "v4.Capacity",
            "v4.Spoken",
            "v5.Versions",
            "v6.DriveFollows",
            "v7.DriveFollows",
            "v8.DrivePhases",
            "v8.Drives"
        ]
    );
}

/// host-socket-schema's "Each version the crate gives is marked stable":
/// the pinned copy's `marks.json` marks each version that flume-host-socket
/// gives `stable` (each-tool-offers-only-schema-versions-the-cloud-speaks).
#[test]
fn each_version_the_crate_gives_is_marked_stable() {
    let path = socket().join("marks.json");
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let marks: Value = serde_json::from_slice(&bytes)
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let marks = marks.as_array().expect("marks.json is a list");
    for number in flume_host_socket::VERSIONS {
        let mark = marks
            .iter()
            .find(|mark| mark["version"] == u64::from(*number))
            .unwrap_or_else(|| panic!("marks.json marks no version {number}"));
        assert_eq!(mark["mark"], "stable", "version {number}'s mark");
    }
}

/// host-socket-schema's "The two versions and their permissions": version
/// 5 holds the host's versions and version 6 a drive's follows, each as the
/// pinned copy gives it, and flume host sends neither.
#[test]
fn versions_five_and_six_are_the_pinned_copys() {
    let five = version(5);
    let names: Vec<String> = five.events.iter().map(Event::event_name).collect();
    assert_eq!(names, ["v5.Versions"], "version 5's messages");
    let versions = message(&five, "Versions");
    assert_eq!(
        versions.permission.as_deref(),
        Some("boomdrive.host.report"),
        "Versions' permission"
    );
    assert_eq!(
        required(&versions.schema),
        ["set", "tools"],
        "Versions' required fields"
    );

    let six = version(6);
    let names: Vec<String> = six.events.iter().map(Event::event_name).collect();
    assert_eq!(names, ["v6.DriveFollows"], "version 6's messages");
    let follows = message(&six, "DriveFollows");
    assert_eq!(
        follows.permission.as_deref(),
        Some("boomdrive.account.write"),
        "v6.DriveFollows' permission"
    );
    assert_eq!(
        required(&follows.schema),
        ["drive", "follows"],
        "v6.DriveFollows' required fields"
    );
}

/// host-socket-schema's "The message, its permission and its fields":
/// version 7 holds one drive's follows alone, which the cloud sends, each
/// follow with each repository it reads and its packages
/// (a-drive-follows-releases-by-one-choice-and-one-yes).
#[test]
fn version_seven_holds_the_drives_follows() {
    let seven = version(7);
    let names: Vec<String> = seven.events.iter().map(Event::event_name).collect();
    assert_eq!(names, ["v7.DriveFollows"], "version 7's messages");
    let follows = message(&seven, "DriveFollows");
    assert_eq!(
        follows.permission.as_deref(),
        Some("boomdrive.account.write"),
        "v7.DriveFollows' permission"
    );
    assert_eq!(
        required(&follows.schema),
        ["drive", "follows"],
        "v7.DriveFollows' required fields"
    );
    let follow = &follows.schema["properties"]["follows"]["items"];
    assert_eq!(
        required(follow),
        ["id", "channel", "repositories"],
        "a follow's required fields"
    );
    let repository = &follow["properties"]["repositories"]["items"];
    assert_eq!(
        required(repository),
        ["name", "packages"],
        "a followed repository's required fields"
    );
    for (what, object) in [
        ("the message", &follows.schema),
        ("a follow", follow),
        ("a followed repository", repository),
    ] {
        assert_eq!(
            object["additionalProperties"],
            Value::Bool(false),
            "{what} is closed"
        );
    }
}

/// host-socket-schema's "The two messages, their permission and their
/// fields": version 8 holds the account's drives, each with its stores, and
/// a drive's phases, both of which the cloud sends
/// (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
#[test]
fn version_eight_holds_the_drives_with_their_stores() {
    let eight = version(8);
    let names: Vec<String> = eight.events.iter().map(Event::event_name).collect();
    assert_eq!(
        names,
        ["v8.DrivePhases", "v8.Drives"],
        "version 8's messages"
    );
    for name in ["DrivePhases", "Drives"] {
        assert_eq!(
            message(&eight, name).permission.as_deref(),
            Some("boomdrive.account.write"),
            "v8.{name}'s permission"
        );
    }
    assert_eq!(
        required(&message(&eight, "Drives").schema),
        ["drives"],
        "v8.Drives' required fields"
    );
    let shared = eight.shared.as_ref().expect("version 8's shared file");
    assert_eq!(
        required(&shared["$defs"]["drive"]),
        ["id", "stores"],
        "a drive's required fields"
    );
    assert_eq!(
        required(&message(&eight, "DrivePhases").schema),
        ["drive", "defaults", "exceptions"],
        "v8.DrivePhases' required fields"
    );
}
