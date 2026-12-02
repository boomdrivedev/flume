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
        ("AgentAnswered", holds::<v1::AgentAnswered>("AgentAnswered")),
        ("AgentClosed", holds::<v1::AgentClosed>("AgentClosed")),
        ("AgentDialog", holds::<v1::AgentDialog>("AgentDialog")),
        ("AgentGone", holds::<v1::AgentGone>("AgentGone")),
        (
            "AgentHibernated",
            holds::<v1::AgentHibernated>("AgentHibernated"),
        ),
        (
            "AgentHibernating",
            holds::<v1::AgentHibernating>("AgentHibernating"),
        ),
        ("AgentLost", holds::<v1::AgentLost>("AgentLost")),
        (
            "AgentNeverBegun",
            holds::<v1::AgentNeverBegun>("AgentNeverBegun"),
        ),
        (
            "AgentNotOpened",
            holds::<v1::AgentNotOpened>("AgentNotOpened"),
        ),
        ("AgentReady", holds::<v1::AgentReady>("AgentReady")),
        ("AgentStarted", holds::<v1::AgentStarted>("AgentStarted")),
        ("AgentAsking", holds::<v1::AgentAsking>("AgentAsking")),
        ("HeadMoved", holds::<v1::HeadMoved>("HeadMoved")),
        ("AgentQuiet", holds::<v1::AgentQuiet>("AgentQuiet")),
        (
            "AgentPastLimit",
            holds::<v1::AgentPastLimit>("AgentPastLimit"),
        ),
        ("StageStuck", holds::<v1::StageStuck>("StageStuck")),
        (
            "AnswerClaimLet",
            holds::<v1::AnswerClaimLet>("AnswerClaimLet"),
        ),
        ("AnswerClaimed", holds::<v1::AnswerClaimed>("AnswerClaimed")),
        ("AnswerGiven", holds::<v1::AnswerGiven>("AnswerGiven")),
        ("AnswerTaken", holds::<v1::AnswerTaken>("AnswerTaken")),
        ("BranchClosed", holds::<v1::BranchClosed>("BranchClosed")),
        ("BranchOpened", holds::<v1::BranchOpened>("BranchOpened")),
        ("ChartTicked", holds::<v1::ChartTicked>("ChartTicked")),
        (
            "ChartWordsRead",
            holds::<v1::ChartWordsRead>("ChartWordsRead"),
        ),
        (
            "CheckoutsMoved",
            holds::<v1::CheckoutsMoved>("CheckoutsMoved"),
        ),
        ("CluesShown", holds::<v1::CluesShown>("CluesShown")),
        ("DoneAsked", holds::<v1::DoneAsked>("DoneAsked")),
        ("DropAsked", holds::<v1::DropAsked>("DropAsked")),
        ("EffectBegun", holds::<v1::EffectBegun>("EffectBegun")),
        ("EffectFailed", holds::<v1::EffectFailed>("EffectFailed")),
        ("EndRecorded", holds::<v1::EndRecorded>("EndRecorded")),
        ("FailureRead", holds::<v1::FailureRead>("FailureRead")),
        ("FinishAsked", holds::<v1::FinishAsked>("FinishAsked")),
        ("FixEnded", holds::<v1::FixEnded>("FixEnded")),
        ("FixLaunched", holds::<v1::FixLaunched>("FixLaunched")),
        ("FixRefused", holds::<v1::FixRefused>("FixRefused")),
        ("ForecastRead", holds::<v1::ForecastRead>("ForecastRead")),
        ("HandingMarked", holds::<v1::HandingMarked>("HandingMarked")),
        (
            "HibernateAsked",
            holds::<v1::HibernateAsked>("HibernateAsked"),
        ),
        (
            "HibernationRefused",
            holds::<v1::HibernationRefused>("HibernationRefused"),
        ),
        (
            "HibernationStopped",
            holds::<v1::HibernationStopped>("HibernationStopped"),
        ),
        ("HoldAsked", holds::<v1::HoldAsked>("HoldAsked")),
        ("HoldLifted", holds::<v1::HoldLifted>("HoldLifted")),
        (
            "LandingRefused",
            holds::<v1::LandingRefused>("LandingRefused"),
        ),
        (
            "LandingRetaken",
            holds::<v1::LandingRetaken>("LandingRetaken"),
        ),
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
        (
            "MessageOffered",
            holds::<v1::MessageOffered>("MessageOffered"),
        ),
        ("MessageTaken", holds::<v1::MessageTaken>("MessageTaken")),
        (
            "MessageTakenBack",
            holds::<v1::MessageTakenBack>("MessageTakenBack"),
        ),
        (
            "MessageUntaken",
            holds::<v1::MessageUntaken>("MessageUntaken"),
        ),
        ("NeedsSaid", holds::<v1::NeedsSaid>("NeedsSaid")),
        (
            "OutcomeConfirmed",
            holds::<v1::OutcomeConfirmed>("OutcomeConfirmed"),
        ),
        ("PlaceGone", holds::<v1::PlaceGone>("PlaceGone")),
        ("PlaceKept", holds::<v1::PlaceKept>("PlaceKept")),
        ("PlaceMade", holds::<v1::PlaceMade>("PlaceMade")),
        ("PlaceRemoved", holds::<v1::PlaceRemoved>("PlaceRemoved")),
        ("PlaceStalled", holds::<v1::PlaceStalled>("PlaceStalled")),
        ("PlaceTidied", holds::<v1::PlaceTidied>("PlaceTidied")),
        ("TidyEnded", holds::<v1::TidyEnded>("TidyEnded")),
        ("PriorityAsked", holds::<v1::PriorityAsked>("PriorityAsked")),
        (
            "PromptReceived",
            holds::<v1::PromptReceived>("PromptReceived"),
        ),
        ("PromptSent", holds::<v1::PromptSent>("PromptSent")),
        ("TrustAnswered", holds::<v1::TrustAnswered>("TrustAnswered")),
        ("BatchHanded", holds::<v1::BatchHanded>("BatchHanded")),
        ("ReadinessRan", holds::<v1::ReadinessRan>("ReadinessRan")),
        ("ResumeAsked", holds::<v1::ResumeAsked>("ResumeAsked")),
        ("RetryAsked", holds::<v1::RetryAsked>("RetryAsked")),
        ("RoleUnwoken", holds::<v1::RoleUnwoken>("RoleUnwoken")),
        ("RoomAwaited", holds::<v1::RoomAwaited>("RoomAwaited")),
        (
            "RoomCarryCleared",
            holds::<v1::RoomCarryCleared>("RoomCarryCleared"),
        ),
        ("RoomRead", holds::<v1::RoomRead>("RoomRead")),
        ("SentBack", holds::<v1::SentBack>("SentBack")),
        ("SessionEnded", holds::<v1::SessionEnded>("SessionEnded")),
        (
            "SessionLeftInPane",
            holds::<v1::SessionLeftInPane>("SessionLeftInPane"),
        ),
        ("SessionLetGo", holds::<v1::SessionLetGo>("SessionLetGo")),
        ("StageEndRead", holds::<v1::StageEndRead>("StageEndRead")),
        ("StageEnded", holds::<v1::StageEnded>("StageEnded")),
        ("StageOnHold", holds::<v1::StageOnHold>("StageOnHold")),
        ("StageRequeued", holds::<v1::StageRequeued>("StageRequeued")),
        ("StageStopped", holds::<v1::StageStopped>("StageStopped")),
        (
            "StagesUnreached",
            holds::<v1::StagesUnreached>("StagesUnreached"),
        ),
        ("StartRefused", holds::<v1::StartRefused>("StartRefused")),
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
        ("SubmissionDue", holds::<v1::SubmissionDue>("SubmissionDue")),
        (
            "SubmissionRead",
            holds::<v1::SubmissionRead>("SubmissionRead"),
        ),
        (
            "SubmissionTaken",
            holds::<v1::SubmissionTaken>("SubmissionTaken"),
        ),
        (
            "SubmissionUnread",
            holds::<v1::SubmissionUnread>("SubmissionUnread"),
        ),
        (
            "SubmissionWaits",
            holds::<v1::SubmissionWaits>("SubmissionWaits"),
        ),
        ("Submitted", holds::<v1::Submitted>("Submitted")),
        ("TidiedPending", holds::<v1::TidiedPending>("TidiedPending")),
        ("TidyAsked", holds::<v1::TidyAsked>("TidyAsked")),
        ("TraceEnded", holds::<v1::TraceEnded>("TraceEnded")),
        ("WaitEnded", holds::<v1::WaitEnded>("WaitEnded")),
        ("WaitMarked", holds::<v1::WaitMarked>("WaitMarked")),
        ("WaitOpened", holds::<v1::WaitOpened>("WaitOpened")),
        ("WaitingRead", holds::<v1::WaitingRead>("WaitingRead")),
        ("WordsHanded", holds::<v1::WordsHanded>("WordsHanded")),
        ("WorkOver", holds::<v1::WorkOver>("WorkOver")),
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

    // A standing role's checkout is named by its folder's name alone,
    // never a path (a-tools-store-holds-no-repository-content).
    let mut moved = read("CheckoutsMoved.schema.json")["examples"][0].clone();
    assert_eq!(fails("CheckoutsMoved", &moved), Vec::<String>::new());
    moved["moves"][0]["folder"] = json!("/Users/a/places/ops/blueprints");
    assert!(
        !fails("CheckoutsMoved", &moved).is_empty(),
        "a checkout's folder named by a path"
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

#[test]
fn every_property_of_version_one_has_a_schema_of_its_own() {
    // each-stores-schema-is-closed-json-schema-one-folder-per-version:
    // each property names its type, a reference, a union, a constant or
    // its values, so none takes any JSON at all.
    fn open(node: &Value, at: &str, found: &mut Vec<String>) {
        match node {
            Value::Object(fields) => {
                if let Some(Value::Object(properties)) = fields.get("properties") {
                    for (name, property) in properties {
                        let closed = ["type", "$ref", "oneOf", "anyOf", "allOf", "const", "enum"]
                            .iter()
                            .any(|key| property.get(key).is_some());
                        if !closed {
                            found.push(format!("{at}/{name}"));
                        }
                    }
                }
                for (key, value) in fields {
                    open(value, &format!("{at}/{key}"), found);
                }
            }
            Value::Array(items) => {
                for (n, item) in items.iter().enumerate() {
                    open(item, &format!("{at}/{n}"), found);
                }
            }
            _ => {}
        }
    }
    let mut found = vec![];
    for entry in std::fs::read_dir(version_one()).expect("version 1's folder") {
        let name = entry
            .expect("a file")
            .file_name()
            .to_string_lossy()
            .into_owned();
        open(&read(&name), &name, &mut found);
    }
    assert_eq!(found, Vec::<String>::new(), "the open properties");
}

#[test]
fn a_conflict_names_its_files_by_their_digest_never_by_a_path() {
    // a-tools-store-holds-no-repository-content: the files a conflict
    // contests are a material.
    let mut decided = json!({
        "place": "0af7651916cd43dd8448eb211c80319c",
        "lease": null,
        "at": "2026-11-30T09:40:00Z",
        "verdict": {"is": "conflict", "files": "a".repeat(64), "words": "README.md conflicts"},
    });
    assert_eq!(fails("SubmissionDecided", &decided), Vec::<String>::new());
    decided["verdict"]["files"] = json!(["README.md"]);
    assert!(!fails("SubmissionDecided", &decided).is_empty());
    decided["verdict"] = json!({"conflict": {"files": "a".repeat(64), "words": "w"}});
    assert!(
        !fails("SubmissionDecided", &decided).is_empty(),
        "a verdict as flume's answers write it"
    );
}
