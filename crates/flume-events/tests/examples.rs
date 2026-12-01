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
        ("AccountMoved", holds::<v1::AccountMoved>("AccountMoved")),
        ("AgentClosed", holds::<v1::AgentClosed>("AgentClosed")),
        ("AgentRead", holds::<v1::AgentRead>("AgentRead")),
        ("AgentRecorded", holds::<v1::AgentRecorded>("AgentRecorded")),
        ("AgentStarted", holds::<v1::AgentStarted>("AgentStarted")),
        ("AnswerGiven", holds::<v1::AnswerGiven>("AnswerGiven")),
        ("BaseTakenIn", holds::<v1::BaseTakenIn>("BaseTakenIn")),
        ("BranchClosed", holds::<v1::BranchClosed>("BranchClosed")),
        ("BranchOpened", holds::<v1::BranchOpened>("BranchOpened")),
        (
            "ChartSessionsRecorded",
            holds::<v1::ChartSessionsRecorded>("ChartSessionsRecorded"),
        ),
        ("ChartTicked", holds::<v1::ChartTicked>("ChartTicked")),
        ("CluesShown", holds::<v1::CluesShown>("CluesShown")),
        ("DoneAsked", holds::<v1::DoneAsked>("DoneAsked")),
        ("DropAsked", holds::<v1::DropAsked>("DropAsked")),
        ("EffectBegun", holds::<v1::EffectBegun>("EffectBegun")),
        ("EffectFailed", holds::<v1::EffectFailed>("EffectFailed")),
        ("EndDelivered", holds::<v1::EndDelivered>("EndDelivered")),
        ("EndNoticed", holds::<v1::EndNoticed>("EndNoticed")),
        ("EndRecorded", holds::<v1::EndRecorded>("EndRecorded")),
        ("FinishAsked", holds::<v1::FinishAsked>("FinishAsked")),
        ("FixEnded", holds::<v1::FixEnded>("FixEnded")),
        ("FixLaunched", holds::<v1::FixLaunched>("FixLaunched")),
        ("ForecastRead", holds::<v1::ForecastRead>("ForecastRead")),
        (
            "HibernateAsked",
            holds::<v1::HibernateAsked>("HibernateAsked"),
        ),
        ("HoldAsked", holds::<v1::HoldAsked>("HoldAsked")),
        ("HoldLapsed", holds::<v1::HoldLapsed>("HoldLapsed")),
        ("LaunchAsked", holds::<v1::LaunchAsked>("LaunchAsked")),
        (
            "LaunchDeclined",
            holds::<v1::LaunchDeclined>("LaunchDeclined"),
        ),
        ("LaunchOffered", holds::<v1::LaunchOffered>("LaunchOffered")),
        ("LeaseTaken", holds::<v1::LeaseTaken>("LeaseTaken")),
        (
            "LiveControlAnswered",
            holds::<v1::LiveControlAnswered>("LiveControlAnswered"),
        ),
        (
            "LiveControlAsked",
            holds::<v1::LiveControlAsked>("LiveControlAsked"),
        ),
        ("MessageAsked", holds::<v1::MessageAsked>("MessageAsked")),
        ("NeedsSaid", holds::<v1::NeedsSaid>("NeedsSaid")),
        (
            "OutcomeConfirmed",
            holds::<v1::OutcomeConfirmed>("OutcomeConfirmed"),
        ),
        ("PlaceGone", holds::<v1::PlaceGone>("PlaceGone")),
        ("PlaceMade", holds::<v1::PlaceMade>("PlaceMade")),
        ("PlaceRemoved", holds::<v1::PlaceRemoved>("PlaceRemoved")),
        ("PlaceTidied", holds::<v1::PlaceTidied>("PlaceTidied")),
        ("PriorityAsked", holds::<v1::PriorityAsked>("PriorityAsked")),
        (
            "PromptReceived",
            holds::<v1::PromptReceived>("PromptReceived"),
        ),
        ("ReadinessRan", holds::<v1::ReadinessRan>("ReadinessRan")),
        ("ResumeAsked", holds::<v1::ResumeAsked>("ResumeAsked")),
        ("RetryAsked", holds::<v1::RetryAsked>("RetryAsked")),
        ("RoleUnwoken", holds::<v1::RoleUnwoken>("RoleUnwoken")),
        ("RoleWoken", holds::<v1::RoleWoken>("RoleWoken")),
        (
            "StartUncarried",
            holds::<v1::StartUncarried>("StartUncarried"),
        ),
        (
            "StartUnsettled",
            holds::<v1::StartUnsettled>("StartUnsettled"),
        ),
        ("StopAsked", holds::<v1::StopAsked>("StopAsked")),
        (
            "SubmissionDecided",
            holds::<v1::SubmissionDecided>("SubmissionDecided"),
        ),
        ("Submitted", holds::<v1::Submitted>("Submitted")),
        ("TidyAsked", holds::<v1::TidyAsked>("TidyAsked")),
        ("WaitEnded", holds::<v1::WaitEnded>("WaitEnded")),
        ("WaitOpened", holds::<v1::WaitOpened>("WaitOpened")),
        ("WordsHanded", holds::<v1::WordsHanded>("WordsHanded")),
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

    // A host declines an offer naming the host by its id and the first
    // thing it lacks, one of three, each with its name
    // (a-launch-is-offered-only-to-hosts-that-can-take-it).
    let mut declined = read("LaunchDeclined.schema.json")["examples"][0].clone();
    for what in ["repository", "kind-version", "readiness"] {
        declined["lacks"]["what"] = json!(what);
        assert_eq!(
            fails("LaunchDeclined", &declined),
            Vec::<String>::new(),
            "{what}"
        );
    }
    declined["lacks"]["what"] = json!("room");
    assert!(
        !fails("LaunchDeclined", &declined).is_empty(),
        "a lack of none of the three"
    );
    declined["lacks"] = json!({ "what": "readiness" });
    assert!(
        !fails("LaunchDeclined", &declined).is_empty(),
        "a lack with no name"
    );
    declined["lacks"] = json!({ "what": "readiness", "name": "devenv" });
    declined["host"] = json!(null);
    assert!(
        !fails("LaunchDeclined", &declined).is_empty(),
        "a decline of no host"
    );

    // A repository is named by its `owner/name`, or its id, never a
    // path (the `drive-store-schema` delta).
    let mut asked = read("LaunchAsked.schema.json")["examples"][0].clone();
    asked["record"]["repository"] = json!("/Users/a/atlas");
    let failed = fails("LaunchAsked", &asked);
    assert!(
        failed
            .iter()
            .any(|failure| failure.contains("/record/repository")),
        "{failed:?}"
    );
    asked["record"]["repository"] = json!("madswan/atlas");
    assert_eq!(fails("LaunchAsked", &asked), Vec::<String>::new());

    // A material is named by its SHA-256, 64 hexadecimal digits, never by
    // a path.
    asked["record"]["materials"] = json!("a".repeat(64));
    assert_eq!(fails("LaunchAsked", &asked), Vec::<String>::new());
    asked["record"]["materials"] = json!("/Users/a/.local/state/flume/places/x/materials/launch");
    let failed = fails("LaunchAsked", &asked);
    assert!(
        failed
            .iter()
            .any(|failure| failure.contains("/record/materials")),
        "{failed:?}"
    );
    asked["record"]["materials"] = json!("a".repeat(64));

    // A field the schema does not name is refused, by the schema and the
    // type alike.
    asked["path"] = json!("/Users/a/atlas/places/fix--a");
    assert!(!fails("LaunchAsked", &asked).is_empty());
    assert!(serde_json::from_value::<v1::LaunchAsked>(asked).is_err());
}
