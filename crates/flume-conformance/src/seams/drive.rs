//! The drive store seam's scenarios
//! (each-tool-keeps-its-own-store-for-each-drive;
//! each-place-is-a-state-machine-built-from-its-events): a commit read
//! back, a commit refused whole, a place launched twice, a place removed
//! with its events kept, a side effect open, a place's events in order, an
//! event its schema refuses, and the store read back after it is opened
//! again. Each place's state is the one fold of its events, so each
//! scenario cites the clauses of a place's held state.

use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_seams::*;
use serde_json::{json, Map, Value};
use std::sync::Arc;

pub trait DriveStoreHarness {
    /// The store as it stands open now.
    fn seam(&self) -> Arc<dyn DriveStore>;

    /// Makes the store refuse every commit, or take them again where
    /// `refuse` is false; whether the harness can make it refuse.
    fn refuse_commits(&self, refuse: bool) -> bool;

    /// Closes the store and opens it again over what it holds.
    fn open_again(&self);
}

const PLACE: &str = "0af7651916cd43dd8448eb211c80319c";
const OTHER: &str = "4bf92f3577b34da6a3ce929d0e0e4736";

/// When the place was launched.
const LAUNCHED: Seconds = 1_764_494_100;

/// The event `name` of the place `place` at `at`, its own facts `own`.
fn event(name: &str, place: &str, at: Seconds, own: Value) -> Event {
    let own = match own {
        Value::Object(own) => own,
        _ => Map::new(),
    };
    place_event(name, place, at, own).expect("an event of the scenarios")
}

/// The launch's request of the place `place`, its mark `mark`: the first
/// example of `LaunchAsked`, its trace the place's.
pub fn launched(place: &str, mark: Option<&str>) -> Event {
    let mut json = flume_events::schema::examples("v1.LaunchAsked")[0].clone();
    json["place"] = json!(place);
    json["trace"]["trace"] = json!(place);
    json["record"]["mark"] = json!(mark);
    json["record"]["location"] = json!(digest_of(place.as_bytes()));
    Event::read("v1.LaunchAsked", json).expect("the launch's request")
}

/// The make of the place `place` begun.
pub fn make_begun(place: &str) -> Event {
    event(
        "v1.EffectBegun",
        place,
        LAUNCHED + 1,
        json!({"effect": {"act": "make", "key": "make/1"}}),
    )
}

/// The place `place` made, live.
pub fn made(place: &str) -> Event {
    event(
        "v1.PlaceMade",
        place,
        LAUNCHED + 2,
        json!({"effect": "make/1"}),
    )
}

/// The place `place`'s removal.
fn removed(place: &str) -> Event {
    event("v1.PlaceRemoved", place, LAUNCHED + 100, json!({}))
}

/// An answer to the place's stop-short whose words are `words`.
fn answered(place: &str, words: &str) -> Event {
    event(
        "v1.AnswerGiven",
        place,
        LAUNCHED + 3,
        json!({
            "request": format!("{:032x}", 7),
            "question": "stage/code/1/ended-short",
            "words": words,
            "by": "ops",
        }),
    )
}

fn places(store: &dyn DriveStore) -> Result<Vec<HeldState>, String> {
    store
        .places()
        .map_err(|why| format!("the store's places could not be read: {why}"))
}

fn events(store: &dyn DriveStore, place: &str) -> Result<Vec<Event>, String> {
    store
        .events(place)
        .map_err(|why| format!("the place's events could not be read: {why}"))
}

fn place(store: &dyn DriveStore, place: &str) -> Result<Option<HeldState>, String> {
    store
        .place(place)
        .map_err(|why| format!("the place could not be read: {why}"))
}

// ---- the drive store seam: a profile unit appends its own scenarios at the list's end ----

pub fn scenarios<H: DriveStoreHarness>() -> Vec<Scenario<H>> {
    vec![
        Scenario {
            name: "drive store: a commit read back",
            cites: &["102", "103"],
            run: a_commit_read_back::<H>,
        },
        Scenario {
            name: "drive store: a commit refused is refused whole",
            cites: &["102", "103"],
            run: a_commit_refused_whole::<H>,
        },
        Scenario {
            name: "drive store: a place launched twice is one place, as its first request made it",
            cites: &["102", "103"],
            run: a_place_launched_twice::<H>,
        },
        Scenario {
            name: "drive store: a place removed is gone from its state, its events kept",
            cites: &["62", "102", "103"],
            run: a_place_removed::<H>,
        },
        Scenario {
            name: "drive store: a request found by its id, its place removed, and none for an id no event holds",
            cites: &["102", "103"],
            run: a_request_found_by_its_id::<H>,
        },
        Scenario {
            name: "drive store: a side effect open until its outcome",
            cites: &["74", "75", "103"],
            run: a_side_effect_open::<H>,
        },
        Scenario {
            name: "drive store: a place's events in the order committed",
            cites: &["102", "103"],
            run: a_places_events_in_order::<H>,
        },
        Scenario {
            name: "drive store: an event its schema refuses refuses its commit whole, before the store takes it",
            cites: &["102", "103"],
            run: an_event_its_schema_refuses::<H>,
        },
        Scenario {
            name: "drive store: a store opened again gives its places and their events",
            cites: &["77", "102", "103"],
            run: opened_again::<H>,
        },
    ]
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
        Vec::<HeldState>::new(),
        "a new store's places"
    );
    let commit = [launched(PLACE, None), make_begun(PLACE), made(PLACE)];
    store.commit(&commit)?;
    let read = place(&*store, PLACE)?.ok_or("the store gives no place")?;
    ensure_eq!(read.phase, Phase::Live, "the place's phase");
    ensure_eq!(
        Some(read.clone()),
        HeldState::of(&commit),
        "the place's state"
    );
    ensure_eq!(places(&*store)?, vec![read.clone()], "the places");
    ensure_eq!(
        events(&*store, PLACE)?,
        commit.to_vec(),
        "the place's events"
    );
    ensure_eq!(
        store
            .at(&read.place.location_digest)
            .map_err(|why| format!("the place at its location: {why}"))?,
        Some(PLACE.to_string()),
        "the place at its location"
    );
    Ok(())
}

fn a_commit_refused_whole<H: DriveStoreHarness>(harness: &H) -> Outcome {
    harness.seam().commit(&[launched(PLACE, None)])?;
    if !harness.refuse_commits(true) {
        return Ok(());
    }
    let refused = harness
        .seam()
        .commit(&[make_begun(PLACE), launched(OTHER, None)]);
    harness.refuse_commits(false);
    match refused {
        Ok(()) => return Err("a commit the harness made refused was taken".into()),
        Err(words) => ensure!(!words.trim().is_empty(), "the refusal gives no words"),
    }
    let store = harness.seam();
    ensure_eq!(
        events(&*store, PLACE)?,
        vec![launched(PLACE, None)],
        "the place's events once the store takes commits again"
    );
    ensure_eq!(events(&*store, OTHER)?, vec![], "the other's events");
    ensure_eq!(
        place(&*store, PLACE)?,
        HeldState::of(&[launched(PLACE, None)]),
        "the place's state"
    );
    Ok(())
}

fn a_place_launched_twice<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let store = harness.seam();
    store.commit(&[launched(PLACE, Some("F0"))])?;
    store.commit(&[launched(PLACE, Some("F1"))])?;
    let read = places(&*store)?;
    ensure_eq!(read.len(), 1, "the places of one place launched twice");
    ensure_eq!(
        read[0].place.mark.as_deref(),
        Some("F0"),
        "the place as its first request made it"
    );
    Ok(())
}

fn a_place_removed<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let store = harness.seam();
    store.commit(&[launched(OTHER, None), launched(PLACE, None)])?;
    store.commit(&[removed(PLACE)])?;
    ensure_eq!(place(&*store, PLACE)?, None, "the removed place's state");
    ensure_eq!(
        places(&*store)?
            .iter()
            .filter_map(|held| held.store_id().map(str::to_string))
            .collect::<Vec<_>>(),
        vec![OTHER.to_string()],
        "the places once one is removed"
    );
    ensure_eq!(
        events(&*store, PLACE)?,
        vec![launched(PLACE, None), removed(PLACE)],
        "the removed place's events, kept"
    );
    Ok(())
}

fn a_request_found_by_its_id<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let store = harness.seam();
    let launch = launched(PLACE, None);
    let request = launch.json()["request"]
        .as_str()
        .ok_or("the launch's request names no id")?
        .to_string();
    store.commit(&[launch])?;
    store.commit(&[removed(PLACE)])?;
    ensure_eq!(
        store.asked(&request)?,
        Some(PLACE.to_string()),
        "the place whose events hold the request, removed"
    );
    ensure_eq!(
        store.asked(&"f".repeat(32))?,
        None,
        "the place of a request no event holds"
    );
    Ok(())
}

fn a_side_effect_open<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let store = harness.seam();
    store.commit(&[launched(PLACE, None), make_begun(PLACE)])?;
    let open = place(&*store, PLACE)?.ok_or("the store gives no place")?;
    ensure_eq!(
        open.effects.keys().cloned().collect::<Vec<_>>(),
        vec!["make/1".to_string()],
        "the effects open once the make began"
    );
    ensure_eq!(
        open.effects["make/1"].act,
        EffectAct::Make,
        "the effect open"
    );
    store.commit(&[made(PLACE)])?;
    let ended = place(&*store, PLACE)?.ok_or("the store gives no place")?;
    ensure!(
        ended.effects.is_empty(),
        "an effect open once its outcome is committed: {:?}",
        ended.effects
    );
    Ok(())
}

fn a_places_events_in_order<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let store = harness.seam();
    store.commit(&[launched(PLACE, None)])?;
    store.commit(&[launched(OTHER, None), make_begun(PLACE)])?;
    store.commit(&[made(PLACE), make_begun(OTHER)])?;
    ensure_eq!(
        events(&*store, PLACE)?,
        vec![launched(PLACE, None), make_begun(PLACE), made(PLACE)],
        "the place's events in the order committed"
    );
    ensure_eq!(
        events(&*store, OTHER)?,
        vec![launched(OTHER, None), make_begun(OTHER)],
        "the other's events in the order committed"
    );
    Ok(())
}

fn an_event_its_schema_refuses<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let store = harness.seam();
    // An answer's words past the 100000 characters its schema allows.
    let refused = store
        .commit(&[launched(PLACE, None), answered(PLACE, &"w".repeat(100_001))])
        .err()
        .ok_or("a commit with words past their schema's limit was taken")?;
    ensure!(
        refused.contains("v1.AnswerGiven") && refused.contains("/words"),
        "the refusal names not the event and where it fails: {refused}"
    );
    ensure_eq!(
        places(&*store)?,
        Vec::<HeldState>::new(),
        "the places once the commit is refused"
    );
    store.commit(&[launched(PLACE, None), answered(PLACE, "both")])?;
    ensure_eq!(
        events(&*store, PLACE)?.len(),
        2,
        "the place's events once a commit its schema takes is made"
    );
    Ok(())
}

fn opened_again<H: DriveStoreHarness>(harness: &H) -> Outcome {
    // The places committed out of the order of their ids, so the store
    // gives them in that order of its own.
    harness.seam().commit(&[
        launched(OTHER, Some("F1")),
        launched(PLACE, None),
        make_begun(PLACE),
        made(PLACE),
    ])?;
    let before = places(&*harness.seam())?;
    let before_events = events(&*harness.seam(), PLACE)?;
    harness.open_again();
    let store = harness.seam();
    let after = places(&*store)?;
    ensure_eq!(after, before, "the places once the store is opened again");
    ensure_eq!(
        after
            .iter()
            .filter_map(HeldState::store_id)
            .collect::<Vec<_>>(),
        vec![PLACE, OTHER],
        "the places in order of their ids"
    );
    ensure_eq!(
        events(&*store, PLACE)?,
        before_events,
        "the place's events once the store is opened again"
    );
    Ok(())
}
