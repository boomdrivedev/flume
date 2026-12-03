//! The fold of the store's events into its places: what each event means
//! (each-place-is-a-state-machine-built-from-its-events).

use flume_events::{Event, PlaceFacts, Places};
use serde_json::{json, Value};

const PLACE: &str = "0af7651916cd43dd8448eb211c80319c";

fn event(name: &str, mut fields: Value) -> Event {
    if fields.get("place").is_none() && name != "v1.LaunchOffered" {
        fields["place"] = json!(PLACE);
    }
    if fields.get("lease").is_none() {
        fields["lease"] = Value::Null;
    }
    Event::read(name, fields).unwrap_or_else(|why| panic!("{why}"))
}

fn launched(branch: &str, at: &str) -> Event {
    event(
        "v1.PlaceLaunched",
        json!({
            "name": "store-drives", "kind": "flume/fix@2",
            "repository": "madswan/atlas", "branch": branch, "base": "main",
            "at": at
        }),
    )
}

fn ended(word: &str, commit: Option<&str>, at: &str) -> Event {
    event(
        "v1.PlaceEnded",
        json!({ "word": word, "commit": commit, "at": at }),
    )
}

fn stage(index: u32, name: &str, state: &str, starts: u32) -> Event {
    event(
        "v1.StageChanged",
        json!({ "index": index, "name": name, "state": state, "starts": starts, "since": null }),
    )
}

fn the_place(places: &Places) -> PlaceFacts {
    places.get(PLACE).cloned().expect("the place stands")
}

#[test]
fn the_fold_gives_each_events_meaning() {
    // PlaceLaunched makes the place, with no stage and no end.
    let mut places = Places::of([&launched("fix/store-drives", "2026-11-30T09:15:00Z")]);
    let place = the_place(&places);
    assert_eq!(place.launch.kind, "flume/fix@2");
    assert_eq!(place.launch.repository.as_deref(), Some("madswan/atlas"));
    assert_eq!(place.launch.at, "2026-11-30T09:15:00Z");
    assert!(place.stages.is_empty() && place.ended.is_none());

    // Each change names what it changes; a stage past the last follows it.
    for change in [
        stage(0, "code", "begun", 1),
        stage(1, "stages.test#1/1", "starting", 1),
        stage(9, "nowhere", "begun", 1),
        stage(0, "code", "delivered", 1),
        event(
            "v1.QuestionAsked",
            json!({ "question": "stage/code/1/ended-short", "stage": "code",
                    "words": "Which drive?", "addressee": null }),
        ),
        event(
            "v1.QuestionAnswered",
            json!({ "question": "stage/code/1/ended-short", "words": "local",
                    "by": "design", "at": "2026-11-30T09:30:00Z" }),
        ),
        event(
            "v1.EndRecorded",
            json!({ "key": "stage/code/1/ended-short", "of": "stage", "stage": "code",
                    "start": 1, "word": "ended-short", "read_at": "2026-11-30T09:20:00Z" }),
        ),
        event(
            "v1.EndRecorded",
            json!({ "key": "stage/code/1/ended-short", "of": "stage", "stage": "code",
                    "start": 1, "word": "ended-short", "read_at": "2026-11-30T09:20:00Z" }),
        ),
    ] {
        places.apply(&change);
    }
    let place = the_place(&places);
    let stages: Vec<(&str, &str)> = place
        .stages
        .iter()
        .map(|stage| (stage.name.as_str(), stage.state.as_str()))
        .collect();
    assert_eq!(
        stages,
        [("code", "delivered"), ("stages.test#1/1", "starting")]
    );
    assert_eq!(place.questions.len(), 1);
    assert_eq!(place.questions[0].words.as_deref(), Some("Which drive?"));
    let answer = place.questions[0].answer.as_ref().expect("its answer");
    assert_eq!(
        (answer.words.as_str(), answer.by.as_deref()),
        ("local", Some("design"))
    );
    assert_eq!(place.ends.len(), 1, "an end is kept once by its key");

    // A place launches once: a launch again changes nothing.
    places.apply(&launched("fix/elsewhere", "2026-11-30T09:16:00Z"));
    assert_eq!(the_place(&places), place);

    // PlaceEnded sets its end once, and the store keeps the place.
    places.apply(&ended(
        "landed",
        Some("3213e81e7f0c2b3a"),
        "2026-11-30T09:50:00Z",
    ));
    places.apply(&ended("dropped", None, "2026-11-30T09:55:00Z"));
    let place = the_place(&places);
    let end = place.ended.as_ref().expect("its end");
    assert_eq!(
        (end.word.as_str(), end.commit.as_deref(), end.at.as_str()),
        ("landed", Some("3213e81e7f0c2b3a"), "2026-11-30T09:50:00Z")
    );

    // An offer, a lease and a live control change no place, and a change
    // or an end of a place that does not stand makes none.
    let before = places.clone();
    for example in [
        "v1.LaunchOffered",
        "v1.LeaseTaken",
        "v1.LiveControlAsked",
        "v1.LiveControlAnswered",
    ] {
        let file = format!(
            "{}/schema/v1/{}.schema.json",
            env!("CARGO_MANIFEST_DIR"),
            example.trim_start_matches("v1.")
        );
        let schema: Value = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
        places.apply(&Event::read(example, schema["examples"][0].clone()).unwrap());
    }
    places.apply(&event(
        "v1.StageChanged",
        json!({ "place": "ffffffffffffffffffffffffffffffff", "index": 0, "name": "code",
                "state": "begun", "starts": 1, "since": null }),
    ));
    places.apply(&event(
        "v1.PlaceEnded",
        json!({ "place": "ffffffffffffffffffffffffffffffff", "word": "done",
                "commit": null, "at": "2026-11-30T10:00:00Z" }),
    ));
    assert_eq!(places, before);

    // The events a place's facts make fold back into those facts.
    let facts = the_place(&places);
    let mut events = vec![facts.launched_event()];
    events.extend(facts.ended_event());
    events.extend((0..facts.stages.len()).map(|index| facts.stage_event(index)));
    for question in &facts.questions {
        events.push(facts.asked_event(question));
        events.extend(facts.answered_event(question));
    }
    events.extend(facts.ends.iter().map(|end| facts.end_event(end)));
    assert_eq!(the_place(&Places::of(&events)), facts);
}

#[test]
fn each_example_of_a_places_events_folds() {
    // Each example of a launch makes its place, and each example of an
    // end ends the place it names once that place is launched.
    let examples = |name: &str| -> Vec<Event> {
        let file = format!(
            "{}/schema/v1/{name}.schema.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let schema: Value = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
        schema["examples"]
            .as_array()
            .unwrap()
            .iter()
            .map(|example| Event::read(&format!("v1.{name}"), example.clone()).unwrap())
            .collect()
    };
    let launches = examples("PlaceLaunched");
    let ends = examples("PlaceEnded");
    let places = Places::of(launches.iter().chain(&ends));
    for launch in &launches {
        let id = launch.place().expect("a launch names its place");
        let place = places.get(id).expect("the launch makes its place");
        assert_eq!(&place.launched_event(), launch);
    }
    for end in &ends {
        let id = end.place().expect("an end names its place");
        let place = places.get(id).expect("the end's place stands");
        assert_eq!(place.ended_event().as_ref(), Some(end));
    }
}

#[test]
fn a_repeated_launch_or_end_is_dropped() {
    let launch = launched("fix/store-drives", "2026-11-30T09:15:00Z");
    let end = ended("dropped", None, "2026-11-30T09:55:00Z");
    let held = Places::of([&launch, &end]).places();

    // A launch again with another time, and an end again with the same
    // word and commit, are repeats.
    let again = [
        launched("fix/store-drives", "2026-11-30T09:16:00Z"),
        ended("dropped", None, "2026-11-30T10:05:00Z"),
    ];
    assert_eq!(Places::admit(&again, &held), Ok(vec![]));

    // A batch's own launch makes its end's place, and its repeat drops out.
    let first = [launch.clone(), launch.clone(), end.clone(), end.clone()];
    assert_eq!(Places::admit(&first, &[]), Ok(vec![launch.clone(), end]));

    // Every other event passes.
    let stage = stage(0, "code", "begun", 1);
    assert_eq!(
        Places::admit(&[launch, stage.clone()], &held),
        Ok(vec![stage])
    );
}

#[test]
fn a_launch_or_end_that_contradicts_the_store_is_refused() {
    let launch = launched("fix/store-drives", "2026-11-30T09:15:00Z");
    let dropped = ended("dropped", None, "2026-11-30T09:55:00Z");
    let held = Places::of([&launch, &dropped]).places();

    // A launch with another branch.
    let elsewhere = launched("fix/elsewhere", "2026-11-30T09:15:00Z");
    let refused = Places::admit(&[elsewhere], &held).unwrap_err();
    assert!(refused.contains(PLACE), "{refused}");

    // A done after a drop, with the batch's other events.
    let done = ended("done", None, "2026-11-30T10:00:00Z");
    let refused = Places::admit(&[stage(0, "code", "begun", 1), done], &held).unwrap_err();
    assert!(
        refused.contains(PLACE) && refused.contains("dropped"),
        "{refused}"
    );

    // An end of a place not held.
    let refused = Places::admit(
        &[ended("landed", Some("3213e81e"), "2026-11-30T10:00:00Z")],
        &[],
    )
    .unwrap_err();
    assert!(refused.contains(PLACE), "{refused}");
}
