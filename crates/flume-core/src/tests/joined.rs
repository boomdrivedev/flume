//! The places that the core reads and writes, over the fakes: each fact of a
//! place reads back from the events that its write made, in the process that
//! wrote it and in one that starts after it.

use super::*;
use crate::kept::Kept as Stores;
use crate::telemetry::tests::held;
use flume_fakes::{FakeDriveStores, FakeHost, FakeStore};

fn stores() -> (Stores, Arc<FakeDriveStores>) {
    let drives = Arc::new(FakeDriveStores::default());
    let host = Arc::new(FakeHost::default());
    (
        Stores::new(FakeStore::default(), drives.clone(), host),
        drives,
    )
}

/// The place before its stage's first start, with that start begun, with its
/// work dropped, and with that start begun and two amendments kept.
fn states() -> [HeldState; 4] {
    let mut begun = held();
    begun.stages[0].state = StageState::Begun;
    begun.stages[0].starts = 1;
    begun.stages[0].start = Some(crate::telemetry::tests::start(1, 1_000_000));
    let mut dropped = begun.clone();
    dropped.ends = vec![EndHeld {
        of: EndOf::Over {
            over: Over::Dropped,
            words: None,
            head: None,
        },
        read_at: 1_000_000,
        delivery_recorded: false,
        answer: None,
        claim: None,
    }];
    dropped.phase = Phase::Over {
        over: Over::Dropped,
        kept: None,
    };
    let mut amended = begun.clone();
    let of = |digit: &str, follows: Option<String>, receipt| AmendmentHeld {
        amendment: Amendment {
            id: digit.repeat(32),
            follows,
            made_by: None,
            claims: vec![AmendedClaim {
                claim: "a-lock-is-one-files@5ae0c91b7d24".into(),
                replaces: "a-lock-is-one-files@4f0d6b7c8a91".into(),
            }],
            words: format!("Lock the file {digit}."),
            change: "Take the lock on the file.".into(),
        },
        kept_at: 1_000_000,
        queued: false,
        receipts: vec![receipt],
    };
    let by = |by| AmendmentReceipt {
        stage: begun.stages[0].name.clone(),
        start: 1,
        by,
        at: 1_000_000,
    };
    amended.amendments = vec![
        of("a", None, by(AmendmentBy::Prompt)),
        of("b", Some("a".repeat(32)), by(AmendmentBy::Message)),
    ];
    [held(), begun, dropped, amended]
}

/// A place whose first stage's agent has begun, without an amendment and with
/// two.
fn at_work() -> [HeldState; 2] {
    let [_, begun, _, amended] = states();
    [begun, amended]
}

/// The differences between two states, each fact by its path.
fn differences(one: &HeldState, other: &HeldState) -> Vec<String> {
    changes::differences(one, other)
}

#[test]
fn a_place_reads_back_from_its_events() {
    for state in states() {
        let (stores, _) = stores();
        stores.put(&state.place.id.clone(), state.clone());
        let written = stores.held(&state.place.id).expect("the place");
        assert_eq!(written.phase, state.phase);
        assert_eq!(written.stages[0].state, state.stages[0].state);
        assert_eq!(written.place.brief, state.place.brief);
        assert_eq!(written.amendments, state.amendments);
    }
}

#[test]
fn a_place_reads_the_same_after_flume_host_starts_again() {
    // What a fresh process reads of a place is what its events say: it
    // differs from the state that was written in the facts alone that no
    // event says.
    for state in states() {
        let (stores, _) = stores();
        stores.put(&state.place.id.clone(), state.clone());
        let state = stores.held(&state.place.id).expect("the place");
        stores.restart();
        let mut read = stores.held(&state.place.id).expect("the place");
        changes::unsaid(&state, &mut read);
        assert_eq!(differences(&read, &state), Vec::<String>::new());
    }
}

#[test]
fn a_store_that_cannot_be_read_gives_no_place_and_names_its_drive() {
    let (stores, drives) = stores();
    let state = held();
    stores.put(&state.place.id.clone(), state.clone());
    assert_eq!(stores.places(), vec![state.place.id.clone()]);
    drives.local().unreadable(Some("shut"));
    let joined = Joined::new(
        stores.files.clone(),
        drives,
        Arc::new(|_, _| None),
        Arc::new(|| (0, "test".into(), None)),
    );
    let every = joined.every_place();
    assert!(every.held.is_empty());
    assert_eq!(every.drives.len(), 1);
}

#[test]
fn a_change_to_a_state_read_leaves_the_kept_one_as_it_was() {
    let (stores, _) = stores();
    let state = held();
    stores.put(&state.place.id.clone(), state.clone());
    let mut read = stores.held(&state.place.id).expect("the place");
    let was = read.clone();
    read.priority = 7;
    assert_eq!(stores.held(&state.place.id), Some(was));
}

#[test]
fn an_agent_left_in_its_pane_reads_back_after_flume_host_starts_again() {
    // A conversation's end holds, of the agent that was let go, that flume
    // left what the terminal brought back in its pane.
    at_work().into_iter().for_each(left_in_its_pane_reads_back);
}

fn left_in_its_pane_reads_back(mut held: HeldState) {
    let (stores, _) = stores();
    let amendments = held.amendments.clone();
    let id = held.place.id.clone();
    stores.put(&id, held.clone());
    held.stages[0].state = StageState::EndedShort;
    held.stages[0].end = Some(StageEnd {
        words: Some("which form?".into()),
        needs: Some(StopKind::NeedsAnswer),
        open_until: Some(1_003_600),
        ..StageEnd::default()
    });
    crate::held::record_ends(&mut held, 1_000_000);
    stores.put(&id, held);
    stores.change(&id, |held| {
        let end = held.stages[0].end.as_mut().expect("its end");
        end.closed = Some(SessionClosed {
            at: 1_000_000,
            by: ClosedBy::AgentEnded,
            ended_at: None,
            left_in_pane: true,
        });
    });
    stores.restart();
    let held = stores.held(&id).expect("the place");
    assert_eq!(held.amendments, amendments);
    let end = held.stages[0].end.as_ref().expect("its end");
    assert!(end.closed.is_some_and(|closed| closed.left_in_pane));
    assert!(!end.left_in_pane, "the stage's own end left none");
}

#[test]
fn a_change_with_no_reason_is_refused() {
    // A wait for room is said with what it waits for. A decision that has a
    // stage wait and gives no such words is written by no event, so it is
    // refused and the place stays as it was.
    let (stores, _) = stores();
    let state = held();
    let id = state.place.id.clone();
    stores.put(&id, state);
    let was = stores.held(&id).expect("the place");
    let mut next = was.clone();
    next.stages[0].state = StageState::WaitingForRoom;
    next.stages[0].room = None;
    let refused = stores.refusal(&next).expect("a refusal");
    assert!(refused.contains("no event says"), "{refused}");
    assert_eq!(stores.held(&id), Some(was));
}

#[test]
fn a_place_launched_while_every_place_is_read_still_names_its_maker() {
    // The reader listed the places before the launch, so its list lacks the
    // place. No event names the process that makes a place: were it
    // forgotten, a settle would undo the launch under its running setup.
    let (stores, _) = stores();
    let stores = Arc::new(stores);
    let mut making = held();
    making.phase = Phase::Making { by: "7@1".into() };
    let (id, phase) = (making.place.id.clone(), making.phase.clone());
    let launches = stores.clone();
    stores.during_next_read_every(move || launches.put(&making.place.id.clone(), making));
    assert_eq!(stores.places(), vec![], "the list is older than the place");
    assert_eq!(stores.held(&id).expect("the place").phase, phase);
}

#[test]
fn a_read_replaces_no_state_kept_meanwhile() {
    // A read builds the state from the events alone, which name no maker,
    // while the launch that wrote them keeps its own state. The read's gives
    // way to it at the same version and at a later one, and replaces one
    // that it saw before it read, and an older one.
    let (stores, _) = stores();
    let mut making = held();
    making.phase = Phase::Making { by: "7@1".into() };
    let id = making.place.id.clone();
    stores.put(&id, making);
    let states = stores.states();
    let (key, kept) = {
        let all = states.lock();
        let (key, kept) = all.iter().next().expect("the place is kept");
        (key.clone(), kept.clone())
    };
    let version = kept.version;
    let mut read = PlaceState::clone(&kept.state);
    read.held.phase = Phase::Making { by: String::new() };
    for (older, before) in [(version, None), (version - 1, None), (version, Some(1))] {
        let stands = states.keep_read(&key, older, read.clone(), before);
        assert_eq!(stands.held.phase, kept.held.phase, "at {older}");
    }
    let seen = states.keep_read(&key, version, read.clone(), Some(version));
    assert_eq!(seen.held.phase, read.held.phase);
}

#[test]
fn a_hibernated_session_that_its_caller_stopped_reads_back_stopped() {
    at_work()
        .into_iter()
        .for_each(stopped_while_hibernated_reads_back);
}

fn stopped_while_hibernated_reads_back(mut held: HeldState) {
    let (stores, _) = stores();
    let amendments = held.amendments.clone();
    let id = held.place.id.clone();
    stores.put(&id, held.clone());
    held.stages[0].state = StageState::EndedShort;
    held.stages[0].end = Some(StageEnd {
        words: Some("which form?".into()),
        needs: Some(StopKind::NeedsAnswer),
        open_until: Some(1_003_600),
        ..StageEnd::default()
    });
    crate::held::record_ends(&mut held, 1_000_000);
    stores.put(&id, held);
    let closed = |by| SessionClosed {
        at: 1_000_000,
        by,
        ended_at: Some(1_000_000),
        left_in_pane: false,
    };
    stores.change(&id, |held| {
        let stage = &mut held.stages[0];
        stage.end.as_mut().expect("its end").closed = Some(closed(ClosedBy::Hibernated));
        let start = stage.start.as_mut().expect("its start");
        start.hibernated = Some(HibernationHeld {
            since: 1_000_000,
            why: HibernatedBy::Caller,
            account: start.account.as_ref().map(|account| account.name.clone()),
        });
    });
    stores.change(&id, |held| {
        let stage = &mut held.stages[0];
        stage.end.as_mut().expect("its end").closed = Some(closed(ClosedBy::Stopped));
        stage.start.as_mut().expect("its start").hibernated = None;
    });
    stores.restart();
    let held = stores.held(&id).expect("the place");
    assert_eq!(held.amendments, amendments);
    let stage = &held.stages[0];
    let end = stage.end.as_ref().expect("its end");
    assert_eq!(end.closed, Some(closed(ClosedBy::Stopped)));
    assert_eq!(stage.start.as_ref().expect("its start").hibernated, None);
}

#[test]
fn a_place_that_did_not_move_is_read_by_its_count() {
    // Another engine writes, so this one learns of it from the stores alone.
    let (stores, drives) = stores();
    let first = held();
    let mut second = held();
    second.place.id = PlaceId::new("/places/fix--two");
    for state in [&first, &second] {
        stores.put(&state.place.id.clone(), state.clone());
    }
    let reader = Joined::new(
        stores.files.clone(),
        drives.clone(),
        Arc::new(|_, _| None),
        Arc::new(|| (0, "test".into(), None)),
    );
    let read = || {
        let logs = [&drives.local().log, &drives.host().log];
        logs.iter().for_each(|log| log.clear());
        assert_eq!(reader.read_every().len(), 2);
        logs.map(|log| [log.of("events_of"), log.of("records_of")].concat())
    };
    let [own, host] = read();
    assert_eq!(own.len(), 2, "each place is built once: {own:?}");
    assert!(!host.is_empty(), "the computer's own store was not read");
    assert_eq!(read().concat(), Vec::<String>::new(), "nothing moved");
    stores.change(&second.place.id, |held| held.priority = 7);
    let id = reader.id_of(&second.place.id).expect("the place");
    let [own, _] = read();
    assert_eq!(own, [format!("events_of {id}")], "the one that moved");
    drives.host().log.clear();
    let registered = reader.registration_of(&id).expect("its registration");
    assert_eq!(registered.expect("registered").1, second.place.id);
    let taken = drives.host().log.of("records_of");
    assert_eq!(taken, Vec::<String>::new(), "its records did not move");
    let priority = |place| reader.read(place).expect("the place").state.priority;
    assert_eq!(priority(&second.place.id), 7);
    assert_eq!(priority(&first.place.id), first.priority);
}

/// When each wait of [`taken`] began, long before the place is taken.
const LONG_AGO: Seconds = 1_000;

/// The place `old`, taken whole into stores that never held it, as it reads
/// in the process that took it and in one that starts after it.
fn taken(old: &HeldState) -> [HeldState; 2] {
    let (stores, _) = stores();
    let id = old.place.id.clone();
    stores.put(&id, old.clone());
    let took = stores.held(&id).expect("the place");
    stores.restart();
    [took, stores.held(&id).expect("the place")]
}

/// [`held`] as an older flume's record gives it, `change` made to its JSON.
fn record(change: impl FnOnce(&mut serde_json::Value)) -> Result<HeldState, String> {
    let mut record = serde_json::to_value(held()).expect("its JSON");
    change(&mut record);
    serde_json::from_value(record).map_err(|why| why.to_string())
}

#[test]
fn a_taken_wait_for_room_keeps_since_when_it_waits() {
    let mut old = held();
    old.stages[0].state = StageState::WaitingForRoom;
    old.stages[0].since = Some(LONG_AGO);
    // One that an older flume did not record the begin of.
    old.stages[0].wait_recorded = None;
    old.stages[0].room = Some(RoomWait {
        order: 7,
        words: Some("mend it again".into()),
        ..RoomWait::default()
    });
    for read in taken(&old) {
        let stage = &read.stages[0];
        assert_eq!(stage.state, StageState::WaitingForRoom);
        assert_eq!(stage.since, Some(LONG_AGO));
        assert_eq!(stage.wait_recorded, Some(LONG_AGO));
        assert_eq!(stage.room, old.stages[0].room);
    }
}

#[test]
fn a_taken_submission_waits_on_its_checks_and_on_its_branch() {
    let mut old = held();
    old.submission.submits = 1;
    old.submission.id = Some("41".into());
    // Since when it waited for its caller, left by an older flume after that
    // wait was over, says nothing.
    old.submission.waiting_since = Some(LONG_AGO);
    let branch = EndOf::BranchHeld {
        branch: "main".into(),
        check: "root:lint".into(),
        file: "deny.toml".into(),
        since: LONG_AGO,
    };
    old.ends.push(EndHeld {
        of: branch.clone(),
        read_at: LONG_AGO + 60,
        delivery_recorded: false,
        answer: None,
        claim: None,
    });
    for read in taken(&old) {
        let ours = &read.submission;
        assert_eq!((ours.submits, ours.id.as_deref()), (1, Some("41")));
        assert_eq!((&ours.verdict, &ours.waiting), (&None, &None));
        assert_eq!(ours.waiting_since, None);
        assert!(read.ends.iter().any(|end| end.of == branch), "{read:?}");
    }
}

#[test]
fn a_taken_wait_on_the_entries_of_a_branch_keeps_since_when_it_waits() {
    let mut old = held();
    old.contested = Some(ContestedHeld {
        cause: FixCause::Conflicted {
            submission: "41".into(),
        },
        queue: "main".into(),
        with: vec![Contester {
            id: "40".into(),
            from: "fix/two".into(),
        }],
        onto: None,
        files: vec!["mend.rs".into()],
        words: "it conflicts with #40".into(),
        since: LONG_AGO,
    });
    for read in taken(&old) {
        assert_eq!(read.contested, old.contested);
    }
}

#[test]
fn a_taken_submission_that_waits_for_its_caller_keeps_its_words_and_since_when() {
    for refused in [false, true] {
        let mut old = held();
        old.submission.submits = 1;
        old.submission.id = Some("41".into());
        old.submission.waiting = Some("the merge queue took no landing".into());
        old.submission.waiting_since = Some(LONG_AGO);
        old.submission.landing_refused = refused;
        for read in taken(&old) {
            let ours = &read.submission;
            assert_eq!(ours.waiting, old.submission.waiting);
            assert_eq!(ours.waiting_since, Some(LONG_AGO));
            assert_eq!(ours.landing_refused, refused);
            let on = read.waiting.expect("a wait on its caller").on;
            assert_eq!(on.since, Some(LONG_AGO));
            assert_eq!(on.words, old.submission.waiting);
        }
    }
    // One whose record gives no time waits since it was taken.
    let mut old = held();
    old.submission.waiting = Some("the merge queue took no landing".into());
    for read in taken(&old) {
        assert!(read.submission.waiting_since > Some(LONG_AGO));
    }
}

#[test]
fn a_stage_that_waited_for_its_caller_under_an_older_flume_keeps_its_words() {
    let words = "until the design is ruled";
    let old = record(|record| {
        record["stages"][0]["state"] = OLDER_WAITING.into();
        record[OLDER_WAITS] = serde_json::json!([
            {"on": "stage", "stage": "code", "words": words, "since": LONG_AGO},
        ]);
        record["waiting"] = serde_json::json!({
            "act": "retry", "stage": "code", "why": OLDER_WAITING, "since": LONG_AGO,
            "words": words, "stalled": false,
        });
    });
    for read in taken(&old.expect("the record reads")) {
        assert_eq!(read.stages[0].state, StageState::WaitingOnCaller);
        let on = crate::status::waiting_on(&read, None).expect("a wait on its caller");
        assert_eq!(on.why, Waits::KindWaits);
        assert_eq!(
            on.words.as_deref(),
            Some(words),
            "a settle reads them again"
        );
        let waiting = read.waiting.expect("a wait on its caller").on;
        assert_eq!(waiting.words.as_deref(), Some(words));
        assert_eq!(waiting.since, Some(LONG_AGO));
    }
}

#[test]
fn a_submission_that_waited_for_its_caller_under_an_older_flume_keeps_its_words() {
    let words = "until the release is cut";
    let old = record(|record| {
        record["submission"]["due"] = true.into();
        record[OLDER_WAITS] = serde_json::json!([
            {"on": "submission", "words": words, "since": LONG_AGO},
        ]);
    });
    for read in taken(&old.expect("the record reads")) {
        assert!(!read.submission.due, "no settle submits it");
        assert_eq!(read.submission.waiting.as_deref(), Some(words));
        let on = read.waiting.expect("a wait on its caller").on;
        assert_eq!((on.act, on.why), (Act::Retry, Waits::Submission));
        assert_eq!(
            (on.words.as_deref(), on.since),
            (Some(words), Some(LONG_AGO))
        );
    }
}

#[test]
fn a_wait_at_what_a_place_has_not_come_to_is_refused_with_what_to_do() {
    let waits = [
        (
            serde_json::json!({"on": "submission", "since": 1}),
            "last stage delivered",
        ),
        (
            serde_json::json!({"on": "stage", "stage": "code", "since": 1}),
            "take the place once code waits,",
        ),
    ];
    for (wait, first) in waits {
        let refused = record(|record| record[OLDER_WAITS] = serde_json::json!([wait]));
        let refused = refused.expect_err("the place would run past its wait");
        assert!(refused.contains(first), "{refused}");
    }
}

#[test]
fn a_taken_submission_with_no_answer_yet_is_refused_with_what_to_do() {
    let (stores, _) = stores();
    let mut old = held();
    old.submission.due = true;
    old.submission.cut_off = true;
    let refused = stores.refusal(&old).expect("a refusal");
    assert!(refused.contains("submission.cut_off"), "{refused}");
    assert!(
        refused.contains("once the merge queue answered its submission"),
        "{refused}"
    );
    assert_eq!(stores.held(&old.place.id), None, "nothing is written");
}
