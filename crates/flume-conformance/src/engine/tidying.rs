//! Tidying: a place whose work is over removed through its repository's
//! teardown, or kept naming what it holds
//! (flume-removes-a-place-through-its-repositorys-teardown); a branch kept
//! while it holds work its base lacks; what the terminal made for a place
//! closed with it, and for its base once nothing live is in it, never
//! what a person put there.

use super::carried_conversations::{by_hand, talk, talking};
use super::settling::{deliver_fix, fix_begun};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Answer, KeptPlace, Retry, Tidied};
use flume_fakes::Plan;
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "tidy: a place whose work is not over is named so and kept",
            cites: &["64", "63"],
            run: not_over,
        },
        Scenario {
            name: "tidy: an untracked file and a failed teardown each keep their place, named",
            cites: &["S10", "65", "66"],
            run: s10_kept_places,
        },
        Scenario {
            name: "tidy: a done round removes its place and folder, keeps its branch, and never submits",
            cites: &["S18", "123", "114", "67", "24", "25", "I7"],
            run: s18_a_done_round,
        },
        Scenario {
            name: "tidy: nothing is removed while the merge queue cannot be read",
            cites: &["68", "99"],
            run: the_merge_queue_unreadable,
        },
        Scenario {
            name: "tidy: a removal that a store refuses to record names the place kept with the store's words, and the next tidy removes it",
            cites: &["62", "64"],
            run: a_removal_not_recorded,
        },
        Scenario {
            name: "tidy: a teardown the fake place refuses keeps the place, after its one remove",
            cites: &["66", "81"],
            run: a_scripted_refusal,
        },
        Scenario {
            name: "tidy: a place read gone is removed through the place seam all the same, kept while that remove is refused and removed by the next settle",
            cites: &["62", "66", "76", "81"],
            run: a_place_read_gone,
        },
        Scenario {
            name: "tidy: a landed place's branch that git does not delete stays, said once in the log and in status with git's words and no secret, until a later settle removes it",
            cites: &["66", "67"],
            run: a_branch_that_git_does_not_delete,
        },
        Scenario {
            name: "tidy: the last place on a base tidied closes its tab and the base's workspace",
            cites: &["S47", "137", "138", "64"],
            run: s47_the_last_place_on_a_base,
        },
        Scenario {
            name: "tidy: a person's pane in the base's workspace keeps it open, named in status, its place's tab closed",
            cites: &["S48", "137", "138", "56"],
            run: s48_a_persons_pane,
        },
        Scenario {
            name: "tidy: a place whose agent works is kept until the agent stops",
            cites: &["64", "16", "31"],
            run: an_agent_still_working,
        },
        Scenario {
            name: "tidy: a place whose lost talk's session a person runs is kept at its drop, naming the process, and removed by the first tidy after the session ends",
            cites: &["S117", "64", "207"],
            run: a_dropped_place_whose_session_a_person_runs,
        },
        Scenario {
            name: "tidy: Finished and removed: east/ops' talk finished with its checkouts holding nothing, the tidy removes both checkouts and the location, removing no branch and giving none kept",
            cites: &["62", "109", "193"],
            run: a_standing_role_finished_and_removed,
        },
        Scenario {
            name: "tidy: A checkout holding a file: east/ops' place done while its blueprints checkout holds an untracked file is kept whole, neither checkout removed, status naming the file under blueprints",
            cites: &["65", "193"],
            run: a_standing_roles_checkout_holding_a_file,
        },
        Scenario {
            name: "tidy: The waking command gone: the command that woke east/ops gone while its place was made, one checkout made, the next settle removes that checkout and the location, and no held state of the place stands",
            cites: &["2", "76", "193"],
            run: the_waking_command_gone,
        },
        Scenario {
            name: "tidy: a landed fix's document kept for its recipient's pending end stands through the watch's settles while that end is pending, and the watch's settle after the recipient confirms it removes it",
            cites: &["62", "225"],
            run: a_kept_document_let_go,
        },
    ]
}

/// The documents kept for their ends once their places were tidied.
fn kept_documents(world: &World) -> Vec<HeldState> {
    world
        .store
        .every_versioned()
        .into_iter()
        .map(|read| read.state)
        .filter(|held| matches!(held.phase, Phase::Tidied { .. }))
        .collect()
}

/// A kept document let go: a fix landed and was tidied, its document kept
/// for its recipient's pending end, and the recipient then confirms that
/// end; the watch's next settle removes the kept document
/// (flume-keeps-only-the-live-state-of-its-places).
fn a_kept_document_let_go(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    world.queue.plan_submits(vec![Plan::Land]);
    let mut fix = launch("fix", "one", Some("mend it"));
    fix.recipients = vec!["ops".into()];
    launched(&world.engine.launch(&fix))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    world.commit("fix/one", &["fix.rs"]);
    world.settle(&id);
    ensure!(world.held(&id).is_none(), "the landed place's own document");
    ensure_eq!(kept_documents(&world).len(), 1, "documents kept for ops");
    for _ in 0..2 {
        world.engine.settle_every(60);
        ensure_eq!(
            kept_documents(&world).len(),
            1,
            "documents kept for ops while its ends are pending"
        );
    }
    world.confirm_every("ops");
    world.engine.settle_every(60);
    ensure!(
        kept_documents(&world).is_empty(),
        "a document kept with nothing pending, after the watch's settle"
    );
    ensure_eq!(
        world.place.log.count("remove_branch"),
        1,
        "how often its branch was cleaned"
    );
    ensure_eq!(
        world.terminal.log.count("tidy"),
        1,
        "how often its tabs were closed"
    );
    Ok(())
}

fn tidied(answer: Answer) -> Result<Tidied, String> {
    match answer {
        Answer::Tidied { tidy } => Ok(tidy),
        other => Err(format!("the tidy answered {other:?}")),
    }
}

fn not_over(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("build", Some(Deliverable::Commits), "one")?;
    let tidy = tidied(world.engine.tidy(Some(&id)))?;
    ensure_eq!(tidy.not_over, vec![id.clone()], "the places named not over");
    ensure_eq!(world.place.log.count("remove"), 0, "removes");
    Ok(())
}

fn s10_kept_places(_: &()) -> Outcome {
    let world = World::new();
    let one = world.begun("notes", Some(Deliverable::Commits), "one")?;
    launched(&world.engine.launch(&launch("notes", "two", Some("x"))))?;
    let two = World::id("notes", "two");
    world.place.set_holds(
        &one.0,
        Holds {
            untracked: vec!["scratch.txt".into()],
            ..Holds::default()
        },
    );
    world
        .place
        .fail_teardown(&two.0, "pre-remove", "the dev site would not stop");
    world.engine.done(&one, true);
    world.engine.done(&two, true);
    let tidy = tidied(world.engine.tidy(None))?;
    ensure_eq!(tidy.kept.len(), 2, "places kept");
    let first = world.status(&one)?;
    ensure!(
        matches!(&first.phase, Phase::Over { kept: Some(Kept::Holds { holds }), .. } if holds.untracked == vec!["scratch.txt".to_string()]),
        "status names not the file: {:?}",
        first.phase
    );
    let second = world.status(&two)?;
    ensure!(
        matches!(&second.phase, Phase::Over { kept: Some(Kept::Teardown { step, .. }), .. } if step == "pre-remove"),
        "status names not the step: {:?}",
        second.phase
    );
    world.place.set_holds(&one.0, Holds::default());
    world.place.mend_teardown(&two.0);
    let tidy = tidied(world.engine.tidy(None))?;
    ensure_eq!(tidy.removed.len(), 2, "places removed once mended");
    Ok(())
}

/// Each record of a removal that a store refuses: that it begins, that the
/// place is tidied, and that this computer registers it no more. Whoever
/// asks for the tidy gets the store's words, and the next tidy goes on
/// (an-act-is-done-only-after-its-event-is-committed).
fn a_removal_not_recorded(_: &()) -> Outcome {
    const FULL: &str = "the store's disk is full";
    // The place's agent runs, and the store refuses that its close begins, or
    // how it ended: its caller hears first that the work is over, and then
    // what of the agent is not.
    for (refused, closes, says) in [
        ("v10.ExternalCallStarted", 0, "did not end: "),
        ("v10.ExternalCallFinished", 1, " ended, "),
    ] {
        for done in [false, true] {
            let world = World::new();
            let id = world.begun("build", Some(Deliverable::Commits), "one")?;
            world.drive.refuse_holding(refused, Some(FULL));
            let answer = match done {
                true => world.engine.done(&id, true),
                false => world.engine.drop_place(&id, true),
            };
            let reason = super::world::refused(&answer)?;
            let agent = World::identity("build", "one", "work", 1);
            let over = format!("the work of the place {id} is over, and the agent {agent}");
            ensure!(
                reason.starts_with(&over) && reason.contains(says) && reason.contains(FULL),
                "{refused}: it says {reason}"
            );
            ensure_eq!(world.terminal.log.count("close"), closes, "the closes");
            let ends = world.drive.events().into_iter();
            let ends = ends.filter(|event| event.name() == "v10.PlaceEnded");
            ensure_eq!(ends.count(), 1, "the place's ends");
            world.drive.refuse_holding(refused, None);
            let tidy = tidied(world.engine.tidy(None))?;
            ensure!(tidy.kept.is_empty(), "{refused}: then kept {:?}", tidy.kept);
            ensure_eq!(
                world.terminal.log.count("close"),
                1,
                "the closes once tidied"
            );
        }
    }
    for refused in [
        "v10.ExternalCallStarted",
        "v10.PlaceCleanedUp",
        "the registration",
    ] {
        let world = World::new();
        let id = world.begun("build", Some(Deliverable::Commits), "one")?;
        let place = world.drive.places()?.pop().ok_or("no place")?.id;
        // The close of its agent is an act too, and is over before.
        taken(world.engine.stop(&id, true))?;
        if refused == "the registration" {
            // Its ends are confirmed, so the tidy lets go of what is kept.
            taken(world.engine.drop_place(&id, true))?;
            world.drives.host().refuse_place(&place, Some(FULL));
            world.confirm_every(CALLER);
        } else {
            world.drive.refuse_holding(refused, Some(FULL));
            taken(world.engine.drop_place(&id, true))?;
        }
        let tidy = tidied(world.engine.tidy(None))?;
        ensure!(
            matches!(tidy.kept.as_slice(), [KeptPlace { why: Kept::Teardown { words, .. }, .. }]
                if words.contains(FULL)),
            "{refused}: the places kept: {:?}",
            tidy.kept
        );
        ensure!(tidy.removed.is_empty(), "{refused}: {:?}", tidy.removed);
        world.drives.host().refuse_place(&place, None);
        world.drive.refuse_holding(refused, None);
        let tidy = tidied(world.engine.tidy(None))?;
        ensure!(tidy.kept.is_empty(), "{refused}: then kept {:?}", tidy.kept);
    }
    Ok(())
}

/// The act was taken.
fn taken(answer: Answer) -> Outcome {
    answer.refusal().map_or(Ok(()), |why| Err(why.to_string()))
}

fn s18_a_done_round(_: &()) -> Outcome {
    let world = World::new();
    let mut round = stage(
        "round",
        Some(Deliverable::Report {
            path: "{{state}}/conclusion.md".into(),
        }),
        "Elaborate {{brief}}; write {{report}}.{{#words}} The operator says: {{words}}{{/words}}",
    );
    round.agents = vec![Settings::default()];
    let mut elaboration = kind("elaboration", false, vec![round]);
    elaboration.branch_prefix = "sounding".into();
    world
        .kinds
        .set_declaration("elaboration.toml", vec![elaboration]);
    let mut first = launch("elaboration", "cache", Some("a cache for the index"));
    first.declaration = Some("elaboration.toml".into());
    let place = launched(&world.engine.launch(&first))?;
    ensure_eq!(place.declared, Declared::Launch, "the declaration");
    ensure_eq!(place.branch, "sounding/cache", "the branch");
    let id = World::id("elaboration", "cache");
    world.settle(&id);
    let prototype = world.commit("sounding/cache", &["prototype.rs"]);
    let conclusion = format!("{}/conclusion.md", world.store.folder(&id));
    world.host.advance(60);
    world.host.write_file(&conclusion);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "round"),
        Some(StageState::Delivered),
        "the first round"
    );
    let end = world.status(&id)?.stages[0].end.clone().ok_or("no end")?;
    ensure_eq!(end.report, Some(conclusion.clone()), "the report delivered");
    let answer = world.engine.retry(
        &id,
        Retry::Current,
        Some("try the second layout".into()),
        false,
    );
    ensure!(
        answer.refusal().is_none(),
        "the go-on was refused: {answer:?}"
    );
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "round"),
        Some(StageState::Begun),
        "the second round before its conclusion"
    );
    world.host.advance(60);
    world.host.write_file(&conclusion);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "round"),
        Some(StageState::Delivered),
        "the second round"
    );
    let done = world.engine.done(&id, false);
    let tidy = match done {
        Answer::Acted {
            tidy: Some(tidy), ..
        } => tidy,
        other => return Err(format!("the done answered {other:?}")),
    };
    ensure_eq!(tidy.removed, vec![id.clone()], "the places removed");
    ensure!(
        world.held(&id).is_none(),
        "the place's held state and folder are kept"
    );
    ensure_eq!(tidy.branches_kept.len(), 1, "branches kept");
    ensure!(
        tidy.branches_kept[0].commits.contains(&prototype),
        "the prototype commit is not named"
    );
    ensure_eq!(
        (
            world.queue.log.count("submit"),
            world.queue.log.count("read_submission"),
            world.queue.log.count("wait"),
        ),
        (0, 0, 0),
        "submissions made, read or waited on"
    );
    Ok(())
}

fn the_merge_queue_unreadable(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world.settle(&id);
    world
        .queue
        .unreadable("the merge queue's state could not be read");
    world.engine.drop_place(&id, true);
    ensure_eq!(world.place.log.count("remove"), 0, "removes");
    let status = world.status(&id)?;
    ensure!(
        status
            .cannot_read
            .iter()
            .any(|what| what.contains("merge queue")),
        "status names not what it could not read: {:?}",
        status.cannot_read
    );
    world.queue.readable();
    let tidy = tidied(world.engine.tidy(Some(&id)))?;
    ensure_eq!(
        tidy.removed,
        vec![id.clone()],
        "the places removed once readable"
    );
    Ok(())
}

fn an_agent_still_working(_: &()) -> Outcome {
    let world = World::new();
    world.engine.settle_every(30);
    let id = world.begun("notes", Some(Deliverable::Commits), "one")?;
    let work = World::identity("notes", "one", "work", 1);
    world.terminal.set_state(&work, AgentState::Working);
    refused(&world.engine.done(&id, false))?;
    let mut held = world.held(&id).ok_or("no place")?;
    held.phase = Phase::Over {
        over: Over::Done,
        kept: None,
    };
    let of = EndOf::Over {
        over: Over::Done,
        words: None,
        head: None,
    };
    held.ends.push(end_read(of, world.host.now()));
    world.seed(&id, held);
    let tidy = tidied(world.engine.tidy(Some(&id)))?;
    ensure!(
        matches!(
            tidy.kept.first().map(|kept| &kept.why),
            Some(Kept::AgentLive { .. })
        ),
        "a place with a working agent was not kept: {tidy:?}"
    );
    ensure_eq!(world.place.log.count("remove"), 0, "removes");
    world.terminal.set_state(&work, AgentState::Waiting);
    let tidy = tidied(world.engine.tidy(Some(&id)))?;
    ensure_eq!(
        tidy.removed,
        vec![id.clone()],
        "the place once its agent is quiet"
    );
    ensure_eq!(world.terminal.log.count("close"), 1, "agents ended");
    Ok(())
}

fn a_scripted_refusal(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("notes", Some(Deliverable::Commits), "one")?;
    world
        .place
        .fail_teardown(&id.0, "post-remove", "the database would not drop");
    let answer = world.engine.done(&id, false);
    let tidy = match answer {
        Answer::Acted {
            tidy: Some(tidy), ..
        } => tidy,
        other => return Err(format!("the done answered {other:?}")),
    };
    ensure!(
        matches!(tidy.kept.first().map(|kept| &kept.why), Some(Kept::Teardown { step, .. }) if step == "post-remove"),
        "the place was not kept naming the step: {tidy:?}"
    );
    ensure_eq!(
        world.place.log.of("remove"),
        vec![format!("remove {}", id.0)],
        "the removes"
    );
    Ok(())
}

fn a_place_read_gone(_: &()) -> Outcome {
    // A place whose worktree its repository no longer holds may still
    // leave something at its location: its remove clears it, and a
    // refused remove keeps the place, which the next settle tidies again
    // with no caller's word
    // (no-act-leaves-a-worktree-or-branch-that-the-held-state-does-not-name).
    let world = World::new();
    let id = world.begun("notes", Some(Deliverable::Commits), "one")?;
    world.place.vanish(&id.0);
    world.place.fail_teardown(
        &id.0,
        "git worktree remove",
        "what stands at the location could not be removed",
    );
    let tidy = match world.engine.done(&id, false) {
        Answer::Acted {
            tidy: Some(tidy), ..
        } => tidy,
        other => return Err(format!("the done answered {other:?}")),
    };
    ensure!(
        matches!(tidy.kept.first().map(|kept| &kept.why), Some(Kept::Teardown { step, .. }) if step == "git worktree remove"),
        "the gone place was not kept naming its remove: {tidy:?}"
    );
    ensure_eq!(
        world.place.log.of("remove"),
        vec![format!("remove {}", id.0)],
        "the removes"
    );
    world.place.mend_teardown(&id.0);
    let tidy = match world.engine.settle(Some(&id)) {
        Answer::Settled { tidy, .. } => tidy,
        other => return Err(format!("the settle answered {other:?}")),
    };
    ensure_eq!(
        tidy.removed,
        vec![id.clone()],
        "the gone place once its remove passes"
    );
    ensure_eq!(world.place.log.count("remove"), 2, "removes");
    Ok(())
}

/// tidying's "A branch that git does not delete"
/// (no-act-leaves-a-worktree-or-branch-that-the-held-state-does-not-name,
/// no-tool-repeats-a-secret-or-a-private-name).
fn a_branch_that_git_does_not_delete(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let token = ["ghp_", "0123456789abcdefghijABCDEFGHIJ012345"].concat();
    let held_by =
        |at: &str| format!("error: cannot delete branch 'fix/one' used by worktree at '{at}'");
    let stays = |at: &str| format!("the branch fix/one stays: {}", held_by(at));
    let held = world.held(&id).ok_or("the place is not held")?;
    let start = held.stages.iter().find_map(|stage| stage.start.as_ref());
    let secret = start.ok_or("no start")?.secret.0.clone();
    world
        .place
        .refuse_branches(Some(&format!("{} {token} {secret}", held_by("/elsewhere"))));
    deliver_fix(&world, &id);
    let said = || -> Vec<String> {
        let lines = world.host.logged.calls().into_iter();
        lines.filter(|line| line.contains(" stays: ")).collect()
    };
    let stopped = || match world.status(&id)?.phase {
        Phase::Gone { stopped, .. } => Ok(stopped),
        other => Err(format!("the place's phase: {other:?}")),
    };
    let first = format!("{} <secret> <secret>", stays("/elsewhere"));
    for _ in 0..3 {
        world.settle(&id);
        ensure_eq!(stopped()?, Some(first.clone()), "why, in status");
        ensure_eq!(
            said(),
            vec![format!("the place {id} was not removed: {first}")],
            "the log"
        );
    }
    ensure!(world.place.log.count("remove_branch") > 1, "no second try");
    ensure!(!world.place.exists(&id.0), "the worktree stands");

    world
        .place
        .refuse_branches(Some(&format!("{} {secret} {token}", held_by("/another"))));
    world.settle(&id);
    let second = format!("{} <secret> <secret>", stays("/another"));
    ensure_eq!(stopped()?, Some(second), "the new cause");
    ensure_eq!(said().len(), 2, "the lines once the cause changed");

    world.place.refuse_branches(None);
    world.settle(&id);
    ensure!(world.held(&id).is_none(), "the place stands");
    ensure!(
        !world.git.branch_exists(REPOSITORY, "fix/one"),
        "the branch stands"
    );
    ensure_eq!(said().len(), 2, "the lines once the branch went");
    Ok(())
}

/// Two places of the repository on `main`, each begun.
fn two_on_main(world: &World) -> Result<(PlaceId, PlaceId), String> {
    let one = world.begun("notes", Some(Deliverable::Commits), "one")?;
    launched(&world.engine.launch(&launch("notes", "two", Some("x"))))?;
    let two = World::id("notes", "two");
    world.settle(&two);
    Ok((one, two))
}

fn s47_the_last_place_on_a_base(_: &()) -> Outcome {
    let world = World::new();
    let (one, two) = two_on_main(&world)?;
    ensure_eq!(
        world.terminal.made(),
        (
            vec![one.0.clone(), two.0.clone()],
            vec!["repository main".to_string()]
        ),
        "the tabs and workspace made"
    );
    world.engine.done(&one, true);
    ensure_eq!(
        world.terminal.made(),
        (vec![two.0.clone()], vec!["repository main".to_string()]),
        "what stands once the first place went"
    );
    let answer = world.engine.done(&two, true);
    let tidy = match answer {
        Answer::Acted {
            tidy: Some(tidy), ..
        } => tidy,
        other => return Err(format!("done answered {other:?}")),
    };
    ensure_eq!(
        tidy.terminal.first().map(|tidied| tidied.closed.clone()),
        Some(vec![
            "the tab notes--two".to_string(),
            "the workspace repository main".to_string()
        ]),
        "what the terminal closed with the last place"
    );
    ensure_eq!(
        world.terminal.made(),
        (vec![], vec![]),
        "what stands once the last place went"
    );
    Ok(())
}

fn s48_a_persons_pane(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("notes", Some(Deliverable::Commits), "one")?;
    let place = world.held(&id).ok_or("no place")?.place.place_ref();
    world.terminal.person_pane(&place, "p9");
    world.engine.drop_place(&id, true);
    let held_by = "the workspace repository main, held by the pane p9".to_string();
    ensure_eq!(
        world.terminal.made(),
        (vec![], vec!["repository main".to_string()]),
        "what stands once the place was dropped"
    );
    match world.engine.status(None) {
        Answer::Status { host, .. } => {
            ensure_eq!(host.terminal_kept, vec![held_by], "status's host part")
        }
        other => return Err(format!("status answered {other:?}")),
    }
    ensure_eq!(world.terminal.log.count("close"), 1, "agents ended");
    Ok(())
}

fn a_dropped_place_whose_session_a_person_runs(_: &()) -> Outcome {
    let world = World::new();
    let id = talking(&world)?;
    world.terminal.kill(&talk(1));
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "talk"),
        Some(StageState::Lost),
        "talk once its agent was killed"
    );
    world.agent.live_runs("s-1", &[by_hand()]);
    let Answer::Acted {
        tidy: Some(tidy), ..
    } = world.engine.drop_place(&id, false)
    else {
        return Err("the drop answered no tidy".into());
    };
    ensure_eq!(
        tidy.kept
            .iter()
            .map(|kept| kept.why.clone())
            .collect::<Vec<_>>(),
        vec![Kept::SessionRuns {
            processes: vec![by_hand()],
            unread: None,
        }],
        "why the drop's tidy kept the place"
    );
    ensure_eq!(
        (
            world.place.log.count("remove"),
            world.terminal.log.count("close")
        ),
        (0, 0),
        "removes and closes while the session runs"
    );
    world.agent.live_ended("s-1");
    let Answer::Tidied { tidy } = world.engine().tidy(Some(&id)) else {
        return Err("the tidy answered otherwise".into());
    };
    ensure_eq!(
        (tidy.removed, world.place.log.count("remove")),
        (vec![id.clone()], 1),
        "the place removed once its session ended"
    );
    Ok(())
}

fn a_standing_role_finished_and_removed(_: &()) -> Outcome {
    use super::standing_roles::{checkout_at, ops_hibernated, taken};
    let world = World::new();
    let id = ops_hibernated(&world)?;
    let branches = world.place.log.count("remove_branch");
    taken(&world.engine().finish(&id, false))?;
    world.settle(&id);
    ensure!(world.held(&id).is_none(), "the place's held state stands");
    ensure_eq!(
        (
            checkout_at(&world, &id, "repository").1,
            checkout_at(&world, &id, "blueprints").1,
            world.place.stands(&id.0)
        ),
        (None, None, false),
        "the checkouts and what stands at the location"
    );
    ensure_eq!(
        world.place.log.count("remove_checkouts"),
        1,
        "the checkouts' removes"
    );
    ensure_eq!(
        (
            world.place.log.count("remove_branch"),
            world.place.log.count("remove")
        ),
        (branches, 0),
        "branches and worktrees removed"
    );
    Ok(())
}

fn a_standing_roles_checkout_holding_a_file(_: &()) -> Outcome {
    use super::standing_roles::{checkout_at, ops_hibernated, taken};
    let world = World::new();
    let id = ops_hibernated(&world)?;
    let (blueprints, _) = checkout_at(&world, &id, "blueprints");
    world.place.set_holds(
        &blueprints,
        Holds {
            untracked: vec!["notes.md".into()],
            ..Holds::default()
        },
    );
    taken(&world.engine().finish(&id, false))?;
    world.settle(&id);
    let status = world.status(&id)?;
    match &status.phase {
        Phase::Over {
            kept: Some(Kept::Holds { holds }),
            ..
        } => ensure_eq!(
            holds.untracked.clone(),
            vec!["blueprints/notes.md".to_string()],
            "the files status names"
        ),
        other => return Err(format!("the place's phase: {other:?}")),
    }
    ensure!(
        checkout_at(&world, &id, "repository").1.is_some()
            && checkout_at(&world, &id, "blueprints").1.is_some(),
        "a checkout was removed"
    );
    ensure_eq!(
        world.place.log.count("remove_checkouts"),
        0,
        "the checkouts' removes"
    );
    Ok(())
}

fn the_waking_command_gone(_: &()) -> Outcome {
    use super::standing_roles::{checkout_at, ops_woken};
    let world = World::new();
    let id = ops_woken(&world)?;
    // The wake's command died having made the first checkout alone.
    let (blueprints, _) = checkout_at(&world, &id, "blueprints");
    world.place.vanish(&blueprints);
    let by = world.host.another_command();
    let held = world.making_no_stage(&id, by.clone());
    world.host.end_command(&by);
    // This place alone: the settle of the place whose end woke the role
    // wakes it again, since no run read that end.
    world.settle(&id);
    ensure!(world.held(&id).is_none(), "the place's held state stands");
    ensure_eq!(
        world.ended(&held),
        Some("refused".to_string()),
        "the store's end of the undone launch"
    );
    ensure_eq!(
        (
            checkout_at(&world, &id, "repository").1,
            world.place.stands(&id.0)
        ),
        (None, false),
        "the checkout made and what stands at the location"
    );
    Ok(())
}
