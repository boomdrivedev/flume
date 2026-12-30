//! Each example of each message of the socket's schema, in every version,
//! passes the generated check of its version and reads through the
//! message's generated Rust type back as the same JSON; and the check takes
//! each value in its range and refuses what no message may carry, naming
//! its place and keyword, with the version's files alone and nothing
//! fetched (each-stores-schema-is-closed-json-schema-one-folder-per-version).

use crate::pinned;
use flume_host_socket::{check, v1, v10, v2, v3, v4, v5, v6, v7, v8, v9, Failure, Refused};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};
use std::path::PathBuf;

/// The folder of the schema: the pinned copy's `sockets/flume-host/`, as
/// the devenv shell names it (a-tool-builds-each-schema-only-from-its-pinned-set).
fn schema() -> PathBuf {
    pinned::pinned().unwrap_or_else(|why| panic!("{why}"))
}

/// The file `file` of the version `version`, `v1` to `v10`, as JSON.
fn read(version: &str, file: &str) -> Value {
    let path = schema().join(version).join(file);
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// Each place and keyword at which `instance` fails the file of
/// `version`'s `message`, through the socket's generated check, which every
/// check of a message in flume is
/// (each-stores-events-have-one-schema-and-one-generator).
fn fails_in(version: &str, message: &str, instance: &Value) -> Vec<Failure> {
    match check(&format!("{version}.{message}"), instance) {
        Ok(()) => vec![],
        Err(Refused::Failed { failures, .. }) => failures,
        Err(refused) => panic!("{refused}"),
    }
}

/// A failure at `at` of the keyword `keyword`.
fn failure(at: &str, keyword: &str) -> Failure {
    Failure {
        at: at.into(),
        keyword: keyword.into(),
    }
}

/// Each place and keyword at which `instance` fails the file of version
/// 1's `message`.
fn fails(message: &str, instance: &Value) -> Vec<Failure> {
    fails_in("v1", message, instance)
}

/// Holds each example of the message `name` of `version` to its schema,
/// and reads it through `T` and back as the same JSON; gives how many it
/// held.
fn holds<T: Serialize + DeserializeOwned>(version: &str, name: &str) -> usize {
    let examples = read(version, &format!("{name}.schema.json"))["examples"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert!(!examples.is_empty(), "{version}.{name} gives no example");
    for example in &examples {
        assert_eq!(
            fails_in(version, name, example),
            Vec::<Failure>::new(),
            "{version}.{name}: {example}"
        );
        let read: T = serde_json::from_value(example.clone())
            .unwrap_or_else(|error| panic!("{version}.{name} refuses {example}: {error}"));
        assert_eq!(
            &serde_json::to_value(&read).unwrap(),
            example,
            "{version}.{name}"
        );
    }
    examples.len()
}

/// The names of the entries of `dir`, sorted.
fn names(dir: PathBuf) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap_or_else(|error| panic!("{}: {error}", dir.display()))
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

/// Each message's file of every version's folder under the schema, as
/// `<version>.<Name>`, sorted; `marks.json`, which is no version, aside.
fn on_disk() -> Vec<String> {
    names(schema())
        .into_iter()
        .filter(|name| schema().join(name).is_dir())
        .flat_map(|version| {
            names(schema().join(&version))
                .into_iter()
                .filter_map(|name| name.strip_suffix(".schema.json").map(str::to_string))
                .filter(|name| name != "shared")
                .map(move |name| format!("{version}.{name}"))
        })
        .collect()
}

#[test]
fn each_example_reads_through_its_type_and_its_schema() {
    let held = [
        ("v1.Capacity", holds::<v1::Capacity>("v1", "Capacity")),
        ("v2.Drives", holds::<v2::Drives>("v2", "Drives")),
        (
            "v2.Repositories",
            holds::<v2::Repositories>("v2", "Repositories"),
        ),
        (
            "v3.DriveRepositories",
            holds::<v3::DriveRepositories>("v3", "DriveRepositories"),
        ),
        ("v4.Capacity", holds::<v4::Capacity>("v4", "Capacity")),
        ("v4.Spoken", holds::<v4::Spoken>("v4", "Spoken")),
        ("v5.Versions", holds::<v5::Versions>("v5", "Versions")),
        (
            "v6.DriveFollows",
            holds::<v6::DriveFollows>("v6", "DriveFollows"),
        ),
        (
            "v7.DriveFollows",
            holds::<v7::DriveFollows>("v7", "DriveFollows"),
        ),
        (
            "v8.DrivePhases",
            holds::<v8::DrivePhases>("v8", "DrivePhases"),
        ),
        ("v8.Drives", holds::<v8::Drives>("v8", "Drives")),
        ("v9.Kinds", holds::<v9::Kinds>("v9", "Kinds")),
        (
            "v10.RelayAsked",
            holds::<v10::RelayAsked>("v10", "RelayAsked"),
        ),
        (
            "v10.RelayEnded",
            holds::<v10::RelayEnded>("v10", "RelayEnded"),
        ),
        ("v10.RelayKeys", holds::<v10::RelayKeys>("v10", "RelayKeys")),
        ("v10.RelayLeft", holds::<v10::RelayLeft>("v10", "RelayLeft")),
        (
            "v10.RelayOffered",
            holds::<v10::RelayOffered>("v10", "RelayOffered"),
        ),
        (
            "v10.RelayRefused",
            holds::<v10::RelayRefused>("v10", "RelayRefused"),
        ),
        (
            "v10.RelayScreen",
            holds::<v10::RelayScreen>("v10", "RelayScreen"),
        ),
        ("v10.Terminals", holds::<v10::Terminals>("v10", "Terminals")),
        ("v10.Amendment", holds::<v10::Amendment>("v10", "Amendment")),
        // Its type gives `not_kept` the reasons of `refused`, so its
        // examples are held in `amendments`.
        ("v10.AmendmentAnswered", 1),
        (
            "v10.Amendments",
            holds::<v10::Amendments>("v10", "Amendments"),
        ),
    ];
    for (name, count) in held {
        assert!(count >= 1, "{name} gives no example");
    }
    // A drive's registered repositories give two examples at least.
    let (_, registered) = held[3];
    assert!(
        registered >= 2,
        "v3.DriveRepositories gives {registered} examples"
    );
    // Each message of a drive's repositories gives an example with no names
    // among its examples.
    for (version, name) in [("v2", "Repositories"), ("v3", "DriveRepositories")] {
        let examples = read(version, &format!("{name}.schema.json"))["examples"].clone();
        assert!(
            examples.as_array().is_some_and(|examples| examples
                .iter()
                .any(|example| example["repositories"] == json!([]))),
            "{version}.{name} gives no example with no names"
        );
    }
    // host-socket-schema's "Each example of version 4": the capacity gives
    // two examples at least, one whose streams wait on no stage, and one
    // whose stream waits on stages that lack each room.
    let (_, capacities) = held[4];
    assert!(capacities >= 2, "v4.Capacity gives {capacities} examples");
    let examples = read("v4", "Capacity.schema.json")["examples"].clone();
    let examples = examples.as_array().expect("v4.Capacity's examples");
    let streams = |example: &Value| -> Vec<Value> {
        example["streams"].as_array().cloned().unwrap_or_default()
    };
    assert!(
        examples.iter().any(|example| streams(example)
            .iter()
            .all(|stream| stream["waiting"] == json!([]))),
        "v4.Capacity gives no example whose streams wait on no stage"
    );
    assert!(
        examples
            .iter()
            .any(|example| streams(example).iter().any(|stream| {
                let lacks: Vec<&str> = stream["waiting"]
                    .as_array()
                    .map(|waiting| {
                        waiting
                            .iter()
                            .filter_map(|stage| stage["lacks"].as_str())
                            .collect()
                    })
                    .unwrap_or_default();
                ["host", "stream", "label", "pool"]
                    .iter()
                    .all(|room| lacks.contains(room))
            })),
        "v4.Capacity gives no example whose stream waits on stages that lack each room"
    );

    // Every version, and every message's file of it, is among them.
    let mut names: Vec<&str> = held.iter().map(|(name, _)| *name).collect();
    names.sort_unstable();
    assert_eq!(on_disk(), names, "the schema's messages");
}

/// A full host: a bound of 4, 4 running and no room, its one stream the
/// same.
fn full() -> Value {
    serde_json::json!({
        "running": 4,
        "bound": 4,
        "room": 0,
        "streams": [
            { "name": "default", "priority": 0, "running": 4, "bound": 4, "room": 0 }
        ]
    })
}

/// An unbounded host, its one stream of priority -5 unbounded too.
fn unbounded() -> Value {
    serde_json::json!({
        "running": 1,
        "bound": null,
        "room": null,
        "streams": [
            { "name": "default", "priority": -5, "running": 1, "bound": null, "room": null }
        ]
    })
}

/// The greatest integer JavaScript holds exactly, 2^53 − 1, which each
/// integer of the schema gives as its `maximum`
/// (a-stores-schema-gives-only-limits-both-ends-check).
const GREATEST: u64 = 9_007_199_254_740_991;

/// A host whose every count, bound, room and priority is the greatest,
/// its one stream's too.
fn greatest() -> Value {
    serde_json::json!({
        "running": GREATEST,
        "bound": GREATEST,
        "room": GREATEST,
        "streams": [
            { "name": "default", "priority": GREATEST, "running": GREATEST, "bound": GREATEST, "room": GREATEST }
        ]
    })
}

/// A host of `count` streams, the first named in 64 characters.
fn streams(count: usize) -> Value {
    let streams: Vec<Value> = (0..count)
        .map(|n| {
            let name = if n == 0 {
                "s".repeat(64)
            } else {
                format!("stream-{n}")
            };
            serde_json::json!({ "name": name, "priority": n, "running": 0, "bound": 1, "room": 1 })
        })
        .collect();
    serde_json::json!({ "running": 0, "bound": 2, "room": 2, "streams": streams })
}

/// `instance` with the value at `pointer` replaced by `value`.
fn with(instance: &Value, pointer: &str, value: Value) -> Value {
    let mut changed = instance.clone();
    *changed
        .pointer_mut(pointer)
        .unwrap_or_else(|| panic!("{instance} holds nothing at {pointer}")) = value;
    changed
}

#[test]
fn the_schema_takes_each_range_and_refuses_beyond_it() {
    let sixteen = streams(16);
    for (case, taken) in [
        ("a full host", full()),
        ("an unbounded host", unbounded()),
        ("the greatest of each", greatest()),
        ("16 streams, one named in 64 characters", sixteen.clone()),
    ] {
        assert_eq!(fails("Capacity", &taken), Vec::<Failure>::new(), "{case}");
        serde_json::from_value::<v1::Capacity>(taken.clone())
            .unwrap_or_else(|error| panic!("v1.Capacity refuses {case}: {error}"));
    }

    let mut seventeen = sixteen.clone();
    seventeen["streams"]
        .as_array_mut()
        .expect("the streams")
        .push(sixteen["streams"][1].clone());
    let refused = [
        (
            "a bound of 0",
            with(&full(), "/bound", 0.into()),
            "/bound",
            "minimum",
        ),
        (
            "a room of -1",
            with(&full(), "/room", (-1).into()),
            "/room",
            "minimum",
        ),
        (
            "a stream's running of -1",
            with(&full(), "/streams/0/running", (-1).into()),
            "/streams/0/running",
            "minimum",
        ),
        (
            "a stream's bound of 0",
            with(&full(), "/streams/0/bound", 0.into()),
            "/streams/0/bound",
            "minimum",
        ),
        (
            "a priority of 1.5",
            with(&unbounded(), "/streams/0/priority", 1.5.into()),
            "/streams/0/priority",
            "type",
        ),
        (
            "a running of 2^53",
            with(&full(), "/running", (GREATEST + 1).into()),
            "/running",
            "maximum",
        ),
        (
            "a stream's priority of 2^53",
            with(&full(), "/streams/0/priority", (GREATEST + 1).into()),
            "/streams/0/priority",
            "maximum",
        ),
        ("17 streams", seventeen, "/streams", "maxItems"),
        (
            "a stream named in 65 characters",
            with(&sixteen, "/streams/0/name", "s".repeat(65).into()),
            "/streams/0/name",
            "maxLength",
        ),
        (
            "a stream named by the empty string",
            with(&full(), "/streams/0/name", "".into()),
            "/streams/0/name",
            "minLength",
        ),
    ];
    for (case, instance, at, keyword) in refused {
        let failed = fails("Capacity", &instance);
        assert_eq!(failed, [failure(at, keyword)], "{case}");
    }
}

/// The type reads past a field that its schema does not name, which the
/// schema alone refuses (a-reader-ignores-properties-its-pinned-set-lacks).
#[test]
fn the_capacity_is_closed() {
    let mut host = full();
    host["host"] = "deneb".into();
    let mut labels = full();
    labels["streams"][0]["labels"] = serde_json::json!(["fast"]);
    let mut no_streams = full();
    no_streams
        .as_object_mut()
        .expect("a capacity")
        .remove("streams");
    for (case, instance) in [
        ("a field `host` beside the capacity's", host),
        ("a field `labels` beside a stream's", labels),
        ("a capacity that lacks `streams`", no_streams),
    ] {
        assert!(
            !fails("Capacity", &instance).is_empty(),
            "the schema takes {case}: {instance}"
        );
        assert_eq!(
            serde_json::from_value::<v1::Capacity>(instance).is_ok(),
            case.contains(" beside "),
            "how v1.Capacity reads {case}"
        );
    }
}

/// An instance of `Drives` of `count` drives, each named but the second,
/// the first with an id of 128 characters and a name of 64.
fn drives(count: usize) -> Value {
    let drives: Vec<Value> = (0..count)
        .map(|n| match n {
            0 => json!({ "id": "d".repeat(128), "name": "n".repeat(64) }),
            1 => json!({ "id": "drv-1" }),
            n => json!({ "id": format!("drv-{n}"), "name": format!("drive {n}") }),
        })
        .collect();
    json!({ "drives": drives })
}

/// An instance of `Repositories` of the drive `drv-a` naming `names`.
fn repositories(names: &[String]) -> Value {
    json!({ "drive": "drv-a", "repositories": names })
}

/// `count` names that read, each once.
fn many(count: usize) -> Vec<String> {
    (0..count)
        .map(|n| format!("owner/repository-{n}"))
        .collect()
}

#[test]
fn a_drives_id_and_name_are_text_of_their_lengths() {
    let longest = drives(256);
    assert_eq!(
        fails_in("v2", "Drives", &longest),
        Vec::<Failure>::new(),
        "256 drives, the longest id and name, and a drive with no name"
    );
    serde_json::from_value::<v2::Drives>(longest.clone())
        .unwrap_or_else(|error| panic!("v2.Drives refuses 256 drives: {error}"));

    for (case, message, instance, at, keyword) in [
        ("257 drives", "Drives", drives(257), "/drives", "maxItems"),
        (
            "a drive whose id is empty",
            "Drives",
            with(&longest, "/drives/0/id", "".into()),
            "/drives/0/id",
            "minLength",
        ),
        (
            "a drive whose id is 129 characters",
            "Drives",
            with(&longest, "/drives/0/id", "d".repeat(129).into()),
            "/drives/0/id",
            "maxLength",
        ),
        (
            "a drive whose name is empty",
            "Drives",
            with(&longest, "/drives/0/name", "".into()),
            "/drives/0/name",
            "minLength",
        ),
        (
            "a drive whose name is 65 characters",
            "Drives",
            with(&longest, "/drives/0/name", "n".repeat(65).into()),
            "/drives/0/name",
            "maxLength",
        ),
        (
            "repositories whose drive is empty",
            "Repositories",
            json!({ "drive": "", "repositories": [] }),
            "/drive",
            "minLength",
        ),
    ] {
        let failed = fails_in("v2", message, &instance);
        assert_eq!(failed, [failure(at, keyword)], "{case}");
    }
}

#[test]
fn a_drives_repositories_are_names_each_once() {
    for (case, names) in [
        (
            "names that read",
            vec![
                "boomdrivedev/flume".to_string(),
                "madswan-dev/website".into(),
                "a/.github".into(),
            ],
        ),
        ("512 names", many(512)),
        ("no name", vec![]),
        // The schema says nothing of a name given twice: flume host sends
        // each once, and a receiver folds a repeat.
        ("a name given twice", vec!["a/b".to_string(), "a/b".into()]),
    ] {
        let instance = repositories(&names);
        assert_eq!(
            fails_in("v2", "Repositories", &instance),
            Vec::<Failure>::new(),
            "{case}"
        );
        serde_json::from_value::<v2::Repositories>(instance)
            .unwrap_or_else(|error| panic!("v2.Repositories refuses {case}: {error}"));
    }

    let mut too_many = many(512);
    too_many.push("owner/one-more".into());
    for (case, names, at, keyword) in [
        (
            "a name of no owner",
            vec!["flume".to_string()],
            "/repositories/0",
            "pattern",
        ),
        (
            "an owner that begins with -",
            vec!["-a/b".into()],
            "/repositories/0",
            "pattern",
        ),
        (
            "a name of three parts",
            vec!["a/b/c".into()],
            "/repositories/0",
            "pattern",
        ),
        (
            "a name with a space",
            vec!["a/b c".into()],
            "/repositories/0",
            "pattern",
        ),
        (
            "an owner of 40 characters",
            vec![format!("{}/b", "o".repeat(40))],
            "/repositories/0",
            "pattern",
        ),
        (
            "a name of 101 characters",
            vec![format!("a/{}", "n".repeat(101))],
            "/repositories/0",
            "pattern",
        ),
        ("513 names", too_many, "/repositories", "maxItems"),
    ] {
        let failed = fails_in("v2", "Repositories", &repositories(&names));
        assert_eq!(failed, [failure(at, keyword)], "{case}");
    }
}

/// The type reads past a field that its schema does not name, which the
/// schema alone refuses (a-reader-ignores-properties-its-pinned-set-lacks).
#[test]
fn version_two_is_closed() {
    let mut account = drives(2);
    account["account"] = "acct-1".into();
    let mut drive_repositories = drives(2);
    drive_repositories["drives"][0]["repositories"] = json!(["a/b"]);
    let no_drives = json!({});
    for (case, instance) in [
        ("a field `account` beside the drives'", account),
        (
            "a field `repositories` beside a drive's",
            drive_repositories,
        ),
        ("drives that lack `drives`", no_drives),
    ] {
        assert!(
            !fails_in("v2", "Drives", &instance).is_empty(),
            "the schema takes {case}: {instance}"
        );
        assert_eq!(
            serde_json::from_value::<v2::Drives>(instance).is_ok(),
            case.contains(" beside "),
            "how v2.Drives reads {case}"
        );
    }

    let mut host = repositories(&["a/b".to_string()]);
    host["host"] = "deneb".into();
    let no_repositories = json!({ "drive": "drv-a" });
    for (case, instance) in [
        ("a field `host` beside the repositories'", host),
        ("repositories that lack `repositories`", no_repositories),
    ] {
        assert!(
            !fails_in("v2", "Repositories", &instance).is_empty(),
            "the schema takes {case}: {instance}"
        );
        assert_eq!(
            serde_json::from_value::<v2::Repositories>(instance).is_ok(),
            case.contains(" beside "),
            "how v2.Repositories reads {case}"
        );
    }
}

/// An instance of `DriveRepositories` of the drive `drive` naming `names`.
fn registered(drive: &str, names: &[String]) -> Value {
    json!({ "drive": drive, "repositories": names })
}

/// host-socket-schema's "Instances that read" and "Instances that do not
/// read": version 3's drive and repositories take version 2's forms, held
/// with version 3's own files alone and nothing fetched
/// (flume-hosts-socket-version-3-carries-each-drives-registered-repositories).
#[test]
fn version_three_takes_version_twos_forms() {
    for (case, drive, names) in [
        (
            "names that read",
            "drv-a".to_string(),
            vec![
                "boomdrivedev/flume".to_string(),
                "madswan-dev/website".into(),
                "a/.github".into(),
            ],
        ),
        ("512 names", "drv-a".into(), many(512)),
        ("no name", "drv-a".into(), vec![]),
        ("a drive's id of 128 characters", "d".repeat(128), vec![]),
        // The schema says nothing of a name given twice: flume host takes
        // the list as a set.
        (
            "a name given twice",
            "drv-a".into(),
            vec!["a/b".to_string(), "a/b".into()],
        ),
    ] {
        let instance = registered(&drive, &names);
        assert_eq!(
            fails_in("v3", "DriveRepositories", &instance),
            Vec::<Failure>::new(),
            "{case}"
        );
        serde_json::from_value::<v3::DriveRepositories>(instance)
            .unwrap_or_else(|error| panic!("v3.DriveRepositories refuses {case}: {error}"));
    }

    let mut too_many = many(512);
    too_many.push("owner/one-more".into());
    for (case, drive, names, at, keyword) in [
        (
            "a name of no owner",
            "drv-a".to_string(),
            vec!["flume".to_string()],
            "/repositories/0",
            "pattern",
        ),
        (
            "an owner that begins with -",
            "drv-a".into(),
            vec!["-a/b".into()],
            "/repositories/0",
            "pattern",
        ),
        (
            "a name of three parts",
            "drv-a".into(),
            vec!["a/b/c".into()],
            "/repositories/0",
            "pattern",
        ),
        (
            "a name with a space",
            "drv-a".into(),
            vec!["a/b c".into()],
            "/repositories/0",
            "pattern",
        ),
        (
            "an owner of 40 characters",
            "drv-a".into(),
            vec![format!("{}/b", "o".repeat(40))],
            "/repositories/0",
            "pattern",
        ),
        (
            "a name of 101 characters",
            "drv-a".into(),
            vec![format!("a/{}", "n".repeat(101))],
            "/repositories/0",
            "pattern",
        ),
        (
            "513 names",
            "drv-a".into(),
            too_many,
            "/repositories",
            "maxItems",
        ),
        (
            "a drive that is empty",
            String::new(),
            vec![],
            "/drive",
            "minLength",
        ),
        (
            "a drive's id of 129 characters",
            "d".repeat(129),
            vec![],
            "/drive",
            "maxLength",
        ),
    ] {
        let failed = fails_in("v3", "DriveRepositories", &registered(&drive, &names));
        assert_eq!(failed, [failure(at, keyword)], "{case}");
    }
}

/// host-socket-schema's "A field beside the message's": version 3's message
/// is closed, and refuses a message that lacks a field it requires.
/// The type reads past a field that its schema does not name, which the
/// schema alone refuses (a-reader-ignores-properties-its-pinned-set-lacks).
#[test]
fn version_three_is_closed() {
    let mut account = registered("drv-a", &["a/b".to_string()]);
    account["account"] = "acct-1".into();
    let no_drive = json!({ "repositories": ["a/b"] });
    let no_repositories = json!({ "drive": "drv-a" });
    for (case, instance) in [
        ("a field `account` beside the message's", account),
        ("a message that lacks `drive`", no_drive),
        ("a message that lacks `repositories`", no_repositories),
    ] {
        assert!(
            !fails_in("v3", "DriveRepositories", &instance).is_empty(),
            "the schema takes {case}: {instance}"
        );
        assert_eq!(
            serde_json::from_value::<v3::DriveRepositories>(instance).is_ok(),
            case.contains(" beside "),
            "how v3.DriveRepositories reads {case}"
        );
    }
}

/// A capacity of version 1 as version 4 gives it: each stream waiting on no
/// stage.
fn four(capacity: &Value) -> Value {
    let mut four = capacity.clone();
    for stream in four["streams"].as_array_mut().expect("the streams") {
        stream["waiting"] = json!([]);
    }
    four
}

/// host-socket-schema's "Instances that read" and "Instances that do not
/// read" of version 4's host and streams: they take version 1's forms and
/// ranges, held with version 4's own files alone and nothing fetched
/// (flume-hosts-socket-version-4-carries-each-accounts-waiting-stages-and-the-clouds-spoken-versions).
#[test]
fn version_fours_host_and_streams_take_version_ones_forms() {
    let sixteen = four(&streams(16));
    for (case, taken) in [
        ("a full host", four(&full())),
        ("an unbounded host", four(&unbounded())),
        ("the greatest of each", four(&greatest())),
        ("16 streams, one named in 64 characters", sixteen.clone()),
    ] {
        assert_eq!(
            fails_in("v4", "Capacity", &taken),
            Vec::<Failure>::new(),
            "{case}"
        );
        serde_json::from_value::<v4::Capacity>(taken.clone())
            .unwrap_or_else(|error| panic!("v4.Capacity refuses {case}: {error}"));
    }

    let mut seventeen = sixteen.clone();
    seventeen["streams"]
        .as_array_mut()
        .expect("the streams")
        .push(sixteen["streams"][1].clone());
    for (case, instance, at, keyword) in [
        (
            "a bound of 0",
            with(&four(&full()), "/bound", 0.into()),
            "/bound",
            "minimum",
        ),
        (
            "a room of -1",
            with(&four(&full()), "/room", (-1).into()),
            "/room",
            "minimum",
        ),
        (
            "a priority of 1.5",
            with(&four(&unbounded()), "/streams/0/priority", 1.5.into()),
            "/streams/0/priority",
            "type",
        ),
        (
            "a running of 2^53",
            with(&four(&full()), "/running", (GREATEST + 1).into()),
            "/running",
            "maximum",
        ),
        ("17 streams", seventeen, "/streams", "maxItems"),
        (
            "a stream named in 65 characters",
            with(&sixteen, "/streams/0/name", "s".repeat(65).into()),
            "/streams/0/name",
            "maxLength",
        ),
        (
            "a stream named by the empty string",
            with(&four(&full()), "/streams/0/name", "".into()),
            "/streams/0/name",
            "minLength",
        ),
    ] {
        let failed = fails_in("v4", "Capacity", &instance);
        assert_eq!(failed, [failure(at, keyword)], "{case}");
    }
}

/// A stage that waits at line `line`, lacking `lacks`, of the place whose
/// id is `line` in 32 hexadecimal digits.
fn stage(line: u64, lacks: &str) -> Value {
    json!({
        "place": format!("{line:032x}"),
        "stage": "code",
        "line": line,
        "lacks": lacks,
    })
}

/// A full host of version 4 whose one stream waits on `waiting`.
fn waiting(waiting: Vec<Value>) -> Value {
    let mut capacity = four(&full());
    capacity["streams"][0]["waiting"] = Value::Array(waiting);
    capacity
}

/// host-socket-schema's "Waiting stages that read" and "Waiting stages that
/// do not read": a stream waits on 64 stages at most, each with its
/// place's id in flume's store, its stage, its line and the room it lacks
/// (the-cloud-shows-flumes-own-start-order-of-the-waiting-stages).
#[test]
fn a_waiting_stage_takes_its_forms() {
    let sixty_four = waiting((1..=64).map(|line| stage(line, "host")).collect());
    let mut longest = stage(GREATEST, "stream");
    longest["stage"] = "s".repeat(300).into();
    for (case, taken) in [
        ("64 stages", sixty_four.clone()),
        (
            "a stage of 300 characters at line 2^53 − 1",
            waiting(vec![longest]),
        ),
        (
            "a stage lacking each room",
            waiting(vec![
                stage(1, "host"),
                stage(2, "stream"),
                stage(3, "label"),
                stage(4, "pool"),
            ]),
        ),
    ] {
        assert_eq!(
            fails_in("v4", "Capacity", &taken),
            Vec::<Failure>::new(),
            "{case}"
        );
        serde_json::from_value::<v4::Capacity>(taken.clone())
            .unwrap_or_else(|error| panic!("v4.Capacity refuses {case}: {error}"));
    }

    let mut sixty_five = sixty_four.clone();
    sixty_five["streams"][0]["waiting"]
        .as_array_mut()
        .expect("the waiting stages")
        .push(stage(65, "host"));
    let one = waiting(vec![stage(1, "host")]);
    let at = "/streams/0/waiting/0";
    for (case, instance, at, keyword) in [
        (
            "65 stages",
            sixty_five,
            "/streams/0/waiting".to_string(),
            "maxItems",
        ),
        (
            "a place of 31 digits",
            with(&one, &format!("{at}/place"), "0".repeat(31).into()),
            format!("{at}/place"),
            "pattern",
        ),
        (
            "a place holding `A`",
            with(
                &one,
                &format!("{at}/place"),
                format!("{}A", "0".repeat(31)).into(),
            ),
            format!("{at}/place"),
            "pattern",
        ),
        (
            "an empty stage",
            with(&one, &format!("{at}/stage"), "".into()),
            format!("{at}/stage"),
            "minLength",
        ),
        (
            "a stage of 301 characters",
            with(&one, &format!("{at}/stage"), "s".repeat(301).into()),
            format!("{at}/stage"),
            "maxLength",
        ),
        (
            "a line of 0",
            with(&one, &format!("{at}/line"), 0.into()),
            format!("{at}/line"),
            "minimum",
        ),
        (
            "a line of 1.5",
            with(&one, &format!("{at}/line"), 1.5.into()),
            format!("{at}/line"),
            "type",
        ),
        (
            "a stage that lacks `kept-free`",
            with(&one, &format!("{at}/lacks"), "kept-free".into()),
            format!("{at}/lacks"),
            "enum",
        ),
    ] {
        let failed = fails_in("v4", "Capacity", &instance);
        assert_eq!(failed, [failure(&at, keyword)], "{case}");
    }
}

/// host-socket-schema's "Versions that read" and "Versions that do not
/// read": the cloud names at most 64 versions of the socket, each a whole
/// number from 1, and may name one twice
/// (flume-hosts-socket-version-4-carries-each-accounts-waiting-stages-and-the-clouds-spoken-versions).
#[test]
fn the_spoken_versions_take_their_forms() {
    let sixty_four: Vec<u64> = (1..=64).collect();
    for (case, taken) in [
        ("1, 2, 3 and 4", json!({ "versions": [1, 2, 3, 4] })),
        ("none", json!({ "versions": [] })),
        ("64 versions", json!({ "versions": sixty_four })),
        // The schema says nothing of a version given twice: flume host
        // takes the list as a set.
        ("4 twice", json!({ "versions": [4, 4] })),
    ] {
        assert_eq!(
            fails_in("v4", "Spoken", &taken),
            Vec::<Failure>::new(),
            "{case}"
        );
        serde_json::from_value::<v4::Spoken>(taken.clone())
            .unwrap_or_else(|error| panic!("v4.Spoken refuses {case}: {error}"));
    }

    let sixty_five: Vec<u64> = (1..=65).collect();
    for (case, instance, at, keyword) in [
        (
            "65 versions",
            json!({ "versions": sixty_five }),
            "/versions",
            "maxItems",
        ),
        (
            "a version of 0",
            json!({ "versions": [0] }),
            "/versions/0",
            "minimum",
        ),
        (
            "a version of 1.5",
            json!({ "versions": [1.5] }),
            "/versions/0",
            "type",
        ),
        (
            "a version of 2^53",
            json!({ "versions": [GREATEST + 1] }),
            "/versions/0",
            "maximum",
        ),
        (
            "a version given as the string \"4\"",
            json!({ "versions": ["4"] }),
            "/versions/0",
            "type",
        ),
    ] {
        let failed = fails_in("v4", "Spoken", &instance);
        assert_eq!(failed, [failure(at, keyword)], "{case}");
    }
}

/// host-socket-schema's "A field beside a message's, a stream's or a
/// stage's": version 4's messages, their streams and their waiting stages
/// are closed, and refuse one that lacks a field it requires.
/// The type reads past a field that its schema does not name, which the
/// schema alone refuses (a-reader-ignores-properties-its-pinned-set-lacks).
#[test]
fn version_four_is_closed() {
    let one = waiting(vec![stage(1, "host")]);
    let mut host = one.clone();
    host["host"] = "deneb".into();
    let mut labels = one.clone();
    labels["streams"][0]["labels"] = json!(["fast"]);
    let mut label = one.clone();
    label["streams"][0]["waiting"][0]["label"] = "fast".into();
    let mut no_waiting = one.clone();
    no_waiting["streams"][0]
        .as_object_mut()
        .expect("a stream")
        .remove("waiting");
    let mut no_line = one.clone();
    no_line["streams"][0]["waiting"][0]
        .as_object_mut()
        .expect("a waiting stage")
        .remove("line");
    for (case, instance) in [
        ("a field `host` beside the capacity's", host),
        ("a field `labels` beside a stream's", labels),
        ("a field `label` beside a waiting stage's", label),
        ("a stream that lacks `waiting`", no_waiting),
        ("a waiting stage that lacks `line`", no_line),
    ] {
        assert!(
            !fails_in("v4", "Capacity", &instance).is_empty(),
            "the schema takes {case}: {instance}"
        );
        assert_eq!(
            serde_json::from_value::<v4::Capacity>(instance).is_ok(),
            case.contains(" beside "),
            "how v4.Capacity reads {case}"
        );
    }

    let account = json!({ "versions": [4], "account": "acct-1" });
    let no_versions = json!({});
    for (case, instance) in [
        ("a field `account` beside the versions'", account),
        ("versions that lack `versions`", no_versions),
    ] {
        assert!(
            !fails_in("v4", "Spoken", &instance).is_empty(),
            "the schema takes {case}: {instance}"
        );
        assert_eq!(
            serde_json::from_value::<v4::Spoken>(instance).is_ok(),
            case.contains(" beside "),
            "how v4.Spoken reads {case}"
        );
    }
}

/// A follow of version 7 on `channel`, its id `id`, reading `repositories`.
fn follow(id: &str, channel: &str, repositories: Value) -> Value {
    json!({ "id": id, "channel": channel, "repositories": repositories })
}

/// A follow's id: a lowercase UUID of version 4.
const FOLLOW: &str = "4f1c2a9e-8b3d-4c5e-9a7f-1b2c3d4e5f60";

/// One drive's follows of version 7.
fn drive_follows(follows: Vec<Value>) -> Value {
    json!({ "drive": "drv-a", "follows": follows })
}

/// host-socket-schema's "Follows that read" and "Follows that do not
/// read": a follow's id is a lowercase UUID of version 4, its channel 1 to
/// 64 letters, digits, `.`, `_` or `-`, its repositories `<owner>/<name>`
/// as version 3 reads them, each with 1 to 64 packages of GitHub's Package
/// URL in lower case, and a drive names at most 256 follows.
#[test]
fn version_sevens_follows_take_their_forms() {
    let web = json!([{ "name": "MadSwan/Web-App", "packages": ["pkg:github/madswan/web-app"] }]);
    let many: Vec<Value> = (0..256)
        .map(|_| follow(FOLLOW, "stable", json!([])))
        .collect();
    for (case, taken) in [
        (
            "one follow on stable reading MadSwan/Web-App",
            drive_follows(vec![follow(FOLLOW, "stable", web.clone())]),
        ),
        ("no follow", drive_follows(vec![])),
        (
            "a follow that reads no repository",
            drive_follows(vec![follow(FOLLOW, "stable", json!([]))]),
        ),
        ("256 follows", drive_follows(many.clone())),
    ] {
        assert_eq!(
            fails_in("v7", "DriveFollows", &taken),
            Vec::<Failure>::new(),
            "{case}"
        );
        serde_json::from_value::<v7::DriveFollows>(taken.clone())
            .unwrap_or_else(|error| panic!("v7.DriveFollows refuses {case}: {error}"));
    }

    let reads = |name: &str, packages: Value| json!([{ "name": name, "packages": packages }]);
    let mut followed = follow(FOLLOW, "stable", json!([]));
    followed["followed"] = "drv-b".into();
    let mut too_many = many;
    too_many.push(follow(FOLLOW, "stable", json!([])));
    for (case, instance, at, keyword) in [
        (
            "a follow whose id is FOLLOW-1",
            drive_follows(vec![follow("FOLLOW-1", "stable", json!([]))]),
            "/follows/0/id",
            "pattern",
        ),
        (
            "a follow on `next release`",
            drive_follows(vec![follow(FOLLOW, "next release", json!([]))]),
            "/follows/0/channel",
            "pattern",
        ),
        (
            "a repository named atlas",
            drive_follows(vec![follow(
                FOLLOW,
                "stable",
                reads("atlas", json!(["pkg:github/madswan/atlas"])),
            )]),
            "/follows/0/repositories/0/name",
            "pattern",
        ),
        (
            "a repository of no package",
            drive_follows(vec![follow(
                FOLLOW,
                "stable",
                reads("madswan/web", json!([])),
            )]),
            "/follows/0/repositories/0/packages",
            "minItems",
        ),
        (
            "a package pkg:npm/react",
            drive_follows(vec![follow(
                FOLLOW,
                "stable",
                reads("madswan/web", json!(["pkg:npm/react"])),
            )]),
            "/follows/0/repositories/0/packages/0",
            "pattern",
        ),
        (
            "a package pkg:github/MadSwan/web",
            drive_follows(vec![follow(
                FOLLOW,
                "stable",
                reads("madswan/web", json!(["pkg:github/MadSwan/web"])),
            )]),
            "/follows/0/repositories/0/packages/0",
            "pattern",
        ),
        (
            "a follow holding followed",
            drive_follows(vec![followed]),
            "/follows/0",
            "additionalProperties",
        ),
        (
            "257 follows",
            drive_follows(too_many),
            "/follows",
            "maxItems",
        ),
    ] {
        let refused =
            check("v7.DriveFollows", &instance).expect_err(&format!("the check takes {case}"));
        let words = refused.to_string();
        assert!(
            words.contains("v7.DriveFollows") && words.contains(at),
            "{case}: {refused}"
        );
        assert_eq!(
            fails_in("v7", "DriveFollows", &instance),
            [failure(at, keyword)],
            "{case}"
        );
    }
}

/// One tool of version 5, `name` at `version`.
fn tool(name: &str, version: &str) -> Value {
    json!({ "name": name, "version": version })
}

/// The host's versions of version 5: the set at `set`, or null, and
/// `tools`.
fn versions(set: Value, tools: Vec<Value>) -> Value {
    json!({ "set": set, "tools": tools })
}

/// `count` tools of version 5, each named for its place, at `1.0.0`.
fn tools(count: usize) -> Vec<Value> {
    (0..count)
        .map(|n| tool(&format!("tool-{n}"), "1.0.0"))
        .collect()
}

/// host-socket-schema's "Versions that read" and "Versions that do not
/// read": the set's version is a version or null, each tool's name is 1
/// to 64 lowercase letters, digits and `-`, a letter or a digit first, a
/// version 1 to 64 characters, a digit first, then letters, digits, `.`,
/// `+`, `_` and `-`, the host names 1 to 64 tools, and the message and
/// each tool hold no field they do not name
/// (flume-hosts-socket-version-5-carries-the-hosts-set-and-tool-versions).
#[test]
fn version_fives_versions_and_tools_take_their_forms() {
    let flume = || vec![tool("flume", "0.51.4")];
    let longest = format!("0{}", "1".repeat(63));
    for (case, taken) in [
        ("the set at 0.55.4", versions("0.55.4".into(), flume())),
        ("no set", versions(Value::Null, flume())),
        (
            "the set at 0.56.0-beta.1+build.7",
            versions("0.56.0-beta.1+build.7".into(), flume()),
        ),
        (
            "the set at a version of 64 characters",
            versions(longest.clone().into(), flume()),
        ),
        (
            "a tool at 0-unstable-2026-12-01",
            versions("0.55.4".into(), vec![tool("weir", "0-unstable-2026-12-01")]),
        ),
        (
            "a tool named timber-action",
            versions("0.55.4".into(), vec![tool("timber-action", "2.1.4")]),
        ),
        ("64 tools", versions("0.55.4".into(), tools(64))),
    ] {
        assert_eq!(
            fails_in("v5", "Versions", &taken),
            Vec::<Failure>::new(),
            "{case}"
        );
        check("v5.Versions", &taken).unwrap_or_else(|refused| panic!("{case}: {refused}"));
        let read: v5::Versions = serde_json::from_value(taken.clone())
            .unwrap_or_else(|error| panic!("v5.Versions refuses {case}: {error}"));
        assert_eq!(serde_json::to_value(&read).unwrap(), taken, "{case}");
    }

    let mut host = versions("0.55.4".into(), flume());
    host["host"] = "deneb".into();
    let mut path = tool("flume", "0.51.4");
    path["path"] = "/run/current-system/sw/bin/flume".into();
    for (case, instance, at) in [
        (
            "the set at v0.55.4",
            versions("v0.55.4".into(), flume()),
            "/set",
        ),
        (
            "the set at the empty string",
            versions("".into(), flume()),
            "/set",
        ),
        (
            "the set at a version of 65 characters",
            versions(format!("{longest}1").into(), flume()),
            "/set",
        ),
        (
            "a tool at latest",
            versions("0.55.4".into(), vec![tool("weir", "latest")]),
            "/tools/0/version",
        ),
        ("no tool", versions("0.55.4".into(), vec![]), "/tools"),
        ("65 tools", versions("0.55.4".into(), tools(65)), "/tools"),
        (
            "a tool named Weir",
            versions("0.55.4".into(), vec![tool("Weir", "0.125.0")]),
            "/tools/0/name",
        ),
        (
            "a tool named -flume",
            versions("0.55.4".into(), vec![tool("-flume", "0.51.4")]),
            "/tools/0/name",
        ),
        (
            "a tool named `flume host`",
            versions("0.55.4".into(), vec![tool("flume host", "0.51.4")]),
            "/tools/0/name",
        ),
        ("a field `host` beside the versions'", host, ""),
        (
            "a field `path` beside a tool's",
            versions("0.55.4".into(), vec![path]),
            "/tools/0",
        ),
    ] {
        let refused =
            check("v5.Versions", &instance).expect_err(&format!("the check takes {case}"));
        let words = refused.to_string();
        assert!(
            words.contains("v5.Versions") && words.contains(at),
            "{case}: {refused}"
        );
        let failed = fails_in("v5", "Versions", &instance);
        assert!(
            !failed.is_empty() && failed.iter().all(|failure| failure.at == at),
            "{case}: {failed:?}"
        );
    }
}

/// A `v8.Drives` of `count` drives, each with one store.
fn drives_with_stores(count: usize) -> Value {
    let drives: Vec<Value> = (0..count)
        .map(|n| json!({ "id": format!("drv-{n}"), "stores": ["flume"] }))
        .collect();
    json!({ "drives": drives })
}

/// host-socket-schema's "Drives that read" and "Drives that do not read":
/// `v8.Drives` holds at most 256 drives, each with its stores, each store a
/// lowercase letter and then at most 31 lowercase letters and digits, and no
/// field that it does not name
/// (a-stores-schema-gives-only-limits-both-ends-check).
#[test]
fn version_eights_drives_take_their_forms() {
    let of = |stores: Value| json!({ "drives": [{ "id": "drv-a", "stores": stores }] });
    for (case, taken) in [
        (
            "a drive of two stores",
            json!({ "drives": [{ "id": "drv-a", "name": "atlas", "stores": ["flume", "timber"] }] }),
        ),
        ("a drive of no name and no stores", of(json!([]))),
        ("a store of 32 characters", of(json!(["s".repeat(32)]))),
        ("no drive", drives_with_stores(0)),
        ("256 drives", drives_with_stores(256)),
    ] {
        assert_eq!(
            fails_in("v8", "Drives", &taken),
            Vec::<Failure>::new(),
            "{case}"
        );
        serde_json::from_value::<v8::Drives>(taken)
            .unwrap_or_else(|error| panic!("v8.Drives refuses {case}: {error}"));
    }

    let mut beside = of(json!(["flume"]));
    beside["account"] = "acct-1".into();
    for (case, refused, at, keyword) in [
        (
            "a drive that has no stores",
            json!({ "drives": [{ "id": "drv-a" }] }),
            "/drives/0",
            "required",
        ),
        (
            "a store Flume",
            of(json!(["Flume"])),
            "/drives/0/stores/0",
            "pattern",
        ),
        (
            "a store no-store",
            of(json!(["no-store"])),
            "/drives/0/stores/0",
            "pattern",
        ),
        (
            "a store of 33 characters",
            of(json!(["s".repeat(33)])),
            "/drives/0/stores/0",
            "pattern",
        ),
        (
            "a drive holding repositories",
            json!({ "drives": [{ "id": "drv-a", "stores": [], "repositories": [] }] }),
            "/drives/0",
            "additionalProperties",
        ),
        (
            "a field account beside drives",
            beside,
            "",
            "additionalProperties",
        ),
        ("257 drives", drives_with_stores(257), "/drives", "maxItems"),
    ] {
        assert_eq!(
            fails_in("v8", "Drives", &refused),
            vec![failure(at, keyword)],
            "{case}"
        );
        let words = check("v8.Drives", &refused)
            .expect_err("the check refuses it")
            .to_string();
        assert!(
            words.contains("v8.Drives") && words.contains(at),
            "{case}: {words}"
        );
    }
}
