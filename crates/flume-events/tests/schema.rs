//! Version 1 of flume's store's schema, read through weir's own reader:
//! each event with its one permission and the fields it requires
//! (a-stores-schema-holds-one-file-for-each-event-with-its-permission).

use std::path::PathBuf;
use weir_schema::{check_schema, read_schema, Event, Form};

fn version_one() -> Vec<Event> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("schema");
    let tree = read_schema(&dir).unwrap_or_else(|error| panic!("the schema: {error}"));
    let schema = check_schema(&tree, Form::Store).unwrap_or_else(|refusals| {
        let lines: Vec<String> = refusals.iter().map(ToString::to_string).collect();
        panic!("weir refuses the schema:\n{}", lines.join("\n"))
    });
    let numbers: Vec<u32> = schema
        .versions
        .iter()
        .map(|version| version.number)
        .collect();
    assert_eq!(numbers, [1], "the schema's versions");
    schema
        .versions
        .into_iter()
        .next()
        .expect("version 1")
        .events
}

/// The fields an event's file requires.
fn required(event: &Event) -> Vec<&str> {
    event.schema["required"]
        .as_array()
        .map(|required| required.iter().filter_map(|name| name.as_str()).collect())
        .unwrap_or_default()
}

#[test]
fn version_one_holds_each_event_with_its_permission() {
    let events = version_one();
    let named = |name: &str| {
        events
            .iter()
            .find(|event| event.name == name)
            .unwrap_or_else(|| panic!("version 1 holds no {name}"))
    };
    let expected: [(&str, &str, &[&str]); 10] = [
        (
            "PlaceLaunched",
            "boomdrive.host.report",
            &["place", "lease"],
        ),
        ("PlaceEnded", "boomdrive.host.report", &["place", "lease"]),
        ("StageChanged", "boomdrive.host.report", &["place", "lease"]),
        (
            "QuestionAsked",
            "boomdrive.host.report",
            &["place", "lease"],
        ),
        (
            "QuestionAnswered",
            "boomdrive.host.report",
            &["place", "lease"],
        ),
        ("EndRecorded", "boomdrive.host.report", &["place", "lease"]),
        (
            "LaunchOffered",
            "boomdrive.launch.offer",
            &["launch", "lease", "expires_at"],
        ),
        (
            "LeaseTaken",
            "boomdrive.host.report",
            &["launch", "lease", "place"],
        ),
        (
            "LiveControlAsked",
            "boomdrive.hosts.manage",
            &["id", "control"],
        ),
        (
            "LiveControlAnswered",
            "boomdrive.host.report",
            &["id", "done"],
        ),
    ];
    let mut names: Vec<&str> = events.iter().map(|event| event.name.as_str()).collect();
    names.sort_unstable();
    let mut listed: Vec<&str> = expected.iter().map(|(name, _, _)| *name).collect();
    listed.sort_unstable();
    assert_eq!(names, listed, "version 1's events");
    for (name, permission, fields) in expected {
        let event = named(name);
        assert_eq!(
            event.permission.as_deref(),
            Some(permission),
            "{name}'s permission"
        );
        assert_eq!(event.event_name(), format!("v1.{name}"));
        let required = required(event);
        for field in fields {
            assert!(required.contains(field), "{name} requires no {field}");
        }
    }
    for gone in ["PlacePhaseChanged", "PlaceRemoved"] {
        assert!(
            events.iter().all(|event| event.name != gone),
            "version 1 still holds {gone}"
        );
    }
}

/// The validator of the event `name`'s built-in schema, its formats
/// checked, its references to the version's shared definitions resolved.
fn validator(name: &str) -> jsonschema::Validator {
    struct Shared(serde_json::Value);
    impl jsonschema::Retrieve for Shared {
        fn retrieve(
            &self,
            uri: &jsonschema::Uri<String>,
        ) -> Result<serde_json::Value, Box<dyn std::error::Error + Send + Sync>> {
            if uri.path().as_str().ends_with("/shared.schema.json") {
                Ok(self.0.clone())
            } else {
                Err(format!("{uri} is no file of the version").into())
            }
        }
    }
    let text = |file: &flume_events::schema::SchemaFile| -> serde_json::Value {
        serde_json::from_str(file.text).unwrap_or_else(|error| panic!("{}: {error}", file.file))
    };
    let file = flume_events::schema::event_schema(&format!("v1.{name}"))
        .unwrap_or_else(|| panic!("{name} is built in"));
    let shared = flume_events::schema::shared(1).expect("version 1's shared definitions");
    jsonschema::options()
        .with_draft(jsonschema::Draft::Draft202012)
        .should_validate_formats(true)
        .with_retriever(Shared(text(shared)))
        .build(&text(file))
        .unwrap_or_else(|error| panic!("{name}'s schema: {error}"))
}

/// The event `name`'s file as weir reads it: the fields it requires, in
/// order, and its examples, each held to its schema.
fn holds_its_examples(name: &str) -> (Vec<String>, Vec<serde_json::Value>) {
    let events = version_one();
    let event = events
        .iter()
        .find(|event| event.name == name)
        .unwrap_or_else(|| panic!("version 1 holds no {name}"));
    assert_eq!(event.permission.as_deref(), Some("boomdrive.host.report"));
    let mut required: Vec<String> = required(event).into_iter().map(str::to_string).collect();
    required.sort_unstable();
    let examples = event.schema["examples"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert!(!examples.is_empty(), "{name} gives no example");
    let validator = validator(name);
    for example in &examples {
        let fails: Vec<String> = validator
            .iter_errors(example)
            .map(|error| error.to_string())
            .collect();
        assert_eq!(fails, Vec::<String>::new(), "{name}: {example}");
    }
    (required, examples)
}

#[test]
fn place_launched_holds_the_launchs_facts_alone() {
    let (required, examples) = holds_its_examples("PlaceLaunched");
    let mut facts = [
        "place",
        "lease",
        "name",
        "kind",
        "repository",
        "branch",
        "base",
        "at",
    ];
    facts.sort_unstable();
    assert_eq!(required, facts);
    let validator = validator("PlaceLaunched");
    let mut streamed = examples[0].clone();
    streamed["stream"] = serde_json::json!("default");
    assert!(!validator.is_valid(&streamed), "{streamed}");
    let mut timeless = examples[0].clone();
    timeless["at"] = serde_json::Value::Null;
    assert!(!validator.is_valid(&timeless), "{timeless}");
}

#[test]
fn place_ended_holds_the_works_end() {
    let (required, examples) = holds_its_examples("PlaceEnded");
    let mut facts = ["place", "lease", "word", "commit", "at"];
    facts.sort_unstable();
    assert_eq!(required, facts);
    let validator = validator("PlaceEnded");
    for word in ["landed", "dropped", "done", "refused"] {
        let mut ended = examples[0].clone();
        ended["word"] = serde_json::json!(word);
        assert!(validator.is_valid(&ended), "{ended}");
    }
    let mut gone = examples[0].clone();
    gone["word"] = serde_json::json!("gone");
    assert!(!validator.is_valid(&gone), "{gone}");
}

#[test]
fn each_file_of_the_schema_is_built_in() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("schema/v1");
    let mut on_disk: Vec<(String, String)> = std::fs::read_dir(&dir)
        .expect("version 1's folder")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .map(|file| {
            let text = std::fs::read_to_string(dir.join(&file)).expect("the file");
            (file, text)
        })
        .collect();
    on_disk.sort();
    let mut built_in: Vec<(String, String)> = flume_events::schema::FILES
        .iter()
        .map(|held| (held.file.to_string(), held.text.to_string()))
        .collect();
    built_in.sort();
    assert_eq!(built_in, on_disk);
    for name in flume_events::Event::NAMES {
        assert!(flume_events::schema::event_schema(name).is_some(), "{name}");
    }
}
