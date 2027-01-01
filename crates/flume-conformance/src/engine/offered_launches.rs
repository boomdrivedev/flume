//! A launch that planning offers, once a place of it landed: each other
//! copy of its work on this host is dropped, whatever its lease, and no
//! offer of it is taken or declined
//! (one-host-at-a-time-holds-a-launchs-numbered-lease,
//! every-act-of-flume-is-safe-to-repeat).

use super::launch_offers::launched_from;
use super::selected::PLACE_ENDED;
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_fakes::{commit, Plan};
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "offered launches: a_landed_launch_is_offered_to_no_one: an offer at lease 2 of a launch whose place of lease 1 landed on another host is neither taken nor declined, and launches nothing",
            cites: &["102"],
            run: a_landed_launch_is_offered_to_no_one,
        },
        Scenario {
            name: "offered launches: a_landing_drops_the_launchs_other_places: another host's landing under lease 1 drops this host's place of the launch under lease 2 once, its end naming the commit, and a place of another launch goes on",
            cites: &["102"],
            run: a_landing_drops_the_launchs_other_places,
        },
        Scenario {
            name: "offered launches: a_drop_elsewhere_drops_no_other_place: another host's place of the launch that was dropped leaves this host's place at work",
            cites: &["102"],
            run: a_drop_elsewhere_drops_no_other_place,
        },
        Scenario {
            name: "offered launches: a_place_that_landed_is_not_dropped: this host's place whose landing no settle read yet ends landed with its own commit when another host's landing comes",
            cites: &["102"],
            run: a_place_that_landed_is_not_dropped,
        },
    ]
}

/// The place of another host under lease 1 of `launch-a`.
const THEIRS: &str = "4bf92f3577b34da6a3ce929d0e0e4736";

/// The place [`THEIRS`], ended by `outcome` at `commit`, as its host tells
/// it.
fn theirs(world: &World, outcome: &str, commit: Option<Revision>) -> PlaceFacts {
    let at = rfc3339_of(world.host.now());
    let mut place = PlaceFacts::launched(
        THEIRS,
        Some(LeaseFacts {
            launch: "launch-a".into(),
            number: 1,
        }),
        LaunchFacts {
            name: "store-drives".into(),
            kind: "flume/fix@1".into(),
            repository: Some(OFFERED.into()),
            branch: "fix/store-drives".into(),
            base: "main".into(),
            launched_at: at.clone(),
            stream: Some(DEFAULT_STREAM.into()),
            priority: Some(0),
            launch_id: Some("launch-a".into()),
            elaboration: None,
        },
    );
    place.ended = Some(EndedFacts {
        outcome: outcome.into(),
        commit: commit.map(|commit| commit.0),
        ended_at: at,
        launch_id: Some("launch-a".into()),
        reason: None,
        head: None,
    });
    place
}

/// The launch and the end of `place`, brought into the offered drive's
/// store as its sync brings them.
fn bring(world: &World, place: &PlaceFacts) -> Outcome {
    let launch = place.launched_event().ok_or("no launch")?;
    let end = place.ended_event().ok_or("no end")?;
    world.offers_drive().commit_as_another_host(&[launch, end]);
    Ok(())
}

/// An offer of `launch` at `lease`, live for half an hour.
fn offer(world: &World, launch: &str, lease: i64) -> Offer {
    Offer::new(launch, lease, world.host.now() + 30 * 60)
}

/// Each end that the offered drive's store holds of the place `id`.
fn ends(world: &World, id: &str) -> Vec<Event> {
    let events = world.offers_drive().events().into_iter();
    events
        .filter(|event| event.name() == PLACE_ENDED && event.place() == Some(id))
        .collect()
}

/// The id in the store of the place at `id`.
fn store_id(world: &World, id: &PlaceId) -> Result<String, String> {
    let status = world.status(id)?;
    status
        .store_id
        .ok_or_else(|| format!("status names no id of {id} in the store"))
}

fn a_landed_launch_is_offered_to_no_one(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    bring(&world, &theirs(&world, "landed", Some(commit(9))))?;
    world.bring_offer(&offer(&world, "launch-a", 2));
    for _ in 0..2 {
        world.decide_offers()?;
    }
    ensure_eq!(world.takes(), vec![], "the takes");
    ensure_eq!(world.declines(), vec![], "the declines");
    ensure!(world.store.places().is_empty(), "a place was launched");
    Ok(())
}

fn a_landing_drops_the_launchs_other_places(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    let id = launched_from(&world, &offer(&world, "launch-a", 2))?;
    let other = launched_from(
        &world,
        &Offer {
            name: "beside".into(),
            ..offer(&world, "launch-b", 1)
        },
    )?;
    let place = store_id(&world, &id)?;
    let closes = world.terminal.log.count("close");
    let landed = theirs(&world, "landed", Some(commit(9)));
    bring(&world, &landed)?;
    let decided = world.decide_offers()?;
    ensure_eq!(decided.dropped, vec![place.clone()], "the places dropped");
    bring(&world, &landed)?;
    let again = world.decide_offers()?;
    ensure_eq!(again.dropped, Vec::<String>::new(), "dropped again");
    let ends = ends(&world, &place);
    ensure_eq!(ends.len(), 1, "the ends of the place");
    ensure_eq!(
        ends[0].args()["outcome"],
        serde_json::json!("dropped"),
        "the place's end"
    );
    let words = ends[0].args()["reason"]["text"].to_string();
    ensure!(
        words.contains(&commit(9).0),
        "the end names not the commit that landed: {words}"
    );
    ensure!(
        world.terminal.log.count("close") > closes,
        "the place's agent was not ended"
    );
    ensure_eq!(
        world.held(&other).map(|held| held.phase),
        Some(Phase::Live),
        "the place of the other launch"
    );
    Ok(())
}

fn a_drop_elsewhere_drops_no_other_place(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    let id = launched_from(&world, &offer(&world, "launch-a", 2))?;
    bring(&world, &theirs(&world, "dropped", None))?;
    let decided = world.decide_offers()?;
    ensure_eq!(decided.dropped, Vec::<String>::new(), "the places dropped");
    ensure_eq!(
        world.held(&id).map(|held| held.phase),
        Some(Phase::Live),
        "this host's place"
    );
    Ok(())
}

fn a_place_that_landed_is_not_dropped(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = launched_from(&world, &offer(&world, "launch-a", 2))?;
    let place = store_id(&world, &id)?;
    world.commit("fix/store-drives", &["fix.rs"]);
    world.settle(&id);
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    world
        .queue
        .decide(REPOSITORY, "fix/store-drives", Plan::Land);
    let own = match world
        .queue
        .submissions(REPOSITORY, "fix/store-drives")
        .pop()
    {
        Some(Submission {
            state: SubmissionState::Landed { commit },
            ..
        }) => commit,
        other => return Err(format!("the place's submission is {other:?}")),
    };
    bring(&world, &theirs(&world, "landed", Some(commit(9))))?;
    let decided = world.decide_offers()?;
    ensure_eq!(decided.dropped, Vec::<String>::new(), "the places dropped");
    let ends = ends(&world, &place);
    ensure_eq!(ends.len(), 1, "the ends of the place");
    ensure_eq!(
        (
            ends[0].args()["outcome"].clone(),
            ends[0].args()["landed_revision"].clone()
        ),
        (serde_json::json!("landed"), serde_json::json!(own.0)),
        "the place's end"
    );
    Ok(())
}
