//! The decision of an offer over places as their events make them: one that
//! runs, one whose lease lapsed or was replaced, and stores that cannot be
//! read.

use super::*;
use crate::telemetry::tests::{World, REPOSITORY};
use flume_fakes::FakeDriveStore;
use serde_json::json;
use std::sync::Arc;

const DRIVE: &str = "drv-a";
const HOST: &str = "hst-a";
const LAUNCH: &str = "c0ffee00-1234-4abc-9def-0123456789ab";
const HALF_AN_HOUR: Seconds = 30 * 60;

/// A host that keeps the clone of `acme/atlas`, with the store of the
/// attached drive `DRIVE`.
fn world() -> (World, Arc<FakeDriveStore>) {
    let world = World::new();
    world.host.set_attached_drives(&[DRIVE]);
    world.host.set_clone("acme/atlas", Some(REPOSITORY));
    let store = world.drives.open(DRIVE);
    (world, store)
}

/// Planning offers `LAUNCH` at `lease` for half an hour from now.
fn offer(world: &World, store: &FakeDriveStore, lease: i64) {
    let offered = Event::read(
        "v1.LaunchOffered",
        json!({
            "launch": LAUNCH,
            "lease": lease,
            "expires_at": rfc3339_of(world.host.now() + HALF_AN_HOUR),
            "repository": "acme/atlas",
            "kind": "fix",
            "name": "one",
            "brief": "Mend it.",
            "base": "main",
            "stream": null,
            "priority": 0,
            "intent": null,
            "hold_submission": false,
        }),
    );
    store.commit_as_another_host(&[offered.expect("an offer")]);
}

/// Planning offers `LAUNCH` at `lease` as [`offer`] does, in the form of
/// `version`, 9 or 10, expiring at `expires_at`.
fn offer_in(store: &FakeDriveStore, version: u32, lease: i64, expires_at: Seconds) {
    let mut args = json!({
        "expires_at": rfc3339_of(expires_at),
        "repository": "acme/atlas",
        "kind": "fix",
        "name": "one",
        "brief": "Mend it.",
        "base": "main",
        "stream": null,
        "priority": 0,
        "intent": null,
        "parameters": "",
    });
    let more = match version {
        9 => json!({ "launch": LAUNCH, "lease": lease }),
        _ => json!({
            "launch_id": LAUNCH,
            "lease_number": lease,
            "planned_work": null,
            "saved": null,
            "elaboration": null,
            "host": null,
        }),
    };
    let more = more.as_object().expect("an object").clone();
    args.as_object_mut().expect("an object").extend(more);
    let offered = Event::read(&format!("v{version}.LaunchOffered"), args);
    store.commit_as_another_host(&[offered.expect("an offer")]);
}

fn decide(world: &World) -> OffersDecided {
    let decided = world.engine().decide_offers(DRIVE, HOST);
    decided.expect("the offers are read")
}

/// The place that the host launches from its take of the offer at lease 1,
/// with its id in the store.
fn launched(world: &World, store: &FakeDriveStore) -> (PlaceId, String) {
    offer(world, store, 1);
    assert_eq!(decide(world).taken.len(), 1, "the take");
    let decided = decide(world);
    assert_eq!(decided.launched.len(), 1, "{decided:?}");
    let place = flume_fakes::place_location(REPOSITORY, "fix--one");
    (PlaceId::new(place), decided.launched[0].clone())
}

/// The outcome of each end of the place `id` that `store` holds, with the
/// end's event and the number of its lease.
fn ends(store: &FakeDriveStore, id: &str) -> Vec<(&'static str, String, i64)> {
    let events = store.events();
    let of_place = events.iter().filter(|event| event.place() == Some(id));
    of_place
        .filter_map(|event| {
            let number = event.args()["lease_number"].as_i64();
            Some((event.name(), event.end()?.outcome, number.unwrap_or(0)))
        })
        .collect()
}

/// launch-offers' "A renewal in version 10".
#[test]
fn a_renewal_in_version_10_is_the_offer_that_version_9_made() {
    let (world, store) = world();
    let expires_at = world.host.now() + HALF_AN_HOUR;
    offer_in(&store, 9, 1, expires_at);
    assert_eq!(decide(&world).taken.len(), 1, "the take");
    offer_in(&store, 10, 1, expires_at + HALF_AN_HOUR);
    let decided = decide(&world);
    assert_eq!(
        (decided.taken.len(), decided.launched.len()),
        (0, 1),
        "{decided:?}"
    );
    let offers = store.offers().expect("the offers");
    assert_eq!(offers.len(), 1, "the launches offered");
    assert_eq!(
        offers[0].expires_at(1),
        Some(rfc3339_of(expires_at + HALF_AN_HOUR).as_str()),
        "the lease's newest expiry"
    );
    assert_eq!(offers[0].leases[0].takes.len(), 1, "the takes");
    let again = decide(&world);
    assert_eq!((again.taken.len(), again.launched.len()), (0, 0));
    assert_eq!(store.places().expect("the places").len(), 1, "the places");
}

#[test]
fn an_offer_decided_again_leaves_its_live_place() {
    let (world, store) = world();
    let (place, id) = launched(&world, &store);
    let events = store.events();
    let names: Vec<&str> = events
        .iter()
        .filter(|event| event.launch().is_some())
        .map(Event::name)
        .collect();
    assert_eq!(names, ["v10.PlaceLaunched"]);
    // Also once flume host started again, with no memory of the place.
    for restarted in [false, true] {
        if restarted {
            world.store.restart();
        }
        assert_eq!(decide(&world), OffersDecided::default(), "decided again");
        assert_eq!(ends(&store, &id), [], "the place's ends");
        let phase = world.store.held(&place).map(|held| held.phase);
        assert_eq!(phase, Some(Phase::Live));
    }
}

#[test]
fn an_offer_whose_place_is_over_launches_no_other() {
    let (world, store) = world();
    let (place, id) = launched(&world, &store);
    let dropped = world.engine().drop_place(&place, true);
    assert!(dropped.refusal().is_none(), "{dropped:?}");
    world.engine().settle(None);
    assert_eq!(decide(&world), OffersDecided::default());
    let ended = ("v10.PlaceEnded", "dropped".to_string(), 1);
    assert_eq!(ends(&store, &id), [ended]);
}

#[test]
fn a_lapsed_lease_stops_its_place_until_it_is_renewed() {
    let (world, store) = world();
    let (place, _) = launched(&world, &store);
    let held = world.store.held(&place).expect("the place");
    assert_eq!(world.engine().lease_lapsed(&held), None, "a live lease");
    world.host.advance(HALF_AN_HOUR + 1);
    let lapsed = world.engine().lease_lapsed(&held);
    let words = lapsed.expect("the lease lapsed");
    assert!(words.contains(LAUNCH), "{words}");
    offer(&world, &store, 1);
    assert_eq!(world.engine().lease_lapsed(&held), None, "a renewed lease");
}

#[test]
fn a_replaced_lease_stops_its_place_before_it_is_dropped() {
    let (world, store) = world();
    let (place, _) = launched(&world, &store);
    let held = world.store.held(&place).expect("the place");
    offer(&world, &store, 2);
    let words = world.engine().lease_lapsed(&held);
    let words = words.expect("no leave to go on");
    assert!(words.contains("offered again"), "{words}");
}

#[test]
fn a_place_whose_lease_cannot_be_read_starts_nothing() {
    let (world, store) = world();
    let (place, _) = launched(&world, &store);
    let held = world.store.held(&place).expect("the place");
    store.unreadable(Some("the disk is gone"));
    let words = world.engine().lease_lapsed(&held);
    let words = words.expect("no leave to go on");
    assert!(words.contains("the disk is gone"), "{words}");
}

#[test]
fn a_replaced_lease_drops_its_place() {
    let (world, store) = world();
    let (_, id) = launched(&world, &store);
    offer(&world, &store, 2);
    assert_eq!(decide(&world).dropped, std::slice::from_ref(&id));
    let ended = ("v10.PlaceEnded", "dropped".to_string(), 1);
    assert_eq!(ends(&store, &id), [ended], "one end, under its own lease");
}

#[test]
fn a_replaced_lease_waits_for_a_place_that_cannot_be_read() {
    let (world, store) = world();
    let (_, id) = launched(&world, &store);
    offer(&world, &store, 2);
    world.drives.host().unreadable(Some("the disk is gone"));
    let decided = decide(&world);
    assert_eq!((decided.dropped.len(), decided.taken.len()), (0, 0));
    assert_eq!(decided.left.len(), 1, "{decided:?}");
    assert!(
        decided.left[0].2.contains("the disk is gone"),
        "{decided:?}"
    );
    assert_eq!(ends(&store, &id), []);
    world.drives.host().unreadable(None);
    assert_eq!(decide(&world).dropped, [id]);
}

/// flume host stops in the setup of a leased launch, and planning offers the
/// launch at the next lease: it is not taken while the old place is still
/// being made, and is not lost.
#[test]
fn a_newer_lease_waits_for_a_place_that_is_being_made() {
    let (world, store) = world();
    offer(&world, &store, 1);
    assert_eq!(decide(&world).taken.len(), 1, "the take");
    world.place.hold_readiness().halt("flume host stops");
    let cut = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| decide(&world)));
    assert!(cut.is_err(), "the setup was not cut off");
    let place = PlaceId::new(flume_fakes::place_location(REPOSITORY, "fix--one"));
    let held = world.store.held(&place).expect("the place in the making");
    assert!(matches!(held.phase, Phase::Making { .. }));

    offer(&world, &store, 2);
    let decided = decide(&world);
    assert_eq!((decided.dropped.len(), decided.taken.len()), (0, 0));
    assert_eq!(decided.left.len(), 1, "{decided:?}");

    world.place.hold_readiness().open();
    world.host.restart();
    world.engine().settle(None);
    let (mut dropped, mut launched, mut refused) = (0, 0, 0);
    for _ in 0..3 {
        let decided = decide(&world);
        dropped += decided.dropped.len();
        launched += decided.launched.len();
        refused += decided.refused.len();
    }
    assert_eq!((dropped, launched, refused), (1, 1, 0));
}

#[test]
fn a_take_is_not_refused_while_a_store_cannot_be_read() {
    let (world, store) = world();
    offer(&world, &store, 1);
    assert_eq!(decide(&world).taken.len(), 1, "the take");
    world.drives.host().unreadable(Some("the disk is gone"));
    let why = world.engine().decide_offers(DRIVE, HOST);
    let why = why.expect_err("the place cannot be read");
    assert!(why.contains("the disk is gone"), "{why}");
    assert!(store.events().iter().all(|event| event.end().is_none()));
    world.drives.host().unreadable(None);
    assert_eq!(decide(&world).launched.len(), 1, "launched once it is read");
}
