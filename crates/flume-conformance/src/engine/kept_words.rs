//! The words a stage was told, kept with the stage until an agent has read
//! them: what a send-back gave it, which stands until another replaces it,
//! and the question and the words of a retry whose start never began; and
//! the words a retry is refused with, which could reach no agent
//! (a-retry-runs-the-stage-it-names-afresh-with-its-words,
//! a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound).

use super::account_pools::{begun_fix, fill_first_at_homes, home, stops_at_limit, UNREACHED};
use super::base_places::spring_mended;
use super::carried_conversations::{carries_to, lost_with_host, retry_talk, talk, LOST_WORDS};
use super::settling::{change_at_verify, deliver_fix, fix_begun};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{way_to_stop_short, Answer, Retry, KEEP_OPEN, WORDS_GIVEN};
use flume_fakes::{FakeAgent, Plan};
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "fix round: a conflict's words outlive a start that never began",
            cites: &["117", "42"],
            run: a_conflicts_words_outlive_a_start,
        },
        Scenario {
            name: "fix round: a finding's words outlive a start that never began",
            cites: &["117", "42"],
            run: a_findings_words_outlive_a_start,
        },
        Scenario {
            name: "fix round: flume's own fresh start keeps the words of a send-back",
            cites: &["117", "42", "146"],
            run: flumes_own_start_keeps_the_words,
        },
        Scenario {
            name: "fix round: a retry past the bound gets the last failure's words",
            cites: &["117", "42"],
            run: past_the_bound,
        },
        Scenario {
            name: "retry: words that no agent read are kept until other words replace them",
            cites: &["42"],
            run: unread_words_are_kept,
        },
        Scenario {
            name: "retry: a retried start that stops short with no receipt read yet is heard the first time",
            cites: &["42"],
            run: a_stop_short_before_the_receipt,
        },
        Scenario {
            name: "fix round: the words of a send-back stand before the retry's",
            cites: &["117", "42"],
            run: the_send_back_before_the_retry,
        },
        Scenario {
            name: "fix round: a fresh agent after a stop-short gets the send-back, the question and the answer",
            cites: &["117", "42"],
            run: a_fresh_agent_takes_the_answer,
        },
        Scenario {
            name: "fix round: an agent kept open gets the answer alone",
            cites: &["117", "42"],
            run: an_agent_kept_open_takes_the_answer,
        },
        Scenario {
            name: "retry: words for the submission are refused",
            cites: &["42", "50"],
            run: words_for_the_submission,
        },
        Scenario {
            name: "retry: words stand once in every fresh prompt, at its end where it has no place for them",
            cites: &["42"],
            run: words_a_prompt_asks_not_for,
        },
        Scenario {
            name: "retry: words reach a lost talk whose prompt has no place for them, resumed or fresh",
            cites: &["42", "49"],
            run: a_lost_talk_whose_prompt_asks_for_no_words,
        },
        Scenario {
            name: "retry: words outlive a carried start that never begins",
            cites: &["42", "146"],
            run: words_outlive_a_carried_start_that_never_begins,
        },
        Scenario {
            name: "retry: words beside a readiness that fails again are refused and kept",
            cites: &["42", "15"],
            run: words_beside_a_failing_readiness,
        },
    ]
}

/// The merge queue's words of the scenarios' failed submissions.
const FAILED: &str = "check test-x failed";

/// The question a fix round's agent stops with, and its caller's answer.
const QUESTION: &str = "Which of the two parsers?";
const ANSWER: &str = "The one in src/parse.rs.";

/// The place's caller retries `stage`.
fn retry(world: &World, id: &PlaceId, stage: &str, words: Option<&str>) -> Answer {
    world.engine.retry(
        id,
        Retry::Stage(stage.into()),
        words.map(str::to_string),
        false,
    )
}

/// [`retry`], which must be taken.
fn retried(world: &World, id: &PlaceId, stage: &str, words: Option<&str>) -> Outcome {
    match retry(world, id, stage, words).refusal() {
        Some(reason) => Err(format!("the retry of {stage} was refused: {reason}")),
        None => Ok(()),
    }
}

/// The start of the stage at `index`, the live one or the last.
fn start_of(world: &World, id: &PlaceId, index: usize) -> Result<StartHeld, String> {
    world.held(id).ok_or("the place is gone")?.stages[index]
        .start
        .clone()
        .ok_or(format!("the stage {index} has no start"))
}

/// The prompt of the start `n` of the stage at `index`.
fn prompt_of(world: &World, id: &PlaceId, index: usize, n: u32) -> Result<String, String> {
    let start = start_of(world, id, index)?;
    ensure_eq!(start.n, n, format!("the last start of the stage {index}"));
    Ok(start.prompt.text)
}

/// Settles the place until the start `who`, whose prompt its agent never
/// receives, is read never begun.
pub fn never_begins(world: &World, id: &PlaceId, who: &Identity, stage: &str) -> Outcome {
    for _ in 0..6 {
        if world.stage_state(id, stage) == Some(StageState::NeverBegun) {
            return Ok(());
        }
        world.host.advance(60);
        world.settle(id);
    }
    Err(format!(
        "{who} was not read never begun: {:?}",
        world.stage_state(id, stage)
    ))
}

/// `prompt` holds each of `words` once, in that order.
pub fn in_order(prompt: &str, words: &[&str]) -> Outcome {
    let mut from = 0;
    for said in words {
        ensure_eq!(
            prompt.matches(said).count(),
            1,
            format!("how often \"{said}\" is in {prompt}")
        );
        let at = prompt.find(said).unwrap_or_default();
        ensure!(at >= from, "\"{said}\" is out of its order in {prompt}");
        from = at;
    }
    Ok(())
}

/// The fix `one`, `plan` what becomes of its first submission, sent back to
/// code, whose second start its agent never receives where `lost`.
fn fix_sent_back(world: &World, plan: Plan, lost: bool) -> Result<PlaceId, String> {
    let id = fix_begun(world, "one")?;
    let second = World::identity("fix", "one", "code", 2);
    if lost {
        world.agent.receives_at(&second, None);
    }
    world.queue.plan_submits(vec![plan, Plan::Hold]);
    deliver_fix(world, &id);
    world.settle(&id);
    if lost {
        never_begins(world, &id, &second, "code")?;
    } else {
        world.settle(&id);
        ensure_eq!(
            world.stage_state(&id, "code"),
            Some(StageState::Begun),
            "code, sent back"
        );
    }
    Ok(id)
}

fn a_conflicts_words_outlive_a_start(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    world.commit("main", &["src/lib.rs"]);
    let base = world.git.branch_head(REPOSITORY, "main").ok_or("no main")?;
    let second = World::identity("fix", "one", "code", 2);
    world.agent.receives_at(&second, None);
    world.queue.plan_submits(vec![Plan::Conflict(
        vec!["src/lib.rs".into(), "Cargo.lock".into()],
        "the parser conflicts with main".into(),
    )]);
    deliver_fix(&world, &id);
    world.settle(&id);
    never_begins(&world, &id, &second, "code")?;
    retried(&world, &id, "code", None)?;
    in_order(
        &prompt_of(&world, &id, 0, 3)?,
        &[
            "the parser conflicts with main",
            "src/lib.rs, Cargo.lock",
            &base.to_string(),
        ],
    )
}

fn a_findings_words_outlive_a_start(_: &()) -> Outcome {
    let world = World::new();
    let id = change_at_verify(&world, "plan")?;
    let second = World::identity("change", "plan", "code", 2);
    world.agent.receives_at(&second, None);
    let findings = "Task 2.1 is ticked and its test fails.";
    let verify = start_of(&world, &id, 2)?;
    let answer = world.engine.needs(
        &verify.identity.to_string(),
        &verify.secret.0,
        findings,
        StopKind::FoundWork,
    );
    ensure!(answer.refusal().is_none(), "the stop-short: {answer:?}");
    world.settle(&id);
    never_begins(&world, &id, &second, "code")?;
    retried(&world, &id, "code", None)?;
    in_order(&prompt_of(&world, &id, 1, 3)?, &[findings])
}

fn flumes_own_start_keeps_the_words(_: &()) -> Outcome {
    let world = World::new();
    fill_first_at_homes(&world);
    world.agent.carry_to(
        &home("work-2"),
        Carry::No {
            why: UNREACHED.into(),
        },
    );
    let id = begun_fix(&world, "one")?;
    world
        .queue
        .plan_submits(vec![Plan::Fail(FAILED.into()), Plan::Hold]);
    deliver_fix(&world, &id);
    world.settle(&id);
    world.settle(&id);
    let spent = stops_at_limit(&world, "one", 2, Some(world.host.now() + 4 * 24 * 3600));
    world.terminal.set_state(&spent, AgentState::Unknown);
    world.settle(&id);
    in_order(&prompt_of(&world, &id, 0, 3)?, &[FAILED, "usage limit"])
}

fn past_the_bound(_: &()) -> Outcome {
    let world = World::new();
    let mut code = stage(
        "code",
        Some(Deliverable::Commits),
        "{{brief}}{{#words}} {{words}}{{/words}}",
    );
    code.send_back_to = Some("code".into());
    code.send_back_limit = Some(1);
    world
        .kinds
        .set_kinds(REPOSITORY, vec![kind("mend", true, vec![code])]);
    let last = "check test-y failed";
    world.queue.plan_submits(vec![
        Plan::Fail(FAILED.into()),
        Plan::Fail(last.into()),
        Plan::Hold,
    ]);
    launched(&world.engine.launch(&launch("mend", "one", Some("x"))))?;
    let id = World::id("mend", "one");
    world.settle(&id);
    for made in ["a.rs", "b.rs"] {
        world.commit("mend/one", &[made]);
        world.settle(&id);
        world.settle(&id);
    }
    ensure_eq!(
        (
            world.queue.log.count("submit"),
            world.terminal.log.count("open")
        ),
        (2, 2),
        "submissions, and the agents opened, past the bound"
    );
    retried(&world, &id, "code", None)?;
    let prompt = prompt_of(&world, &id, 0, 3)?;
    in_order(&prompt, &[last])?;
    ensure!(
        !prompt.contains(FAILED),
        "the failure before the last is in {prompt}"
    );
    Ok(())
}

fn unread_words_are_kept(_: &()) -> Outcome {
    let (first, second) = ("Keep the old name.", "Take the new name.");
    for (then, read, unread) in [(Some(second), second, first), (None, first, second)] {
        let world = World::new();
        launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
        let id = World::id("fix", "one");
        world.settle(&id);
        ensure!(
            world.engine.stop(&id, false).refusal().is_none(),
            "the stop was refused"
        );
        let lost = World::identity("fix", "one", "code", 2);
        world.agent.receives_at(&lost, None);
        retried(&world, &id, "code", Some(first))?;
        never_begins(&world, &id, &lost, "code")?;
        retried(&world, &id, "code", then)?;
        let prompt = prompt_of(&world, &id, 0, 3)?;
        in_order(&prompt, &[read])?;
        ensure!(!prompt.contains(unread), "\"{unread}\" is in {prompt}");
        world.settle(&id);
        ensure_eq!(
            world.held(&id).map(|held| held.stages[0].untaken.clone()),
            Some(None),
            "what no agent has read, once code's third start began"
        );
    }
    Ok(())
}

fn a_stop_short_before_the_receipt(_: &()) -> Outcome {
    let world = World::new();
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    ensure!(
        world.engine.stop(&id, false).refusal().is_none(),
        "the stop was refused"
    );
    let who = World::identity("fix", "one", "code", 2);
    world.agent.set_started(&who, Reading::No);
    world.agent.receives_at(&who, None);
    retried(&world, &id, "code", Some("Keep the old name."))?;
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Starting),
        "code before its agent stops short"
    );
    let start = start_of(&world, &id, 0)?;
    let answer = world.engine.needs(
        &who.to_string(),
        &start.secret.0,
        "which way?",
        StopKind::NeedsAnswer,
    );
    ensure!(answer.refusal().is_none(), "the stop-short: {answer:?}");
    let held = world.held(&id).ok_or("the place is gone")?;
    ensure_eq!(
        (held.stages[0].state, held.stages[0].untaken.clone()),
        (StageState::EndedShort, None),
        "code once its agent stopped short"
    );
    Ok(())
}

fn the_send_back_before_the_retry(_: &()) -> Outcome {
    let words = "Keep the public name.";
    let world = World::new();
    let id = fix_sent_back(&world, Plan::Fail(FAILED.into()), true)?;
    retried(&world, &id, "code", Some(words))?;
    in_order(&prompt_of(&world, &id, 0, 3)?, &[FAILED, words])?;

    // The fix round waits for room, which another fix's agent has.
    let world = World::new();
    world.host.set_bound(Some(1));
    let id = fix_begun(&world, "one")?;
    world.queue.plan_submits(vec![Plan::Hold, Plan::Hold]);
    deliver_fix(&world, &id);
    world.settle(&id);
    fix_begun(&world, "two")?;
    world
        .queue
        .decide(REPOSITORY, "fix/one", Plan::Fail(FAILED.into()));
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::WaitingForRoom),
        "code, sent back with no room"
    );
    retried(&world, &id, "code", Some(words))?;
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::WaitingForRoom),
        "code, retried with no room"
    );
    world.host.set_bound(Some(2));
    world.engine().settle(None);
    in_order(&start_of(&world, &id, 0)?.prompt.text, &[FAILED, words])
}

/// The fix `one`, sent back with [`FAILED`], the fix round's agent stopped
/// short with [`QUESTION`].
fn asks_in_the_fix_round(world: &World) -> Result<PlaceId, String> {
    let id = fix_sent_back(world, Plan::Fail(FAILED.into()), false)?;
    let asking = start_of(world, &id, 0)?;
    let answer = world.engine.needs(
        &asking.identity.to_string(),
        &asking.secret.0,
        QUESTION,
        StopKind::NeedsAnswer,
    );
    ensure!(answer.refusal().is_none(), "the stop-short: {answer:?}");
    world.settle(&id);
    Ok(id)
}

fn a_fresh_agent_takes_the_answer(_: &()) -> Outcome {
    let world = World::new();
    let id = asks_in_the_fix_round(&world)?;
    world.host.advance(KEEP_OPEN);
    world.settle(&id);
    retried(&world, &id, "code", Some(ANSWER))?;
    in_order(&prompt_of(&world, &id, 0, 3)?, &[FAILED, QUESTION, ANSWER])
}

fn an_agent_kept_open_takes_the_answer(_: &()) -> Outcome {
    let world = World::new();
    let id = asks_in_the_fix_round(&world)?;
    retried(&world, &id, "code", Some(ANSWER))?;
    let second = World::identity("fix", "one", "code", 2);
    ensure_eq!(
        world.terminal.sent_to(&second).last().cloned(),
        Some(format!("The question: {QUESTION}\n\nThe answer: {ANSWER}")),
        "the last words code's agent was sent"
    );
    ensure_eq!(world.terminal.log.count("open"), 2, "agents opened");
    Ok(())
}

fn words_for_the_submission(_: &()) -> Outcome {
    let world = World::new();
    let fix = launch("fix", "one", Some("mend it"));
    world
        .queue
        .plan_submits(vec![Plan::Refuse("the queue is closed".into())]);
    launched(&world.engine.launch(&fix))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    deliver_fix(&world, &id);
    world.settle(&id);
    let spring = spring_mended(&world, None)?;
    for place in [&id, &spring] {
        let reason = refused(&world.engine().retry(
            place,
            Retry::Submission,
            Some("Land it today.".into()),
            false,
        ))?;
        ensure!(
            reason.contains("runs no agent"),
            "the refusal for {place} says not that a submission runs no agent: {reason}"
        );
    }
    ensure!(
        world.held(&id).is_some_and(|held| held.waiting.is_some()),
        "the place no longer waits on its caller"
    );
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    Ok(())
}

/// The way to stop short as `who`'s prompt gives it.
fn way(world: &World, who: &Identity) -> String {
    way_to_stop_short(world.agent.as_ref(), who)
}

fn words_a_prompt_asks_not_for(_: &()) -> Outcome {
    let given = format!("{WORDS_GIVEN}\n\n{ANSWER}");
    for (template, filled) in [
        ("{{brief}}", format!("x\n\n{given}\n\n<way>")),
        ("{{brief}}\n\n{{needs}}", format!("x\n\n{given}\n\n<way>")),
        ("{{needs}}\n\n{{brief}}", format!("<way>\n\nx\n\n{given}")),
        (
            "{{brief}}{{#words}} Again: {{words}}{{/words}}",
            format!("x Again: {ANSWER}\n\n<way>"),
        ),
    ] {
        let world = World::new();
        let code = stage("code", Some(Deliverable::Commits), template);
        world
            .kinds
            .set_kinds(REPOSITORY, vec![kind("mend", true, vec![code])]);
        launched(&world.engine.launch(&launch("mend", "one", Some("x"))))?;
        let id = World::id("mend", "one");
        world.settle(&id);
        ensure!(
            !prompt_of(&world, &id, 0, 1)?.contains(WORDS_GIVEN),
            "a start with no words says that it has some"
        );
        world
            .terminal
            .kill(&World::identity("mend", "one", "code", 1));
        world.settle(&id);
        retried(&world, &id, "code", Some(ANSWER))?;
        let second = World::identity("mend", "one", "code", 2);
        ensure_eq!(
            prompt_of(&world, &id, 0, 2)?,
            filled.replace("<way>", &way(&world, &second)),
            format!("the retry's prompt of {template}")
        );
    }
    Ok(())
}

fn a_lost_talk_whose_prompt_asks_for_no_words(_: &()) -> Outcome {
    for carries in [true, false] {
        let world = World::new();
        world.kinds.set_kinds(
            REPOSITORY,
            vec![kind(
                "research",
                false,
                vec![stage("talk", None, "Talk {{name}} over.")],
            )],
        );
        world.agent.set_session(&talk(1), "s-1");
        world.agent.carry_to(
            FakeAgent::LOGIN,
            match carries {
                true => Carry::Yes {
                    session: "s-1".into(),
                },
                false => Carry::No {
                    why: UNREACHED.into(),
                },
            },
        );
        launched(&world.engine.launch(&launch("research", "one", Some("x"))))?;
        let id = World::id("research", "one");
        world.settle(&id);
        lost_with_host(&world, &id)?;
        retry_talk(&world, &id, Some(ANSWER), false)?;
        let start = start_of(&world, &id, 0)?;
        ensure_eq!(
            (start.n, start.conversation.map(|from| from.carried)),
            (2, Some(carries)),
            "talk's start after the retry, and whether it carries its conversation"
        );
        let prompt = start.prompt.text;
        let way = way(&world, &talk(2));
        if carries {
            in_order(&prompt, &["Your session was lost", ANSWER, &way])?;
        } else {
            in_order(
                &prompt,
                &["Talk one over.", WORDS_GIVEN, LOST_WORDS, ANSWER, &way],
            )?;
        }
    }
    Ok(())
}

fn words_outlive_a_carried_start_that_never_begins(_: &()) -> Outcome {
    let world = World::new();
    fill_first_at_homes(&world);
    carries_to(&world, "work-2");
    world.agent.carried_starts_end();
    let id = begun_fix(&world, "one")?;
    ensure!(
        world.engine.stop(&id, false).refusal().is_none(),
        "the stop was refused"
    );
    retried(&world, &id, "code", Some(ANSWER))?;
    world.settle(&id);
    stops_at_limit(&world, "one", 2, Some(world.host.now() + 3600));
    world.settle(&id);
    in_order(&prompt_of(&world, &id, 0, 4)?, &["usage limit", ANSWER])
}

fn words_beside_a_failing_readiness(_: &()) -> Outcome {
    let world = World::new();
    world
        .place
        .set_readiness(REPOSITORY, &[("toolchain", false, "offline")]);
    launched(&world.engine.launch(&launch("change", "plan", Some("x"))))?;
    let id = World::id("change", "plan");
    let words = "Write it for the parser alone.";
    let reason = refused(&retry(&world, &id, "construct", Some(words)))?;
    for said in ["toolchain", "offline", "words are kept"] {
        ensure!(reason.contains(said), "\"{said}\" is not in {reason}");
    }
    ensure_eq!(
        world.stage_state(&id, "construct"),
        Some(StageState::WaitingOnReadiness),
        "construct"
    );
    world
        .place
        .set_readiness(REPOSITORY, &[("toolchain", true, "installed")]);
    retried(&world, &id, "construct", None)?;
    in_order(&start_of(&world, &id, 0)?.prompt.text, &[words])
}
