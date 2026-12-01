//! Each example of each event of flume's store's schema passes its JSON
//! Schema and reads through the event's generated Rust type back as the
//! same JSON; and the schema refuses what no event may carry
//! (a-tools-store-carries-only-the-fields-its-schema-names,
//! a-tools-store-holds-no-repository-content).

use flume_events::v1;
use jsonschema::{Retrieve, Uri, Validator};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};
use std::path::PathBuf;

/// The folder of version 1 of the schema.
fn version_one() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("schema/v1")
}

fn read(file: &str) -> Value {
    let path = version_one().join(file);
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// Gives a version's `shared.schema.json` for the references to it.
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

/// The validator of an event's JSON Schema, its formats checked.
fn validator(event: &str) -> Validator {
    jsonschema::options()
        .with_draft(jsonschema::Draft::Draft202012)
        .should_validate_formats(true)
        .with_retriever(Shared(read("shared.schema.json")))
        .build(&read(&format!("{event}.schema.json")))
        .unwrap_or_else(|error| panic!("{event}'s schema: {error}"))
}

/// Each way `instance` fails the event's JSON Schema, by where.
fn fails(event: &str, instance: &Value) -> Vec<String> {
    validator(event)
        .iter_errors(instance)
        .map(|error| format!("{} at {}", error, error.instance_path()))
        .collect()
}

/// Holds each example of the event `name` to its schema, and reads it
/// through `T` and back as the same JSON.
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

#[test]
fn each_example_reads_through_its_type_and_its_schema() {
    let held = [
        ("PlaceLaunched", holds::<v1::PlaceLaunched>("PlaceLaunched")),
        (
            "PlacePhaseChanged",
            holds::<v1::PlacePhaseChanged>("PlacePhaseChanged"),
        ),
        ("PlaceRemoved", holds::<v1::PlaceRemoved>("PlaceRemoved")),
        ("StageChanged", holds::<v1::StageChanged>("StageChanged")),
        ("QuestionAsked", holds::<v1::QuestionAsked>("QuestionAsked")),
        (
            "QuestionAnswered",
            holds::<v1::QuestionAnswered>("QuestionAnswered"),
        ),
        ("EndRecorded", holds::<v1::EndRecorded>("EndRecorded")),
        ("LaunchOffered", holds::<v1::LaunchOffered>("LaunchOffered")),
        ("LeaseTaken", holds::<v1::LeaseTaken>("LeaseTaken")),
        (
            "LiveControlAsked",
            holds::<v1::LiveControlAsked>("LiveControlAsked"),
        ),
        (
            "LiveControlAnswered",
            holds::<v1::LiveControlAnswered>("LiveControlAnswered"),
        ),
    ];
    // Every event file of the version is among them.
    let mut files: Vec<String> = std::fs::read_dir(version_one())
        .expect("version 1's folder")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter_map(|name| name.strip_suffix(".schema.json").map(str::to_string))
        .filter(|name| name != "shared")
        .collect();
    files.sort();
    let mut names: Vec<String> = held.iter().map(|(name, _)| name.to_string()).collect();
    names.sort();
    assert_eq!(files, names);
}

#[test]
fn the_schema_refuses_what_no_event_may_carry() {
    // A live control is one act of five: `restart` is none of them.
    let restart = json!({
        "id": "ctl-0009",
        "control": { "act": "restart", "stream": "default" },
        "at": "2026-11-30T09:00:00Z"
    });
    assert!(!fails("LiveControlAsked", &restart).is_empty());

    // A repository is named by its `owner/name` alone, never a path.
    let mut launched = read("PlaceLaunched.schema.json")["examples"][0].clone();
    launched["repository"] = json!("/Users/a/atlas");
    let failed = fails("PlaceLaunched", &launched);
    assert!(
        failed.iter().any(|failure| failure.contains("/repository")),
        "{failed:?}"
    );
    launched["repository"] = json!("madswan/atlas");
    assert_eq!(fails("PlaceLaunched", &launched), Vec::<String>::new());

    // A field the schema does not name is refused, by the schema and the
    // type alike.
    launched["path"] = json!("/Users/a/atlas/places/fix--a");
    assert!(!fails("PlaceLaunched", &launched).is_empty());
    assert!(serde_json::from_value::<v1::PlaceLaunched>(launched).is_err());
}
