//! A landing at a commit that is not the head of the place's branch. The
//! place's work is over only where its base holds each change of the branch,
//! however the merge queue wrote them; else the head is sent too
//! (a-places-work-is-over-only-when-its-own-branch-landed-or-its-caller-dropped-it-or-declared-it-done,
//! a-branch-goes-only-when-its-base-holds-each-change-of-it).

use super::end_delivery::fix_for_ops;
use super::settling::{
    deliver_fix, dropped, ends_logged, fix_waiting_on_a_held_landing, stopped_at_its_submit,
};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Act, Retry};
use flume_fakes::Plan;
use flume_seams::*;

const FIX: &str = "fix/one";

/// Every scenario of a landing behind the head of its place's branch.
pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "landed heads: a commit made after the submit is submitted once the entry before it lands, whichever of the record and the inbox gives the landing, and the place's work is over once that commit landed too",
            cites: &["63", "111", "124"],
            run: a_landing_behind_the_head,
        },
        Scenario {
            name: "landed heads: a landing by a hand behind the head, before flume submits, leaves the place live, and its head is submitted once its stage delivers",
            cites: &["63", "111"],
            run: a_hand_landing_behind_the_head,
        },
        Scenario {
            name: "landed heads: an entry of the place's pull request at another commit than the one flume sent, open or landed, is not the place's submission, and the head is submitted",
            cites: &["111", "124"],
            run: a_requests_entry_at_another_commit,
        },
        Scenario {
            name: "landed heads: a stage run again while the submission is open goes on past its landing, and the commit it makes is submitted when it ends",
            cites: &["63", "111", "49"],
            run: a_landing_while_a_stage_runs_again,
        },
        Scenario {
            name: "landed heads: the notice of a landing names the commit that was sent and the one that landed, and says that the work goes on where it does",
            cites: &["124", "117"],
            run: the_notice_names_both_commits,
        },
        Scenario {
            name: "landed heads: a later commit whose change the base holds by another commit is no work left, and the landing ends the place",
            cites: &["63", "67"],
            run: a_change_the_base_holds,
        },
        Scenario {
            name: "landed heads: a landing the forge refused that lands while its place's retry runs leaves the retry running, and ends the work once the retry ended with nothing made, and not where it has committed",
            cites: &["112", "113"],
            run: a_held_landing_that_lands_during_a_retry,
        },
        Scenario {
            name: "landed heads: a landing the forge refused that lands while its place's retry holds files it has not committed, its agent at work or stopped, ends nothing and is told once, and the commit made of them is submitted",
            cites: &["63", "112", "113"],
            run: a_held_landing_that_lands_while_the_retry_holds_uncommitted_files,
        },
        Scenario {
            name: "landed heads: where a landed place whose stage waits on its caller is kept by a file that no commit holds, its status names the landing, the file and what ends the place, and it ends once the file is gone",
            cites: &["66", "111"],
            run: a_place_kept_by_a_file_says_so,
        },
        Scenario {
            name: "landed heads: a landing by a hand at the head while a stage runs that has committed nothing more leaves the stage running, and the commit it makes is submitted",
            cites: &["63", "111"],
            run: a_hand_landing_while_the_stage_has_committed_nothing_more,
        },
        Scenario {
            name: "landed heads: while the worktree of a stage that waits on its caller cannot be read, a landing ends nothing",
            cites: &["63"],
            run: a_landing_with_the_worktree_unread,
        },
        Scenario {
            name: "landed heads: a landing that the inbox tells of a submission whose commit flume does not know is compared by the head of its entry, and ends nothing while that entry cannot be read by its id",
            cites: &["63", "124"],
            run: a_landing_told_by_the_inbox_with_no_commit_known_to_be_sent,
        },
        Scenario {
            name: "landed heads: a base place that landed behind its branch's head stays live and is submitted again at its caller's retry alone",
            cites: &["203", "63"],
            run: a_base_place_behind_its_head,
        },
        Scenario {
            name: "landed heads: a place dropped with a commit past the one that landed is over as dropped, and its branch is kept",
            cites: &["52", "67"],
            run: a_drop_past_a_landing,
        },
        Scenario {
            name: "landed heads: a refusal of the head after a landing behind it leaves the place waiting on its caller, submitted no more by itself",
            cites: &["112", "124"],
            run: a_refusal_after_a_landing,
        },
        Scenario {
            name: "landed heads: an entry that names no head is compared by the commit that flume sent",
            cites: &["63", "124"],
            run: an_entry_with_no_head,
        },
        Scenario {
            name: "stages to come: a submission asked for before the kind's last stage delivered, between two stages or in the middle of the last, is refused naming that stage, sends and keeps nothing, and the place is submitted by itself at the commit the stage delivers; the merge queue's refusal of that one is retried as ever",
            cites: &["49", "111"],
            run: a_submission_before_the_last_stage,
        },
        Scenario {
            name: "stages to come: a place whose last stage delivered past one that a retry passed over is not submitted, and waits on its caller to retry that one",
            cites: &["49", "111"],
            run: a_stage_that_a_retry_passed_over,
        },
        Scenario {
            name: "stages to come: a place whose submission lands with a stage passed over waits on its caller to retry that one, and says so",
            cites: &["49", "130"],
            run: a_passed_over_stage_whose_submission_lands,
        },
        Scenario {
            name: "stages to come: a place whose manual last stage delivered past one that a retry passed over names the retry of that one, and no finish that submits nothing",
            cites: &["49", "130"],
            run: a_passed_over_stage_before_a_manual_last_one,
        },
        Scenario {
            name: "stages to come: a submission asked for before a manual last stage is refused naming that stage until it delivered, then naming its caller's finish, which submits the place",
            cites: &["49", "66", "111", "130"],
            run: a_submission_before_a_manual_last_stage,
        },
        Scenario {
            name: "stages to come: a statechart place whose run is not over refuses a submission naming the stage that works",
            cites: &["49", "111", "176"],
            run: a_submission_before_a_run_is_over,
        },
    ]
}

/// A fix for ops whose entry the merge queue holds, and the head sent.
fn in_the_queue(world: &World) -> Result<(PlaceId, Submission), String> {
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_for_ops(world, "one")?;
    deliver_fix(world, &id);
    world.settle(&id);
    Ok((id, newest(world, FIX)?))
}

fn newest(world: &World, branch: &str) -> Result<Submission, String> {
    let entries = world.queue.submissions(REPOSITORY, branch);
    entries
        .last()
        .cloned()
        .ok_or_else(|| format!("no entry of {branch}"))
}

/// The place is live, its submission the branch's newest entry, one at
/// `head`, after `submits` submits.
fn submitted_at(world: &World, id: &PlaceId, head: &Revision, submits: usize) -> Outcome {
    let held = world.held(id).ok_or("the landing ended the place")?;
    ensure_eq!(held.phase, Phase::Live, "the place");
    let entry = newest(world, &held.place.branch)?;
    ensure_eq!(entry.head.as_ref(), Some(head), "the newest entry's commit");
    ensure_eq!(held.submission.id, Some(entry.id), "the place's submission");
    ensure_eq!(world.queue.log.count("submit"), submits, "the submits");
    Ok(())
}

fn retry(world: &World, id: &PlaceId, what: Retry) -> Outcome {
    match world.engine().retry(id, what, None, false).refusal() {
        Some(reason) => Err(format!("the retry was refused: {reason}")),
        None => Ok(()),
    }
}

fn a_landing_behind_the_head(_: &()) -> Outcome {
    for from_the_inbox in [true, false] {
        let world = World::new();
        let (id, first) = in_the_queue(&world)?;
        let held = world.held(&id).ok_or("the place is gone")?;
        let stored = held.trace.as_ref().ok_or("no trace")?.trace.clone();
        let later = world.commit(FIX, &["later.rs"]);
        world.queue.decide(REPOSITORY, FIX, Plan::Land);
        if !from_the_inbox {
            let place = held.place.place_ref();
            world.queue.confirm(&place, &format!("{}:landed", first.id));
        }
        world.queue.plan_submits(vec![Plan::Hold]);
        world.settle(&id);
        submitted_at(&world, &id, &later, 2)?;
        world.settle(&id);
        submitted_at(&world, &id, &later, 2)?;
        ensure_eq!(world.queue.pending(&id.0).len(), 0, "outcomes owed");

        world.queue.decide(REPOSITORY, FIX, Plan::Land);
        world.settle(&id);
        ensure!(world.held(&id).is_none(), "the landed fix is kept");
        ensure_eq!(
            ends_logged(&world, &stored),
            vec![
                ("SubmissionEnded".to_string(), "landed".into()),
                ("SubmissionEnded".to_string(), "landed".into()),
                ("PlaceEnded".to_string(), "landed".into()),
            ],
            "the ends in the log"
        );
    }
    Ok(())
}

fn a_hand_landing_behind_the_head(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_for_ops(&world, "one")?;
    world.settle(&id);
    // The hand sent the commit as the stage had it, and the stage goes on.
    world.git.commit(REPOSITORY, FIX, &["first.rs"]);
    world.queue.hand_landing(REPOSITORY, FIX, "main");
    let later = world.commit(FIX, &["fix.rs"]);
    world.queue.plan_submits(vec![Plan::Hold]);
    world.settle(&id);
    world.settle(&id);
    submitted_at(&world, &id, &later, 1)
}

fn a_requests_entry_at_another_commit(_: &()) -> Outcome {
    for lands in [false, true] {
        let world = World::new();
        let requested = || Plan::Request {
            then: Box::new(Plan::Hold),
            to_place: false,
        };
        world.queue.plan_submits(vec![requested(), requested()]);
        let id = fix_for_ops(&world, "one")?;
        let other = world.git.commit(REPOSITORY, FIX, &["first.rs"]);
        deliver_fix(&world, &id);
        world.settle(&id);
        let head = world.git.branch_head(REPOSITORY, FIX).ok_or("no head")?;
        let entry = world.queue.take_in(REPOSITORY, FIX).ok_or("no request")?;
        world
            .queue
            .records_head(REPOSITORY, &entry.id, Some(&other));
        if lands {
            world.queue.decide(REPOSITORY, FIX, Plan::Land);
        }
        world.settle(&id);
        world.settle(&id);
        let held = world.held(&id).ok_or("another commit ended the place")?;
        ensure_eq!(held.phase, Phase::Live, "the place");
        ensure!(
            held.submission.id.as_ref() != Some(&entry.id),
            "the entry of another commit is the place's"
        );
        ensure_eq!(world.queue.log.count("submit"), 2, "the submits");

        let sent = world.queue.take_in(REPOSITORY, FIX).ok_or("no request")?;
        ensure_eq!(sent.head.as_ref(), Some(&head), "the commit sent");
        world.settle(&id);
        submitted_at(&world, &id, &head, 2)?;
    }
    Ok(())
}

fn a_landing_while_a_stage_runs_again(_: &()) -> Outcome {
    let world = World::new();
    let (id, first) = in_the_queue(&world)?;
    retry(&world, &id, Retry::Stage("code".into()))?;
    world.settle(&id);
    world.queue.decide(REPOSITORY, FIX, Plan::Land);
    for _ in 0..2 {
        world.settle(&id);
        let held = world.held(&id).ok_or("the landing ended the place")?;
        ensure_eq!(held.phase, Phase::Live, "the place");
        ensure!(
            held.stages[0].state == StageState::Begun && held.stages[0].starts == 2,
            "the landing ended the stage: {:?}",
            held.stages[0].state
        );
        ensure_eq!(world.queue.log.count("submit"), 1, "the submits");
    }
    let said = world.owing();
    let told = said.in_order().find(|one| one.key.ends_with("landed"));
    let told = told.ok_or("nobody was told of the landing")?;
    let sent = first.head.ok_or("no commit sent")?;
    ensure!(
        told.message.contains(&format!("sent at {sent}")) && told.message.contains("goes on"),
        "what the place says of the landing: {}",
        told.message
    );

    world.queue.plan_submits(vec![Plan::Hold]);
    let later = world.commit(FIX, &["later.rs"]);
    world.settle(&id);
    world.settle(&id);
    submitted_at(&world, &id, &later, 2)?;
    world.queue.decide(REPOSITORY, FIX, Plan::Land);
    world.settle(&id);
    ensure!(world.held(&id).is_none(), "the landed fix is kept");
    Ok(())
}

/// The message of the delivery of the landing that the fake merge queue
/// makes of the fix, a commit made after its submit where `more`.
fn told_of_the_landing(more: bool) -> Result<(String, Revision, Revision), String> {
    let world = World::new();
    let (id, first) = in_the_queue(&world)?;
    if more {
        world.commit(FIX, &["later.rs"]);
    }
    world.queue.decide(REPOSITORY, FIX, Plan::Land);
    let SubmissionState::Landed { commit } = newest(&world, FIX)?.state else {
        return Err("the entry did not land".into());
    };
    world.queue.plan_submits(vec![Plan::Hold]);
    world.settle(&id);
    let owing = world.owing();
    let mut landed = owing.in_order().filter(|one| one.key.ends_with("landed"));
    let told = landed.next().ok_or("nobody was told of the landing")?;
    ensure!(landed.next().is_none(), "the landing was told twice");
    let sent = first.head.ok_or("no commit sent")?;
    Ok((told.message.clone(), sent, commit))
}

fn the_notice_names_both_commits(_: &()) -> Outcome {
    for more in [false, true] {
        let (message, sent, landed) = told_of_the_landing(more)?;
        ensure!(
            message.contains(&format!("submission landed {landed}, sent at {sent}")),
            "the notice names not both commits: {message}"
        );
        ensure_eq!(
            message.contains("the work goes on"),
            more,
            format!("whether the work goes on: {message}")
        );
    }
    Ok(())
}

fn a_change_the_base_holds(_: &()) -> Outcome {
    for stopped in [false, true] {
        let world = World::new();
        let id = match stopped {
            true => {
                let id = fix_for_ops(&world, "one")?;
                deliver_fix(&world, &id);
                stopped_at_its_submit(&world, &id, true)?;
                id
            }
            false => in_the_queue(&world)?.0,
        };
        let later = world.commit(FIX, &["later.rs"]);
        world.queue.decide(REPOSITORY, FIX, Plan::Land);
        world.git.apply(&later);
        world.settle(&id);
        ensure!(
            world.held(&id).is_none(),
            "the landed fix is kept, its submit stopped: {stopped}"
        );
        ensure_eq!(world.queue.log.count("submit"), 1, "the submits");
    }
    Ok(())
}

fn a_held_landing_that_lands_during_a_retry(_: &()) -> Outcome {
    for commits in [false, true] {
        let world = World::new();
        let id = fix_waiting_on_a_held_landing(&world)?;
        retry(&world, &id, Retry::Stage("code".into()))?;
        world.settle(&id);
        let later = commits.then(|| world.git.commit(REPOSITORY, FIX, &["later.rs"]));
        world
            .queue
            .push_again(REPOSITORY, FIX)
            .ok_or("no held landing to push again")?;
        world.queue.plan_submits(vec![Plan::Hold]);
        world.settle(&id);
        world.settle(&id);
        match later {
            None => {
                still_begun(&world, &id, 2)?;
                stop(&world, &id)?;
                world.settle(&id);
                ensure!(world.held(&id).is_none(), "the landed fix is kept");
                ensure_eq!(world.queue.log.count("submit"), 1, "the submits");
            }
            Some(later) => submitted_at(&world, &id, &later, 2)?,
        }
    }
    Ok(())
}

/// The place is live, its code begun in its start number `starts`.
fn still_begun(world: &World, id: &PlaceId, starts: u32) -> Outcome {
    let held = world.held(id).ok_or("the landing ended the place")?;
    ensure_eq!(held.phase, Phase::Live, "the place");
    ensure_eq!(
        (held.stages[0].state, held.stages[0].starts),
        (StageState::Begun, starts),
        "code"
    );
    Ok(())
}

fn stop(world: &World, id: &PlaceId) -> Outcome {
    let stopped = world.engine().stop(id, true);
    ensure!(stopped.refusal().is_none(), "the stop: {stopped:?}");
    Ok(())
}

/// The worktree of `id` holds `changed`, which no commit does.
fn holds_uncommitted(world: &World, id: &PlaceId, changed: &[&str]) {
    let holds = Holds {
        uncommitted: changed.iter().map(ToString::to_string).collect(),
        ..Holds::default()
    };
    world.place.set_holds(&id.0, holds);
}

fn landings_told(world: &World) -> usize {
    let owing = world.owing();
    let landed = owing.in_order().filter(|one| one.key.ends_with("landed"));
    landed.count()
}

fn a_held_landing_that_lands_while_the_retry_holds_uncommitted_files(_: &()) -> Outcome {
    for stopped in [false, true] {
        let world = World::new();
        let id = fix_waiting_on_a_held_landing(&world)?;
        retry(&world, &id, Retry::Stage("code".into()))?;
        world.settle(&id);
        holds_uncommitted(&world, &id, &["code.rs"]);
        if stopped {
            stop(&world, &id)?;
        }
        world
            .queue
            .push_again(REPOSITORY, FIX)
            .ok_or("no held landing to push again")?;
        world.queue.plan_submits(vec![Plan::Hold]);
        for _ in 0..3 {
            world.settle(&id);
            match stopped {
                false => still_begun(&world, &id, 2)?,
                true => ensure_eq!(
                    world.stage_state(&id, "code"),
                    Some(StageState::Stopped),
                    "code"
                ),
            }
        }
        ensure_eq!(landings_told(&world), 1, "the landings told");
        ensure_eq!(world.queue.log.count("submit"), 1, "the submits");

        if stopped {
            retry(&world, &id, Retry::Stage("code".into()))?;
            world.settle(&id);
        }
        holds_uncommitted(&world, &id, &[]);
        let later = world.commit(FIX, &["code.rs"]);
        world.settle(&id);
        world.settle(&id);
        submitted_at(&world, &id, &later, 2)?;
    }
    Ok(())
}

fn a_place_kept_by_a_file_says_so(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_waiting_on_a_held_landing(&world)?;
    retry(&world, &id, Retry::Stage("code".into()))?;
    world.settle(&id);
    holds_uncommitted(&world, &id, &["left.rs"]);
    stop(&world, &id)?;
    let words = || -> Result<String, String> {
        let waits = world.status(&id)?.waiting_on.ok_or("it waits on nobody")?;
        ensure_eq!(
            waits.stage.as_deref(),
            Some("code"),
            "the stage of the move"
        );
        Ok(waits.words.unwrap_or_default())
    };
    ensure!(!words()?.contains("left.rs"), "before the landing");
    let landed = world
        .queue
        .push_again(REPOSITORY, FIX)
        .ok_or("no held landing to push again")?;
    for _ in 0..2 {
        world.settle(&id);
        let words = words()?;
        ensure!(
            words.contains(&landed.0) && words.contains("left.rs"),
            "the words: {words}"
        );
        ensure!(
            words.contains("ends by itself as landed"),
            "the end: {words}"
        );
    }
    holds_uncommitted(&world, &id, &[]);
    world.settle(&id);
    ensure!(world.held(&id).is_none(), "the landed fix is kept");
    Ok(())
}

fn a_hand_landing_while_the_stage_has_committed_nothing_more(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_for_ops(&world, "one")?;
    world.settle(&id);
    world.git.commit(REPOSITORY, FIX, &["first.rs"]);
    let code = World::identity("fix", "one", "code", 1);
    world.terminal.set_state(&code, AgentState::Working);
    world.queue.hand_landing(REPOSITORY, FIX, "main");
    for _ in 0..3 {
        world.settle(&id);
        still_begun(&world, &id, 1)?;
    }
    let later = world.commit(FIX, &["fix.rs"]);
    world.terminal.set_state(&code, AgentState::Waiting);
    world.queue.plan_submits(vec![Plan::Hold]);
    world.settle(&id);
    world.settle(&id);
    submitted_at(&world, &id, &later, 1)
}

fn a_landing_with_the_worktree_unread(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_waiting_on_a_held_landing(&world)?;
    retry(&world, &id, Retry::Stage("code".into()))?;
    world.settle(&id);
    stop(&world, &id)?;
    world
        .queue
        .push_again(REPOSITORY, FIX)
        .ok_or("no held landing to push again")?;
    world.place.unreadable(&id.0, "the disk is away");
    world.settle(&id);
    let phase = world.held(&id).map(|held| held.phase);
    ensure_eq!(phase, Some(Phase::Live), "the place, its worktree unread");
    world.place.readable(&id.0);
    world.settle(&id);
    ensure!(world.held(&id).is_none(), "the landed fix is kept");
    Ok(())
}

fn a_landing_told_by_the_inbox_with_no_commit_known_to_be_sent(_: &()) -> Outcome {
    for unread in [false, true] {
        let world = World::new();
        let (id, _) = in_the_queue(&world)?;
        // As a flume that kept no commit of a submit left it.
        world.store.again(&id, |held| held.submission.sent = None);
        let later = world.commit(FIX, &["later.rs"]);
        world.queue.decide(REPOSITORY, FIX, Plan::Land);
        world.queue.plan_submits(vec![Plan::Hold]);
        if unread {
            world.queue.refuse_entry_reads(Some("the record is locked"));
        }
        world.settle(&id);
        submitted_at(&world, &id, &later, 2)?;
        ensure_eq!(landings_told(&world), 1, "the landings told");
    }
    Ok(())
}

fn a_base_place_behind_its_head(_: &()) -> Outcome {
    const SPRING: &str = "train/spring";
    let world = World::new();
    let spring = super::base_places::spring_mended(&world, None)?;
    world.queue.plan_submits(vec![Plan::Hold, Plan::Hold]);
    retry(&world, &spring, Retry::Submission)?;
    let later = world.commit(SPRING, &["later.rs"]);
    world.queue.decide(REPOSITORY, SPRING, Plan::Land);
    for _ in 0..2 {
        world.engine().settle(None);
        let held = world.held(&spring).ok_or("the landing ended the place")?;
        ensure_eq!(held.phase, Phase::Live, "the base place");
        ensure!(
            matches!(held.submission.verdict, Some(Verdict::Landed { .. })),
            "the landing is not recorded: {:?}",
            held.submission
        );
        ensure_eq!(world.queue.log.count("submit"), 1, "the submits");
    }
    retry(&world, &spring, Retry::Submission)?;
    submitted_at(&world, &spring, &later, 2)?;
    world.queue.decide(REPOSITORY, SPRING, Plan::Land);
    world.engine().settle(None);
    let over = world.held(&spring).map(|held| held.phase);
    ensure!(over != Some(Phase::Live), "the landed base place is live");
    Ok(())
}

fn a_drop_past_a_landing(_: &()) -> Outcome {
    let world = World::new();
    let (id, first) = in_the_queue(&world)?;
    world.keep_watch();
    let later = world.commit(FIX, &["later.rs"]);
    world.queue.decide_entry(REPOSITORY, &first.id, Plan::Land);
    let tidy = dropped(&world, &id)?;
    ensure!(tidy.landed.is_empty(), "said as landed: {:?}", tidy.landed);
    ensure_eq!(
        world.git.branch_head(REPOSITORY, FIX),
        Some(later),
        "the branch that no landing holds whole"
    );
    Ok(())
}

fn a_refusal_after_a_landing(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = in_the_queue(&world)?;
    world.commit(FIX, &["later.rs"]);
    world.queue.decide(REPOSITORY, FIX, Plan::Land);
    world
        .queue
        .plan_submits(vec![Plan::Refuse("not now".into())]);
    for _ in 0..3 {
        world.settle(&id);
        world.host.advance(60);
    }
    let held = world.held(&id).ok_or("the refusal ended the place")?;
    ensure_eq!(held.phase, Phase::Live, "the place");
    ensure!(
        matches!(held.submission.verdict, Some(Verdict::Refused { .. })) && held.waiting.is_some(),
        "the refusal is not the place's wait: {:?}",
        held.submission
    );
    ensure_eq!(world.queue.log.count("submit"), 2, "the submits");
    Ok(())
}

fn an_entry_with_no_head(_: &()) -> Outcome {
    let world = World::new();
    let (id, first) = in_the_queue(&world)?;
    let later = world.commit(FIX, &["later.rs"]);
    world.queue.decide(REPOSITORY, FIX, Plan::Land);
    world.queue.records_head(REPOSITORY, &first.id, None);
    world.queue.plan_submits(vec![Plan::Hold]);
    world.settle(&id);
    submitted_at(&world, &id, &later, 2)
}

/// The caller's ask for the submission, forced or not, is refused naming
/// `stage`, and it changes nothing of the place.
fn refused_before(world: &World, id: &PlaceId, stage: &str, when: &str) -> Outcome {
    for force in [false, true] {
        let answer = world.engine().retry(id, Retry::Submission, None, force);
        let reason = answer.refusal().ok_or(format!("{when}: it was taken"))?;
        ensure!(
            reason.contains(&format!("not submitted: {stage} is still to come"))
                && reason.contains("by itself"),
            "{when}: the refusal: {reason}"
        );
        let ours = world.held(id).ok_or("the place is gone")?.submission;
        ensure!(
            !ours.due && !ours.submitting && ours.submits == 0,
            "{when}: the ask was kept: {ours:?}"
        );
        ensure_eq!(
            world.queue.log.count("submit"),
            0,
            format!("{when}: submits")
        );
    }
    Ok(())
}

/// flume's own fix with a stage `check` after its code, which waits on its
/// caller's word to start where `word`.
fn has_a_check(world: &World, word: bool) {
    has_a_check_by(world, word, false);
}

/// [`has_a_check`], the check itself manual where `manual`.
fn has_a_check_by(world: &World, word: bool, manual: bool) {
    world.with_own("fix", |fix| {
        let mut check = fix.stages[0].clone();
        check.name = "check".into();
        if manual {
            check.policy = Policy::Manual;
        }
        if word {
            fix.stages[0].policy = Policy::Manual;
        }
        fix.stages.push(check);
    });
}

fn a_submission_before_the_last_stage(_: &()) -> Outcome {
    for word in [true, false] {
        let world = World::new();
        has_a_check(&world, word);
        world
            .queue
            .plan_submits(vec![Plan::Refuse("not now".into()), Plan::Hold]);
        let id = fix_for_ops(&world, "one")?;
        deliver_fix(&world, &id);
        // No settle has read the first stage's end yet, so no agent of the
        // place is at work and the second stage has not started.
        refused_before(&world, &id, "check", "between the stages")?;
        ensure_eq!(
            world.stage_state(&id, "code"),
            Some(StageState::Delivered),
            "code"
        );
        if word {
            ensure_eq!(
                world.stage_state(&id, "check"),
                Some(StageState::WaitingOnCaller),
                "check"
            );
            retry(&world, &id, Retry::Stage("check".into()))?;
        }
        world.settle(&id);
        ensure_eq!(
            world.stage_state(&id, "check"),
            Some(StageState::Begun),
            "check"
        );
        let check = World::identity("fix", "one", "check", 1);
        for state in [AgentState::Working, AgentState::Waiting] {
            world.terminal.set_state(&check, state);
            refused_before(&world, &id, "check", "in the middle of the last")?;
            ensure_eq!(
                world.stage_state(&id, "check"),
                Some(StageState::Begun),
                "check once the ask was refused"
            );
        }
        let last = world.commit(FIX, &["checked.rs"]);
        world.settle(&id);
        world.settle(&id);
        ensure_eq!(world.queue.log.count("submit"), 1, "the submits");
        // Each stage delivered, and the merge queue refused the submission:
        // its caller's retry sends it.
        retry(&world, &id, Retry::Submission)?;
        submitted_at(&world, &id, &last, 2)?;
    }
    Ok(())
}

fn a_stage_that_a_retry_passed_over(_: &()) -> Outcome {
    let world = World::new();
    has_a_check(&world, false);
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_for_ops(&world, "one")?;
    let stopped = world.engine().stop(&id, true);
    ensure!(stopped.refusal().is_none(), "the stop: {stopped:?}");
    retry(&world, &id, Retry::Stage("check".into()))?;
    world.settle(&id);
    world.commit(FIX, &["checked.rs"]);
    for _ in 0..3 {
        world.settle(&id);
    }
    ensure_eq!(
        world.stage_state(&id, "check"),
        Some(StageState::Delivered),
        "check"
    );
    ensure_eq!(world.queue.log.count("submit"), 0, "submits before code");
    let waits = world.status(&id)?.waiting_on.ok_or("it waits on nobody")?;
    ensure_eq!(waits.stage.as_deref(), Some("code"), "the stage to retry");
    let words = waits.words.unwrap_or_default();
    ensure!(
        words.contains("not submitted: code is still to come"),
        "the wait: {words}"
    );

    // Code counts what was committed since its first start, so it delivers at
    // once, and check runs again after it.
    retry(&world, &id, Retry::Stage("code".into()))?;
    world.settle(&id);
    ensure_eq!(
        world
            .held(&id)
            .map(|held| (held.stages[1].state, held.stages[1].starts)),
        Some((StageState::Begun, 2)),
        "check after code"
    );
    ensure_eq!(world.queue.log.count("submit"), 0, "submits before check");
    let last = world.commit(FIX, &["again.rs"]);
    world.settle(&id);
    world.settle(&id);
    submitted_at(&world, &id, &last, 1)
}

/// A fix whose check delivered though its code was stopped, which a retry of
/// the check passed over; the check is manual where `word`.
fn passed_over(world: &World, word: bool) -> Result<PlaceId, String> {
    has_a_check_by(world, false, word);
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_for_ops(world, "one")?;
    stop(world, &id)?;
    retry(world, &id, Retry::Stage("check".into()))?;
    world.settle(&id);
    world.commit(FIX, &["checked.rs"]);
    for _ in 0..3 {
        world.settle(&id);
    }
    Ok(id)
}

/// The place waits on its caller's retry of code, with why.
fn waits_on_code(world: &World, id: &PlaceId) -> Outcome {
    let waits = world.status(id)?.waiting_on.ok_or("it waits on nobody")?;
    ensure_eq!(
        (waits.act, waits.stage.as_deref()),
        (Act::Retry, Some("code")),
        "the move"
    );
    let words = waits.words.unwrap_or_default();
    ensure!(
        words.contains("code is still to come") && !words.contains("flume finish"),
        "the wait: {words}"
    );
    Ok(())
}

fn a_passed_over_stage_whose_submission_lands(_: &()) -> Outcome {
    let world = World::new();
    let id = passed_over(&world, false)?;
    // A flume that asked for no more than the last stage submitted it.
    world.queue.hand_landing(REPOSITORY, FIX, "main");
    let entry = newest(&world, FIX)?;
    world.store.again(&id, |held| {
        held.submission.id = Some(entry.id.clone());
        held.submission.submits = 1;
        held.submission.due = false;
        // No event holds these two.
        held.waiting = None;
        if let Some(start) = held.stages[0].start.as_mut() {
            start.stop_asked = false;
        }
    });
    for _ in 0..2 {
        world.settle(&id);
        let held = world.held(&id).ok_or("the landing ended the place")?;
        ensure!(
            matches!(held.submission.verdict, Some(Verdict::Landed { .. })),
            "the landing is not recorded: {:?}",
            held.submission
        );
        waits_on_code(&world, &id)?;
    }
    Ok(())
}

fn a_passed_over_stage_before_a_manual_last_one(_: &()) -> Outcome {
    let world = World::new();
    let id = passed_over(&world, true)?;
    ensure_eq!(
        world.stage_state(&id, "check"),
        Some(StageState::Delivered),
        "check"
    );
    waits_on_code(&world, &id)
}

fn a_submission_before_a_manual_last_stage(_: &()) -> Outcome {
    let world = World::new();
    has_a_check_by(&world, false, true);
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_for_ops(&world, "one")?;
    deliver_fix(&world, &id);
    refused_before(&world, &id, "check", "between the stages")?;
    world.settle(&id);
    let last = world.commit(FIX, &["checked.rs"]);
    for _ in 0..3 {
        world.settle(&id);
    }
    ensure_eq!(
        world.stage_state(&id, "check"),
        Some(StageState::Delivered),
        "check"
    );
    let asked = world.engine().retry(&id, Retry::Submission, None, false);
    let why = asked.refusal().ok_or("it was submitted with no word")?;
    ensure!(
        why.contains("not submitted: check delivered") && why.contains("flume finish"),
        "the refusal: {why}"
    );
    ensure_eq!(
        world.queue.log.count("submit"),
        0,
        "submits before the word"
    );
    let finished = world.engine().finish(&id, false);
    ensure!(finished.refusal().is_none(), "the finish: {finished:?}");
    submitted_at(&world, &id, &last, 1)
}

fn a_submission_before_a_run_is_over(_: &()) -> Outcome {
    let world = World::new();
    world
        .kinds
        .set_kinds(REPOSITORY, vec![super::statecharts::landing(false)]);
    let id = super::statecharts::to_test(&world, 1)?;
    refused_before(&world, &id, "main.test", "in the run's test")
}
