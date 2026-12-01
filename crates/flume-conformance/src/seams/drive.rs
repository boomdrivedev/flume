//! The drive store seam's scenarios
//! (each-tool-keeps-its-own-store-for-each-drive): what a commit gives
//! back through `places`, a commit refused whole, an event its schema
//! refuses, a place launched twice, a place removed, and the places read
//! back after the store is opened again. A place's facts in the store are
//! its held state's, so each scenario cites the clauses of a place's held
//! state.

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
}

const PLACE: &str = "0af7651916cd43dd8448eb211c80319c";
const OTHER: &str = "4bf92f3577b34da6a3ce929d0e0e4736";

/// A place of a simple kind with two stages, as its launch gives it.
fn place(id: &str, mark: Option<&str>) -> PlaceFacts {
    PlaceFacts::launched(
        id,
        None,
        LaunchFacts {
            name: "store-drives".into(),
            kind: "fix".into(),
            version: 2,
            identity: Some("flume/fix@2".into()),
            repository: Some("madswan/atlas".into()),
            branch: "fix/store-drives".into(),
            base: "main".into(),
            lands: true,
            stream: "default".into(),
            mark: mark.map(str::to_string),
            stages: vec!["code".into(), "review".into()],
            launched_at: Some("2026-11-30T09:15:00Z".into()),
        },
    )
}

/// The place with its code stage begun, once started.
fn begun(mut place: PlaceFacts) -> PlaceFacts {
    place.stages[0].state = "begun".into();
    place.stages[0].starts = 1;
    place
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
            name: "drive store: a commit read back through places",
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
            name: "drive store: a place launched twice is one place with the second's facts",
            cites: &["102", "103"],
            run: a_place_launched_twice::<H>,
        },
        Scenario {
            name: "drive store: a place removed is gone from places",
            cites: &["102", "103"],
            run: a_place_removed::<H>,
        },
        Scenario {
            name: "drive store: a store opened again gives the places its events made",
            cites: &["102", "103"],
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
        Vec::<PlaceFacts>::new(),
        "a new store's places"
    );
    let launched = place(PLACE, None);
    let started = begun(launched.clone());
    store.commit(&[launched.launched_event(), started.stage_event(0)])?;
    ensure_eq!(
        places(&*store)?,
        vec![started],
        "the places after the commit"
    );
    Ok(())
}

fn a_commit_refused_whole<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let launched = place(PLACE, None);
    harness.seam().commit(&[launched.launched_event()])?;
    if !harness.refuse_commits(true) {
        return Ok(());
    }
    let started = begun(launched.clone());
    let other = place(OTHER, None);
    let refused = harness
        .seam()
        .commit(&[started.stage_event(0), other.launched_event()]);
    harness.refuse_commits(false);
    match refused {
        Ok(()) => return Err("a commit the harness made refused was taken".into()),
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
    let launched = place(PLACE, None);
    // A question's words past the 8000 characters its schema allows.
    let asked = launched.asked_event(&QuestionFacts {
        key: "code#1".into(),
        stage: Some("code".into()),
        words: Some("w".repeat(8001)),
        addressee: None,
        answer: None,
    });
    let refused = store
        .commit(&[launched.launched_event(), asked])
        .err()
        .ok_or("a commit with words past their schema's limit was taken")?;
    ensure!(
        refused.contains("v1.QuestionAsked") && refused.contains("/words"),
        "the refusal names not the event and where it fails: {refused}"
    );
    ensure_eq!(
        places(&*store)?,
        Vec::<PlaceFacts>::new(),
        "the places once the commit is refused"
    );
    store.commit(&[launched.launched_event()])?;
    ensure_eq!(
        places(&*store)?,
        vec![launched],
        "the places once a commit its schema takes is made"
    );
    Ok(())
}

fn a_place_launched_twice<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let store = harness.seam();
    let first = place(PLACE, Some("F0"));
    let second = place(PLACE, Some("F1"));
    store.commit(&[first.launched_event()])?;
    store.commit(&[second.launched_event()])?;
    ensure_eq!(places(&*store)?, vec![second], "the place launched twice");
    Ok(())
}

fn a_place_removed<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let store = harness.seam();
    let kept = place(OTHER, None);
    let removed = place(PLACE, None);
    store.commit(&[kept.launched_event(), removed.launched_event()])?;
    store.commit(&[removed.removed_event("2026-11-30T11:00:00Z")])?;
    ensure_eq!(
        places(&*store)?,
        vec![kept],
        "the places once one is removed"
    );
    Ok(())
}

fn opened_again<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let mut first = begun(place(PLACE, None));
    first.phase = "live".into();
    let second = place(OTHER, Some("F1"));
    harness.seam().commit(&[
        first.launched_event(),
        first.phase_event(),
        first.stage_event(0),
        second.launched_event(),
    ])?;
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
