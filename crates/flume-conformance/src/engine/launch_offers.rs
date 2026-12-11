//! What flume host does with each launch that the cloud's planning offers
//! in a drive's store (a-launch-is-offered-only-to-hosts-that-can-take-it,
//! flume-takes-a-launch-only-under-a-lease-while-its-stream-has-room,
//! one-host-at-a-time-holds-a-launchs-numbered-lease): which offers are
//! open, and the take of an offer the host can run.

use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "launch offers: an_offer_past_its_expiry_is_left: an offer whose expiry is before the host's clock, of a repository the host keeps no clone of, is neither taken nor declined",
            cites: &["102"],
            run: an_offer_past_its_expiry_is_left,
        },
        Scenario {
            name: "launch offers: an_offer_another_host_took_is_left: an offer whose lease another host's settled take holds is neither taken nor declined",
            cites: &["102"],
            run: an_offer_another_host_took_is_left,
        },
        Scenario {
            name: "launch offers: only_the_newest_lease_is_open: of offers of one launch at leases 1 and 2, each live, the host takes lease 2 alone",
            cites: &["102"],
            run: only_the_newest_lease_is_open,
        },
        Scenario {
            name: "launch offers: a_host_takes_an_offer_it_can_run: an offer the host can run, decided twice while its commits wait to settle, is taken once under a new place's id, and no place is launched",
            cites: &["2", "102"],
            run: a_host_takes_an_offer_it_can_run,
        },
    ]
}

/// The fake host's clock half an hour on: a lease planning offers now.
fn half_an_hour(world: &World) -> Seconds {
    world.host.now() + 30 * 60
}

/// Whether `place` is a place's id in flume's store: 32 hexadecimal
/// digits.
fn a_places_id(place: &str) -> bool {
    place.len() == 32 && place.chars().all(|digit| digit.is_ascii_hexdigit())
}

/// launch-offers' "An offer past its expiry".
fn an_offer_past_its_expiry_is_left(_: &()) -> Outcome {
    let world = World::new();
    world.offers_drive().speak(VERSIONS);
    let past = world.host.now() - 60;
    world.bring_offer(&Offer::new("launch-a", 1, past));
    world.decide_offers()?;
    ensure_eq!(world.takes(), vec![], "the takes");
    ensure_eq!(world.declines(), vec![], "the declines");
    Ok(())
}

/// launch-offers' "An offer a settled take holds".
fn an_offer_another_host_took_is_left(_: &()) -> Outcome {
    let world = World::new();
    world.offers_drive().speak(VERSIONS);
    world.keep_clone();
    world.bring_offer(&Offer::new("launch-a", 1, half_an_hour(&world)));
    let theirs = "4bf92f3577b34da6a3ce929d0e0e4736";
    world.bring_take("launch-a", 1, theirs, OTHER_HOST);
    world.decide_offers()?;
    ensure_eq!(
        world.takes(),
        vec![(
            "launch-a".to_string(),
            1,
            theirs.to_string(),
            Some(OTHER_HOST.to_string())
        )],
        "the takes"
    );
    ensure_eq!(world.declines(), vec![], "the declines");
    Ok(())
}

/// launch-offers' "An offer at an older number".
fn only_the_newest_lease_is_open(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    let live = half_an_hour(&world);
    world.bring_offer(&Offer::new("launch-a", 1, live));
    world.bring_offer(&Offer::new("launch-a", 2, live));
    world.decide_offers()?;
    let takes = world.takes();
    ensure_eq!(takes.len(), 1, format!("the takes: {takes:?}"));
    ensure_eq!(takes[0].1, 2, "the lease taken");
    ensure_eq!(
        takes[0].3.as_deref(),
        Some(HOST_ID),
        "the host that took it"
    );
    Ok(())
}

/// launch-offers' "A take, and the same offer decided again".
fn a_host_takes_an_offer_it_can_run(_: &()) -> Outcome {
    let world = World::new();
    let store = world.offers_drive();
    world.keep_clone();
    store.hold_settling();
    world.bring_offer(&Offer::new("launch-a", 1, half_an_hour(&world)));
    let first = world.decide_offers()?;
    ensure_eq!(
        first.taken.len(),
        1,
        format!("the first decision: {first:?}")
    );
    let second = world.decide_offers()?;
    ensure!(
        second.taken.is_empty(),
        "the second decision took again: {second:?}"
    );
    let takes = world.takes();
    ensure_eq!(takes.len(), 1, format!("the copy's takes: {takes:?}"));
    let (launch, lease, place, host) = &takes[0];
    ensure_eq!(
        (launch.as_str(), *lease, host.as_deref()),
        ("launch-a", 1, Some(HOST_ID)),
        "the take"
    );
    ensure!(
        a_places_id(place),
        "the take's place is no place's id: {place}"
    );
    ensure_eq!(store.unsettled().len(), 1, "the takes unsettled");
    ensure_eq!(store.places()?, vec![], "the places of the store");
    ensure!(
        world.store.read_every().is_empty(),
        "a place was launched from an unsettled take"
    );
    Ok(())
}
