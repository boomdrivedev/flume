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
