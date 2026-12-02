//! A kind runs through on its own (40, 47, 111, 112, 130, 131): each
//! delivery starts the next stage and the last submits, with no caller's
//! word; a failed or conflicting submission starts the kind's fix round
//! with the merge queue's words, and found work from the kind's last stage
//! starts it with the agent's words only where the fix round is a stage
//! before the one that found, every going-back counted together toward
//! the kind's bound; found work from any other stage, and from a last
//! stage that is its kind's own fix round, is taken as needing an answer,
//! no stage before it being able to do that work again, and waits on a
//! retry of that stage, which counts no going-back (41, 42, 48, 49).

use super::agent_modes::mode_from;
use super::settling::{
    archive, change_at_verify, construct_begun, deliver_fix, fix_begun, write_change,
};
use super::world::*;
use crate::seams::kinds::entry;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Act, Retry, Waits};
use flume_fakes::Plan;
use flume_seams::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "run through: under a caller's watch a fix runs from its launch to its landing on the watch's and its agent's settles alone, the landing delivered to its recipient and the place tidied",
            cites: &["119", "131", "I8", "43", "208"],
            run: a_fix_runs_unattended,
        },
        Scenario {
            name: "run through: a change launched with nothing on hold runs construct, code and verify to its landing on its agents' going quiet alone",
            cites: &["S35", "S2", "40", "111", "121", "131"],
            run: s35_a_change_runs_through,
        },
        Scenario {
            name: "run through: a bare change in a repository whose lock records flume/change@3 runs change@3, its code stage one start of one agent for a change of four task groups, status and its line giving `code` with no group count, and the place submitted once verify archives the change",
            cites: &["22", "154", "155", "S119"],
            run: s119_a_locked_change_3_codes_with_one_agent,
        },
        Scenario {
            name: "run through: a bare change in a repository that locks nothing runs change@5, each stage's agent in full from the kind, its code stage one start of one agent for a change of four task groups, its line `change--plan · change@5 · code · run 1 · tasks 0/7 · working`, and the place submitted once verify archives the change",
            cites: &["22", "154", "162", "S119"],
            run: s119_a_bare_change_runs_change_5_through,
        },
        Scenario {
            name: "run through: two fixes launched with notes as briefs each land with no further word",
            cites: &["S36", "40", "111", "131"],
            run: s36_two_fixes_land,
        },
        Scenario {
            name: "fix round: verify finding work starts code at once with the findings, and verify runs again after it",
            cites: &["S35", "131", "41", "48", "22", "30"],
            run: verify_finds_work,
        },
        Scenario {
            name: "fix round: a fix's failed submission starts code, the stage its code names for a failed submission, with a fresh agent and the merge queue's words, counting one going-back, and the fix is submitted again once code delivers",
            cites: &["112", "131", "23"],
            run: a_fixs_failed_submission,
        },
        Scenario {
            name: "fix round: a failed submission's outcome is confirmed once flume acted on it, and the next settle asks no inbox; an earlier submission's outcome given again is confirmed and sends nothing back; one a settle could not act on is left unconfirmed, and one it could not confirm is given again as flume submits the place anew, each acted on once",
            cites: &["133", "111", "112", "124", "74", "99"],
            run: an_outcome_is_confirmed_once_acted_on,
        },
        Scenario {
            name: "fix round: a conflict starts code with words naming the files and the base's revision, and flume merges nothing",
            cites: &["112", "14", "133"],
            run: a_conflict,
        },
        Scenario {
            name: "fix round: a conflict the merge queue answers at submit starts code in that settle with its words, as one its inbox gives does, and is never read as a refusal",
            cites: &["112", "117", "133", "131"],
            run: a_conflict_at_submit,
        },
        Scenario {
            name: "fix round: a conflict the merge queue answers at submit is held in the submit's outcome, so where flume host stops before its verdict is written, the place's reaction after the restart reads it from the place's state, acts on it once, confirms it once and starts code again",
            cites: &["112", "133", "131"],
            run: a_conflict_at_submit_read_from_the_state,
        },
        Scenario {
            name: "fix round: a conflict the merge queue answers at submit, and one its inbox gives, is confirmed once the place's state holds it and before code starts again, so no reader between flume's writes finds code begun again while the merge queue still owes the outcome",
            cites: &["133", "112", "75", "131"],
            run: a_conflict_is_confirmed_before_code_starts_again,
        },
        Scenario {
            name: "run through: a submission the merge queue holds as a request with no entry is open and undecided, never refused, its base driven each command, and the entry an intake takes it in as is followed to its landing, read from the merge queue's record where no inbox gives it",
            cites: &["124", "125", "99", "117", "113", "111"],
            run: a_request_followed_to_its_landing,
        },
        Scenario {
            name: "run through: a submit is counted in the write that records the merge queue's answer, a request, an entry or a refusal, and a reader between flume's writes finds the place submitting and never a submit counted without its answer",
            cites: &["48", "111", "124", "49"],
            run: a_submit_counted_with_its_answer,
        },
        Scenario {
            name: "fix round: a request's entry that failed sends the place back once, whether the record or the inbox gives the failure first, and its next request is never read as the failed entry",
            cites: &["112", "124", "133", "99", "131"],
            run: a_requests_failure_acted_on_once,
        },
        Scenario {
            name: "fix round: a finding then a failure past the kind's bound sends nothing more back, and status gives the move and the words",
            cites: &["112", "131", "23", "130", "56"],
            run: a_finding_then_a_failure_past_the_bound,
        },
        Scenario {
            name: "fix round: a conflict two settles read at once, of a change whose held submission a retry released, starts code once with the merge queue's words and counts once toward the kind's bound, the change sent back never or once before; one sent back to its bound waits on its caller saying so",
            cites: &["47", "49", "111", "112", "131", "74", "75"],
            run: a_released_conflict_read_at_once,
        },
        Scenario {
            name: "run through: a settle that read construct delivered while another started code and code was refused starts nothing past code, and the place waits on a retry of code",
            cites: &["40", "46", "74", "75"],
            run: a_refused_start_read_late,
        },
        Scenario {
            name: "fix round: construct finding work starts nothing, and waits on an answer, status saying it found work",
            cites: &["131", "42", "41", "56"],
            run: construct_finds_work,
        },
        Scenario {
            name: "fix round: a fix's code finding work, its stage naming itself for a failed submission, starts nothing and counts no going-back, and the place waits on a retry of code for an answer, its line, status and end saying code found work with the findings",
            cites: &["131", "42", "41", "56", "130"],
            run: a_fixs_code_finds_work,
        },
        Scenario {
            name: "fix round: a caller's retry of a fix's code that found work, while code's agent is kept open, hands that agent the findings and then the answer in its session, code begun again under its first start, counting no going-back, and the fix lands once code delivers",
            cites: &["42", "48", "49", "131", "198"],
            run: the_retry_that_answers_a_fixs_found_in_its_session,
        },
        Scenario {
            name: "fix round: a caller's retry of a fix's code that found work, once code's agent is no longer kept open, starts code once with a fresh agent, its prompt holding the findings and then the answer, counting no going-back, and the fix lands once code delivers",
            cites: &["42", "48", "49", "131", "198"],
            run: the_retry_that_answers_a_fixs_found,
        },
        Scenario {
            name: "fix round: a kind's one stage, naming no stage for a failed submission, finding work starts nothing and counts no going-back, and the place waits on a retry of that stage for an answer with the words",
            cites: &["23", "131", "42"],
            run: a_last_stage_naming_none_finds_work,
        },
    ]
}

/// The secret of the live start of the place's stage at `index`.
fn secret(world: &World, id: &PlaceId, index: usize) -> Result<Secret, String> {
    Ok(world
        .held(id)
        .and_then(|held| held.stages[index].start.clone())
        .ok_or("no start")?
        .secret
        .value()
        .clone())
}

fn s35_a_change_runs_through(_: &()) -> Outcome {
    let world = World::new();
    let id = construct_begun(&world, "plan")?;
    write_change(&world, "plan");
    world.settle(&id);
    ensure!(
        world
            .stage_state(&id, "code")
            .is_some_and(StageState::running),
        "code did not start in construct's settle"
    );
    world.tick("change/plan", "plan", 0, 2);
    world.settle(&id);
    ensure_eq!(
        world.status(&id)?.tasks.map(|tasks| tasks.len()),
        Some(2),
        "the tasks status gives along the way"
    );
    world.tick("change/plan", "plan", 2, 2);
    world.settle(&id);
    ensure!(
        world
            .stage_state(&id, "verify")
            .is_some_and(StageState::running),
        "verify did not start in code's settle"
    );
    archive(&world, "plan");
    world.settle(&id);
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    // The round after the submission's reads its landing.
    world.settle(&id);
    ensure!(world.held(&id).is_none(), "the landed place is kept");
    ensure_eq!(world.terminal.log.count("open"), 3, "agents opened");
    Ok(())
}

/// A change of four task groups, seven tasks in all.
const FOUR_GROUPS: &[(&str, &str, usize)] = &[
    ("1", "One", 2),
    ("2", "Two", 2),
    ("3", "Three", 2),
    ("4", "Four", 1),
];

/// The place's code stage as status gives it: its label, its group and
/// its starts.
fn code_as_status_gives_it(
    world: &World,
    id: &PlaceId,
) -> Result<(String, Option<flume_core::GroupStatus>, u32), String> {
    let status = world.status(id)?;
    let code = status
        .stages
        .iter()
        .find(|stage| stage.name == "code")
        .ok_or("no code stage")?;
    Ok((code.label(), code.group.clone(), code.starts))
}

fn s119_a_locked_change_3_codes_with_one_agent(_: &()) -> Outcome {
    let world = World::with_every_own_version();
    let hash = world
        .kinds
        .flumes_own()
        .into_iter()
        .find(|own| own.identity.spelled == "flume/change@3")
        .map(|own| own.hash)
        .ok_or("flume holds no change@3")?;
    world
        .kinds
        .set_lock(REPOSITORY, vec![entry("flume", "change", 3, &hash)]);
    one_agent_codes_the_change(&world, 3, None)
}

fn s119_a_bare_change_runs_change_5_through(_: &()) -> Outcome {
    let world = World::with_every_own_version();
    one_agent_codes_the_change(
        &world,
        5,
        Some(Given {
            layer: Layer::Kind,
            value: "full".into(),
            file: None,
        }),
    )
}

/// A bare change run through in `world` as change@`version`, its code
/// stage one start of one agent for a change of four task groups, each
/// stage's agent given `mode` as status gives where it came from, and the
/// place submitted once verify archives the change (22, 154, 162, S119).
fn one_agent_codes_the_change(world: &World, version: u32, mode: Option<Given>) -> Outcome {
    let id = construct_begun(world, "plan")?;
    let status = world.status(&id)?;
    let identity = format!("flume/change@{version}");
    ensure_eq!(
        (status.version, status.identity.as_deref()),
        (version, Some(identity.as_str())),
        "the kind a bare change runs"
    );
    ensure_eq!(mode_from(world, &id)?, mode, "construct's mode");
    world.tick_groups("change/plan", "plan", FOUR_GROUPS, 0);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code once construct delivered"
    );
    ensure_eq!(
        code_as_status_gives_it(world, &id)?,
        ("code".to_string(), None, 1),
        "code as status gives it"
    );
    ensure_eq!(mode_from(world, &id)?, mode, "code's mode");
    let line = world.status(&id)?.line;
    let full = format!("change--plan · change@{version} · code · run 1 · tasks 0/7 · working");
    ensure_eq!(
        (line.stage.as_deref(), line.full.as_str()),
        (Some("code"), full.as_str()),
        "the place's line"
    );
    world.tick_groups("change/plan", "plan", FOUR_GROUPS, 4);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code once two of its groups are ticked"
    );
    ensure_eq!(
        code_as_status_gives_it(world, &id)?,
        ("code".to_string(), None, 1),
        "code as status gives it once two of its groups are ticked"
    );
    world.tick_groups("change/plan", "plan", FOUR_GROUPS, 7);
    world.settle(&id);
    ensure!(
        world
            .stage_state(&id, "verify")
            .is_some_and(StageState::running),
        "verify did not start in code's settle"
    );
    ensure_eq!(
        code_as_status_gives_it(world, &id)?.2,
        1,
        "code's starts once every task is ticked"
    );
    ensure_eq!(mode_from(world, &id)?, mode, "verify's mode");
    archive(world, "plan");
    world.settle(&id);
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    // The round after the submission's reads its landing.
    world.settle(&id);
    ensure!(world.held(&id).is_none(), "the landed place is kept");
    ensure_eq!(
        world.terminal.log.count("open"),
        3,
        "agents opened: construct's, code's one and verify's"
    );
    Ok(())
}

fn s36_two_fixes_land(_: &()) -> Outcome {
    let world = World::new();
    let one = fix_begun(&world, "one")?;
    let two = fix_begun(&world, "two")?;
    deliver_fix(&world, &one);
    world.settle(&one);
    deliver_fix(&world, &two);
    world.settle(&two);
    ensure_eq!(world.queue.log.count("submit"), 2, "submissions");
    // The round after each submission's reads its landing.
    world.settle(&one);
    world.settle(&two);
    for id in [&one, &two] {
        ensure!(world.held(id).is_none(), "the landed place {id} is kept");
        ensure!(!world.place.exists(&id.0), "the landed place {id} stands");
    }
    Ok(())
}

fn verify_finds_work(_: &()) -> Outcome {
    let world = World::new();
    let id = change_at_verify(&world, "plan")?;
    let verify = World::identity("change", "plan", "verify", 1);
    let findings = "Task 2.1 is ticked and its test fails.";
    let answer = world.engine.needs(
        &verify.to_string(),
        &secret(&world, &id, 2)?.0,
        findings,
        StopKind::FoundWork,
    );
    ensure!(answer.refusal().is_none(), "the stop-short was refused");
    world.settle(&id);
    ensure!(
        world
            .terminal
            .log
            .of("close")
            .contains(&format!("close {verify}")),
        "verify's agent was not ended before code started"
    );
    let code = World::identity("change", "plan", "code", 2);
    let prompt = world.prompt(&id, &code).ok_or("code did not start")?;
    ensure!(
        prompt.contains(findings),
        "the findings are not in {prompt}"
    );
    let held = world.held(&id).ok_or("the place is gone")?;
    ensure_eq!(held.submission.send_backs, 1, "goings-back");
    ensure_eq!(
        world.stage_state(&id, "verify"),
        Some(StageState::NotReached),
        "verify, before code delivers again"
    );
    ensure_eq!(world.queue.log.count("submit"), 0, "submissions");
    world.tick("change/plan", "plan", 2, 2);
    world.settle(&id);
    ensure!(
        world
            .stage_state(&id, "verify")
            .is_some_and(StageState::running),
        "verify did not run again"
    );
    ensure_eq!(
        world.held(&id).map(|held| held.stages[2].starts),
        Some(2),
        "verify's starts"
    );
    Ok(())
}

fn a_fixs_failed_submission(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let words = "check test-x failed";
    world
        .queue
        .plan_submits(vec![Plan::Fail(words.into()), Plan::Hold]);
    deliver_fix(&world, &id);
    world.settle(&id);
    // The round after the submission's reads its failure.
    world.settle(&id);
    let code = World::identity("fix", "one", "code", 2);
    let prompt = world.prompt(&id, &code).ok_or("code did not start again")?;
    ensure!(prompt.contains(words), "{words} is not in {prompt}");
    ensure!(
        world
            .stage_state(&id, "code")
            .is_some_and(StageState::running),
        "code, sent back: {:?}",
        world.stage_state(&id, "code")
    );
    ensure_eq!(world.terminal.log.count("open"), 2, "agents opened");
    let status = world.status(&id)?;
    ensure_eq!(
        status.submission.map(|submission| submission.send_backs),
        Some(1),
        "goings-back"
    );
    ensure!(
        status.waiting_on.is_none(),
        "the place waits on its caller: {:?}",
        status.waiting_on
    );
    deliver_fix(&world, &id);
    world.settle(&id);
    ensure_eq!(world.queue.log.count("submit"), 2, "submissions");
    Ok(())
}

fn an_outcome_is_confirmed_once_acted_on(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let location = world
        .held(&id)
        .ok_or("no place")?
        .place
        .materials
        .location
        .clone();
    let gone_back = |world: &World| {
        world
            .held(&id)
            .map(|held| (held.stages[0].starts, held.submission.send_backs))
    };
    world.queue.plan_submits(vec![
        Plan::Fail("check x failed".into()),
        Plan::Hold,
        Plan::Hold,
    ]);

    // The failure sends code back, and is confirmed once that is held: the
    // round after the submission's reads it.
    deliver_fix(&world, &id);
    world.settle(&id);
    world.settle(&id);
    ensure_eq!(
        gone_back(&world),
        Some((2, 1)),
        "code's starts, goings-back"
    );
    let first = world.queue.submissions(REPOSITORY, "fix/one")[0].id.clone();
    ensure_eq!(
        world.queue.log.of("confirm"),
        vec![format!("confirm {first}:failed")],
        "the confirms"
    );
    ensure_eq!(
        world.queue.pending(&location),
        vec![],
        "outcomes left for the next settle"
    );

    // The next settle asks no inbox, flume holding the outcome (111,
    // 133; record 0012).
    world.queue.log.clear();
    world.settle(&id);
    ensure_eq!(world.queue.log.count("inbox"), 0, "inboxes");
    ensure_eq!(world.queue.log.count("confirm"), 0, "confirms");
    ensure_eq!(gone_back(&world), Some((2, 1)), "after the next settle");

    // Submitted again, the first failure given again, as a flume that
    // never confirmed it left it, decides nothing of the place now.
    deliver_fix(&world, &id);
    world.settle(&id);
    let second = world.held(&id).and_then(|held| held.submission.id);
    ensure!(
        second.as_ref().is_some_and(|second| *second != first),
        "the second submission {second:?}"
    );
    world.queue.leave_pending(
        &location,
        &first,
        SubmissionOutcome::Failed {
            words: "check x failed".into(),
        },
    );
    world.queue.log.clear();
    world.settle(&id);
    ensure_eq!(gone_back(&world), Some((2, 1)), "after the earlier failure");
    ensure_eq!(
        world.status(&id)?.submission.and_then(|s| s.verdict),
        None,
        "the verdict of the open submission"
    );
    ensure_eq!(
        world.queue.log.of("confirm"),
        vec![format!("confirm {first}:failed")],
        "the earlier failure confirmed"
    );
    ensure_eq!(world.queue.pending(&location), vec![], "left pending");

    // A failure the settle could not act on is not confirmed.
    world
        .queue
        .decide(REPOSITORY, "fix/one", Plan::Fail("check y failed".into()));
    let second = second.ok_or("no second submission")?;
    world
        .drive
        .refuse_place(&world.store_id(&id), Some("its folder cannot be written"));
    world.queue.log.clear();
    world.settle(&id);
    world.drive.refuse_place(&world.store_id(&id), None);
    ensure_eq!(gone_back(&world), Some((2, 1)), "with no write taken");
    ensure_eq!(world.queue.log.count("confirm"), 0, "confirms of no act");
    ensure_eq!(
        world.queue.pending(&location).len(),
        1,
        "the failure left pending"
    );

    // Acted on at the next settle, whose confirm the merge queue cannot
    // take: left pending while flume holds it and code runs, and given
    // again as flume submits the place anew, it sends nothing back again
    // and is confirmed (111, 133; record 0012).
    world.queue.refuse_confirms(Some("down"));
    world.settle(&id);
    ensure_eq!(gone_back(&world), Some((3, 2)), "acted on");
    ensure_eq!(
        world.queue.pending(&location).len(),
        1,
        "the failure whose confirm was refused"
    );
    world.queue.refuse_confirms(None);
    world.queue.log.clear();
    world.settle(&id);
    ensure_eq!(
        (
            world.queue.log.count("inbox"),
            world.queue.pending(&location).len()
        ),
        (0, 1),
        "inboxes, and the failure pending, while code runs"
    );
    deliver_fix(&world, &id);
    world.settle(&id);
    ensure_eq!(gone_back(&world), Some((3, 2)), "acted on once");
    ensure_eq!(
        world.queue.log.of("confirm"),
        vec![format!("confirm {second}:failed")],
        "the confirm taken"
    );
    ensure_eq!(world.queue.pending(&location), vec![], "left pending");
    Ok(())
}

fn a_conflict(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    world.commit("main", &["src/lib.rs"]);
    let base = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    world.queue.plan_submits(vec![Plan::Conflict(
        vec!["src/lib.rs".into(), "Cargo.lock".into()],
        "src/lib.rs conflicts with main".into(),
    )]);
    deliver_fix(&world, &id);
    let head = world
        .git
        .branch_head(REPOSITORY, "fix/one")
        .ok_or("no branch")?;
    world.settle(&id);
    // The round after the submission's reads its conflict.
    world.settle(&id);
    let code = World::identity("fix", "one", "code", 2);
    let prompt = world.prompt(&id, &code).ok_or("code did not start again")?;
    for named in [
        "src/lib.rs conflicts with main",
        "src/lib.rs, Cargo.lock",
        &base.to_string(),
    ] {
        ensure!(prompt.contains(named), "{named} is not in {prompt}");
    }
    ensure_eq!(
        world.git.branch_head(REPOSITORY, "fix/one"),
        Some(head),
        "the place's branch, which flume moves not"
    );
    ensure_eq!(
        world.git.branch_head(REPOSITORY, "main"),
        Some(base),
        "the base, which flume moves not"
    );
    match world.status(&id)?.submission.and_then(|s| s.verdict) {
        Some(Verdict::Conflict { files, .. }) => ensure_eq!(
            files,
            vec!["src/lib.rs".to_string(), "Cargo.lock".to_string()],
            "the files contested"
        ),
        other => return Err(format!("the verdict status gives: {other:?}")),
    }
    Ok(())
}

fn a_conflict_at_submit(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    world.commit("main", &["src/lib.rs"]);
    let base = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    world.queue.plan_submits(vec![Plan::ConflictAtSubmit(
        vec!["src/lib.rs".into()],
        "conflict on main: src/lib.rs with #66".into(),
    )]);
    deliver_fix(&world, &id);
    world.queue.log.clear();
    world.settle(&id);
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    let code = World::identity("fix", "one", "code", 2);
    let prompt = world
        .prompt(&id, &code)
        .ok_or("code did not start again in the settle that submitted")?;
    for named in [
        "conflict on main: src/lib.rs with #66",
        "The files contested: src/lib.rs.",
        &base.to_string(),
    ] {
        ensure!(prompt.contains(named), "{named} is not in {prompt}");
    }
    let submission = world.status(&id)?.submission.ok_or("no submission")?;
    ensure_eq!(submission.waiting, None, "what the place waits on");
    ensure!(
        matches!(submission.verdict, Some(Verdict::Conflict { .. })),
        "the verdict status gives: {:?}",
        submission.verdict
    );
    world.settle(&id);
    ensure_eq!(
        world.held(&id).map(|held| held.submission.send_backs),
        Some(1),
        "goings-back once the next settle read the queue"
    );
    Ok(())
}

fn a_conflict_at_submit_read_from_the_state(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let location = world
        .held(&id)
        .ok_or("no place")?
        .place
        .materials
        .location
        .clone();
    world.commit("main", &["src/lib.rs"]);
    world.queue.plan_submits(vec![Plan::ConflictAtSubmit(
        vec!["src/lib.rs".into()],
        "conflict on main: src/lib.rs".into(),
    )]);
    deliver_fix(&world, &id);
    world.queue.log.clear();
    // flume host's engine settles the place until its submit is open.
    let engine = world.host_engine();
    engine.settle(Some(&id));
    let mut submit = None;
    for _ in 0..12 {
        let held = world.held(&id).ok_or("no place")?;
        if let Some((key, _)) = held
            .effects
            .iter()
            .find(|(_, open)| matches!(open.act, EffectAct::Submit { .. }))
        {
            submit = Some(key.clone());
            break;
        }
        let Some(key) = held.effects.keys().next().cloned() else {
            engine.react(&id);
            continue;
        };
        let outcome = engine
            .run_effect(&id, &key)
            .ok_or("an effect gave no outcome")?;
        engine.conclude(&id, outcome);
    }
    let submit = submit.ok_or("the place's submit never began")?;
    // The submit's outcome is committed, and flume host stops before the
    // verdict it decided is written.
    let outcome = engine
        .run_effect(&id, &submit)
        .ok_or("the submit gave no outcome")?;
    world
        .drive
        .refuse_next_named("v1.SubmissionDecided", "flume host stopped");
    engine.conclude(&id, outcome);
    let decided = world
        .held(&id)
        .ok_or("no place")?
        .submission
        .decided
        .ok_or("the place's state holds no outcome decided at once")?;
    ensure!(
        matches!(decided.verdict, Some(Verdict::Conflict { .. })) && decided.confirm.is_some(),
        "the outcome decided at once: {decided:?}"
    );
    ensure_eq!(
        world.queue.log.count("confirm"),
        0,
        "the confirms before the restart"
    );
    // flume host starts again and reacts to the place: the outcome, read
    // from the place's state, is acted on once and confirmed once.
    world.host.restart();
    world.drive_place(&id);
    let store = world.store_id(&id);
    let decided_count = world
        .drive
        .events(&store)?
        .iter()
        .filter(|event| event.name() == "v1.SubmissionDecided")
        .count();
    ensure_eq!(decided_count, 1, "the verdicts written");
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    let code = World::identity("fix", "one", "code", 2);
    ensure!(
        world.prompt(&id, &code).is_some(),
        "code did not start again"
    );
    ensure_eq!(world.queue.log.count("confirm"), 1, "the confirms");
    ensure_eq!(
        world.queue.pending(&location),
        vec![],
        "the outcomes the merge queue still owes"
    );
    ensure_eq!(
        world.held(&id).map(|held| held.submission.decided),
        Some(None),
        "the outcome decided at once, once acted on"
    );
    Ok(())
}

fn a_conflict_is_confirmed_before_code_starts_again(_: &()) -> Outcome {
    for (plan, given) in [
        (
            Plan::ConflictAtSubmit(
                vec!["src/lib.rs".into()],
                "conflict on main: src/lib.rs".into(),
            ),
            "at submit",
        ),
        (
            Plan::Conflict(
                vec!["src/lib.rs".into()],
                "conflict on main: src/lib.rs".into(),
            ),
            "by the inbox",
        ),
    ] {
        let world = World::new();
        let id = fix_begun(&world, "one")?;
        let location = world
            .held(&id)
            .ok_or("no place")?
            .place
            .materials
            .location
            .clone();
        world.commit("main", &["src/lib.rs"]);
        world.queue.plan_submits(vec![plan]);
        deliver_fix(&world, &id);
        world.queue.log.clear();
        let seen = owed_once_begun_again(&world, &id, &location);
        world.settle(&id);
        // The round after the submission's reads an outcome its inbox
        // gives.
        world.settle(&id);
        let code = World::identity("fix", "one", "code", 2);
        ensure!(
            world.prompt(&id, &code).is_some(),
            "{given}: code did not start again"
        );
        ensure_eq!(world.queue.log.count("confirm"), 1, "{given}: the confirms");
        ensure_eq!(
            world.queue.pending(&location),
            vec![],
            "{given}: the outcomes the merge queue still owes"
        );
        let seen = seen.lock().unwrap().clone();
        ensure!(
            seen.is_empty(),
            "{given}: a reader found code begun again while the merge queue owed {seen:?}"
        );
    }
    Ok(())
}

/// What the merge queue still owes the place at `location`, read just
/// before each write of the store once code has begun again: another
/// command reads the place and the merge queue at that moment, as a
/// caller's status does beside the settle that acts on the outcome.
fn owed_once_begun_again(
    world: &World,
    id: &PlaceId,
    location: &str,
) -> Arc<Mutex<Vec<SubmissionOutcome>>> {
    fn arm(
        store: Arc<flume_fakes::FakeDriveStore>,
        engine: Arc<flume_core::Engine>,
        queue: Arc<flume_fakes::FakeMergeQueue>,
        id: PlaceId,
        location: String,
        seen: Arc<Mutex<Vec<SubmissionOutcome>>>,
    ) {
        let hook = store.clone();
        hook.before_next_commit(move || {
            let begun_again = engine
                .held(&id)
                .is_some_and(|read| read.stages[0].starts >= 2);
            if begun_again {
                seen.lock().unwrap().extend(queue.pending(&location));
            }
            arm(store, engine, queue, id, location, seen);
        });
    }
    let seen = Arc::new(Mutex::new(Vec::new()));
    arm(
        world.drive.clone(),
        Arc::new(world.host_engine()),
        world.queue.clone(),
        id.clone(),
        location.to_string(),
        seen.clone(),
    );
    seen
}

/// A request the fake answers submit with, its entry coming to `then`.
fn request(then: Plan, to_place: bool) -> Plan {
    Plan::Request {
        then: Box::new(then),
        to_place,
    }
}

/// Each submission a reader finds of `id` between two writes of the
/// store: read just before each write, as another command reading the
/// place at that moment reads it.
fn read_between_writes(world: &World, id: &PlaceId) -> Arc<Mutex<Vec<SubmissionHeld>>> {
    fn arm(
        store: Arc<flume_fakes::FakeDriveStore>,
        engine: Arc<flume_core::Engine>,
        id: PlaceId,
        seen: Arc<Mutex<Vec<SubmissionHeld>>>,
    ) {
        let hook = store.clone();
        hook.before_next_commit(move || {
            if let Some(read) = engine.held(&id) {
                seen.lock().unwrap().push(read.submission);
            }
            arm(store, engine, id, seen);
        });
    }
    let seen = Arc::new(Mutex::new(Vec::new()));
    arm(
        world.drive.clone(),
        Arc::new(world.host_engine()),
        id.clone(),
        seen.clone(),
    );
    seen
}

fn a_submit_counted_with_its_answer(_: &()) -> Outcome {
    for (plan, answer) in [
        (request(Plan::Hold, false), "a request"),
        (Plan::Hold, "an entry"),
        (Plan::Refuse("the queue is closed".into()), "a refusal"),
    ] {
        let world = World::new();
        let id = fix_begun(&world, "one")?;
        world.queue.plan_submits(vec![plan]);
        let seen = read_between_writes(&world, &id);
        deliver_fix(&world, &id);
        world.settle(&id);
        ensure_eq!(world.queue.log.count("submit"), 1, "{answer}: submissions");
        let last = world.held(&id).ok_or("the place is gone")?.submission;
        ensure_eq!(last.submits, 1, "{answer}: the submits counted");
        ensure!(!last.submitting, "{answer}: still submitting: {last:?}");
        let mut seen = seen.lock().unwrap().clone();
        seen.push(last);
        for read in &seen {
            ensure!(
                read.submits == 0
                    || read.request.is_some()
                    || read.id.is_some()
                    || read.verdict.is_some(),
                "{answer}: a reader found a submit counted without its answer: {read:?}"
            );
        }
        ensure!(
            seen.iter().any(|read| read.submitting && read.submits == 0),
            "{answer}: no reader found the place submitting: {seen:?}"
        );
    }
    Ok(())
}

fn a_request_followed_to_its_landing(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    world.queue.plan_submits(vec![request(Plan::Land, false)]);
    world.queue.moves_on_its_own();
    deliver_fix(&world, &id);
    // The round that submits it, and two rounds after that drive its base.
    world.settle(&id);
    world.settle(&id);
    world.settle(&id);
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    let status = world.status(&id)?;
    let submission = status.submission.clone().ok_or("no submission")?;
    ensure_eq!(submission.request.as_deref(), Some("1"), "the request");
    ensure_eq!(submission.read, SubmissionRead::None, "the entry read");
    ensure_eq!(submission.verdict, None, "the verdict");
    ensure_eq!(submission.waiting, None, "what the place waits on");
    ensure!(status.waiting_on.is_none(), "{:?}", status.waiting_on);
    ensure_eq!(world.queue.log.count("step"), 2, "rounds driven");
    let entry = world
        .queue
        .take_in(REPOSITORY, "fix/one")
        .ok_or("no request to take in")?;
    world.settle(&id);
    let held = world.held(&id).ok_or("the place is gone")?;
    ensure_eq!(held.submission.id, Some(entry.id), "the entry recorded");
    match world
        .status(&id)?
        .submission
        .map(|submission| submission.read)
    {
        Some(SubmissionRead::Found { submission })
            if submission.state == SubmissionState::Waiting
                && submission.request.as_deref() == Some("1") => {}
        other => return Err(format!("the entry status reads: {other:?}")),
    }
    world.queue.run_round(REPOSITORY, "main");
    ensure!(
        world
            .queue
            .pending(&held.place.materials.location)
            .is_empty(),
        "an outcome left for the place's inbox"
    );
    world.settle(&id);
    // The round after the submission's reads its landing.
    world.settle(&id);
    ensure!(world.held(&id).is_none(), "the landed place is kept");
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    Ok(())
}

fn a_requests_failure_acted_on_once(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    world.queue.plan_submits(vec![
        request(Plan::Fail("check x failed".into()), false),
        request(Plan::Fail("check y failed".into()), true),
        request(Plan::Land, false),
    ]);
    world.queue.moves_on_its_own();
    let location = world
        .held(&id)
        .ok_or("no place")?
        .place
        .materials
        .location
        .clone();
    let code_starts = |world: &World| {
        world
            .held(&id)
            .map(|held| (held.stages[0].starts, held.submission.send_backs))
    };

    // The record gives the failure first; the inbox gives it after.
    deliver_fix(&world, &id);
    world.settle(&id);
    let failed = world
        .queue
        .take_in(REPOSITORY, "fix/one")
        .ok_or("no request")?;
    world.queue.run_round(REPOSITORY, "main");
    world.settle(&id);
    ensure_eq!(
        code_starts(&world),
        Some((2, 1)),
        "code's starts, goings-back"
    );
    let code = World::identity("fix", "one", "code", 2);
    let prompt = world.prompt(&id, &code).ok_or("code did not start again")?;
    ensure!(prompt.contains("check x failed"), "{prompt}");
    world.queue.leave_pending(
        &location,
        &failed.id,
        SubmissionOutcome::Failed {
            words: "check x failed".into(),
        },
    );
    world.settle(&id);
    ensure_eq!(code_starts(&world), Some((2, 1)), "after the inbox gave it");

    // The next request is not the failed entry, which is read as none.
    deliver_fix(&world, &id);
    world.settle(&id);
    let submission = world.status(&id)?.submission.ok_or("no submission")?;
    ensure_eq!(submission.submits, 2, "submissions");
    ensure_eq!(submission.request.as_deref(), Some("1"), "the request");
    ensure_eq!(submission.read, SubmissionRead::None, "the entry read");
    ensure_eq!(code_starts(&world), Some((2, 1)), "before it is taken in");

    // The inbox gives the failure first; the record gives it after.
    world
        .queue
        .take_in(REPOSITORY, "fix/one")
        .ok_or("no request")?;
    world.queue.run_round(REPOSITORY, "main");
    world.settle(&id);
    ensure_eq!(
        code_starts(&world),
        Some((3, 2)),
        "code's starts, goings-back"
    );
    world.settle(&id);
    ensure_eq!(
        code_starts(&world),
        Some((3, 2)),
        "after the record gave it"
    );

    deliver_fix(&world, &id);
    world.settle(&id);
    world
        .queue
        .take_in(REPOSITORY, "fix/one")
        .ok_or("no request")?;
    world.queue.run_round(REPOSITORY, "main");
    world.settle(&id);
    // The round after the submission's reads its landing.
    world.settle(&id);
    ensure!(world.held(&id).is_none(), "the landed place is kept");
    ensure_eq!(world.queue.log.count("submit"), 3, "submissions");
    Ok(())
}

fn a_finding_then_a_failure_past_the_bound(_: &()) -> Outcome {
    let world = World::new();
    let code = stage(
        "code",
        Some(Deliverable::Commits),
        "{{brief}}{{#words}} {{words}}{{/words}}",
    );
    let mut verify = stage(
        "verify",
        Some(Deliverable::CommittedReport {
            path: "verify.md".into(),
        }),
        "Check it.{{#words}} {{words}}{{/words}}",
    );
    verify.send_back_to = Some("code".into());
    verify.send_back_limit = Some(1);
    world
        .kinds
        .set_kinds(REPOSITORY, vec![kind("mend", true, vec![code, verify])]);
    world
        .queue
        .plan_submits(vec![Plan::Fail("check test-y failed".into())]);
    launched(&world.engine.launch(&launch("mend", "one", Some("x"))))?;
    let id = World::id("mend", "one");
    world.settle(&id);
    world.commit("mend/one", &["a.rs"]);
    world.settle(&id);
    let first = World::identity("mend", "one", "verify", 1);
    let answer = world.engine.needs(
        &first.to_string(),
        &secret(&world, &id, 1)?.0,
        "a.rs leaves a case out",
        StopKind::FoundWork,
    );
    ensure!(answer.refusal().is_none(), "the stop-short was refused");
    world.settle(&id);
    ensure_eq!(
        world.held(&id).map(|held| held.submission.send_backs),
        Some(1),
        "goings-back after the finding"
    );
    world.commit("mend/one", &["b.rs"]);
    world.settle(&id);
    world.commit("mend/one", &["verify.md"]);
    let failed_at = world.host.now();
    world.settle(&id);
    // The round after the submission's reads its failure.
    world.settle(&id);
    let status = world.status(&id)?;
    let submission = status.submission.clone().ok_or("no submission")?;
    ensure_eq!(submission.submits, 1, "submissions");
    ensure_eq!(submission.send_backs, 1, "goings-back");
    ensure_eq!(world.terminal.log.count("open"), 4, "agents opened");
    ensure_eq!(status.phase, Phase::Live, "the place");
    let waiting = status.waiting_on.ok_or("the place waits on nobody")?;
    ensure_eq!(
        (waiting.act, waiting.stage.as_deref(), waiting.why),
        (Act::Retry, Some("code"), Waits::PastBound),
        "the move the place waits on"
    );
    ensure_eq!(waiting.since, Some(failed_at), "since when it waits");
    ensure!(
        waiting
            .words
            .as_deref()
            .is_some_and(|words| words.contains("check test-y failed")),
        "the merge queue's words are not given: {:?}",
        waiting.words
    );
    Ok(())
}

/// The words the merge queue gives the released change's conflict.
const CONFLICT: &str = "conflict on main: workers/control-plane/moon.yml";

/// A change@2 launched with its submission held, sent back `findings`
/// times by verify's finding work, its last verify delivered, and the
/// hold released by a retry naming the submission; the request that
/// opened is taken in and found in conflict with its base, unsettled.
fn released_in_conflict(world: &World, findings: u32) -> Result<PlaceId, String> {
    let mut change = launch("change@2", "plan", Some("plan it"));
    change.hold_submission = true;
    launched(&world.engine.launch(&change))?;
    let id = World::id("change", "plan");
    world.settle(&id);
    write_change(world, "plan");
    world.settle(&id);
    world.settle(&id);
    world.tick("change/plan", "plan", 1, 1);
    world.settle(&id);
    world.settle(&id);
    for finding in 0..findings {
        let verify = World::identity("change", "plan", "verify", finding + 1);
        let answer = world.engine.needs(
            &verify.to_string(),
            &secret(world, &id, 2)?.0,
            "a case is left out",
            StopKind::FoundWork,
        );
        ensure!(answer.refusal().is_none(), "the stop-short was refused");
        world.settle(&id);
        world.tick("change/plan", "plan", 1, 1);
        world.settle(&id);
        world.settle(&id);
    }
    ensure!(
        world
            .stage_state(&id, "verify")
            .is_some_and(StageState::running),
        "verify did not run"
    );
    archive(world, "plan");
    world.settle(&id);
    ensure_eq!(
        world.queue.log.count("submit"),
        0,
        "a held submission was made"
    );
    world.queue.plan_submits(vec![request(
        Plan::Conflict(
            vec!["workers/control-plane/moon.yml".into()],
            CONFLICT.into(),
        ),
        false,
    )]);
    world.queue.moves_on_its_own();
    let retried = world.answered(world.engine.retry(&id, Retry::Submission, None, false));
    ensure!(retried.refusal().is_none(), "the retry was refused");
    world
        .queue
        .take_in(REPOSITORY, "change/plan")
        .ok_or("no request to take in")?;
    world.queue.run_round(REPOSITORY, "main");
    Ok(id)
}

/// Two settles of the place at once, as a caller's watch and an agent
/// going quiet settle it together: the second runs whole just
/// before the first's first write, which then reads again.
fn two_settles_at_once(world: &World, id: &PlaceId) -> Outcome {
    // flume host decides each place's events in turn: the two settles
    // asked at once are taken one after the other (flume-host-decides-
    // each-places-events-in-turn).
    world.settle(id);
    world.settle(id);
    Ok(())
}

/// Two settles at once, as the walkthrough's settle and its agent's
/// going quiet settle together: one reads construct delivered and, before
/// it starts the stage after it, the other runs whole, starting code,
/// which its stream's table for code refuses. The first then reads code
/// refused and current, and starts nothing.
fn a_refused_start_read_late(_: &()) -> Outcome {
    let world = World::new();
    let id = construct_begun(&world, "plan")?;
    let stream = world.held(&id).ok_or("no held state")?.place.stream.name;
    world.host.set_kind_sessions(
        &stream,
        "change",
        Some(KindSessions {
            stages: BTreeMap::from([(
                "code".to_string(),
                StageSession {
                    session: None,
                    unknown: vec!["pool".into()],
                },
            )]),
            ..KindSessions::default()
        }),
    );
    write_change(&world, "plan");
    // flume host decides each place's events in turn: the second settle
    // reads what the first committed.
    world.settle(&id);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Refused),
        "code"
    );
    ensure_eq!(
        world.stage_state(&id, "verify"),
        Some(StageState::NotReached),
        "verify"
    );
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    let status = world.status(&id)?;
    let words = status.stages[1]
        .refused_setting
        .clone()
        .ok_or("no refusal given")?;
    ensure!(
        words.contains(&format!("streams.{stream}.kinds.change.stages.code.pool")),
        "the refusal names not code's table and the key: {words}"
    );
    let waiting = status.waiting_on.ok_or("the place waits on nobody")?;
    ensure_eq!(
        (waiting.act, waiting.stage.as_deref(), waiting.why),
        (Act::Retry, Some("code"), Waits::Refused),
        "the move the place waits on"
    );
    Ok(())
}

fn a_released_conflict_read_at_once(_: &()) -> Outcome {
    for findings in [0, 1] {
        let world = World::new();
        let id = released_in_conflict(&world, findings)?;
        let opened = world.terminal.log.count("open");
        two_settles_at_once(&world, &id)?;
        let code = World::identity("change", "plan", "code", findings + 2);
        let prompt = world.prompt(&id, &code).ok_or("code did not start again")?;
        ensure!(prompt.contains(CONFLICT), "{CONFLICT} is not in {prompt}");
        ensure!(
            world
                .stage_state(&id, "code")
                .is_some_and(StageState::running),
            "code, sent back after {findings} findings: {:?}",
            world.stage_state(&id, "code")
        );
        ensure_eq!(
            world.terminal.log.count("open"),
            opened + 1,
            "agents opened for the fix round"
        );
        let status = world.status(&id)?;
        let submission = status.submission.ok_or("no submission")?;
        ensure_eq!(submission.send_backs, findings + 1, "goings-back");
        ensure_eq!(submission.waiting, None, "what the submission waits on");
        ensure!(
            status.waiting_on.is_none(),
            "the place waits on its caller: {:?}",
            status.waiting_on
        );
        world.settle(&id);
        ensure_eq!(
            world.held(&id).map(|held| held.submission.send_backs),
            Some(findings + 1),
            "goings-back after a later settle"
        );
        ensure_eq!(
            world.terminal.log.count("open"),
            opened + 1,
            "agents opened after a later settle"
        );
    }
    let world = World::new();
    let id = released_in_conflict(&world, 2)?;
    let opened = world.terminal.log.count("open");
    two_settles_at_once(&world, &id)?;
    ensure_eq!(
        world.terminal.log.count("open"),
        opened,
        "agents opened past the bound"
    );
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Delivered),
        "code, past the bound"
    );
    let status = world.status(&id)?;
    ensure_eq!(
        status.submission.map(|submission| submission.send_backs),
        Some(2),
        "goings-back"
    );
    let waiting = status.waiting_on.ok_or("the place waits on nobody")?;
    ensure_eq!(
        (waiting.act, waiting.stage.as_deref(), waiting.why),
        (Act::Retry, Some("code"), Waits::PastBound),
        "the move the place waits on"
    );
    ensure!(
        waiting
            .words
            .as_deref()
            .is_some_and(|words| words.contains(CONFLICT)),
        "the merge queue's words are not given: {:?}",
        waiting.words
    );
    Ok(())
}

fn construct_finds_work(_: &()) -> Outcome {
    let world = World::new();
    let id = construct_begun(&world, "plan")?;
    let construct = World::identity("change", "plan", "construct", 1);
    let findings = "The brief's log already exists on main.";
    let answer = world.engine.needs(
        &construct.to_string(),
        &secret(&world, &id, 0)?.0,
        findings,
        StopKind::FoundWork,
    );
    ensure!(answer.refusal().is_none(), "the stop-short was refused");
    world.settle(&id);
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    let status = world.status(&id)?;
    ensure_eq!(status.stages[0].state, StageState::EndedShort, "construct");
    ensure_eq!(status.stages[1].state, StageState::NotReached, "code");
    ensure_eq!(
        status.stages[0].end.clone().and_then(|end| end.needs),
        Some(StopKind::FoundWork),
        "the kind status gives"
    );
    let waiting = status.waiting_on.ok_or("the place waits on nobody")?;
    ensure_eq!(
        (waiting.act, waiting.stage.as_deref(), waiting.why),
        (Act::Retry, Some("construct"), Waits::Answer),
        "the move the place waits on"
    );
    ensure_eq!(waiting.words.as_deref(), Some(findings), "the words");
    ensure_eq!(
        world.held(&id).map(|held| held.submission.send_backs),
        Some(0),
        "goings-back"
    );
    Ok(())
}

fn a_fix_runs_unattended(_: &()) -> Outcome {
    let world = World::new();
    world.engine.settle_every(30);
    world.terminal.add_session("ops", AgentState::Waiting);
    let id = World::id("fix", "one");
    let mut fix = launch("fix", "one", Some("mend it"));
    fix.recipients = vec!["ops".into()];
    launched(&world.engine.launch(&fix))?;
    // From here only the watch settles every place on its bound, and the
    // agent's going quiet settles its own; no caller acts.
    world.engine().settle_every(30);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code, at the watch's first settle"
    );
    deliver_fix(&world, &id);
    world.settle(&id);
    for _ in 0..3 {
        world.host.advance(30);
        world.engine().settle_every(30);
    }
    ensure!(world.held(&id).is_none(), "the place's document stands");
    ensure!(!world.place.exists(&id.0), "the place's worktree stands");
    ensure!(
        world.queue.log.count("submit") == 1,
        "submissions: {:?}",
        world.queue.log.of("submit")
    );
    let notices = world.terminal.notices("ops");
    ensure!(
        notices
            .iter()
            .any(|notice| notice.contains("code delivered"))
            && notices.iter().any(|notice| notice.contains("landed")),
        "the notices to ops: {notices:?}"
    );
    ensure!(
        world
            .engine
            .every_place()
            .iter()
            .all(|read| read.place.id != id),
        "a tidied document stands with every end delivered"
    );
    Ok(())
}

/// A fix named `one`, its ends to `ops`, whose code agent stopped short
/// having found work, `findings` its words, settled once quiet.
fn a_fixs_code_found(world: &World, findings: &str) -> Result<PlaceId, String> {
    world.terminal.add_session("ops", AgentState::Waiting);
    let mut fix = launch("fix", "one", Some("mend it"));
    fix.recipients = vec!["ops".into()];
    launched(&world.engine.launch(&fix))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    let code = World::identity("fix", "one", "code", 1);
    let answer = world.engine.needs(
        &code.to_string(),
        &secret(world, &id, 0)?.0,
        findings,
        StopKind::FoundWork,
    );
    ensure!(answer.refusal().is_none(), "the stop-short was refused");
    world.settle(&id);
    Ok(id)
}

fn a_fixs_code_finds_work(_: &()) -> Outcome {
    let world = World::new();
    let findings = "The landing is read from another host's queue, outside this place.";
    let id = a_fixs_code_found(&world, findings)?;
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    let status = world.status(&id)?;
    ensure_eq!(status.stages[0].state, StageState::EndedShort, "code");
    ensure_eq!(
        status.stages[0].end.clone().and_then(|end| end.needs),
        Some(StopKind::FoundWork),
        "the kind status gives"
    );
    ensure_eq!(
        status
            .submission
            .clone()
            .map(|submission| submission.send_backs),
        Some(0),
        "goings-back"
    );
    let waiting = status
        .waiting_on
        .clone()
        .ok_or("the place waits on nobody")?;
    ensure_eq!(
        (waiting.act, waiting.stage.as_deref(), waiting.why),
        (Act::Retry, Some("code"), Waits::Answer),
        "the move the place waits on"
    );
    ensure_eq!(waiting.words.as_deref(), Some(findings), "the words");
    ensure!(
        waiting.open_until.is_some() && waiting.closed.is_none(),
        "code's agent is not kept open for the answer: {waiting:?}"
    );
    let line = world.engine().line(&id, None).ok_or("no line")?;
    ensure_eq!(
        line.state.as_str(),
        "waiting on an answer",
        "the line's state"
    );
    ensure!(
        status.ends.iter().any(|end| matches!(&end.end.of,
            EndOf::Stage { stage, state: StageState::EndedShort, end, .. }
                if stage == "code"
                    && end.needs == Some(StopKind::FoundWork)
                    && end.words.as_deref() == Some(findings))),
        "the ends: {:?}",
        status.ends
    );
    ensure!(
        world.terminal.notices("ops").iter().any(|notice| notice
            .contains("fix--one (mend it) code found work, its agent kept open for the answer")),
        "the notices to ops: {:?}",
        world.terminal.notices("ops")
    );
    world.settle(&id);
    ensure_eq!(
        world.terminal.log.count("open"),
        1,
        "agents opened after a later settle"
    );
    ensure_eq!(
        world.held(&id).map(|held| held.submission.send_backs),
        Some(0),
        "goings-back after a later settle"
    );
    Ok(())
}

/// The findings and the answer to them a fix's code is handed or a fresh
/// start's prompt carries, and the caller's retry of code with that
/// answer, taken (42, 49).
const FIX_FINDINGS: &str = "The landing is read from another host's queue, outside this place.";
const FIX_ANSWER: &str = "Read it from this host's queue alone; the other host's is not ours.";

fn retried_with_the_answer(world: &World, id: &PlaceId) -> Outcome {
    let retried = world.answered(world.engine.retry(
        id,
        Retry::Stage("code".into()),
        Some(FIX_ANSWER.into()),
        false,
    ));
    ensure!(
        retried.refusal().is_none(),
        "the retry was refused: {retried:?}"
    );
    Ok(())
}

/// The fix `id`, its code having taken its answer, delivered, settled
/// with no going-back counted, and landed once.
fn lands_with_no_going_back(world: &World, id: &PlaceId) -> Outcome {
    ensure_eq!(
        world.held(id).map(|held| held.submission.send_backs),
        Some(0),
        "goings-back"
    );
    deliver_fix(world, id);
    world.settle(id);
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    // The round after the submission's reads its landing.
    world.settle(id);
    ensure!(world.held(id).is_none(), "the landed place is kept");
    Ok(())
}

fn the_retry_that_answers_a_fixs_found_in_its_session(_: &()) -> Outcome {
    let world = World::new();
    let id = a_fixs_code_found(&world, FIX_FINDINGS)?;
    retried_with_the_answer(&world, &id)?;
    let first = World::identity("fix", "one", "code", 1);
    ensure_eq!(
        world.terminal.sent_to(&first).last().cloned(),
        Some(format!(
            "The question: {FIX_FINDINGS}\n\nThe answer: {FIX_ANSWER}"
        )),
        "the last words code's agent was sent"
    );
    let held = world.held(&id).ok_or("no held state")?;
    let stage = &held.stages[0];
    ensure_eq!(
        (
            stage.state,
            stage.starts,
            stage.start.as_ref().map(|start| (start.n, start.live)),
            world.terminal.log.count("open"),
        ),
        (StageState::Begun, 1, Some((1, true)), 1),
        "code, its starts, its start and whether it is live, and the agents opened"
    );
    lands_with_no_going_back(&world, &id)
}

fn the_retry_that_answers_a_fixs_found(_: &()) -> Outcome {
    let world = World::new();
    let id = a_fixs_code_found(&world, FIX_FINDINGS)?;
    world.host.advance(flume_core::KEEP_OPEN);
    retried_with_the_answer(&world, &id)?;
    world.settle(&id);
    ensure_eq!(world.terminal.log.count("open"), 2, "agents opened");
    let code = World::identity("fix", "one", "code", 2);
    let prompt = world.prompt(&id, &code).ok_or("code did not start again")?;
    match (prompt.find(FIX_FINDINGS), prompt.find(FIX_ANSWER)) {
        (Some(question), Some(answered)) if question < answered => {}
        _ => return Err(format!("the findings then the answer are not in {prompt}")),
    }
    lands_with_no_going_back(&world, &id)
}

fn a_last_stage_naming_none_finds_work(_: &()) -> Outcome {
    let world = World::new();
    let review = stage(
        "review",
        Some(Deliverable::CommittedReport {
            path: "review.md".into(),
        }),
        "Review it.{{#words}} {{words}}{{/words}}",
    );
    world
        .kinds
        .set_kinds(REPOSITORY, vec![kind("audit", true, vec![review])]);
    launched(&world.engine.launch(&launch("audit", "one", Some("x"))))?;
    let id = World::id("audit", "one");
    world.settle(&id);
    let review = World::identity("audit", "one", "review", 1);
    let findings = "The parser drops a trailing comment.";
    let answer = world.engine.needs(
        &review.to_string(),
        &secret(&world, &id, 0)?.0,
        findings,
        StopKind::FoundWork,
    );
    ensure!(answer.refusal().is_none(), "the stop-short was refused");
    world.settle(&id);
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    ensure_eq!(
        world.stage_state(&id, "review"),
        Some(StageState::EndedShort),
        "review"
    );
    let status = world.status(&id)?;
    let waiting = status.waiting_on.ok_or("the place waits on nobody")?;
    ensure_eq!(
        (waiting.act, waiting.stage.as_deref(), waiting.why),
        (Act::Retry, Some("review"), Waits::Answer),
        "the move the place waits on"
    );
    ensure_eq!(waiting.words.as_deref(), Some(findings), "the words");
    ensure_eq!(
        status.submission.map(|submission| submission.send_backs),
        Some(0),
        "goings-back"
    );
    Ok(())
}
