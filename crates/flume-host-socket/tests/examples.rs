//! Each example of each message of the socket's schema, in every version,
//! passes its JSON Schema and reads through the message's generated Rust
//! type back as the same JSON; and the schema takes each value in its range
//! and refuses what no message may carry, with the version's files alone
//! and nothing fetched
//! (each-stores-schema-is-closed-json-schema-one-folder-per-version).

use flume_host_socket::{v1, v2};
use jsonschema::{Retrieve, Uri, Validator};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};
use std::path::PathBuf;

/// The folder of the schema.
fn schema() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("schema")
}

/// The file `file` of the version `version`, `v1` or `v2`, as JSON.
fn read(version: &str, file: &str) -> Value {
    let path = schema().join(version).join(file);
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// Gives a version's `shared.schema.json` for the references to it, and
/// fetches nothing.
struct Shared(Value);

impl Retrieve for Shared {
    fn retrieve(
        &self,
        uri: &Uri<String>,
    ) -> Result<Value, Box<dyn std::error::Error + Send + Sync>> {
        if uri.path().as_str().ends_with("/shared.schema.json") {
            Ok(self.0.clone())
        } else {
            Err(format!("{uri} is no file of the version").into())
        }
    }
}

/// The validator of a message's JSON Schema in its version.
fn validator(version: &str, message: &str) -> Validator {
    jsonschema::options()
        .with_draft(jsonschema::Draft::Draft202012)
        .with_retriever(Shared(read(version, "shared.schema.json")))
        .build(&read(version, &format!("{message}.schema.json")))
        .unwrap_or_else(|error| panic!("{version}.{message}'s schema: {error}"))
}

/// Each way `instance` fails the message's JSON Schema, by where.
fn fails_in(version: &str, message: &str, instance: &Value) -> Vec<String> {
    validator(version, message)
        .iter_errors(instance)
        .map(|error| format!("{} at {}", error, error.instance_path()))
        .collect()
}

/// Each way `instance` fails the JSON Schema of version 1's `message`.
fn fails(message: &str, instance: &Value) -> Vec<String> {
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
            Vec::<String>::new(),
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
/// `<version>.<Name>`, sorted.
fn on_disk() -> Vec<String> {
    names(schema())
        .into_iter()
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
    ];
    for (name, count) in held {
        assert!(count >= 1, "{name} gives no example");
    }
    // Repositories gives an example with no names among its examples.
    let repositories = read("v2", "Repositories.schema.json")["examples"].clone();
    assert!(
        repositories.as_array().is_some_and(|examples| examples
            .iter()
            .any(|example| example["repositories"] == json!([]))),
        "v2.Repositories gives no example with no names"
    );
    // Every version, and every message's file of it, is among them.
    let names: Vec<&str> = held.iter().map(|(name, _)| *name).collect();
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
        assert_eq!(fails("Capacity", &taken), Vec::<String>::new(), "{case}");
        serde_json::from_value::<v1::Capacity>(taken.clone())
            .unwrap_or_else(|error| panic!("v1.Capacity refuses {case}: {error}"));
    }

    let mut seventeen = sixteen.clone();
    seventeen["streams"]
        .as_array_mut()
        .expect("the streams")
        .push(sixteen["streams"][1].clone());
    let refused = [
        ("a bound of 0", with(&full(), "/bound", 0.into()), "/bound"),
        ("a room of -1", with(&full(), "/room", (-1).into()), "/room"),
        (
            "a stream's running of -1",
            with(&full(), "/streams/0/running", (-1).into()),
            "/streams/0/running",
        ),
        (
            "a stream's bound of 0",
            with(&full(), "/streams/0/bound", 0.into()),
            "/streams/0/bound",
        ),
        (
            "a priority of 1.5",
            with(&unbounded(), "/streams/0/priority", 1.5.into()),
            "/streams/0/priority",
        ),
        (
            "a running of 2^53",
            with(&full(), "/running", (GREATEST + 1).into()),
            "/running",
        ),
        (
            "a stream's priority of 2^53",
            with(&full(), "/streams/0/priority", (GREATEST + 1).into()),
            "/streams/0/priority",
        ),
        ("17 streams", seventeen, "/streams"),
        (
            "a stream named in 65 characters",
            with(&sixteen, "/streams/0/name", "s".repeat(65).into()),
            "/streams/0/name",
        ),
        (
            "a stream named by the empty string",
            with(&full(), "/streams/0/name", "".into()),
            "/streams/0/name",
        ),
    ];
    for (case, instance, at) in refused {
        let failed = fails("Capacity", &instance);
        assert!(!failed.is_empty(), "the schema takes {case}: {instance}");
        assert!(
            failed
                .iter()
                .all(|failure| failure.ends_with(&format!(" at {at}"))),
            "{case} fails elsewhere than {at}: {failed:?}"
        );
    }
}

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
        assert!(
            serde_json::from_value::<v1::Capacity>(instance).is_err(),
            "v1.Capacity takes {case}"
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
        Vec::<String>::new(),
        "256 drives, the longest id and name, and a drive with no name"
    );
    serde_json::from_value::<v2::Drives>(longest.clone())
        .unwrap_or_else(|error| panic!("v2.Drives refuses 256 drives: {error}"));

    for (case, message, instance, at) in [
        ("257 drives", "Drives", drives(257), "/drives"),
        (
            "a drive whose id is empty",
            "Drives",
            with(&longest, "/drives/0/id", "".into()),
            "/drives/0/id",
        ),
        (
            "a drive whose id is 129 characters",
            "Drives",
            with(&longest, "/drives/0/id", "d".repeat(129).into()),
            "/drives/0/id",
        ),
        (
            "a drive whose name is empty",
            "Drives",
            with(&longest, "/drives/0/name", "".into()),
            "/drives/0/name",
        ),
        (
            "a drive whose name is 65 characters",
            "Drives",
            with(&longest, "/drives/0/name", "n".repeat(65).into()),
            "/drives/0/name",
        ),
        (
            "repositories whose drive is empty",
            "Repositories",
            json!({ "drive": "", "repositories": [] }),
            "/drive",
        ),
    ] {
        let failed = fails_in("v2", message, &instance);
        assert!(!failed.is_empty(), "the schema takes {case}");
        assert!(
            failed
                .iter()
                .all(|failure| failure.ends_with(&format!(" at {at}"))),
            "{case} fails elsewhere than {at}: {failed:?}"
        );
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
            Vec::<String>::new(),
            "{case}"
        );
        serde_json::from_value::<v2::Repositories>(instance)
            .unwrap_or_else(|error| panic!("v2.Repositories refuses {case}: {error}"));
    }

    let mut too_many = many(512);
    too_many.push("owner/one-more".into());
    for (case, names, at) in [
        (
            "a name of no owner",
            vec!["flume".to_string()],
            "/repositories/0",
        ),
        (
            "an owner that begins with -",
            vec!["-a/b".into()],
            "/repositories/0",
        ),
        (
            "a name of three parts",
            vec!["a/b/c".into()],
            "/repositories/0",
        ),
        (
            "a name with a space",
            vec!["a/b c".into()],
            "/repositories/0",
        ),
        (
            "an owner of 40 characters",
            vec![format!("{}/b", "o".repeat(40))],
            "/repositories/0",
        ),
        (
            "a name of 101 characters",
            vec![format!("a/{}", "n".repeat(101))],
            "/repositories/0",
        ),
        ("513 names", too_many, "/repositories"),
    ] {
        let failed = fails_in("v2", "Repositories", &repositories(&names));
        assert!(!failed.is_empty(), "the schema takes {case}");
        assert!(
            failed
                .iter()
                .all(|failure| failure.ends_with(&format!(" at {at}"))),
            "{case} fails elsewhere than {at}: {failed:?}"
        );
    }
}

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
        assert!(
            serde_json::from_value::<v2::Drives>(instance).is_err(),
            "v2.Drives takes {case}"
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
        assert!(
            serde_json::from_value::<v2::Repositories>(instance).is_err(),
            "v2.Repositories takes {case}"
        );
    }
}
