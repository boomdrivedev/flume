//! The id that a caller gives a launch: the launch starts once for it,
//! however often and at whatever moment it is asked, a second ask is
//! answered with the place that the id has and how it ended, and a launch
//! whose maker is gone is finished; and the folder of a launched place,
//! which stands before its first stage and holds nothing of another place
//! (every-act-of-flume-is-safe-to-repeat,
//! a-launch-makes-one-place-whole-or-leaves-nothing).

use super::kept_branches::record;
use super::selected::{PLACE_ENDED, PLACE_LAUNCHED};
use super::settling::{deliver_fix, fix_begun};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::Answer;
use flume_fakes::Plan;
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "launch ids: a_launch_keeps_its_callers_id: a fix launched with an id has it in the store and in status and in no name of its own, and one launched with none has none and is refused when it is asked again",
            cites: &["2", "3"],
            run: a_launch_keeps_its_callers_id,
        },
        Scenario {
            name: "launch ids: an_id_the_store_cannot_hold_is_refused: an empty id, one with a space and one of 65 characters are refused, each naming the form of an id, with nothing committed or made",
            cites: &["2", "70"],
            run: an_id_the_store_cannot_hold_is_refused,
        },
        Scenario {
            name: "launch ids: a_refused_ask_leaves_its_id_free: an ask refused before its launch is committed leaves nothing in the store, and the same id then makes its place",
            cites: &["2", "70"],
            run: a_refused_ask_leaves_its_id_free,
        },
        Scenario {
            name: "launch ids: a_second_ask_answers_with_the_place_that_stands: an id asked again while its work runs answers with the place and its status and no end, and makes and starts nothing",
            cites: &["2", "3"],
            run: a_second_ask_answers_with_the_place_that_stands,
        },
        Scenario {
            name: "launch ids: a_second_ask_answers_with_how_it_ended: an id asked again after its work landed, was dropped or was refused answers with that end, its commit or its reason, and makes nothing",
            cites: &["2", "3"],
            run: a_second_ask_answers_with_how_it_ended,
        },
        Scenario {
            name: "launch ids: an_id_is_found_after_its_drive_is_attached: an id asked again once its drive is attached answers with the place that `local` holds",
            cites: &["2", "3"],
            run: an_id_is_found_after_its_drive_is_attached,
        },
        Scenario {
            name: "launch ids: an_ask_that_differs_changes_nothing: an id asked again with another brief, kind, base or name answers with the place that stands and names what differs, and once the place is gone says that the briefs were not compared",
            cites: &["2", "3"],
            run: an_ask_that_differs_changes_nothing,
        },
        Scenario {
            name: "launch ids: an_id_on_an_attached_drive_is_refused: a launch that names an attached drive is refused with an id, naming the drive, and made with none",
            cites: &["2", "70"],
            run: an_id_on_an_attached_drive_is_refused,
        },
        Scenario {
            name: "launch ids: two_asks_with_one_id_make_one_place: two asks with one id at one moment, under one name and under two, leave one launch and one worktree, and both name one place",
            cites: &["2", "3", "75"],
            run: two_asks_with_one_id_make_one_place,
        },
        Scenario {
            name: "launch ids: a worktree that somebody made at the location after a launch was recorded and flume host stopped stays, and the launch ends refused",
            cites: &["8", "17"],
            run: a_worktree_made_after_a_stop_stays,
        },
        Scenario {
            name: "launch ids: a_launch_with_an_id_is_finished: a place whose maker is gone before its worktree, before its readiness or after its first stage started is finished by its settle, once",
            cites: &["2"],
            run: a_launch_with_an_id_is_finished,
        },
        Scenario {
            name: "launch ids: a_making_whose_first_stage_started_is_finished: a launch with no id whose place's last write the store refused is finished by its settle, in the same run of flume host and after a start of it, its agent left at its work and its commit kept",
            cites: &["2"],
            run: a_making_whose_first_stage_started_is_finished,
        },
        Scenario {
            name: "launch ids: a_launch_with_an_id_is_finished: on a kept branch, at the head that its launch named, the branch's record gone",
            cites: &["2", "67"],
            run: finished_on_a_kept_branch,
        },
        Scenario {
            name: "launch ids: a_launch_with_an_id_is_finished: one whose worktree cannot be made ends refused with the reason, which an ask with its id then answers",
            cites: &["2", "70"],
            run: one_that_cannot_be_finished,
        },
        Scenario {
            name: "launch ids: a_places_folder_stands_before_its_first_stage: a fix's folder and a base place's hold an empty made.jsonl from their launch",
            cites: &["2"],
            run: a_places_folder_stands_before_its_first_stage,
        },
        Scenario {
            name: "launch ids: a_launch_clears_what_stands_at_its_folder: a launch takes over no file at its place's folder where no place stands, and a refused launch leaves the files of the place that stands",
            cites: &["2", "3"],
            run: a_launch_clears_what_stands_at_its_folder,
        },
    ]
}

/// The fix named `name`, launched under the id `id`.
pub(super) fn fix_of(id: &str, name: &str) -> Launch {
    Launch {
        id: Some(id.into()),
        ..launch("fix", name, Some("x"))
    }
}

/// What a second ask was answered.
pub(super) struct Already {
    pub place: String,
    pub drive: String,
    pub end: Option<EndedFacts>,
    pub status: Option<flume_core::PlaceStatus>,
    pub mismatched: Vec<String>,
    pub brief_compared: bool,
}

/// `answer` as a second ask's, or what it was.
pub(super) fn already(answer: &Answer) -> Result<Already, String> {
    match answer.clone() {
        Answer::AlreadyLaunched {
            place,
            drive,
            end,
            status,
            mismatched_fields,
            brief_compared,
            ..
        } => Ok(Already {
            place,
            drive,
            end,
            status,
            mismatched: mismatched_fields,
            brief_compared,
        }),
        other => Err(format!("the second ask answered {other:?}")),
    }
}

/// How many events `name` the world's store of `local` holds.
fn count(world: &World, name: &str) -> usize {
    let events = world.drive.events();
    events.iter().filter(|event| event.name() == name).count()
}

/// The id in the store of the place at `id`.
fn store_id(world: &World, id: &PlaceId) -> Result<String, String> {
    world
        .held(id)
        .and_then(|held| held.trace.map(|trace| trace.trace))
        .ok_or_else(|| format!("the place {id} names no trace"))
}

fn a_launch_keeps_its_callers_id(_: &()) -> Outcome {
    let world = World::new();
    launched(&world.engine.launch(&fix_of("try-1", "one")))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "the code stage"
    );
    let facts = world
        .drive
        .place(&store_id(&world, &id)?)?
        .ok_or("the store holds no launch")?;
    ensure_eq!(
        facts.launch.launch_id.as_deref(),
        Some("try-1"),
        "the launch's id in the store"
    );
    let status = world.status(&id)?;
    ensure_eq!(status.launch_id.as_deref(), Some("try-1"), "status's id");
    ensure_eq!(status.branch, "fix/one", "the branch");
    let prompt = world
        .prompt(&id, &World::identity("fix", "one", "code", 1))
        .ok_or("the code stage has no prompt")?;
    ensure!(
        !prompt.contains("try-1"),
        "the prompt names the launch's id: {prompt}"
    );
    let plain = launch("fix", "two", Some("x"));
    let two = launched(&world.engine.launch(&plain))?;
    ensure_eq!(two.launch_id, None, "the id of a launch with none");
    let reason = refused(&world.engine.launch(&plain))?;
    ensure!(
        reason.contains(&World::id("fix", "two").0),
        "the refusal names not the place that stands: {reason}"
    );
    Ok(())
}

fn an_id_the_store_cannot_hold_is_refused(_: &()) -> Outcome {
    let world = World::new();
    for id in ["", "try 1", &"a".repeat(65)] {
        let reason = refused(&world.engine.launch(&fix_of(id, "one")))?;
        ensure!(
            reason.contains(&format!("{id:?}")) && reason.contains("1 to 64 letters"),
            "the refusal names not the id and its form: {reason}"
        );
    }
    ensure_eq!(world.drive.events().len(), 0, "the store's events");
    ensure_eq!(world.place.log.count("make"), 0, "makes");
    launched(&world.engine.launch(&fix_of(&"a".repeat(64), "one"))).map(drop)
}

fn a_refused_ask_leaves_its_id_free(_: &()) -> Outcome {
    let world = World::new();
    let ask = fix_of("try-1", "one");
    let wrong = Launch {
        kind: "no-such-kind".into(),
        ..ask.clone()
    };
    refused(&world.engine.launch(&wrong))?;
    ensure_eq!(world.drive.events().len(), 0, "the store's events");
    let place = launched(&world.engine.launch(&ask))?;
    ensure_eq!(place.launch_id.as_deref(), Some("try-1"), "the place's id");
    Ok(())
}

fn a_second_ask_answers_with_the_place_that_stands(_: &()) -> Outcome {
    let world = World::new();
    let ask = fix_of("try-1", "one");
    launched(&world.engine.launch(&ask))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    let place = store_id(&world, &id)?;
    for _ in 0..2 {
        let second = already(&world.engine().launch(&ask))?;
        ensure_eq!(
            (second.place.as_str(), second.drive.as_str(), &second.end),
            (place.as_str(), "local", &None),
            "the place answered"
        );
        ensure_eq!(
            second.status.map(|status| status.place),
            Some(id.clone()),
            "the status answered"
        );
        ensure_eq!(second.mismatched, Vec::<String>::new(), "what differs");
        ensure!(second.brief_compared, "the brief was not compared");
        // Flume host's restart loses nothing of it.
        world.restart();
    }
    ensure_eq!(count(&world, PLACE_LAUNCHED), 1, "the launches");
    ensure_eq!(world.place.log.count("make"), 1, "makes");
    let starts = world.held(&id).map(|held| held.stages[0].starts);
    ensure_eq!(starts, Some(1), "the code stage's starts");
    Ok(())
}

fn a_second_ask_answers_with_how_it_ended(_: &()) -> Outcome {
    let world = World::new();
    let (land, drop, refuse) = (
        fix_of("try-land", "one"),
        fix_of("try-drop", "two"),
        fix_of("try-refuse", "three"),
    );
    launched(&world.engine.launch(&land))?;
    let one = World::id("fix", "one");
    world.settle(&one);
    deliver_fix(&world, &one);
    world.settle(&one);
    ensure!(world.held(&one).is_none(), "the landed place is held");
    launched(&world.engine.launch(&drop))?;
    let dropped = world.engine.drop_place(&World::id("fix", "two"), true);
    ensure!(dropped.refusal().is_none(), "the drop: {dropped:?}");
    world.place.refuse_makes("no room on the disk");
    refused(&world.engine.launch(&refuse))?;
    let makes = world.place.log.count("make");
    let end = |ask: &Launch| -> Result<EndedFacts, String> {
        let again = already(&world.engine().launch(ask))?;
        ensure!(again.status.is_none(), "a status of a place that is gone");
        again.end.ok_or("the ask answered no end".into())
    };
    let landed = end(&land)?;
    ensure_eq!(landed.outcome, "landed", "the first end");
    ensure!(landed.commit.is_some(), "the landing names no commit");
    ensure_eq!(landed.reason, None, "the landing's reason");
    let dropped = end(&drop)?;
    ensure_eq!(
        (dropped.outcome.as_str(), dropped.reason.as_deref()),
        ("dropped", Some("its caller dropped it")),
        "the second end"
    );
    let refusal = end(&refuse)?;
    ensure_eq!(refusal.outcome, "refused", "the third end");
    ensure!(
        refusal
            .reason
            .as_ref()
            .is_some_and(|reason| reason.contains("no room on the disk")),
        "the refusal's reason: {:?}",
        refusal.reason
    );
    ensure_eq!(world.place.log.count("make"), makes, "makes");
    Ok(())
}

fn an_id_is_found_after_its_drive_is_attached(_: &()) -> Outcome {
    let world = World::new();
    let ask = Launch {
        drive: Some("drv-a".into()),
        ..fix_of("try-1", "one")
    };
    launched(&world.engine.launch(&ask))?;
    let place = store_id(&world, &World::id("fix", "one"))?;
    world.host.set_attached_drives(&["drv-a"]);
    let attached = world.drives.open("drv-a");
    let second = already(&world.engine().launch(&ask))?;
    ensure_eq!(
        (second.place, second.drive.as_str()),
        (place, "local"),
        "the place answered"
    );
    ensure_eq!(attached.events().len(), 0, "the attached drive's events");
    ensure_eq!(world.place.log.count("make"), 1, "makes");
    Ok(())
}

fn an_ask_that_differs_changes_nothing(_: &()) -> Outcome {
    let world = World::new();
    let ask = fix_of("try-1", "one");
    launched(&world.engine.launch(&ask))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    let stands = || {
        world
            .held(&id)
            .map(|held| (held.phase, held.place, held.stages[0].starts))
    };
    let before = stands();
    let others = [
        (
            "brief",
            Launch {
                brief: Some("y".into()),
                ..ask.clone()
            },
        ),
        (
            "kind",
            Launch {
                kind: "chore".into(),
                ..ask.clone()
            },
        ),
        (
            "base",
            Launch {
                base: "release".into(),
                ..ask.clone()
            },
        ),
        (
            "name",
            Launch {
                name: "two".into(),
                ..ask.clone()
            },
        ),
    ];
    for (field, other) in &others {
        let second = already(&world.engine().launch(other))?;
        ensure_eq!(second.mismatched, vec![field.to_string()], "what differs");
    }
    ensure_eq!(stands(), before, "the place that stands");
    // A kind named by its source and version is the one that stands.
    let stored = world.drive.place(&store_id(&world, &id)?)?;
    let whole = Launch {
        kind: stored.ok_or("the store holds no launch")?.launch.kind,
        ..ask.clone()
    };
    let second = already(&world.engine().launch(&whole))?;
    ensure_eq!(second.mismatched, Vec::<String>::new(), "a kind in whole");
    let dropped = world.engine.drop_place(&id, true);
    ensure!(dropped.refusal().is_none(), "the drop: {dropped:?}");
    ensure!(world.held(&id).is_none(), "the dropped place is held");
    let last = already(&world.engine().launch(&ask))?;
    ensure_eq!(last.mismatched, Vec::<String>::new(), "what differs");
    ensure!(!last.brief_compared, "a brief that is gone was compared");
    Ok(())
}

fn an_id_on_an_attached_drive_is_refused(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_attached_drives(&["drv-a"]);
    let attached = world.drives.open("drv-a");
    let ask = Launch {
        drive: Some("drv-a".into()),
        ..fix_of("try-1", "one")
    };
    let reason = refused(&world.engine.launch(&ask))?;
    ensure!(reason.contains("drv-a"), "the refusal: {reason}");
    ensure_eq!(attached.events().len(), 0, "the drive's events");
    ensure_eq!(world.drive.events().len(), 0, "the events of `local`");
    ensure_eq!(world.place.log.count("make"), 0, "makes");
    launched(&world.engine.launch(&Launch { id: None, ..ask }))?;
    let place = store_id(&world, &World::id("fix", "one"))?;
    ensure!(
        attached.place(&place)?.is_some(),
        "the place is not in its drive"
    );
    Ok(())
}

/// The second ask of each pair comes while the first makes its place, held
/// at its readiness, and waits for it at the host's lock over the id.
fn two_asks_with_one_id_make_one_place(_: &()) -> Outcome {
    for other in ["one", "two"] {
        let world = World::new();
        let gate = world.place.hold_readiness();
        let asks = [fix_of("try-1", "one"), fix_of("try-1", other)];
        let (first, second) = std::thread::scope(|scope| {
            let first = scope.spawn(|| world.engine().launch(&asks[0]));
            while gate.waiting() == 0 && !first.is_finished() {
                std::thread::yield_now();
            }
            let second = scope.spawn(|| world.engine().launch(&asks[1]));
            while world.host.settles_waiting() == 0 && !second.is_finished() {
                std::thread::yield_now();
            }
            gate.open();
            (first.join(), second.join())
        });
        let first = launched(&first.map_err(|_| "the first ask panicked")?)?;
        let second = already(&second.map_err(|_| "the second ask panicked")?)?;
        ensure_eq!(
            first.store_id,
            Some(second.place),
            format!("the place of both, the second named {other}")
        );
        ensure_eq!(count(&world, PLACE_LAUNCHED), 1, "the launches");
        ensure_eq!(world.place.log.count("make"), 1, "makes");
        ensure_eq!(world.store.places().len(), 1, "the places held");
    }
    Ok(())
}

/// The place of the fix `name`, launched under `id` and taking up `head`
/// where it is given, as its maker left it when it went right after it
/// committed the launch: no worktree, no readiness, no stage.
fn left_making(
    world: &World,
    id: &str,
    name: &str,
    head: Option<&Revision>,
) -> Result<PlaceId, String> {
    // Another world launches it, so that all the launch settled is there.
    let other = World::new();
    other.stands_unready(REPOSITORY, "fix");
    launched(&other.engine.launch(&fix_of(id, name)))?;
    let place = World::id("fix", name);
    let mut held = other.held(&place).ok_or("the other world has no place")?;
    held.phase = Phase::Making {
        by: "a command that is gone".into(),
    };
    held.readiness = Readiness::default();
    held.trace = None;
    held.current = None;
    held.waiting = None;
    held.shown = None;
    held.waits = vec![];
    held.place.take_up = head.cloned();
    held.place.base_revision = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    for stage in &mut held.stages {
        ensure!(stage.start.is_none(), "the other world started a stage");
        stage.state = StageState::NotReached;
        stage.since = None;
    }
    world.engine.create(&held)?;
    Ok(place)
}

/// Whether the place at `id` is live with one worktree on its branch, one
/// start of its code stage, and one launch and no end in the store.
fn whole(world: &World, id: &PlaceId) -> Outcome {
    let held = world.held(id).ok_or_else(|| format!("{id} is not held"))?;
    ensure_eq!(held.phase, Phase::Live, format!("the phase of {id}"));
    ensure_eq!(held.stages[0].starts, 1, format!("the starts of {id}"));
    ensure!(world.place.exists(&id.0), "no worktree stands at {id}");
    let place = store_id(world, id)?;
    let events = world.drive.events();
    let of = |name: &str| {
        events
            .iter()
            .filter(|event| event.name() == name && event.place() == Some(place.as_str()))
            .count()
    };
    ensure_eq!(of(PLACE_LAUNCHED), 1, format!("the launches of {id}"));
    ensure_eq!(of(PLACE_ENDED), 0, format!("the ends of {id}"));
    Ok(())
}

fn a_launch_with_an_id_is_finished(_: &()) -> Outcome {
    let world = World::new();
    let bare = left_making(&world, "try-bare", "bare", None)?;
    let made = left_making(&world, "try-made", "made", None)?;
    let at = world.held(&made).ok_or("no place")?.place;
    ensure_eq!(
        world
            .place
            .make(REPOSITORY, &at.base_revision, &at.branch, &at.location),
        MakeOutcome::Made,
        "the worktree of the second"
    );
    let makes = world.place.log.count("make");
    launched(&world.engine.launch(&fix_of("try-started", "started")))?;
    let started = World::id("fix", "started");
    world.making(&started, "a command that is gone".into());
    for _ in 0..2 {
        for id in [&bare, &made, &started] {
            world.settle(id);
        }
    }
    for id in [&bare, &made, &started] {
        whole(&world, id)?;
    }
    // The first's worktree and the third's, each once.
    ensure_eq!(world.place.log.count("make"), makes + 2, "makes");
    Ok(())
}

fn a_worktree_made_after_a_stop_stays(_: &()) -> Outcome {
    let world = World::new();
    let id = left_making(&world, "try-one", "one", None)?;
    let at = world.held(&id).ok_or("no place")?.place;
    let made = world
        .place
        .make(REPOSITORY, &at.base_revision, "theirs", &at.location);
    ensure_eq!(made, MakeOutcome::Made, "what somebody made meanwhile");
    for _ in 0..2 {
        world.engine().settle(None);
    }
    ensure!(world.held(&id).is_none(), "the launch did not end");
    ensure!(world.place.exists(&at.location), "their worktree went");
    ensure_eq!(world.place.log.count("remove"), 0, "the removes asked");
    Ok(())
}

fn a_making_whose_first_stage_started_is_finished(_: &()) -> Outcome {
    for restarts in [false, true] {
        let world = World::new();
        // The commit is submitted and stays queued, so the place stands.
        world.queue.plan_submits(vec![Plan::Hold]);
        world
            .drive
            .refuse_holding("v10.WorktreeCreated", Some("the store is shut"));
        launched(&world.engine().launch(&launch("fix", "one", Some("x"))))?;
        let id = World::id("fix", "one");
        ensure!(
            matches!(
                world.held(&id).map(|held| held.phase),
                Some(Phase::Making { .. })
            ),
            "the place is made though its write was refused"
        );
        let head = world.commit("fix/one", &["fixed.rs"]);
        world.drive.refuse_holding("v10.WorktreeCreated", None);
        if restarts {
            world.restart();
        }
        world.settle(&id);
        whole(&world, &id)?;
        ensure_eq!(
            world.git.branch_head(REPOSITORY, "fix/one"),
            Some(head),
            "the branch's head"
        );
        ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    }
    Ok(())
}

fn finished_on_a_kept_branch(_: &()) -> Outcome {
    let world = World::new();
    // Under a watch the drop settles nothing first, which would submit it.
    world.keep_watch();
    let id = fix_begun(&world, "one")?;
    let head = world.commit("fix/one", &["fixed.rs"]);
    let dropped = world.engine.drop_place(&id, true);
    ensure!(dropped.refusal().is_none(), "the drop: {dropped:?}");
    ensure!(record(&world, "fix/one").is_some(), "no branch was kept");
    left_making(&world, "try-2", "one", Some(&head))?;
    world.settle(&id);
    world.settle(&id);
    whole(&world, &id)?;
    ensure_eq!(
        world.place.log.of("take_up"),
        vec![format!("take_up {REPOSITORY} fix/one {head} {}", id.0)],
        "the take-ups"
    );
    ensure_eq!(
        world.git.branch_head(REPOSITORY, "fix/one"),
        Some(head),
        "the branch's head"
    );
    ensure_eq!(record(&world, "fix/one"), None, "the branch's record");
    Ok(())
}

fn one_that_cannot_be_finished(_: &()) -> Outcome {
    let world = World::new();
    let id = left_making(&world, "try-1", "one", None)?;
    world.place.refuse_makes("no room on the disk");
    world.settle(&id);
    ensure!(world.held(&id).is_none(), "the place is held");
    let end = already(&world.engine().launch(&fix_of("try-1", "one")))?
        .end
        .ok_or("the ask answered no end")?;
    ensure_eq!(end.outcome, "refused", "the end");
    ensure!(
        end.reason
            .as_ref()
            .is_some_and(|reason| reason.contains("no room on the disk")),
        "the end's reason: {:?}",
        end.reason
    );
    Ok(())
}

/// The path of `file` in the folder of the place at `id`.
fn in_folder(world: &World, id: &PlaceId, file: &str) -> String {
    format!("{}/{file}", world.store.folder(id))
}

fn a_places_folder_stands_before_its_first_stage(_: &()) -> Outcome {
    let world = World::new();
    world.stands_unready(REPOSITORY, "fix");
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    let one = World::id("fix", "one");
    ensure_eq!(
        world.stage_state(&one, "code"),
        Some(StageState::WaitingOnReadiness),
        "the code stage"
    );
    let base = World::new();
    let spring = super::base_places::train_on(&base, "spring", "main")?;
    for (world, id) in [(&world, &one), (&base, &spring)] {
        let made = in_folder(world, id, MADE);
        ensure_eq!(
            world.store.read_file(id, &made),
            Some(String::new()),
            "the file of runs made"
        );
    }
    Ok(())
}

fn a_launch_clears_what_stands_at_its_folder(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    let left = in_folder(&world, &id, "left");
    world.store.write_file(&id, &left, "of another place")?;
    let ask = launch("fix", "one", Some("x"));
    launched(&world.engine.launch(&ask))?;
    ensure_eq!(
        world.store.read_file(&id, &left),
        None,
        "the file of another place"
    );
    world.store.write_file(&id, &left, "of this place")?;
    refused(&world.engine.launch(&ask))?;
    ensure_eq!(
        world.store.read_file(&id, &left),
        Some("of this place".to_string()),
        "the file of the place that stands"
    );
    Ok(())
}
