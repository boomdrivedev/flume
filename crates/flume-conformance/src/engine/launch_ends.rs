//! What the end of a launch holds in flume's store: the launch's id, why it
//! ended in flume's own words, and the head of the branch that flume keeps,
//! which a new launch can go on from
//! (a-places-launch-and-end-are-facts-of-flumes-store-alone,
//! a-branch-goes-only-when-its-base-holds-each-change-of-it).

use super::kept_branches::record;
use super::launch_offers::launched_from;
use super::question_moves::{answer_moves, asking_key, fix_asking, make_on};
use super::settling::{deliver_fix, fix_begun};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "launch ends: a_launch_and_its_end_hold_its_id: the launch and the end of a place launched with an id, and of one from an offer, hold the launch's id, and those of one launched with none hold none",
            cites: &["2", "102"],
            run: a_launch_and_its_end_hold_its_id,
        },
        Scenario {
            name: "launch ends: each_end_says_why: the end of a caller's drop, a member's drop, a replaced lease and a make that was refused each holds its reason, and a landing's holds none",
            cites: &["2", "102"],
            run: each_end_says_why,
        },
        Scenario {
            name: "launch ends: an_end_holds_the_head_of_kept_work: a dropped fix's end holds the head at which its branch is then kept, a launch that names it goes on there, a base place's holds the head of its work that has not landed, and a drop with no work of its own holds none",
            cites: &["2", "3", "67"],
            run: an_end_holds_the_head_of_kept_work,
        },
    ]
}

/// The place that `drive` holds under `launch`'s name, by its newest
/// launch.
fn facts(drive: &dyn DriveStore, name: &str) -> Result<PlaceFacts, String> {
    let named = drive.places()?.into_iter();
    named
        .filter(|place| place.launch.name == name)
        .max_by_key(|place| place.launch.launched_at.clone())
        .ok_or_else(|| format!("the store holds no place {name}"))
}

/// The end of the place `name` in `drive`.
fn end(drive: &dyn DriveStore, name: &str) -> Result<EndedFacts, String> {
    facts(drive, name)?
        .ended
        .ok_or_else(|| format!("the store holds no end of {name}"))
}

/// The place at `id` dropped by its caller.
fn drop_it(world: &World, id: &PlaceId) -> Outcome {
    let dropped = world.engine.drop_place(id, true);
    ensure!(dropped.refusal().is_none(), "the drop of {id}: {dropped:?}");
    Ok(())
}

fn a_launch_and_its_end_hold_its_id(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    launched(&world.engine.launch(&Launch {
        id: Some("try-1".into()),
        ..launch("fix", "one", Some("x"))
    }))?;
    launched(&world.engine.launch(&launch("fix", "two", Some("x"))))?;
    let live = world.host.now() + 30 * 60;
    let offered = launched_from(&world, &Offer::new("launch-a", 1, live))?;
    for id in [&World::id("fix", "one"), &World::id("fix", "two"), &offered] {
        drop_it(&world, id)?;
    }
    let store = world.offers_drive();
    for (drive, name, id) in [
        (&world.drive, "one", Some("try-1")),
        (&world.drive, "two", None),
        (&store, "store-drives", Some("launch-a")),
    ] {
        let place = facts(&**drive, name)?;
        let ended = end(&**drive, name)?;
        ensure_eq!(
            (
                place.launch.launch_id.as_deref(),
                ended.launch_id.as_deref()
            ),
            (id, id),
            format!("the ids of {name}")
        );
    }
    Ok(())
}

fn each_end_says_why(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    let one = fix_begun(&world, "one")?;
    drop_it(&world, &one)?;
    let two = fix_asking(&world, "two")?;
    make_on(&world, &two, &asking_key().to_string(), "drop", None, 1)?;
    answer_moves(&world)?;
    let three = fix_begun(&world, "three")?;
    deliver_fix(&world, &three);
    world.settle(&three);
    let live = world.host.now() + 30 * 60;
    let offer = Offer::new("launch-a", 1, live);
    launched_from(&world, &offer)?;
    world.bring_offer(&Offer { lease: 2, ..offer });
    let replaced = world.decide_offers()?;
    ensure_eq!(replaced.dropped.len(), 1, format!("{replaced:?}"));
    // Words past the most that an event holds are cut.
    let long = format!("no room on the disk {}", "x".repeat(9000));
    world.place.refuse_makes(&long);
    refused(&world.engine.launch(&launch("fix", "four", Some("x"))))?;
    let store = world.offers_drive();
    for (drive, name, outcome, why) in [
        (
            &world.drive,
            "one",
            "dropped",
            Some("its caller dropped it"),
        ),
        (&world.drive, "two", "dropped", Some("a member dropped it")),
        (&world.drive, "three", "landed", None),
        (&world.drive, "four", "refused", Some("no room on the disk")),
        (&store, "store-drives", "dropped", Some("at lease 2")),
    ] {
        let ended = end(&**drive, name)?;
        ensure_eq!(ended.outcome, outcome, format!("the end of {name}"));
        match (&ended.reason, why) {
            (None, None) => {}
            (Some(reason), Some(why)) => {
                ensure!(reason.contains(why), "why {name} ended: {reason}");
                ensure!(
                    reason.chars().count() <= 8000,
                    "the reason of {name} is longer than its field"
                );
            }
            (reason, _) => return Err(format!("why {name} ended: {reason:?}")),
        }
    }
    Ok(())
}

fn an_end_holds_the_head_of_kept_work(_: &()) -> Outcome {
    let world = World::new();
    // Under a watch the drop settles nothing first, which would submit it.
    world.keep_watch();
    let one = fix_begun(&world, "one")?;
    let head = world.commit("fix/one", &["fixed.rs"]);
    drop_it(&world, &one)?;
    let kept = record(&world, "fix/one").ok_or("no branch was kept")?;
    let ended = end(&*world.drive, "one")?;
    ensure_eq!(
        (ended.head.as_deref(), &kept.head),
        (Some(head.0.as_str()), &head),
        "the head of the end and of the kept branch"
    );
    let two = fix_begun(&world, "two")?;
    drop_it(&world, &two)?;
    ensure_eq!(end(&*world.drive, "two")?.head, None, "a fix with no work");
    // A time later, so the newest launch of the name is the next one.
    world.host.advance(60);
    launched(&world.engine.launch(&Launch {
        id: Some("try-2".into()),
        take_up: ended.head.map(Revision::new),
        ..launch("fix", "one", Some("x"))
    }))?;
    ensure_eq!(
        world.git.branch_head(REPOSITORY, "fix/one"),
        Some(head.clone()),
        "the branch that the new place stands on"
    );
    drop_it(&world, &one)?;
    ensure_eq!(
        end(&*world.drive, "one")?.head,
        Some(head.0.clone()),
        "the end of the place that went on"
    );
    // A launch refused once it is committed names the branch that it would
    // have taken up, which stands with its record.
    world.host.advance(60);
    world.place.refuse_makes("no room on the disk");
    refused(&world.engine.launch(&Launch {
        take_up: Some(head.clone()),
        ..launch("fix", "one", Some("x"))
    }))?;
    let ended = end(&*world.drive, "one")?;
    ensure_eq!(
        (ended.outcome.as_str(), ended.head.as_deref()),
        ("refused", Some(head.0.as_str())),
        "the refused launch's end"
    );
    ensure_eq!(
        record(&world, "fix/one").map(|kept| kept.head),
        Some(head),
        "the kept branch's record"
    );
    let base = World::new();
    let spring = super::base_places::train_on(&base, "spring", "main")?;
    let head = base.commit("train/spring", &["landed.rs"]);
    drop_it(&base, &spring)?;
    let ended = end(&*base.drive, "spring")?;
    ensure_eq!(ended.head, Some(head.0), "a base place's work");
    let summer = super::base_places::train_on(&base, "summer", "main")?;
    drop_it(&base, &summer)?;
    let ended = end(&*base.drive, "summer")?;
    ensure_eq!(ended.head, None, "a base place with no work");
    Ok(())
}
