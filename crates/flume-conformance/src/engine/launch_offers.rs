//! What flume host does with each launch that the cloud's planning offers
//! in a drive's store (a-launch-is-offered-only-to-hosts-that-can-take-it,
//! flume-takes-a-launch-only-under-a-lease-while-its-stream-has-room,
//! one-host-at-a-time-holds-a-launchs-numbered-lease): which offers are
//! open, the take of an offer the host can run, and the decline of one it
//! cannot, naming the first thing it lacks.

use super::kind_sources::holds;
use super::labels::{labelled_kinds, placed, running, shared, waiting};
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
        Scenario {
            name: "launch offers: a_host_declines_naming_the_first_thing_it_lacks: offers of no clone, of a kind no lock records, naming an undeclared stream, into a full stream, and of no clone naming an undeclared stream are declined for their repository, kind, stream, room and repository",
            cites: &["4", "102"],
            run: a_host_declines_naming_the_first_thing_it_lacks,
        },
        Scenario {
            name: "launch offers: a_stream_with_a_stage_waiting_has_no_room: an offer into a stream where a stage waits for room is declined for room",
            cites: &["4", "102"],
            run: a_stream_with_a_stage_waiting_has_no_room,
        },
        Scenario {
            name: "launch offers: a_declined_offer_is_taken_once_it_can_be: an offer declined for room is declined once while the stream stays full, and taken once its running agent ends",
            cites: &["4", "102"],
            run: a_declined_offer_is_taken_once_it_can_be,
        },
        Scenario {
            name: "launch offers: a_store_of_no_version_five_is_given_no_decline: a store speaking versions 1, 2 and 4 is given no decline, and the host takes the offer it can run there",
            cites: &["102"],
            run: a_store_of_no_version_five_is_given_no_decline,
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

/// The offer of `launch` at lease 1, live for half an hour, `change`d.
fn offer(world: &World, launch: &str, change: impl FnOnce(&mut Offer)) -> Offer {
    let mut offer = Offer::new(launch, 1, half_an_hour(world));
    change(&mut offer);
    offer
}

/// The world of the room's scenarios: the offered drive's store speaking
/// every version, the clone of `acme/atlas` kept, the repository's kinds
/// `build`, `deploy` and `research`, and the stream `work` bounded at one
/// agent.
fn with_work(world: &World) {
    world.offers_drive().speak(VERSIONS);
    world.keep_clone();
    labelled_kinds(world);
    shared(world, "work", Some(1), &[]);
}

/// An offer of the kind `research` into the stream `work`.
fn into_work(world: &World, launch: &str) -> Offer {
    offer(world, launch, |offer| {
        offer.kind = "research".into();
        offer.stream = Some("work".into());
    })
}

/// launch-offers' "Each lack".
fn a_host_declines_naming_the_first_thing_it_lacks(_: &()) -> Outcome {
    let world = World::new();
    with_work(&world);
    holds(&world, "acme", "/kinds/acme", &[("review", 1, '1')]);
    let busy = placed(&world, "work", "research", "busy", 0)?;
    ensure!(running(&world, &busy), "the stream's one agent runs not");
    let offers = [
        offer(&world, "launch-repository", |offer| {
            offer.repository = "acme/gone".into();
        }),
        offer(&world, "launch-kind", |offer| {
            offer.kind = "acme/review@1".into();
        }),
        offer(&world, "launch-stream", |offer| {
            offer.kind = "research".into();
            offer.stream = Some("nowhere".into());
        }),
        into_work(&world, "launch-room"),
        offer(&world, "launch-both", |offer| {
            offer.repository = "acme/gone".into();
            offer.stream = Some("nowhere".into());
        }),
    ];
    for offer in &offers {
        world.bring_offer(offer);
    }
    world.decide_offers()?;
    let declines = world.declines();
    let lacks: Vec<(&str, &str, &str)> = declines
        .iter()
        .map(|(launch, _, host, lack, _)| (launch.as_str(), host.as_str(), lack.as_str()))
        .collect();
    ensure_eq!(
        lacks,
        vec![
            ("launch-repository", HOST_ID, "repository"),
            ("launch-kind", HOST_ID, "kind"),
            ("launch-stream", HOST_ID, "stream"),
            ("launch-room", HOST_ID, "room"),
            ("launch-both", HOST_ID, "repository"),
        ],
        "the declines"
    );
    let kind = &declines[1].4;
    ensure!(
        kind.contains("acme/review@1") && kind.contains("lock"),
        "the kind's decline names not the lock: {kind}"
    );
    ensure!(
        declines[0].4.contains("acme/gone"),
        "the repository's decline names not the repository: {}",
        declines[0].4
    );
    ensure!(
        declines[2].4.contains("nowhere"),
        "the stream's decline names not the stream: {}",
        declines[2].4
    );
    ensure_eq!(world.takes(), vec![], "the takes");
    Ok(())
}

/// launch-offers' "A stream with a stage waiting".
fn a_stream_with_a_stage_waiting_has_no_room(_: &()) -> Outcome {
    let world = World::new();
    with_work(&world);
    let first = placed(&world, "work", "research", "first", 0)?;
    let second = placed(&world, "work", "research", "second", 0)?;
    ensure!(running(&world, &first), "the first place runs not");
    ensure!(waiting(&world, &second), "the second place waits not");
    world.bring_offer(&into_work(&world, "launch-a"));
    world.decide_offers()?;
    let lacks: Vec<String> = world
        .declines()
        .into_iter()
        .map(|(_, _, _, lack, _)| lack)
        .collect();
    ensure_eq!(lacks, vec!["room".to_string()], "the declines' lacks");
    Ok(())
}

/// launch-offers' "The same lack, then room".
fn a_declined_offer_is_taken_once_it_can_be(_: &()) -> Outcome {
    let world = World::new();
    with_work(&world);
    placed(&world, "work", "research", "busy", 0)?;
    world.bring_offer(&into_work(&world, "launch-a"));
    world.decide_offers()?;
    world.decide_offers()?;
    let lacks: Vec<String> = world
        .declines()
        .into_iter()
        .map(|(_, _, _, lack, _)| lack)
        .collect();
    ensure_eq!(lacks, vec!["room".to_string()], "the declines' lacks");
    ensure_eq!(world.takes(), vec![], "the takes while the stream is full");
    world
        .terminal
        .kill(&World::identity("research", "busy", "work", 1));
    world.engine().settle(None);
    let decided = world.decide_offers()?;
    ensure_eq!(decided.taken.len(), 1, format!("the decision: {decided:?}"));
    ensure_eq!(world.declines().len(), 1, "the declines");
    let takes = world.takes();
    ensure_eq!(takes.len(), 1, "the takes");
    ensure_eq!(takes[0].3.as_deref(), Some(HOST_ID), "the take's host");
    Ok(())
}

/// drive-stores' "A store of versions 1, 2 and 4".
fn a_store_of_no_version_five_is_given_no_decline(_: &()) -> Outcome {
    let world = World::new();
    world.offers_drive().speak(&[1, 2, 4]);
    world.keep_clone();
    world.bring_offer(&offer(&world, "launch-gone", |offer| {
        offer.repository = "acme/gone".into();
    }));
    world.bring_offer(&offer(&world, "launch-kept", |_| {}));
    let decided = world.decide_offers()?;
    ensure_eq!(world.declines(), vec![], "the declines");
    ensure!(decided.declined.is_empty(), "declined: {decided:?}");
    let takes: Vec<(String, Option<String>)> = world
        .takes()
        .into_iter()
        .map(|(launch, _, _, host)| (launch, host))
        .collect();
    ensure_eq!(
        takes,
        vec![("launch-kept".to_string(), Some(HOST_ID.to_string()))],
        "the takes"
    );
    Ok(())
}
