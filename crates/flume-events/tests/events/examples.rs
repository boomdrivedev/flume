//! Each example of each event of flume's store's schema passes the
//! generated check of its version and reads through the event's generated
//! Rust type back as the same JSON; and the check refuses what no event may
//! carry, naming each place and keyword
//! (a-tools-store-carries-only-the-fields-its-schema-names,
//! a-tools-store-holds-no-repository-content).

use crate::pinned;
use flume_events::{v1, v2, v3, v4, v5, v6, v7, v8, Event, Failure, Refused};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};
use std::path::PathBuf;

/// The folder of version `version` of the schema, `stores/flume/` of the
/// pinned copy that the devenv shell names
/// (a-tool-builds-each-schema-only-from-its-pinned-set).
fn version_folder(version: u32) -> PathBuf {
    pinned::DRIVE
        .pinned()
        .unwrap_or_else(|why| panic!("{why}"))
        .join(format!("v{version}"))
}

/// A file of version `version`'s folder, read as JSON.
fn read_in(version: u32, file: &str) -> Value {
    let path = version_folder(version).join(file);
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn read(file: &str) -> Value {
    read_in(1, file)
}

/// Each place and keyword at which `instance` fails the file of the event
/// `event` of version `version`, through the generated check, which every
/// check of an event in flume is
/// (each-stores-events-have-one-schema-and-one-generator).
fn fails_in(version: u32, event: &str, instance: &Value) -> Vec<Failure> {
    match flume_events::check(&format!("v{version}.{event}"), instance) {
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

/// Each place and keyword at which `instance` fails the event's file in
/// version 1.
fn fails(event: &str, instance: &Value) -> Vec<Failure> {
    fails_in(1, event, instance)
}

/// Holds each example of the event `name` of version 1 to its schema, and
/// reads it through `T` and back as the same JSON.
fn holds<T: Serialize + DeserializeOwned>(name: &str) -> usize {
    holds_in::<T>(1, name)
}

/// Holds each example of the event `name` of version `version` to its
/// schema, and reads it through `T` and back as the same JSON.
fn holds_in<T: Serialize + DeserializeOwned>(version: u32, name: &str) -> usize {
    let examples = read_in(version, &format!("{name}.schema.json"))["examples"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert!(!examples.is_empty(), "v{version}.{name} gives no example");
    for example in &examples {
        assert_eq!(
            fails_in(version, name, example),
            Vec::<Failure>::new(),
            "v{version}.{name}: {example}"
        );
        let read: T = serde_json::from_value(example.clone())
            .unwrap_or_else(|error| panic!("v{version}.{name} refuses {example}: {error}"));
        assert_eq!(
            &serde_json::to_value(&read).unwrap(),
            example,
            "v{version}.{name}"
        );
    }
    examples.len()
}

/// The name of each event file of version `version`'s folder, sorted.
fn event_files(version: u32) -> Vec<String> {
    let mut files: Vec<String> = std::fs::read_dir(version_folder(version))
        .expect("a version's folder")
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
    files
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
        ("QuestionHeld", holds::<v1::QuestionHeld>("QuestionHeld")),
        (
            "QuestionHoldEnded",
            holds::<v1::QuestionHoldEnded>("QuestionHoldEnded"),
        ),
        (
            "QuestionMovesChanged",
            holds::<v1::QuestionMovesChanged>("QuestionMovesChanged"),
        ),
        (
            "QuestionWordsChanged",
            holds::<v1::QuestionWordsChanged>("QuestionWordsChanged"),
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
        ("MoveMade", holds::<v1::MoveMade>("MoveMade")),
        ("MoveAnswered", holds::<v1::MoveAnswered>("MoveAnswered")),
    ];
    // Every event file of version 1 is among them.
    let mut names: Vec<String> = held.iter().map(|(name, _)| name.to_string()).collect();
    names.sort();
    assert_eq!(event_files(1), names);

    // And every event file of version 2.
    let held = [("StageEnded", holds_in::<v2::StageEnded>(2, "StageEnded"))];
    let names: Vec<String> = held.iter().map(|(name, _)| name.to_string()).collect();
    assert_eq!(event_files(2), names);

    // And every event file of version 3.
    let held = [
        (
            "PlaceLaunched",
            holds_in::<v3::PlaceLaunched>(3, "PlaceLaunched"),
        ),
        (
            "PlacePriorityChanged",
            holds_in::<v3::PlacePriorityChanged>(3, "PlacePriorityChanged"),
        ),
        (
            "RoomWaitBegan",
            holds_in::<v3::RoomWaitBegan>(3, "RoomWaitBegan"),
        ),
        (
            "RoomWaitEnded",
            holds_in::<v3::RoomWaitEnded>(3, "RoomWaitEnded"),
        ),
    ];
    let names: Vec<String> = held.iter().map(|(name, _)| name.to_string()).collect();
    assert_eq!(event_files(3), names);

    // And every event file of version 4.
    let held = [
        (
            "Confirmation",
            holds_in::<v4::Confirmation>(4, "Confirmation"),
        ),
        ("Delivery", holds_in::<v4::Delivery>(4, "Delivery")),
        ("Handover", holds_in::<v4::Handover>(4, "Handover")),
        ("Known", holds_in::<v4::Known>(4, "Known")),
    ];
    let names: Vec<String> = held.iter().map(|(name, _)| name.to_string()).collect();
    assert_eq!(event_files(4), names);

    // And every event file of version 5.
    let held = [(
        "LaunchDeclined",
        holds_in::<v5::LaunchDeclined>(5, "LaunchDeclined"),
    )];
    let names: Vec<String> = held.iter().map(|(name, _)| name.to_string()).collect();
    assert_eq!(event_files(5), names);

    // And every event file of versions 6, 7 and 8, one each.
    let held = [
        (
            6,
            "ReadingTaken",
            holds_in::<v6::ReadingTaken>(6, "ReadingTaken"),
        ),
        (
            7,
            "LaunchOffered",
            holds_in::<v7::LaunchOffered>(7, "LaunchOffered"),
        ),
        (
            8,
            "StageStarted",
            holds_in::<v8::StageStarted>(8, "StageStarted"),
        ),
    ];
    for (version, name, _) in held {
        assert_eq!(event_files(version), [name]);
    }

    // And every event of versions 9 and 10, and of the computer's own store,
    // through the enum that names them all.
    for name in flume_events::NAMES {
        if name.starts_with("v9.") || name.starts_with("v10.") {
            reads_back(pinned::DRIVE, name, |name, example| {
                flume_events::check(name, example)?;
                let input = flume_events::Event::read(name, example.clone())?.input()?;
                Ok((input.name().to_string(), input.args().clone()))
            });
        }
    }
    for name in flume_events::host::NAMES {
        reads_back(pinned::HOST, name, |name, example| {
            flume_events::host::check(name, example)?;
            let input = flume_events::host::Event::read(name, example.clone())?.input()?;
            Ok((input.name().to_string(), input.args().clone()))
        });
    }

    assert_eq!(flume_events::VERSIONS, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
}

/// `example` as an event writes it: without each null of its own fields that
/// `args` leaves out, since the generated Rust writes no field that its file
/// lets an event leave out and that holds nothing.
pub fn as_written(example: &Value, args: &Value) -> Value {
    let mut example = example.clone();
    if let Some(fields) = example.as_object_mut() {
        fields.retain(|field, value| !value.is_null() || args.get(field).is_some());
    }
    example
}

/// Holds each example of `store`'s event `name`, `v<N>.<Name>`, to what
/// `read` gives of it: the same name, and the same JSON.
fn reads_back(
    store: pinned::Store,
    name: &str,
    read: impl Fn(&str, &Value) -> Result<(String, Value), Refused>,
) {
    let (version, event) = name.split_once('.').expect("v<N>.<Name>");
    let path = store
        .pinned()
        .unwrap_or_else(|why| panic!("{why}"))
        .join(version)
        .join(format!("{event}.schema.json"));
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let file: Value = serde_json::from_slice(&bytes).expect("the event's file");
    let examples = file["examples"].as_array().cloned().unwrap_or_default();
    assert!(!examples.is_empty(), "{name} gives no example");
    for example in &examples {
        let (named, args) = read(name, example).unwrap_or_else(|why| panic!("{name}: {why}"));
        let example = as_written(example, &args);
        assert_eq!((named.as_str(), &args), (name, &example));
    }
}

/// drive-store-schema's "Each example passes the check, and a value past
/// its file is refused": every example of every event passes the generated
/// check, a launch whose repository is a path is refused naming the place
/// and the keyword and not the path, and a name of no event is refused,
/// named (each-stores-schema-is-closed-json-schema-one-folder-per-version).
#[test]
fn the_check_holds_each_limit_and_format() {
    let mut checked = 0;
    for name in flume_events::NAMES {
        let (version, event) = name
            .strip_prefix('v')
            .and_then(|rest| rest.split_once('.'))
            .unwrap_or_else(|| panic!("{name} is no v<N>.<Name>"));
        let version: u32 = version.parse().expect("a version's number");
        let examples = read_in(version, &format!("{event}.schema.json"))["examples"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        assert!(!examples.is_empty(), "{name} gives no example");
        for example in &examples {
            assert_eq!(flume_events::check(name, example), Ok(()), "{name}");
            checked += 1;
        }
    }
    assert!(checked > flume_events::NAMES.len(), "{checked} examples");

    let mut launched = read("PlaceLaunched.schema.json")["examples"][0].clone();
    launched["repository"] = json!("/Users/a/atlas");
    let refused = flume_events::check("v1.PlaceLaunched", &launched)
        .expect_err("a repository that is a path");
    assert_eq!(
        refused,
        Refused::Failed {
            name: "v1.PlaceLaunched".into(),
            failures: vec![failure("/repository", "pattern")],
        }
    );
    for words in [refused.to_string(), format!("{refused:?}")] {
        assert!(!words.contains("/Users/a/atlas"), "{words}");
    }

    let refused = flume_events::check("v1.PlaceMoved", &json!({})).expect_err("no event");
    assert_eq!(
        refused,
        Refused::Unknown {
            name: "v1.PlaceMoved".into()
        }
    );
    assert!(refused.to_string().contains("v1.PlaceMoved"), "{refused}");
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
        failed.contains(&failure("/repository", "pattern")),
        "{failed:?}"
    );
    launched["repository"] = json!("madswan/atlas");
    assert_eq!(fails("PlaceLaunched", &launched), Vec::<Failure>::new());

    // A field that the schema does not name is refused by the schema, and
    // the event's reader reads past it
    // (a-reader-ignores-properties-its-pinned-set-lacks).
    launched["path"] = json!("/Users/a/atlas/places/fix--a");
    assert!(!fails("PlaceLaunched", &launched).is_empty());
    assert!(Event::read("v1.PlaceLaunched", launched).is_ok());
}

/// The fields the event `name`'s schema requires, sorted.
fn required(name: &str) -> Vec<String> {
    required_in(1, name)
}

/// The fields the event `name`'s schema of version `version` requires,
/// sorted.
fn required_in(version: u32, name: &str) -> Vec<String> {
    let mut required: Vec<String> = read_in(version, &format!("{name}.schema.json"))["required"]
        .as_array()
        .expect("the fields it requires")
        .iter()
        .filter_map(|field| field.as_str().map(str::to_string))
        .collect();
    required.sort_unstable();
    required
}

/// Each example of the event `name` of version `version`, each passing its
/// schema.
fn each_example_passes_in(version: u32, name: &str) -> Vec<Value> {
    let examples = read_in(version, &format!("{name}.schema.json"))["examples"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert!(examples.len() >= 2, "v{version}.{name} gives two examples");
    for example in &examples {
        assert_eq!(
            fails_in(version, name, example),
            Vec::<Failure>::new(),
            "v{version}.{name}: {example}"
        );
    }
    assert!(
        examples.iter().any(|example| example["lease"].is_null())
            && examples.iter().any(|example| !example["lease"].is_null()),
        "v{version}.{name} gives an example with a lease and one without"
    );
    examples
}

/// drive-store-schema's "A launch with its stream and priority": version
/// 3's `PlaceLaunched` holds version 1's eight fields, the place's stream
/// and its priority, and no other; a priority may be below zero
/// (flumes-store-records-each-wait-for-room-and-each-priority).
#[test]
fn version_three_place_launched_holds_its_stream_and_priority() {
    let mut facts = required("PlaceLaunched");
    facts.extend(["stream".to_string(), "priority".to_string()]);
    facts.sort_unstable();
    assert_eq!(facts.len(), 10);
    assert_eq!(required_in(3, "PlaceLaunched"), facts);
    let examples = each_example_passes_in(3, "PlaceLaunched");
    let example = &examples[0];

    let mut below = example.clone();
    below["priority"] = json!(-3);
    assert_eq!(
        fails_in(3, "PlaceLaunched", &below),
        Vec::<Failure>::new(),
        "{below}"
    );

    let mut streamless = example.clone();
    streamless.as_object_mut().unwrap().remove("stream");
    let mut empty = example.clone();
    empty["stream"] = json!("");
    let mut long = example.clone();
    long["stream"] = json!("s".repeat(65));
    let mut lowest = example.clone();
    lowest["priority"] = json!(-9_007_199_254_740_992_i64);
    for refused in [&streamless, &empty, &long, &lowest] {
        assert!(
            !fails_in(3, "PlaceLaunched", refused).is_empty(),
            "{refused}"
        );
    }
    assert_eq!(
        fails_in(3, "PlaceLaunched", &lowest),
        [failure("/priority", "minimum")]
    );

    // Version 1's launch still refuses a stream.
    let mut streamed = read("PlaceLaunched.schema.json")["examples"][0].clone();
    streamed["stream"] = json!("default");
    assert!(!fails("PlaceLaunched", &streamed).is_empty(), "{streamed}");
}

/// The fields of `instance` with the field `from` named `to` instead.
fn renamed(instance: &Value, from: &str, to: &str) -> Value {
    let mut renamed = instance.clone();
    let value = renamed
        .as_object_mut()
        .unwrap()
        .remove(from)
        .unwrap_or_else(|| panic!("{instance} holds no {from}"));
    renamed[to] = value;
    renamed
}

/// drive-store-schema's "A change of priority": `PlacePriorityChanged`
/// holds the place, its lease, its new priority and when flume took it, and
/// no other field (flumes-store-records-each-wait-for-room-and-each-priority).
#[test]
fn place_priority_changed_holds_the_new_priority() {
    let mut facts = ["place", "lease", "priority", "changed_at"];
    facts.sort_unstable();
    assert_eq!(required_in(3, "PlacePriorityChanged"), facts);
    let examples = each_example_passes_in(3, "PlacePriorityChanged");
    let example = &examples[0];

    let mut worded = example.clone();
    worded["priority"] = json!("high");
    let mut streamed = example.clone();
    streamed["stream"] = json!("default");
    let at = renamed(example, "changed_at", "at");
    for refused in [&worded, &streamed, &at] {
        assert!(
            !fails_in(3, "PlacePriorityChanged", refused).is_empty(),
            "{refused}"
        );
    }
}

/// drive-store-schema's "A wait's begin": `RoomWaitBegan` holds the place,
/// its lease, the stage and when flume first read the wait, and neither the
/// place's stream nor its priority, nor the stage's place among the stages
/// that wait (flumes-store-records-each-wait-for-room-and-each-priority,
/// the-cloud-shows-flumes-own-start-order-of-the-waiting-stages).
#[test]
fn room_wait_began_holds_its_stage_and_its_time() {
    let mut facts = ["place", "lease", "stage", "began_at"];
    facts.sort_unstable();
    assert_eq!(required_in(3, "RoomWaitBegan"), facts);
    let examples = each_example_passes_in(3, "RoomWaitBegan");
    let example = &examples[0];

    let mut stageless = example.clone();
    stageless["stage"] = json!("");
    assert_eq!(
        fails_in(3, "RoomWaitBegan", &stageless),
        [failure("/stage", "minLength")]
    );
    for (field, value) in [
        ("stream", json!("default")),
        ("priority", json!(5)),
        ("line", json!(1)),
    ] {
        let mut more = example.clone();
        more[field] = value;
        assert!(!fails_in(3, "RoomWaitBegan", &more).is_empty(), "{more}");
    }
}

/// drive-store-schema's "A wait's end": `RoomWaitEnded` holds the place,
/// its lease, the stage and when flume read the end, and no other field
/// (flumes-store-records-each-wait-for-room-and-each-priority).
#[test]
fn room_wait_ended_holds_its_stage_and_its_time() {
    let mut facts = ["place", "lease", "stage", "ended_at"];
    facts.sort_unstable();
    assert_eq!(required_in(3, "RoomWaitEnded"), facts);
    let examples = each_example_passes_in(3, "RoomWaitEnded");
    let example = &examples[0];

    let mut begun = example.clone();
    begun["began_at"] = json!("2026-12-08T09:16:00Z");
    assert!(!fails_in(3, "RoomWaitEnded", &begun).is_empty(), "{begun}");
    let mut stageless = example.clone();
    stageless["stage"] = json!("");
    assert_eq!(
        fails_in(3, "RoomWaitEnded", &stageless),
        [failure("/stage", "minLength")]
    );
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
        assert_eq!(
            fails("PlaceEnded", &ended),
            Vec::<Failure>::new(),
            "{ended}"
        );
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
        failed.contains(&failure("/run_id", "pattern")),
        "{failed:?}"
    );
    let mut none = example.clone();
    none["run"] = json!(0);
    let failed = fails("StageStarted", &none);
    assert!(failed.contains(&failure("/run", "minimum")), "{failed:?}");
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
        assert_eq!(
            fails("StageEnded", &ended),
            Vec::<Failure>::new(),
            "{ended}"
        );
    }
    let mut stuck = example.clone();
    stuck["outcome"] = json!("stuck");
    assert!(!fails("StageEnded", &stuck).is_empty(), "{stuck}");
    let mut placed = example.clone();
    placed["place"] = json!("0af7651916cd43dd8448eb211c80319c");
    assert!(!fails("StageEnded", &placed).is_empty(), "{placed}");
}

#[test]
fn version_two_holds_a_failed_runs_end() {
    // Version 2 holds one event, `StageEnded`, beside its shared file.
    let mut files: Vec<String> = std::fs::read_dir(version_folder(2))
        .expect("version 2's folder")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    files.sort();
    assert_eq!(files, ["StageEnded.schema.json", "shared.schema.json"]);

    let schema = read_in(2, "StageEnded.schema.json");
    assert_eq!(schema["x-permission"], json!("boomdrive.host.report"));
    assert_eq!(schema["additionalProperties"], json!(false));
    let mut fields: Vec<&str> = schema["required"]
        .as_array()
        .expect("the fields it requires")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    fields.sort_unstable();
    assert_eq!(required("StageEnded"), fields, "version 1's five fields");

    // Its examples pass it, a failed one among them.
    let examples = schema["examples"].as_array().cloned().unwrap_or_default();
    for example in &examples {
        assert_eq!(
            fails_in(2, "StageEnded", example),
            Vec::<Failure>::new(),
            "{example}"
        );
    }
    let failed = examples
        .iter()
        .find(|example| example["outcome"] == json!("failed"))
        .expect("an example whose outcome is failed")
        .clone();

    // It takes each of version 1's outcomes and `failed`, and refuses
    // `stuck` and a field no version names.
    for outcome in [
        "delivered",
        "ended-short",
        "finished",
        "lost",
        "never-begun",
        "failed",
    ] {
        let mut ended = failed.clone();
        ended["outcome"] = json!(outcome);
        assert_eq!(
            fails_in(2, "StageEnded", &ended),
            Vec::<Failure>::new(),
            "{ended}"
        );
    }
    let mut stuck = failed.clone();
    stuck["outcome"] = json!("stuck");
    assert!(!fails_in(2, "StageEnded", &stuck).is_empty(), "{stuck}");
    let mut placed = failed.clone();
    placed["place"] = json!("0af7651916cd43dd8448eb211c80319c");
    assert!(!fails_in(2, "StageEnded", &placed).is_empty(), "{placed}");

    // Version 1 refuses `failed`.
    let refused = fails("StageEnded", &failed);
    assert!(
        refused.contains(&failure("/outcome", "enum")),
        "{refused:?}"
    );
}

/// Each example of the event `name`'s schema passes it, each holds its
/// fields alone, and the first is given back for its refusals.
fn each_example_passes(name: &str) -> Vec<Value> {
    let examples = read(&format!("{name}.schema.json"))["examples"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    for example in &examples {
        assert_eq!(fails(name, example), Vec::<Failure>::new(), "{example}");
    }
    examples
}

#[test]
fn question_asked_holds_its_id_its_time_and_its_moves() {
    let mut facts = [
        "id",
        "place",
        "lease",
        "question",
        "stage",
        "words",
        "addressee",
        "asked_at",
        "moves",
    ];
    facts.sort_unstable();
    assert_eq!(required("QuestionAsked"), facts);
    let examples = each_example_passes("QuestionAsked");
    let example = &examples[0];
    // A UUID version 4 is no question's id.
    let mut four = example.clone();
    four["id"] = json!("0b2c7a4e-5d6f-4a1b-8c9d-0e1f2a3b4c5d");
    assert!(!fails("QuestionAsked", &four).is_empty(), "{four}");
    // A move is one of the four.
    let mut restart = example.clone();
    restart["moves"] = json!(["restart"]);
    assert!(!fails("QuestionAsked", &restart).is_empty(), "{restart}");
    // A question that takes no move holds none.
    let mut none = example.clone();
    none["moves"] = json!([]);
    assert_eq!(
        fails("QuestionAsked", &none),
        Vec::<Failure>::new(),
        "{none}"
    );
}

#[test]
fn a_later_event_of_a_question_names_it_by_its_id() {
    let mut facts = ["place", "lease", "question", "words", "by", "at"];
    facts.sort_unstable();
    assert_eq!(required("QuestionAnswered"), facts);
    let mut facts = ["place", "lease", "question", "words", "by", "at"];
    facts.sort_unstable();
    assert_eq!(required("QuestionHeld"), facts);
    let mut facts = ["place", "lease", "question", "moves", "at"];
    facts.sort_unstable();
    assert_eq!(required("QuestionMovesChanged"), facts);
    let mut facts = ["place", "lease", "question", "words", "at"];
    facts.sort_unstable();
    assert_eq!(required("QuestionWordsChanged"), facts);
    let mut facts = ["place", "lease", "question", "at"];
    facts.sort_unstable();
    assert_eq!(required("QuestionHoldEnded"), facts);
    for name in [
        "QuestionAnswered",
        "QuestionHeld",
        "QuestionHoldEnded",
        "QuestionMovesChanged",
        "QuestionWordsChanged",
    ] {
        let examples = each_example_passes(name);
        // A question's key is no question's id.
        let mut keyed = examples[0].clone();
        keyed["question"] = json!("stage/code/1/ended-short");
        assert!(!fails(name, &keyed).is_empty(), "{keyed}");
        // No later event repeats the question's words or its stage.
        for field in ["stage", "addressee", "asked_at"] {
            let mut again = examples[0].clone();
            again[field] = json!(null);
            assert!(!fails(name, &again).is_empty(), "{again}");
        }
    }
    // A hold and a change of words hold words.
    for name in ["QuestionHeld", "QuestionWordsChanged"] {
        let held = &each_example_passes(name)[0];
        for words in [json!(""), json!(null), json!("w".repeat(8001))] {
            let mut wordless = held.clone();
            wordless["words"] = words;
            assert!(!fails(name, &wordless).is_empty(), "{wordless}");
        }
    }
    // A hold's end repeats none of the hold's facts.
    let ended = &each_example_passes("QuestionHoldEnded")[0];
    for field in ["words", "by"] {
        let mut again = ended.clone();
        again[field] = json!("east/ops");
        assert!(!fails("QuestionHoldEnded", &again).is_empty(), "{again}");
    }
    let changed = &each_example_passes("QuestionMovesChanged")[0];
    let mut restart = changed.clone();
    restart["moves"] = json!(["restart"]);
    assert!(
        !fails("QuestionMovesChanged", &restart).is_empty(),
        "{restart}"
    );
}

#[test]
fn move_made_holds_a_members_move() {
    let mut facts = [
        "id", "place", "lease", "question", "move", "words", "by", "made_at",
    ];
    facts.sort_unstable();
    assert_eq!(required("MoveMade"), facts);
    let examples = each_example_passes("MoveMade");
    let mut moves: Vec<&str> = examples
        .iter()
        .filter_map(|example| example["move"].as_str())
        .collect();
    moves.sort_unstable();
    assert_eq!(
        moves,
        ["answer", "drop", "hold", "retry"],
        "one of each move"
    );
    let example = &examples[0];
    let refused = |field: &str, value: Value| {
        let mut made = example.clone();
        made[field] = value;
        assert!(!fails("MoveMade", &made).is_empty(), "{made}");
    };
    refused("words", json!(""));
    refused("words", json!("w".repeat(8001)));
    refused("move", json!("resume"));
    refused("by", json!(""));
}

#[test]
fn move_answered_holds_the_moves_answer() {
    let mut facts = ["id", "place", "lease", "done", "words", "host", "at"];
    facts.sort_unstable();
    assert_eq!(required("MoveAnswered"), facts);
    let examples = each_example_passes("MoveAnswered");
    let done: Vec<bool> = examples
        .iter()
        .filter_map(|example| example["done"].as_bool())
        .collect();
    assert!(done.contains(&true) && done.contains(&false), "{done:?}");
    let example = &examples[0];
    let mut yes = example.clone();
    yes["done"] = json!("yes");
    assert!(!fails("MoveAnswered", &yes).is_empty(), "{yes}");
    let mut asked = example.clone();
    asked["question"] = json!("019ad3a4-5b00-7a3c-9e21-4f0d6b7c8a91");
    assert!(!fails("MoveAnswered", &asked).is_empty(), "{asked}");
}

/// The greatest integer JavaScript holds exactly, 2^53 − 1, which each
/// integer of the schema gives as its `maximum`
/// (a-stores-schema-gives-only-limits-both-ends-check).
const GREATEST: u64 = 9_007_199_254_740_991;

/// Each integer of `schema`, at its JSON Pointer under `at`, with its
/// `maximum`, examples left out.
fn integers(schema: &Value, at: &str, found: &mut Vec<(String, Option<u64>)>) {
    match schema {
        Value::Object(object) => {
            let integer = match object.get("type") {
                Some(Value::String(kind)) => kind == "integer",
                Some(Value::Array(kinds)) => kinds.contains(&json!("integer")),
                _ => false,
            };
            if integer {
                found.push((
                    at.to_string(),
                    object.get("maximum").and_then(Value::as_u64),
                ));
            }
            for (key, value) in object {
                if key != "examples" {
                    integers(value, &format!("{at}/{key}"), found);
                }
            }
        }
        Value::Array(items) => {
            for (index, item) in items.iter().enumerate() {
                integers(item, &format!("{at}/{index}"), found);
            }
        }
        _ => {}
    }
}

#[test]
fn each_integer_is_at_most_the_greatest_javascript_holds() {
    // Each integer of each file of each version gives the maximum.
    for (version, count) in [(1, 7), (2, 2), (3, 3)] {
        let mut found = Vec::new();
        let mut files = event_files(version);
        files.push("shared".to_string());
        for file in files {
            let name = format!("{file}.schema.json");
            integers(
                &read_in(version, &name),
                &format!("v{version}/{name}#"),
                &mut found,
            );
        }
        assert_eq!(
            found.len(),
            count,
            "version {version}'s integers: {found:?}"
        );
        for (at, maximum) in &found {
            assert_eq!(*maximum, Some(GREATEST), "{at}");
        }
    }

    // The greatest lease is taken, and the next refused.
    let example = &read("LeaseTaken.schema.json")["examples"][0];
    let mut greatest = example.clone();
    greatest["lease"] = json!(GREATEST);
    assert_eq!(
        fails("LeaseTaken", &greatest),
        Vec::<Failure>::new(),
        "{greatest}"
    );

    // A lease, a lease's number, a run, version 2's end and version 3's
    // priority past it are each refused where they stand.
    let past = json!(GREATEST + 1);
    let leased = |version: u32| {
        read_in(version, "StageEnded.schema.json")["examples"]
            .as_array()
            .expect("StageEnded's examples")
            .iter()
            .find(|example| !example["lease"].is_null())
            .expect("an example of StageEnded with a lease")
            .clone()
    };
    let with = |instance: &Value, pointer: &str| {
        let mut changed = instance.clone();
        *changed
            .pointer_mut(pointer)
            .unwrap_or_else(|| panic!("{instance} holds nothing at {pointer}")) = past.clone();
        changed
    };
    for (version, event, instance, at) in [
        (1, "LeaseTaken", with(example, "/lease"), "/lease"),
        (
            1,
            "StageEnded",
            with(&leased(1), "/lease/number"),
            "/lease/number",
        ),
        (
            1,
            "StageStarted",
            with(&read("StageStarted.schema.json")["examples"][0], "/run"),
            "/run",
        ),
        (2, "StageEnded", with(&leased(2), "/end"), "/end"),
        (
            3,
            "PlaceLaunched",
            with(
                &read_in(3, "PlaceLaunched.schema.json")["examples"][0],
                "/priority",
            ),
            "/priority",
        ),
        (
            3,
            "PlacePriorityChanged",
            with(
                &read_in(3, "PlacePriorityChanged.schema.json")["examples"][0],
                "/priority",
            ),
            "/priority",
        ),
    ] {
        let failed = fails_in(version, event, &instance);
        assert_eq!(
            failed,
            [failure(at, "maximum")],
            "v{version}.{event} past the greatest at {at}"
        );
    }
}

/// Each example of the event `name` of version 4, each passing its schema,
/// two at least.
fn version_four_examples(name: &str) -> Vec<Value> {
    let examples = read_in(4, &format!("{name}.schema.json"))["examples"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert!(examples.len() >= 2, "v4.{name} gives two examples");
    for example in &examples {
        assert_eq!(
            fails_in(4, name, example),
            Vec::<Failure>::new(),
            "v4.{name}: {example}"
        );
    }
    examples
}

/// `instance` with the field `field` set to `value`.
fn setting(instance: &Value, field: &str, value: Value) -> Value {
    let mut changed = instance.clone();
    changed[field] = value;
    changed
}

/// drive-store-schema's "A delivery's fields": `v4.Delivery` requires the
/// six fields that weir-delivery spells for `weir-delivery/3` and no other,
/// and refuses a number, no reader, an earlier format and an empty message
/// (weir-delivery-alone-spells-a-deliverys-records). weir's schema form
/// holds no keyword that refuses an item named twice, so weir-delivery's
/// reader refuses a reader named twice, and flume commits only what weir's
/// `record` gives, which names none twice.
#[test]
fn version_four_delivery_holds_weirs_fields() {
    assert_eq!(
        required_in(4, "Delivery"),
        [
            "expires_at",
            "format",
            "key",
            "message",
            "readers",
            "recorded_at"
        ]
    );
    let examples = version_four_examples("Delivery");
    let example = &examples[0];

    let numbered = setting(example, "number", json!(3));
    assert!(!fails_in(4, "Delivery", &numbered).is_empty());
    let no_reader = setting(example, "readers", json!([]));
    assert_eq!(
        fails_in(4, "Delivery", &no_reader),
        [failure("/readers", "minItems")]
    );
    let earlier = setting(example, "format", json!("weir-delivery/2"));
    assert_eq!(
        fails_in(4, "Delivery", &earlier),
        [failure("/format", "const")]
    );
    let empty = setting(example, "message", json!(""));
    assert_eq!(
        fails_in(4, "Delivery", &empty),
        [failure("/message", "minLength")]
    );
    let long = setting(example, "message", json!("a".repeat(12_001)));
    assert_eq!(
        fails_in(4, "Delivery", &long),
        [failure("/message", "maxLength")]
    );
    let key = setting(example, "key", json!("k".repeat(513)));
    assert_eq!(
        fails_in(4, "Delivery", &key),
        [failure("/key", "maxLength")]
    );

    let twice = setting(example, "readers", json!(["ops", "ops"]));
    let refused = weir_delivery::json::read(&twice.to_string()).unwrap_err();
    assert_eq!(refused.field, "readers", "{refused}");
}

/// drive-store-schema's "A hand-over, a confirm and a known name": each of
/// `v4.Handover`, `v4.Confirmation` and `v4.Known` requires the fields that
/// weir-delivery spells for its format and no other; a confirmation with a
/// number, a hand-over by a way that is not lowercase letters and hyphens,
/// and a known name with a key are refused
/// (weir-delivery-alone-spells-a-deliverys-records).
#[test]
fn version_four_handover_confirmation_and_known_hold_weirs_fields() {
    assert_eq!(
        required_in(4, "Handover"),
        ["at", "by", "format", "key", "reader"]
    );
    assert_eq!(
        required_in(4, "Confirmation"),
        ["at", "format", "key", "reader"]
    );
    assert_eq!(required_in(4, "Known"), ["format", "known_at", "reader"]);

    let handover = &version_four_examples("Handover")[0];
    let confirmation = &version_four_examples("Confirmation")[0];
    let known = &version_four_examples("Known")[0];

    let numbered = setting(confirmation, "number", json!(3));
    assert!(!fails_in(4, "Confirmation", &numbered).is_empty());
    let capital = setting(handover, "by", json!("Notice"));
    assert_eq!(
        fails_in(4, "Handover", &capital),
        [failure("/by", "pattern")]
    );
    let keyed = setting(
        known,
        "key",
        json!("fix--a/1a2b3c4d/stage/code/1/delivered"),
    );
    assert!(!fails_in(4, "Known", &keyed).is_empty());
    let earlier = setting(confirmation, "format", json!("weir-confirmation/2"));
    assert_eq!(
        fails_in(4, "Confirmation", &earlier),
        [failure("/format", "const")]
    );
}

/// drive-store-schema's "Each example through weir's reader": each example
/// of version 4 reads through weir-delivery's JSON as the event its name
/// says, and writes back as the same JSON, so a field the schema adds,
/// renames or leaves out fails here
/// (weir-delivery-alone-spells-a-deliverys-records).
#[test]
fn version_four_examples_read_through_weir_delivery() {
    let mut read = 0;
    for name in ["Delivery", "Handover", "Confirmation", "Known"] {
        for example in version_four_examples(name) {
            let event = weir_delivery::json::read(&example.to_string())
                .unwrap_or_else(|refused| panic!("weir refuses v4.{name} {example}: {refused}"));
            assert_eq!(event.name(), name, "{example}");
            let written: Value = serde_json::from_str(&weir_delivery::json::write(&event))
                .expect("weir writes JSON");
            assert_eq!(written, example, "v4.{name}");
            read += 1;
        }
    }
    assert!(read >= 8, "{read} examples");
}

/// drive-store-schema's "A decline's facts": `v5.LaunchDeclined` requires
/// exactly `launch`, `lease`, `host`, `lack`, `words` and `at`, each
/// example passes, and a lack of no such word, a lease of 0, empty words, a
/// host of null and a decline naming a place are each refused
/// (each-event-of-a-place-holds-its-own-facts,
/// a-launch-is-offered-only-to-hosts-that-can-take-it).
#[test]
fn launch_declined_holds_a_declines_facts() {
    assert_eq!(
        required_in(5, "LaunchDeclined"),
        ["at", "host", "lack", "launch", "lease", "words"]
    );
    let examples = read_in(5, "LaunchDeclined.schema.json")["examples"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert!(examples.len() >= 2, "v5.LaunchDeclined gives two examples");
    for example in &examples {
        assert_eq!(
            fails_in(5, "LaunchDeclined", example),
            Vec::<Failure>::new(),
            "v5.LaunchDeclined: {example}"
        );
    }
    let example = &examples[0];
    for lack in ["repository", "kind", "stream", "room"] {
        let lacking = setting(example, "lack", json!(lack));
        assert_eq!(
            fails_in(5, "LaunchDeclined", &lacking),
            Vec::<Failure>::new(),
            "{lack}"
        );
    }

    let money = setting(example, "lack", json!("money"));
    assert_eq!(
        fails_in(5, "LaunchDeclined", &money),
        [failure("/lack", "enum")]
    );
    let none = setting(example, "lease", json!(0));
    assert_eq!(
        fails_in(5, "LaunchDeclined", &none),
        [failure("/lease", "minimum")]
    );
    let empty = setting(example, "words", json!(""));
    assert_eq!(
        fails_in(5, "LaunchDeclined", &empty),
        [failure("/words", "minLength")]
    );
    let long = setting(example, "words", json!("a".repeat(1001)));
    assert_eq!(
        fails_in(5, "LaunchDeclined", &long),
        [failure("/words", "maxLength")]
    );
    let nobody = setting(example, "host", Value::Null);
    assert_eq!(
        fails_in(5, "LaunchDeclined", &nobody),
        [failure("/host", "type")]
    );
    let placed = setting(example, "place", json!("4bf92f3577b34da6a3ce929d0e0e4736"));
    assert!(!fails_in(5, "LaunchDeclined", &placed).is_empty());
}
