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
        ("PlaceEnded", holds::<v1::PlaceEnded>("PlaceEnded")),
        ("StageStarted", holds::<v1::StageStarted>("StageStarted")),
        ("StageEnded", holds::<v1::StageEnded>("StageEnded")),
        ("QuestionAsked", holds::<v1::QuestionAsked>("QuestionAsked")),
        (
            "QuestionAnswered",
            holds::<v1::QuestionAnswered>("QuestionAnswered"),
        ),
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

/// The fields the event `name`'s schema requires, sorted.
fn required(name: &str) -> Vec<String> {
    let mut required: Vec<String> = read(&format!("{name}.schema.json"))["required"]
        .as_array()
        .expect("the fields it requires")
        .iter()
        .filter_map(|field| field.as_str().map(str::to_string))
        .collect();
    required.sort_unstable();
    required
}

#[test]
fn place_launched_holds_the_launchs_facts_alone() {
    let mut facts = [
        "place",
        "lease",
        "name",
        "kind",
        "repository",
        "branch",
        "base",
        "launched_at",
    ];
    facts.sort_unstable();
    assert_eq!(required("PlaceLaunched"), facts);
    let example = &read("PlaceLaunched.schema.json")["examples"][0];
    let mut streamed = example.clone();
    streamed["stream"] = json!("default");
    assert!(!fails("PlaceLaunched", &streamed).is_empty(), "{streamed}");
    let mut timeless = example.clone();
    timeless["launched_at"] = Value::Null;
    assert!(!fails("PlaceLaunched", &timeless).is_empty(), "{timeless}");
    let mut renamed = example.clone();
    let at = renamed["launched_at"].take();
    renamed.as_object_mut().unwrap().remove("launched_at");
    renamed["at"] = at;
    assert!(!fails("PlaceLaunched", &renamed).is_empty(), "{renamed}");
}

#[test]
fn place_ended_holds_the_works_end() {
    let mut facts = ["place", "lease", "outcome", "commit", "ended_at"];
    facts.sort_unstable();
    assert_eq!(required("PlaceEnded"), facts);
    let example = &read("PlaceEnded.schema.json")["examples"][0];
    for outcome in ["landed", "dropped", "done", "refused"] {
        let mut ended = example.clone();
        ended["outcome"] = json!(outcome);
        assert_eq!(fails("PlaceEnded", &ended), Vec::<String>::new(), "{ended}");
    }
    let mut gone = example.clone();
    gone["outcome"] = json!("gone");
    assert!(!fails("PlaceEnded", &gone).is_empty(), "{gone}");
    let mut worded = example.clone();
    let outcome = worded["outcome"].take();
    worded.as_object_mut().unwrap().remove("outcome");
    worded["word"] = outcome;
    assert!(!fails("PlaceEnded", &worded).is_empty(), "{worded}");
}

#[test]
fn stage_started_holds_the_runs_start() {
    let mut facts = ["run_id", "place", "lease", "stage", "run", "started_at"];
    facts.sort_unstable();
    assert_eq!(required("StageStarted"), facts);
    let example = &read("StageStarted.schema.json")["examples"][0];
    let mut version_four = example.clone();
    version_four["run_id"] = json!("3f2b8c1e-9d4a-4e7b-8c2d-1a2b3c4d5e6f");
    let failed = fails("StageStarted", &version_four);
    assert!(
        failed.iter().any(|failure| failure.contains("/run_id")),
        "{failed:?}"
    );
    let mut none = example.clone();
    none["run"] = json!(0);
    let failed = fails("StageStarted", &none);
    assert!(
        failed.iter().any(|failure| failure.contains("/run")),
        "{failed:?}"
    );
}

#[test]
fn stage_ended_holds_the_runs_end() {
    let mut facts = ["run_id", "lease", "end", "outcome", "ended_at"];
    facts.sort_unstable();
    assert_eq!(required("StageEnded"), facts);
    let example = &read("StageEnded.schema.json")["examples"][0];
    for outcome in [
        "delivered",
        "ended-short",
        "finished",
        "lost",
        "never-begun",
    ] {
        let mut ended = example.clone();
        ended["outcome"] = json!(outcome);
        assert_eq!(fails("StageEnded", &ended), Vec::<String>::new(), "{ended}");
    }
    let mut stuck = example.clone();
    stuck["outcome"] = json!("stuck");
    assert!(!fails("StageEnded", &stuck).is_empty(), "{stuck}");
    let mut placed = example.clone();
    placed["place"] = json!("0af7651916cd43dd8448eb211c80319c");
    assert!(!fails("StageEnded", &placed).is_empty(), "{placed}");
}
