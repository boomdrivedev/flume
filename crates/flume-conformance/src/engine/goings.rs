//! How a place goes where a store refuses a write or does not read: nothing
//! of it is lost, and no other place waits for it
//! (an-act-is-done-only-after-its-event-is-committed, places-are-independent).

use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::Answer;
use flume_seams::*;

const FULL: &str = "the disk is full";

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "goings: a removal whose end the store refuses keeps its place registered, and ends once the store takes it",
            cites: &["77", "81"],
            run: a_removals_end_that_the_store_refuses,
        },
        Scenario {
            name: "goings: a close whose end the store refuses is recorded as it was at the next settle",
            cites: &["77", "31"],
            run: a_closes_end_that_the_store_refuses,
        },
        Scenario {
            name: "goings: a place whose records do not read is named by status and holds back no other",
            cites: &["77"],
            run: a_place_whose_records_do_not_read,
        },
    ]
}

/// Each act of `kind` in the store, in order: how it ended, or none.
fn outcomes(world: &World, kind: &str) -> Vec<Option<String>> {
    let events = world.drive.events();
    let text =
        |event: &Event, key: &str| event.args()[key].as_str().unwrap_or_default().to_string();
    let begun = events
        .iter()
        .filter(|event| event.name() == "v10.ActStarted" && text(event, "kind") == kind);
    begun
        .map(|act| {
            let ends = |event: &&Event| {
                event.name() == "v10.ActEnded" && text(event, "act_id") == text(act, "act_id")
            };
            events.iter().find(ends).map(|end| text(end, "outcome"))
        })
        .collect()
}

fn a_removals_end_that_the_store_refuses(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("build", Some(Deliverable::Commits), "one")?;
    let stopped = world.engine().stop(&id, true);
    ensure!(stopped.refusal().is_none(), "the stop: {stopped:?}");
    world.drive.refuse_holding("v10.ActEnded", Some(FULL));
    world.engine().drop_place(&id, true);
    ensure!(!world.place.exists(&id.0), "the worktree stands");
    ensure_eq!(outcomes(&world, "remove_place"), vec![None], "the removals");
    let of = world.engine().places_of_drive(LOCAL_DRIVE)?;
    ensure_eq!(
        of.len(),
        1,
        "the places registered while its end is refused"
    );

    world.drive.refuse_holding("v10.ActEnded", None);
    for _ in 0..2 {
        world.engine().settle(None);
        world.confirm_all();
    }
    world.engine().settle(None);
    ensure_eq!(
        outcomes(&world, "remove_place"),
        vec![Some("done".to_string())],
        "the removals once the store takes their ends"
    );
    let of = world.engine().places_of_drive(LOCAL_DRIVE)?;
    ensure_eq!(of, Vec::<String>::new(), "the places registered after");
    Ok(())
}

fn a_closes_end_that_the_store_refuses(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("build", Some(Deliverable::Commits), "one")?;
    world.drive.refuse_holding("v10.ActEnded", Some(FULL));
    world.engine().stop(&id, true);
    ensure_eq!(world.terminal.log.count("close"), 1, "the agents closed");
    ensure_eq!(outcomes(&world, "close_agent"), vec![None], "the closes");

    world.drive.refuse_holding("v10.ActEnded", None);
    world.settle(&id);
    ensure_eq!(
        outcomes(&world, "close_agent"),
        vec![Some("done".to_string())],
        "the closes once the store takes their ends"
    );
    ensure_eq!(world.terminal.log.count("close"), 1, "the closes asked");
    Ok(())
}

fn a_place_whose_records_do_not_read(_: &()) -> Outcome {
    let world = World::new();
    world.begun("build", Some(Deliverable::Commits), "one")?;
    let one = world.engine().places_of_drive(LOCAL_DRIVE)?.remove(0);
    let two = world.begun("build", Some(Deliverable::Commits), "two")?;
    let unread = "an event of a later flume";
    world.drives.host().unreadable_place(&one, Some(unread));

    let open = world.engine().places_of_drive(LOCAL_DRIVE)?;
    ensure_eq!(open.len(), 1, "the places whose queues open");
    ensure!(open[0] != one, "the place that does not read opens");
    let Answer::Status { places, host, .. } = world.engine().status(None) else {
        return Err("status gave no status".into());
    };
    let shown: Vec<_> = places.iter().map(|place| place.place.clone()).collect();
    ensure_eq!(shown, vec![two.clone()], "the places that status shows");
    let named: Vec<_> = host
        .unread_places
        .iter()
        .map(|of| (of.place.as_str(), of.reason.as_str()))
        .collect();
    ensure_eq!(named, vec![(one.as_str(), unread)], "the unread places");
    let stopped = world.engine().stop(&two, true);
    ensure!(stopped.refusal().is_none(), "the other's stop: {stopped:?}");
    Ok(())
}
