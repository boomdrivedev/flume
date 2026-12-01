//! The core's reading of flume's store, as units over the fakes: a place's
//! id, its facts, and the events between the store and the held state.

use super::*;
use crate::telemetry::tests::held;

#[test]
fn a_document_from_before_traces_is_named_by_its_digest() {
    let mut document = held();
    assert_eq!(document.trace, None);
    let id = store_id(&document.place.id, None);
    // The SHA-256 of its document's id, its first 32 hexadecimal digits.
    use sha2::{Digest, Sha256};
    let digest: String = Sha256::digest(b"/r/places/fix--one")
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    assert_eq!(id, digest[..32]);
    assert_eq!(id.len(), 32);
    assert_eq!(facts_of_held(&document).id, id);

    // A document naming its trace is named by it, wherever it is kept.
    let trace = "0af7651916cd43dd8448eb211c80319c";
    document.trace = Some(TraceHeld {
        trace: trace.into(),
        span: "b7ad6b7169203331".into(),
        from: 1_764_494_100,
        ended: None,
    });
    assert_eq!(facts_of_held(&document).id, trace);
    document.place.id = PlaceId::new(format!("{}@1764494200", document.place.location));
    assert_eq!(facts_of_held(&document).id, trace);
    assert_eq!(
        facts_of_held(&document).launch.launched_at.as_deref(),
        Some("2025-11-30T09:15:00Z")
    );

    // Every place goes to the host's own drive, whose store is flume_local.
    assert_eq!(store_id_of(drive_of(&document.place)), "flume_local");
}

#[test]
fn a_places_facts_are_its_held_states() {
    let mut document = held();
    document.place.address = Some("madswan/atlas".into());
    let facts = facts_of_held(&document);
    assert_eq!(facts.launch.repository.as_deref(), Some("madswan/atlas"));
    assert_eq!(facts.launch.kind, "fix");
    assert_eq!(facts.launch.mark.as_deref(), Some("FL-7"));
    assert_eq!(facts.phase, "live");
    assert_eq!(facts.launch.stages, vec!["code".to_string()]);
    assert_eq!(facts.stages.len(), 1);
    assert_eq!(facts.stages[0].state, "not-reached");
    assert!(facts.questions.is_empty() && facts.ends.is_empty());
}

/// The store's places once `events` are applied over `store`'s.
fn applied(store: &[PlaceFacts], events: &[Vec<Event>]) -> Vec<PlaceFacts> {
    let from_nothing = events_between(&[], &held_places(store.to_vec()), 0);
    Places::of(from_nothing.iter().chain(events).flatten()).places()
}

/// A place's facts as the held state gives them, from the place of
/// telemetry's units, under the trace `trace`.
fn facts(trace: &str) -> PlaceFacts {
    let mut document = held();
    document.place.address = Some("madswan/atlas".into());
    document.trace = Some(TraceHeld {
        trace: trace.into(),
        span: "b7ad6b7169203331".into(),
        from: 1_764_494_100,
        ended: None,
    });
    facts_of_held(&document)
}

/// A change of a place's facts, by what it changes.
type Change = Box<dyn Fn(&mut PlaceFacts)>;

const ONE: &str = "0af7651916cd43dd8448eb211c80319c";
const TWO: &str = "4bf92f3577b34da6a3ce929d0e0e4736";

#[test]
fn the_events_between_take_the_store_to_the_held_state() {
    let base = facts(ONE);
    let changes: Vec<(&str, Change)> = vec![
        ("nothing", Box::new(|_| {})),
        (
            "its mark",
            Box::new(|place| place.launch.mark = Some("F1".into())),
        ),
        (
            "its lease",
            Box::new(|place| {
                place.lease = Some(LeaseFacts {
                    launch: "c0ffee00".into(),
                    number: 2,
                })
            }),
        ),
        (
            "its phase",
            Box::new(|place| {
                place.phase = "over".into();
                place.over = Some("landed".into());
                place.commit = Some("3213e81e".into());
            }),
        ),
        (
            "its tidy",
            Box::new(|place| {
                place.phase = "tidied".into();
                place.over = Some("dropped".into());
                place.phase_at = Some("2026-11-30T11:00:00Z".into());
            }),
        ),
        (
            "a stage's start",
            Box::new(|place| {
                place.stages[0].state = "begun".into();
                place.stages[0].starts = 1;
            }),
        ),
        (
            "a stage entered",
            Box::new(|place| {
                place.stages.push(StageFacts {
                    name: "stages.test#1/1".into(),
                    state: "starting".into(),
                    starts: 1,
                    since: Some("2026-11-30T09:20:00Z".into()),
                })
            }),
        ),
        (
            "a question asked",
            Box::new(|place| {
                place.questions.push(QuestionFacts {
                    key: "stage/code/1/ended-short".into(),
                    stage: Some("code".into()),
                    words: Some("Which drive?".into()),
                    addressee: None,
                    answer: None,
                })
            }),
        ),
        (
            "a question answered",
            Box::new(|place| {
                place.questions.push(QuestionFacts {
                    key: "stages#1".into(),
                    stage: None,
                    words: None,
                    addressee: None,
                    answer: Some(AnswerFacts {
                        words: "retry".into(),
                        by: Some("design".into()),
                        at: "2026-11-30T09:31:00Z".into(),
                    }),
                })
            }),
        ),
        (
            "an end",
            Box::new(|place| {
                place.ends.push(EndFacts {
                    key: "submission/1/landed".into(),
                    of: "submission".into(),
                    stage: None,
                    start: None,
                    word: "landed".into(),
                    read_at: "2026-11-30T09:50:00Z".into(),
                })
            }),
        ),
    ];
    let other = facts(TWO);
    for (from_name, from_change) in &changes {
        for (to_name, to_change) in &changes {
            let mut from = base.clone();
            from_change(&mut from);
            let mut to = base.clone();
            to_change(&mut to);
            // The store holds `from` and the other place; the held state
            // holds `to` and a place the store lacks.
            let store = applied(&[from.clone(), other.clone()], &[]);
            let held = held_places(vec![to.clone(), facts("ffffffffffffffffffffffffffffffff")]);
            let between = events_between(&store, &held, 1_764_500_000);
            let after = applied(&store, &between);
            assert_eq!(
                after,
                held.values().cloned().collect::<Vec<_>>(),
                "from {from_name} to {to_name}"
            );
            assert_eq!(
                events_between(&after, &held, 1_764_500_000),
                Vec::<Vec<Event>>::new(),
                "a second run from {from_name} to {to_name}"
            );
        }
    }
}

#[test]
fn of_two_documents_with_one_id_the_furthest_on_is_followed() {
    let live = facts(ONE);
    let mut tidied = live.clone();
    tidied.phase = "tidied".into();
    tidied.over = Some("done".into());
    for documents in [
        vec![live.clone(), tidied.clone()],
        vec![tidied.clone(), live.clone()],
    ] {
        assert_eq!(held_places(documents)[ONE], tidied);
    }
}
