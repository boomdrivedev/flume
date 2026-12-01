//! Each example of each message of the socket's schema passes its JSON
//! Schema and reads through the message's generated Rust type back as the
//! same JSON; and the schema takes each value in its range and refuses
//! what no capacity may carry
//! (each-stores-schema-is-closed-json-schema-one-folder-per-version).

use flume_host_socket::v1;
use jsonschema::{Retrieve, Uri, Validator};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;
use std::path::PathBuf;

/// The folder of the schema.
fn schema() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("schema")
}

/// The folder of version 1 of the schema.
fn version_one() -> PathBuf {
    schema().join("v1")
}

fn read(file: &str) -> Value {
    let path = version_one().join(file);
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

/// The validator of a message's JSON Schema in version 1.
fn validator(message: &str) -> Validator {
    jsonschema::options()
        .with_draft(jsonschema::Draft::Draft202012)
        .with_retriever(Shared(read("shared.schema.json")))
        .build(&read(&format!("{message}.schema.json")))
        .unwrap_or_else(|error| panic!("{message}'s schema: {error}"))
}

/// Each way `instance` fails the message's JSON Schema, by where.
fn fails(message: &str, instance: &Value) -> Vec<String> {
    validator(message)
        .iter_errors(instance)
        .map(|error| format!("{} at {}", error, error.instance_path()))
        .collect()
}

/// Holds each example of the message `name` to its schema, and reads it
/// through `T` and back as the same JSON; gives how many it held.
fn holds<T: Serialize + DeserializeOwned>(name: &str) -> usize {
    let examples = read(&format!("{name}.schema.json"))["examples"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert!(!examples.is_empty(), "{name} gives no example");
    for example in &examples {
        assert_eq!(
            fails(name, example),
            Vec::<String>::new(),
            "{name}: {example}"
        );
        let read: T = serde_json::from_value(example.clone())
            .unwrap_or_else(|error| panic!("v1.{name} refuses {example}: {error}"));
        assert_eq!(&serde_json::to_value(&read).unwrap(), example, "v1.{name}");
    }
    examples.len()
}

/// The names of the folders under the schema, and of the messages' files
/// of version 1, each without its ending.
fn on_disk() -> (Vec<String>, Vec<String>) {
    let names = |dir: PathBuf| -> Vec<String> {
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
    };
    let messages = names(version_one())
        .into_iter()
        .filter_map(|name| name.strip_suffix(".schema.json").map(str::to_string))
        .filter(|name| name != "shared")
        .collect();
    (names(schema()), messages)
}

#[test]
fn each_example_reads_through_its_type_and_its_schema() {
    let held = [("Capacity", holds::<v1::Capacity>("Capacity"))];
    for (name, count) in held {
        assert!(count >= 1, "{name} gives no example");
    }
    // Every version, and every message's file of it, is among them.
    let (versions, messages) = on_disk();
    assert_eq!(versions, ["v1"], "the schema's versions");
    let names: Vec<&str> = held.iter().map(|(name, _)| *name).collect();
    assert_eq!(messages, names, "version 1's messages");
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
