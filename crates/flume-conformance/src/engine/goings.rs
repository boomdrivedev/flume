//! How a place goes where a store refuses a write or does not read: nothing
//! of it is lost, and no other place waits for it
//! (an-act-is-done-only-after-its-event-is-committed, places-are-independent).

use super::base_places::{forecast_conflict, mend, mend_fix, spring_mended, train_naming};
use super::command_stages::begun_move;
use super::launch_offers::launched_from;
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Answer, Retry};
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
            name: "goings: a launch that ends removes only what the store says it made: a worktree and a branch that stood before a refused make stay, with the work in them",
            cites: &["8", "17"],
            run: a_launch_that_ends_removes_only_what_it_made,
        },
        Scenario {
            name: "goings: a close whose end the store refuses is recorded as it was at the next settle",
            cites: &["77", "31"],
            run: a_closes_end_that_the_store_refuses,
        },
        Scenario {
            name: "goings: a place that the computer's own store does not let go of still reads, and goes once it does",
            cites: &["77", "81"],
            run: a_letting_go_that_the_store_refuses,
        },
        Scenario {
            name: "goings: a base place waits while its fix does not read, and a fix that ended while its base does not read",
            cites: &["77"],
            run: a_fix_or_its_base_that_does_not_read,
        },
        Scenario {
            name: "goings: a place that does not read holds its base place's submission and drop; its caller's forced drop records its end alone, and the base place is submitted",
            cites: &["77", "203", "204"],
            run: a_place_that_does_not_read_is_dropped_by_force,
        },
        Scenario {
            name: "goings: a base place whose launch is offered again goes on at the newer lease while a place on its branch does not read, which is not ended",
            cites: &["52", "204"],
            run: a_newer_lease_waits_for_no_place_on_its_branch,
        },
        Scenario {
            name: "goings: a base place's fix that landed and then stops reading has landed on its base place",
            cites: &["203"],
            run: a_landed_fix_that_stops_reading_has_landed,
        },
        Scenario {
            name: "goings: a close whose end the store refuses is recorded after a retry began the next start",
            cites: &["77", "31"],
            run: a_closes_end_said_after_the_next_start,
        },
        Scenario {
            name: "goings: a command whose terminal can neither close nor read it has ended once its exit was heard",
            cites: &["31", "223"],
            run: a_command_that_no_terminal_reads,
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
    let begun = events.iter().filter(|event| {
        event.name() == "v10.ExternalCallStarted" && text(event, "call_type") == kind
    });
    begun
        .map(|act| {
            let ends = |event: &&Event| {
                event.name() == "v10.ExternalCallFinished"
                    && text(event, "call_id") == text(act, "call_id")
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
    world
        .drive
        .refuse_holding("v10.ExternalCallFinished", Some(FULL));
    world.engine().drop_place(&id, true);
    ensure!(!world.place.exists(&id.0), "the worktree stands");
    ensure_eq!(
        outcomes(&world, "remove_worktree"),
        vec![None],
        "the removals"
    );
    let of = world.engine().places_of_drive(LOCAL_DRIVE)?;
    ensure_eq!(
        of.len(),
        1,
        "the places registered while its end is refused"
    );

    world.drive.refuse_holding("v10.ExternalCallFinished", None);
    for _ in 0..2 {
        world.engine().settle(None);
        world.confirm_all();
    }
    world.engine().settle(None);
    ensure_eq!(
        outcomes(&world, "remove_worktree"),
        vec![Some("done".to_string())],
        "the removals once the store takes their ends"
    );
    let of = world.engine().places_of_drive(LOCAL_DRIVE)?;
    ensure_eq!(of, Vec::<String>::new(), "the places registered after");
    Ok(())
}

fn a_launch_that_ends_removes_only_what_it_made(_: &()) -> Outcome {
    // What stands before a launch refuses it before anything is recorded.
    let world = World::new();
    let id = World::id("fix", "one");
    let base = world.commit("main", &["README.md"]);
    let stood = world.place.make(REPOSITORY, &base, "fix/theirs", &id.0);
    ensure_eq!(stood, MakeOutcome::Made, "what stood before");
    ends_refused(&world, &launch("fix", "one", Some("x")), "already stands")?;
    ensure!(world.place.exists(&id.0), "what stood there was removed");
    let head = world.git.branch_head(REPOSITORY, "fix/theirs");
    ensure!(head.is_some(), "the branch that stood was removed");
    ensure_eq!(launches(&world), 0, "the launches recorded");

    let train = |world: &World| {
        let kinds = vec![kind("train", true, vec![])];
        world.kinds.set_kinds(REPOSITORY, kinds);
        launch("train", "spring", None)
    };
    let world = World::new();
    let spring = train(&world);
    let base = world.commit("main", &["README.md"]);
    let made = world
        .place
        .make(REPOSITORY, &base, "train/spring", "/elsewhere");
    ensure_eq!(made, MakeOutcome::Made, "the branch that stood before");
    ends_refused(&world, &spring, "already exists")?;
    ensure_eq!(world.queue.log.count("close"), 0, "the branches closed");
    ensure_eq!(launches(&world), 0, "the launches recorded");

    // What the merge queue refuses to open was not made by the launch.
    let world = World::new();
    let spring = train(&world);
    let reason = "the branch stands already".to_string();
    let refused = BranchOpened::Refused { reason };
    world.queue.answer_open(REPOSITORY, "train/spring", refused);
    ends_refused(&world, &spring, FULL)?;
    ensure_eq!(world.queue.log.count("close"), 0, "the branches closed");
    Ok(())
}

/// How many launches the drive's store holds.
fn launches(world: &World) -> usize {
    let events = world.drive.events();
    let launched = events
        .iter()
        .filter(|event| event.name().ends_with(".PlaceLaunched"));
    launched.count()
}

/// Asks `launch`, which is refused in words that hold `said` while the store
/// refuses its end; the settles after it leave no place of it.
fn ends_refused(world: &World, launch: &Launch, said: &str) -> Outcome {
    world.drive.refuse_holding("v10.PlaceEnded", Some(FULL));
    let answer = world.engine().launch(launch);
    let words = answer.refusal().unwrap_or_default();
    ensure!(words.contains(said), "the launch: {answer:?}");
    world.drive.refuse_holding("v10.PlaceEnded", None);
    for _ in 0..2 {
        world.engine().settle(None);
    }
    let open = world.engine().places_of_drive(LOCAL_DRIVE)?;
    ensure_eq!(open, Vec::<String>::new(), "the places after it ended");
    Ok(())
}

fn a_closes_end_that_the_store_refuses(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("build", Some(Deliverable::Commits), "one")?;
    world
        .drive
        .refuse_holding("v10.ExternalCallFinished", Some(FULL));
    world.engine().stop(&id, true);
    ensure_eq!(world.terminal.log.count("close"), 1, "the agents closed");
    ensure_eq!(outcomes(&world, "close_agent"), vec![None], "the closes");

    world.drive.refuse_holding("v10.ExternalCallFinished", None);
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

    let dropped = world.engine().drop_place(&World::id("build", "one"), false);
    let why = dropped.refusal().unwrap_or_default();
    ensure!(why.contains(unread), "the drop of the one: {dropped:?}");
    Ok(())
}

fn a_letting_go_that_the_store_refuses(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("build", Some(Deliverable::Commits), "one")?;
    let own = world.drives.host();
    own.refuse_recording("v1.PlaceUnregistered", Some(FULL));
    world.engine().drop_place(&id, true);
    for _ in 0..2 {
        world.engine().settle(None);
        world.confirm_all();
    }
    world.engine().settle(None);
    let Answer::Status { host, .. } = world.engine().status(None) else {
        return Err("status gave no status".into());
    };
    ensure_eq!(host.unread_places, vec![], "the places that do not read");
    let of = world.engine().places_of_drive(LOCAL_DRIVE)?;
    ensure_eq!(of.len(), 1, "the places registered while it is refused");

    own.refuse_recording("v1.PlaceUnregistered", None);
    world.engine().settle(None);
    let of = world.engine().places_of_drive(LOCAL_DRIVE)?;
    ensure_eq!(of, Vec::<String>::new(), "the places registered after");
    let removals = outcomes(&world, "remove_worktree");
    ensure!(
        removals.iter().all(|end| end.as_deref() == Some("done")),
        "the removals: {removals:?}"
    );
    Ok(())
}

fn a_fix_or_its_base_that_does_not_read(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    world.commit("main", &["README.md"]);
    forecast_conflict(&world, &[])?;
    world.settle(&spring);
    let fix = mend_fix(1);
    let of = |id: &PlaceId| {
        let held = world.held(id);
        let trace = held.and_then(|held| held.trace);
        trace.map(|of| of.trace).ok_or("no such place")
    };
    let (base, one) = (of(&spring)?, of(&fix)?);
    let own = world.drives.host();
    let ended = || {
        let held = world.held(&spring).ok_or("no base place")?;
        Ok::<_, String>(
            held.fixes
                .iter()
                .map(|fix| fix.ended.clone())
                .collect::<Vec<_>>(),
        )
    };

    own.unreadable_place(&one, Some("an event of a later flume"));
    let engine = world.engine();
    let submitted = engine.retry(&spring, Retry::Submission, None, false);
    for answer in [submitted, engine.drop_place(&spring, true)] {
        let why = answer.refusal().unwrap_or_default();
        ensure!(
            why.contains("mend--spring-1 --force"),
            "the act on its base place: {answer:?}"
        );
    }
    for _ in 0..2 {
        world.settle(&spring);
    }
    ensure_eq!(
        ended()?,
        vec![FixEnded::Live],
        "the fixes while one is unread"
    );

    own.unreadable_place(&one, None);
    own.unreadable_place(&base, Some("an event of a later flume"));
    world.engine().drop_place(&fix, true);
    world.engine().settle(None);
    ensure!(
        world.held(&fix).is_some(),
        "the fix went with no word of its end"
    );
    own.unreadable_place(&base, None);
    world.engine().settle(None);
    ensure_eq!(ended()?[0], FixEnded::Dropped, "how the fix ended");
    Ok(())
}

fn a_place_that_does_not_read_is_dropped_by_force(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    world.commit("main", &["README.md"]);
    forecast_conflict(&world, &[])?;
    world.settle(&spring);
    let fix = mend_fix(1);
    let held = world.held(&fix).ok_or("no fix")?;
    let one = held.trace.ok_or("no trace")?.trace;
    let unread = "an event of a later flume";
    world.drives.host().unreadable_place(&one, Some(unread));
    let of_fix = || {
        let events = world.drive.events();
        let mut names = vec![];
        for event in events.iter().filter(|event| event.place() == Some(&one)) {
            names.push(event.name().to_string());
        }
        names
    };
    let before = of_fix();

    let kept = world.engine().drop_place(&fix, false);
    let why = kept.refusal().unwrap_or_default();
    ensure!(why.contains(unread) && why.contains("--force"), "{kept:?}");
    ensure_eq!(of_fix(), before, "its events after a drop with no force");
    let closes = world.terminal.log.count("close");
    let dropped = world.engine().drop_place(&fix, true);
    ensure!(dropped.refusal().is_none(), "the forced drop: {dropped:?}");
    let mut due = before;
    due.push("v10.PlaceEnded".into());
    ensure_eq!(of_fix(), due, "its events after the forced drop");
    ensure!(world.place.exists(&fix.0), "its worktree went");
    let head = world.git.branch_head(REPOSITORY, &held.place.branch);
    ensure!(head.is_some(), "its branch went");
    ensure_eq!(world.terminal.log.count("close"), closes, "the closes");

    let submits = world.queue.log.count("submit");
    world.settle(&spring);
    let submitted = world
        .engine()
        .retry(&spring, Retry::Submission, None, false);
    ensure!(submitted.refusal().is_none(), "the submit: {submitted:?}");
    world.settle(&spring);
    ensure_eq!(world.queue.log.count("submit"), submits + 1, "the submits");
    Ok(())
}

fn a_newer_lease_waits_for_no_place_on_its_branch(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    world.terminal.add_session("ops", AgentState::Waiting);
    world
        .kinds
        .set_kinds(REPOSITORY, vec![train_naming("mend", None), mend()]);
    let half_an_hour = 30 * 60;
    let first = Offer {
        kind: "train".into(),
        name: "spring".into(),
        ..Offer::new("launch-a", 1, world.host.now() + half_an_hour)
    };
    let spring = launched_from(&world, &first)?;
    world.commit("main", &["README.md"]);
    forecast_conflict(&world, &[])?;
    world.settle(&spring);
    let fix = mend_fix(1);
    let held = world.held(&fix).ok_or("no fix")?;
    let one = held.trace.ok_or("no trace")?.trace;
    let store = world.offers_drive();
    for drive in [&world.drives.host(), &store] {
        drive.unreadable_place(&one, Some("an event of a later flume"));
    }

    world.bring_offer(&Offer { lease: 2, ..first });
    let head = world.git.branch_head(REPOSITORY, "train/spring");
    let (mut dropped, mut launched) = (0, 0);
    for _ in 0..4 {
        let decided = world.decide_offers()?;
        store.settle();
        ensure!(decided.refused.is_empty(), "a refused launch: {decided:?}");
        dropped += decided.dropped.len();
        launched += decided.launched.len();
    }
    ensure_eq!((dropped, launched), (1, 1), "the base places");
    let now = world.git.branch_head(REPOSITORY, "train/spring");
    ensure_eq!(now, head, "the base place's branch");
    let ended = |event: &Event| event.end().is_some() && event.place() == Some(one.as_str());
    ensure!(
        !store.events().iter().any(ended),
        "the place on the branch was ended"
    );
    Ok(())
}

/// The landing of a base place's fix stands in its drive's store, and the fix
/// stops reading before its base place is told.
fn a_landed_fix_that_stops_reading_has_landed(_: &()) -> Outcome {
    let world = World::new();
    let spring = spring_mended(&world, None)?;
    world.commit("main", &["README.md"]);
    forecast_conflict(&world, &[])?;
    world.settle(&spring);
    let held = world.held(&mend_fix(1)).ok_or("no fix")?;
    let one = held.trace.ok_or("no trace")?.trace;
    let commit = flume_fakes::commit(7);
    let ended = Event::read(
        "v10.PlaceEnded",
        serde_json::json!({
            "place_id": one,
            "launch_id": null,
            "lease_number": null,
            "outcome": "landed",
            "landed_revision": commit.0,
            "branch_head": null,
            "is_branch_kept": false,
            "had_nothing_to_land": false,
            "reason": null,
            "cause": "0a".repeat(16),
            "at": rfc3339_of(world.host.now()),
        }),
    );
    let ended = ended.map_err(|why| why.to_string())?;
    world.drive.commit_as_another_host(&[ended]);
    let host = world.drives.host();
    host.unreadable_place(&one, Some("an event of a later flume"));
    world.settle(&spring);
    let base = world.held(&spring).ok_or("no base place")?;
    let due = FixEnded::Landed { commit };
    ensure_eq!(base.fixes[0].ended, due, "how the fix ended");
    ensure_eq!(
        base.submission.waiting,
        None,
        "what the base place waits on"
    );
    Ok(())
}

fn a_closes_end_said_after_the_next_start(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("build", Some(Deliverable::Commits), "one")?;
    world
        .drive
        .refuse_holding("v10.ExternalCallFinished", Some(FULL));
    world.engine().stop(&id, true);
    let retried = world
        .engine()
        .retry(&id, Retry::Stage("work".into()), None, false);
    let opened = world.terminal.log.count("open");
    ensure_eq!(opened, 2, format!("the agents opened: {retried:?}"));
    ensure_eq!(world.terminal.log.count("close"), 1, "the agents closed");
    world.drive.refuse_holding("v10.ExternalCallFinished", None);
    world.settle(&id);
    let closes = outcomes(&world, "close_agent");
    ensure_eq!(
        closes.first(),
        Some(&Some("done".to_string())),
        "the close of the first start"
    );
    Ok(())
}

fn a_command_that_no_terminal_reads(_: &()) -> Outcome {
    let world = World::new();
    let id = begun_move(&world, "a")?;
    let run = World::identity("update", "a", "main.move#1/1", 1);
    world.terminal.refuse_close(&run);
    world.terminal.holds_nothing();
    let stopped = world.engine().stop(&id, false);
    ensure!(
        stopped.refusal().is_some(),
        "the stop while it runs: {stopped:?}"
    );
    world.terminal.send_exit(&run, Exit::Code { code: 2 });
    world.settle(&id);
    let held = world.held(&id).ok_or("no place")?;
    let mut starts = held.stages.iter().filter_map(|stage| stage.start.as_ref());
    ensure!(
        starts.all(|start| start.identity != run || start.exited()),
        "the run is live once its exit was heard"
    );
    Ok(())
}
