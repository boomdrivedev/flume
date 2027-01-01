//! A request's words as they are recorded, and one with a secret refused
//! with nothing written.

use super::*;
use crate::{Answering, Defaults, Retry};
use flume_fakes::*;
use flume_seams::*;
use serde_json::{json, to_value};
use std::sync::Arc;

const TOKEN: &str = "ghp_0123456789abcdefghijABCDEFGHIJ012345";
const PLACE: &str = "/r/places/fix--one";

struct Fakes {
    engine: Engine,
    store: Arc<crate::kept::Kept>,
    drives: Arc<FakeDriveStores>,
    local: Arc<FakeDriveStore>,
    host: Arc<FakeHost>,
}

/// An engine over fakes that hold the live place `fix--one`, whose stage
/// `code` runs.
fn world() -> Fakes {
    let host = Arc::new(FakeHost::default());
    let local = Arc::new(FakeDriveStore::default());
    local.speak(VERSIONS);
    let drives = Arc::new(FakeDriveStores::with_local(local.clone()));
    let kept = crate::kept::Kept::new(FakeStore::default(), drives.clone(), host.clone());
    let store = Arc::new(kept);
    let engine = Engine::new(
        Arc::new(FakeResolver::new(Arc::new(FakeKinds::default()))),
        Arc::new(FakeTerminal::new(host.clone())),
        store.clone(),
        drives.clone(),
        Arc::new(FakeHistory::new(FakeGit::new())),
        host.clone(),
        Defaults {
            settings: Settings::default(),
            send_backs: 2,
        },
    )
    .with_held_states(store.states());
    let mut place = crate::tests::record(Binding::default());
    place.id = PlaceId::new(PLACE);
    place.token = Some("0a1b2c3d".into());
    place.kind.stages = vec![crate::telemetry::tests::code_stage()];
    let start = crate::telemetry::tests::start(1, 1_000_000);
    let held: HeldState = serde_json::from_value(json!({
        "place": to_value(place).unwrap(),
        "phase": to_value(Phase::Live).unwrap(),
        "readiness": to_value(Readiness::default()).unwrap(),
        "stages": [{"name": "code", "state": "begun", "starts": 1, "start": to_value(start).unwrap()}],
        "current": 0,
        "submission": to_value(SubmissionHeld::default()).unwrap(),
        "failures": [],
        "moves": [],
        "unsettled": [],
    }))
    .unwrap();
    store.put(&PlaceId::new(PLACE), held);
    Fakes {
        engine,
        store,
        drives,
        local,
        host,
    }
}

#[test]
fn a_message_with_a_path_arrives_as_it_was_sent() {
    // The words of `v4.Delivery` are the sender's, byte for byte.
    let world = world();
    let words = "read /etc/hosts,\n  then ~/notes.md\tand file:///srv/a ";
    let answer = world.engine.message(&PlaceId::new(PLACE), words);
    assert!(answer.refusal().is_none(), "{answer:?}");
    let said: Vec<String> = world
        .drives
        .host()
        .events()
        .iter()
        .filter_map(|event| match delivery_of(event)? {
            Ok(weir_delivery::Event::Delivery(delivery)) => Some(delivery.message().to_string()),
            _ => None,
        })
        .collect();
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].ends_with(&format!(":\n{words}")), "{said:?}");
    // No event of a drive's store holds any of it, as it was sent or cleaned.
    for event in world.local.events() {
        let held = format!("{event:?}");
        for part in ["/etc/hosts", "notes.md", "/srv/a", "then "] {
            assert!(!held.contains(part), "{held}");
        }
    }
}

#[test]
fn a_request_with_a_secret_is_refused_and_nothing_is_written() {
    // Each request is refused before it settles anything: no store and no
    // document changes, and neither the refusal nor the log holds the value.
    let world = world();
    let place = PlaceId::new(PLACE);
    let secret = world.store.held(&place).unwrap().stages[0]
        .start
        .as_ref()
        .unwrap()
        .secret
        .0
        .clone();
    let with_token = format!("use {TOKEN} for it");
    let with_secret = format!("I am {secret}");
    let before = world.store.held(&place);
    let (local, host) = (
        world.local.events().len(),
        world.drives.host().events().len(),
    );
    let none = Answering::default();
    let engine = &world.engine;
    let retried = |target| engine.retry(&place, target, Some(with_token.clone()), true);
    let asked = [
        engine.message(&place, &with_token),
        engine.message(&place, &with_secret),
        engine.message_address("east/planner", &with_token, &none),
        retried(Retry::Current),
        retried(Retry::Stage("code".into())),
        engine.answer_decision(&place, "main", &with_token, "ops"),
        engine.launch(&Launch {
            name: "two".into(),
            brief: Some(with_token.clone()),
            ..Launch::default()
        }),
    ];
    for answer in &asked {
        let reason = answer.refusal().unwrap_or_else(|| panic!("{answer:?}"));
        assert!(reason.contains("hold a secret"), "{reason}");
        assert!(
            !reason.contains(TOKEN) && !reason.contains(&secret),
            "{reason}"
        );
    }
    assert_eq!(world.store.held(&place), before);
    assert_eq!(world.local.events().len(), local);
    assert_eq!(world.drives.host().events().len(), host);
    let logged = world.host.logged.calls().join("\n");
    assert!(
        !logged.contains(TOKEN) && !logged.contains(&secret),
        "{logged}"
    );
}

#[test]
fn a_refused_request_says_the_line_and_the_length_of_the_secret() {
    let world = world();
    let words = format!("the first line\nuse {TOKEN} for it\nthe last");
    let answer = world.engine.message(&PlaceId::new(PLACE), &words);
    let reason = answer.refusal().unwrap_or_else(|| panic!("{answer:?}"));
    let length = TOKEN.len();
    assert!(
        reason.contains(&format!("in line 2, {length} characters long")),
        "{reason}"
    );
    assert!(!reason.contains(TOKEN), "{reason}");
}

/// A name that only looks like a secret.
const LOOKS_ALIKE: &str = "3rd-Party-Logins2-And-TheRestOfThem99";

#[test]
fn words_that_only_look_like_a_secret_are_refused_by_no_request() {
    // Each request goes past the look for a secret: one is taken, and any
    // other is refused for what it asks and not for its words.
    let world = world();
    let place = PlaceId::new(PLACE);
    let words = format!("the key is {LOOKS_ALIKE}, in /etc/hosts");
    let engine = &world.engine;
    let told = engine.message(&place, &words);
    assert!(told.refusal().is_none(), "{told:?}");
    let asked = [
        engine.retry(
            &place,
            Retry::Stage("code".into()),
            Some(words.clone()),
            true,
        ),
        engine.launch(&Launch {
            name: "two".into(),
            brief: Some(words.clone()),
            ..Launch::default()
        }),
    ];
    for answer in &asked {
        let reason = answer.refusal().unwrap_or_default();
        assert!(!reason.contains("secret"), "{reason}");
    }
}

#[test]
fn an_answer_from_a_command_line_is_refused_for_a_likeness_too() {
    let world = world();
    let words = format!("yes\nthe key is {LOOKS_ALIKE}");
    let answer = world
        .engine
        .answer_decision(&PlaceId::new(PLACE), "main", &words, "ops");
    let reason = answer.refusal().unwrap_or_else(|| panic!("{answer:?}"));
    let named = format!(
        "hold what looks like a secret in line 2, {} characters long",
        LOOKS_ALIKE.len()
    );
    assert!(reason.contains(&named), "{reason}");
    assert!(!reason.contains(LOOKS_ALIKE), "{reason}");
    // A member's move, which they signed, goes past the look for a likeness:
    // it is refused as no answer that the decision offers.
    let engine = &world.engine;
    let place = PlaceId::new(PLACE);
    let signed = engine.answer_decision_made(&place, "main", &words, "ops", None);
    let reason = signed.refusal().unwrap_or_default();
    assert!(!reason.contains("secret"), "{reason}");
}

#[test]
fn a_refusal_names_the_sure_secret_and_not_what_looks_like_one() {
    let world = world();
    let words = format!("the key is {LOOKS_ALIKE}\nuse {TOKEN} for it");
    let answer = world.engine.message(&PlaceId::new(PLACE), &words);
    let reason = answer.refusal().unwrap_or_else(|| panic!("{answer:?}"));
    let named = format!("in line 2, {} characters long", TOKEN.len());
    assert!(reason.contains(&named), "{reason}");
}
