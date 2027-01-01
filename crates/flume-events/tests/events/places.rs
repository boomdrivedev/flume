//! The fold of the store's events into its places: what each event means
//! (each-place-is-a-state-machine-built-from-its-events).

use crate::pinned;
use flume_events::{Event, PlaceFacts, Places, Runs};
use serde_json::{json, Value};

const PLACE: &str = "0af7651916cd43dd8448eb211c80319c";

const RUN: &str = "019ad4a2-7c3e-7b10-8f2a-3c5d6e7f8a9b";
const SECOND: &str = "019ad4b0-1a2b-7c3d-9e4f-5a6b7c8d9e0f";

fn event(name: &str, mut fields: Value) -> Event {
    if fields.get("place").is_none()
        && !["v1.LaunchOffered", "v1.StageEnded", "v2.StageEnded"].contains(&name)
    {
        fields["place"] = json!(PLACE);
    }
    let of_a_lease: &[&str] = match name.starts_with("v10.") {
        true => &["launch_id", "lease_number"],
        false => &["lease"],
    };
    for field in of_a_lease {
        if fields.get(field).is_none() {
            fields[field] = Value::Null;
        }
    }
    Event::read(name, fields).unwrap_or_else(|why| panic!("{why}"))
}

/// Each example of the event `name` of version `version`, from the pinned
/// copy that the devenv shell names
/// (a-tool-builds-each-schema-only-from-its-pinned-set).
fn examples(version: u32, name: &str) -> Vec<Event> {
    let file = pinned::DRIVE
        .pinned()
        .unwrap_or_else(|why| panic!("{why}"))
        .join(format!("v{version}/{name}.schema.json"));
    let schema: Value = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
    schema["examples"]
        .as_array()
        .unwrap()
        .iter()
        .map(|example| Event::read(&format!("v{version}.{name}"), example.clone()).unwrap())
        .collect()
}

const QUESTION: &str = "019ad3a4-5b00-7a3c-9e21-4f0d6b7c8a91";
const OTHER_QUESTION: &str = "019ad3a9-7c00-7d44-a1b2-3c4d5e6f7081";
const MOVE: &str = "019ad3b0-1a00-7b11-8c22-3d44e55f6071";
const EARLIER_MOVE: &str = "019ad3af-0000-7b11-8c22-3d44e55f6071";

/// `QuestionAsked` of the place's question `key` under the id `id`,
/// asked at `at`, with `words`, taking `moves`.
fn asked(key: &str, id: &str, at: &str, words: Option<&str>, moves: &[&str]) -> Event {
    event(
        "v1.QuestionAsked",
        json!({ "id": id, "question": key, "stage": "code", "words": words,
                "addressee": null, "asked_at": at, "moves": moves }),
    )
}

/// `QuestionAnswered` of the place's question `id`, given by `by`.
fn answered(id: &str, words: &str, by: Option<&str>) -> Event {
    event(
        "v1.QuestionAnswered",
        json!({ "question": id, "words": words, "by": by, "at": "2026-11-30T09:30:00Z" }),
    )
}

/// `QuestionHeld` of the place's question `id`, with `words`, at `at`.
fn held_on(id: &str, words: &str, at: &str) -> Event {
    event(
        "v1.QuestionHeld",
        json!({ "question": id, "words": words, "by": "member-7f3a", "at": at }),
    )
}

/// `QuestionMovesChanged` of the place's question `id`, taking `moves`.
fn moves_changed(id: &str, moves: &[&str]) -> Event {
    event(
        "v1.QuestionMovesChanged",
        json!({ "question": id, "moves": moves, "at": "2026-11-30T09:30:01Z" }),
    )
}

/// `QuestionHoldEnded` of the place's question `id`, at `at`.
fn hold_ended(id: &str, at: &str) -> Event {
    event("v1.QuestionHoldEnded", json!({ "question": id, "at": at }))
}

/// `QuestionWordsChanged` of the place's question `id`, to `words`.
fn words_changed(id: &str, words: &str) -> Event {
    event(
        "v1.QuestionWordsChanged",
        json!({ "question": id, "words": words, "at": "2026-11-30T09:26:00Z" }),
    )
}

/// `MoveMade` of the move `id` on the question `question`.
fn made(id: &str, question: &str, made: &str, words: Option<&str>) -> Event {
    event(
        "v1.MoveMade",
        json!({ "id": id, "question": question, "move": made, "words": words,
                "by": "member-7f3a", "made_at": "2026-11-30T09:30:00Z" }),
    )
}

/// `MoveAnswered` of the move `id`, done or not.
fn move_answered(id: &str, done: bool, words: Option<&str>) -> Event {
    event(
        "v1.MoveAnswered",
        json!({ "id": id, "done": done, "words": words, "host": null,
                "at": "2026-11-30T09:30:02Z" }),
    )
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

/// `v2.StageEnded` of the run `run_id`, its end `end` with `outcome`.
fn run_ended_v2(run_id: &str, end: u32, outcome: &str) -> Event {
    event(
        "v2.StageEnded",
        json!({ "run_id": run_id, "end": end, "outcome": outcome,
                "ended_at": "2026-12-05T09:40:00Z" }),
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
        asked(
            "stage/code/1/ended-short",
            QUESTION,
            "2026-11-30T09:20:00Z",
            Some("Which drive?"),
            &["answer", "retry", "hold", "drop"],
        ),
        answered(QUESTION, "local", Some("design")),
        moves_changed(QUESTION, &[]),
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
    assert!(place.questions[0].moves.is_empty());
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
    for (version, name) in [
        (1, "LaunchOffered"),
        (1, "LeaseTaken"),
        (1, "LiveControlAsked"),
        (1, "LiveControlAnswered"),
        (6, "ReadingTaken"),
        (7, "LaunchOffered"),
    ] {
        places.apply(&examples(version, name)[0]);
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

    // The events a place's facts make fold back into those facts, beside
    // its launch of version 1, which flume reads and makes no more.
    let facts = the_place(&places);
    assert_eq!(facts.launched_event(), None);
    let mut events = vec![launched("fix/store-drives", "2026-11-30T09:15:00Z")];
    events.extend(facts.ended_event());
    for stage in &facts.stages {
        for run in &stage.runs {
            events.push(facts.started_event(&stage.name, run, Runs::Agent));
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
fn a_move_and_its_answer_fold_in_turn() {
    let key = "stage/code/1/ended-short";
    let mut places = Places::of([
        &launched("fix/store-drives", "2026-11-30T09:15:00Z"),
        &asked(
            key,
            QUESTION,
            "2026-11-30T09:20:00Z",
            Some("Which drive?"),
            &["answer", "retry", "hold", "drop"],
        ),
    ]);
    let question = the_place(&places).questions[0].clone();
    assert_eq!(
        (question.id.as_str(), question.asked_at.as_str()),
        (QUESTION, "2026-11-30T09:20:00Z")
    );
    assert_eq!(question.moves, ["answer", "retry", "hold", "drop"]);

    for change in [
        // A move, then the same move again with other words.
        made(MOVE, QUESTION, "answer", Some("local")),
        made(MOVE, QUESTION, "answer", Some("elsewhere")),
        // A move of a place that does not stand makes none.
        event(
            "v1.MoveMade",
            json!({ "place": "ffffffffffffffffffffffffffffffff", "id": EARLIER_MOVE,
                    "question": QUESTION, "move": "drop", "words": null,
                    "by": "member-7f3a", "made_at": "2026-11-30T09:30:00Z" }),
        ),
        // Its answer, then an answer again, then an answer of no move.
        move_answered(MOVE, true, None),
        move_answered(MOVE, false, Some("the question takes no move now")),
        move_answered(EARLIER_MOVE, true, None),
        // The question asked again under another id, time and words keeps
        // its first; a change of its moves sets them.
        asked(
            key,
            OTHER_QUESTION,
            "2026-11-30T09:31:00Z",
            Some("Which base?"),
            &["drop"],
        ),
        moves_changed(QUESTION, &[]),
    ] {
        places.apply(&change);
    }
    let place = the_place(&places);
    assert_eq!(place.moves.len(), 1, "{:?}", place.moves);
    let made_once = &place.moves[0];
    assert_eq!(
        (
            made_once.id.as_str(),
            made_once.place.as_str(),
            made_once.question.as_str(),
            made_once.r#move.as_str(),
            made_once.words.as_deref(),
            made_once.by.as_str(),
        ),
        (
            MOVE,
            PLACE,
            QUESTION,
            "answer",
            Some("local"),
            "member-7f3a"
        )
    );
    let answer = made_once.answer.as_ref().expect("its answer");
    assert_eq!((answer.done, answer.words.as_deref()), (true, None));
    let question = &place.questions[0];
    assert_eq!(
        (
            question.id.as_str(),
            question.asked_at.as_str(),
            question.words.as_deref()
        ),
        (QUESTION, "2026-11-30T09:20:00Z", Some("Which drive?"))
    );
    assert!(question.moves.is_empty(), "{:?}", question.moves);
    assert_eq!(
        place.question_of_id(QUESTION).map(|held| held.key.as_str()),
        Some(key)
    );
    assert!(place.question_of_id(OTHER_QUESTION).is_none());

    // Moves stand in order of their ids, whatever order they come in.
    places.apply(&made(EARLIER_MOVE, QUESTION, "drop", None));
    let ids: Vec<String> = the_place(&places)
        .moves
        .iter()
        .map(|held| held.id.clone())
        .collect();
    assert_eq!(ids, [EARLIER_MOVE, MOVE]);

    // The events a place's moves make fold back into them.
    let facts = the_place(&places);
    let mut events = vec![launched("fix/store-drives", "2026-11-30T09:15:00Z")];
    for question in &facts.questions {
        events.push(facts.asked_event(question));
        events.push(facts.moves_changed_event(question, "2026-11-30T09:30:01Z"));
    }
    for held in &facts.moves {
        events.push(facts.made_event(held));
        if let Some(answer) = &held.answer {
            events.push(facts.move_answered_event(&held.id, answer));
        }
    }
    assert_eq!(the_place(&Places::of(&events)), facts);
}

#[test]
fn a_failed_runs_end_of_version_two_is_folded() {
    let launch = launched("update/move", "2026-12-05T09:15:00Z");
    let start = started("main.move", 1, RUN);
    let failed = run_ended_v2(RUN, 1, "failed");
    let places = Places::of([&launch, &start, &failed]);
    let place = the_place(&places);
    assert_eq!(
        runs(&place),
        [(
            "main.move".to_string(),
            vec![(1, vec!["failed".to_string()])]
        )],
        "one run with one end, failed"
    );

    // The place's facts give the end back as v2.StageEnded, and an end of
    // every other outcome as v1.StageEnded.
    let run = place.run("main.move", 1).expect("the run");
    assert_eq!(place.run_ended_event(run, &run.ends[0]), failed);
    let mut delivered = run.ends[0].clone();
    delivered.outcome = "delivered".to_string();
    assert_eq!(
        place.run_ended_event(run, &delivered).name(),
        "v1.StageEnded"
    );

    // The guard takes the end once, and drops it again, as for version 1.
    let held = Places::of([&launch, &start]).places();
    assert_eq!(
        Places::admit(std::slice::from_ref(&failed), &held),
        Ok(vec![failed.clone()])
    );
    assert_eq!(
        Places::admit(std::slice::from_ref(&failed), &places.places()),
        Ok(vec![])
    );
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
    // Each example of a launch, of version 1 and of version 3, makes its
    // place, and each example of an end ends the place it names once that
    // place is launched. The place gives a launch of version 3 back, and
    // none for one of version 1, which holds no stream and no priority.
    for version in [1, 3] {
        let launches = examples(version, "PlaceLaunched");
        let places = Places::of(&launches);
        for launch in &launches {
            let id = launch.place().expect("a launch names its place");
            let place = places.get(id).expect("the launch makes its place");
            let given = place.launched_event();
            assert_eq!(given.as_ref(), (version == 3).then_some(launch));
        }
    }
    let launches = examples(1, "PlaceLaunched");
    let ends = examples(1, "PlaceEnded");
    let places = Places::of(launches.iter().chain(&ends));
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
    let asked = asked(
        "stage/code/1/ended-short",
        QUESTION,
        "2026-11-30T09:20:00Z",
        Some("Which drive?"),
        &[],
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
    let asked = asked(
        "stage/code/1/ended-short",
        QUESTION,
        "2026-11-30T09:20:00Z",
        None,
        &[],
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

#[test]
fn a_repeated_answer_of_a_move_is_dropped() {
    let key = "stage/code/1/ended-short";
    let launch = launched("fix/store-drives", "2026-11-30T09:15:00Z");
    let question = asked(key, QUESTION, "2026-11-30T09:20:00Z", None, &["drop"]);
    let move_made = made(MOVE, QUESTION, "drop", None);
    let done = move_answered(MOVE, true, None);
    let held = Places::of([&launch, &question, &move_made, &done]).places();

    // A move again, and an answer again with other words, are repeats.
    let again = [
        move_made.clone(),
        move_answered(MOVE, false, Some("the place's work is over")),
    ];
    assert_eq!(Places::admit(&again, &held), Ok(vec![]));

    // A batch's own move takes its answer, and their repeats drop out.
    let unanswered = Places::of([&launch, &question]).places();
    let first = [
        move_made.clone(),
        move_made.clone(),
        done.clone(),
        move_answered(MOVE, false, None),
    ];
    assert_eq!(
        Places::admit(&first, &unanswered),
        Ok(vec![move_made, done])
    );
}

#[test]
fn an_answer_of_no_move_is_refused() {
    let launch = launched("fix/store-drives", "2026-11-30T09:15:00Z");
    let held = Places::of([&launch]).places();
    let question = asked(
        "stage/code/1/ended-short",
        QUESTION,
        "2026-11-30T09:20:00Z",
        None,
        &[],
    );
    let refused = Places::admit(&[question, move_answered(MOVE, true, None)], &held)
        .expect_err("the guard refuses the batch");
    assert!(refused.contains(MOVE), "{refused}");
    // Nor is it taken where its place is not held.
    let refused = Places::admit(&[move_answered(MOVE, true, None)], &[]).unwrap_err();
    assert!(refused.contains(MOVE), "{refused}");
}

#[test]
fn a_question_under_two_ids_is_refused() {
    let key = "stage/code/1/ended-short";
    let other = "wait/lost/code/1764494400";
    let launch = launched("fix/store-drives", "2026-11-30T09:15:00Z");
    let first = asked(key, QUESTION, "2026-11-30T09:20:00Z", None, &["answer"]);
    let held = Places::of([&launch, &first]).places();

    // The question again under its id is a repeat, whatever its words and
    // moves.
    let again = asked(key, QUESTION, "2026-11-30T09:20:00Z", Some("Which?"), &[]);
    assert_eq!(Places::admit(&[again], &held), Ok(vec![]));

    // Its key under another id, naming the question, with the batch's
    // other events.
    let elsewhere = asked(key, OTHER_QUESTION, "2026-11-30T09:21:00Z", None, &[]);
    let refused = Places::admit(&[started("code", 1, RUN), elsewhere], &held).unwrap_err();
    assert!(
        refused.contains(key) && refused.contains(OTHER_QUESTION),
        "{refused}"
    );

    // Another key under its id.
    let taken = asked(other, QUESTION, "2026-11-30T09:21:00Z", Some("lost"), &[]);
    let refused = Places::admit(&[taken], &held).unwrap_err();
    assert!(
        refused.contains(other) && refused.contains(QUESTION),
        "{refused}"
    );

    // A batch's own question holds its id against the batch's next.
    let unasked = Places::of([&launch]).places();
    let twice = [
        asked(key, QUESTION, "2026-11-30T09:20:00Z", None, &[]),
        asked(key, OTHER_QUESTION, "2026-11-30T09:20:00Z", None, &[]),
    ];
    assert!(Places::admit(&twice, &unasked).is_err());
}

#[test]
fn each_later_act_on_a_question_is_its_own_event() {
    let key = "stage/code/1/ended-short";
    let launch = launched("fix/store-drives", "2026-11-30T09:15:00Z");
    let first = asked(
        key,
        QUESTION,
        "2026-11-30T09:20:00Z",
        Some("Which?"),
        &["answer"],
    );
    let held = Places::of([&launch, &first]).places();

    // A hold, an answer and a change of the moves, by the question's id,
    // pass.
    let later = [
        held_on(QUESTION, "on the person's desk", "2026-11-30T09:24:00Z"),
        answered(QUESTION, "local", Some("member-7f3a")),
        moves_changed(QUESTION, &[]),
    ];
    assert_eq!(Places::admit(&later, &held), Ok(later.to_vec()));

    // Then the same hold, an answer again with other words, and the same
    // moves again, are repeats; a later hold replaces the first.
    let done = Places::of([&launch, &first, &later[0], &later[1], &later[2]]).places();
    let again = [
        held_on(QUESTION, "on the person's desk", "2026-11-30T09:24:00Z"),
        answered(QUESTION, "elsewhere", None),
        moves_changed(QUESTION, &[]),
    ];
    assert_eq!(Places::admit(&again, &done), Ok(vec![]));
    let replaced = held_on(QUESTION, "on the planner's desk", "2026-11-30T09:26:00Z");
    assert_eq!(
        Places::admit(std::slice::from_ref(&replaced), &done),
        Ok(vec![replaced.clone()])
    );
    let mut places = Places::of([&launch, &first, &later[0]]);
    places.apply(&replaced);
    let hold = the_place(&places).questions[0]
        .hold
        .clone()
        .expect("its hold");
    assert_eq!(
        (hold.words.as_str(), hold.by.as_deref(), hold.at.as_str()),
        (
            "on the planner's desk",
            Some("member-7f3a"),
            "2026-11-30T09:26:00Z"
        )
    );
    assert_eq!(
        done[0].questions[0]
            .answer
            .as_ref()
            .map(|answer| answer.words.as_str()),
        Some("local")
    );

    // A hold, an answer or a change of the moves of a question not asked
    // is refused, naming the question.
    for unasked in [
        held_on(OTHER_QUESTION, "later", "2026-11-30T09:24:00Z"),
        answered(OTHER_QUESTION, "local", None),
        moves_changed(OTHER_QUESTION, &["drop"]),
    ] {
        let refused = Places::admit(&[unasked], &held).unwrap_err();
        assert!(refused.contains(OTHER_QUESTION), "{refused}");
    }

    // A batch's own question takes its later events.
    let unasked = Places::of([&launch]).places();
    let batch = [
        first.clone(),
        later[0].clone(),
        later[1].clone(),
        later[2].clone(),
    ];
    assert_eq!(Places::admit(&batch, &unasked), Ok(batch.to_vec()));
}

#[test]
fn a_holds_end_and_a_change_of_words_are_events_of_their_own() {
    let key = "wait/unready/code/1764494400";
    let launch = launched("fix/store-drives", "2026-11-30T09:15:00Z");
    let first = asked(
        key,
        QUESTION,
        "2026-11-30T09:20:00Z",
        Some("not ready: install: exit 1"),
        &["retry", "hold", "drop"],
    );
    let held = Places::of([&launch, &first]).places();

    // A hold's end of a question that holds no hold is refused, naming
    // the question.
    let ended = hold_ended(QUESTION, "2026-11-30T10:24:00Z");
    let refused = Places::admit(std::slice::from_ref(&ended), &held).unwrap_err();
    assert!(refused.contains(QUESTION), "{refused}");

    // A hold and its end are taken; the question keeps the hold's words,
    // ended at its time.
    let hold = held_on(QUESTION, "on the person's desk", "2026-11-30T09:24:00Z");
    let both = [hold.clone(), ended.clone()];
    assert_eq!(Places::admit(&both, &held), Ok(both.to_vec()));
    let places = Places::of([&launch, &first, &hold, &ended]);
    let kept = the_place(&places).questions[0]
        .hold
        .clone()
        .expect("its hold");
    assert_eq!(
        (kept.words.as_str(), kept.ended.as_deref()),
        ("on the person's desk", Some("2026-11-30T10:24:00Z"))
    );

    // The end again, and the same hold again, are repeats: the hold stays
    // ended. A later hold stands, in its place.
    let done = places.places();
    assert_eq!(Places::admit(&[ended, hold], &done), Ok(vec![]));
    let later = held_on(QUESTION, "on the planner's desk", "2026-11-30T10:30:00Z");
    assert_eq!(
        Places::admit(std::slice::from_ref(&later), &done),
        Ok(vec![later.clone()])
    );
    let mut places = places;
    places.apply(&later);
    assert_eq!(
        the_place(&places).questions[0]
            .hold
            .as_ref()
            .map(|hold| (hold.words.as_str(), hold.ended.is_none())),
        Some(("on the planner's desk", true))
    );

    // A change of the words is taken and sets them; the same words again
    // are a repeat; a change of a question not asked is refused.
    let changed = words_changed(QUESTION, "not ready: build: exit 2");
    assert_eq!(
        Places::admit(std::slice::from_ref(&changed), &held),
        Ok(vec![changed.clone()])
    );
    let places = Places::of([&launch, &first, &changed]);
    assert_eq!(
        the_place(&places).questions[0].words.as_deref(),
        Some("not ready: build: exit 2")
    );
    assert_eq!(
        Places::admit(std::slice::from_ref(&changed), &places.places()),
        Ok(vec![])
    );
    let unasked = words_changed(OTHER_QUESTION, "lost");
    let refused = Places::admit(&[unasked], &held).unwrap_err();
    assert!(refused.contains(OTHER_QUESTION), "{refused}");
}

/// drive-store-schema's "A question's words past their limit": a place's
/// facts whose question's words are past the 8000 characters that its
/// schema allows make their `v1.QuestionAsked` whole, with those words, and
/// the event's check refuses it at `/words`, so the commit refuses it where
/// a read would have panicked here.
#[test]
fn a_places_facts_past_a_limit_make_their_event() {
    let facts = the_place(&Places::of([&launched(
        "fix/store-drives",
        "2026-11-30T09:15:00Z",
    )]));
    let words = "w".repeat(8001);
    let question = flume_events::QuestionFacts {
        key: "code#1".into(),
        id: QUESTION.into(),
        stage: Some("code".into()),
        words: Some(words.clone()),
        addressee: None,
        asked_at: "2026-11-30T09:20:00Z".into(),
        moves: vec![],
        hold: None,
        answer: None,
        set: None,
        asked_back: None,
    };
    let asked = facts.asked_event(&question);
    assert_eq!(asked.name(), "v1.QuestionAsked");
    assert_eq!(asked.args()["words"], json!(words));
    let refused = asked.check().expect_err("words past their limit");
    let flume_events::Refused::Failed { name, failures } = &refused else {
        panic!("{refused}");
    };
    assert_eq!(name, "v1.QuestionAsked");
    assert!(
        failures.iter().any(|failure| failure.at == "/words"),
        "{refused}"
    );
}

/// `v3.PlaceLaunched` of the place in the stream `stream` at `priority`.
fn launched_v3(stream: &str, priority: i64) -> Event {
    event(
        "v3.PlaceLaunched",
        json!({
            "name": "store-drives", "kind": "flume/fix@2",
            "repository": "madswan/atlas", "branch": "fix/store-drives", "base": "main",
            "launched_at": "2026-12-08T09:15:00Z", "stream": stream, "priority": priority
        }),
    )
}

/// `PlacePriorityChanged` of the place to `priority`, at `at`.
fn priority_changed(priority: i64, at: &str) -> Event {
    event(
        "v3.PlacePriorityChanged",
        json!({ "priority": priority, "changed_at": at }),
    )
}

/// `RoomWaitBegan` of the place's stage `stage`, at `at`.
fn wait_began(stage: &str, at: &str) -> Event {
    event(
        "v3.RoomWaitBegan",
        json!({ "stage": stage, "began_at": at }),
    )
}

/// `RoomWaitEnded` of the place's stage `stage`, at `at`.
fn wait_ended(stage: &str, at: &str) -> Event {
    event(
        "v3.RoomWaitEnded",
        json!({ "stage": stage, "ended_at": at }),
    )
}

/// Each wait of the place: its stage, its begin and its end.
fn waits(place: &PlaceFacts) -> Vec<(&str, &str, Option<&str>)> {
    place
        .waits
        .iter()
        .map(|wait| {
            (
                wait.stage.as_str(),
                wait.began_at.as_str(),
                wait.ended_at.as_deref(),
            )
        })
        .collect()
}

/// A place's stream, its priority and its waits fold from version 3's
/// events: the priority is the newest change's, each wait is its own, and
/// the place's end ends each wait still open at its time
/// (flumes-store-records-each-wait-for-room-and-each-priority).
#[test]
fn a_places_stream_priority_and_waits_fold() {
    let places = Places::of(&[
        launched_v3("work", 5),
        priority_changed(7, "2026-12-08T09:16:00Z"),
        wait_began("code", "2026-12-08T09:17:00Z"),
        wait_began("verify", "2026-12-08T09:18:00Z"),
        wait_ended("code", "2026-12-08T09:20:00Z"),
        wait_began("code", "2026-12-08T09:25:00Z"),
        ended("dropped", None, "2026-12-08T09:30:00Z"),
    ]);
    let place = the_place(&places);
    assert_eq!(place.launch.stream.as_deref(), Some("work"));
    assert_eq!(place.stream.as_deref(), Some("work"));
    assert_eq!(place.launch.priority, Some(5));
    assert_eq!(place.priority, Some(7));
    assert_eq!(
        waits(&place),
        [
            ("code", "2026-12-08T09:17:00Z", Some("2026-12-08T09:20:00Z")),
            ("code", "2026-12-08T09:25:00Z", Some("2026-12-08T09:30:00Z")),
            (
                "verify",
                "2026-12-08T09:18:00Z",
                Some("2026-12-08T09:30:00Z")
            ),
        ]
    );

    // A wait of an ended place opens none.
    let mut after = places.clone();
    after.apply(&wait_began("code", "2026-12-08T09:35:00Z"));
    assert_eq!(after, places);

    // A launch of version 1 holds no stream and no priority.
    let place = the_place(&Places::of([&launched(
        "fix/store-drives",
        "2026-11-30T09:15:00Z",
    )]));
    assert_eq!(place.launch.stream, None);
    assert_eq!(place.stream, None);
    assert_eq!(place.launch.priority, None);
    assert_eq!(place.priority, None);
    assert!(place.waits.is_empty());
}

/// Each event of version 3 that a place's facts make holds its name and
/// version, and folds back to the same fact; a launch with no stream and no
/// priority makes none (each-event-of-a-place-holds-its-own-facts).
#[test]
fn a_places_stream_priority_and_waits_make_their_events() {
    let place = the_place(&Places::of([&launched_v3("work", 5)]));

    let launched = place.launched_event().expect("a launch");
    assert_eq!(
        (launched.name(), launched.version()),
        ("v3.PlaceLaunched", 3)
    );
    assert_eq!(the_place(&Places::of([&launched])), place);

    let mut v1 = place.clone();
    v1.launch.stream = None;
    v1.stream = None;
    v1.launch.priority = None;
    v1.priority = None;
    assert_eq!(v1.launched_event(), None);

    let changed = place.priority_changed_event(7, "2026-12-08T09:16:00Z");
    assert_eq!(
        (changed.name(), changed.version()),
        ("v3.PlacePriorityChanged", 3)
    );
    let began = place.wait_began_event("code", "2026-12-08T09:17:00Z");
    assert_eq!((began.name(), began.version()), ("v3.RoomWaitBegan", 3));
    let ended = place.wait_ended_event("code", "2026-12-08T09:20:00Z");
    assert_eq!((ended.name(), ended.version()), ("v3.RoomWaitEnded", 3));
    for event in [&launched, &changed, &began, &ended] {
        assert_eq!(event.place(), Some(PLACE), "{}", event.name());
        assert_eq!(event.check(), Ok(()), "{}", event.name());
    }

    let mut places = Places::of([&launched, &changed]);
    assert_eq!(the_place(&places).priority, Some(7));
    places.apply(&began);
    assert_eq!(
        waits(&the_place(&places)),
        [("code", "2026-12-08T09:17:00Z", None)]
    );
    places.apply(&ended);
    assert_eq!(
        waits(&the_place(&places)),
        [("code", "2026-12-08T09:17:00Z", Some("2026-12-08T09:20:00Z"))]
    );
}

/// drive-stores' "Each committed twice": a launch of version 3 again, a
/// wait's begin of a stage whose wait stands open and an end of a stage
/// with none open, whatever their times, and a change to the priority the
/// place holds, are each dropped (every-act-of-flume-is-safe-to-repeat).
#[test]
fn a_repeated_wait_or_priority_is_dropped() {
    let launch = launched_v3("work", 5);
    let first = [
        launch.clone(),
        wait_began("code", "2026-12-08T09:17:00Z"),
        wait_began("code", "2026-12-08T09:18:00Z"),
        wait_ended("code", "2026-12-08T09:20:00Z"),
        wait_ended("code", "2026-12-08T09:21:00Z"),
        priority_changed(5, "2026-12-08T09:22:00Z"),
        priority_changed(7, "2026-12-08T09:23:00Z"),
        priority_changed(7, "2026-12-08T09:24:00Z"),
    ];
    let taken = Places::admit(&first, &[]).expect("the guard takes the batch");
    assert_eq!(
        taken,
        [
            first[0].clone(),
            first[1].clone(),
            first[3].clone(),
            first[6].clone()
        ]
    );
    let held = Places::of(&taken).places();
    let place = &held[0];
    assert_eq!(place.priority, Some(7));
    assert_eq!(
        waits(place),
        [("code", "2026-12-08T09:17:00Z", Some("2026-12-08T09:20:00Z"))]
    );

    // Each again, against what the store holds, at later times.
    let mut relaunched = launch.args();
    relaunched["launched_at"] = json!("2026-12-08T10:15:00Z");
    let again = [
        Event::read("v3.PlaceLaunched", relaunched).unwrap(),
        wait_ended("code", "2026-12-08T10:20:00Z"),
        priority_changed(7, "2026-12-08T10:23:00Z"),
    ];
    assert_eq!(Places::admit(&again, &held), Ok(vec![]));
    let open = Places::of(&[launch, wait_began("code", "2026-12-08T09:17:00Z")]).places();
    assert_eq!(
        Places::admit(&[wait_began("code", "2026-12-08T10:17:00Z")], &open),
        Ok(vec![])
    );
}

/// drive-stores' "A wait of no place and of an ended place": a wait's
/// begin of a place the store does not hold, or holds ended, a wait's end
/// and a change of priority of a place it does not hold, and a launch of a
/// held place in another stream or at another priority, each refuse the
/// whole batch, naming the place.
#[test]
fn a_wait_or_priority_out_of_turn_is_refused() {
    let launch = launched_v3("work", 5);
    let held = Places::of([&launch]).places();
    let refused = |events: &[Event], held: &[PlaceFacts]| {
        Places::admit(events, held).expect_err("the guard refuses the batch")
    };

    for unheld in [
        wait_began("code", "2026-12-08T09:17:00Z"),
        wait_ended("code", "2026-12-08T09:20:00Z"),
        priority_changed(7, "2026-12-08T09:23:00Z"),
    ] {
        let words = refused(std::slice::from_ref(&unheld), &[]);
        assert!(words.contains(PLACE), "{}: {words}", unheld.name());
    }

    // A batch of the place's end and a wait's begin after it.
    let words = refused(
        &[
            ended("dropped", None, "2026-12-08T09:30:00Z"),
            wait_began("code", "2026-12-08T09:31:00Z"),
        ],
        &held,
    );
    assert!(words.contains(PLACE) && words.contains("code"), "{words}");
    let ended_held = Places::of([&launch, &ended("dropped", None, "2026-12-08T09:30:00Z")]);
    let words = refused(
        &[wait_began("code", "2026-12-08T09:31:00Z")],
        &ended_held.places(),
    );
    assert!(words.contains(PLACE), "{words}");

    // A launch in another stream, or at another priority.
    for other in [launched_v3("default", 5), launched_v3("work", 6)] {
        let words = refused(std::slice::from_ref(&other), &held);
        assert!(words.contains(PLACE), "{words}");
    }
}

/// `v8.StageStarted` of the place's stage `stage`, its run `run` under the
/// id `run_id`, which runs `runs`.
fn started_v8(stage: &str, run: u32, run_id: &str, runs: &str) -> Event {
    event(
        "v8.StageStarted",
        json!({ "run_id": run_id, "stage": stage, "run": run,
                "started_at": "2026-12-24T09:20:00Z", "runs": runs }),
    )
}

/// drive-store-schema's "A launch and two starts made" and "A launch read
/// from version 1": a place's launch is `v3.PlaceLaunched` with its stream
/// and priority, a run's start is `v8.StageStarted`, which says what the
/// run runs, each passes its check, and a launch read from version 1 makes
/// none
/// (version-three-of-flumes-store-holds-each-places-stream-priority-and-waits).
#[test]
fn a_launch_and_a_runs_start_are_made_in_their_newest_versions() {
    let mut places = Places::of([
        &launched_v3("work", 5),
        &started_v8("move", 1, RUN, "command"),
        &started_v8("code", 1, SECOND, "agent"),
    ]);
    let place = the_place(&places);
    let launch = place.launched_event().expect("a launch");
    assert_eq!(launch, launched_v3("work", 5));
    assert_eq!(launch.args()["stream"], json!("work"));
    assert_eq!(launch.args()["priority"], json!(5));

    for (stage, runs, word) in [
        ("code", Runs::Agent, "agent"),
        ("move", Runs::Command, "command"),
    ] {
        let run = place.run(stage, 1).expect("the run");
        let start = place.started_event(stage, run, runs);
        assert_eq!(start.name(), "v8.StageStarted");
        assert_eq!(start.args()["runs"], json!(word));
        assert_eq!(start.check(), Ok(()));
        assert_eq!(start.place(), Some(PLACE));
        // It folds back to the run it was made of.
        places.apply(&start);
        assert_eq!(the_place(&places), place);
    }
    assert_eq!(launch.check(), Ok(()));

    let old = the_place(&Places::of([&launched(
        "fix/store-drives",
        "2026-11-30T09:15:00Z",
    )]));
    assert_eq!(old.launched_event(), None);
}

/// drive-store-schema's "A stage's runs across the two versions": a run of
/// `v1.StageStarted` and the next of `v8.StageStarted` are one stage's
/// runs, a start again in either version is a repeat, and a run out of
/// turn is refused naming the place, the stage and the run.
#[test]
fn a_stages_runs_fold_across_versions_one_and_eight() {
    let places = Places::of([
        &launched("fix/store-drives", "2026-11-30T09:15:00Z"),
        &started("code", 1, RUN),
        &run_ended(RUN, 1, "delivered"),
        &started_v8("code", 2, SECOND, "agent"),
    ]);
    assert_eq!(
        runs(&the_place(&places)),
        [(
            "code".to_string(),
            vec![(1, vec!["delivered".to_string()]), (2, vec![])]
        )]
    );
    let held = places.places();
    let other = "019ad4b0-ffff-7c3d-9e4f-5a6b7c8d9e0f";
    for again in [
        started_v8("code", 2, other, "agent"),
        started_v8("code", 1, other, "agent"),
        started("code", 2, other),
    ] {
        assert_eq!(Places::admit(&[again], &held), Ok(vec![]));
    }
    let refused = Places::admit(&[started_v8("code", 4, other, "agent")], &held)
        .expect_err("a run out of turn");
    assert!(
        refused.contains(PLACE) && refused.contains("code") && refused.contains("run 4"),
        "{refused}"
    );
}

/// drive-store-schema's "A signed move beside its move": a member's signed
/// claim of a move names its place, the guard passes it, and it changes no
/// place, since flume does the move from its `v1.MoveMade`.
#[test]
fn a_signed_move_changes_no_place() {
    let signed = examples(9, "MoveSigned").remove(0);
    let args = signed.args();
    let id = args["place"].as_str().expect("its place");
    let named = |name: &str, mut fields: Value| {
        fields["place"] = json!(id);
        event(name, fields)
    };
    let mut launch = launched_v3("work", 5).args();
    launch["place"] = json!(id);
    let mut places = Places::of([
        &Event::read("v3.PlaceLaunched", launch).unwrap(),
        &named(
            "v1.QuestionAsked",
            json!({ "id": args["question"], "question": "stage/code/1/ended-short",
                    "stage": "code", "words": "Which base?", "addressee": null,
                    "asked_at": "2026-11-30T09:20:00Z", "moves": ["answer"] }),
        ),
        &named(
            "v1.MoveMade",
            json!({ "id": args["move"], "question": args["question"], "move": "answer",
                    "words": "main", "by": args["by"], "made_at": "2026-11-30T09:30:00Z" }),
        ),
    ]);
    let before = places.clone();
    assert_eq!(before.places()[0].moves.len(), 1);
    assert_eq!(signed.place(), Some(id));
    assert_eq!(
        Places::admit(std::slice::from_ref(&signed), &before.places()),
        Ok(vec![signed.clone()])
    );
    places.apply(&signed);
    assert_eq!(places, before);
}

/// drive-store-schema's "A launch with an id and no lease": the number alone
/// says whether a lease gave the place.
#[test]
fn a_launch_with_an_id_and_no_lease_has_no_lease() {
    let mut launched = examples(10, "PlaceLaunched").remove(0).args();
    launched["launch_id"] = json!("lch-1");
    for (number, lease) in [(None, None), (Some(3), Some(("lch-1", 3)))] {
        launched["lease_number"] = json!(number);
        let places = Places::of([&Event::read("v10.PlaceLaunched", launched.clone()).unwrap()]);
        let place = &places.places()[0];
        assert_eq!(place.launch.launch_id.as_deref(), Some("lch-1"));
        let read = place.lease.as_ref();
        assert_eq!(read.map(|read| (read.launch.as_str(), read.number)), lease);
    }
}

/// drive-store-schema's "A member's events beside a place": the guard passes
/// each event of version 10 that names a launch or a message and no place, and
/// none changes a place.
#[test]
fn a_members_events_of_version_10_change_no_place() {
    let mut places = Places::of([
        &launched("fix/store-drives", "2026-11-30T09:15:00Z"),
        &asked(
            "stage/code/1/ended-short",
            QUESTION,
            "2026-11-30T09:20:00Z",
            Some("Which base?"),
            &["answer"],
        ),
    ]);
    let before = places.clone();
    for name in [
        "ElaborationCloseRequested",
        "MemberMessageAnswered",
        "MemberMessageSent",
    ] {
        let given = examples(10, name);
        assert!(!given.is_empty(), "no example of {name}");
        for event in &given {
            assert_eq!(event.place(), None, "{name}");
            assert_eq!(
                Places::admit(std::slice::from_ref(event), &before.places()),
                Ok(vec![event.clone()]),
                "{name}"
            );
            places.apply(event);
            assert_eq!(places, before, "{name}");
        }
    }
}

/// `event` of version 10, made of `PLACE`'s launch `lch-1` with `fields`.
fn of_ten(name: &str, fields: Value) -> Event {
    let mut args = examples(10, name).remove(0).args();
    args["place_id"] = json!(PLACE);
    for (field, value) in fields.as_object().expect("an object") {
        args[field] = value.clone();
    }
    Event::read(&format!("v10.{name}"), args).unwrap_or_else(|why| panic!("{why}"))
}

/// The elaboration of these tests, which their scenarios call `elb-1`.
const ELABORATION: &str = "5e0c3b1f9a2d47c8b6e1d0a4f7c92b35";

/// drive-store-schema's "Written and folded".
#[test]
fn a_places_elaboration_folds() {
    for elaboration in [Some(ELABORATION), None] {
        let launched = of_ten("PlaceLaunched", json!({ "elaboration": elaboration }));
        let place = the_place(&Places::of([&launched]));
        assert_eq!(place.launch.elaboration.as_deref(), elaboration);
        assert_eq!(place.launch, launched.launch().expect("its launch"));
    }
}

/// drive-store-schema's "Version 10 holds a request to close": the first
/// request and the first close count, and a finish that is no close closes
/// nothing.
#[test]
fn a_request_to_close_folds() {
    use flume_events::{close_requests_of, CloseFacts};
    let request = |by: Option<&str>, entry: i64| {
        Event::read(
            "v10.ElaborationCloseRequested",
            json!({ "launch_id": "lch-1", "runs_later_stages": false, "boom_entry": entry,
                    "requested_by": by, "at": "2026-12-28T12:00:01Z" }),
        )
        .unwrap_or_else(|why| panic!("{why}"))
    };
    let requests = close_requests_of(&[request(Some("mbr-ada"), 10612), request(None, 10700)]);
    let close = CloseFacts {
        runs_later_stages: false,
        boom_entry: 10612,
    };
    assert_eq!(requests.len(), 1);
    assert_eq!(
        (requests[0].launch.as_str(), requests[0].close),
        ("lch-1", close)
    );
    assert_eq!(requests[0].by.as_deref(), Some("mbr-ada"));

    let finish = |close: Value| {
        of_ten(
            "FinishRequested",
            json!({ "requested_by": "mbr-ada", "close": close }),
        )
    };
    let launched = of_ten("PlaceLaunched", json!({ "elaboration": ELABORATION }));
    let mut places = Places::of([&launched, &finish(Value::Null)]);
    assert_eq!(the_place(&places).closed, None);
    places.apply(&finish(
        json!({ "runs_later_stages": false, "boom_entry": 10612 }),
    ));
    places.apply(&finish(
        json!({ "runs_later_stages": true, "boom_entry": 10700 }),
    ));
    let closed = the_place(&places).closed.expect("it is closed");
    assert_eq!(
        (closed.close, closed.by.as_deref()),
        (close, Some("mbr-ada"))
    );
}

/// drive-store-schema's "QuestionAskedBack ends a question with no answer".
#[test]
fn a_question_asked_back_ends_with_no_answer() {
    let key = "stage/code/1/ended-short";
    let at = "2026-11-30T09:20:00Z";
    let mut places = Places::of([
        &launched("fix/store-drives", "2026-11-30T09:15:00Z"),
        &asked(key, QUESTION, at, Some("Which base?"), &["answer"]),
    ]);
    assert!(the_place(&places).questions[0].open());
    let picked = json!({ "who": { "options": ["second"] } });
    let back = |words: &str| {
        let words = json!({ "text": words, "full_text_file": null });
        of_ten(
            "QuestionAskedBack",
            json!({ "question_id": QUESTION, "words": words, "picked": picked, "asked_by": "ada" }),
        )
    };
    places.apply(&back("Does a second person cost us a day?"));
    places.apply(&back("A second time?"));
    let question = the_place(&places).questions.remove(0);
    assert!(!question.open());
    assert_eq!(question.answer, None);
    let asked = question.asked_back.expect("it was asked back");
    assert_eq!(asked.words, "Does a second person cost us a day?");
    assert_eq!(json!(asked.picked), picked);
    assert_eq!(asked.by.as_deref(), Some("ada"));
}

/// drive-store-schema's "A move of version 10".
#[test]
fn a_move_of_version_10_folds_beside_version_1s() {
    let picked = json!({ "who": { "options": ["second"] } });
    let said = json!([{ "signal": "palette/dlv-1#1", "words": "The shop closes at noon." }]);
    let ask = of_ten(
        "MoveMade",
        json!({ "move_id": MOVE, "question_id": QUESTION, "move": "ask",
                "words": "What is a refund here?", "answers": null, "picked": picked,
                "said": said, "by": "member-7f3a" }),
    );
    let places = Places::of([
        &launched("fix/store-drives", "2026-11-30T09:15:00Z"),
        &ask,
        &ask,
        &made(EARLIER_MOVE, OTHER_QUESTION, "retry", None),
        &move_answered(MOVE, true, None),
        &move_answered(EARLIER_MOVE, false, Some("it takes none")),
    ]);
    let place = the_place(&places);
    let moves: Vec<_> = place
        .moves
        .iter()
        .map(|of| (of.id.as_str(), of.r#move.as_str()))
        .collect();
    assert_eq!(moves, [(EARLIER_MOVE, "retry"), (MOVE, "ask")]);
    let done: Vec<_> = place
        .moves
        .iter()
        .flat_map(|of| &of.answer)
        .map(|of| of.done)
        .collect();
    assert_eq!(done, [false, true]);
    assert_eq!(
        (&place.moves[0].picked, place.moves[0].said.len()),
        (&None, 0)
    );
    assert_eq!(json!(place.moves[1].picked), picked);
    assert_eq!(json!(place.moves[1].said), said);
    // The facts write the event back.
    assert_eq!(place.made_event(&place.moves[1]).args()["said"], said);
}

/// drive-store-schema's "A message and its answers".
#[test]
fn a_members_message_keeps_its_first_answer() {
    let mut events = examples(10, "MemberMessageSent");
    let sent: Vec<Value> = events.iter().map(Event::args).collect();
    let answers = |done: bool| {
        Event::read(
            "v10.MemberMessageAnswered",
            json!({ "message_id": sent[0]["message_id"], "done": done, "words": null,
                    "host": null, "at": "2026-12-29T14:00:02Z" }),
        )
        .unwrap_or_else(|why| panic!("{why}"))
    };
    events.extend([answers(true), answers(false)]);
    let held = flume_events::member_messages_of(&events);
    assert_eq!(held.len(), 2);
    assert_eq!(held[0].answer.as_ref().map(|of| of.done), Some(true));
    assert_eq!(held[1].answer, None);
    assert_eq!(
        (json!(held[0].said), json!(held[0].words)),
        (sent[0]["said"].clone(), sent[0]["words"].clone())
    );
    let signed = held[0].signed.as_ref().expect("its signature");
    assert_eq!(json!(signed.payload), sent[0]["envelope"]["payload"]);
    assert_eq!(signed.payload_type, "application/vnd.in-toto+json");
}

/// A lease that the place's own host takes again in the place's id is the
/// place's, and an older one is not.
#[test]
fn a_place_goes_on_under_the_newer_lease_that_it_took() {
    let launched = of_ten(
        "PlaceLaunched",
        json!({ "elaboration": ELABORATION, "launch_id": "lch-1", "lease_number": 1 }),
    );
    let taken = |launch: &str, number: i64| {
        flume_events::lease_taken_event(launch, number, PLACE, None, "2026-12-29T14:00:02Z")
    };
    let places = Places::of([
        &launched,
        &taken("lch-1", 2),
        &taken("lch-1", 1),
        &taken("lch-2", 3),
    ]);
    assert_eq!(the_place(&places).lease.map(|of| of.number), Some(2));
}

const CONTROL: &str = "ctl-0001";
const SECOND_CONTROL: &str = "ctl-0002";

/// `LiveControlAsked` of the control `id` with the act `control`, at `at`.
fn control_asked(id: &str, control: Value, at: &str) -> Event {
    Event::read(
        "v1.LiveControlAsked",
        json!({ "id": id, "control": control, "at": at }),
    )
    .unwrap_or_else(|why| panic!("{why}"))
}

/// `LiveControlAnswered` of the control `id`, done or not, by `host`, at
/// `at`.
fn control_answered(id: &str, done: bool, host: Option<&str>, at: &str) -> Event {
    let words = (!done).then_some("not done");
    Event::read(
        "v1.LiveControlAnswered",
        json!({ "id": id, "done": done, "words": words, "host": host, "at": at }),
    )
    .unwrap_or_else(|why| panic!("{why}"))
}

/// Each answer of a control: whether it was done and its host.
fn answers_of(control: &flume_events::ControlFacts) -> Vec<(bool, Option<&str>)> {
    control
        .answers
        .iter()
        .map(|answer| (answer.done, answer.host.as_deref()))
        .collect()
}

/// The controls fold each ask in the order of the asks, whatever their ids,
/// with each host's first answer: a host's second answer changes nothing,
/// and an answer of a control not asked changes nothing
/// (flume-host-does-each-live-control-and-each-host-answers-it).
#[test]
fn the_controls_fold_each_ask_with_each_hosts_answer() {
    use flume_events::{ControlActFacts, Controls};
    let pause = control_asked(
        SECOND_CONTROL,
        json!({ "act": "pause", "stream": "work" }),
        "2026-12-11T09:00:00Z",
    );
    let priority = control_asked(
        CONTROL,
        json!({ "act": "reprioritise", "place": PLACE, "priority": 5 }),
        "2026-12-11T08:00:00Z",
    );
    let asks = [pause.clone(), priority.clone()];
    let answers = [
        control_answered(SECOND_CONTROL, true, Some("hst-a"), "2026-12-11T09:01:00Z"),
        control_answered(SECOND_CONTROL, false, None, "2026-12-11T09:02:00Z"),
        control_answered(SECOND_CONTROL, false, Some("hst-a"), "2026-12-11T09:03:00Z"),
        control_answered("ctl-none", true, None, "2026-12-11T09:04:00Z"),
    ];
    let controls = Controls::of(&asks, &answers).controls();
    let ids: Vec<&str> = controls.iter().map(|control| control.id.as_str()).collect();
    assert_eq!(ids, [SECOND_CONTROL, CONTROL]);
    assert_eq!(
        controls[0].act,
        ControlActFacts::Pause {
            stream: "work".into()
        }
    );
    assert_eq!(controls[0].at, "2026-12-11T09:00:00Z");
    assert_eq!(
        answers_of(&controls[0]),
        [(true, Some("hst-a")), (false, None)]
    );
    assert_eq!(controls[0].answers[1].words.as_deref(), Some("not done"));
    assert_eq!(
        controls[1].act,
        ControlActFacts::Reprioritise {
            place: PLACE.into(),
            priority: 5
        }
    );
    assert!(controls[1].answers.is_empty());

    // An ask again changes nothing, and one log gives the asks and the
    // answers alike.
    let log = [pause.clone(), answers[0].clone(), priority, pause];
    let again = Controls::of(&log, &log).controls();
    assert_eq!(again.len(), 2);
    assert_eq!(answers_of(&again[0]), [(true, Some("hst-a"))]);

    // Each control makes its own events back.
    for control in &controls {
        let mut back = Controls::default();
        back.apply(&control.asked_event());
        for answer in &control.answers {
            back.apply(&control.answered_event(answer));
        }
        assert_eq!(back.controls(), std::slice::from_ref(control));
    }
}

/// A move's done answer alone changes a place, of the live controls: a
/// pause, a reprioritise and a move answered not done fold to the place its
/// launch alone makes, since the fold takes a priority from
/// `PlacePriorityChanged` alone; a second move's first answer, done, gives
/// the place the move's stream, its launch keeping its own; and a later
/// answer of that move, and a done move of a place the fold does not hold,
/// change nothing
/// (a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents,
/// flume-host-does-each-live-control-once-and-its-record-decides-the-answer).
#[test]
fn a_done_move_alone_gives_its_place_a_stream() {
    let launch = launched_v3("work", 0);
    let alone = Places::of([&launch]).places();
    let mut events = vec![launch];
    for (id, act, done) in [
        (
            SECOND_CONTROL,
            json!({ "act": "pause", "stream": "work" }),
            true,
        ),
        (
            "ctl-0003",
            json!({ "act": "reprioritise", "place": PLACE, "priority": 5 }),
            true,
        ),
        (
            CONTROL,
            json!({ "act": "move", "place": PLACE, "stream": "personal" }),
            false,
        ),
    ] {
        events.push(control_asked(id, act, "2026-12-11T09:00:00Z"));
        events.push(control_answered(
            id,
            done,
            Some("hst-a"),
            "2026-12-11T09:01:00Z",
        ));
    }
    // A move answered not done, and then done by another host, changes
    // nothing: its first answer decides.
    events.push(control_answered(
        CONTROL,
        true,
        Some("hst-b"),
        "2026-12-11T09:02:00Z",
    ));
    assert_eq!(Places::of(&events).places(), alone);
    assert_eq!(
        the_place(&Places::of(&events)).stream.as_deref(),
        Some("work")
    );

    // A second move, answered done, gives the place its stream.
    events.push(control_asked(
        "ctl-0004",
        json!({ "act": "move", "place": PLACE, "stream": "personal" }),
        "2026-12-11T09:10:00Z",
    ));
    events.push(control_answered(
        "ctl-0004",
        true,
        Some("hst-a"),
        "2026-12-11T09:11:00Z",
    ));
    let moved = Places::of(&events);
    let place = the_place(&moved);
    assert_eq!(place.stream.as_deref(), Some("personal"));
    assert_eq!(place.launch.stream.as_deref(), Some("work"));
    let mut unmoved = place.clone();
    unmoved.stream = Some("work".into());
    assert_eq!([unmoved], alone.as_slice());

    // A later answer of that move changes nothing, nor does a done move of
    // a place the fold does not hold.
    let mut after = moved.clone();
    after.apply(&control_answered(
        "ctl-0004",
        false,
        None,
        "2026-12-11T09:12:00Z",
    ));
    assert_eq!(after.places(), moved.places());
    for event in [
        control_asked(
            "ctl-0005",
            json!({ "act": "move", "place": "4bf92f3577b34da6a3ce929d0e0e4736", "stream": "work" }),
            "2026-12-11T09:20:00Z",
        ),
        control_answered("ctl-0005", true, Some("hst-a"), "2026-12-11T09:21:00Z"),
    ] {
        after.apply(&event);
    }
    assert_eq!(after.places(), moved.places());
}

/// The guard drops an answer of a stream's control by a host that answered
/// it, and an answer of a place's control that any host answered; it takes
/// a batch's own ask with its answer
/// (every-act-of-flume-is-safe-to-repeat,
/// flume-host-does-each-live-control-and-each-host-answers-it).
#[test]
fn a_repeated_answer_of_a_control_is_dropped() {
    use flume_events::Controls;
    let pause = control_asked(
        CONTROL,
        json!({ "act": "pause", "stream": "work" }),
        "2026-12-11T09:00:00Z",
    );
    let done_a = control_answered(CONTROL, true, Some("hst-a"), "2026-12-11T09:01:00Z");
    let held = Controls::of([&pause], [&done_a]).controls();

    // The same host again, with another outcome, is a repeat; another host,
    // and none, each answer once.
    let again = [
        control_answered(CONTROL, false, Some("hst-a"), "2026-12-11T09:02:00Z"),
        control_answered(CONTROL, true, Some("hst-b"), "2026-12-11T09:03:00Z"),
        control_answered(CONTROL, true, None, "2026-12-11T09:04:00Z"),
        control_answered(CONTROL, false, Some("hst-b"), "2026-12-11T09:05:00Z"),
    ];
    assert_eq!(
        Controls::admit(&again, &held).map(|taken| taken.len()),
        Ok(2)
    );
    let taken = Controls::admit(&again, &held).expect("taken");
    assert_eq!(taken[0].name(), "v1.LiveControlAnswered");
    let folded = Controls::of([&pause], [&done_a].into_iter().chain(&taken)).controls();
    assert_eq!(
        answers_of(&folded[0]),
        [(true, Some("hst-a")), (true, Some("hst-b")), (true, None)]
    );

    // A place's control takes one answer, whatever host gives it, and a
    // batch's own ask takes its answer.
    let priority = control_asked(
        SECOND_CONTROL,
        json!({ "act": "reprioritise", "place": PLACE, "priority": 5 }),
        "2026-12-11T09:10:00Z",
    );
    let first = control_answered(SECOND_CONTROL, true, Some("hst-a"), "2026-12-11T09:11:00Z");
    let batch = [
        priority.clone(),
        first.clone(),
        control_answered(SECOND_CONTROL, true, Some("hst-b"), "2026-12-11T09:12:00Z"),
        control_answered(SECOND_CONTROL, false, None, "2026-12-11T09:13:00Z"),
    ];
    let taken = Controls::admit(&batch, &held).expect("taken");
    let names: Vec<&str> = taken.iter().map(Event::name).collect();
    assert_eq!(names, ["v1.LiveControlAsked", "v1.LiveControlAnswered"]);
    let folded = Controls::of(&taken, &taken).controls();
    assert_eq!(answers_of(&folded[0]), [(true, Some("hst-a"))]);
}

/// The guard refuses an answer of a control that the store does not hold,
/// naming the control, and takes nothing of its batch.
#[test]
fn an_answer_of_no_control_is_refused() {
    use flume_events::Controls;
    let pause = control_asked(
        CONTROL,
        json!({ "act": "pause", "stream": "work" }),
        "2026-12-11T09:00:00Z",
    );
    let held = Controls::of([&pause], []).controls();
    let refused = Controls::admit(
        &[
            control_answered(CONTROL, true, None, "2026-12-11T09:01:00Z"),
            control_answered(SECOND_CONTROL, true, None, "2026-12-11T09:02:00Z"),
        ],
        &held,
    )
    .expect_err("the guard refuses the batch");
    assert!(refused.contains(SECOND_CONTROL), "{refused}");
    // Nor is it taken where the store holds no control at all.
    let refused = Controls::admit(
        &[control_answered(
            CONTROL,
            true,
            None,
            "2026-12-11T09:01:00Z",
        )],
        &[],
    )
    .unwrap_err();
    assert!(refused.contains(CONTROL), "{refused}");
}

/// A launch's id reads from a launch of version 10 and, under a lease, from
/// one of version 3, and an end of version 10 gives the id, its reason and
/// the head of its branch.
#[test]
fn a_launchs_id_and_an_ends_reason_and_head_fold() {
    let mut folded = 0;
    for launched in examples(10, "PlaceLaunched") {
        let fields = launched.args();
        let place = fields["place_id"].as_str().expect("the place").to_string();
        for ended in examples(10, "PlaceEnded") {
            let mut end = ended.args();
            end["place_id"] = json!(place);
            let ended = Event::read("v10.PlaceEnded", end.clone()).expect("an end");
            let places = Places::of([&launched, &ended]);
            let facts = places.get(&place).expect("the place").clone();
            let read = facts.ended.expect("the place's end");
            assert_eq!(json!(facts.launch.launch_id), fields["launch_id"]);
            assert_eq!(json!(read.launch_id), end["launch_id"]);
            assert_eq!(json!(read.head), end["branch_head"]);
            let words = end["reason"].get("text").cloned().unwrap_or(Value::Null);
            assert_eq!(json!(read.reason), words);
            folded += 1;
        }
    }
    assert!(folded > 0, "no example of a launch and an end");
    for launched in examples(3, "PlaceLaunched") {
        let fields = launched.args();
        let place = fields["place"].as_str().expect("the place");
        let places = Places::of([&launched]);
        let lease = fields["lease"].get("launch").cloned();
        assert_eq!(
            json!(places.get(place).expect("the place").launch.launch_id),
            lease.unwrap_or(Value::Null)
        );
    }
}

/// `v10.QuestionAsked` of the place's stop-short, asked as `set` where it is
/// given.
fn asked_v10(set: Option<Value>) -> Event {
    let mut fields = json!({
        "place_id": PLACE, "question_id": QUESTION,
        "question_key": "stage/code/1/ended-short", "stage": "code", "region_state": null,
        "question_text": { "text": "Who may give a refund?", "full_text_file": null },
        "addressee": null, "allowed_moves": ["answer", "drop"],
        "cause": SECOND, "at": "2026-12-28T09:30:00Z"
    });
    if let Some(set) = set {
        fields["question_set"] = set;
    }
    event("v10.QuestionAsked", fields)
}

/// `v10.QuestionAnswered` of that question, with `answers` where given.
fn answered_v10(answers: Option<Value>) -> Event {
    let mut fields = json!({
        "place_id": PLACE, "question_id": QUESTION,
        "answer_text": { "text": "Who may give a refund? A second person.", "full_text_file": null },
        "prerequisites": [], "answered_by": "member-7f3a",
        "cause": SECOND, "at": "2026-12-28T09:31:00Z"
    });
    if let Some(answers) = answers {
        fields["answers"] = answers;
    }
    event("v10.QuestionAnswered", fields)
}

fn refund_set() -> Value {
    json!({ "questions": [{
        "id": "who", "text": "Who may give a refund?", "answer": "one",
        "options": [
            { "id": "second", "label": "A second person", "detail": "Anyone else on support." },
            { "id": "lead", "label": "The lead", "detail": "The lead of support." }
        ]
    }] })
}

/// A question asked as a set keeps the set, a member's move its answers, and
/// the question's answer its own, each as it was given
/// (a-question-has-one-form-in-each-store-and-on-each-page).
#[test]
fn a_set_and_its_answers_fold() {
    let picked = json!({ "who": { "options": ["second"], "words": "Not alone." } });
    let made = event(
        "v1.MoveMade",
        json!({ "id": MOVE, "question": QUESTION, "move": "answer", "words": null,
                "answers": picked, "by": "member-7f3a", "made_at": "2026-12-28T09:30:30Z" }),
    );
    let launch = launched("fix/store-drives", "2026-12-28T09:15:00Z");
    let asked = asked_v10(Some(refund_set()));
    let answered = answered_v10(Some(picked.clone()));
    let place = the_place(&Places::of([&launch, &asked, &made, &answered]));
    let question = &place.questions[0];
    assert_eq!(json!(question.set), refund_set());
    assert_eq!(question.words.as_deref(), Some("Who may give a refund?"));
    let answer = question.answer.as_ref().expect("the answer");
    assert_eq!(json!(answer.answers), picked);
    let folded = place.move_of(MOVE).expect("the move");
    assert_eq!(
        (json!(folded.answers), folded.words.as_ref()),
        (picked, None)
    );
    assert_eq!(place.made_event(folded).args(), made.args());
}

/// The events of an older flume, which knows no set, fold as they did.
#[test]
fn a_question_of_an_older_flume_has_no_set() {
    let launch = launched("fix/store-drives", "2026-12-28T09:15:00Z");
    let made = made(MOVE, QUESTION, "answer", Some("A second person."));
    let events = [launch, asked_v10(None), made, answered_v10(None)];
    let place = the_place(&Places::of(&events));
    let question = &place.questions[0];
    assert_eq!(question.set, None);
    assert_eq!(
        question.answer.as_ref().and_then(|of| of.answers.clone()),
        None
    );
    let folded = place.move_of(MOVE).expect("the move");
    assert_eq!(folded.answers, None);
    // Nor does what flume gives of them name the fields.
    for facts in [json!(question), json!(question.answer), json!(folded)] {
        assert!(
            facts.get("set").is_none() && facts.get("answers").is_none(),
            "{facts}"
        );
    }
}

/// A field that this flume's set lacks is read past, in a part, an option and
/// an answer too (a-reader-ignores-properties-its-pinned-set-lacks).
#[test]
fn a_set_with_a_field_that_this_flume_lacks_is_read_without_it() {
    let mut set = refund_set();
    set["mood"] = json!("calm");
    set["questions"][0]["colour"] = json!("blue");
    set["questions"][0]["options"][0]["weight"] = json!(3);
    // Nor does a word of an open list that this flume does not know refuse it.
    set["questions"][0]["answer"] = json!("ranked");
    let picked = json!({ "who": { "options": ["second"], "sure": true } });
    let launch = launched("fix/store-drives", "2026-12-28T09:15:00Z");
    let events = [launch, asked_v10(Some(set)), answered_v10(Some(picked))];
    let place = the_place(&Places::of(&events));
    let question = &place.questions[0];
    let mut read = refund_set();
    read["questions"][0]["answer"] = json!("ranked");
    assert_eq!(json!(question.set), read);
    let answer = question.answer.as_ref().expect("the answer");
    assert_eq!(
        json!(answer.answers),
        json!({ "who": { "options": ["second"] } })
    );
}

/// An answer that a person typed in the agent's terminal gives where and
/// from which prompts, and one of an older flume, or from elsewhere, none
/// (words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them).
#[test]
fn a_typed_answer_is_read_and_one_without_it_too() {
    let words = |text: &str| json!({ "text": text, "full_text_file": null });
    let received = |typed: Option<Value>| {
        let mut fields = json!({
            "place_id": PLACE, "question_id": QUESTION, "run_id": SECOND,
            "delivery_method": "message", "end_key": "stage/code/1/ended-short",
            "answer_text": words("A second person.\n\nOn a weekend, the lead."),
            "prerequisites": [], "answered_by": null,
            "sent_at": "2026-12-28T09:29:40Z", "deliverable_baseline": null,
            "cause": SECOND, "at": "2026-12-28T09:31:00Z"
        });
        if let Some(typed) = typed {
            fields["typed"] = typed;
        }
        match event("v10.AnswerReceived", fields) {
            Event::AnswerReceived(of) => of,
            other => panic!("{other:?}"),
        }
    };
    let typed = json!({
        "host": "build-host",
        "prompts": [
            { "text": words("A second person."), "typed_at": "2026-12-28T09:27:10Z" },
            { "text": words("On a weekend, the lead."), "typed_at": "2026-12-28T09:29:40Z" },
        ],
    });
    assert_eq!(json!(received(Some(typed.clone())))["typed"], typed);
    let bare = received(None);
    assert!(bare.typed.is_none());
    assert!(json!(bare).get("typed").is_none());
}

/// The start of an agent says whether its session has an inbox, and one of an
/// older flume, or of a command's run, says nothing of it
/// (a-released-schema-version-only-grows).
#[test]
fn an_agents_start_says_whether_its_session_has_an_inbox() {
    for inbox in [Some(true), Some(false), None] {
        let mut fields = json!({
            "place_id": PLACE, "run_id": SECOND, "resume_number": 0,
            "cause": SECOND, "at": "2026-12-28T09:31:00Z"
        });
        if let Some(inbox) = inbox {
            fields["inbox"] = json!(inbox);
        }
        match event("v10.AgentStarted", fields) {
            Event::AgentStarted(of) => {
                assert_eq!(of.inbox, inbox);
                assert_eq!(json!(of).get("inbox"), inbox.map(Value::from).as_ref());
            }
            other => panic!("{other:?}"),
        }
    }
}

/// command-line's "flume store gives each place's amendments": the store's
/// places hold each amendment whole and in the store's order, the first
/// record of an id alone, and the same after the place ended.
#[test]
fn the_fold_keeps_each_amendment_whole_in_order() {
    let mut kept = examples(10, "AmendmentKept");
    let mut again = kept[0].clone();
    if let Event::AmendmentKept(of) = &mut again {
        of.amendment.words = "Other words under an id that stands.".into();
    }
    kept.push(again);
    let mut events = vec![launched("fix/store-drives", "2026-11-30T09:15:00Z")];
    events.extend(kept.iter().cloned());
    events.extend(examples(10, "AmendmentReceived"));
    let mut places = Places::of(&events);
    let expected: Vec<Value> = kept[..kept.len() - 1]
        .iter()
        .filter(|event| event.place() == Some(PLACE))
        .map(|event| event.args()["amendment"].clone())
        .collect();
    assert!(!expected.is_empty(), "no example amends the place");
    assert_eq!(
        serde_json::to_value(&the_place(&places).amendments).unwrap(),
        json!(expected)
    );
    places.apply(&event(
        "v1.PlaceEnded",
        json!({ "outcome": "dropped", "commit": null, "ended_at": "2026-11-30T10:00:00Z" }),
    ));
    let place = the_place(&places);
    assert!(place.ended.is_some());
    assert_eq!(
        serde_json::to_value(&place.amendments).unwrap(),
        json!(expected)
    );
}
