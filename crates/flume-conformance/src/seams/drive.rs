//! The drive store seam's scenarios
//! (each-tool-keeps-its-own-store-for-each-drive): what a commit gives
//! back through `places` and `place`, a commit refused whole, an event its
//! schema refuses, a launch, an end, a run and a run's end committed twice,
//! an end that contradicts the store's, a run and an end out of turn, a
//! move and its answer read back, a move answered twice and an answer of
//! no move, a question asked under two ids, a question and a move under
//! another place's ids, the places read back
//! after the store is opened again, a store with no backend that syncs
//! with nothing, before a commit and after it, the versions a store speaks,
//! a wait for room's begin and end and a change of priority committed
//! twice, out of turn, and ended with their place, a live control and its
//! answers read back, answered twice and answered of no control, each
//! launch's offers, takes and declines in the store's settled order, the
//! launch and end events after a number, and the requests to merge a base
//! place with their statuses, read back, repeated and of no request. A place's facts in the store
//! are its held state's, so each scenario cites the clauses of a place's
//! held state.

use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_seams::*;
use std::sync::Arc;

pub trait DriveStoreHarness {
    /// The store as it stands open now.
    fn seam(&self) -> Arc<dyn DriveStore>;

    /// Makes the store refuse every commit, or take them again where
    /// `refuse` is false; whether the harness can make it refuse.
    fn refuse_commits(&self, refuse: bool) -> bool;

    /// Closes the store and opens it again over what it holds.
    fn open_again(&self);

    /// A fresh store of the harness's own, empty, as each case of weir's
    /// pack runs over one.
    fn fresh(&self) -> Arc<dyn DriveStore>;
}

const PLACE: &str = "0af7651916cd43dd8448eb211c80319c";
const OTHER: &str = "4bf92f3577b34da6a3ce929d0e0e4736";
/// The id of the run the scenarios start, as [`run`] gives it.
pub const RUN: &str = "019ad4a2-7c3e-7b10-8f2a-3c5d6e7f8a9b";
const SECOND: &str = "019ad4b0-1a2b-7c3d-9e4f-5a6b7c8d9e0f";

/// A place on the branch `branch`, launched in `work` at priority 5, as
/// its launch gives it.
fn place(id: &str, branch: &str) -> PlaceFacts {
    PlaceFacts::launched(
        id,
        None,
        LaunchFacts {
            name: "store-drives".into(),
            kind: "flume/fix@2".into(),
            repository: Some("madswan/atlas".into()),
            branch: branch.into(),
            base: "main".into(),
            launched_at: "2026-11-30T09:15:00Z".into(),
            stream: Some("work".into()),
            priority: Some(5),
            launch_id: None,
            elaboration: None,
        },
    )
}

/// The place's launch, which holds its stream and priority.
pub fn launch_of(place: &PlaceFacts) -> Event {
    place
        .launched_event()
        .expect("a place with a stream and a priority")
}

/// The place ended with `outcome`, at `at`.
fn ended(mut place: PlaceFacts, outcome: &str, at: &str) -> PlaceFacts {
    place.ended = Some(EndedFacts {
        outcome: outcome.into(),
        commit: None,
        ended_at: at.into(),
        launch_id: None,
        reason: None,
        head: None,
    });
    place
}

/// The place with run 1 of its code stage under the id `run_id`, ended
/// with each of `outcomes` in turn.
pub fn run(mut place: PlaceFacts, run_id: &str, outcomes: &[&str]) -> PlaceFacts {
    let ends = (1..)
        .zip(outcomes)
        .map(|(end, outcome)| RunEndFacts {
            end,
            outcome: (*outcome).into(),
            ended_at: "2026-11-30T09:40:00Z".into(),
        })
        .collect();
    place.stages = vec![StageFacts {
        name: "code".into(),
        runs: vec![RunFacts {
            run_id: run_id.into(),
            run: 1,
            started_at: "2026-11-30T09:20:00Z".into(),
            ends,
        }],
    }];
    place
}

/// The events of the place's runs, each an agent's, and their ends, in
/// order.
pub fn runs_of(place: &PlaceFacts) -> Vec<Event> {
    let mut events = vec![];
    for stage in &place.stages {
        for run in &stage.runs {
            events.push(place.started_event(&stage.name, run, Runs::Agent));
            events.extend(run.ends.iter().map(|end| place.run_ended_event(run, end)));
        }
    }
    events
}

/// The end the place's facts hold, as `PlaceEnded`.
fn end_of(place: &PlaceFacts) -> Result<Event, String> {
    place
        .ended_event()
        .ok_or_else(|| format!("the place {} holds no end", place.id))
}

const QUESTION: &str = "019ad3a4-5b00-7a3c-9e21-4f0d6b7c8a91";
const OTHER_QUESTION: &str = "019ad3a9-7c00-7d44-a1b2-3c4d5e6f7081";
const MOVE: &str = "019ad3b0-1a00-7b11-8c22-3d44e55f6071";
const NO_MOVE: &str = "019ad3b1-0460-7c22-9d33-4e55f6607182";

/// The question of the stop-short of run 1 of the code stage, under the id
/// `id`, with the moves `moves`.
fn question(key: &str, id: &str, moves: &[&str]) -> QuestionFacts {
    QuestionFacts {
        key: key.into(),
        id: id.into(),
        stage: Some("code".into()),
        words: Some("Which base does this fix land on?".into()),
        addressee: None,
        asked_at: "2026-11-30T09:20:00Z".into(),
        moves: moves.iter().map(|word| (*word).into()).collect(),
        hold: None,
        answer: None,
        set: None,
        asked_back: None,
    }
}

/// A member's `answer` with words of the question `QUESTION` of `PLACE`.
fn answer_move(id: &str) -> MoveFacts {
    MoveFacts {
        id: id.into(),
        place: PLACE.into(),
        question: QUESTION.into(),
        r#move: "answer".into(),
        words: Some("main, as the brief names it.".into()),
        by: "member-7f3a".into(),
        made_at: "2026-11-30T09:30:00Z".into(),
        answer: None,
        answers: None,
        picked: None,
        said: vec![],
    }
}

/// flume's answer to a move, done or not.
fn move_answer(done: bool, words: Option<&str>) -> MoveAnswerFacts {
    MoveAnswerFacts {
        done,
        words: words.map(str::to_string),
        host: None,
        at: "2026-11-30T09:30:02Z".into(),
    }
}

fn unanswered(store: &dyn DriveStore) -> Result<Vec<MoveFacts>, String> {
    store
        .unanswered()
        .map_err(|why| format!("the store's moves with no answer could not be read: {why}"))
}

fn places(store: &dyn DriveStore) -> Result<Vec<PlaceFacts>, String> {
    store
        .places()
        .map_err(|why| format!("the store's places could not be read: {why}"))
}

// ---- the drive store seam: a profile unit appends its own scenarios at the list's end ----

pub fn scenarios<H: DriveStoreHarness>() -> Vec<Scenario<H>> {
    vec![
        Scenario {
            name: "drive store: a place's launch, two v4.Delivery events and a v4.Handover committed, the delivery events read after 0 are the three in order with rising numbers and no event of version 1, and read after the first delivery's number the second delivery and the hand-over alone",
            cites: &["43", "102", "103"],
            run: delivery_events_after_a_number::<H>,
        },
        Scenario {
            name: "drive store: a place's launch and 250 v4.Delivery events committed, the delivery events read after 0 are all 250 in order, and read after the 120th's number the 130 after it, so one read gives every delivery event past a number, however many",
            cites: &["43", "102", "103"],
            run: every_delivery_event_after_a_number::<H>,
        },
        Scenario {
            name: "drive store: launch_and_end_events_after_a_number: a place's launch, a run's start, a v4.Delivery, the place's end and a second place's launch committed, the launch and end events read after 0 are the two launches and the end in the order committed with rising numbers and no run and no delivery, and read after the end's number the second place's launch alone",
            cites: &["43", "102", "103"],
            run: launch_and_end_events_after_a_number::<H>,
        },
        Scenario {
            name: "drive store: flume's store of deliveries over the drive store passes every delivery case of weir's pack, over a fresh store per case (weir 87, 112, 113)",
            cites: &["43", "102", "103"],
            run: the_pack_over_the_drive_store::<H>,
        },
        Scenario {
            name: "drive store: a commit read back through places, each place through place, and those of some ids through places_of",
            cites: &["102", "103"],
            run: a_commit_read_back::<H>,
        },
        Scenario {
            name: "drive store: a commit refused is refused whole",
            cites: &["102", "103"],
            run: a_commit_refused_whole::<H>,
        },
        Scenario {
            name: "drive store: an event its schema refuses refuses its commit whole, before the store takes it",
            cites: &["102", "103"],
            run: an_event_its_schema_refuses::<H>,
        },
        Scenario {
            name: "drive store: a launch and an end committed twice are taken once",
            cites: &["102", "103"],
            run: a_launch_and_an_end_committed_twice::<H>,
        },
        Scenario {
            name: "drive store: a run and its end committed twice are taken once, the run under its first id",
            cites: &["102", "103"],
            run: a_run_and_an_end_committed_twice::<H>,
        },
        Scenario {
            name: "drive store: a run skipped and an end of no run are refused, naming the run, and nothing of their batch is taken",
            cites: &["102", "103"],
            run: a_run_or_an_end_out_of_turn::<H>,
        },
        Scenario {
            name: "drive store: a done after a drop is refused, naming the place, and nothing of its batch is taken",
            cites: &["102", "103"],
            run: a_done_after_a_drop::<H>,
        },
        Scenario {
            name: "drive store: a move and its answer read back through places and the moves with no answer",
            cites: &["102", "103"],
            run: a_move_and_its_answer::<H>,
        },
        Scenario {
            name: "drive store: a move answered twice is answered once, and an answer of no move is refused, naming the move",
            cites: &["102", "103"],
            run: a_move_answered_twice::<H>,
        },
        Scenario {
            name: "drive store: a question asked under another id, or under another question's id, is refused, naming the question",
            cites: &["102", "103"],
            run: a_question_under_two_ids::<H>,
        },
        Scenario {
            name: "drive store: a question asked, or a move made, under the id of another place's question or move is refused, naming the id",
            cites: &["102", "103"],
            run: another_places_ids::<H>,
        },
        Scenario {
            name: "drive store: a store opened again gives the places its events made",
            cites: &["102", "103"],
            run: opened_again::<H>,
        },
        Scenario {
            name: "drive store: a store with no backend syncs with nothing",
            cites: &["102", "103"],
            run: a_store_with_no_backend::<H>,
        },
        Scenario {
            name: "drive store: a store speaks the versions it was opened with",
            cites: &["102", "103"],
            run: a_store_speaks_the_versions_it_was_opened_with::<H>,
        },
        Scenario {
            name: "drive store: a wait's begin and end and a change of priority committed twice are taken once",
            cites: &["102", "103"],
            run: a_wait_and_a_priority_committed_twice::<H>,
        },
        Scenario {
            name: "drive store: a wait of a place the store does not hold, or holds ended, is refused, naming the place, and nothing of its batch is taken",
            cites: &["102", "103"],
            run: a_wait_of_no_place_and_of_an_ended_place::<H>,
        },
        Scenario {
            name: "drive store: a place's end ends each of its waits that stands open, at its time",
            cites: &["102", "103"],
            run: two_waits_and_an_end::<H>,
        },
        Scenario {
            name: "drive store: a move of a place answered not done leaves the place in work, as its launch made it; a second move answered done by hst-a gives the place the stream personal, its launch keeping work; and that move's answer by hst-b takes nothing",
            cites: &["102", "103"],
            run: a_control_and_its_answers::<H>,
        },
        Scenario {
            name: "drive store: a stream's control takes one answer from each host and a place's control one answer, an answer again commits nothing, and an answer of no control is refused, naming it",
            cites: &["102", "103"],
            run: answers_of_a_streams_control_and_a_places::<H>,
        },
        Scenario {
            name: "drive store: offers_takes_and_declines_in_settled_order: planning's offer at lease 1, its renewal, the takes of lease 1 by b and then a, an offer at lease 2 and a's decline of it give the launch's newest lease 2 with its expiry and facts, lease 1's takes in that order and lease 2's decline",
            cites: &["102", "103"],
            run: offers_takes_and_declines_in_settled_order::<H>,
        },
        Scenario {
            name: "drive store: merge_requests_and_their_statuses: a request, its blocked, the request again at another head, its queued and its cancel give one request open at its first head, not open, open at the second head, not open, and open and canceled; and a cancel alone gives its number open, canceled and with no head",
            cites: &["102", "103"],
            run: merge_requests_and_their_statuses::<H>,
        },
        Scenario {
            name: "drive store: a_status_of_a_merge_request_is_taken_once: a status again and one after canceled commit nothing, and a status of a request nobody made is refused, naming its launch and its number",
            cites: &["102", "103"],
            run: a_status_of_a_merge_request_is_taken_once::<H>,
        },
    ]
}

const LAUNCH: &str = "c0ffee00-1234-4abc-9def-0123456789ab";

/// Planning's offer of `LAUNCH` at the lease `lease`, expiring at
/// `expires_at`, of the place named `name`.
fn offered(lease: i64, expires_at: &str, name: &str) -> Result<Event, String> {
    Event::read(
        "v1.LaunchOffered",
        serde_json::json!({
            "launch": LAUNCH,
            "lease": lease,
            "expires_at": expires_at,
            "repository": "acme/atlas",
            "kind": "flume/fix@2",
            "name": name,
            "brief": "Give each drive its store.",
            "base": "main",
            "stream": null,
            "priority": 0,
            "intent": null,
            "hold_submission": false,
        }),
    )
    .map_err(|refused| refused.to_string())
}

/// seam-contracts' "Offers, takes and declines over the fake and the
/// profile": the store gives each launch's newest lease and its expiry,
/// each lease's takes in the store's order and each decline, and the
/// newest offer's facts
/// (a-launch-is-offered-only-to-hosts-that-can-take-it,
/// one-host-at-a-time-holds-a-launchs-numbered-lease).
fn offers_takes_and_declines_in_settled_order<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let store = harness.seam();
    let at = "2026-12-11T09:30:00Z";
    let batches = [
        vec![offered(1, "2026-12-11T10:00:00Z", "store-drives")?],
        vec![offered(1, "2026-12-11T10:15:00Z", "store-drives")?],
        vec![lease_taken_event(LAUNCH, 1, OTHER, Some("b"), at)],
        vec![lease_taken_event(LAUNCH, 1, PLACE, Some("a"), at)],
        vec![offered(2, "2026-12-11T11:00:00Z", "store-drives-again")?],
        vec![launch_declined_event(
            LAUNCH,
            2,
            "a",
            "room",
            "a stage waits for room in the stream work",
            at,
        )],
    ];
    for batch in &batches {
        ensure_eq!(
            store.commit(batch)?,
            1,
            format!("the events {} took", batch[0].name())
        );
    }
    let offers = store.offers()?;
    ensure_eq!(offers.len(), 1, "the launches offered");
    let offer = &offers[0];
    ensure_eq!(offer.launch.as_str(), LAUNCH, "the launch");
    ensure_eq!(offer.lease, 2, "the newest lease");
    ensure_eq!(
        offer.expires_at(2),
        Some("2026-12-11T11:00:00Z"),
        "the newest lease's expiry"
    );
    ensure_eq!(
        offer.expires_at(1),
        Some("2026-12-11T10:15:00Z"),
        "lease 1's newest expiry"
    );
    ensure_eq!(offer.offer.lease, 2, "the offer's lease");
    ensure_eq!(
        offer.offer.name.as_str(),
        "store-drives-again",
        "the offer's facts"
    );
    let first = offer.number(1).ok_or("the store gives no lease 1")?;
    let takes: Vec<(&str, Option<&str>)> = first
        .takes
        .iter()
        .map(|take| (take.place.as_str(), take.host.as_deref()))
        .collect();
    ensure_eq!(
        takes,
        vec![(OTHER, Some("b")), (PLACE, Some("a"))],
        "lease 1's takes"
    );
    ensure!(first.declines.is_empty(), "lease 1 holds a decline");
    let second = offer.number(2).ok_or("the store gives no lease 2")?;
    ensure!(second.takes.is_empty(), "lease 2 holds a take");
    let declines: Vec<(&str, &str, &str)> = second
        .declines
        .iter()
        .map(|decline| {
            (
                decline.host.as_str(),
                decline.reason.as_str(),
                decline.words.as_str(),
            )
        })
        .collect();
    ensure_eq!(
        declines,
        vec![("a", "room", "a stage waits for room in the stream work")],
        "lease 2's declines"
    );
    ensure_eq!(
        places(&*store)?,
        Vec::<PlaceFacts>::new(),
        "the places of offers, takes and declines"
    );
    Ok(())
}

fn a_commit_read_back<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let store = harness.seam();
    ensure!(
        store.id().starts_with("flume_"),
        "the store's id {} is not flume's store of a drive",
        store.id()
    );
    ensure_eq!(
        places(&*store)?,
        Vec::<PlaceFacts>::new(),
        "a new store's places"
    );
    let launched = place(PLACE, "fix/store-drives");
    let started = run(launched.clone(), RUN, &["delivered"]);
    let mut batch = vec![launch_of(&launched)];
    batch.extend(runs_of(&started));
    let taken = store.commit(&batch)?;
    ensure_eq!(taken, 3, "the events the commit took");
    let other = ended(place(OTHER, "fix/other"), "dropped", "2026-11-30T09:20:00Z");
    store.commit(&[launch_of(&other), end_of(&other)?])?;
    ensure_eq!(
        places(&*store)?,
        vec![started.clone(), other.clone()],
        "the places after the commits"
    );
    for held in [started, other.clone()] {
        ensure_eq!(
            store.place(&held.id)?,
            Some(held.clone()),
            format!("the place {} read alone", held.id)
        );
    }
    ensure_eq!(
        store.place("ffffffffffffffffffffffffffffffff")?,
        None,
        "a place the store does not hold"
    );
    let of = |ids: &[&str]| store.places_of(&ids.iter().map(|id| id.to_string()).collect());
    ensure_eq!(
        of(&[OTHER, PLACE])?,
        places(&*store)?,
        "both places read by their ids"
    );
    ensure_eq!(
        of(&[OTHER, "ffffffffffffffffffffffffffffffff"])?,
        vec![other],
        "one place, and one the store does not hold, read by their ids"
    );
    ensure_eq!(of(&[])?, vec![], "no place read by no id");
    Ok(())
}

fn a_commit_refused_whole<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let launched = place(PLACE, "fix/store-drives");
    harness.seam().commit(&[launch_of(&launched)])?;
    if !harness.refuse_commits(true) {
        return Ok(());
    }
    let started = run(launched.clone(), RUN, &[]);
    let other = place(OTHER, "fix/other");
    let mut batch = runs_of(&started);
    batch.push(launch_of(&other));
    let refused = harness.seam().commit(&batch);
    harness.refuse_commits(false);
    match refused {
        Ok(_) => return Err("a commit the harness made refused was taken".into()),
        Err(words) => ensure!(!words.trim().is_empty(), "the refusal gives no words"),
    }
    ensure_eq!(
        places(&*harness.seam())?,
        vec![launched],
        "the places once the store takes commits again"
    );
    Ok(())
}

fn an_event_its_schema_refuses<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let store = harness.seam();
    let launched = place(PLACE, "fix/store-drives");
    // A question's words past the 8000 characters its schema allows, one
    // letter again and again.
    let words = "q".repeat(8001);
    let asked = launched.asked_event(&QuestionFacts {
        key: "code#1".into(),
        id: "019ad3a4-5b00-7a3c-9e21-4f0d6b7c8a91".into(),
        stage: Some("code".into()),
        words: Some(words.clone()),
        addressee: None,
        asked_at: "2026-11-30T09:20:00Z".into(),
        moves: vec![],
        hold: None,
        answer: None,
        set: None,
        asked_back: None,
    });
    let refused = store
        .commit(&[launch_of(&launched), asked])
        .err()
        .ok_or("a commit with words past their schema's limit was taken")?;
    ensure!(
        refused.contains("v1.QuestionAsked") && refused.contains("/words"),
        "the refusal names not the event and where it fails: {refused}"
    );
    // The refusal holds none of the words: no run of eight of their letter,
    // which no word of a refusal's own holds
    // (drive-store-profile's "Words past their limit").
    ensure!(
        !refused.contains(&words[..8]),
        "the refusal holds the question's words: {refused}"
    );
    ensure_eq!(
        places(&*store)?,
        Vec::<PlaceFacts>::new(),
        "the places once the commit is refused"
    );
    store.commit(&[launch_of(&launched)])?;
    ensure_eq!(
        places(&*store)?,
        vec![launched],
        "the places once a commit its schema takes is made"
    );
    Ok(())
}

fn a_launch_and_an_end_committed_twice<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let store = harness.seam();
    let first = ended(
        place(PLACE, "fix/store-drives"),
        "dropped",
        "2026-11-30T09:55:00Z",
    );
    ensure_eq!(
        store.commit(&[launch_of(&first), end_of(&first)?])?,
        2,
        "the events the first commit took"
    );
    // The same facts again, each at another time, are repeats.
    let mut again = ended(first.clone(), "dropped", "2026-11-30T10:05:00Z");
    again.launch.launched_at = "2026-11-30T09:16:00Z".into();
    ensure_eq!(
        store.commit(&[launch_of(&again)])?,
        0,
        "the events a launch again took"
    );
    ensure_eq!(
        store.commit(&[end_of(&again)?])?,
        0,
        "the events an end again took"
    );
    ensure_eq!(places(&*store)?, vec![first], "the place committed twice");
    Ok(())
}

fn a_run_and_an_end_committed_twice<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let store = harness.seam();
    let first = run(place(PLACE, "fix/store-drives"), RUN, &["ended-short"]);
    let mut batch = vec![launch_of(&first)];
    batch.extend(runs_of(&first));
    ensure_eq!(store.commit(&batch)?, 3, "the events the first commit took");
    // The run again under another id, and its end again with another
    // outcome, are repeats.
    let again = run(first.clone(), SECOND, &[]);
    ensure_eq!(
        store.commit(&runs_of(&again))?,
        0,
        "the events a run again took"
    );
    let end_again = run(first.clone(), RUN, &["delivered"]);
    ensure_eq!(
        store.commit(&runs_of(&end_again)[1..])?,
        0,
        "the events an end again took"
    );
    ensure_eq!(
        places(&*store)?,
        vec![first],
        "the place whose run and end were committed twice"
    );
    Ok(())
}

fn a_run_or_an_end_out_of_turn<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let store = harness.seam();
    let launched = place(PLACE, "fix/store-drives");
    let one_run = run(launched.clone(), RUN, &[]);
    let mut events = vec![launch_of(&launched)];
    events.extend(runs_of(&one_run));
    store.commit(&events)?;
    let other = place(OTHER, "fix/other");
    // Run 3 of a stage whose last run is 1.
    let mut skipped = run(launched.clone(), SECOND, &[]);
    skipped.stages[0].runs[0].run = 3;
    let refused = store
        .commit(&[launch_of(&other), runs_of(&skipped)[0].clone()])
        .err()
        .ok_or("a run skipped was taken")?;
    ensure!(
        refused.contains(PLACE) && refused.contains("code") && refused.contains("run 3"),
        "the refusal names not the place, the stage and the run: {refused}"
    );
    // An end of a run the store does not hold.
    let unstarted = run(launched, SECOND, &["delivered"]);
    let refused = store
        .commit(&[launch_of(&other), runs_of(&unstarted)[1].clone()])
        .err()
        .ok_or("an end of no run was taken")?;
    ensure!(
        refused.contains(SECOND),
        "the refusal names not the run: {refused}"
    );
    ensure_eq!(
        places(&*store)?,
        vec![one_run],
        "the places once the run and the end are refused: the stage with its one run"
    );
    Ok(())
}

fn a_done_after_a_drop<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let store = harness.seam();
    let dropped = ended(
        place(PLACE, "fix/store-drives"),
        "dropped",
        "2026-11-30T09:55:00Z",
    );
    store.commit(&[launch_of(&dropped), end_of(&dropped)?])?;
    let other = place(OTHER, "fix/other");
    let done = ended(dropped.clone(), "done", "2026-11-30T10:00:00Z");
    let refused = store
        .commit(&[launch_of(&other), end_of(&done)?])
        .err()
        .ok_or("a done after a drop was taken")?;
    ensure!(
        refused.contains(PLACE),
        "the refusal names not the place: {refused}"
    );
    ensure_eq!(
        places(&*store)?,
        vec![dropped],
        "the places once the done is refused"
    );
    Ok(())
}

fn opened_again<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let first = run(place(PLACE, "fix/store-drives"), RUN, &["delivered"]);
    let second = ended(place(OTHER, "fix/other"), "landed", "2026-11-30T09:50:00Z");
    let mut batch = vec![launch_of(&first)];
    batch.extend(runs_of(&first));
    batch.extend([launch_of(&second), end_of(&second)?]);
    harness.seam().commit(&batch)?;
    let before = places(&*harness.seam())?;
    harness.open_again();
    let after = places(&*harness.seam())?;
    ensure_eq!(after, before, "the places once the store is opened again");
    ensure_eq!(
        after
            .iter()
            .map(|place| place.id.as_str())
            .collect::<Vec<_>>(),
        vec![PLACE, OTHER],
        "the places in order of their ids"
    );
    Ok(())
}

/// The harness opens its store with no backend, so the store's sync is none
/// before a commit and after it.
fn a_store_with_no_backend<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let store = harness.seam();
    ensure_eq!(
        store.sync()?,
        StoreSync::NoBackend,
        "the sync of a store with no backend"
    );
    let launched = place(PLACE, "fix/store-drives");
    store.commit(&[launch_of(&launched)])?;
    ensure_eq!(
        store.sync()?,
        StoreSync::NoBackend,
        "the sync of a store with no backend after a commit"
    );
    Ok(())
}

fn a_move_and_its_answer<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let store = harness.seam();
    let mut held = place(PLACE, "fix/store-drives");
    let asked = question(
        "stage/code/1/ended-short",
        QUESTION,
        &["answer", "retry", "drop"],
    );
    held.questions = vec![asked.clone()];
    let made = answer_move(MOVE);
    held.moves = vec![made.clone()];
    ensure_eq!(
        store.commit(&[
            launch_of(&held),
            held.asked_event(&asked),
            held.made_event(&made)
        ])?,
        3,
        "the events the commit took"
    );
    ensure_eq!(
        places(&*store)?,
        vec![held.clone()],
        "the place with its question and its move"
    );
    ensure_eq!(
        unanswered(&*store)?,
        vec![made.clone()],
        "the moves with no answer"
    );
    let answer = move_answer(true, None);
    store.commit(&[held.move_answered_event(MOVE, &answer)])?;
    held.moves[0].answer = Some(answer);
    ensure_eq!(
        places(&*store)?,
        vec![held],
        "the place with its move answered"
    );
    ensure_eq!(
        unanswered(&*store)?,
        Vec::<MoveFacts>::new(),
        "the moves with no answer once it is answered"
    );
    Ok(())
}

fn a_move_answered_twice<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let store = harness.seam();
    let mut held = place(PLACE, "fix/store-drives");
    let made = answer_move(MOVE);
    let done = move_answer(true, None);
    store.commit(&[
        launch_of(&held),
        held.made_event(&made),
        held.move_answered_event(MOVE, &done),
    ])?;
    ensure_eq!(
        store.commit(&[held.move_answered_event(
            MOVE,
            &move_answer(false, Some("the question takes no move now"))
        )])?,
        0,
        "the events an answer again took"
    );
    let other = place(OTHER, "fix/other");
    let refused = store
        .commit(&[launch_of(&other), held.move_answered_event(NO_MOVE, &done)])
        .err()
        .ok_or("an answer of no move was taken")?;
    ensure!(
        refused.contains(NO_MOVE),
        "the refusal names not the move: {refused}"
    );
    held.moves = vec![MoveFacts {
        answer: Some(done),
        ..made
    }];
    ensure_eq!(
        places(&*store)?,
        vec![held],
        "the place with its move answered done, and nothing of the refused batch"
    );
    Ok(())
}

fn another_places_ids<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let store = harness.seam();
    let mut first = place(PLACE, "fix/store-drives");
    let asked = question("stage/code/1/ended-short", QUESTION, &["answer"]);
    let made = answer_move(MOVE);
    let other = place(OTHER, "fix/other");
    store.commit(&[
        launch_of(&first),
        first.asked_event(&asked),
        first.made_event(&made),
        launch_of(&other),
    ])?;
    let refusals = [
        (
            other.asked_event(&question("wait/lost/code/1764494400", QUESTION, &[])),
            "a question under another place's question's id",
            QUESTION,
        ),
        (
            other.made_event(&MoveFacts {
                place: OTHER.into(),
                question: OTHER_QUESTION.into(),
                ..answer_move(MOVE)
            }),
            "a move under another place's move's id",
            MOVE,
        ),
    ];
    for (event, what, named) in refusals {
        let refused = store
            .commit(&[event])
            .err()
            .ok_or_else(|| format!("{what} was taken"))?;
        ensure!(
            refused.contains(named),
            "the refusal of {what} names not the id: {refused}"
        );
    }
    first.questions = vec![asked];
    first.moves = vec![made];
    ensure_eq!(
        places(&*store)?,
        vec![first, other],
        "the first place with its question and its move, and the other with neither"
    );
    Ok(())
}

fn a_question_under_two_ids<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let store = harness.seam();
    let key = "stage/code/1/ended-short";
    let mut held = place(PLACE, "fix/store-drives");
    let asked = question(key, QUESTION, &["answer"]);
    store.commit(&[launch_of(&held), held.asked_event(&asked)])?;
    let refusals = [
        (
            question(key, OTHER_QUESTION, &[]),
            "its key under another id",
            key,
        ),
        (
            question("wait/lost/code/1764494400", QUESTION, &[]),
            "another key under its id",
            "wait/lost/code/1764494400",
        ),
    ];
    for (again, what, named) in refusals {
        let refused = store
            .commit(&[held.asked_event(&again)])
            .err()
            .ok_or_else(|| format!("{what} was taken"))?;
        ensure!(
            refused.contains(named),
            "the refusal of {what} names not the question: {refused}"
        );
    }
    held.questions = vec![asked];
    ensure_eq!(
        places(&*store)?,
        vec![held],
        "the one question under its first id"
    );
    Ok(())
}

/// seam-contracts' "A store as the cloud speaks it": the store as the
/// harness opens it speaks each version that flume-events gives and not the
/// next; it takes a lone `v4.Delivery`, gives it among its delivery events
/// after 0 and holds no place for it, takes a host's `v10.LaunchDeclined`,
/// and takes a `v3.PlaceLaunched` and a `v8.StageStarted` of that place,
/// which it gives with its stream, its priority and its run
/// (flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds,
/// a-tool-builds-each-schema-only-from-its-pinned-set).
fn a_store_speaks_the_versions_it_was_opened_with<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let started = run(place(PLACE, "fix/store-drives"), RUN, &[]);
    let mut events = vec![launch_of(&started)];
    events.extend(runs_of(&started));
    let versions: Vec<u32> = events.iter().map(Event::version).collect();
    ensure_eq!(
        versions,
        vec![3, 8],
        "the versions of the launch and the run"
    );
    let store = harness.seam();
    for version in VERSIONS {
        ensure!(
            store.speaks(*version),
            "the store as it opens speaks not version {version}"
        );
    }
    ensure!(
        !store.speaks(VERSIONS.len() as u32 + 1),
        "the store speaks a version past the schema's"
    );
    let key = "fix--store-drives/0a1b2c3d/stage/code/1/delivered";
    ensure_eq!(
        store.commit(&[a_delivery(key, "2026-11-30T09:40:00Z")?])?,
        1,
        "the events the delivery took"
    );
    let delivered: Vec<String> = store
        .deliveries(0)?
        .events
        .iter()
        .filter_map(|numbered| match &numbered.event {
            weir_delivery::Event::Delivery(delivery) => Some(delivery.key().as_str().to_string()),
            _ => None,
        })
        .collect();
    ensure_eq!(
        delivered,
        vec![key.to_string()],
        "the deliveries read after 0"
    );
    let declined = launch_declined_event(
        LAUNCH,
        1,
        "a",
        "repository",
        "this host keeps no clone of madswan/atlas",
        "2026-11-30T09:45:00Z",
    );
    ensure_eq!(
        store.commit(std::slice::from_ref(&declined))?,
        1,
        "the events the decline took"
    );
    ensure_eq!(
        places(&*store)?,
        Vec::<PlaceFacts>::new(),
        "the places once the delivery and the decline are taken"
    );
    ensure_eq!(
        store.commit(&events)?,
        2,
        "the events the launch and the run took"
    );
    ensure_eq!(
        places(&*store)?,
        vec![started],
        "the place with its stream, its priority and its run"
    );
    Ok(())
}

/// A live control of the id `id` with the act `act`, asked at `at`, with
/// no answer.
fn control(id: &str, act: ControlActFacts, at: &str) -> ControlFacts {
    ControlFacts {
        id: id.into(),
        act,
        at: at.into(),
        answers: vec![],
    }
}

/// A host's answer of a live control, done or not, by `host`, at `at`.
fn control_answer(done: bool, host: Option<&str>, at: &str) -> ControlAnswerFacts {
    ControlAnswerFacts {
        done,
        words: (!done).then(|| "the stream is not this host's".to_string()),
        host: host.map(str::to_string),
        at: at.into(),
    }
}

fn controls(store: &dyn DriveStore) -> Result<Vec<ControlFacts>, String> {
    store
        .controls()
        .map_err(|why| format!("the store's live controls could not be read: {why}"))
}

/// seam-contracts' "A control and its answers read back": a place's
/// `v3.PlaceLaunched` in `work`, a `move` of it to `personal`, and the
/// move's answer not done naming `hst-a`; then a second `move` of it to
/// `personal` and that move's answer done naming `hst-a`; then that move's
/// answer not done naming `hst-b`. After the first move and after its
/// answer, the places give the place as its launch made it, in `work`;
/// after the second move's answer, the controls give it answered done by
/// `hst-a` alone, and the places give the place the stream `personal`, its
/// launch's stream `work`; and the last commit takes nothing
/// (a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents,
/// flume-host-does-each-live-control-and-each-host-answers-it).
fn a_control_and_its_answers<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let store = harness.seam();
    let held = place(PLACE, "fix/store-drives");
    let mut refused = control(
        "ctl-move",
        ControlActFacts::Move {
            place: PLACE.into(),
            stream: "personal".into(),
        },
        "2026-12-11T09:00:00Z",
    );
    store.commit(&[launch_of(&held), refused.asked_event()])?;
    ensure_eq!(
        controls(&*store)?,
        vec![refused.clone()],
        "the controls after the move"
    );
    ensure_eq!(
        places(&*store)?,
        vec![held.clone()],
        "the place in work after the move"
    );
    let not_done = control_answer(false, Some("hst-a"), "2026-12-11T09:00:05Z");
    ensure_eq!(
        store.commit(&[refused.answered_event(&not_done)])?,
        1,
        "the events the move's answer took"
    );
    refused.answers = vec![not_done];
    ensure_eq!(
        controls(&*store)?,
        vec![refused.clone()],
        "the controls after the move's answer"
    );
    ensure_eq!(
        places(&*store)?,
        vec![held.clone()],
        "the place in work after the move's answer not done"
    );
    let mut moved = control(
        "ctl-move-again",
        ControlActFacts::Move {
            place: PLACE.into(),
            stream: "personal".into(),
        },
        "2026-12-11T09:10:00Z",
    );
    let done = control_answer(true, Some("hst-a"), "2026-12-11T09:10:05Z");
    ensure_eq!(
        store.commit(&[moved.asked_event(), moved.answered_event(&done)])?,
        2,
        "the events the second move and its answer took"
    );
    moved.answers = vec![done];
    ensure_eq!(
        controls(&*store)?,
        vec![refused, moved.clone()],
        "the controls after the second move's answer, done by hst-a alone"
    );
    let mut personal = held.clone();
    personal.stream = Some("personal".into());
    ensure_eq!(
        places(&*store)?,
        vec![personal.clone()],
        "the place in personal, its launch in work, after the second move's answer done"
    );
    ensure_eq!(
        store.commit(&[moved.answered_event(&control_answer(
            false,
            Some("hst-b"),
            "2026-12-11T09:10:06Z",
        ))])?,
        0,
        "the events the second move's answer by hst-b took"
    );
    ensure_eq!(
        places(&*store)?,
        vec![personal],
        "the place in personal after the answer by hst-b"
    );
    Ok(())
}

/// drive-stores' "Answers of a stream's control and a place's": a `pause`,
/// its answer done naming `hst-a`, its answer naming `hst-b`, and its answer
/// not done naming `hst-a` again; then a `reprioritise`, its answer done
/// naming `hst-a`, and its answer naming `hst-b`; then an answer of a
/// control the store does not hold. The store gives the pause with its two
/// first answers and the reprioritise with its first alone, and refuses the
/// last commit, naming the control, taking nothing of it
/// (flume-host-does-each-live-control-and-each-host-answers-it,
/// every-act-of-flume-is-safe-to-repeat).
fn answers_of_a_streams_control_and_a_places<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let store = harness.seam();
    let held = place(PLACE, "fix/store-drives");
    store.commit(&[launch_of(&held)])?;
    let mut pause = control(
        "ctl-pause",
        ControlActFacts::Pause {
            stream: "work".into(),
        },
        "2026-12-11T09:00:00Z",
    );
    let mut priority = control(
        "ctl-priority",
        ControlActFacts::Reprioritise {
            place: PLACE.into(),
            priority: 5,
        },
        "2026-12-11T09:10:00Z",
    );
    let paused_a = control_answer(true, Some("hst-a"), "2026-12-11T09:00:05Z");
    let paused_b = control_answer(true, Some("hst-b"), "2026-12-11T09:00:06Z");
    let priority_a = control_answer(true, Some("hst-a"), "2026-12-11T09:10:05Z");
    let commits = [
        (pause.asked_event(), 1, "the pause"),
        (
            pause.answered_event(&paused_a),
            1,
            "the pause's answer by hst-a",
        ),
        (
            pause.answered_event(&paused_b),
            1,
            "the pause's answer by hst-b",
        ),
        (
            pause.answered_event(&control_answer(
                false,
                Some("hst-a"),
                "2026-12-11T09:00:07Z",
            )),
            0,
            "the pause's answer by hst-a again",
        ),
        (priority.asked_event(), 1, "the reprioritise"),
        (
            priority.answered_event(&priority_a),
            1,
            "the reprioritise's answer by hst-a",
        ),
        (
            priority.answered_event(&control_answer(true, Some("hst-b"), "2026-12-11T09:10:06Z")),
            0,
            "the reprioritise's answer by hst-b",
        ),
    ];
    for (event, taken, what) in commits {
        ensure_eq!(
            store.commit(&[event])?,
            taken,
            format!("the events {what} took")
        );
    }
    pause.answers = vec![paused_a.clone(), paused_b];
    priority.answers = vec![priority_a];
    let expected = vec![pause.clone(), priority];
    ensure_eq!(
        controls(&*store)?,
        expected.clone(),
        "the controls with their answers"
    );
    let none = control(
        "ctl-none",
        ControlActFacts::Drain {
            stream: "work".into(),
        },
        "2026-12-11T09:20:00Z",
    );
    let refused = store
        .commit(&[
            pause.answered_event(&control_answer(true, None, "2026-12-11T09:20:05Z")),
            none.answered_event(&paused_a),
        ])
        .err()
        .ok_or("an answer of no control was taken")?;
    ensure!(
        refused.contains("ctl-none"),
        "the refusal names not the control: {refused}"
    );
    ensure_eq!(
        controls(&*store)?,
        expected,
        "the controls once the answer of no control is refused"
    );
    Ok(())
}

const MERGE_LAUNCH: &str = "lch-1";
const FIRST_HEAD: &str = "056c3fe5cfcbc85096f914c1e68d74ea88856225";
const SECOND_HEAD: &str = "1c6bd02e5cb1ce3f3f6f1c0fe8a2b1b0b40a1c55";

fn merge_requests(store: &dyn DriveStore) -> Result<Vec<MergeRequestFacts>, String> {
    store
        .merge_requests()
        .map_err(|why| format!("the store's requests to merge could not be read: {why}"))
}

/// A status of a request to merge the base place of [`MERGE_LAUNCH`].
fn merge_status(status: MergeStatusWord, at: &str) -> MergeStatusFacts {
    MergeStatusFacts {
        status,
        place: Some(PLACE.into()),
        active_places: match status {
            MergeStatusWord::Blocked => vec![OTHER.into()],
            _ => vec![],
        },
        head: Some(FIRST_HEAD.into()),
        reason: None,
        at: at.into(),
    }
}

/// seam-contracts' "Requests, cancels and statuses read back".
fn merge_requests_and_their_statuses<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let store = harness.seam();
    let blocked = merge_status(MergeStatusWord::Blocked, "2026-12-27T10:01:00Z");
    let queued = merge_status(MergeStatusWord::Queued, "2026-12-27T10:03:00Z");
    let mut first = MergeRequestFacts {
        launch: MERGE_LAUNCH.into(),
        request_number: 1,
        head: Some(FIRST_HEAD.into()),
        at: "2026-12-27T10:00:00Z".into(),
        canceled: false,
        open: true,
        statuses: vec![],
    };
    let reads = |event: Event, given: &[&MergeRequestFacts], what: &str| -> Outcome {
        ensure_eq!(
            store.commit(&[event])?,
            1,
            format!("the events {what} took")
        );
        let given: Vec<MergeRequestFacts> = given.iter().copied().cloned().collect();
        ensure_eq!(
            merge_requests(&*store)?,
            given,
            format!("the requests after {what}")
        );
        Ok(())
    };
    let asked = merge_requested_event(MERGE_LAUNCH, 1, FIRST_HEAD, &first.at);
    reads(asked, &[&first], "request 1")?;
    first.open = false;
    first.statuses.push(blocked.clone());
    reads(blocked.event(MERGE_LAUNCH, 1), &[&first], "its blocked")?;
    first.open = true;
    first.head = Some(SECOND_HEAD.into());
    first.at = "2026-12-27T10:02:00Z".into();
    let again = merge_requested_event(MERGE_LAUNCH, 1, SECOND_HEAD, &first.at);
    reads(again, &[&first], "request 1 again")?;
    first.open = false;
    first.statuses.push(queued.clone());
    reads(queued.event(MERGE_LAUNCH, 1), &[&first], "its queued")?;
    first.open = true;
    first.canceled = true;
    first.at = "2026-12-27T10:04:00Z".into();
    let cancel = merge_cancel_requested_event(MERGE_LAUNCH, 1, &first.at);
    reads(cancel, &[&first], "its cancel")?;
    let second = MergeRequestFacts {
        launch: MERGE_LAUNCH.into(),
        request_number: 2,
        head: None,
        at: "2026-12-27T10:05:00Z".into(),
        canceled: true,
        open: true,
        statuses: vec![],
    };
    let cancel = merge_cancel_requested_event(MERGE_LAUNCH, 2, &second.at);
    reads(cancel, &[&first, &second], "a cancel of request 2")
}

/// seam-contracts' "A repeated and a stray status"
/// (every-act-of-flume-is-safe-to-repeat).
fn a_status_of_a_merge_request_is_taken_once<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let store = harness.seam();
    let queued = |at: &str| merge_status(MergeStatusWord::Queued, at).event(MERGE_LAUNCH, 1);
    let commits = [
        (
            merge_requested_event(MERGE_LAUNCH, 1, FIRST_HEAD, "2026-12-27T10:00:00Z"),
            1,
            "request 1",
        ),
        (queued("2026-12-27T10:01:00Z"), 1, "its queued"),
        (queued("2026-12-27T10:02:00Z"), 0, "its queued again"),
        (
            merge_status(MergeStatusWord::Canceled, "2026-12-27T10:03:00Z").event(MERGE_LAUNCH, 1),
            1,
            "its canceled",
        ),
        (queued("2026-12-27T10:04:00Z"), 0, "a late queued"),
    ];
    for (event, taken, what) in commits {
        ensure_eq!(
            store.commit(&[event])?,
            taken,
            format!("the events {what} took")
        );
    }
    let stray = merge_status(MergeStatusWord::Queued, "2026-12-27T10:05:00Z");
    let refused = store
        .commit(&[stray.event(MERGE_LAUNCH, 9)])
        .err()
        .ok_or("a status of a request nobody made was taken")?;
    ensure!(
        refused.contains(MERGE_LAUNCH) && refused.contains('9'),
        "the refusal names not the launch and the number: {refused}"
    );
    let held = merge_requests(&*store)?;
    let words: Vec<(i64, Vec<&str>)> = held
        .iter()
        .map(|held| {
            let statuses = held.statuses.iter().map(|one| one.status.word());
            (held.request_number, statuses.collect())
        })
        .collect();
    ensure_eq!(
        words,
        vec![(1, vec!["queued", "canceled"])],
        "the statuses that the store took"
    );
    Ok(())
}

/// The place's wait for room of its stage `stage`, begun at `began_at`, and
/// ended at `ended_at` where it ended.
fn wait(stage: &str, began_at: &str, ended_at: Option<&str>) -> RoomWaitFacts {
    RoomWaitFacts {
        stage: stage.into(),
        began_at: began_at.into(),
        ended_at: ended_at.map(str::to_string),
    }
}

/// drive-stores' "Each committed twice": a launch of version 3 at priority
/// 5, a wait's begin of its code stage twice at two times, its end twice,
/// a change to priority 5, and a change to 7 twice, each committed alone:
/// the store takes the launch, the first begin, the first end and the
/// first change to 7 alone (every-act-of-flume-is-safe-to-repeat).
fn a_wait_and_a_priority_committed_twice<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let store = harness.seam();
    let mut held = place(PLACE, "fix/store-drives");
    let commits = [
        (launch_of(&held), 1, "the launch"),
        (
            held.wait_began_event("code", "2026-12-08T09:17:00Z"),
            1,
            "the wait's begin",
        ),
        (
            held.wait_began_event("code", "2026-12-08T09:18:00Z"),
            0,
            "the wait's begin again, at a later time",
        ),
        (
            held.wait_ended_event("code", "2026-12-08T09:20:00Z"),
            1,
            "the wait's end",
        ),
        (
            held.wait_ended_event("code", "2026-12-08T09:21:00Z"),
            0,
            "the wait's end again",
        ),
        (
            held.priority_changed_event(5, "2026-12-08T09:22:00Z"),
            0,
            "a change to the priority the place holds",
        ),
        (
            held.priority_changed_event(7, "2026-12-08T09:23:00Z"),
            1,
            "a change to priority 7",
        ),
        (
            held.priority_changed_event(7, "2026-12-08T09:24:00Z"),
            0,
            "a change to priority 7 again",
        ),
    ];
    for (event, taken, what) in commits {
        ensure_eq!(
            store.commit(&[event])?,
            taken,
            format!("the events {what} took")
        );
    }
    held.priority = Some(7);
    held.waits = vec![wait(
        "code",
        "2026-12-08T09:17:00Z",
        Some("2026-12-08T09:20:00Z"),
    )];
    ensure_eq!(
        places(&*store)?,
        vec![held],
        "the place with its one wait and its priority 7"
    );
    Ok(())
}

/// drive-stores' "A wait of no place and of an ended place": a wait's
/// begin of a place the store does not hold is refused, naming the place,
/// and so is a batch of a held place's end and a wait's begin after it,
/// of which the store takes nothing.
fn a_wait_of_no_place_and_of_an_ended_place<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let store = harness.seam();
    let unheld = place(OTHER, "fix/other");
    let refused = store
        .commit(&[unheld.wait_began_event("code", "2026-12-08T09:17:00Z")])
        .err()
        .ok_or("a wait of a place the store does not hold was taken")?;
    ensure!(
        refused.contains(OTHER),
        "the refusal names not the place: {refused}"
    );
    let launched = place(PLACE, "fix/store-drives");
    store.commit(&[launch_of(&launched)])?;
    let dropped = ended(launched.clone(), "dropped", "2026-12-08T09:30:00Z");
    let refused = store
        .commit(&[
            end_of(&dropped)?,
            dropped.wait_began_event("code", "2026-12-08T09:31:00Z"),
        ])
        .err()
        .ok_or("a wait of an ended place was taken")?;
    ensure!(
        refused.contains(PLACE),
        "the refusal names not the place: {refused}"
    );
    ensure_eq!(
        places(&*store)?,
        vec![launched],
        "the launched place with no end and no wait"
    );
    Ok(())
}

/// drive-stores' "Two waits and an end": a place's end ends each of its
/// waits that stands open at the end's time, and leaves a wait that ended
/// before it at its own end's time
/// (flumes-store-records-each-wait-for-room-and-each-priority).
fn two_waits_and_an_end<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let store = harness.seam();
    let launched = place(PLACE, "fix/store-drives");
    let dropped = ended(launched.clone(), "dropped", "2026-12-08T09:30:00Z");
    ensure_eq!(
        store.commit(&[
            launch_of(&launched),
            launched.wait_began_event("code", "2026-12-08T09:17:00Z"),
            launched.wait_began_event("verify", "2026-12-08T09:18:00Z"),
            launched.wait_ended_event("code", "2026-12-08T09:20:00Z"),
            end_of(&dropped)?,
        ])?,
        5,
        "the events the commit took"
    );
    let mut held = dropped;
    held.waits = vec![
        wait("code", "2026-12-08T09:17:00Z", Some("2026-12-08T09:20:00Z")),
        wait(
            "verify",
            "2026-12-08T09:18:00Z",
            Some("2026-12-08T09:30:00Z"),
        ),
    ];
    ensure_eq!(
        places(&*store)?,
        vec![held],
        "the place ended, each of its waits ended"
    );
    Ok(())
}

/// A delivery event of version 4 holding `event`.
fn delivery_event(event: weir_delivery::Event) -> Result<Event, String> {
    event_of_delivery(&event)
}

/// The delivery under `key` for `ops` and `boomdrive`, recorded at `at`.
fn a_delivery(key: &str, at: &str) -> Result<Event, String> {
    match weir_delivery::record(&[], key, "an end", &["ops", "boomdrive"], at, 604_800)
        .map_err(|refusal| refusal.to_string())?
    {
        weir_delivery::Recorded::Add(delivery) => delivery_event(delivery.into()),
        weir_delivery::Recorded::Held { .. } => Err("a first record held its key".into()),
    }
}

/// drive-store-profile's "Delivery events of a store of local" and
/// seam-contracts' "The drive store's delivery events over the fake and
/// the profile": the store gives its delivery events after a number, each
/// with its number in its settled order, the numbers rising, and no event
/// of another version (a-reader-keeps-its-own-position).
fn delivery_events_after_a_number<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let store = harness.seam();
    store.commit(&[launch_of(&place(PLACE, "fix/store-drives"))])?;
    let first = "fix--store-drives/0a1b2c3d/stage/code/1/delivered";
    let second = "fix--store-drives/0a1b2c3d/submission/1/landed";
    store.commit(&[a_delivery(first, "2026-11-30T09:40:00Z")?])?;
    store.commit(&[
        a_delivery(second, "2026-11-30T09:50:00Z")?,
        delivery_event(
            weir_delivery::Handover {
                key: weir_delivery::Key::parse(second).map_err(|why| why.to_string())?,
                reader: weir_delivery::Reader::parse("ops").map_err(|why| why.to_string())?,
                by: weir_delivery::Way::parse("notice").map_err(|why| why.to_string())?,
                at: weir_delivery::Time::parse("2026-11-30T09:51:00Z", "at")
                    .map_err(|why| why.to_string())?,
            }
            .into(),
        )?,
    ])?;
    let read = store.deliveries(0)?.events;
    let names: Vec<&str> = read.iter().map(|numbered| numbered.event.name()).collect();
    ensure_eq!(
        names,
        vec!["Delivery", "Delivery", "Handover"],
        "the delivery events read after 0"
    );
    let numbers: Vec<u64> = read.iter().map(|numbered| numbered.number.get()).collect();
    ensure!(
        numbers.windows(2).all(|pair| pair[0] < pair[1]),
        "the numbers do not rise: {numbers:?}"
    );
    let after = store.deliveries(numbers[0])?.events;
    ensure_eq!(
        after
            .iter()
            .map(|numbered| (numbered.number.get(), numbered.event.name()))
            .collect::<Vec<_>>(),
        vec![(numbers[1], "Delivery"), (numbers[2], "Handover")],
        "the delivery events read after the first delivery's number"
    );
    match &after[0].event {
        weir_delivery::Event::Delivery(delivery) => {
            ensure_eq!(delivery.key().as_str(), second, "the second delivery's key")
        }
        other => return Err(format!("the second event read: {other:?}")),
    }
    Ok(())
}

/// seam-contracts' "The drive store's launch and end events over the fake
/// and the profile": the store gives the launches and ends that its settled
/// order holds after a number, each with its number there, the numbers
/// rising, and no run and no delivery (a-reader-keeps-its-own-position).
fn launch_and_end_events_after_a_number<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let store = harness.seam();
    let first = place(PLACE, "fix/store-drives");
    let second = place(OTHER, "fix/other-drives");
    let started = run(first.clone(), RUN, &[]);
    let dropped = ended(started.clone(), "dropped", "2026-11-30T09:50:00Z");
    store.commit(&[launch_of(&first)])?;
    store.commit(&runs_of(&started))?;
    store.commit(&[a_delivery(
        "fix--store-drives/0a1b2c3d/stage/code/1/delivered",
        "2026-11-30T09:40:00Z",
    )?])?;
    store.commit(&[end_of(&dropped)?])?;
    store.commit(&[launch_of(&second)])?;
    let read = store.launches(0)?;
    let events: Vec<Event> = read.iter().map(|numbered| numbered.event.clone()).collect();
    ensure_eq!(
        events,
        vec![launch_of(&first), end_of(&dropped)?, launch_of(&second)],
        "the launch and end events read after 0"
    );
    let numbers: Vec<u64> = read.iter().map(|numbered| numbered.number).collect();
    ensure!(
        numbers.windows(2).all(|pair| pair[0] < pair[1]),
        "the numbers do not rise: {numbers:?}"
    );
    ensure_eq!(
        store.launches(numbers[1])?,
        vec![NumberedEvent {
            number: numbers[2],
            event: launch_of(&second),
        }],
        "the launch and end events read after the end's number"
    );
    Ok(())
}

/// seam-contracts' "The drive store gives its host's delivery events after
/// a number": one read gives every delivery event past the number, however
/// many the store holds, never a first page of them, so a reader that reads
/// once, as a command's confirm does, finds a delivery recorded after many
/// others (a-reader-keeps-its-own-position).
fn every_delivery_event_after_a_number<H: DriveStoreHarness>(harness: &H) -> Outcome {
    const COUNT: usize = 250;
    const AFTER: usize = 120;
    let store = harness.seam();
    store.commit(&[launch_of(&place(PLACE, "fix/store-drives"))])?;
    let keys: Vec<String> = (1..=COUNT)
        .map(|at| format!("fix--store-drives/0a1b2c3d/stage/code/{at}/delivered"))
        .collect();
    let deliveries = keys
        .iter()
        .map(|key| a_delivery(key, "2026-11-30T09:40:00Z"))
        .collect::<Result<Vec<_>, _>>()?;
    store.commit(&deliveries)?;
    let read = store.deliveries(0)?.events;
    let read_keys: Vec<&str> = read
        .iter()
        .filter_map(|numbered| match &numbered.event {
            weir_delivery::Event::Delivery(delivery) => Some(delivery.key().as_str()),
            _ => None,
        })
        .collect();
    ensure_eq!(
        read_keys.len(),
        COUNT,
        "how many delivery events one read after 0 gives"
    );
    ensure!(
        read_keys.iter().zip(&keys).all(|(read, key)| read == key),
        "the delivery events read after 0 are not those committed, in order"
    );
    let numbers: Vec<u64> = read.iter().map(|numbered| numbered.number.get()).collect();
    ensure!(
        numbers.windows(2).all(|pair| pair[0] < pair[1]),
        "the numbers do not rise: {numbers:?}"
    );
    let after = store.deliveries(numbers[AFTER - 1])?.events;
    ensure_eq!(
        after
            .iter()
            .map(|numbered| numbered.number.get())
            .collect::<Vec<_>>(),
        numbers[AFTER..].to_vec(),
        "the delivery events read after the 120th's number"
    );
    Ok(())
}

/// deliveries' "The pack over the fakes' store" and "The pack over the
/// state directory": flume's store of deliveries over a fresh drive store
/// per case passes every delivery case of weir's pack (weir 87, 112, 113).
fn the_pack_over_the_drive_store<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let verdicts = weir_pack::conform_deliveries(&weir_pack::Pack::embedded(), || {
        flume_core::deliveries::DriveDeliveries::new(harness.fresh())
    });
    ensure!(!verdicts.is_empty(), "weir's pack ran no delivery case");
    let failed: Vec<String> = verdicts
        .into_iter()
        .filter_map(|(case, verdict)| {
            verdict
                .err()
                .map(|why| format!("{case}: {}", why.join("; ")))
        })
        .collect();
    ensure!(
        failed.is_empty(),
        "cases of weir's pack failed: {}",
        failed.join(" | ")
    );
    Ok(())
}
