//! The fold of the store's events into its places: what each event means
//! (flume-host-brings-flumes-store-into-line-with-the-held-state).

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

fn launched(mark: Option<&str>) -> Event {
    event(
        "v1.PlaceLaunched",
        json!({
            "name": "store-drives", "kind": "fix", "version": 2,
            "identity": "flume/fix@2", "repository": "madswan/atlas",
            "branch": "fix/store-drives", "base": "main", "lands": true,
            "stream": "default", "mark": mark, "stages": ["code", "review"],
            "launched_at": "2026-11-30T09:15:00Z"
        }),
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
    // PlaceLaunched makes the place, its stages not reached.
    let mut places = Places::of([&launched(None)]);
    let place = the_place(&places);
    assert_eq!(place.phase, "making");
    assert_eq!(place.launch.repository.as_deref(), Some("madswan/atlas"));
    let states: Vec<(&str, &str, i64)> = place
        .stages
        .iter()
        .map(|stage| (stage.name.as_str(), stage.state.as_str(), stage.starts))
        .collect();
    assert_eq!(
        states,
        [("code", "not-reached", 0), ("review", "not-reached", 0)]
    );

    // Each change names what it changes.
    for change in [
        event(
            "v1.PlacePhaseChanged",
            json!({ "phase": "live", "commit": null, "at": null }),
        ),
        stage(0, "code", "begun", 1),
        stage(2, "stages.test#1/1", "starting", 1),
        stage(9, "nowhere", "begun", 1),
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
    assert_eq!(place.phase, "live");
    let stages: Vec<(&str, &str)> = place
        .stages
        .iter()
        .map(|stage| (stage.name.as_str(), stage.state.as_str()))
        .collect();
    assert_eq!(
        stages,
        [
            ("code", "begun"),
            ("review", "not-reached"),
            ("stages.test#1/1", "starting")
        ]
    );
    assert_eq!(place.questions.len(), 1);
    assert_eq!(place.questions[0].words.as_deref(), Some("Which drive?"));
    let answer = place.questions[0].answer.as_ref().expect("its answer");
    assert_eq!(
        (answer.words.as_str(), answer.by.as_deref()),
        ("local", Some("design"))
    );
    assert_eq!(place.ends.len(), 1, "an end is kept once by its key");

    // A second launch replaces its launch facts and keeps the rest.
    places.apply(&launched(Some("F1")));
    let again = the_place(&places);
    assert_eq!(again.launch.mark.as_deref(), Some("F1"));
    assert_eq!((again.stages.len(), again.questions.len()), (3, 1));

    // An offer, a lease and a live control change no place, and a change
    // of a place that does not stand makes none.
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
    assert_eq!(places, before);

    // The events a place's facts make fold back into those facts.
    let facts = the_place(&places);
    let mut events = vec![facts.launched_event(), facts.phase_event()];
    events.extend((0..facts.stages.len()).map(|index| facts.stage_event(index)));
    for question in &facts.questions {
        events.push(facts.asked_event(question));
        events.extend(facts.answered_event(question));
    }
    events.extend(facts.ends.iter().map(|end| facts.end_event(end)));
    assert_eq!(the_place(&Places::of(&events)), facts);

    // PlaceRemoved takes the place out.
    places.apply(&facts.removed_event("2026-11-30T11:00:00Z"));
    assert!(places.places().is_empty());
}
