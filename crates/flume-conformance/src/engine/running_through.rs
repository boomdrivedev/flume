//! A kind runs through on its own: each delivery starts the next stage
//! and the last submits, with no caller's word
//! (a-delivered-stage-ends-once-its-agent-is-quiet-and-the-next-stage-follows).
//! A failed or conflicting submission starts the kind's fix round with
//! the merge queue's words, and found work from the kind's last stage
//! starts it with the agent's words only where the fix round is a stage
//! before the one that found, every going-back counted together toward
//! the kind's bound
//! (flume-runs-a-stage-again-on-its-own-only-for-a-failed-submission-or-a-found).
//! Found work from any other stage, and from a last stage that is its
//! kind's own fix round, is taken as needing an answer, no stage before
//! it being able to do that work again, and waits on a retry of that
//! stage, which counts no going-back.

use super::agent_modes::mode_from;
use super::settling::{
    archive, change_at_verify, construct_begun, deliver_fix, fix_begun, write_change, FORGE,
};
use super::world::*;
use crate::kept::Kept;
use crate::seams::kinds::entry;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Act, Retry, Waits};
use flume_fakes::Plan;
use flume_seams::*;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "run through: under a caller's watch a fix runs from its launch to its landing on the watch's and its agent's settles alone, the landing delivered to its recipient and the place tidied",
            cites: &["119", "131", "I8", "43", "208"],
            run: a_fix_runs_unattended,
        },
        Scenario {
            name: "run through: a change launched runs construct, code and verify to its landing on its agents' going quiet alone",
            cites: &["S35", "S2", "40", "111", "121", "131"],
            run: s35_a_change_runs_through,
        },
        Scenario {
            name: "run through: a bare change in a repository whose lock records flume/change@3 runs change@3, its code stage one start of one agent for a change of four task groups, status and its line giving `code` with no group count, and the place submitted once verify archives the change",
            cites: &["22", "154", "155", "S119"],
            run: s119_a_locked_change_3_codes_with_one_agent,
        },
        Scenario {
            name: "run through: a bare change in a repository whose lock records flume/change@5 runs change@5, each stage's agent in full from the kind, its code stage one start of one agent for a change of four task groups, its line `change--plan · change@5 · code · run 1 · tasks 0/7 · working`, and the place submitted once verify archives the change",
            cites: &["22", "154", "155", "162", "S119"],
            run: s119_a_locked_change_5_runs_through,
        },
        Scenario {
            name: "run through: a bare change in a repository whose lock records flume/change@6 runs change@6, propose writing a change of four task groups, apply's one agent ticking every task and verify archiving it, the sessions main.propose#1/1, main.apply#1/1 and main.verify#1/1 each started once with one agent in full from the kind, and the place submitted once, after verify delivers",
            cites: &["22", "154", "155", "162"],
            run: a_bare_change_runs_change_6_through,
        },
        Scenario {
            name: "run through: a bare change in a repository whose lock records flume/change@7 runs change@7, propose writing a change of four task groups, apply's one agent ticking every task and verify archiving it, the sessions main.propose#1/1, main.apply#1/1 and main.verify#1/1 each started once with one agent in full from the kind, verify's prompt holding the fake merge queue's checks, queue-checks main, and the place submitted once, after verify delivers",
            cites: &["22", "154", "155", "162", "27"],
            run: a_bare_change_runs_change_7_through,
        },
        Scenario {
            name: "run through: a bare change in a repository whose lock records flume/change@9 runs change@9, propose writing a change of four task groups, apply's one agent ticking every task and verify archiving it, the sessions main.propose#1/1, main.apply#1/1 and main.verify#1/1 each started once with one agent in full from the kind, verify's prompt holding the fake merge queue's checks, queue-checks main, and the place submitted once, after verify delivers",
            cites: &["22", "154", "155", "162", "27"],
            run: a_bare_change_runs_change_9_through,
        },
        Scenario {
            name: "run through: a bare change in a repository whose lock records flume/change@10 runs change@10, propose writing a change of four task groups, apply's one agent ticking every task and verify archiving it, the sessions main.propose#1/1, main.apply#1/1 and main.verify#1/1 each started once with one agent in full from the kind, verify's prompt holding the fake merge queue's checks, queue-checks main, and the place submitted once, after verify delivers",
            cites: &["22", "154", "155", "162", "27"],
            run: a_bare_change_runs_change_10_through,
        },
        Scenario {
            name: "run through: a bare change in a repository whose lock records flume/change@11 runs change@11, propose writing a change of four task groups, apply's one agent ticking every task and verify archiving it, the sessions main.propose#1/1, main.apply#1/1 and main.verify#1/1 each started once with one agent in full from the kind, verify's prompt holding the fake merge queue's checks, queue-checks main, and the place submitted once, after verify delivers",
            cites: &["22", "154", "155", "162", "27"],
            run: a_bare_change_runs_change_11_through,
        },
        Scenario {
            name: "run through: a bare change in a repository whose lock records flume/change@12 runs change@12, propose writing a change of four task groups, apply's one agent ticking every task and verify archiving it, the sessions main.propose#1/1, main.apply#1/1 and main.verify#1/1 each started once with one agent in full from the kind, verify's prompt holding the fake merge queue's checks, queue-checks main, and the place submitted once, after verify delivers",
            cites: &["22", "154", "155", "162", "27"],
            run: a_bare_change_runs_change_12_through,
        },
        Scenario {
            name: "run through: a bare change in a repository whose lock records flume/change@13 runs change@13, propose writing a change of four task groups, apply's one agent ticking every task and verify archiving it, the sessions main.propose#1/1, main.apply#1/1 and main.verify#1/1 each started once with one agent in full from the kind, verify's prompt holding the fake merge queue's checks, queue-checks main, and the place submitted once, after verify delivers",
            cites: &["22", "154", "155", "162", "27"],
            run: a_bare_change_runs_change_13_through,
        },
        Scenario {
            name: "run through: a bare change in a repository whose lock records flume/change@14 runs change@14, propose writing a change of four task groups, apply's one agent ticking every task and verify archiving it, the sessions main.propose#1/1, main.apply#1/1 and main.verify#1/1 each started once with one agent in full from the kind, verify's prompt holding the fake merge queue's checks, queue-checks main, and the place submitted once, after verify delivers",
            cites: &["22", "154", "155", "162", "27"],
            run: a_bare_change_runs_change_14_through,
        },
        Scenario {
            name: "run through: a bare change in a repository that locks nothing runs change@15, propose writing a change of four task groups, apply's one agent ticking every task and verify archiving it, the sessions main.propose#1/1, main.apply#1/1 and main.verify#1/1 each started once with one agent in full from the kind, verify's prompt holding the fake merge queue's checks, queue-checks main, and the place submitted once, after verify delivers",
            cites: &["22", "154", "162", "27"],
            run: a_bare_change_runs_change_15_through,
        },
        Scenario {
            name: "fix round: change@6's verify finding work enters apply again, its session main.apply#2/1 prompted with the found words, and propose is not entered again",
            cites: &["22", "131"],
            run: change_6s_verify_finding_goes_back_to_apply,
        },
        Scenario {
            name: "fix round: change@7's verify finding work enters apply again, its session main.apply#2/1 prompted with the found words, and propose is not entered again",
            cites: &["22", "131"],
            run: change_7s_verify_finding_goes_back_to_apply,
        },
        Scenario {
            name: "fix round: change@6's apply finding work enters propose again, its session main.propose#2/1 prompted with the found words",
            cites: &["22", "131"],
            run: change_6s_apply_finding_goes_back_to_propose,
        },
        Scenario {
            name: "fix round: change@10's, change@11's, change@12's, change@13's, change@14's and change@15's apply stopping short with found work starts main.propose#2/1, prompted with the found words, in the one settle its agent's going quiet runs",
            cites: &["22", "46", "176"],
            run: apply_finding_starts_propose_in_one_settle,
        },
        Scenario {
            name: "fix round: change@10's, change@11's, change@12's, change@13's, change@14's and change@15's verify stopping short with found work starts main.apply#2/1, prompted with the found words, in the one settle its agent's going quiet runs",
            cites: &["22", "46", "176"],
            run: verify_finding_starts_apply_in_one_settle,
        },
        Scenario {
            name: "run through: change@10's, change@11's, change@12's, change@13's, change@14's and change@15's propose delivering starts main.apply#1/1 in the one settle its agent's going quiet runs",
            cites: &["46", "176"],
            run: propose_delivering_starts_apply_in_one_settle,
        },
        Scenario {
            name: "fix round: change@6's failed first submission enters apply again, its session prompted with the merge queue's words, and the place is submitted again once verify delivers",
            cites: &["112", "131"],
            run: change_6s_failed_submission_goes_back_to_apply,
        },
        Scenario {
            name: "fix round: change@6's verify finding work after it was sent back three times leaves the region main at the decision waiting, the place waiting on its caller naming the decision and its answer retry, and the caller's retry naming main enters apply again",
            cites: &["22", "131"],
            run: change_6s_finding_past_the_bound_waits,
        },
        Scenario {
            name: "fix round: change@6's failed fourth submission leaves the region main at the decision waiting, apply not entered, and the caller's retry naming main enters apply again",
            cites: &["112", "131"],
            run: change_6s_failed_submission_past_the_bound_waits,
        },
        Scenario {
            name: "fix round: change@6's conflicting submission enters apply again with the merge queue's words, the files contested and the base's revision, its sent-back count rising at each going-back, and its fourth conflict leaves the region main at the decision waiting, sent back three times, and the caller's retry naming main enters apply again",
            cites: &["112", "131", "176"],
            run: change_6s_conflicting_submission_goes_back_to_apply,
        },
        Scenario {
            name: "fix round: change@6's run over again after a conflict waits on no word of the earlier conflict, and is submitted again with no caller's word",
            cites: &["112", "130", "176"],
            run: change_6s_run_over_again_holds_no_earlier_conflict,
        },
        Scenario {
            name: "fix round: change@6's propose stopped leaves the region main at the decision waiting-to-propose, and the caller's retry naming main enters propose again",
            cites: &["22", "131"],
            run: change_6s_propose_stopped_waits_to_propose,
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
            name: "run through: once flume host restarted between a fix's submit and its outcome, the caller's retry naming the submission reads the landing of the entry an intake took its request in as from the base's records, submits nothing anew, and the place's work is over, landed",
            cites: &["124", "99", "113", "111"],
            run: a_landing_read_before_a_submit_anew,
        },
        Scenario {
            name: "run through: a submit anew while the entry an intake took a fix's request in as is under test, refused as the branch holds nothing left to merge or answered with that request again, leaves that entry the place's open submission, and the settle after it reads its landing",
            cites: &["124", "99", "113", "111"],
            run: an_open_entry_stays_the_submission_through_a_submit_anew,
        },
        Scenario {
            name: "run through: while flume host keeps watch, a fix whose submit the merge queue refused, its records holding no entry of the fix's branch, is read at each of the watch's settles, which read its branch and ask its inbox nothing, and the fix waits on its caller with the merge queue's words, submitted once",
            cites: &["112", "225"],
            run: a_refusal_the_records_hold_nothing_for,
        },
        Scenario {
            name: "run through: while flume host keeps watch, a fix whose submit opened a request and whose answer was lost waits on its caller refused, and once an intake takes the request in and its entry lands, the watch's next settle ends the fix's work, landed, submitted once",
            cites: &["113"],
            run: a_landing_read_after_a_lost_answer,
        },
        Scenario {
            name: "run through: while flume host keeps watch, a fix whose submit opened a request and whose answer was lost waits on its caller refused, and once an intake takes the request in, the watch's next settle makes its entry the fix's submission with no verdict and no wait, and the settle after the entry lands ends the fix's work, landed; an entry whose landing the merge queue holds is made the fix's submission, and the fix waits on its caller to retry code with the forge's words, taking no verdict and counting no send-back; each submitted once",
            cites: &["124", "113"],
            run: an_open_entry_read_after_a_lost_answer,
        },
        Scenario {
            name: "fix round: a finding then a failure past the kind's bound sends nothing more back, and status gives the move and the words",
            cites: &["112", "131", "23", "130", "56"],
            run: a_finding_then_a_failure_past_the_bound,
        },
        Scenario {
            name: "fix round: a conflict two settles read at once, of a change, starts code once with the merge queue's words and counts once toward the kind's bound, the change sent back never or once before; one sent back to its bound waits on its caller saying so",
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
        .secret)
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

fn s119_a_locked_change_5_runs_through(_: &()) -> Outcome {
    let world = World::with_every_own_version();
    let hash = world
        .kinds
        .flumes_own()
        .into_iter()
        .find(|own| own.identity.spelled == "flume/change@5")
        .map(|own| own.hash)
        .ok_or("flume holds no change@5")?;
    world
        .kinds
        .set_lock(REPOSITORY, vec![entry("flume", "change", 5, &hash)]);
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

/// Settles the place until its session `session`, a statechart place's
/// `<path>#<entry>/<n>`, is begun and live: a stage boundary of a
/// statechart place takes a few settles.
pub fn settled_to(world: &World, id: &PlaceId, session: &str) -> Outcome {
    for _ in 0..12 {
        if super::statecharts::session(world, id, session) == Some((StageState::Begun, true)) {
            return Ok(());
        }
        world.settle(id);
    }
    Err(format!(
        "the session {session} is not begun, the regions at {:?}",
        super::statecharts::regions(world, id)
    ))
}

/// The sessions a statechart place holds, by name, in the order it
/// started them.
fn sessions(world: &World, id: &PlaceId) -> Result<Vec<String>, String> {
    Ok(world
        .held(id)
        .ok_or("no place")?
        .stages
        .into_iter()
        .map(|stage| stage.name)
        .collect())
}

/// The change place `plan` launched at `change@6` in `world`, which holds
/// every own version, run to its apply's first session begun: propose
/// writes a change of four task groups, none of their tasks ticked.
pub fn change_6_at_apply(world: &World) -> Result<PlaceId, String> {
    chart_change_at_apply(world, "change@6", 6)
}

/// The change place `plan` launched as `kind`, `change` or a version of
/// it, in `world`, run at `version`, a statechart version, to its apply's
/// first session begun: propose writes a change of four task groups, none
/// of their tasks ticked.
pub fn chart_change_at_apply(world: &World, kind: &str, version: u32) -> Result<PlaceId, String> {
    launched(&world.engine.launch(&launch(kind, "plan", Some("plan it"))))?;
    let id = World::id("change", "plan");
    let status = world.status(&id)?;
    let identity = format!("flume/change@{version}");
    ensure_eq!(
        (status.version, status.identity.as_deref()),
        (version, Some(identity.as_str())),
        format!("the kind {kind} runs")
    );
    settled_to(world, &id, "main.propose#1/1")?;
    world.tick_groups("change/plan", "plan", FOUR_GROUPS, 0);
    settled_to(world, &id, "main.apply#1/1")?;
    Ok(id)
}

/// The place `plan` of change@6 or of a version after it, to change@15, run
/// on from apply's session at `entry` to verify's next session begun,
/// apply's agent ticking every task.
pub fn change_6_to_verify(world: &World, id: &PlaceId, entry: u32) -> Outcome {
    ensure_eq!(
        super::statecharts::session(world, id, &format!("main.apply#{entry}/1")),
        Some((StageState::Begun, true)),
        format!("apply's session at entry {entry}")
    );
    let chart = world
        .held(id)
        .and_then(|held| held.chart)
        .ok_or("the place holds no statechart")?;
    let verify = chart
        .stages
        .get("main.verify")
        .map_or(1, |stage| stage.entry + 1);
    world.tick_groups("change/plan", "plan", FOUR_GROUPS, 7);
    settled_to(world, id, &format!("main.verify#{verify}/1"))
}

fn a_bare_change_runs_change_6_through(_: &()) -> Outcome {
    // A repository whose lock records change@6 runs it for a bare change
    // (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them).
    let world = World::with_every_own_version();
    lock_own_change(&world, 6)?;
    runs_through(&world, "change", 6)
}

fn a_bare_change_runs_change_7_through(_: &()) -> Outcome {
    // A repository whose lock records change@7 runs it for a bare change,
    // its verify prompted with the merge queue's checks, formed and never
    // run (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them,
    // an-agent-checks-its-places-changes-with-the-merge-queues-own-command).
    let world = World::with_every_own_version();
    lock_own_change(&world, 7)?;
    runs_through(&world, "change", 7)?;
    verify_prompted_with_the_checks(&world)
}

fn a_bare_change_runs_change_9_through(_: &()) -> Outcome {
    // A repository whose lock records change@9 runs it for a bare change, as
    // released (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them).
    let world = World::with_every_own_version();
    lock_own_change(&world, 9)?;
    runs_through(&world, "change", 9)?;
    verify_prompted_with_the_checks(&world)
}

fn a_bare_change_runs_change_10_through(_: &()) -> Outcome {
    // A repository whose lock records change@10 runs it for a bare change,
    // as released (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them).
    let world = World::with_every_own_version();
    lock_own_change(&world, 10)?;
    runs_through(&world, "change", 10)?;
    verify_prompted_with_the_checks(&world)
}

fn a_bare_change_runs_change_11_through(_: &()) -> Outcome {
    // A repository whose lock records change@11 runs it for a bare change,
    // as released (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them).
    let world = World::with_every_own_version();
    lock_own_change(&world, 11)?;
    runs_through(&world, "change", 11)?;
    verify_prompted_with_the_checks(&world)
}

fn a_bare_change_runs_change_12_through(_: &()) -> Outcome {
    // A repository whose lock records change@12 runs it for a bare change,
    // as released (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them).
    let world = World::with_every_own_version();
    lock_own_change(&world, 12)?;
    runs_through(&world, "change", 12)?;
    verify_prompted_with_the_checks(&world)
}

fn a_bare_change_runs_change_13_through(_: &()) -> Outcome {
    // A repository whose lock records change@13 runs it for a bare change,
    // as released (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them).
    let world = World::with_every_own_version();
    lock_own_change(&world, 13)?;
    runs_through(&world, "change", 13)?;
    verify_prompted_with_the_checks(&world)
}

fn a_bare_change_runs_change_14_through(_: &()) -> Outcome {
    // A repository whose lock records change@14 runs it for a bare change,
    // as released (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them).
    let world = World::with_every_own_version();
    lock_own_change(&world, 14)?;
    runs_through(&world, "change", 14)?;
    verify_prompted_with_the_checks(&world)
}

fn a_bare_change_runs_change_15_through(_: &()) -> Outcome {
    // A repository that locks nothing runs change@15, flume's newest, for a
    // bare change, its verify prompted with the merge queue's checks,
    // formed and never run
    // (an-agent-checks-its-places-changes-with-the-merge-queues-own-command).
    let world = World::with_every_own_version();
    runs_through(&world, "change", 15)?;
    verify_prompted_with_the_checks(&world)
}

/// Sets the repository's lock to flume's own change at `version`, at the
/// hash flume holds it at.
fn lock_own_change(world: &World, version: u32) -> Outcome {
    let identity = format!("flume/change@{version}");
    let hash = world
        .kinds
        .flumes_own()
        .into_iter()
        .find(|own| own.identity.spelled == identity)
        .map(|own| own.hash)
        .ok_or_else(|| format!("flume holds no change@{version}"))?;
    world
        .kinds
        .set_lock(REPOSITORY, vec![entry("flume", "change", version, &hash)]);
    Ok(())
}

/// That the place `plan`'s verify was prompted with the fake merge queue's
/// checks for `main`, and the merge queue logged no call for them.
fn verify_prompted_with_the_checks(world: &World) -> Outcome {
    let id = World::id("change", "plan");
    let verify = chart_prompt(world, &id, "main.verify#1/1")?;
    ensure!(
        verify.contains("Run queue-checks main once"),
        "verify's prompt holds not the merge queue's checks: {verify}"
    );
    let calls = world.queue.log.calls();
    ensure!(
        calls.iter().all(|call| !call.contains("checks")),
        "the merge queue logged a call for the checks: {calls:?}"
    );
    Ok(())
}

/// The change place `plan` launched as `kind` and run at `version`, a
/// statechart version, through propose, apply's one agent and verify, each
/// session started once with one agent in `full` from the kind, and
/// submitted once, after verify delivers.
fn runs_through(world: &World, kind: &str, version: u32) -> Outcome {
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = chart_change_at_apply(world, kind, version)?;
    let full = Some(Given {
        layer: Layer::Kind,
        value: "full".into(),
        file: None,
    });
    ensure_eq!(mode_from(world, &id)?, full, "apply's mode");
    change_6_to_verify(world, &id, 1)?;
    ensure_eq!(mode_from(world, &id)?, full, "verify's mode");
    ensure_eq!(
        world.queue.log.count("submit"),
        0,
        "submissions before verify delivers"
    );
    archive(world, "plan");
    super::statecharts::settles(world, &id, 3);
    ensure_eq!(
        sessions(world, &id)?,
        vec![
            "main.propose#1/1".to_string(),
            "main.apply#1/1".to_string(),
            "main.verify#1/1".to_string()
        ],
        "the sessions, each started once"
    );
    ensure_eq!(
        super::statecharts::at(world, &id, "main"),
        Some("landing".to_string()),
        "the region main"
    );
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    super::statecharts::settles(world, &id, 2);
    ensure_eq!(
        world.queue.log.count("submit"),
        1,
        "submissions after two more settles"
    );
    ensure_eq!(
        world.terminal.log.count("open"),
        3,
        "agents opened: propose's, apply's one and verify's"
    );
    Ok(())
}

/// The prompt the statechart session `session` of the change place `plan`
/// was opened with.
fn chart_prompt(world: &World, id: &PlaceId, session: &str) -> Result<String, String> {
    world
        .prompt(id, &World::identity("change", "plan", session, 1))
        .ok_or(format!("the session {session} was given no prompt"))
}

/// The session `session` of the change place `plan` stops short having
/// found work, with `words`.
fn finds(world: &World, session: &str, words: &str) -> Outcome {
    super::statecharts::stops_short(
        world,
        ("change", "plan"),
        session,
        words,
        StopKind::FoundWork,
    )
}

/// The change@6 place's region `main` stands at the decision `decision`,
/// the place waiting on its caller naming it and its answer `retry`; the
/// caller's `retry` naming `main` then begins `session`.
fn waits_and_retries(world: &World, id: &PlaceId, decision: &str, session: &str) -> Outcome {
    ensure_eq!(
        super::statecharts::at(world, id, "main"),
        Some(decision.to_string()),
        "the region main"
    );
    let waiting = world
        .status(id)?
        .waiting_on
        .ok_or("the place waits on nobody")?;
    ensure_eq!(
        (waiting.act, waiting.stage.as_deref(), waiting.why),
        (Act::Decide, Some("main"), Waits::Decision),
        "the move the place waits on"
    );
    ensure!(
        waiting
            .words
            .as_deref()
            .is_some_and(|words| words.contains("past the bound") && words.contains("retry")),
        "the wait names not the decision and its answer: {:?}",
        waiting.words
    );
    let answer = world.engine.answer_decision(id, "main", "retry", "ops");
    ensure!(
        answer.refusal().is_none(),
        "the retry was refused: {answer:?}"
    );
    settled_to(world, id, session)
}

fn change_6s_verify_finding_goes_back_to_apply(_: &()) -> Outcome {
    let world = World::with_every_own_version();
    let id = change_6_at_apply(&world)?;
    change_6_to_verify(&world, &id, 1)?;
    let findings = "Task 2.1 is ticked and its test fails.";
    finds(&world, "main.verify#1/1", findings)?;
    settled_to(&world, &id, "main.apply#2/1")?;
    let prompt = chart_prompt(&world, &id, "main.apply#2/1")?;
    ensure!(
        prompt.contains(findings),
        "apply's second entry's prompt holds not the found words: {prompt}"
    );
    ensure!(
        !sessions(&world, &id)?.contains(&"main.propose#2/1".to_string()),
        "propose was entered again"
    );
    Ok(())
}

fn change_7s_verify_finding_goes_back_to_apply(_: &()) -> Outcome {
    let world = World::with_every_own_version();
    let id = chart_change_at_apply(&world, "change@7", 7)?;
    change_6_to_verify(&world, &id, 1)?;
    let findings = "queue-checks main failed: task 2.1's test fails.";
    finds(&world, "main.verify#1/1", findings)?;
    settled_to(&world, &id, "main.apply#2/1")?;
    let prompt = chart_prompt(&world, &id, "main.apply#2/1")?;
    ensure!(
        prompt.contains(findings),
        "apply's second entry's prompt holds not the found words: {prompt}"
    );
    ensure!(
        !sessions(&world, &id)?.contains(&"main.propose#2/1".to_string()),
        "propose was entered again"
    );
    Ok(())
}

fn change_6s_apply_finding_goes_back_to_propose(_: &()) -> Outcome {
    let world = World::with_every_own_version();
    let id = change_6_at_apply(&world)?;
    let findings = "Task 1.2 asks for a seam the design rules out.";
    finds(&world, "main.apply#1/1", findings)?;
    settled_to(&world, &id, "main.propose#2/1")?;
    let prompt = chart_prompt(&world, &id, "main.propose#2/1")?;
    ensure!(
        prompt.contains(findings),
        "propose's second entry's prompt holds not the found words: {prompt}"
    );
    Ok(())
}

/// The kinds flume holds as change@10 to change@15, by the name a launch
/// gives and the version it runs.
const CHANGE_10_TO_15: [(&str, u32); 6] = [
    ("change@10", 10),
    ("change@11", 11),
    ("change@12", 12),
    ("change@13", 13),
    ("change@14", 14),
    ("change@15", 15),
];

/// Settles the place once, as its agent's going quiet does, and nothing
/// more; then the session `session` has a live start, and, where `words`
/// are given, its prompt holds them
/// (a-place-moves-on-as-soon-as-a-settle-reads-that-it-may).
fn one_settle_starts(world: &World, id: &PlaceId, session: &str, words: Option<&str>) -> Outcome {
    super::open_sessions::taken(&world.engine().settle_on_quiet(id))?;
    let started = super::statecharts::session(world, id, session);
    ensure!(
        started.is_some_and(|(_, live)| live),
        "the one settle did not start {session}: it reads {started:?}, the regions at {:?}",
        super::statecharts::regions(world, id)
    );
    if let Some(words) = words {
        let prompt = chart_prompt(world, id, session)?;
        ensure!(
            prompt.contains(words),
            "{session}'s prompt holds not the words: {prompt}"
        );
    }
    Ok(())
}

fn apply_finding_starts_propose_in_one_settle(_: &()) -> Outcome {
    for (kind, version) in CHANGE_10_TO_15 {
        let world = World::with_every_own_version();
        let id = chart_change_at_apply(&world, kind, version)?;
        let findings = "Task 1.2 asks for a seam the design rules out.";
        finds(&world, "main.apply#1/1", findings)?;
        one_settle_starts(&world, &id, "main.propose#2/1", Some(findings))
            .map_err(|failure| format!("{kind}: {failure}"))?;
    }
    Ok(())
}

fn verify_finding_starts_apply_in_one_settle(_: &()) -> Outcome {
    for (kind, version) in CHANGE_10_TO_15 {
        let world = World::with_every_own_version();
        let id = chart_change_at_apply(&world, kind, version)?;
        change_6_to_verify(&world, &id, 1)?;
        let findings = "Task 2.1 is ticked and its test fails.";
        finds(&world, "main.verify#1/1", findings)?;
        one_settle_starts(&world, &id, "main.apply#2/1", Some(findings))
            .map_err(|failure| format!("{kind}: {failure}"))?;
    }
    Ok(())
}

fn propose_delivering_starts_apply_in_one_settle(_: &()) -> Outcome {
    for (kind, version) in CHANGE_10_TO_15 {
        let world = World::with_every_own_version();
        launched(&world.engine.launch(&launch(kind, "plan", Some("plan it"))))?;
        let id = World::id("change", "plan");
        ensure_eq!(
            world.status(&id)?.version,
            version,
            format!("the kind {kind} runs")
        );
        settled_to(&world, &id, "main.propose#1/1")?;
        world.tick_groups("change/plan", "plan", FOUR_GROUPS, 0);
        one_settle_starts(&world, &id, "main.apply#1/1", None)
            .map_err(|failure| format!("{kind}: {failure}"))?;
    }
    Ok(())
}

fn change_6s_failed_submission_goes_back_to_apply(_: &()) -> Outcome {
    let world = World::with_every_own_version();
    let words = "check test-x failed";
    world
        .queue
        .plan_submits(vec![Plan::Fail(words.into()), Plan::Hold]);
    let id = change_6_at_apply(&world)?;
    change_6_to_verify(&world, &id, 1)?;
    archive(&world, "plan");
    settled_to(&world, &id, "main.apply#2/1")?;
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    let prompt = chart_prompt(&world, &id, "main.apply#2/1")?;
    ensure!(
        prompt.contains(words),
        "apply's second entry's prompt holds not the merge queue's words: {prompt}"
    );
    change_6_to_verify(&world, &id, 2)?;
    ensure_eq!(
        world.queue.log.count("submit"),
        1,
        "submissions before verify delivers again"
    );
    archive(&world, "plan");
    super::statecharts::settles(&world, &id, 3);
    ensure_eq!(world.queue.log.count("submit"), 2, "submissions");
    Ok(())
}

fn change_6s_finding_past_the_bound_waits(_: &()) -> Outcome {
    let world = World::with_every_own_version();
    let id = change_6_at_apply(&world)?;
    change_6_to_verify(&world, &id, 1)?;
    for entry in 1..=3 {
        finds(
            &world,
            &format!("main.verify#{entry}/1"),
            &format!("Finding {entry}."),
        )?;
        settled_to(&world, &id, &format!("main.apply#{}/1", entry + 1))?;
        change_6_to_verify(&world, &id, entry + 1)?;
    }
    finds(&world, "main.verify#4/1", "Finding 4.")?;
    super::statecharts::settles(&world, &id, 3);
    ensure!(
        !sessions(&world, &id)?.contains(&"main.apply#5/1".to_string()),
        "apply was entered past the bound"
    );
    waits_and_retries(&world, &id, "waiting", "main.apply#5/1")
}

fn change_6s_failed_submission_past_the_bound_waits(_: &()) -> Outcome {
    let world = World::with_every_own_version();
    world.queue.plan_submits(
        (1..=4)
            .map(|n| Plan::Fail(format!("check test-{n} failed")))
            .chain([Plan::Hold])
            .collect(),
    );
    let id = change_6_at_apply(&world)?;
    for entry in 1..=3 {
        change_6_to_verify(&world, &id, entry)?;
        archive(&world, "plan");
        settled_to(&world, &id, &format!("main.apply#{}/1", entry + 1))?;
    }
    change_6_to_verify(&world, &id, 4)?;
    archive(&world, "plan");
    super::statecharts::settles(&world, &id, 4);
    ensure_eq!(world.queue.log.count("submit"), 4, "submissions");
    ensure!(
        !sessions(&world, &id)?.contains(&"main.apply#5/1".to_string()),
        "apply was entered past the bound"
    );
    waits_and_retries(&world, &id, "waiting", "main.apply#5/1")
}

/// The file each conflict of the change place `plan` contests.
const CONTESTED: &str = "specs/setup.md";

/// The submission of the change place `plan` as status gives it: its
/// submits and its goings-back.
fn submission_counts(world: &World, id: &PlaceId) -> Result<(u32, u32), String> {
    let submission = world
        .status(id)?
        .submission
        .ok_or("status gives no submission")?;
    Ok((submission.submits, submission.send_backs))
}

fn change_6s_conflicting_submission_goes_back_to_apply(_: &()) -> Outcome {
    let world = World::with_every_own_version();
    world.queue.plan_submits(
        (1..=4)
            .map(|n| Plan::Conflict(vec![CONTESTED.into()], format!("#{n} conflicts on main")))
            .chain([Plan::Hold])
            .collect(),
    );
    let id = change_6_at_apply(&world)?;
    for entry in 1..=3 {
        change_6_to_verify(&world, &id, entry)?;
        archive(&world, "plan");
        let base = world.git.branch_head(REPOSITORY, "main").ok_or("no base")?;
        let session = format!("main.apply#{}/1", entry + 1);
        settled_to(&world, &id, &session)?;
        let prompt = chart_prompt(&world, &id, &session)?;
        for said in [
            format!("#{entry} conflicts on main"),
            format!("The files contested: {CONTESTED}."),
            format!("The base's revision the merge queue tested against: {base}."),
        ] {
            ensure!(
                prompt.contains(&said),
                "{session}'s prompt holds not \"{said}\": {prompt}"
            );
        }
        ensure_eq!(
            submission_counts(&world, &id)?,
            (entry, entry),
            format!("the submits and the goings-back once {session} began")
        );
        ensure!(
            world.status(&id)?.waiting_on.is_none(),
            "the place waits on its caller once {session} began"
        );
    }
    change_6_to_verify(&world, &id, 4)?;
    archive(&world, "plan");
    super::statecharts::settles(&world, &id, 4);
    ensure!(
        !sessions(&world, &id)?.contains(&"main.apply#5/1".to_string()),
        "apply was entered past the bound"
    );
    ensure_eq!(
        submission_counts(&world, &id)?,
        (4, 3),
        "the submits and the goings-back past the bound"
    );
    waits_and_retries(&world, &id, "waiting", "main.apply#5/1")
}

fn change_6s_run_over_again_holds_no_earlier_conflict(_: &()) -> Outcome {
    let world = World::with_every_own_version();
    let words = "#1 conflicts on main";
    world.queue.plan_submits(vec![
        Plan::Conflict(vec![CONTESTED.into()], words.into()),
        Plan::Hold,
    ]);
    let id = change_6_at_apply(&world)?;
    change_6_to_verify(&world, &id, 1)?;
    archive(&world, "plan");
    settled_to(&world, &id, "main.apply#2/1")?;
    change_6_to_verify(&world, &id, 2)?;
    archive(&world, "plan");
    super::statecharts::settles(&world, &id, 3);
    ensure_eq!(
        super::statecharts::at(&world, &id, "main"),
        Some("landing".to_string()),
        "the region main"
    );
    ensure_eq!(world.queue.log.count("submit"), 2, "submissions");
    let status = world.status(&id)?;
    let waiting = status.submission.and_then(|submission| submission.waiting);
    ensure!(
        waiting.is_none(),
        "the place's submission waits on the earlier conflict: {waiting:?}"
    );
    ensure!(
        status
            .waiting_on
            .and_then(|waiting| waiting.words)
            .is_none_or(|said| !said.contains(words)),
        "the place waits on its caller with the earlier conflict's words"
    );
    Ok(())
}

fn change_6s_propose_stopped_waits_to_propose(_: &()) -> Outcome {
    let world = World::with_every_own_version();
    launched(
        &world
            .engine
            .launch(&launch("change", "plan", Some("plan it"))),
    )?;
    let id = World::id("change", "plan");
    settled_to(&world, &id, "main.propose#1/1")?;
    for entry in 1..=3 {
        finds(
            &world,
            &format!("main.propose#{entry}/1"),
            &format!("Finding {entry}."),
        )?;
        settled_to(&world, &id, &format!("main.propose#{}/1", entry + 1))?;
    }
    finds(&world, "main.propose#4/1", "Finding 4.")?;
    super::statecharts::settles(&world, &id, 3);
    ensure!(
        !sessions(&world, &id)?.contains(&"main.propose#5/1".to_string()),
        "propose was entered past the bound"
    );
    waits_and_retries(&world, &id, "waiting-to-propose", "main.propose#5/1")
}

/// A bare change run through in `world` as change@`version`, its code
/// stage one start of one agent for a change of four task groups, each
/// stage's agent given `mode` as status gives where it came from, and the
/// place submitted once verify archives the change
/// (one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify).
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
    let location = world.held(&id).ok_or("no place")?.place.location;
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

    // The failure sends code back, and is confirmed once that is held.
    deliver_fix(&world, &id);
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

    // The next settle asks no inbox, flume holding the outcome.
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
    world.store.refuse_writes_of(&id, true);
    world.queue.log.clear();
    world.settle(&id);
    world.store.refuse_writes_of(&id, false);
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
    // and is confirmed (flume-confirms-an-outcome-only-once-it-acted-on-it).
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
        let location = world.held(&id).ok_or("no place")?.place.location;
        world.commit("main", &["src/lib.rs"]);
        world.queue.plan_submits(vec![plan]);
        deliver_fix(&world, &id);
        world.queue.log.clear();
        let seen = owed_once_begun_again(&world, &id, &location);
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
        store: Arc<Kept>,
        queue: Arc<flume_fakes::FakeMergeQueue>,
        id: PlaceId,
        location: String,
        seen: Arc<Mutex<Vec<SubmissionOutcome>>>,
    ) {
        let hook = store.clone();
        hook.before_next_write(move || {
            let begun_again = store
                .versioned(&id)
                .is_some_and(|read| read.state.stages[0].starts >= 2);
            if begun_again {
                seen.lock().unwrap().extend(queue.pending(&location));
            }
            arm(store, queue, id, location, seen);
        });
    }
    let seen = Arc::new(Mutex::new(Vec::new()));
    arm(
        world.store.clone(),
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
    fn arm(store: Arc<Kept>, id: PlaceId, seen: Arc<Mutex<Vec<SubmissionHeld>>>) {
        let hook = store.clone();
        hook.before_next_write(move || {
            if let Some(read) = store.versioned(&id) {
                seen.lock().unwrap().push(read.state.submission);
            }
            arm(store, id, seen);
        });
    }
    let seen = Arc::new(Mutex::new(Vec::new()));
    arm(world.store.clone(), id.clone(), seen.clone());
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
        world.queue.pending(&held.place.location).is_empty(),
        "an outcome left for the place's inbox"
    );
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
    let location = world.held(&id).ok_or("no place")?.place.location;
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
    ensure!(world.held(&id).is_none(), "the landed place is kept");
    ensure_eq!(world.queue.log.count("submit"), 3, "submissions");
    Ok(())
}

/// The forge's words that the merge queue gave on deneb, 2026-12-10, for
/// a submit of a branch whose work had landed: it refused to open a pull
/// request that holds nothing left to merge.
const NOTHING_LEFT: &str = "POST /repos/boomdrivedev/boomdrive-cloud/pulls: 422 Validation Failed";

/// flume host restarts while a fix's submission is in flight, a request
/// the merge queue holds. An intake takes it in, and its entry lands,
/// delivered to the request and not the place's inbox. Then the caller's
/// retry naming the submission reaches the host again, as deneb's runner
/// carried crew's land once more after flume 0.51.1 restarted the host on
/// 2026-12-10. The host keeps watch, so the retry settles nothing first.
/// The retry reads the landing from the base's records and submits
/// nothing anew
/// (an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it).
fn a_landing_read_before_a_submit_anew(_: &()) -> Outcome {
    let world = World::new();
    world.keep_watch();
    let id = fix_begun(&world, "one")?;
    world.queue.plan_submits(vec![
        request(Plan::Land, false),
        Plan::Refuse(NOTHING_LEFT.into()),
    ]);
    world.queue.moves_on_its_own();
    deliver_fix(&world, &id);
    world.settle(&id);
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    let held = world.held(&id).ok_or("the place is gone")?;
    ensure_eq!(held.submission.request.as_deref(), Some("1"), "the request");

    world.restart();
    world
        .queue
        .take_in(REPOSITORY, "fix/one")
        .ok_or("no request to take in")?;
    world.queue.run_round(REPOSITORY, "main");
    ensure!(
        world.queue.pending(&held.place.location).is_empty(),
        "an outcome left for the place's inbox"
    );
    let answer = world.engine().retry(&id, Retry::Submission, None, false);
    ensure!(
        answer.refusal().is_none(),
        "the retry was refused: {answer:?}"
    );
    ensure_eq!(
        world.queue.log.count("submit"),
        1,
        "submissions once the retry ran"
    );
    let state = world.held(&id).map(|held| (held.phase, held.submission));
    let ended = world.ended(&held);
    ensure_eq!(
        ended.as_deref(),
        Some("landed"),
        format!("the place's end, its state left {state:?}")
    );
    Ok(())
}

/// flume host restarts while a fix's submission is in flight, a request
/// the merge queue holds, and an intake takes it in. While its entry is
/// under test, the caller's retry naming the submission submits the place
/// anew, and the merge queue refuses it, the branch holding nothing left
/// to merge, or answers it with the same request. The entry stays the
/// place's open submission, its outcome undecided, and the settle after
/// its landing reads it, the place's work over
/// (an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it).
fn an_open_entry_stays_the_submission_through_a_submit_anew(_: &()) -> Outcome {
    for (second, answer) in [
        (Plan::Refuse(NOTHING_LEFT.into()), "a refusal"),
        (request(Plan::Land, false), "the same request"),
    ] {
        let world = World::new();
        world.keep_watch();
        let id = fix_begun(&world, "one")?;
        world
            .queue
            .plan_submits(vec![request(Plan::Land, false), second]);
        world.queue.moves_on_its_own();
        deliver_fix(&world, &id);
        world.settle(&id);
        let held = world.held(&id).ok_or("the place is gone")?;

        world.restart();
        let entry = world
            .queue
            .take_in(REPOSITORY, "fix/one")
            .ok_or("no request to take in")?;
        let retried = world.engine().retry(&id, Retry::Submission, None, false);
        ensure!(
            retried.refusal().is_none(),
            "{answer}: the retry was refused: {retried:?}"
        );
        ensure_eq!(
            world.queue.log.count("submit"),
            2,
            format!("{answer}: submissions")
        );
        let ours = world.held(&id).ok_or("the place is gone")?.submission;
        ensure_eq!(
            (ours.id.as_deref(), &ours.verdict, &ours.waiting),
            (Some(entry.id.as_str()), &None, &None),
            format!("{answer}: the place's submission, its verdict and its wait")
        );

        world.queue.run_round(REPOSITORY, "main");
        world.settle(&id);
        let state = world.held(&id).map(|held| (held.phase, held.submission));
        let ended = world.ended(&held);
        ensure_eq!(
            ended.as_deref(),
            Some("landed"),
            format!("{answer}: the place's end, its state left {state:?}")
        );
        ensure_eq!(
            world.queue.log.count("submit"),
            2,
            format!("{answer}: submissions once it landed")
        );
    }
    Ok(())
}

/// The merge queue's words for a submit it refused, as it refuses one
/// while its queue is closed.
const CLOSED: &str = "the queue is closed";

/// A fix whose submit the merge queue answered as `plan` plans it,
/// delivered and settled once, under a watch that settles nothing: the
/// submit refused, and the fix waiting on its caller with the merge
/// queue's words.
fn fix_refused(world: &World, plan: Plan) -> Result<PlaceId, String> {
    world.keep_watch();
    let id = fix_begun(world, "one")?;
    world.queue.plan_submits(vec![plan]);
    deliver_fix(world, &id);
    world.settle(&id);
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    let ours = world.held(&id).ok_or("the place is gone")?.submission;
    ensure!(
        matches!(ours.verdict, Some(Verdict::Refused { .. })) && ours.waiting.is_some(),
        "the submit is not refused: {ours:?}"
    );
    Ok(id)
}

/// A watch's settle, as flume host keeps watch.
fn watch_settles(world: &World) {
    world.engine().settle_every(60);
}

/// The merge queue refuses a fix's submit, and its records hold no entry
/// of the fix's branch. Each of the watch's settles reads the fix, its
/// branch from what was heard of the records and never its inbox, and the refusal
/// stays its verdict
/// (an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it).
fn a_refusal_the_records_hold_nothing_for(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_refused(&world, Plan::Refuse(CLOSED.into()))?;
    for settle in ["first", "second"] {
        world.queue.log.clear();
        watch_settles(&world);
        ensure!(
            world
                .queue
                .log
                .of("heard")
                .iter()
                .any(|read| read == "heard fix/one"),
            "the watch's {settle} settle read nothing of the fix: {:?}",
            world.queue.log.calls()
        );
        ensure_eq!(
            world.queue.log.count("inbox"),
            0,
            format!("inboxes the watch's {settle} settle asked")
        );
    }
    let held = world.held(&id).ok_or("the place is gone")?;
    ensure_eq!(held.phase, Phase::Live, "the fix's phase");
    let waiting = held.waiting.ok_or("the fix waits on nobody")?;
    ensure_eq!(
        (waiting.on.act, waiting.on.why),
        (Act::Retry, Waits::Submission),
        "the move waited on and why"
    );
    ensure!(
        waiting
            .on
            .words
            .as_deref()
            .is_some_and(|words| words.contains(CLOSED)),
        "the wait's words are not the merge queue's: {:?}",
        waiting.on.words
    );
    ensure_eq!(world.queue.log.count("submit"), 0, "submissions anew");
    ensure_eq!(world.queue.given().len(), 1, "submits the queue was given");
    Ok(())
}

/// A fix's submit opens a request, and its answer is lost, so flume reads
/// the submit refused, as on a client's machine, where flume held a chore
/// refused while its entry landed. An intake takes the request in, and
/// its entry lands. The watch's next settle reads the landing from the
/// base's records, and the fix's work is over, landed
/// (an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it).
fn a_landing_read_after_a_lost_answer(_: &()) -> Outcome {
    let world = World::new();
    let lost = Plan::AnswerLost(Box::new(request(Plan::Land, false)));
    let id = fix_refused(&world, lost)?;
    let held = world.held(&id).ok_or("the place is gone")?;
    world
        .queue
        .take_in(REPOSITORY, "fix/one")
        .ok_or("no request to take in")?;
    world.queue.run_round(REPOSITORY, "main");
    watch_settles(&world);
    let state = world.held(&id).map(|held| (held.phase, held.submission));
    let ended = world.ended(&held);
    ensure_eq!(
        ended.as_deref(),
        Some("landed"),
        format!("the fix's end, its state left {state:?}")
    );
    ensure_eq!(world.queue.given().len(), 1, "submits the queue was given");
    Ok(())
}

/// A fix's submit opens a request, and its answer is lost, so flume reads
/// the submit refused. An intake takes the request in, and its entry is
/// under test, or the merge queue holds its landing with the forge's
/// words. The watch's next settle makes that entry the fix's submission
/// and ends its wait on its caller. The entry under test is then read as
/// any open submission, to its landing; the held one has the fix wait on
/// its caller with the forge's words
/// (an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it,
/// a-landing-the-forge-refused-is-held-and-neither-fails-nor-lands).
fn an_open_entry_read_after_a_lost_answer(_: &()) -> Outcome {
    // The entry under test.
    let world = World::new();
    world.queue.moves_on_its_own();
    let lost = Plan::AnswerLost(Box::new(request(Plan::Land, false)));
    let id = fix_refused(&world, lost)?;
    let held = world.held(&id).ok_or("the place is gone")?;
    let entry = world
        .queue
        .take_in(REPOSITORY, "fix/one")
        .ok_or("no request to take in")?;
    watch_settles(&world);
    let ours = world.held(&id).ok_or("the place is gone")?.submission;
    ensure_eq!(
        (
            ours.id.as_deref(),
            &ours.request,
            &ours.verdict,
            &ours.waiting
        ),
        (Some(entry.id.as_str()), &entry.request, &None, &None),
        "the fix's submission, its request, its verdict and its wait"
    );
    ensure_eq!(ours.submits, 1, "the submits counted");
    world.queue.run_round(REPOSITORY, "main");
    watch_settles(&world);
    let state = world.held(&id).map(|held| (held.phase, held.submission));
    let ended = world.ended(&held);
    ensure_eq!(
        ended.as_deref(),
        Some("landed"),
        format!("the fix's end, its state left {state:?}")
    );
    ensure_eq!(world.queue.given().len(), 1, "submits the queue was given");

    // The entry whose landing the merge queue holds.
    let world = World::new();
    world.queue.moves_on_its_own();
    let held = Plan::Held {
        words: FORGE.into(),
        recorded: true,
    };
    let lost = Plan::AnswerLost(Box::new(request(held, false)));
    let id = fix_refused(&world, lost)?;
    let entry = world
        .queue
        .take_in(REPOSITORY, "fix/one")
        .ok_or("no request to take in")?;
    world.queue.run_round(REPOSITORY, "main");
    watch_settles(&world);
    watch_settles(&world);
    let held = world.held(&id).ok_or("the place is gone")?;
    ensure_eq!(held.phase, Phase::Live, "the fix's phase");
    let ours = &held.submission;
    ensure_eq!(
        (ours.id.as_deref(), &ours.verdict, ours.send_backs),
        (Some(entry.id.as_str()), &None, 0),
        "the fix's submission, its verdict and its send-backs"
    );
    let waiting = held.waiting.clone().ok_or("the fix waits on nobody")?;
    ensure_eq!(
        (waiting.on.act, waiting.on.stage.as_deref(), waiting.on.why),
        (Act::Retry, Some("code"), Waits::ForgeRefused),
        "the move waited on, its stage and why"
    );
    ensure!(
        waiting
            .on
            .words
            .as_deref()
            .is_some_and(|words| words.contains(FORGE)),
        "the wait's words are not the forge's: {:?}",
        waiting.on.words
    );
    ensure_eq!(held.stages[0].starts, 1, "code's starts");
    ensure_eq!(world.queue.given().len(), 1, "submits the queue was given");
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
    // Past the bound nothing goes back, and code keeps the newest words.
    ensure_eq!(
        world.sent_backs(),
        vec![(Some("code".into()), "later_stage".into(), 1)],
        "the work sent back, as the events say it"
    );
    world.store.restart();
    let held = world.held(&id).ok_or("the place holds no state")?;
    ensure_eq!(
        held.stages[0].sent_back.as_deref(),
        Some("check test-y failed"),
        "the words that code keeps, read from the events"
    );
    Ok(())
}

/// The words the merge queue gives the released change's conflict.
const CONFLICT: &str = "conflict on main: workers/control-plane/moon.yml";

/// A change@2 sent back `findings` times by verify's finding work, its
/// last verify delivered and the change submitted; the request that opened is taken in and found in conflict with its base, unsettled.
fn submitted_in_conflict(world: &World, findings: u32) -> Result<PlaceId, String> {
    launched(
        &world
            .engine
            .launch(&launch("change@2", "plan", Some("plan it"))),
    )?;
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
    world.queue.plan_submits(vec![request(
        Plan::Conflict(
            vec!["workers/control-plane/moon.yml".into()],
            CONFLICT.into(),
        ),
        false,
    )]);
    world.queue.moves_on_its_own();
    world.settle(&id);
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
    let (other, store, at) = (world.engine(), world.store.clone(), id.clone());
    let met = Arc::new(Mutex::new(None));
    let seen = met.clone();
    world.store.before_next_write(move || {
        let version = || store.versioned(&at).map(|read| read.version);
        let before = version();
        let _ = other.settle(Some(&at));
        *seen.lock().unwrap() = Some((before, version()));
    });
    world.settle(id);
    let met = met
        .lock()
        .unwrap()
        .ok_or("the first settle wrote nothing")?;
    ensure!(
        met.0 != met.1,
        "the second settle wrote nothing beside the first's write: {met:?}"
    );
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
    world.host.set_stream("personal", Some(Stream::default()));
    world.host.set_kind_sessions(
        &stream,
        "change",
        Some(KindSessions {
            stages: BTreeMap::from([(
                "code".to_string(),
                StageSession {
                    session: Some("personal".into()),
                },
            )]),
            ..KindSessions::default()
        }),
    );
    write_change(&world, "plan");
    let met = Arc::new(AtomicBool::new(false));
    let (other, at, ran) = (world.engine(), id.clone(), met.clone());
    world.store.after_read_of(
        |held| held.current == Some(0) && held.stages[0].state == StageState::Delivered,
        move || {
            other.settle(Some(&at));
            ran.store(true, Ordering::SeqCst);
        },
    );
    world.settle(&id);
    ensure!(
        met.load(Ordering::SeqCst),
        "the second settle did not run after construct was read delivered"
    );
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
        words.contains(&format!(
            "streams.{stream}.kinds.change.stages.code.session"
        )),
        "the refusal names not code's table and its session: {words}"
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
        let id = submitted_in_conflict(&world, findings)?;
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
    let id = submitted_in_conflict(&world, 2)?;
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
    ensure!(world.held(&id).is_none(), "the place's held state stands");
    ensure!(!world.place.exists(&id.0), "the place's worktree stands");
    ensure!(
        world.queue.log.count("submit") == 1,
        "submissions: {:?}",
        world.queue.log.of("submit")
    );
    ensure_eq!(
        (
            world.noticed("ops", "code delivered"),
            world.noticed("ops", "submission landed"),
            world.terminal.notices("ops").len()
        ),
        (1, 1, 1),
        "the ends a notice told ops of, and the notices"
    );
    ensure!(
        world
            .store
            .every_versioned()
            .iter()
            .all(|read| read.state.place.id != id),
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
/// answer, taken.
const FIX_FINDINGS: &str = "The landing is read from another host's queue, outside this place.";
const FIX_ANSWER: &str = "Read it from this host's queue alone; the other host's is not ours.";

fn retried_with_the_answer(world: &World, id: &PlaceId) -> Outcome {
    let retried = world.engine.retry(
        id,
        Retry::Stage("code".into()),
        Some(FIX_ANSWER.into()),
        false,
    );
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
            stage.start.as_ref().map(|start| (start.n, !start.exited())),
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
