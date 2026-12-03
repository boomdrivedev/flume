//! The drive store seam's scenarios
//! (each-tool-keeps-its-own-store-for-each-drive): what a commit gives
//! back through `places` and `place`, a commit refused whole, an event its
//! schema refuses, a launch and an end committed twice, an end that
//! contradicts the store's, and the places read back after the store is
//! opened again. A place's facts in the store are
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

/// A place on the branch `branch`, as its launch gives it.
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
            at: "2026-11-30T09:15:00Z".into(),
        },
    )
}

/// The place ended with `word`, at `at`.
fn ended(mut place: PlaceFacts, word: &str, at: &str) -> PlaceFacts {
    place.ended = Some(EndedFacts {
        word: word.into(),
        commit: None,
        at: at.into(),
    });
    place
}

/// The place with its code stage begun, once started.
fn begun(mut place: PlaceFacts) -> PlaceFacts {
    place.stages.push(StageFacts {
        name: "code".into(),
        state: "begun".into(),
        starts: 1,
        since: None,
    });
    place
}

/// The end the place's facts hold, as `PlaceEnded`.
fn end_of(place: &PlaceFacts) -> Result<Event, String> {
    place
        .ended_event()
        .ok_or_else(|| format!("the place {} holds no end", place.id))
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
            name: "drive store: a commit read back through places, and each place through place",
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
            name: "drive store: a done after a drop is refused, naming the place, and nothing of its batch is taken",
            cites: &["102", "103"],
            run: a_done_after_a_drop::<H>,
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
    let launched = place(PLACE, "fix/store-drives");
    let started = begun(launched.clone());
    let taken = store.commit(&[launched.launched_event(), started.stage_event(0)])?;
    ensure_eq!(taken, 2, "the events the commit took");
    let other = ended(place(OTHER, "fix/other"), "dropped", "2026-11-30T09:20:00Z");
    store.commit(&[other.launched_event(), end_of(&other)?])?;
    ensure_eq!(
        places(&*store)?,
        vec![started.clone(), other.clone()],
        "the places after the commits"
    );
    for held in [started, other] {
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
    Ok(())
}

fn a_commit_refused_whole<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let launched = place(PLACE, "fix/store-drives");
    harness.seam().commit(&[launched.launched_event()])?;
    if !harness.refuse_commits(true) {
        return Ok(());
    }
    let started = begun(launched.clone());
    let other = place(OTHER, "fix/other");
    let refused = harness
        .seam()
        .commit(&[started.stage_event(0), other.launched_event()]);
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

fn a_launch_and_an_end_committed_twice<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let store = harness.seam();
    let first = ended(
        place(PLACE, "fix/store-drives"),
        "dropped",
        "2026-11-30T09:55:00Z",
    );
    ensure_eq!(
        store.commit(&[first.launched_event(), end_of(&first)?])?,
        2,
        "the events the first commit took"
    );
    // The same facts again, each at another time, are repeats.
    let mut again = ended(first.clone(), "dropped", "2026-11-30T10:05:00Z");
    again.launch.at = "2026-11-30T09:16:00Z".into();
    ensure_eq!(
        store.commit(&[again.launched_event()])?,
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

fn a_done_after_a_drop<H: DriveStoreHarness>(harness: &H) -> Outcome {
    let store = harness.seam();
    let dropped = ended(
        place(PLACE, "fix/store-drives"),
        "dropped",
        "2026-11-30T09:55:00Z",
    );
    store.commit(&[dropped.launched_event(), end_of(&dropped)?])?;
    let other = place(OTHER, "fix/other");
    let done = ended(dropped.clone(), "done", "2026-11-30T10:00:00Z");
    let refused = store
        .commit(&[other.launched_event(), end_of(&done)?])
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
    let first = begun(place(PLACE, "fix/store-drives"));
    let second = ended(place(OTHER, "fix/other"), "landed", "2026-11-30T09:50:00Z");
    harness.seam().commit(&[
        first.launched_event(),
        first.stage_event(0),
        second.launched_event(),
        end_of(&second)?,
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
