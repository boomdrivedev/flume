//! The fold of the store's events into its places: what each event means
//! (each-place-is-a-state-machine-built-from-its-events).

use flume_events::{Event, PlaceFacts, Places};
use serde_json::{json, Value};

const PLACE: &str = "0af7651916cd43dd8448eb211c80319c";

const RUN: &str = "019ad4a2-7c3e-7b10-8f2a-3c5d6e7f8a9b";
const SECOND: &str = "019ad4b0-1a2b-7c3d-9e4f-5a6b7c8d9e0f";

fn event(name: &str, mut fields: Value) -> Event {
    if fields.get("place").is_none() && name != "v1.LaunchOffered" && name != "v1.StageEnded" {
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
            "launched_at": at
        }),
    )
}

fn ended(outcome: &str, commit: Option<&str>, at: &str) -> Event {
    event(
        "v1.PlaceEnded",
        json!({ "outcome": outcome, "commit": commit, "ended_at": at }),
    )
}

/// `StageStarted` of the place's stage `stage`, its run `run` under the id
/// `run_id`.
fn started(stage: &str, run: u32, run_id: &str) -> Event {
    event(
        "v1.StageStarted",
        json!({ "run_id": run_id, "stage": stage, "run": run,
                "started_at": "2026-11-30T09:20:00Z" }),
    )
}

/// `StageEnded` of the run `run_id`, its end `end` with `outcome`.
fn run_ended(run_id: &str, end: u32, outcome: &str) -> Event {
    event(
        "v1.StageEnded",
        json!({ "run_id": run_id, "end": end, "outcome": outcome,
                "ended_at": "2026-11-30T09:40:00Z" }),
    )
}

/// A stage's name with each of its runs' numbers and each of its ends'
/// outcomes.
type StageRuns = (String, Vec<(i64, Vec<String>)>);

/// Each stage of the place with each run's number and each of its ends'
/// outcomes.
fn runs(place: &PlaceFacts) -> Vec<StageRuns> {
    place
        .stages
        .iter()
        .map(|stage| {
            let runs = stage
                .runs
                .iter()
                .map(|run| {
                    let ends = run.ends.iter().map(|end| end.outcome.clone()).collect();
                    (run.run, ends)
                })
                .collect();
            (stage.name.clone(), runs)
        })
        .collect()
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
    assert_eq!(place.launch.launched_at, "2026-11-30T09:15:00Z");
    assert!(place.stages.is_empty() && place.ended.is_none());

    // Each change names what it changes.
    for change in [
        started("code", 1, RUN),
        run_ended(RUN, 1, "ended-short"),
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
        run_ended(RUN, 2, "delivered"),
    ] {
        places.apply(&change);
    }
    let place = the_place(&places);
    assert_eq!(
        runs(&place),
        [(
            "code".to_string(),
            vec![(1, vec!["ended-short".to_string(), "delivered".to_string()])]
        )]
    );
    assert_eq!(
        places.run(RUN).map(|(_, stage, run)| (stage, run.run)),
        Some(("code", 1))
    );
    assert_eq!(place.questions.len(), 1);
    assert_eq!(place.questions[0].words.as_deref(), Some("Which drive?"));
    let answer = place.questions[0].answer.as_ref().expect("its answer");
    assert_eq!(
        (answer.words.as_str(), answer.by.as_deref()),
        ("local", Some("design"))
    );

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
        (
            end.outcome.as_str(),
            end.commit.as_deref(),
            end.ended_at.as_str()
        ),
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
        "v1.StageStarted",
        json!({ "place": "ffffffffffffffffffffffffffffffff", "run_id": SECOND,
                "stage": "code", "run": 1, "started_at": "2026-11-30T09:20:00Z" }),
    ));
    places.apply(&run_ended(SECOND, 1, "delivered"));
    places.apply(&event(
        "v1.PlaceEnded",
        json!({ "place": "ffffffffffffffffffffffffffffffff", "outcome": "done",
                "commit": null, "ended_at": "2026-11-30T10:00:00Z" }),
    ));
    assert_eq!(places, before);

    // The events a place's facts make fold back into those facts.
    let facts = the_place(&places);
    let mut events = vec![facts.launched_event()];
    events.extend(facts.ended_event());
    for stage in &facts.stages {
        for run in &stage.runs {
            events.push(facts.started_event(&stage.name, run));
            events.extend(run.ends.iter().map(|end| facts.run_ended_event(run, end)));
        }
    }
    for question in &facts.questions {
        events.push(facts.asked_event(question));
        events.extend(facts.answered_event(question));
    }
    assert_eq!(the_place(&Places::of(&events)), facts);
}

#[test]
fn a_run_and_its_ends_fold_in_turn() {
    let mut places = Places::of([&launched("fix/store-drives", "2026-11-30T09:15:00Z")]);
    for change in [
        // A run out of turn makes no stage, and an end of no run changes
        // nothing.
        started("verify", 2, SECOND),
        run_ended(SECOND, 1, "delivered"),
        started("verify", 1, RUN),
        // A run under an id held of another run changes nothing.
        started("code", 1, RUN),
        // An end out of turn, and an end again, change nothing.
        run_ended(RUN, 2, "delivered"),
        run_ended(RUN, 1, "ended-short"),
        run_ended(RUN, 1, "delivered"),
        started("code", 1, SECOND),
        // A run again changes nothing.
        started("code", 1, "019ad4b0-ffff-7c3d-9e4f-5a6b7c8d9e0f"),
    ] {
        places.apply(&change);
    }
    let place = the_place(&places);
    assert_eq!(
        runs(&place),
        [
            ("code".to_string(), vec![(1, vec![])]),
            (
                "verify".to_string(),
                vec![(1, vec!["ended-short".to_string()])]
            ),
        ],
        "stages in order of their names"
    );
    assert_eq!(
        place.run("code", 1).map(|run| run.run_id.as_str()),
        Some(SECOND)
    );
    assert_eq!(
        places
            .run(SECOND)
            .map(|(place, stage, _)| (place.id.as_str(), stage)),
        Some((PLACE, "code"))
    );
    assert!(places.run("019ad4b0-ffff-7c3d-9e4f-5a6b7c8d9e0f").is_none());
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
    let asked = event(
        "v1.QuestionAsked",
        json!({ "question": "stage/code/1/ended-short", "stage": "code",
                "words": "Which drive?", "addressee": null }),
    );
    assert_eq!(
        Places::admit(&[launch, asked.clone()], &held),
        Ok(vec![asked])
    );
}

#[test]
fn a_repeated_run_or_end_is_dropped() {
    let launch = launched("fix/store-drives", "2026-11-30T09:15:00Z");
    let run = started("code", 1, RUN);
    let end = run_ended(RUN, 1, "ended-short");
    let held = Places::of([&launch, &run, &end]).places();

    // A run again under another id, and an end again with another
    // outcome, are repeats.
    let again = [started("code", 1, SECOND), run_ended(RUN, 1, "delivered")];
    assert_eq!(Places::admit(&again, &held), Ok(vec![]));

    // A batch's own run takes its end, and their repeats drop out.
    let first = [
        launch.clone(),
        run.clone(),
        run.clone(),
        end.clone(),
        end.clone(),
    ];
    assert_eq!(
        Places::admit(&first, &[]),
        Ok(vec![launch, run.clone(), end.clone()])
    );

    // The next run and the next end pass.
    let next = [run_ended(RUN, 2, "delivered"), started("code", 2, SECOND)];
    assert_eq!(Places::admit(&next, &held), Ok(next.to_vec()));
}

#[test]
fn a_run_or_end_out_of_turn_is_refused() {
    let launch = launched("fix/store-drives", "2026-11-30T09:15:00Z");
    let run = started("code", 1, RUN);
    let held = Places::of([&launch, &run]).places();
    let refused = |events: &[Event], held: &[PlaceFacts]| {
        Places::admit(events, held).expect_err("the guard refuses the batch")
    };

    // A run skipped, naming the place, the stage and the run, with the
    // batch's other events.
    let asked = event(
        "v1.QuestionAsked",
        json!({ "question": "stage/code/1/ended-short", "stage": "code",
                "words": null, "addressee": null }),
    );
    let skipped = refused(&[asked, started("code", 3, SECOND)], &held);
    assert!(
        skipped.contains(PLACE) && skipped.contains("code") && skipped.contains("run 3"),
        "{skipped}"
    );

    // A run of a place not held.
    let unlaunched = refused(&[started("code", 1, RUN)], &[]);
    assert!(unlaunched.contains(PLACE), "{unlaunched}");

    // A run under the id of another run.
    let taken = refused(&[started("verify", 1, RUN)], &held);
    assert!(taken.contains("verify") && taken.contains(RUN), "{taken}");

    // An end skipped, and an end of a run not held, naming the run.
    let skipped = refused(&[run_ended(RUN, 2, "delivered")], &held);
    assert!(
        skipped.contains(RUN) && skipped.contains("end 2"),
        "{skipped}"
    );
    let unheld = refused(&[run_ended(SECOND, 1, "delivered")], &held);
    assert!(unheld.contains(SECOND), "{unheld}");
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
    let refused = Places::admit(&[started("code", 1, RUN), done], &held).unwrap_err();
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
