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
