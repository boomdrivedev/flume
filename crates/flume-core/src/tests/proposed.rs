//! The words that name what a place proposes, under each store of claims.

use super::*;
use crate::prompt::{proposing_text, talk_text};
use crate::round::{accepted_words, sent_back_words, talk_sent_back_words};
use flume_fakes::FakeClaimStore;

const ORIGIN: &str = "elaboration:acme/paper--cache";

fn by(correlation: Option<&str>) -> ProposedBy {
    ProposedBy {
        origin: ORIGIN.into(),
        correlation: correlation.map(|id| Correlation {
            id: id.into(),
            variable: "BOOM_CORRELATION".into(),
        }),
    }
}

#[test]
fn an_agent_whose_store_takes_an_id_is_told_to_give_no_origin() {
    let by = by(Some("8582483ba23ccfa3592caa6cab768bee"));
    for words in [proposing_text(&by, false), talk_text(&by, false)] {
        assert!(
            words.contains("`BOOM_CORRELATION` of your environment names each claim that you propose: give none the origin elaboration:acme/paper--cache"),
            "{words}"
        );
        assert!(!words.contains("under the same origin"), "{words}");
    }
    let acts = [FakeClaimStore::act(
        "sent_back",
        Some("ada"),
        14,
        100,
        &["a@1"],
    )];
    for words in [
        sent_back_words(&by, &acts),
        talk_sent_back_words(&by, &acts),
        accepted_words(&by, &acts),
    ] {
        assert!(
            words.contains("named by `BOOM_CORRELATION` of your environment, with `--origin elaboration:acme/paper--cache` only where your environment holds none"),
            "{words}"
        );
        assert!(!words.contains("under the origin"), "{words}");
    }
    assert_eq!(
        by.under(),
        "under the correlation id 8582483ba23ccfa3592caa6cab768bee"
    );
}

#[test]
fn an_agent_of_an_older_store_is_told_the_origin_and_no_variable() {
    let by = by(None);
    for words in [proposing_text(&by, false), talk_text(&by, false)] {
        assert!(words.contains(ORIGIN), "{words}");
        assert!(words.contains("under the same origin"), "{words}");
        assert!(!words.contains("BOOM_CORRELATION"), "{words}");
    }
    assert_eq!(by.under(), format!("under the origin {ORIGIN}"));
}

#[test]
fn an_id_is_told_from_the_origin_that_an_earlier_flume_kept() {
    let id = "8582483ba23ccfa3592caa6cab768bee";
    let claims = FakeClaimStore::new();
    let by = |kept: &str| proposed_by(&claims, "/r", "local", kept, Some(id.into()));
    let named = by(id).expect("a store that answers");
    assert_eq!(named.origin, FakeClaimStore::origin_of(id));
    assert_eq!(named.named(), id);
    let earlier = by(ORIGIN).expect("a store that answers");
    assert_eq!((earlier.origin.as_str(), earlier.named()), (ORIGIN, id));
    claims.take_no_correlation();
    let older = by(id).expect("a store that answers");
    assert_eq!(older.correlation, None);
    assert_eq!(older.named(), FakeClaimStore::origin_of(id));
}
